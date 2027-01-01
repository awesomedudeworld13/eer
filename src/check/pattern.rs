//! Conditions and patterns: `shape instanceof Circle c && c.radius > 1`.

use super::*;
use crate::ast::{ExprKind as Ast, Pattern, TypeExpr, TypeExprKind, UnOp as AstUnOp};
use crate::ir::{Const, Expr, ExprKind, Stmt, StmtKind, UnOp};

/// Variables that patterns in a condition declare, by the result that gives them a value.
#[derive(Default)]
pub(crate) struct Bindings {
    pub if_true: Vec<(Sym, LocalId)>,
    pub if_false: Vec<(Sym, LocalId)>,
}

pub(crate) fn both(a: Expr, b: Expr, span: Span) -> Expr {
    if a.as_const() == Some(&Const::Bool(true)) {
        return b;
    }
    Expr::new(ExprKind::And(Box::new(a), Box::new(b)), Ty::BOOL, span)
}

impl<'a> Checker<'a> {
    /// Checks a condition. The variables that its patterns declare are visible where they are
    /// certain to have a value.
    pub(crate) fn condition(&mut self, e: &ast::Expr) -> (Expr, Bindings) {
        let span = e.span;
        match &e.kind {
            Ast::Paren(inner) => {
                let (value, bindings) = self.condition(inner);
                (Expr { span, ..value }, bindings)
            }
            Ast::Unary(AstUnOp::Not, inner) => {
                let (value, b) = self.condition(inner);
                let bindings = Bindings { if_true: b.if_false, if_false: b.if_true };
                if value.ty.is_error() {
                    return (Expr::error(span), bindings);
                }
                (self.make_unary(UnOp::Not, value, span), bindings)
            }
            Ast::And(l, r) | Ast::Or(l, r) => {
                let is_and = matches!(e.kind, Ast::And(..));
                let (l, mut left) = self.condition(l);
                let after_left = self.cx().flow.clone();
                let known = if is_and { left.if_true.clone() } else { left.if_false.clone() };
                let (r, right) = self.scoped(|c| {
                    c.bind(&known);
                    c.condition(r)
                });
                // The right side may not run, so nothing it assigns can be relied on.
                self.cx().flow.unset = after_left.unset;
                if is_and {
                    left.if_true.extend(right.if_true);
                    left.if_false.clear();
                } else {
                    left.if_false.extend(right.if_false);
                    left.if_true.clear();
                }
                let (l, r) = (Box::new(l), Box::new(r));
                let kind = if is_and { ExprKind::And(l, r) } else { ExprKind::Or(l, r) };
                (fold_logic(Expr::new(kind, Ty::BOOL, span)), left)
            }
            Ast::InstanceOf(value, pattern) => {
                let mut names = Vec::new();
                let value = self.instance_of(value, pattern, &mut names, span);
                (value, Bindings { if_true: names, if_false: Vec::new() })
            }
            Ast::Found { ty, name, name_span, is_final, value } => {
                let mut names = Vec::new();
                let value = self.found(ty.as_ref(), value, |c, value| {
                    c.bind_pattern((*name, *is_final), value, *name_span, &mut names)
                }, span);
                (value, Bindings { if_true: names, if_false: Vec::new() })
            }
            // `if (x = 5)`; with a boolean variable it is legal, as in Java.
            Ast::Assign { op: None, target, .. } => {
                let value = self.expr(e, Some(Ty::BOOL));
                if value.ty == Ty::BOOL || value.ty.is_error() {
                    return (value, Bindings::default());
                }
                let target = self.sources.text_of(target.span);
                self.report(
                    Diagnostic::error(span, "this assigns a value where a condition is expected")
                        .help(format!("use `==` to compare: `{target} == ...`")),
                );
                (Expr::error(span), Bindings::default())
            }
            _ => (self.expr_to(e, Ty::BOOL), Bindings::default()),
        }
    }

