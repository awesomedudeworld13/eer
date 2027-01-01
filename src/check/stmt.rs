//! Statements.

use super::pattern::Bindings;
use super::*;
use crate::ast::{BinOp, Declarator, ForEach, StmtKind as Ast, VarDecl};
use crate::ir::{Const, Expr, ExprKind, Stmt, StmtKind};
use crate::parser::strip_parens;

impl<'a> Checker<'a> {
    pub(crate) fn stmts(&mut self, list: &[ast::Stmt]) -> Vec<Stmt> {
        let mut out = Vec::new();
        let mut dead = false;
        for s in list {
            if !self.cx().flow.live && !matches!(s.kind, Ast::Empty) {
                if !dead {
                    self.report(
                        Diagnostic::error(s.span, "this can never run")
                            .help("the code before it always leaves this block"),
                    );
                }
                // Look for other mistakes in it all the same.
                dead = true;
                self.cx().flow.live = true;
            }
            self.stmt(s, None, &mut out);
        }
        if dead {
            self.cx().flow.live = false;
        }
        out
    }

    pub(crate) fn block(&mut self, b: &ast::Block) -> Vec<Stmt> {
        self.scoped(|c| c.stmts(&b.stmts))
    }

    /// Checks the body of an `if` or a loop, which has its own scope even without braces.
    /// `names` come from patterns in the condition.
    pub(crate) fn body(&mut self, s: &ast::Stmt, names: &[(Sym, LocalId)]) -> Vec<Stmt> {
        self.scoped(|c| {
            c.bind(names);
            let mut out = Vec::new();
            c.stmt(s, None, &mut out);
            out
        })
    }

