//! The code of one function.
//!
//! C leaves the order in which operands are evaluated open; Eer does not. So everything that
//! has an effect or can fail becomes a statement of its own, in order. What is left of an
//! expression is a C expression that only reads values, and can stand anywhere.

use super::{is_atom, names, Gen};
use crate::ast::BinOp;
use crate::ir::*;
use crate::types::Ty;
use std::collections::HashSet;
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
    g: &'g mut Gen<'a>,
    locals: &'g [Local],
    out: String,
    indent: usize,
    temps: u32,
    /// Targets that some `goto` refers to.
    used_breaks: HashSet<TargetId>,
    used_continues: HashSet<TargetId>,
    last_line: Option<(usize, u32)>,
}

impl<'g, 'a> FnGen<'g, 'a> {
    pub fn new(g: &'g mut Gen<'a>, locals: &'g [Local]) -> Self {
        FnGen {
            g,
            locals,
            out: String::new(),
            indent: 1,
            temps: 0,
            used_breaks: HashSet::new(),
            used_continues: HashSet::new(),
            last_line: None,
        }
    }

    pub fn function(mut self, body: &Body, _ret: Ty) -> String {
        self.stmts(&body.code);
        self.out
    }

    /// Code that stores the value of `init` in a global variable.
    pub fn initializer(mut self, name: &str, init: &Expr) -> String {
        self.indent = 2;
        let v = self.expr(init);
        self.emit(format!("{name} = {};", v.c));
        self.out
    }

    // ----- output -----