    /// Makes variables from a pattern visible in the current scope.
    pub(crate) fn bind(&mut self, names: &[(Sym, LocalId)]) {
        self.cx().scopes.last_mut().unwrap().extend_from_slice(names);
    }

    /// `value instanceof Type name`
    fn instance_of(
        &mut self,
        value: &ast::Expr,
        pattern: &Pattern,
        names: &mut Vec<(Sym, LocalId)>,
        span: Span,
    ) -> Expr {
        let value = self.expr(value, None);
        if value.ty.is_error() {
            return Expr::error(span);
        }
        let (value, store) = self.once(value);
        let test = self.pattern(value, pattern, names, true);
        Expr::new(ExprKind::Block(store.into_iter().collect(), Box::new(test)), Ty::BOOL, span)
    }

    /// `auto x = value` as a condition: whether the value is there, so not `null`. `bind` makes the variable.
    fn found(
        &mut self,
        ty: Option<&TypeExpr>,
        value: &ast::Expr,
        bind: impl FnOnce(&mut Self, Expr) -> Expr,
        span: Span,
    ) -> Expr {
        if self.files[self.env.file].is_java {
            self.error(span, "a variable as a condition is not Java");
        }
        let ty = ty.map(|ty| self.resolve_value_type(ty));
        let want = ty.map(|ty| self.types.nullable(ty));
        let value = self.expr(value, want.filter(|ty| !ty.is_error()));
        if value.ty.is_error() || ty.is_some_and(|ty| ty.is_error()) {
            bind(self, Expr::error(span));
            return Expr::error(span);
        }
        if !self.types.is_nullable(value.ty) {
            let d = if value.ty == Ty::VOID {
                Diagnostic::error(value.span, "this gives no value")
            } else {
                let shown = self.show(value.ty);
                let d = Diagnostic::error(value.span, format!("`{shown}` is never `null`, so this would always be true"));
                d.help("a variable as a condition asks if there is a value, not if it is `true` or 0")
            };
            self.report(d);
            let ty = ty.unwrap_or(if value.ty == Ty::VOID { Ty::ERROR } else { value.ty });
            bind(self, Expr { ty, ..Expr::error(span) });
            return Expr::error(span);
        }
        let (value, store) = self.once(value);
        let null = Expr::constant(Const::Null, value.ty, span);
        let is_there = self.make_binary(ast::BinOp::Ne, value.clone(), null, Ty::BOOL, span);
        let value = if ty.is_some_and(|ty| self.types.unboxed(ty).is_some()) { value } else { self.unbox(value) };
        let value = match ty {
            Some(ty) => self.coerce(value, ty),
            None => value,
        };
        let bound = bind(self, value);
        let test = both(is_there, bound, span);
        Expr::new(ExprKind::Block(store.into_iter().collect(), Box::new(test)), Ty::BOOL, span)
    }

    /// Makes a value that can be read several times, and the statement that gets it ready.
    pub(crate) fn once(&mut self, value: Expr) -> (Expr, Option<Stmt>) {
        let (ty, span) = (value.ty, value.span);
        if value.as_const().is_some() {
            return (value, None);
        }
        let temp = self.new_local(Sym::new("value"), ty, true, span);
        let store = Stmt { kind: StmtKind::Let(temp, Some(value)), span };
        (Expr::new(ExprKind::Local(temp), ty, span), Some(store))
    }

    fn bind_pattern(
        &mut self,
        (name, is_final): (Sym, bool),
        value: Expr,
        span: Span,
        names: &mut Vec<(Sym, LocalId)>,
    ) -> Expr {
        if names.iter().any(|(n, _)| *n == name) {
            self.error(span, format!("`{name}` is already declared in this pattern"));
        }
        if name.as_str() == "_" {
            // `case Point(int x, _)` does not care about `y`.
            return Expr::constant(Const::Bool(true), Ty::BOOL, span);
        }
        let ty = value.ty;
        let id = self.scoped(|c| c.declare_local(name, ty, is_final, span));
        self.cx().locals[id.0 as usize].hoisted = true;
        names.push((name, id));
        Expr::new(ExprKind::Bind(id, Box::new(value)), Ty::BOOL, span)
    }