    pub(crate) fn stmt(&mut self, s: &ast::Stmt, label: Option<Sym>, out: &mut Vec<Stmt>) {
        let span = s.span;
        self.cx().reported_unsafe = false;
        let kind = match &s.kind {
            Ast::Empty => return,
            Ast::Expr(e) => StmtKind::Expr(self.effect(e)),
            Ast::Var(decl) => return self.local_var(decl, out),
            Ast::Block(b) => StmtKind::Block(None, self.block(b)),
            Ast::Unsafe(b) => {
                self.cx().unsafe_depth += 1;
                let body = self.block(b);
                self.cx().unsafe_depth -= 1;
                StmtKind::Block(None, body)
            }
            Ast::If { cond, then, els } => {
                let (cond, names) = self.condition(cond);
                let before = self.cx().flow.clone();
                let then = self.body(then, &names.if_true);
                let after_then = std::mem::replace(&mut self.cx().flow, before);
                let els = els.as_ref().map_or(Vec::new(), |e| self.body(e, &names.if_false));
                let after_else = std::mem::take(&mut self.cx().flow);
                // `if (!(shape instanceof Circle c)) return;` makes `c` known after it.
                if !after_then.live {
                    self.bind(&names.if_false);
                }
                if !after_else.live {
                    self.bind(&names.if_true);
                }
                self.cx().flow = after_then.join(after_else);
                StmtKind::If(cond, then, els)
            }
            Ast::While { cond, body } => {
                let target = self.push_target(label, true);
                let (cond, names) = self.condition(cond);
                let after_cond = self.cx().flow.clone();
                let body = self.body(body, &names.if_true);
                if self.cx().targets.last().unwrap().breaks.is_none() {
                    self.bind(&names.if_false);
                }
                self.end_loop(&cond, after_cond);
                StmtKind::Loop {
                    target,
                    cond: Some(cond),
                    test_first: true,
                    step: Vec::new(),
                    body,
                    fresh: Vec::new(),
                }
            }
            Ast::Repeat { count, body } => {
                if self.files[self.env.file].is_java {
                    self.error(Span { hi: span.lo + "repeat".len() as u32, ..span }, "`repeat` is not Java");
                }
                let at = count.span;
                let times = self.expr(count, Some(Ty::INT));
                let ty = if self.types.unboxed(times.ty).unwrap_or(times.ty) == Ty::LONG { Ty::LONG } else { Ty::INT };
                let times = self.coerce(times, ty);
                let mut code = Vec::new();
                let done = self.store_changing("i", Expr::constant(Const::Int(0), ty, at), &mut code);
                let times = self.store("times", times, &mut code);
                let cond = ExprKind::Binary(BinOp::Lt, Box::new(done.clone()), Box::new(times));
                let cond = Expr::new(cond, Ty::BOOL, at);
                let target = self.push_target(label, true);
                let after_cond = self.cx().flow.clone();
                let body = self.body(body, &[]);
                self.join_continues();
                self.end_loop(&cond, after_cond);
                let step = vec![super::fused::add_to(&done, Expr::constant(Const::Int(1), ty, at))];
                let fresh = Vec::new();
                code.push(Stmt { kind: StmtKind::Loop { target, cond: Some(cond), test_first: true, step, body, fresh }, span });
                StmtKind::Block(None, code)
            }
            Ast::DoWhile { body, cond } => {
                let target = self.push_target(label, true);
                let body = self.body(body, &[]);
                self.join_continues();
                let (cond, _) = self.condition(cond);
                let after_cond = self.cx().flow.clone();
                self.end_loop(&cond, after_cond);
                StmtKind::Loop {
                    target,
                    cond: Some(cond),
                    test_first: false,
                    step: Vec::new(),
                    body,
                    fresh: Vec::new(),
                }
            }
            Ast::For { init, cond, step, body } => {
                let mut code = Vec::new();
                self.scoped(|c| {
                    for s in init {
                        c.stmt(s, None, &mut code);
                    }
                    let fresh = c.cx().scopes.last().unwrap().iter().map(|(_, id)| *id).collect();
                    let target = c.push_target(label, true);
                    let mut names = Bindings::default();
                    let cond = cond.as_ref().map(|e| {
                        let (cond, found) = c.condition(e);
                        names = found;
                        cond
                    });
                    let after_cond = c.cx().flow.clone();
                    let body = c.body(body, &names.if_true);
                    c.join_continues();
                    let step = c.scoped(|c| {
                        c.bind(&names.if_true);
                        step.iter().map(|e| c.effect(e)).collect()
                    });
                    let endless = Expr::constant(Const::Bool(true), Ty::BOOL, span);
                    c.end_loop(cond.as_ref().unwrap_or(&endless), after_cond);
                    code.push(Stmt {
                        kind: StmtKind::Loop { target, cond, test_first: true, step, body, fresh },
                        span,
                    });
                });
                StmtKind::Block(None, code)
            }
            Ast::Labeled(label, inner) => {
                let at = Span { hi: span.lo + label.as_str().len() as u32, ..span };
                self.labels.push((*label, at));
                self.note_use(at, at);
                if self.cx().targets.iter().any(|t| t.label == Some(*label)) {
                    self.error(span, format!("the label `{label}` is already in use here"));
                }
                if matches!(
                    inner.kind,
                    Ast::While { .. } | Ast::DoWhile { .. } | Ast::Repeat { .. } | Ast::For { .. } | Ast::ForEach(_)
                ) {
                    return self.stmt(inner, Some(*label), out);
                }
                let target = self.push_target(Some(*label), false);
                let body = self.body(inner, &[]);
                let t = self.cx().targets.pop().unwrap();
                if let Some(breaks) = t.breaks {
                    let flow = std::mem::take(&mut self.cx().flow);
                    self.cx().flow = flow.join(breaks);
                }
                StmtKind::Block(Some(target), body)
            }
            Ast::Break(label) => return self.jump(*label, true, span, out),
            Ast::Continue(label) => return self.jump(*label, false, span, out),
            Ast::Return(value) => {
                let kind = self.return_stmt(value.as_ref(), span);
                self.cx().flow.live = false;
                kind
            }
            Ast::Assert { cond, message } => {
                let text = self.sources.text_of(strip_parens(cond).span);
                let text = Rc::from(text.split_whitespace().collect::<Vec<_>>().join(" "));
                let (cond, names) = self.condition(cond);
                let message = message.as_ref().map(|m| {
                    let value = self.expr(m, None);
                    self.text_part(value)
                });
                self.bind(&names.if_true);
                StmtKind::Assert { cond, text, message }
            }
            Ast::ForEach(f) => StmtKind::Block(None, self.for_each(f, label, span)),
            Ast::Switch(s) => StmtKind::Block(None, self.switch_stmt(s)),
            Ast::Yield(e) => return self.give(e, out),
            Ast::Class(decl) => return self.local_class(decl),
            Ast::Throw(e) => self.throw(e),
            Ast::Try(t) => self.try_stmt(t, span),
            Ast::Asm(asm) => StmtKind::Block(None, self.asm(asm, span)),
            Ast::Synchronized(lock, block) => self.synchronized(Some(lock), block, span),
        };
        out.push(Stmt { kind, span });
    }

