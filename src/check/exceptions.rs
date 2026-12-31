//! `throw` and `try`.

use super::*;
use crate::ast::{Catch, Declarator, Try};
use crate::ir::{Callee, Const, Expr, ExprKind, Stmt, StmtKind};

impl<'a> Checker<'a> {
    /// The type of everything that can be thrown.
    fn throwable(&self) -> Ty {
        let id = self.special.throwable.expect("the class `Throwable`");
        self.class(self.class_templates[id.0 as usize].raw).ty
    }

    pub(crate) fn throw(&mut self, e: &ast::Expr) -> StmtKind {
        let mut value = self.expr(e, None);
        let to = self.throwable();
        // `throw "the account is empty";`
        let is_text = value.ty == Ty::STRING || self.is_string(value.ty);
        if is_text && !self.files[self.env.file].is_java {
            let holder = self.class_templates[self.files[STD].classes[&Sym::new("Globals")].0 as usize].raw;
            let make = self.methods_named(holder, Sym::new("$exception"))[0];
            let text = self.coerce(value, Ty::STRING);
            let f = self.instance(make, Vec::new());
            value = Expr::new(ExprKind::Call(Callee::Func(f), vec![text]), self.signature(make).ret, e.span);
        }
        if value.ty != Ty::NULL && !self.converts(value.ty, to) {
            let shown = self.show(value.ty);
            let help = match self.files[self.env.file].is_java {
                true => "throw an exception, for example `new RuntimeException(message)`",
                false => "throw a text, as in `throw \"no money left\";`, or an exception such as `new StateException(message)`",
            };
            self.report(Diagnostic::error(value.span, format!("a `{shown}` cannot be thrown")).help(help));
            return StmtKind::Expr(Expr::error(e.span));
        }
        self.cx().flow.live = false;
        StmtKind::Throw(self.coerce(value, to))
    }

    pub(crate) fn try_stmt(&mut self, t: &Try, span: Span) -> StmtKind {
        if t.catches.is_empty() && t.finally.is_none() {
            return StmtKind::Block(None, self.with_resources(&t.resources, &t.body));
        }
        let ty = self.throwable();
        let exception = self.new_local(Sym::new("exception"), ty, true, span);
        let entry = self.cx().flow.clone();
        let first = self.cx().assigned.len();
        let body = self.with_resources(&t.resources, &t.body);
        let mut end = std::mem::take(&mut self.cx().flow);
        let handler = (!t.catches.is_empty()).then(|| {
            let start = self.interrupted(&entry, first);
            let (code, flow) = self.catches(&t.catches, exception, &start, span);
            end = std::mem::take(&mut end).join(flow);
            code
        });
        let finally = t.finally.as_ref().map(|block| {
            self.cx().flow = self.interrupted(&entry, first);
            let code = self.block(block);
            let after = std::mem::take(&mut self.cx().flow);
            end.live &= after.live;
            end.unset.retain(|id| after.unset.contains(id));
            end.set.extend(after.set);
            code
        });
        self.cx().flow = end;
        StmtKind::Try(Box::new(ir::Try { id: self.new_target(), exception, body, handler, finally }))
    }