    /// Tests a value, which can be read several times, against a pattern. As in Java, `null`
    /// only matches a pattern inside another one, and only if that takes every value there.
    pub(crate) fn pattern(
        &mut self,
        value: Expr,
        pattern: &Pattern,
        names: &mut Vec<(Sym, LocalId)>,
        is_outermost: bool,
    ) -> Expr {
        match pattern {
            Pattern::Var(name, span, is_final) => self.bind_pattern((*name, *is_final), value, *span, names),
            Pattern::Type { ty, name, is_final } => {
                let span = ty.span;
                let (to, class) = self.pattern_type(ty, value.ty, name.is_some());
                if to.is_error() {
                    if let Some((name, at)) = name {
                        self.bind_pattern((*name, *is_final), Expr::error(*at), *at, names);
                    }
                    return Expr::error(span);
                }
                let always = !is_outermost && self.converts(value.ty, to);
                let test = match always {
                    true => Expr::constant(Const::Bool(true), Ty::BOOL, span),
                    false => self.type_test(value.clone(), to, class, span),
                };
                let Some((name, at)) = name else { return test };
                let value = self.known_cast(value, to);
                let bound = self.bind_pattern((*name, *is_final), value, *at, names);
                both(test, bound, span)
            }
            Pattern::Record { ty, parts, span } => {
                let (to, class) = self.pattern_type(ty, value.ty, true);
                let record = self.types.class_of(to).filter(|c| self.class(*c).kind == ClassKind::Record);
                let Some(record) = record else {
                    if !to.is_error() {
                        let shown = self.show(to);
                        self.error(ty.span, format!("`{shown}` is not a record, so it cannot be taken apart"));
                    }
                    return Expr::error(*span);
                };
                let components = self.class_template(record).ast.components.clone();
                if components.len() != parts.len() {
                    let (shown, n, m) = (self.show(to), components.len(), parts.len());
                    let msg = format!("`{shown}` has {n} components, but this pattern has {m}");
                    self.error(*span, msg);
                    // The names still exist, so that their uses are not reported as well.
                    for part in parts {
                        self.pattern(Expr::error(*span), part, names, false);
                    }
                    return Expr::error(*span);
                }
                let mut test = self.type_test(value.clone(), to, class, *span);
                let object = self.known_cast(value, to);
                let temp = self.new_local(Sym::new("record"), to, true, *span);
                self.cx().locals[temp.0 as usize].hoisted = true;
                let bound = Expr::new(ExprKind::Bind(temp, Box::new(object)), Ty::BOOL, *span);
                test = both(test, bound, *span);
                for (component, part) in components.iter().zip(parts) {
                    let object = Expr::new(ExprKind::Local(temp), to, *span);
                    let (value, store) = {
                        let value = self.call_plain(object, component.name.as_str());
                        self.once(value)
                    };
                    let inner = self.pattern(value, part, names, false);
                    let inner = Expr::new(
                        ExprKind::Block(store.into_iter().collect(), Box::new(inner)),
                        Ty::BOOL,
                        *span,
                    );
                    test = both(test, inner, *span);
                }
                test
            }
        }
    }