    /// Checks an expression whose value nobody sees.
    pub(crate) fn effect(&mut self, e: &ast::Expr) -> Expr {
        self.is_unused = matches!(&e.kind, ast::ExprKind::Each { .. }) || matches!(&e.kind, ast::ExprKind::Call { callee, .. }
            if matches!(&callee.kind, ast::ExprKind::Name(n) if n.as_str() == "multithread"))
            || matches!(&e.kind, ast::ExprKind::Assign { op: None, .. });
        let mut value = self.expr(e, None);
        // Then `i++` can work like `++i`.
        if let ExprKind::OpAssign { old, .. } = &mut value.kind {
            *old = false;
        }
        value
    }

    // ----- variables -----

    fn local_var(&mut self, decl: &VarDecl, out: &mut Vec<Stmt>) {
        for v in &decl.vars {
            self.declarator(v, decl.is_final, out);
        }
    }

    pub(crate) fn declarator(&mut self, v: &Declarator, is_final: bool, out: &mut Vec<Stmt>) {
        if v.by_ref {
            return self.reference(v, is_final, out);
        }
        let Some(ty) = &v.ty else {
            // `var x = value;`
            let init = match &v.init {
                Some(init) => self.initial_value(init),
                None => {
                    self.report(
                        Diagnostic::error(v.span, format!("`{}` needs a value", v.name))
                            .help("without one, write the type of the variable"),
                    );
                    Expr::error(v.span)
                }
            };
            let id = self.declare_local(v.name, init.ty, is_final, v.span);
            out.push(Stmt { kind: StmtKind::Let(id, Some(init)), span: v.span });
            return;
        };
        let ty = self.resolve_stored_type(ty, true);
        // The variable is in scope in its own value, but has none yet: `int x = x + 1;`.
        let id = self.declare_local(v.name, ty, is_final, v.span);
        self.cx().flow.unset.insert(id);
        let outer = self.cx().initializing.replace(id);
        let mut init = v.init.as_ref().map(|init| self.expr_to(init, ty));
        if init.is_none() && (self.types.fixed(ty).is_some() || self.is_string(ty)) {
            // Its elements begin as zero, like those of every array. A `string` begins empty.
            init = Some(Expr::constant(Const::Null, ty, v.span));
        }
        self.cx().initializing = outer;
        if init.is_some() {
            self.cx().flow.unset.remove(&id);
        }
        if is_final && (ty.is_prim() || ty == Ty::STRING) {
            let value = init.as_ref().and_then(|e| e.as_const().cloned());
            self.cx().info[id.0 as usize].constant = value;
        }
        out.push(Stmt { kind: StmtKind::Let(id, init), span: v.span });
    }

    /// The value of a variable that takes its type from it.
    pub(crate) fn initial_value(&mut self, init: &ast::Expr) -> Expr {
        let value = self.expr(init, None);
        let problem = match value.ty {
            Ty::VOID => {
                self.no_value(value.span, "this gives no value, so it cannot be stored");
                return Expr::error(value.span);
            }
            Ty::NULL => "`null` alone does not say which type the variable has",
            _ => return value,
        };
        self.report(
            Diagnostic::error(value.span, problem).help("write the type instead of `var` or `auto`"),
        );
        Expr::error(value.span)
    }