    /// Runs a block while no other thread has the lock of an object, or of the class if there is none.
    pub(crate) fn synchronized(&mut self, lock: Option<&ast::Expr>, block: &ast::Block, span: Span) -> StmtKind {
        let is_literal = match lock.map(|e| &e.kind) {
            Some(ast::ExprKind::Field { name, .. }) => name.as_str() == "class",
            Some(_) => false,
            None => self.env.class.is_some(),
        };
        let mut lock = match lock {
            Some(e) => self.expr(e, None),
            // A static method uses the one of its class.
            None => match self.env.class {
                Some(class) => self.class_literal(class, span),
                None => Expr::constant(Const::Str("program".into()), Ty::STRING, span),
            },
        };
        if !lock.ty.is_error() && (!self.types.is_ref(lock.ty) || lock.ty == Ty::NULL) {
            let shown = self.show(lock.ty);
            self.report(
                Diagnostic::error(lock.span, format!("a `{shown}` cannot be a lock"))
                    .help("use an object that all threads share, for example a field `final Object lock = new Object();`"),
            );
            return StmtKind::Expr(Expr::error(span));
        }
        let holder = self.special.locks.expect("part of the standard library");
        let holder = self.class_templates[holder.0 as usize].raw;
        let call = |c: &mut Self, name: &str, value: Expr| {
            let method = c.methods_named(holder, Sym::new(name))[0];
            let f = c.instance(method, Vec::new());
            let ret = c.funcs[f.0 as usize].ret;
            Expr::new(ExprKind::Call(Callee::Func(f), vec![value]), ret, span)
        };
        // All objects that stand for the same class are the same lock. If the name is known, there is no
        // need to make such an object.
        let mut is_named = false;
        if let ExprKind::Call(_, args) = &lock.kind {
            if let ([place, name], true) = (&args[..], is_literal) {
                if let (Some(Const::Str(place)), Some(Const::Str(name))) = (place.as_const(), name.as_const()) {
                    let plain = name.split('<').next().unwrap().replace('.', "$");
                    let name = Expr::constant(Const::Str(format!("{place}{plain}").into()), Ty::STRING, span);
                    lock = call(self, "ofClass", name);
                    is_named = true;
                }
            }
        }
        let is_class = !is_named && self.types.class_of(lock.ty).is_some_and(|c| {
            let template = self.class(c).template;
            Some(template) == self.special.class || lock.ty == Ty::OBJECT
        });
        let mut lock = self.coerce(lock, Ty::OBJECT);
        if is_class {
            lock = call(self, "of", lock);
        }
        let id = self.new_local(Sym::new("lock"), Ty::OBJECT, false, span);
        let value = || Expr::new(ExprKind::Local(id), Ty::OBJECT, span);
        let enter = call(self, "enter", value());
        let exit = call(self, "exit", value());
        let throwable = self.throwable();
        let exception = self.new_local(Sym::new("exception"), throwable, true, span);
        let body = self.block(block);
        let stmt = |kind| Stmt { kind, span };
        let finally = Some(vec![stmt(StmtKind::Expr(exit))]);
        let locked = ir::Try { id: self.new_target(), exception, body, handler: None, finally };
        StmtKind::Block(
            None,
            vec![
                stmt(StmtKind::Let(id, Some(lock))),
                stmt(StmtKind::Expr(enter)),
                stmt(StmtKind::Try(Box::new(locked))),
            ],
        )
    }

    /// What holds if a block stopped somewhere in the middle: nothing it did is certain, but
    /// all of it is possible. `first` counts the assignments before the block.
    fn interrupted(&mut self, entry: &Flow, first: usize) -> Flow {
        let mut flow = entry.clone();
        flow.live = true;
        flow.set.extend(&self.cx().assigned[first..]);
        flow
    }