    /// The type that a pattern gives its variable, and the class it tests for.
    pub(crate) fn pattern_type(&mut self, t: &TypeExpr, value: Ty, has_name: bool) -> (Ty, Option<ClassId>) {
        let error = (Ty::ERROR, None);
        let (path, written) = match &t.kind {
            TypeExprKind::Named { path, args } => (path, args),
            _ => {
                let to = self.resolve_type(t);
                return (to, self.class_for(to));
            }
        };
        let any = |a: &TypeExpr| matches!(a.kind, TypeExprKind::Wildcard(None, _));
        let found = self.find_type(path);
        let Some(TypeName::Class(id, outer)) = found.filter(|_| written.iter().all(any)) else {
            let to = self.resolve_type(t);
            return (to, self.class_for(to));
        };
        let count = self.class_templates[id.0 as usize].ast.type_params.len();
        if count == 0 {
            let to = self.resolve_type(t);
            return if to.is_error() { error } else { (to, self.class_for(to)) };
        }
        self.explain_type(path, t.span);
        // `o instanceof Pair p`, without type arguments. In the class `Pair` itself, that
        // means one with the same ones.
        let mut level = self.env.class.filter(|_| written.is_empty());
        while let Some(c) = level {
            if self.class(c).template == id {
                return (self.class(c).ty, Some(c));
            }
            level = self.class(c).outer;
        }
        // What is known about the value may already say what they are.
        if let Some(c) = self.infer_class(id, outer, value) {
            return (self.class(c).ty, Some(c));
        }
        let raw = self.class_templates[id.0 as usize].raw;
        if has_name {
            let args = self.default_args(id, outer).into_iter().map(|a| self.types.any(a, false)).collect();
            let ty = self.class_type(id, outer, args, t.span);
            return if ty.is_error() { error } else { (ty, self.class_for(ty)) };
        }
        (self.class(raw).ty, Some(raw))
    }

    /// Works out the type arguments of a class from a type that it should convert to.
    pub(crate) fn infer_class(
        &mut self,
        id: ClassTemplateId,
        outer: Option<ClassId>,
        want: Ty,
    ) -> Option<ClassId> {
        let count = self.class_templates[id.0 as usize].ast.type_params.len();
        let open: Vec<Ty> = (0..count).map(|i| self.types.infer(i)).collect();
        let open = self.instantiate(id, outer, open);
        let mut bounds = vec![infer::Bound::Unknown; count];
        let above = self.types.class_of(want).and_then(|w| Some((self.super_instance(open, self.class(w).template)?, w)));
        if let Some((open, want)) = above {
            self.unify_args(open, want, &mut bounds);
        }
        let args: Option<Vec<Ty>> = bounds.iter().map(|b| b.ty()).collect();
        args.map(|args| self.instantiate(id, outer, args))
    }

    /// Whether a value, whose type is only partly known, belongs to a class.
    pub(crate) fn type_test(&mut self, value: Expr, to: Ty, class: Option<ClassId>, span: Span) -> Expr {
        let constant = |b| Expr::constant(Const::Bool(b), Ty::BOOL, span);
        let from = value.ty;
        let (Some(class), Some(own)) = (class, self.class_for(from)) else {
            let (f, t) = (self.show(from), self.show(to));
            self.error(span, format!("a `{f}` cannot be tested for being a `{t}`"));
            return Expr::error(span);
        };
        let is_raw = self.class_template(class).raw == class;
        let are_arrays = self.types.elem(from).is_some() && self.types.elem(to).is_some();
        let is_always = self.is_subclass(own, class)
            || (are_arrays && self.converts(from, to))
            || (is_raw && self.super_instance(own, self.class(class).template).is_some());
        if self.types.is_value(from) {
            return constant(is_always);
        }
        if is_always {
            // Then only `null` does not belong to it.
            let null = Expr::constant(Const::Null, from, span);
            return self.make_binary(ast::BinOp::Ne, value, null, Ty::BOOL, span);
        }
        if self.types.unboxed(from).is_some() || !(self.may_be(own, class) || are_arrays && self.converts(to, from)) {
            let (f, t) = (self.show(from), self.show(to));
            if !self.in_generic_code() {
                self.error(span, format!("a `{f}` can never be a `{t}`"));
            }
            return constant(false);
        }
        Expr::new(ExprKind::InstanceOf(Box::new(value), class), Ty::BOOL, span)
    }