    /// `for (int x : values)`
    fn for_each(&mut self, f: &ForEach, label: Option<Sym>, span: Span) -> Vec<Stmt> {
        let mut code = Vec::new();
        if let Some((_, _, at)) = f.first.as_ref().filter(|_| self.files[self.env.file].is_java) {
            self.error(*at, "a loop with two variables is not Java");
        }
        // Counts the values for `for (int i, String s : list)`. A map does without it.
        let position = f.first.as_ref().map(|(_, _, at)| {
            let i = self.new_local(Sym::new("position"), Ty::INT, false, *at);
            self.cx().locals[i.0 as usize].mutated = true;
            let zero = Expr::constant(Const::Int(0), Ty::INT, *at);
            code.push(Stmt { kind: StmtKind::Let(i, Some(zero)), span: *at });
            i
        });
        if f.by_ref {
            if let Some(result) = self.for_each_place(f, position, label, span) {
                code.extend(result);
                return code;
            }
        }
        let values = self.expr_part(&f.iter, None);
        let mut values = self.as_string(values);
        let map = self.types.class_of(values.ty).zip(self.special.map);
        let is_map = map.is_some_and(|(c, id)| self.super_instance(c, id).is_some());
        if is_map && f.first.is_some() {
            values = self.call_plain(values, "entrySet");
        }
        if values.ty == Ty::STRING && !self.files[self.env.file].is_java {
            // `for (char c : text)`
            values = self.call_plain(values, "toCharArray");
        }
        let at = values.span;
        if let Some((from, to)) = self.range_of(&values) {
            let i = self.store_changing("i", from, &mut code);
            let to = self.store("to", to, &mut code);
            let cond = ExprKind::Binary(BinOp::Lt, Box::new(i.clone()), Box::new(to));
            let cond = Expr::new(cond, Ty::BOOL, at);
            let step = vec![super::fused::add_to(&i, Expr::constant(Const::Int(1), Ty::INT, at))];
            let (target, body) = self.for_each_body(f, i, position, false, label);
            let kind = StmtKind::Loop { target, cond: Some(cond), test_first: true, step, body, fresh: Vec::new() };
            code.push(Stmt { kind, span });
            return code;
        }
        let local = |id, ty| Expr::new(ExprKind::Local(id), ty, at);
        let store = |id, e| Stmt { kind: StmtKind::Let(id, Some(e)), span: at };
        let fixed = self.types.fixed(values.ty).map(|(elem, _)| elem);
        let is_around = self.neighbors_of(&values).is_some();
        if let Some(elem) = self.types.elem(values.ty).or(fixed).filter(|_| !is_around) {
            let ty = values.ty;
            let array = if fixed.is_some() && values.is_place(&self.types) {
                // Without a copy.
                self.once_place(values, &mut code)
            } else {
                let array = self.new_local(Sym::new("array"), ty, true, at);
                code.push(store(array, values));
                local(array, ty)
            };
            let count = self.new_local(Sym::new("count"), Ty::INT, true, at);
            let i = self.new_local(Sym::new("i"), Ty::INT, false, at);
            self.cx().locals[i.0 as usize].mutated = true;
            let length = ExprKind::ArrayLength(Box::new(array.clone()));
            code.push(store(count, Expr::new(length, Ty::INT, at)));
            code.push(store(i, Expr::constant(Const::Int(0), Ty::INT, at)));
            let index = local(i, Ty::INT);
            let cond = ExprKind::Binary(BinOp::Lt, Box::new(index.clone()), Box::new(local(count, Ty::INT)));
            let cond = Expr::new(cond, Ty::BOOL, at);
            let one = Expr::constant(Const::Int(1), Ty::INT, at);
            let next = ExprKind::OpAssign {
                op: BinOp::Add,
                place: Box::new(index.clone()),
                value: Box::new(one),
                compute: Ty::INT,
                old: false,
            };
            let step = vec![Expr::new(next, Ty::INT, at)];
            let value = ExprKind::Index(Box::new(array), Box::new(index));
            let value = Expr::new(value, elem, at);
            let (target, body) = self.for_each_body(f, value, position, false, label);
            let fresh = Vec::new();
            code.push(Stmt {
                kind: StmtKind::Loop { target, cond: Some(cond), test_first: true, step, body, fresh },
                span,
            });
            return code;
        }
        let class = self.class_for(values.ty);
        let iterable = self.special.iterable;
        let found = class.zip(iterable).and_then(|(c, id)| self.super_instance(c, id));
        if found.is_none() && !is_around {
            if !values.ty.is_error() {
                let shown = self.show(values.ty);
                let mut d = Diagnostic::error(at, format!("`{shown}` cannot be gone through with `for`"))
                    .help("it works on arrays, texts and classes that implement `Iterable`");
                if is_map {
                    d = Diagnostic::error(at, format!("`{shown}` has keys and values, so the loop needs two variables"))
                        .help(format!("write `for (var key, {} : map)`", f.name));
                }
                if values.ty.is_integral() {
                    d = Diagnostic::error(at, "a number cannot be gone through with `for`")
                        .help(format!("to count, write `for (int {0} = 0; {0} < n; {0}++)`", f.name));
                }
                self.report(d);
            }
            self.for_each_body(f, Expr::error(at), None, false, label);
            return code;
        }
        let (cond, value) = self.walk(values, &mut code);
        let (target, body) = self.for_each_body(f, value, position, is_map, label);
        let (step, fresh) = (Vec::new(), Vec::new());
        code.push(Stmt {
            kind: StmtKind::Loop { target, cond: Some(cond), test_first: true, step, body, fresh },
            span,
        });
        code
    }