    fn emit(&mut self, line: impl AsRef<str>) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(line.as_ref());
        self.out.push('\n');
    }

    /// Tells the C compiler which Eer line the next statement comes from.
    fn line(&mut self, s: &Stmt) {
        let (line, file) = self.g.position(s.span);
        if self.last_line != Some((line, s.span.file)) {
            self.last_line = Some((line, s.span.file));
            let _ = writeln!(self.out, "#line {line} {}", names::c_string(file.as_bytes()));
        }
    }

    /// Runs `f` and returns the statements it emitted separately.
    fn capture<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> (String, T) {
        let before = std::mem::take(&mut self.out);
        let result = f(self);
        (std::mem::replace(&mut self.out, before), result)
    }

    fn nested(&mut self, f: impl FnOnce(&mut Self)) {
        self.indent += 1;
        f(self);
        self.indent -= 1;
    }

    fn new_temp(&mut self) -> String {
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

    fn local(&self, id: LocalId) -> String {
        names::local(&self.locals[id.0 as usize], id)
    }

    // ----- statements -----

    fn stmts(&mut self, list: &[Stmt]) {
        for s in list {
            self.stmt(s);
        }
    }

    fn block(&mut self, list: &[Stmt]) {
        self.nested(|g| g.stmts(list));
    }

    fn stmt(&mut self, s: &Stmt) {
        self.line(s);
        match &s.kind {
            StmtKind::Expr(e) => self.effect(e),
            StmtKind::Let(id, init) => {
                let ty = self.g.cty(self.locals[id.0 as usize].ty);
                let name = self.local(*id);
                match init {
                    Some(e) => {
                        let v = self.expr(e);
                        self.emit(format!("{ty} {name} = {};", v.c));
                    }
                    None => self.emit(format!("{ty} {name};")),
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
            StmtKind::Loop { target, cond, test_first, step, body, .. } => {
                self.loop_stmt(*target, cond.as_ref(), *test_first, step, body);
            }
            StmtKind::Block(target, body) => {
                self.emit("{");
                self.block(body);
                self.emit("}");
                if let Some(t) = target {
                    self.break_label(*t);
                }
            }
            StmtKind::Break(t) => {
                self.used_breaks.insert(*t);
                self.emit(format!("goto break_{};", t.0));
            }
            StmtKind::Continue(t) => {
                self.used_continues.insert(*t);
                self.emit(format!("goto continue_{};", t.0));
            }
            StmtKind::Return(None) => self.emit("return;"),
            StmtKind::Return(Some(e)) => {
                let v = self.expr(e);
                self.emit(format!("return {};", v.c));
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
    ) {
        self.indent += 1;
        let (before_cond, cond) = self.capture(|g| cond.map_or(Val::stable("true"), |c| g.expr(c)));
        self.indent -= 1;
        if test_first && before_cond.is_empty() {
            self.emit(format!("while ({}) {{", cond.c));
        } else {
            self.emit("for (;;) {");
        }
        if test_first && !before_cond.is_empty() {
            self.out.push_str(&before_cond);
            self.nested(|g| g.emit(format!("if (!({})) break;", cond.c)));
        }
        self.block(body);
        if self.used_continues.contains(&target) {
            self.emit(format!("continue_{}:;", target.0));
        }
        self.nested(|g| {
            for e in step {
                g.effect(e);
            }
        });
        if !test_first {
            self.out.push_str(&before_cond);
            self.nested(|g| g.emit(format!("if (!({})) break;", cond.c)));
        }
        self.emit("}");
        self.break_label(target);
    }

    fn break_label(&mut self, t: TargetId) {
        if self.used_breaks.contains(&t) {
            self.emit(format!("break_{}:;", t.0));
        }
    }

    // ----- expressions -----

    /// Runs an expression whose value nobody needs.
    fn effect(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Call(callee, args) => {
                let c = self.call(callee, args);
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
            ExprKind::Print(parts, sep, end) => self.print(parts, sep.as_deref(), end.as_deref()),
            _ => {
                self.expr(e);
            }
        }
    }

    /// Emits the statements an expression needs and returns its value.
    pub fn expr(&mut self, e: &Expr) -> Val {
        match &e.kind {
            ExprKind::Const(c) => Val::stable(self.g.constant(c, e.ty)),
            ExprKind::Local(id) => {
                let stable = !self.locals[id.0 as usize].mutated;
                Val { c: self.local(*id), stable }
            }
            ExprKind::Global(id) => Val { c: self.g.global_name(*id), stable: false },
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
                let [a, b] = self.operands([a, b]);
                self.binary(*op, a, b, ty, divisor.as_ref())
            }
            ExprKind::And(a, b) | ExprKind::Or(a, b) => {
                let is_and = matches!(e.kind, ExprKind::And(..));
                let a = self.expr(a);
                self.indent += 1;
                let (before, b) = self.capture(|g| g.expr(b));
                self.indent -= 1;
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
                self.indent += 1;
                let (before_a, a) = self.capture(|g| g.expr(a));
                let (before_b, b) = self.capture(|g| g.expr(b));
                self.indent -= 1;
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
            ExprKind::Assign(place, value) => self.assign(place, value),
            ExprKind::OpAssign { op, place, value, compute, old } => {
                self.op_assign(*op, place, value, *compute, *old)
            }
            ExprKind::Call(callee, args) => {
                let c = self.call(callee, args);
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
        if ty == Ty::STRING && matches!(op, BinOp::Eq | BinOp::Ne) {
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

    /// Converts between number types.
    fn cast(&mut self, c: &str, from: Ty, to: Ty) -> String {
        if from.is_floating() {
            if let Some(int) = to.int_ty() {
                // Out-of-range values are undefined in C but defined in Java.
                let sign = if int.signed { "i" } else { "u" };
                let wide = if int.bits == 64 { 64 } else { 32 };
                let sign = if int.bits < 32 { "i" } else { sign };
                let value = format!("eer_f64_to_{sign}{wide}({c})");
                if int.bits < 32 {
                    return format!("(({}) {value})", self.g.cty(to));
                }
                return value;
            }
        }
        format!("(({}) {c})", self.g.cty(to))
    }

    fn call(&mut self, callee: &Callee, args: &[Expr]) -> String {
        let Callee::Func(f) = callee;
        let args: Vec<&Expr> = args.iter().collect();
        let args: Vec<String> = self.list(&args).into_iter().map(|v| v.c).collect();
        format!("{}({})", self.g.func_name(*f), args.join(", "))
    }

    // ----- assignment -----

    /// Works out where a value is stored. What is returned can be read and written many times.
    fn place(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Local(id) => self.local(*id),
            ExprKind::Global(id) => self.g.global_name(*id),
            other => unreachable!("not a place: {other:?}"),
        }
    }

    fn assign(&mut self, place: &Expr, value: &Expr) -> Val {
        let p = self.place(place);
        let v = self.expr(value);
        if v.stable && is_atom(&v.c) {
            self.emit(format!("{p} = {};", v.c));
            return v;
        }
        self.emit(format!("{p} = {};", v.c));
        Val { c: p, stable: false }
    }

    fn op_assign(&mut self, op: BinOp, place: &Expr, value: &Expr, compute: Ty, old: bool) -> Val {
        let ty = place.ty;
        let p = self.place(place);
        let before = Val { c: p.clone(), stable: false };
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
        self.emit(format!("{p} = {};", result.c));
        if old {
            before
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
        let list: Vec<String> = parts.iter().map(|p| {
            let v = vals.next().unwrap();
            self.part_of(&v.c, p.ty)
        }).collect();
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
        let list: Vec<String> =
            vals.iter().zip(parts).map(|(v, p)| self.part_of(&v.c, p.ty)).collect();
        list.join(", ")
    }

    fn part(&mut self, e: &Expr) -> String {
        let v = self.expr(e);
        self.part_of(&v.c, e.ty)
    }

    /// Wraps a value so that the runtime knows how to print it.
    fn part_of(&mut self, c: &str, ty: Ty) -> String {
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
