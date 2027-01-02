//! The code of one function.
//!
//! C leaves the order in which operands are evaluated open; Eer does not. So everything that
//! has an effect or can fail becomes a statement of its own, in order. What is left of an
//! expression is a C expression that only reads values, and can stand anywhere.

use super::classes::Member;
use super::debug::Steps;
use super::fast_loops::Known;
use super::live::Dispatch;
use super::tries::{Leave, OpenTry};
use super::{is_atom, names, Gen};
use crate::ast::BinOp;
use crate::ir::*;
use crate::source::Span;
use crate::types::{ClassId, Ty, TyKind};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;

/// A C expression without side effects.
#[derive(Clone, Debug)]
pub(crate) struct Val {
    pub c: String,
    /// True if no later statement can change the value.
    pub stable: bool,
}

impl Val {
    fn stable(c: impl Into<String>) -> Val {
        Val { c: c.into(), stable: true }
    }
}

pub(crate) struct FnGen<'g, 'a> {
    pub(super) g: &'g mut Gen<'a>,
    pub(super) func: &'a Func,
    id: FuncId,
    pub(super) body: &'a Body,
    out: String,
    indent: usize,
    temps: u32,
    /// Targets that some `goto` refers to.
    pub(super) used_breaks: HashSet<TargetId>,
    pub(super) used_continues: HashSet<TargetId>,
    /// The `try` statements around this point, from the outside to the inside.
    pub(super) tries: Vec<OpenTry>,
    /// How many of them are around each target.
    pub(super) depths: HashMap<TargetId, usize>,
    /// Variables that have a copy for `try`.
    pub(super) copies: BTreeSet<LocalId>,
    /// The Eer code that the next C lines stand for.
    pub(super) at: Span,
    /// Variables that have to stay in memory for `try`.
    pub(super) pinned: BTreeSet<LocalId>,
    /// Variables that may be changed through a pointer.
    pub(super) addressed: HashSet<LocalId>,
    /// What has already been checked at this point: values that are not `null`, and classes
    /// whose static fields are ready.
    pub(super) checked: HashSet<String>,
    /// What holds in the loop around this point, if that has checked its indexes before.
    known: Known,
    /// For the debugger.
    pub(super) steps: Steps,
    /// This is the version of the function that gets a place for its result, called `into`.
    is_maker: bool,
    /// Where to put the object that comes next.
    place: Option<String>,
    /// The type of the object that the next call is for, if it is known.
    receiver: Option<Ty>,
}

impl<'g, 'a> FnGen<'g, 'a> {
    pub fn new(g: &'g mut Gen<'a>, id: FuncId, body: &'a Body) -> Self {
        let func = &g.program.funcs[id.0 as usize];
        let mut addressed = HashSet::new();
        changed_places(&body.code, &g.program.funcs, &g.program.types, &mut |place, by_address| {
            if let (ExprKind::Local(id), true) = (&place.kind, by_address) {
                addressed.insert(*id);
            }
        });
        if g.debug && !func.is_std {
            // The debugger knows where they are.
            addressed.extend((0..body.locals.len()).map(|i| LocalId(i as u32)));
        }
        FnGen {
            g,
            func,
            id,
            body,
            out: String::new(),
            indent: 1,
            temps: 0,
            used_breaks: HashSet::new(),
            used_continues: HashSet::new(),
            tries: Vec::new(),
            depths: HashMap::new(),
            copies: BTreeSet::new(),
            at: func.span,
            pinned: BTreeSet::new(),
            addressed,
            checked: HashSet::new(),
            known: Known::default(),
            steps: Steps::default(),
            is_maker: false,
            place: None,
            receiver: None,
        }
    }

    /// The version that gets a place for its result.
    pub fn maker(self) -> Self {
        FnGen { is_maker: true, ..self }
    }

    /// The whole function, which starts with `header`.
    pub fn function(mut self, header: &str) -> String {
        self.indent = 0;
        self.emit(format!("{header} {{"));
        self.indent = 1;
        if let Some(init) = self.func.class_init {
            self.require(init);
        }
        for &p in &self.body.params {
            let local = self.body.local(p);
            let name = self.local(p);
            if self.g.is_shared(local) {
                self.declare(p, Some(&format!("p{}", &name[1..])));
            } else if self.has_length(p) {
                self.emit(format!("i32 {} = eer_len({name});", self.length(p)));
            }
        }
        for c in &self.body.captures {
            self.load_capture(c);
        }
        for (i, l) in self.body.locals.iter().enumerate() {
            if l.hoisted {
                let id = LocalId(i as u32);
                let (ty, name) = (self.stored_type(id), self.local(id));
                let zero = if self.has_steps() { " = {0}" } else { "" };
                self.emit(format!("{ty} {name}{zero};"));
                if self.has_length(id) {
                    self.emit(format!("i32 {};", self.length(id)));
                }
            }
        }
        self.find_saved();
        if self.has_steps() {
            let own = self.body.params.iter().chain(self.body.captures.iter().map(|c| &c.local));
            own.for_each(|id| self.show(*id));
            let (code, ()) = self.capture(|g| g.stmts(&g.body.code));
            self.frame();
            self.out.push_str(&code);
        } else {
            self.stmts(&self.body.code);
        }
        self.with_lines() + "}\n"
    }

    /// Gets a variable of an enclosing function from the object that keeps it.
    fn load_capture(&mut self, c: &Capture) {
        let holder = self.body.params[0];
        let class = self.g.capture_class(self.id, self.body.local(holder).ty);
        let member = self.g.member(&self.local(holder), Member::Capture(class, c.slot as u32));
        let (ty, name) = (self.stored_type(c.local), self.local(c.local));
        self.emit(format!("{ty} {name} = {member};"));
        if self.has_length(c.local) {
            self.emit(format!("i32 {} = eer_len({name});", self.length(c.local)));
        }
    }

    // ----- output -----

    /// Adds a line of C, after a note about where it comes from.
    pub(super) fn emit(&mut self, line: impl AsRef<str>) {
        let _ = write!(self.out, "{} {}\x01", self.g.sources.line_of(self.at), self.at.file);
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(line.as_ref());
        self.out.push('\n');
    }

    /// Turns the notes of `emit` into `#line` directives where they are needed: by itself, the
    /// C compiler gives each line the number after the one before it.
    fn with_lines(&self) -> String {
        let mut out = String::new();
        let mut next = (0, u32::MAX);
        for l in self.out.lines() {
            let (note, code) = l.split_once('\x01').expect("a note");
            let (line, file) = note.split_once(' ').expect("two numbers");
            let at: (usize, u32) = (line.parse().unwrap(), file.parse().unwrap());
            if at.1 != next.1 {
                let name = &self.g.sources.file(at.1).name;
                let _ = writeln!(out, "#line {line} {}", names::c_string(name.as_bytes()));
            } else if at != next {
                let _ = writeln!(out, "#line {line}");
            }
            out.push_str(code);
            out.push('\n');
            next = (at.0 + 1, at.1);
        }
        out
    }

    /// Where an expression does its own work: `a\n.b(c)` calls `b` in the second line.
    fn place_of(&self, e: &Expr) -> Span {
        let first = match &e.kind {
            ExprKind::Call(_, args) => args.first(),
            ExprKind::Field(a, ..) | ExprKind::Index(a, _) | ExprKind::Binary(_, a, _) => Some(&**a),
            _ => None,
        };
        let Some(first) = first.map(|a| a.span) else { return e.span };
        if (first.file, first.lo) != (e.span.file, e.span.lo) || first.hi >= e.span.hi {
            return e.span;
        }
        let rest = self.g.sources.text_of(Span { lo: first.hi, ..e.span });
        let space = rest.len() - rest.trim_start().len();
        Span { lo: first.hi + space as u32, ..e.span }
    }

    /// Runs `f` and returns the statements it emitted separately.
    fn capture<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> (String, T) {
        let before = std::mem::take(&mut self.out);
        let result = f(self);
        (std::mem::replace(&mut self.out, before), result)
    }