    /// The body of a `for` loop over values, which starts by naming the current one.
    fn for_each_body(
        &mut self,
        f: &ForEach,
        value: Expr,
        position: Option<LocalId>,
        is_entry: bool,
        label: Option<Sym>,
    ) -> (TargetId, Vec<Stmt>) {
        self.for_each_body_of(label, f.name_span, |c| {
            let mut body = Vec::new();
            let mut value = value;
            match &f.first {
                Some((ty, name, at)) if is_entry => {
                    let entry = c.new_local(Sym::new("entry"), value.ty, true, *at);
                    let place = Expr::new(ExprKind::Local(entry), value.ty, *at);
                    body.push(Stmt { kind: StmtKind::Let(entry, Some(value)), span: *at });
                    let key = c.call_plain(place.clone(), "getKey");
                    c.name_first(ty.as_ref(), *name, key, *at, f.is_final, &mut body);
                    value = c.call_plain(Expr { span: f.name_span, ..place }, "getValue");
                }
                _ => c.name_position(f, position, &mut body),
            }
            let ty = f.ty.as_ref().map_or(value.ty, |t| c.resolve_value_type(t));
            let value = c.coerce(value, ty);
            let id = c.declare_local(f.name, ty, f.is_final || f.by_ref, f.name_span);
            body.push(Stmt { kind: StmtKind::Let(id, Some(value)), span: f.name_span });
            c.stmt(&f.body, None, &mut body);
            body
        })
    }

    /// The first variable of `for (int i, String s : list)`, and the step to the next position.
    pub(crate) fn name_position(&mut self, f: &ForEach, position: Option<LocalId>, body: &mut Vec<Stmt>) {
        let Some((ty, name, at)) = &f.first else { return };
        let place = position.map(|i| Expr::new(ExprKind::Local(i), Ty::INT, *at));
        let value = place.clone().unwrap_or_else(|| Expr::error(*at));
        self.name_first(ty.as_ref(), *name, value, *at, f.is_final, body);
        if let Some(place) = place {
            let one = Expr::constant(Const::Int(1), Ty::INT, *at);
            let (op, place, value) = (BinOp::Add, Box::new(place), Box::new(one));
            let next = ExprKind::OpAssign { op, place, value, compute: Ty::INT, old: false };
            body.push(Stmt { kind: StmtKind::Expr(Expr::new(next, Ty::INT, *at)), span: *at });
        }
    }

    fn name_first(
        &mut self,
        ty: Option<&ast::TypeExpr>,
        name: Sym,
        value: Expr,
        at: Span,
        is_final: bool,
        body: &mut Vec<Stmt>,
    ) {
        let ty = ty.map_or(value.ty, |t| self.resolve_value_type(t));
        let value = self.coerce(value, ty);
        let id = self.declare_local(name, ty, is_final, at);
        body.push(Stmt { kind: StmtKind::Let(id, Some(value)), span: at });
    }

    pub(crate) fn for_each_body_of(
        &mut self,
        label: Option<Sym>,
        span: Span,
        make: impl FnOnce(&mut Self) -> Vec<Stmt>,
    ) -> (TargetId, Vec<Stmt>) {
        let target = self.push_target(label, true);
        // The values may have run out at once.
        let before = self.cx().flow.clone();
        let body = self.scoped(make);
        let unknown = Expr::constant(Const::Bool(false), Ty::BOOL, span);
        self.end_loop(&unknown, before);
        (target, body)
    }

    /// Calls a method without parameters.
    pub(crate) fn call_plain(&mut self, object: Expr, name: &str) -> Expr {
        self.call_known(object, name, Vec::new())
    }

    /// Calls a method for a part of the language that relies on it. The arguments have to have
    /// the right types.
    pub(crate) fn call_known(&mut self, object: Expr, name: &str, args: Vec<Expr>) -> Expr {
        let span = object.span;
        let Some(c) = self.class_for(object.ty) else { return Expr::error(span) };
        let found = self.methods_named(c, Sym::new(name));
        let Some(m) = found.into_iter().find(|m| self.template(*m).ast.params.len() == args.len()) else {
            return Expr::error(span);
        };
        let ret = self.signature(m).ret;
        let (callee, object) = self.callee_on(object, m, Vec::new());
        let mut all = vec![object];
        all.extend(args);
        Expr::new(ExprKind::Call(callee, all), ret, span)
    }

    // ----- jumps and loops -----

    pub(crate) fn new_target(&mut self) -> TargetId {
        self.next_target += 1;
        TargetId(self.next_target - 1)
    }

