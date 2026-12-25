//! Statements.

use super::*;
use crate::ast::{Declarator, StmtKind as Ast, VarDecl};
use crate::ir::{Const, Stmt, StmtKind};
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

    fn block(&mut self, b: &ast::Block) -> Vec<Stmt> {
        self.scoped(|c| c.stmts(&b.stmts))
    }

    /// Checks the body of an `if` or a loop, which has its own scope even without braces.
    fn body(&mut self, s: &ast::Stmt) -> Vec<Stmt> {
        self.scoped(|c| {
            let mut out = Vec::new();
            c.stmt(s, None, &mut out);
            out
        })
    }

    fn stmt(&mut self, s: &ast::Stmt, label: Option<Sym>, out: &mut Vec<Stmt>) {
        let span = s.span;
        let kind = match &s.kind {
            Ast::Empty => return,
            Ast::Expr(e) => {
                let mut value = self.expr(e, None);
                // Nobody sees the result, so `i++` can work like `++i`.
                if let ir::ExprKind::OpAssign { old, .. } = &mut value.kind {
                    *old = false;
                }
                StmtKind::Expr(value)
            }
            Ast::Var(decl) => return self.local_var(decl, out),
            Ast::Block(b) => StmtKind::Block(None, self.block(b)),
            Ast::Unsafe(b) => {
                self.cx().unsafe_depth += 1;
                let body = self.block(b);
                self.cx().unsafe_depth -= 1;
                StmtKind::Block(None, body)
            }
            Ast::If { cond, then, els } => {
                let cond = self.condition(cond);
                let before = self.cx().flow.clone();
                let then = self.body(then);
                let after_then = std::mem::replace(&mut self.cx().flow, before);
                let els = els.as_ref().map_or(Vec::new(), |e| self.body(e));
                let after_else = std::mem::take(&mut self.cx().flow);
                self.cx().flow = after_then.join(after_else);
                StmtKind::If(cond, then, els)
            }
            Ast::While { cond, body } => {
                let target = self.push_target(label, true);
                let cond = self.condition(cond);
                let after_cond = self.cx().flow.clone();
                let body = self.body(body);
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
            Ast::DoWhile { body, cond } => {
                let target = self.push_target(label, true);
                let body = self.body(body);
                self.join_continues();
                let cond = self.condition(cond);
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
                    let cond = cond.as_ref().map(|e| c.condition(e));
                    let after_cond = c.cx().flow.clone();
                    let body = c.body(body);
                    c.join_continues();
                    let step = step
                        .iter()
                        .map(|e| {
                            let mut value = c.expr(e, None);
                            if let ir::ExprKind::OpAssign { old, .. } = &mut value.kind {
                                *old = false;
                            }
                            value
                        })
                        .collect();
                    let endless = ir::Expr::constant(Const::Bool(true), Ty::BOOL, span);
                    c.end_loop(cond.as_ref().unwrap_or(&endless), after_cond);
                    code.push(Stmt {
                        kind: StmtKind::Loop { target, cond, test_first: true, step, body, fresh },
                        span,
                    });
                });
                StmtKind::Block(None, code)
            }
            Ast::Labeled(label, inner) => {
                if self.cx().targets.iter().any(|t| t.label == Some(*label)) {
                    self.error(span, format!("the label `{label}` is already in use here"));
                }
                if matches!(
                    inner.kind,
                    Ast::While { .. } | Ast::DoWhile { .. } | Ast::For { .. } | Ast::ForEach(_)
                ) {
                    return self.stmt(inner, Some(*label), out);
                }
                let target = self.push_target(Some(*label), false);
                let body = self.body(inner);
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
                let cond = self.condition(cond);
                let message = message.as_ref().map(|m| self.expr(m, None));
                StmtKind::Assert { cond, text, message }
            }
            _ => {
                self.error(span, "this statement is not supported yet");
                return;
            }
        };
        out.push(Stmt { kind, span });
    }

    // ----- variables -----

    fn local_var(&mut self, decl: &VarDecl, out: &mut Vec<Stmt>) {
        for v in &decl.vars {
            self.declarator(v, decl.is_final, out);
        }
    }

    fn declarator(&mut self, v: &Declarator, is_final: bool, out: &mut Vec<Stmt>) {
        let Some(ty) = &v.ty else {
            // `var x = value;`
            let init = match &v.init {
                Some(init) => self.initial_value(init, None),
                None => {
                    self.report(
                        Diagnostic::error(v.span, format!("`var {}` needs a value", v.name))
                            .help("without one, write the type of the variable"),
                    );
                    ir::Expr::error(v.span)
                }
            };
            let id = self.declare_local(v.name, init.ty, is_final, v.span);
            out.push(Stmt { kind: StmtKind::Let(id, Some(init)), span: v.span });
            return;
        };
        let ty = self.resolve_value_type(ty);
        // The variable is in scope in its own value, but has none yet: `int x = x + 1;`.
        let id = self.declare_local(v.name, ty, is_final, v.span);
        self.cx().flow.unset.insert(id);
        let init = v.init.as_ref().map(|init| self.expr_to(init, ty));
        if init.is_some() {
            self.cx().flow.unset.remove(&id);
        }
        out.push(Stmt { kind: StmtKind::Let(id, init), span: v.span });
    }

    // ----- jumps and loops -----

    fn push_target(&mut self, label: Option<Sym>, is_loop: bool) -> TargetId {
        let id = TargetId(self.next_target);
        self.next_target += 1;
        self.cx().targets.push(Target { id, label, is_loop, breaks: None, continues: None });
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
    fn end_loop(&mut self, cond: &ir::Expr, after_cond: Flow) {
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

    fn jump(&mut self, label: Option<(Sym, Span)>, is_break: bool, span: Span, out: &mut Vec<Stmt>) {
        let word = if is_break { "break" } else { "continue" };
        let cx = self.cx();
        let found = cx.targets.iter().rposition(|t| match label {
            Some((label, _)) => t.label == Some(label),
            // Only a named `break` leaves a plain block.
            None => t.is_loop || (is_break && t.label.is_none()),
        });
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
        let ret = self.cx().ret;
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
            Some(e) => StmtKind::Return(Some(self.expr_to(e, ret))),
        }
    }
}