    /// Checks all `catch` blocks. The code chooses the right one, or throws the exception again.
    fn catches(
        &mut self,
        list: &[Catch],
        exception: LocalId,
        start: &Flow,
        span: Span,
    ) -> (Vec<Stmt>, Flow) {
        let throwable = self.throwable();
        let value = Expr::new(ExprKind::Local(exception), throwable, span);
        let mut end = Flow::default();
        let mut taken: Vec<(Ty, Span)> = Vec::new();
        let mut branches = Vec::new();
        for c in list {
            let mut test: Option<Expr> = None;
            let mut common: Option<Ty> = None;
            for t in &c.types {
                let ty = self.resolve_type(t);
                if ty.is_error() {
                    continue;
                }
                if !self.converts(ty, throwable) {
                    let shown = self.show(ty);
                    self.report(
                        Diagnostic::error(t.span, format!("`{shown}` is not an exception"))
                            .help("only classes that extend `Throwable` can be caught"),
                    );
                    continue;
                }
                let earlier = taken.iter().copied().find(|(first, _)| self.converts(ty, *first));
                if let Some((first, at)) = earlier {
                    let (shown, first) = (self.show(ty), self.show(first));
                    self.report(
                        Diagnostic::error(t.span, format!("no `{shown}` can get here"))
                            .note(at, format!("this already catches every `{first}`")),
                    );
                }
                taken.push((ty, t.span));
                let one = if ty == throwable {
                    Expr::constant(Const::Bool(true), Ty::BOOL, t.span)
                } else {
                    let class = self.class_for(ty);
                    self.type_test(value.clone(), ty, class, t.span)
                };
                test = Some(match test {
                    None => one,
                    Some(all) => Expr::new(ExprKind::Or(Box::new(all), Box::new(one)), Ty::BOOL, t.span),
                });
                common = Some(match common {
                    None => ty,
                    Some(all) => self.common_supertype(all, ty).unwrap_or(throwable),
                });
            }
            self.cx().flow = start.clone();
            let body = self.scoped(|s| {
                let ty = common.unwrap_or(Ty::ERROR);
                let id = s.declare_local(c.name, ty, c.is_final, c.name_span);
                let value = s.known_cast(value.clone(), ty);
                let mut code = vec![Stmt { kind: StmtKind::Let(id, Some(value)), span: c.name_span }];
                code.extend(s.stmts(&c.body.stmts));
                code
            });
            end = end.join(std::mem::take(&mut self.cx().flow));
            branches.extend(test.map(|t| (t, body)));
        }
        let mut code = vec![Stmt { kind: StmtKind::Throw(value), span }];
        for (test, body) in branches.into_iter().rev() {
            code = match test.as_const() {
                Some(Const::Bool(true)) => body,
                _ => vec![Stmt { span: test.span, kind: StmtKind::If(test, body, code) }],
            };
        }
        (code, end)
    }

    /// `try (Reader in = open()) { ... }` closes `in` at the end, whatever happens.
    fn with_resources(&mut self, list: &[Declarator], body: &ast::Block) -> Vec<Stmt> {
        let Some((first, rest)) = list.split_first() else { return self.block(body) };
        let span = first.span;
        self.scoped(|c| {
            let mut code = Vec::new();
            c.declarator(first, true, &mut code);
            let Some(StmtKind::Let(id, _)) = code.last().map(|s| &s.kind) else { return code };
            let (id, ty) = (*id, c.cx().locals[id.0 as usize].ty);
            let closeable = c.special.closeable.map(|t| c.class(c.class_templates[t.0 as usize].raw).ty);
            if !ty.is_error() && !closeable.is_some_and(|to| c.converts(ty, to)) {
                let shown = c.show(ty);
                c.report(
                    Diagnostic::error(span, format!("a `{shown}` cannot be closed"))
                        .help("in the parentheses after `try`, use classes that implement `AutoCloseable`"),
                );
            }
            let body = c.with_resources(rest, body);

            let throwable = c.throwable();
            let local = |id, ty| Expr::new(ExprKind::Local(id), ty, span);
            let stmt = |kind| Stmt { kind, span };
            let try_ = |c: &mut Self, body, handler: Option<Vec<Stmt>>, finally, exception| {
                stmt(StmtKind::Try(Box::new(ir::Try { id: c.new_target(), exception, body, handler, finally })))
            };
            let null = |ty| Expr::constant(Const::Null, ty, span);
            let is_there = |c: &mut Self, id, ty| {
                c.make_binary(ast::BinOp::Ne, local(id, ty), null(ty), Ty::BOOL, span)
            };
            let exception = c.new_local(Sym::new("exception"), throwable, true, span);
            let close = vec![stmt(StmtKind::Expr(c.call_plain(local(id, ty), "close")))];
            // If closing fails as well, the first exception is the one that counts.
            let second = c.new_local(Sym::new("second"), throwable, true, span);
            let note = c.call_known(local(exception, throwable), "addSuppressed", vec![local(second, throwable)]);
            let note = vec![stmt(StmtKind::Expr(note))];
            let careful = vec![try_(c, close.clone(), Some(note), None, second)];
            let failed = is_there(c, exception, throwable);
            let how = vec![stmt(StmtKind::If(failed, careful, close))];
            let exists = is_there(c, id, ty);
            let finally = vec![stmt(StmtKind::If(exists, how, Vec::new()))];
            let whole = try_(c, body, None, Some(finally), exception);
            code.push(whole);
            code
        })
    }
}