    /// False if no object can belong to both classes.
    pub(crate) fn may_be(&mut self, a: ClassId, b: ClassId) -> bool {
        if self.is_subclass(a, b) || self.is_subclass(b, a) {
            return true;
        }
        if self.class(a).has_any || self.class(b).has_any {
            let (ta, tb) = (self.class(a).template, self.class(b).template);
            if self.super_instance(a, tb).is_some() || self.super_instance(b, ta).is_some() {
                return true;
            }
        }
        // Classes without type arguments stand for all versions of a generic class.
        let raw = |c: &Self, x: ClassId| c.class_template(x).raw == x && !c.class_template(x).ast.type_params.is_empty();
        if raw(self, b) {
            let (ta, tb) = (self.class(a).template, self.class(b).template);
            return self.super_instance(a, tb).is_some()
                || self.super_instance(b, ta).is_some()
                || self.class(a).kind == ClassKind::Interface
                || self.class(b).kind == ClassKind::Interface;
        }
        // Some class may implement an interface that the static type does not mention.
        let is_open = |c: &Self, x: ClassId| {
            c.class(x).kind == ClassKind::Interface && c.types.elem(c.class(x).ty).is_none()
        };
        let is_final = |c: &Self, x: ClassId| {
            let ast = &c.class_template(x).ast;
            ast.mods.is_final
                || matches!(ast.kind, ClassKind::Record | ClassKind::Enum | ClassKind::Struct)
        };
        (is_open(self, a) && !is_final(self, b)) || (is_open(self, b) && !is_final(self, a))
    }

    /// Converts a value to a type that it is already known to have.
    pub(crate) fn known_cast(&mut self, value: Expr, to: Ty) -> Expr {
        let span = value.span;
        if value.ty == to || to.is_error() || self.converts(value.ty, to) || self.types.is_value(value.ty) {
            return self.coerce(value, to);
        }
        let prim = self.types.unboxed(to).unwrap_or(to);
        if self.types.is_value(prim) {
            if self.types.unboxed(value.ty).is_some() {
                return self.coerce(value, to);
            }
            let Some(wrapper) = self.wrapper(prim) else { return Expr::error(span) };
            let ty = self.object_type(wrapper);
            let object = Expr::new(ExprKind::Upcast(Box::new(value)), ty, span);
            let boxed = self.types.boxed(prim);
            let boxed = self.coerce(object, boxed);
            return self.coerce(boxed, to);
        }
        if let (true, Some(holder)) = (self.types.is_ptr(to), self.wrapper(to)) {
            let object = Expr::new(ExprKind::Upcast(Box::new(value)), self.class(holder).ty, span);
            return self.held_pointer(object, to);
        }
        Expr::new(ExprKind::Upcast(Box::new(value)), to, span)
    }

    /// True inside code that is checked again for other type arguments, where a test may be
    /// pointless for these ones and still make sense.
    pub(crate) fn in_generic_code(&self) -> bool {
        let mut env = self.env.clone();
        loop {
            let mut names = env.names.as_ref();
            while let Some(n) = names {
                if matches!(n.meaning, TypeName::Param(_)) {
                    return true;
                }
                names = n.next.as_ref();
            }
            let Some(c) = env.class else { return false };
            if !self.class(c).args.is_empty() {
                return true;
            }
            env = Env { class: self.class(c).outer, ..self.class_template(c).env.clone() };
        }
    }
}

/// `a && b` and `a || b` where `a` is known.
fn fold_logic(e: Expr) -> Expr {
    let span = e.span;
    match e.kind {
        ExprKind::And(l, r) => match l.as_const() {
            Some(Const::Bool(true)) => Expr { span, ..*r },
            Some(Const::Bool(false)) => Expr { span, ..*l },
            _ => Expr { kind: ExprKind::And(l, r), ..e },
        },
        ExprKind::Or(l, r) => match l.as_const() {
            Some(Const::Bool(false)) => Expr { span, ..*r },
            Some(Const::Bool(true)) => Expr { span, ..*l },
            _ => Expr { kind: ExprKind::Or(l, r), ..e },
        },
        _ => e,
    }
}