    pub(crate) fn push_target(&mut self, label: Option<Sym>, is_loop: bool) -> TargetId {
        let id = self.new_target();
        self.cx().targets.push(Target { id, label, is_loop, breaks: None, continues: None, result: None });
        id
    }

    /// Before the step of a `for` or the condition of a `do`: `continue` leads here too.
    fn join_continues(&mut self) {
        let cx = self.cx();
        if let Some(c) = cx.targets.last_mut().unwrap().continues.take() {
            let flow = std::mem::take(&mut cx.flow);
            cx.flow = flow.join(c);
        }
    }

    /// Works out what holds after a loop: its condition was false, or something broke out.
    fn end_loop(&mut self, cond: &Expr, after_cond: Flow) {
        let cx = self.cx();
        let target = cx.targets.pop().unwrap();
        let mut flow = after_cond;
        if cond.as_const() == Some(&Const::Bool(true)) {
            flow.live = false;
        }
        cx.flow = match target.breaks {
            Some(breaks) => flow.join(breaks),
            None => flow,
        };
    }

    pub(crate) fn jump(
        &mut self,
        label: Option<(Sym, Span)>,
        is_break: bool,
        span: Span,
        out: &mut Vec<Stmt>,
    ) {
        if let Some((name, at)) = label {
            if let Some((_, first)) = self.labels.iter().rfind(|l| l.0 == name) {
                self.note_use(at, *first);
            }
        }
        let word = if is_break { "break" } else { "continue" };
        let cx = self.cx();
        let found = cx.targets.iter().rposition(|t| match label {
            Some((label, _)) => t.label == Some(label),
            // Only a named `break` leaves a plain block.
            None => t.is_loop || (is_break && t.label.is_none()),
        });
        if cx.targets[found.unwrap_or(0)..].iter().any(|t| t.result.is_some()) {
            return self.leaves_value(word, span);
        }
        let Some(i) = found else {
            match label {
                Some((label, at)) => self.error(at, format!("there is no label `{label}` around this")),
                None => self.error(span, format!("`{word}` is outside a loop")),
            }
            return;
        };
        if !is_break && !cx.targets[i].is_loop {
            self.error(span, "`continue` needs the label of a loop");
            return;
        }
        self.jump_to(i, is_break, span, out);
    }

    fn leaves_value(&mut self, word: &str, span: Span) {
        self.report(
            Diagnostic::error(span, format!("`{word}` cannot leave a `switch` that gives a value"))
                .help("write `yield value;` to end the case"),
        );
        self.cx().flow.live = false;
    }

    /// Leaves or repeats a target, given by its position.
    pub(crate) fn jump_to(&mut self, i: usize, is_break: bool, span: Span, out: &mut Vec<Stmt>) {
        let cx = self.cx();
        let flow = cx.flow.clone();
        cx.flow.live = false;
        let target = &mut cx.targets[i];
        let states = if is_break { &mut target.breaks } else { &mut target.continues };
        *states = Some(match states.take() {
            Some(other) => other.join(flow),
            None => flow,
        });
        let id = target.id;
        let kind = if is_break { StmtKind::Break(id) } else { StmtKind::Continue(id) };
        out.push(Stmt { kind, span });
    }

    fn return_stmt(&mut self, value: Option<&ast::Expr>, span: Span) -> StmtKind {
        if self.cx().targets.iter().any(|t| t.result.is_some()) {
            self.leaves_value("return", span);
        }
        let Some(ret) = self.cx().ret else {
            // A lambda whose result type depends on what it returns.
            let value = value.map(|e| self.expr(e, None));
            let ty = value.as_ref().map_or(Ty::VOID, |v| v.ty);
            self.cx().returns.push(ty);
            return StmtKind::Return(value);
        };
        match value {
            None => {
                if ret != Ty::VOID && !ret.is_error() {
                    let t = self.show(ret);
                    self.error(span, format!("this function must return a value of type `{t}`"));
                }
                StmtKind::Return(None)
            }
            Some(e) if ret == Ty::VOID => {
                self.expr(e, None);
                self.report(
                    Diagnostic::error(e.span, "this function returns nothing")
                        .help("change its return type from `void`, or remove the value"),
                );
                StmtKind::Return(None)
            }
            Some(e) if self.cx().gives_order => StmtKind::Return(Some(self.order_value(e))),
            Some(e) => StmtKind::Return(Some(self.expr_to(e, ret))),
        }
    }
}