    /// Emits code that may not run, so what it checks is not certain afterwards.
    pub(super) fn nested<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let checked = self.checked.clone();
        self.indent += 1;
        let result = f(self);
        self.indent -= 1;
        self.checked = checked;
        result
    }

    pub(super) fn new_temp(&mut self) -> String {
        self.temps += 1;
        format!("t{}", self.temps)
    }

    /// Stores a value in a new variable.
    fn store(&mut self, c: &str, ty: Ty) -> Val {
        let t = self.new_temp();
        let cty = self.g.cty(ty);
        self.emit(format!("{cty} {t} = {c};"));
        Val::stable(t)
    }

    /// Makes a value safe to use after later statements.
    fn keep(&mut self, v: Val, ty: Ty) -> Val {
        if v.stable {
            v
        } else {
            self.store(&v.c, ty)
        }
    }

    /// Makes a value that can be used several times without working it out again.
    fn atom(&mut self, v: Val, ty: Ty) -> Val {
        if is_atom(&v.c) {
            v
        } else {
            self.store(&v.c, ty)
        }
    }

    fn zero(&self, ty: Ty) -> String {
        format!("(({}) {{0}})", self.g.cty(ty))
    }

    // ----- variables -----

    pub(super) fn local(&self, id: LocalId) -> String {
        names::local(self.body.local(id), id)
    }

    /// A shared variable is on the heap, and the C variable points there.
    pub(super) fn stored_type(&self, id: LocalId) -> String {
        let l = self.body.local(id);
        match self.g.is_shared(l) {
            true => format!("struct {}*", self.g.cell(l.ty)),
            false => self.g.cty(l.ty),
        }
    }

    /// The length of an array is kept next to each variable that refers to it. That way loops
    /// can check their indexes without reading memory.
    pub(super) fn has_length(&self, id: LocalId) -> bool {
        let l = self.body.local(id);
        self.g.program.types.elem(l.ty).is_some() && !self.g.is_shared(l) && !self.addressed.contains(&id)
    }

    pub(super) fn length(&self, id: LocalId) -> String {
        format!("n{}", &self.local(id)[1..])
    }

    /// Where the value of a variable is.
    fn variable(&self, id: LocalId) -> String {
        let shared = self.g.is_shared(self.body.local(id));
        format!("{}{}", self.local(id), if shared { "->v" } else { "" })
    }

    fn declare(&mut self, id: LocalId, init: Option<&str>) {
        let l = self.body.local(id);
        let (ty, name) = (self.stored_type(id), self.local(id));
        let ty = if l.hoisted { String::new() } else { format!("{ty} ") };
        if self.g.is_shared(l) {
            let cell = self.g.cell(l.ty);
            self.emit(format!("{ty}{name} = eer_new(&T_{cell}, sizeof(struct {cell}));"));
            if let Some(v) = init {
                self.emit(format!("{name}->v = {v};"));
            }
            return;
        }
        let has_length = self.has_length(id);
        let int = if l.hoisted { "" } else { "i32 " };
        match init {
            Some(v) => {
                self.emit(format!("{ty}{name} = {v};"));
                if has_length {
                    self.emit(format!("{int}{} = eer_len({name});", self.length(id)));
                }
                if !l.hoisted {
                    self.pin(id);
                }
            }
            None if !l.hoisted => {
                // A `try` further down may copy it before it has a value.
                let zero = if self.copies.contains(&id) { " = {0}" } else { "" };
                self.emit(format!("{ty}{name}{zero};"));
                if has_length {
                    self.emit(format!("{int}{};", self.length(id)));
                }
                self.pin(id);
            }
            None => {}
        }
    }

    // ----- checks -----

    /// Makes sure that the static fields of a class have their values.
    fn require(&mut self, init: InitId) {
        let is_own = self.g.program.inits[init.0 as usize].func == self.id;
        if !is_own && self.g.inits.lazy.contains(&init) {
            let class = format!("class_{}", init.0);
            if self.checked.insert(class.clone()) {
                self.emit(format!("if (EER_UNLIKELY(!eer_class_ready(&{class}))) init_{}();", init.0));
            }
        }
    }

    fn never_null(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::New(_)
            | ExprKind::NewArray(_)
            | ExprKind::ArrayLit(_)
            | ExprKind::Concat(_)
            | ExprKind::StackBox(_)
            | ExprKind::AddrOf(_)
            | ExprKind::Const(Const::Str(_)) => true,
            ExprKind::Box(inner) => self.g.program.types.is_value(inner.ty),
            ExprKind::Upcast(inner) => self.never_null(inner),
            ExprKind::Block(_, value) => self.never_null(value),
            ExprKind::Local(id) => self.body.local(*id).name.as_str() == "this",
            _ => false,
        }
    }

    /// Stops the program if a value is `null`. `action` says what would not work.
    pub(super) fn not_null(&mut self, v: Val, e: &Expr, action: &str) -> Val {
        let v = self.atom(v, e.ty);
        if self.never_null(e) || (v.stable && self.checked.contains(&v.c)) {
            return v;
        }
        let what = names::c_string(format!("{action} because {} is null", self.quote(e.span)).as_bytes());
        self.emit(format!("if (EER_UNLIKELY(!{})) eer_throw_null({what});", v.c));
        if v.stable {
            self.checked.insert(v.c.clone());
        }
        v
    }

    /// Part of the source, short enough for a message.
    fn quote(&self, span: Span) -> String {
        let text = self.g.sources.text_of(span);
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() || text.chars().count() > 50 {
            return "the value".into();
        }
        format!("`{text}`")
    }

    /// Stops the program if `index` is not a position in the array.
    fn check_index(&mut self, array: (&Expr, Val), index: (&Expr, Val)) -> (Val, Val) {
        let (e, a) = array;
        let length = match &e.kind {
            ExprKind::Local(id) if self.has_length(*id) => Some(self.length(*id)),
            _ => None,
        };
        let a = self.atom(a, e.ty);
        if let Some(i) = self.known.indexes.get(&std::ptr::from_ref(index.0)) {
            return (a, Val::stable(i.clone()));
        }
        let i = self.atom(index.1, index.0.ty);
        let length = length.unwrap_or_else(|| {
            let is_checked = self.never_null(e) || self.checked.contains(&a.c);
            format!("{}({})", if is_checked { "EER_LENGTH" } else { "eer_len" }, a.c)
        });
        let what = names::c_string(self.quote(e.span).as_bytes());
        let (ac, ic) = (&a.c, &i.c);
        self.emit(format!(
            "if (EER_UNLIKELY((u32) {ic} >= (u32) {length})) eer_throw_index({ac}, {ic}, {what});"
        ));
        if a.stable {
            self.checked.insert(a.c.clone());
        }
        (a, i)
    }

    fn element(&self, elem: Ty, array: &str, index: &str) -> String {
        let how = if index.starts_with("((i64)") { "EER_AT_KNOWN" } else { "EER_AT" };
        format!("{how}({}, {array}, {index})", self.g.elem_name(elem))
    }

    // ----- statements -----

    pub(super) fn stmts(&mut self, list: &[Stmt]) {
        self.in_block(|g| list.iter().for_each(|s| g.stmt(s)));
    }

    pub(super) fn block(&mut self, list: &[Stmt]) {
        self.nested(|g| g.stmts(list));
    }

    fn stmt(&mut self, s: &Stmt) {
        self.at = s.span;
        match &s.kind {
            // Something in them comes first.
            StmtKind::Loop { .. } | StmtKind::Block(..) | StmtKind::Try(_) | StmtKind::Let(_, None) => {}
            StmtKind::If(Expr { kind: ExprKind::ChangesThis(_), .. }, ..) => {}
            _ => self.step(s.span),
        }
        match &s.kind {
            StmtKind::Expr(e) => self.effect(e),
            StmtKind::Let(id, init) => {
                if init.is_some() && self.g.is_shared(self.body.local(*id)) {
                    // The value can be a lambda that uses the variable already.
                    self.declare(*id, None);
                    let v = self.expr(init.as_ref().unwrap()).c;
                    self.emit(format!("{}->v = {v};", self.local(*id)));
                    self.show(*id);
                    return;
                }
                let v = init.as_ref().map(|e| self.expr(e).c);
                self.declare(*id, v.as_deref());
                self.show(*id);
                let is_stable = !self.body.local(*id).mutated && !self.g.is_shared(self.body.local(*id));
                if is_stable && init.as_ref().is_some_and(|e| self.never_null(e)) {
                    self.checked.insert(self.local(*id));
                }
            }
            StmtKind::If(Expr { kind: ExprKind::ChangesThis(f), .. }, then, _) => {
                if self.g.program.funcs[f.0 as usize].changes_this {
                    self.stmts(then);
                }
            }
            StmtKind::If(cond, then, els) => {
                let c = self.expr(cond);
                self.emit(format!("if ({}) {{", c.c));
                self.block(then);
                if !els.is_empty() {
                    self.emit("} else {");
                    self.block(els);
                }
                self.emit("}");
            }
            StmtKind::Loop { target, cond, test_first, step, body, fresh } => {
                self.depths.insert(*target, self.tries.len());
                let checked = self.checked.clone();
                let plan = if *test_first && !self.has_steps() { self.plan_loop(cond.as_ref(), step, body) } else { None };
                if let Some(plan) = plan {
                    self.emit("{");
                    plan.before.iter().for_each(|line| self.emit(line));
                    self.emit(format!("if ({}) {{", plan.test));
                    self.known = plan.known;
                    let (fast, ()) = self.capture(|g| {
                        g.nested(|g| {
                            g.emit(&plan.head);
                            g.nested(|g| g.emit(&plan.count));
                            g.block(body);
                            if g.used_continues.contains(target) {
                                g.emit(format!("continue_{}:;", target.0));
                            }
                            g.emit("}");
                            g.emit(&plan.count);
                            g.break_label(*target);
                        })
                    });
                    self.known = Known::default();
                    // Labels have to be different in the two loops.
                    let t = target.0;
                    self.out.push_str(
                        &fast.replace(&format!("break_{t};"), &format!("fast_break_{t};"))
                            .replace(&format!("break_{t}:"), &format!("fast_break_{t}:"))
                            .replace(&format!("continue_{t};"), &format!("fast_continue_{t};"))
                            .replace(&format!("continue_{t}:"), &format!("fast_continue_{t}:")),
                    );
                    self.nested(|g| plan.keep.iter().for_each(|name| g.emit(format!("EER_KEEP_ALIVE({name});"))));
                    self.checked = checked.clone();
                    self.emit("} else {");
                    self.nested(|g| g.loop_stmt(*target, cond.as_ref(), true, step, body, fresh));
                    self.emit("}");
                    self.emit("}");
                } else {
                    self.loop_stmt(*target, cond.as_ref(), *test_first, step, body, fresh);
                }
                self.checked = checked;
                self.keep_arrays(s);
            }
            StmtKind::Switch(s) => {
                self.depths.insert(s.target, self.tries.len());
                self.switch(s);
            }
            StmtKind::Throw(e) => self.throw(e),
            StmtKind::Try(t) => self.try_stmt(t),
            StmtKind::Block(target, body) => {
                if let Some(t) = target {
                    self.depths.insert(*t, self.tries.len());
                }
                self.emit("{");
                self.block(body);
                self.emit("}");
                if let Some(t) = target {
                    self.break_label(*t);
                }
            }
            StmtKind::Break(t) => self.leave(Leave::Break(*t), None),
            StmtKind::Continue(t) => self.leave(Leave::Continue(*t), None),
            StmtKind::Return(value) => {
                self.place = self.is_maker.then(|| "into".into());
                let value = value.as_ref().map(|e| match &e.kind {
                    // A variable that ends here gives its text away.
                    ExprKind::Local(id)
                        if self.tries.is_empty()
                            && !self.g.is_shared(self.body.local(*id))
                            && self.g.has_text(e.ty) =>
                    {
                        self.variable(*id)
                    }
                    _ => self.expr(e).c,
                });
                self.leave(Leave::Return, value);
            }
            StmtKind::Asm(asm) => {
                let inputs: Vec<String> = asm
                    .inputs
                    .iter()
                    .map(|(how, e)| {
                        let v = self.expr(e);
                        let v = if how.contains('m') { self.store(&v.c, e.ty) } else { v };
                        format!("{}({})", names::c_string(how.as_bytes()), v.c)
                    })
                    .collect();
                let outputs: Vec<String> = asm
                    .outputs
                    .iter()
                    .map(|(how, id)| format!("{}({})", names::c_string(how.as_bytes()), self.local(*id)))
                    .collect();
                let clobbers: Vec<String> =
                    asm.clobbers.iter().map(|c| names::c_string(c.as_bytes())).collect();
                self.emit(format!(
                    "__asm__ volatile ({} : {} : {} : {});",
                    names::c_string(asm.template.as_bytes()),
                    outputs.join(", "),
                    inputs.join(", "),
                    clobbers.join(", ")
                ));
            }
            StmtKind::Assert { cond, text, message } => {
                let c = self.expr(cond);
                self.emit(format!("if (EER_UNLIKELY(!({}))) {{", c.c));
                let text = names::c_string(text.as_bytes());
                self.nested(|g| match message {
                    None => g.emit(format!("eer_assert_failed({text}, NULL);")),
                    Some(m) => {
                        let part = g.part(m);
                        let s = g.store(&format!("eer_concat((EerPart[]) {{{part}}}, 1)"), Ty::STRING);
                        g.emit(format!("eer_assert_failed({text}, {});", s.c));
                    }
                });
                self.emit("}");
            }
        }
    }

    fn loop_stmt(
        &mut self,
        target: TargetId,
        cond: Option<&Expr>,
        test_first: bool,
        step: &[Expr],
        body: &[Stmt],
        fresh: &[LocalId],
    ) {
        let checked = self.checked.clone();
        self.indent += 1;
        let (before_cond, value) = self.capture(|g| {
            cond.map_or(Val::stable("true"), |c| {
                g.step(c.span);
                g.expr(c)
            })
        });
        self.indent -= 1;
        if test_first && before_cond.is_empty() {
            self.emit(format!("while ({}) {{", value.c));
        } else {
            self.emit("for (;;) {");
        }
        if !test_first {
            self.checked = checked;
        } else if !before_cond.is_empty() {
            self.out.push_str(&before_cond);
            self.nested(|g| g.emit(format!("if (!({})) break;", value.c)));
        }
        self.block(body);
        if self.used_continues.contains(&target) {
            self.emit(format!("continue_{}:;", target.0));
        }
        self.nested(|g| {
            // A lambda made in this round keeps the variables as they were in it.
            for id in fresh {
                if !g.g.is_shared(g.body.local(*id)) {
                    continue;
                }
                let (name, cell) = (g.local(*id), g.g.cell(g.body.local(*id).ty));
                let next = g.new_temp();
                g.emit(format!("struct {cell} *{next} = eer_new(&T_{cell}, sizeof(struct {cell}));"));
                g.emit(format!("{next}->v = {name}->v;"));
                g.emit(format!("{name} = {next};"));
            }
            for e in step {
                g.at = e.span;
                g.effect(e);
            }
        });
        if !test_first {
            if let Some(cond) = cond {
                self.at = cond.span;
            }
            self.out.push_str(&before_cond);
            self.nested(|g| g.emit(format!("if (!({})) break;", value.c)));
        }
        self.emit("}");
        self.break_label(target);
    }

    /// The C compiler may turn `a[i - k]` in a loop into a pointer that starts outside of the
    /// array. The collector would not recognise it, so the array has to be in use until the end.
    fn keep_arrays(&mut self, whole: &Stmt) {
        let (mut used, mut inside) = (BTreeSet::new(), HashSet::new());
        walk(std::slice::from_ref(whole), &mut |n| match n {
            Node::Expr(Expr { kind: ExprKind::Index(a, _), .. }) => {
                let is_in_place = self.g.program.types.fixed(a.ty).is_some();
                if let (ExprKind::Local(id), false) = (&a.kind, is_in_place) {
                    let id = *id;
                    used.insert(id);
                }
            }
            Node::Stmt(Stmt { kind: StmtKind::Let(id, _), .. })
            | Node::Expr(Expr { kind: ExprKind::Bind(id, _), .. }) => {
                inside.insert(*id);
            }
            Node::Stmt(Stmt { kind: StmtKind::Try(t), .. }) => {
                inside.insert(t.exception);
            }
            _ => {}
        });
        for id in used {
            if !inside.contains(&id) {
                self.emit(format!("EER_KEEP_ALIVE({});", self.local(id)));
            }
        }
    }

    fn switch(&mut self, s: &Switch) {
        if let Some(e) = &s.required {
            let v = self.expr(e);
            self.not_null(v, e, "this `switch` cannot choose a case");
        }
        let t = s.target.0;
        // What one test finds out does not hold in a group that an earlier one leads to.
        let checked = self.checked.clone();
        let mut tests = s.tests.iter().peekable();
        while let Some((test, group)) = tests.next() {
            match test {
                Test::If(e) => {
                    self.at = e.span;
                    let v = self.expr(e);
                    self.emit(format!("if ({}) goto case_{t}_{group};", v.c));
                }
                Test::Is(first) => {
                    let mut constants = vec![(first, *group)];
                    while let Some((Test::Is(c), group)) = tests.peek() {
                        constants.push((c, *group));
                        tests.next();
                    }
                    self.compare(s, &constants);
                }
            }
        }
        if let Some(group) = s.default {
            self.emit(format!("goto case_{t}_{group};"));
        } else if s.is_complete {
            self.emit("__builtin_unreachable();");
        } else {
            self.used_breaks.insert(s.target);
            self.emit(format!("goto break_{t};"));
        }
        self.emit("{");
        for (i, group) in s.groups.iter().enumerate() {
            self.checked = checked.clone();
            self.emit(format!("case_{t}_{i}:;"));
            self.block(group);
        }
        self.emit("}");
        self.checked = checked;
        self.break_label(s.target);
    }

    /// Goes to the group that belongs to the value of a `switch`, if it is one of these.
    fn compare(&mut self, s: &Switch, constants: &[(&Const, usize)]) {
        let (t, ty) = (s.target.0, s.subject.ty);
        let v = self.expr(&s.subject);
        let v = self.atom(v, ty).c;
        if ty == Ty::STRING {
            let mut by_hash: BTreeMap<i32, Vec<String>> = BTreeMap::new();
            for (c, group) in constants {
                let Const::Str(text) = c else { continue };
                let test = format!("if (eer_string_equals({v}, {})) goto case_{t}_{group};", self.g.constant(c, ty));
                by_hash.entry(names::java_hash(text)).or_default().push(test);
            }
            if constants.len() < 5 {
                by_hash.values().flatten().for_each(|test| self.emit(test));
                return;
            }
            self.emit(format!("switch (eer_String_hashCode({v})) {{"));
            for (hash, tests) in by_hash {
                self.emit(format!("case {}: {} break;", names::int(hash.into(), Ty::INT), tests.join(" ")));
            }
        } else if ty.is_floating() {
            for (c, group) in constants {
                let c = self.g.constant(c, ty);
                self.emit(format!("if ({v} == {c}) goto case_{t}_{group};"));
            }
            return;
        } else {
            self.emit(format!("switch ({v}) {{"));
            for (c, group) in constants {
                let c = self.g.constant(c, ty);
                self.emit(format!("case {c}: goto case_{t}_{group};"));
            }
        }
        self.emit("}");
    }

    fn break_label(&mut self, t: TargetId) {
        if self.used_breaks.contains(&t) {
            self.emit(format!("break_{}:;", t.0));
        }
    }

    // ----- expressions -----

    /// Runs an expression whose value nobody needs.
    fn effect(&mut self, e: &Expr) {
        let place = self.place_of(e);
        let outside = std::mem::replace(&mut self.at, place);
        self.effect_here(e);
        self.at = outside;
    }

    fn effect_here(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Call(callee, args) => {
                let c = self.call(callee, args, e.ty);
                self.emit(format!("{c};"));
            }
            ExprKind::Assign(place, value) => {
                self.assign(place, value);
            }
            ExprKind::OpAssign { op, place, value, compute, .. } => {
                self.op_assign(*op, place, value, *compute, false);
            }
            ExprKind::And(a, b) | ExprKind::Or(a, b) => {
                let a = self.expr(a);
                let not = if matches!(e.kind, ExprKind::Or(..)) { "!" } else { "" };
                self.emit(format!("if ({not}({})) {{", a.c));
                self.nested(|g| g.effect(b));
                self.emit("}");
            }
            ExprKind::Cond(c, a, b) => {
                let c = self.expr(c);
                self.emit(format!("if ({}) {{", c.c));
                self.nested(|g| g.effect(a));
                self.emit("} else {");
                self.nested(|g| g.effect(b));
                self.emit("}");
            }
            ExprKind::Block(stmts, value) => {
                self.stmts(stmts);
                self.effect(value);
            }
            ExprKind::Upcast(value) => self.effect(value),
            ExprKind::Print(parts, sep, end) => self.print(parts, sep.as_deref(), end.as_deref()),
            _ if self.g.has_text(e.ty) && e.is_place(&self.g.program.types) => drop(self.place(e, "read")),
            _ => {
                self.expr(e);
            }
        }
    }

    /// Emits the statements an expression needs and returns its value.
    pub fn expr(&mut self, e: &Expr) -> Val {
        let place = self.place_of(e);
        let outside = std::mem::replace(&mut self.at, place);
        let v = match self.reads_text(e) {
            true => self.copy_text(e),
            false => self.expr_here(e),
        };
        self.at = outside;
        v
    }

    /// Whether this copies something with a `string` in it, or a part of such a thing.
    fn reads_text(&self, e: &Expr) -> bool {
        let types = &self.g.program.types;
        let is_whole = self.g.has_text(e.ty) && (e.is_place(types) || matches!(e.kind, ExprKind::Unbox(_)));
        is_whole || e.whole(types).is_some_and(|of| self.g.has_text(of.ty) && e.is_place(types))
    }

    fn copy_text(&mut self, e: &Expr) -> Val {
        let place = match &e.kind {
            ExprKind::Unbox(_) => self.expr_here(e).c,
            _ => self.place(e, "read"),
        };
        if !self.g.has_text(e.ty) {
            // Only this part is read, so the text beside it is not shared.
            return Val { c: place, stable: false };
        }
        let place = if matches!(e.kind, ExprKind::Unbox(_)) { self.store(&place, e.ty).c } else { place };
        let copy = self.g.copy_function(e.ty);
        self.store(&format!("{copy}(&{place})"), e.ty)
    }

    fn expr_here(&mut self, e: &Expr) -> Val {
        if let Some(name) = self.known.values.get(&std::ptr::from_ref(e)) {
            return Val::stable(name.clone());
        }
        if let (ExprKind::Call(_, args), Some(i)) = (&e.kind, self.known.indexes.get(&std::ptr::from_ref(e))) {
            let i = i.clone();
            let text = self.expr(&args[0]);
            return Val::stable(format!("((u32) {}->data[{i}])", text.c));
        }
        let types = &self.g.program.types;
        if e.whole(types).is_some() && e.is_place(types) && self.is_volatile(e) {
            // Only this part of the whole is read, and only once.
            let place = self.place(e, "read");
            return self.store(&place, e.ty);
        }
        match &e.kind {
            ExprKind::Const(c) => Val::stable(self.g.constant(c, e.ty)),
            ExprKind::Size(ty) => Val::stable(format!("(i64) sizeof({})", self.g.cty(*ty))),
            ExprKind::Local(id) => {
                let l = self.body.local(*id);
                let stable = !l.mutated && !self.g.is_shared(l);
                Val { c: self.variable(*id), stable }
            }
            ExprKind::Global(id) => {
                self.ready(*id);
                let c = self.g.global_name(*id);
                match self.is_volatile(e) {
                    true => self.read_volatile(&c, e),
                    false => Val { c, stable: false },
                }
            }
            ExprKind::Unary(op, a) => {
                let a = self.expr(a);
                let c = match op {
                    UnOp::Neg => format!("(-{})", a.c),
                    UnOp::Not => format!("(!{})", a.c),
                    UnOp::BitNot => format!("(~{})", a.c),
                };
                Val { c, stable: a.stable }
            }
            ExprKind::Binary(op, a, b) => {
                let ty = a.ty;
                let divisor = b.as_const().cloned();
                if let (Some(_), BinOp::Eq | BinOp::Ne) = (self.g.program.types.unboxed(ty), op) {
                    return self.boxed_equality(*op, a, b);
                }
                let [a, b] = self.operands([a, b]);
                self.binary(*op, a, b, ty, divisor.as_ref())
            }
            ExprKind::And(a, b) | ExprKind::Or(a, b) => {
                let is_and = matches!(e.kind, ExprKind::And(..));
                let a = self.expr(a);
                let (before, b) = self.capture(|g| g.nested(|g| g.expr(b)));
                if before.is_empty() {
                    let op = if is_and { "&&" } else { "||" };
                    let stable = a.stable && b.stable;
                    return Val { c: format!("({} {op} {})", a.c, b.c), stable };
                }
                // The right side needs statements, which run only if the left side allows it.
                let t = self.new_temp();
                self.emit(format!("bool {t} = {};", a.c));
                self.emit(format!("if ({}{t}) {{", if is_and { "" } else { "!" }));
                self.out.push_str(&before);
                self.nested(|g| g.emit(format!("{t} = {};", b.c)));
                self.emit("}");
                Val::stable(t)
            }
            ExprKind::Cond(c, a, b) => {
                let c = self.expr(c);
                let (before_a, a) = self.capture(|g| g.nested(|g| g.expr(a)));
                let (before_b, b) = self.capture(|g| g.nested(|g| g.expr(b)));
                if before_a.is_empty() && before_b.is_empty() {
                    let stable = c.stable && a.stable && b.stable;
                    return Val { c: format!("({} ? {} : {})", c.c, a.c, b.c), stable };
                }
                let t = self.new_temp();
                let ty = self.g.cty(e.ty);
                self.emit(format!("{ty} {t};"));
                self.emit(format!("if ({}) {{", c.c));
                self.out.push_str(&before_a);
                self.nested(|g| g.emit(format!("{t} = {};", a.c)));
                self.emit("} else {");
                self.out.push_str(&before_b);
                self.nested(|g| g.emit(format!("{t} = {};", b.c)));
                self.emit("}");
                Val::stable(t)
            }
            ExprKind::Cast(a) => {
                let from = a.ty;
                let a = self.expr(a);
                Val { c: self.cast(&a.c, from, e.ty), stable: a.stable }
            }
            ExprKind::Upcast(a) => self.expr(a),
            ExprKind::Downcast(a) => {
                let v = self.expr(a);
                let v = self.atom(v, a.ty);
                let Some(class) = self.g.program.class_for(e.ty) else { return v };
                let test = self.g.test(&v.c, class);
                let name = names::c_string(self.g.type_name(e.ty).as_bytes());
                self.emit(format!(
                    "if (EER_UNLIKELY({} && !{test})) eer_throw_cast({}, {name});",
                    v.c, v.c
                ));
                v
            }
            ExprKind::InstanceOf(a, class) => {
                let v = self.expr(a);
                let v = self.atom(v, a.ty);
                let test = self.g.test(&v.c, *class);
                let c = match self.never_null(a) {
                    true => test,
                    false => format!("({} && {test})", v.c),
                };
                Val { c, stable: v.stable }
            }
            ExprKind::Bind(id, value) => {
                let v = self.expr(value);
                self.declare(*id, Some(&v.c));
                self.show(*id);
                Val::stable("true")
            }
            ExprKind::Wrap(a) => {
                let v = self.expr(a);
                Val { c: format!("(({}) {{{}, true}})", self.g.cty(e.ty), v.c), stable: v.stable }
            }
            ExprKind::Unwrap(a) => {
                let v = self.expr(a);
                let v = self.atom(v, a.ty);
                Val { c: self.unwrap(&v.c, a, e.ty), stable: v.stable }
            }
            ExprKind::Box(a) => self.make_box(a, e.ty),
            ExprKind::Unbox(a) => {
                let v = self.expr(a);
                let v = self.atom(v, a.ty);
                let class = self.g.program.types.class_of(a.ty).expect("a wrapper class");
                if self.g.live.classes.binary_search(&class).is_err() {
                    // The program never makes such an object, so that this is always `null`.
                    return Val::stable(format!("(({}) {{0}})", self.g.cty(e.ty)));
                }
                let value = self.g.held(&v.c, class);
                if self.g.program.types.is_ptr(e.ty) {
                    return Val { c: format!("({} ? {value} : NULL)", v.c), stable: v.stable };
                }
                let c = format!("({0} ? ({1}) {{{value}, true}} : ({1}) {{0}})", v.c, self.g.cty(e.ty));
                self.store(&c, e.ty)
            }
            ExprKind::StackBox(a) => {
                let v = self.expr(a);
                let class = self.g.program.types.class_of(e.ty).expect("a wrapper class");
                let (s, d) = (self.g.object_type(class), self.g.descriptor(e.ty));
                let t = self.new_temp();
                self.emit(format!("{s} {t} = {{&{d}, {}}};", v.c));
                Val::stable(format!("((void*) &{t})"))
            }
            ExprKind::Text(a, callee) => {
                let v = self.expr(a);
                let v = self.atom(v, a.ty);
                if self.never_null(a) {
                    let c = self.call_text(callee, &[v.c], Ty::STRING);
                    return self.store(&c, Ty::STRING);
                }
                let t = self.new_temp();
                self.emit(format!("EerString* {t} = NULL;"));
                self.emit(format!("if ({}) {{", v.c));
                self.nested(|g| {
                    let c = g.call_text(callee, &[v.c], Ty::STRING);
                    g.emit(format!("{t} = {c};"));
                });
                self.emit("}");
                Val::stable(t)
            }
            ExprKind::Field(object, class, i) => {
                let v = self.expr(object);
                let name = self.g.class(*class).fields[*i as usize].name;
                let member = Member::Field(*class, *i);
                let (c, stable) = if self.g.program.types.is_struct(object.ty) {
                    (self.g.part(&v.c, member), v.stable)
                } else {
                    let v = self.not_null(v, object, &format!("cannot read `{name}`"));
                    (self.g.member(&v.c, member), false)
                };
                if self.is_volatile(e) {
                    return self.read_volatile(&c, e);
                }
                Val { c, stable }
            }
            ExprKind::Deref(p) => {
                let ty = p.ty;
                let p = self.expr(p);
                let c = self.g.pointee(&p.c, ty);
                match self.is_volatile(e) {
                    true => self.store(&c, e.ty),
                    false => Val { c, stable: false },
                }
            }
            ExprKind::AddrOf(place) => self.address(place),
            ExprKind::Copy(value) => {
                let v = self.expr(value);
                self.keep(v, value.ty)
            }
            ExprKind::Index(a, i) if self.g.program.types.fixed(a.ty).is_some() => {
                let c = self.element_in_place(a, i, "read");
                match self.is_volatile(e) {
                    true => self.read_volatile(&c, e),
                    false => Val { c, stable: false },
                }
            }
            ExprKind::ToArray(from) => {
                let from_place = self.in_place(from, "read");
                self.to_array(e.ty, from.ty, &from_place)
            }
            ExprKind::Index(a, i) => {
                let [av, iv] = self.operands([a, i]);
                let (av, iv) = self.check_index((a, av), (i, iv));
                Val { c: self.element(e.ty, &av.c, &iv.c), stable: false }
            }
            ExprKind::ArrayLength(a) if self.g.program.types.fixed(a.ty).is_some() => {
                self.in_place(a, "read");
                let (_, n) = self.g.program.types.fixed(a.ty).unwrap();
                Val::stable(n.to_string())
            }
            ExprKind::ArrayLength(a) => {
                let v = self.expr(a);
                let v = self.not_null(v, a, "cannot read `length`");
                match &a.kind {
                    ExprKind::Local(id) if self.has_length(*id) => {
                        Val { c: self.length(*id), stable: v.stable }
                    }
                    _ => Val { c: format!("EER_LENGTH({})", v.c), stable: v.stable },
                }
            }
            ExprKind::New(new) => self.new_object(new),
            ExprKind::NewArray(lengths) => self.new_array(e.ty, lengths),
            ExprKind::ArrayLit(items) => self.array_literal(e.ty, items),
            ExprKind::Assign(place, value) => self.assign(place, value),
            ExprKind::OpAssign { op, place, value, compute, old } => {
                self.op_assign(*op, place, value, *compute, *old)
            }
            ExprKind::Call(callee, args) => {
                if let Some(class) = self.g.on_stack.calls.get(&args.as_ptr()).filter(|c| self.g.is_small(**c)) {
                    let (s, object) = (self.g.struct_name(*class), self.new_temp());
                    self.emit(format!("struct {s} {object};"));
                    self.place = Some(format!("&{object}"));
                }
                let c = self.call(callee, args, e.ty);
                if e.ty == Ty::VOID {
                    self.emit(format!("{c};"));
                    return Val::stable("");
                }
                self.store(&c, e.ty)
            }
            ExprKind::Concat(parts) => {
                let list = self.parts(parts);
                let n = parts.len();
                self.store(&format!("eer_concat((EerPart[]) {{{list}}}, {n})"), Ty::STRING)
            }
            ExprKind::Print(parts, sep, end) => {
                self.print(parts, sep.as_deref(), end.as_deref());
                Val::stable("")
            }
            ExprKind::Block(stmts, value) => {
                self.stmts(stmts);
                self.expr(value)
            }
            ExprKind::ChangesThis(_) => unreachable!("it is only the condition of an `if`"),
        }
    }

    /// Makes sure that a static field has its value.
    fn ready(&mut self, id: GlobalId) {
        let Some(init) = self.g.program.globals[id.0 as usize].init else { return };
        // Code of the class itself only runs once its fields are being set.
        let class = self.g.program.inits[init.0 as usize].class;
        if class.is_none() || class != self.func.class {
            self.require(init);
        }
    }

    /// Evaluates operands from left to right. If a later one runs statements, the values
    /// before it are stored first, so that those statements cannot change them.
    fn list(&mut self, exprs: &[&Expr]) -> Vec<Val> {
        let mut vals: Vec<(Val, Ty)> = Vec::new();
        for e in exprs {
            let (statements, v) = self.capture(|g| g.expr(e));
            if !statements.is_empty() {
                for (val, ty) in &mut vals {
                    *val = self.keep(val.clone(), *ty);
                }
                self.out.push_str(&statements);
            }
            vals.push((v, e.ty));
        }
        vals.into_iter().map(|(v, _)| v).collect()
    }

    fn operands<const N: usize>(&mut self, exprs: [&Expr; N]) -> [Val; N] {
        self.list(&exprs).try_into().expect("one value for each operand")
    }

    fn binary(&mut self, op: BinOp, a: Val, b: Val, ty: Ty, divisor: Option<&Const>) -> Val {
        let stable = a.stable && b.stable;
        let (l, r) = (&a.c, &b.c);
        let text = |op: &str| Val { c: format!("({l} {op} {r})"), stable };
        if ty == Ty::STRING && matches!(op, BinOp::Eq | BinOp::Ne) && l != "NULL" && r != "NULL" {
            let not = if op == BinOp::Ne { "!" } else { "" };
            return Val { c: format!("{not}eer_string_equals({l}, {r})"), stable };
        }
        let Some(int) = ty.int_ty() else {
            if op == BinOp::Rem {
                let f = if ty == Ty::FLOAT { "eer_fmodf" } else { "eer_fmod" };
                return Val { c: format!("{f}({l}, {r})"), stable };
            }
            return text(op.text());
        };
        let bits = int.bits;
        let (signed, unsigned) = (format!("i{bits}"), format!("u{bits}"));
        match op {
            BinOp::Div | BinOp::Rem => {
                // Only an unknown divisor can be zero, or be -1 and overflow.
                if matches!(divisor, Some(Const::Int(v)) if *v != 0 && *v != -1) {
                    return text(op.text());
                }
                let f = if op == BinOp::Div { "div" } else { "rem" };
                let t = if int.signed { signed } else { unsigned };
                self.store(&format!("eer_{f}_{t}({l}, {r})"), ty)
            }
            // The hardware ignores the high bits of a shift count, and so does Java.
            BinOp::Shl | BinOp::Shr => {
                let c = format!("({l} {} ({r} & {}))", op.text(), bits - 1);
                Val { c, stable }
            }
            BinOp::UShr => {
                let c = format!("(({}) (({unsigned}) {l} >> ({r} & {})))", self.g.cty(ty), bits - 1);
                Val { c, stable }
            }
            _ => text(op.text()),
        }
    }

    /// Two numbers that can be `null` are equal if both are `null` or both are the same number.
    fn boxed_equality(&mut self, op: BinOp, a: &Expr, b: &Expr) -> Val {
        let not = if op == BinOp::Ne { "!" } else { "" };
        for (value, other) in [(a, b), (b, a)] {
            if other.as_const() == Some(&Const::Null) {
                let v = self.expr(value);
                let v = self.atom(v, value.ty);
                let not = if op == BinOp::Eq { "!" } else { "" };
                return Val { c: format!("({not}{}.present)", v.c), stable: v.stable };
            }
        }
        let [x, y] = self.operands([a, b]);
        let (x, y) = (self.atom(x, a.ty), self.atom(y, b.ty));
        let c = format!(
            "{not}({0}.present == {1}.present && (!{0}.present || {0}.value == {1}.value))",
            x.c, y.c
        );
        Val { c: format!("({c})"), stable: x.stable && y.stable }
    }

    /// Converts between number types.
    fn cast(&mut self, c: &str, from: Ty, to: Ty) -> String {
        if from.is_floating() {
            if let Some(int) = to.int_ty() {
                // Out-of-range values are undefined in C but defined in Java.
                // Small types and `char` go through `int`.
                let through_int = int.bits < 32 || to == Ty::CHAR;
                let sign = if int.signed || through_int { "i" } else { "u" };
                let wide = if int.bits == 64 { 64 } else { 32 };
                let value = format!("eer_f64_to_{sign}{wide}({c})");
                if through_int {
                    return format!("(({}) {value})", self.g.cty(to));
                }
                return value;
            }
        }
        format!("(({}) {c})", self.g.cty(to))
    }

    // ----- calls -----

    fn call(&mut self, callee: &Callee, args: &[Expr], ret: Ty) -> String {
        let place = self.place.take();
        let version = self.g.on_stack.versions.get(&args.as_ptr()).filter(|f| self.g.struct_of_method(**f).is_none());
        let callee = &version.map_or(*callee, |f| Callee::Func(*f));
        let exprs: Vec<&Expr> = args.iter().collect();
        let mut vals = self.list(&exprs);
        let (Callee::Func(f) | Callee::Virtual(f)) = callee;
        let f = &self.g.program.funcs[f.0 as usize];
        // The runtime relies on getting objects.
        let is_runtime = matches!(f.linkage, Linkage::Runtime(_));
        for i in 0..args.len() {
            let is_struct = self.g.program.types.is_ptr(f.params[i.min(f.params.len() - 1)]);
            if (i == 0 && f.has_this && !is_struct) || (is_runtime && self.g.program.types.is_ref(f.params[i])) {
                let name = f.name.rsplit('.').next().unwrap_or(&f.name);
                let action = format!("cannot call `{}`", name.trim_start_matches('$'));
                vals[i] = self.not_null(vals[i].clone(), &args[i], &action);
            }
        }
        let vals: Vec<String> = vals.into_iter().map(|v| v.c).collect();
        self.place = place;
        self.receiver = args.first().map(|a| a.ty);
        self.call_text(callee, &vals, ret)
    }

    /// The C code of a call whose object is not `null`.
    fn call_text(&mut self, callee: &Callee, args: &[String], ret: Ty) -> String {
        let mut list = args.join(", ");
        let receiver = self.receiver.take();
        let f = match callee {
            Callee::Func(f) => *f,
            Callee::Virtual(f) => match self.g.live.dispatch.get(f) {
                Some(Dispatch::One(version)) => {
                    if let Some(c) = self.g.struct_of_method(*version) {
                        // The object holds the struct that the method works on.
                        let this = format!("&{}", self.g.held(&args[0], c));
                        list = [&[this], &args[1..]].concat().join(", ");
                    }
                    *version
                }
                Some(Dispatch::Slot(slot)) => {
                    let (slot, program) = (*slot, self.g.program);
                    let func = &program.funcs[f.0 as usize];
                    let params: Vec<String> = func.params.iter().map(|p| self.g.cty(*p)).collect();
                    let (ret, params) = (self.g.cty(ret), params.join(", "));
                    let usual = receiver.and_then(|ty| self.g.live.usual(program, *f, ty));
                    let mut args = args.to_vec();
                    if usual.is_some() {
                        // They are written twice, so nested calls must not grow with each level.
                        for (arg, ty) in args.iter_mut().zip(&func.params) {
                            if !is_atom(arg) {
                                *arg = self.store(arg, *ty).c;
                            }
                        }
                    }
                    let (this, list) = (&args[0], args.join(", "));
                    let any = format!("(({ret} (*)({params})) EER_TYPE({this})->methods[{slot}])({list})");
                    let Some((class, version)) = usual else { return any };
                    let class = self.g.descriptor(self.g.class(class).ty);
                    let version = self.g.func_name(version);
                    return format!("(EER_LIKELY(EER_TYPE({this}) == &{class}) ? {version}({list}) : {any})");
                }
                Some(Dispatch::Never) | None => {
                    self.emit("__builtin_unreachable();");
                    return if ret == Ty::VOID { "(void) 0".into() } else { self.zero(ret) };
                }
            },
        };
        match self.place.take() {
            Some(place) => format!("{}({place}, {list})", self.g.maker_name(f)),
            None => format!("{}({list})", self.g.func_name(f)),
        }
    }

    // ----- objects -----

    fn new_object(&mut self, new: &New) -> Val {
        let class = self.g.class(new.class);
        if class.lambda.is_some() && class.captures.is_empty() {
            // It holds nothing, so one object is enough.
            return Val::stable(self.g.singleton(new.class));
        }
        let place = self.place.take();
        let mut exprs: Vec<&Expr> = new.presets.iter().map(|(_, _, e)| e).collect();
        exprs.extend(&new.args);
        let vals = self.list(&exprs);
        if self.g.program.types.is_struct(class.ty) {
            return self.new_struct(new, class.ty, vals);
        }
        let (s, d) = (self.g.struct_name(new.class), self.g.descriptor(class.ty));
        let t = if let Some(place) = place {
            self.emit(format!("*(struct {s}*) {place} = (struct {s}) {{&{d}}};"));
            Val::stable(place)
        } else if self.g.on_stack.objects.contains(&std::ptr::from_ref(new)) && self.g.is_small(new.class) {
            let object = self.new_temp();
            self.emit(format!("struct {s} {object} = {{&{d}}};"));
            self.store(&format!("&{object}"), class.ty)
        } else {
            self.store(&format!("eer_new(&{d}, sizeof(struct {s}))"), class.ty)
        };
        for ((class, field, _), v) in new.presets.iter().zip(&vals) {
            let field = self.g.member(&t.c, Member::Field(*class, *field));
            self.emit(format!("{field} = {};", v.c));
        }
        for (class, slot, local) in &new.captures {
            let field = self.g.member(&t.c, Member::Capture(*class, *slot));
            // A method of a struct only has the address of `this`.
            let types = &self.g.program.types;
            let captured = self.g.class(*class).captures[*slot as usize].ty;
            let is_address = types.is_struct(captured) && types.is_ptr(self.body.local(*local).ty);
            let address = format!("{}{}", if is_address { "" } else { "&" }, self.local(*local));
            match !self.g.is_shared(self.body.local(*local)) && self.g.has_text(captured) {
                true => {
                    let copy = self.g.copy_function(captured);
                    self.emit(format!("{field} = {copy}({address});"));
                }
                false => self.emit(format!("{field} = {}{};", if is_address { "*" } else { "" }, self.local(*local))),
            }
        }
        if let Some(f) = new.constructor {
            let mut args = vec![t.c.clone()];
            args.extend(vals[new.presets.len()..].iter().map(|v| v.c.clone()));
            let call = self.call_text(&Callee::Func(f), &args, Ty::VOID);
            self.emit(format!("{call};"));
        }
        if let Some(f) = new.after {
            let call = self.call_text(&Callee::Func(f), &[t.c.clone()], Ty::VOID);
            self.emit(format!("{call};"));
        }
        t
    }

    /// A struct starts with zeros, and then its constructor runs.
    fn new_struct(&mut self, new: &New, ty: Ty, vals: Vec<Val>) -> Val {
        let t = self.new_temp();
        self.emit(format!("{} {t} = {{0}};", self.g.cty(ty)));
        if let Some(f) = new.constructor {
            let mut args = vec![format!("&{t}")];
            args.extend(vals.into_iter().map(|v| v.c));
            let call = self.call_text(&Callee::Func(f), &args, Ty::VOID);
            self.emit(format!("{call};"));
        }
        Val::stable(t)
    }

    /// Puts a number or a struct into an object.
    fn make_box(&mut self, a: &Expr, to: Ty) -> Val {
        let v = self.expr(a);
        let class = self.g.program.types.class_of(to).expect("a wrapper class");
        let (s, d) = (self.g.object_type(class), self.g.descriptor(to));
        let object = format!("eer_new(&{d}, sizeof({s}))");
        if self.g.program.types.is_value(a.ty) {
            let v = self.atom(v, a.ty);
            let t = self.store(&object, to);
            self.emit(format!("{} = {};", self.g.held(&t.c, class), v.c));
            return t;
        }
        let v = self.atom(v, a.ty);
        let t = self.store("NULL", to);
        let (exists, value) = match self.g.program.types.is_ptr(a.ty) {
            true => (v.c.clone(), v.c),
            false => (format!("{}.present", v.c), format!("{}.value", v.c)),
        };
        self.emit(format!("if ({exists}) {{"));
        self.nested(|g| {
            g.emit(format!("{} = {object};", t.c));
            g.emit(format!("{} = {value};", g.g.held(&t.c, class)));
        });
        self.emit("}");
        t
    }

    fn new_array(&mut self, ty: Ty, lengths: &[Expr]) -> Val {
        let exprs: Vec<&Expr> = lengths.iter().collect();
        let vals = self.list(&exprs);
        if let [n] = &vals[..] {
            let d = self.g.descriptor(ty);
            if lengths[0].as_const() == Some(&Const::Int(0)) {
                // Nobody can write into it, so one for all is enough.
                return Val::stable(self.g.empty_array(ty));
            }
            return self.store(&format!("eer_make_array(&{d}, {})", n.c), ty);
        }
        let mut types = Vec::new();
        let mut level = ty;
        for _ in lengths {
            types.push(format!("&{}", self.g.descriptor(level)));
            level = self.g.program.types.elem(level).unwrap_or(level);
        }
        let n = vals.len();
        let vals: Vec<String> = vals.into_iter().map(|v| v.c).collect();
        let (types, vals) = (types.join(", "), vals.join(", "));
        let call = format!("eer_make_arrays((const EerType*[]) {{{types}}}, (i32[]) {{{vals}}}, {n})");
        self.store(&call, ty)
    }

    /// Where an array is stored that is no object of its own.
    fn in_place(&mut self, array: &Expr, purpose: &str) -> String {
        if array.is_place(&self.g.program.types) {
            return self.place(array, purpose);
        }
        let v = self.expr(array);
        self.store(&v.c, array.ty).c
    }

    fn element_in_place(&mut self, array: &Expr, index: &Expr, purpose: &str) -> String {
        let (_, n) = self.g.program.types.fixed(array.ty).expect("an array in place");
        let place = self.in_place(array, purpose);
        let i = self.expr(index);
        // The checker has looked at constant ones.
        if index.as_const().is_some() {
            return format!("{place}.v[{}]", i.c);
        }
        let i = self.keep(i, index.ty);
        self.emit(format!("if (EER_UNLIKELY((u32) {0} >= {n}u)) eer_throw_index_of({0}, {n});", i.c));
        format!("{place}.v[{}]", i.c)
    }

    /// Copies an array in place, and the rows in it, to the heap.
    fn to_array(&mut self, ty: Ty, from: Ty, place: &str) -> Val {
        let types = &self.g.program.types;
        let ((inner, n), elem) = (types.fixed(from).unwrap(), types.elem(ty).unwrap());
        let has_rows = types.fixed(inner).is_some();
        let d = self.g.descriptor(ty);
        let t = self.store(&format!("eer_new_array(&{d}, {n})"), ty);
        if !has_rows {
            self.emit(format!("__builtin_memcpy(EER_DATA({}), (const void*) &{place}, sizeof {place});", t.c));
            if self.g.has_text(inner) {
                let share = self.g.share_elements(inner);
                self.emit(format!("{share}(EER_DATA({}), {n});", t.c));
            }
            return t;
        }
        let i = self.store("0", Ty::INT);
        self.emit(format!("for (; {0} < {n}; {0}++) {{", i.c));
        let row = self.to_array(elem, inner, &format!("{place}.v[{}]", i.c));
        self.emit(format!("{} = {};", self.element(elem, &t.c, &i.c), row.c));
        self.emit("}");
        t
    }

    fn array_literal(&mut self, ty: Ty, items: &[Expr]) -> Val {
        if self.g.program.types.fixed(ty).is_some() {
            let exprs: Vec<&Expr> = items.iter().collect();
            let vals: Vec<String> = self.list(&exprs).into_iter().map(|v| v.c).collect();
            let vals = if vals.is_empty() { "0".into() } else { vals.join(", ") };
            return Val { c: format!("(({}) {{{{{vals}}}}})", self.g.cty(ty)), stable: false };
        }
        let elem = self.g.program.types.elem(ty).expect("an array type");
        let (d, n) = (self.g.descriptor(ty), items.len());
        let exprs: Vec<&Expr> = items.iter().collect();
        let vals = self.list(&exprs);
        let t = self.store(&format!("eer_new_array(&{d}, {n})"), ty);
        if n >= 8 && elem.is_prim() && items.iter().all(|e| e.as_const().is_some()) {
            let vals: Vec<String> = vals.into_iter().map(|v| v.c).collect();
            let table = self.g.table(elem, &vals);
            self.emit(format!("__builtin_memcpy(EER_DATA({}), {table}, sizeof {table});", t.c));
            return t;
        }
        for (i, v) in vals.iter().enumerate() {
            let place = self.element(elem, &t.c, &i.to_string());
            self.emit(format!("{place} = {};", v.c));
        }
        t
    }

    // ----- assignment -----

    /// Stores a value, and keeps the length of an array next to its variable.
    fn write(&mut self, place: &Expr, text: &str, value: &str) {
        if self.is_atomic(place) {
            return self.emit(format!("EER_VOLATILE_SET({text}, {value});"));
        }
        self.emit(format!("{text} = {value};"));
        if let ExprKind::Local(id) = place.kind {
            if self.has_length(id) {
                self.emit(format!("{} = eer_len({text});", self.length(id)));
            }
            self.changed(id);
        }
    }

    /// Works out where a value is stored. What is returned can be read and written many times.
    /// `purpose` is for the message if there is no object there.
    fn place(&mut self, e: &Expr, purpose: &str) -> String {
        match &e.kind {
            ExprKind::Field(object, class, i) if self.g.program.types.is_struct(object.ty) => {
                let object = self.place(object, purpose);
                self.g.part(&object, Member::Field(*class, *i))
            }
            ExprKind::Deref(p) => {
                let v = self.expr(p);
                let v = self.keep(v, p.ty);
                self.g.pointee(&v.c, p.ty)
            }
            ExprKind::Unwrap(a) => {
                let place = self.place(a, purpose);
                self.unwrap(&place, a, e.ty)
            }
            ExprKind::Local(id) => self.variable(*id),
            ExprKind::Global(id) => {
                self.ready(*id);
                self.g.global_name(*id)
            }
            ExprKind::Field(object, class, i) => {
                let v = self.expr(object);
                let name = self.g.class(*class).fields[*i as usize].name;
                let v = self.not_null(v, object, &format!("cannot {purpose} `{name}`"));
                let v = self.keep(v, object.ty);
                self.g.member(&v.c, Member::Field(*class, *i))
            }
            ExprKind::Index(a, i) if self.g.program.types.fixed(a.ty).is_some() => {
                self.element_in_place(a, i, purpose)
            }
            ExprKind::Index(a, i) => {
                let [av, iv] = self.operands([a, i]);
                let (av, iv) = self.check_index((a, av), (i, iv));
                let (av, iv) = (self.keep(av, a.ty), self.keep(iv, i.ty));
                self.element(e.ty, &av.c, &iv.c)
            }
            other => unreachable!("not a place: {other:?}"),
        }
    }

    /// The address of a place, or of a copy of any other value.
    fn address(&mut self, e: &Expr) -> Val {
        if let ExprKind::Deref(p) = &e.kind {
            return self.expr(p);
        }
        if e.is_place(&self.g.program.types) {
            let place = self.place(e, "use");
            return Val::stable(format!("(&{place})"));
        }
        let v = self.expr(e);
        // The caller may change what is there.
        let t = self.store(&v.c, e.ty);
        Val::stable(format!("(&{})", t.c))
    }

    /// The value in something that can be `null`, which stops the program if it is that.
    fn unwrap(&mut self, c: &str, e: &Expr, to: Ty) -> String {
        let purpose = if to.is_prim() { " as a number" } else { "" };
        let what = format!("cannot use {}{purpose} because it is null", self.quote(e.span));
        let what = names::c_string(what.as_bytes());
        self.emit(format!("if (EER_UNLIKELY(!{c}.present)) eer_throw_null({what});"));
        format!("{c}.value")
    }

    fn assign(&mut self, place: &Expr, value: &Expr) -> Val {
        let types = &self.g.program.types;
        let (p, v) = match &place.kind {
            // The object and the index are worked out before the value, but checked after it.
            ExprKind::Field(object, class, i) if !types.is_struct(object.ty) => {
                let [o, v] = self.operands([object, value]);
                let name = self.g.class(*class).fields[*i as usize].name;
                let o = self.not_null(o, object, &format!("cannot change `{name}`"));
                (self.g.member(&o.c, Member::Field(*class, *i)), v)
            }
            ExprKind::Index(a, i) if types.elem(a.ty).is_some() => {
                let [av, iv, v] = self.operands([a, i, value]);
                let (av, iv) = self.check_index((a, av), (i, iv));
                if self.g.live.shared_elems.contains(&place.ty) && !matches!(value.kind, ExprKind::Const(_)) {
                    let v = self.atom(v, place.ty);
                    self.emit(format!("eer_check_store({}, {});", av.c, v.c));
                    (self.element(place.ty, &av.c, &iv.c), v)
                } else {
                    (self.element(place.ty, &av.c, &iv.c), v)
                }
            }
            _ => {
                let p = self.place(place, "change");
                (p, self.expr(value))
            }
        };
        let v = if self.is_volatile(place) { self.keep(v, place.ty) } else { v };
        self.write(place, &p, &v.c);
        if v.stable && is_atom(&v.c) {
            return v;
        }
        Val { c: p, stable: false }
    }

    /// Whether each access to a place has to happen exactly as it is written.
    fn is_volatile(&self, place: &Expr) -> bool {
        crate::check::is_volatile(place, &self.g.program.classes, &self.g.program.globals, &self.g.program.types)
    }

    /// Whether other threads must never see an access to a place half done, and see it in the same
    /// order as other ones: a `volatile` field of a class, unless it holds a struct.
    fn is_atomic(&self, place: &Expr) -> bool {
        let types = &self.g.program.types;
        let is_shared = match &place.kind {
            ExprKind::Field(object, ..) => !types.is_struct(object.ty),
            ExprKind::Global(_) => true,
            _ => false,
        };
        is_shared
            && self.is_volatile(place)
            && !matches!(types.kind(place.ty), TyKind::Struct(_) | TyKind::Boxed(_) | TyKind::Fixed(..))
    }

    fn read_volatile(&mut self, c: &str, place: &Expr) -> Val {
        match self.is_atomic(place) {
            true => self.store(&format!("EER_VOLATILE_GET({c})"), place.ty),
            false => self.store(c, place.ty),
        }
    }

    fn op_assign(&mut self, op: BinOp, place: &Expr, value: &Expr, compute: Ty, old: bool) -> Val {
        let ty = place.ty;
        let p = self.place(place, "change");
        let before = match self.is_atomic(place) {
            true => self.read_volatile(&p, place),
            false => Val { c: p.clone(), stable: false },
        };
        let (statements, v) = self.capture(|g| g.expr(value));
        // The old value is read before the right side runs: `x += x++`.
        let mut before = if statements.is_empty() { before } else { self.keep(before, ty) };
        self.out.push_str(&statements);
        if old {
            before = self.keep(before, ty);
        }
        let result = if ty == Ty::STRING {
            let left = format!("EER_PART_STRING({})", before.c);
            let right = self.part_of(&v.c, value.ty);
            self.store(&format!("eer_concat((EerPart[]) {{{left}, {right}}}, 2)"), Ty::STRING)
        } else {
            let left = if ty == compute { before.c.clone() } else { self.cast(&before.c, ty, compute) };
            let left = Val { c: left, stable: before.stable };
            let r = self.binary(op, left, v, compute, value.as_const());
            if ty == compute {
                r
            } else {
                Val { c: self.cast(&r.c, compute, ty), ..r }
            }
        };
        let result = if self.is_volatile(place) { self.store(&result.c, ty) } else { Val { stable: false, ..result } };
        self.write(place, &p, &result.c);
        if old {
            before
        } else if result.stable {
            result
        } else {
            Val { c: p, stable: false }
        }
    }

    // ----- text -----

    fn print(&mut self, parts: &[Expr], sep: Option<&Expr>, end: Option<&Expr>) {
        let mut all: Vec<&Expr> = parts.iter().collect();
        all.extend(sep);
        all.extend(end);
        let mut vals = self.list(&all).into_iter();
        let mut list = Vec::new();
        for p in parts {
            let v = vals.next().unwrap();
            list.push(self.part_of(&v.c, p.ty));
        }
        let sep = if sep.is_some() { vals.next().unwrap().c } else { "NULL".into() };
        let end = if end.is_some() { vals.next().unwrap().c } else { "NULL".into() };
        let n = list.len();
        if n == 0 {
            self.emit(format!("eer_print(NULL, 0, {sep}, {end});"));
        } else {
            let list = list.join(", ");
            self.emit(format!("eer_print((EerPart[]) {{{list}}}, {n}, {sep}, {end});"));
        }
    }

    fn parts(&mut self, parts: &[Expr]) -> String {
        let exprs: Vec<&Expr> = parts.iter().collect();
        let vals = self.list(&exprs);
        let mut list = Vec::new();
        for (v, p) in vals.iter().zip(parts) {
            list.push(self.part_of(&v.c, p.ty));
        }
        list.join(", ")
    }

    fn part(&mut self, e: &Expr) -> String {
        let v = self.expr(e);
        self.part_of(&v.c, e.ty)
    }

    /// Wraps a value so that the runtime knows how to print it.
    fn part_of(&mut self, c: &str, ty: Ty) -> String {
        if let Some(prim) = self.g.program.types.unboxed(ty) {
            let v = self.atom(Val::stable(c), ty);
            let value = self.part_of(&format!("{}.value", v.c), prim);
            return format!("({}.present ? (EerPart) {value} : (EerPart) EER_PART_STRING(NULL))", v.c);
        }
        let kind = match ty {
            Ty::BOOL => "BOOL",
            Ty::CHAR => "CHAR",
            Ty::FLOAT => "FLOAT",
            Ty::DOUBLE => "DOUBLE",
            Ty::ULONG => "ULONG",
            _ if ty.is_integral() => "LONG",
            _ => "STRING",
        };
        format!("EER_PART_{kind}({c})")
    }
}

impl Gen<'_> {
    /// The class whose objects keep the captured variables of a function. For a lambda that is
    /// the class made for it; for a method it is the class of `this`.
    fn capture_class(&self, f: FuncId, this: Ty) -> ClassId {
        self.lambda_classes.get(&f).copied().or_else(|| self.program.types.class_of(this)).unwrap()
    }
}
