//! What an argument says about the function it is passed to, before that function is known. It
//! helps to choose between functions with the same name.

use super::call::{is_statement, returns_value};
use super::switch::Goal;
use super::*;
use crate::ast::{ExprKind as Ast, Lambda, LambdaBody, MethodRef};
use crate::parser::strip_parens;

#[derive(Clone, Default)]
pub(crate) enum Hint {
    #[default]
    None,
    Lambda {
        /// The types that it gives its parameters itself. Without them, what it returns
        /// cannot be known either.
        params: Option<Vec<Ty>>,
        ret: Option<Ty>,
    },
    /// The methods it can mean. The flag is true for those that take the object first.
    Method(Vec<(TemplateId, bool)>),
    /// The type of the argument depends on what it is used for, as that of
    /// `Comparator.reverseOrder()` does.
    Waiting {
        /// The class it has in any case.
        class: Option<ClassId>,
        /// Something is wrong with it, unless the type it should have changes that.
        is_mistake: bool,
    },
}

/// The state before something that may have to be undone.
pub(crate) struct Before {
    diags: Vec<Diagnostic>,
    seen: HashSet<(Span, String)>,
    bound_checks: usize,
    queue: usize,
    dispatch: (usize, usize),
    flow: Flow,
    assigned: usize,
    depth: usize,
    is_guess: bool,
    uses: usize,
}

impl<'a> Checker<'a> {
    // ----- trying things out -----

    pub(crate) fn before(&mut self) -> Before {
        self.trials += 1;
        Before {
            diags: std::mem::take(&mut self.diags),
            seen: std::mem::take(&mut self.seen),
            bound_checks: self.bound_checks.len(),
            queue: self.queue.len(),
            dispatch: self.dispatch_size(),
            flow: self.cx().flow.clone(),
            assigned: self.cx().assigned.len(),
            depth: self.fns.len(),
            is_guess: std::mem::take(&mut self.is_guess),
            uses: self.ask.as_ref().map_or(0, |a| a.uses.found.len()),
        }
    }

    pub(crate) fn undo(&mut self, before: Before) {
        self.trials -= 1;
        self.diags = before.diags;
        self.seen = before.seen;
        self.bound_checks.truncate(before.bound_checks);
        for f in self.queue.split_off(before.queue) {
            // Whoever needs one of these functions later gets it from `instance` again.
            match self.origins[f.0 as usize] {
                Origin::Function(..) | Origin::Bridge(..) => _ = self.dormant.insert(f),
                _ => self.queue.push_back(f),
            }
        }
        self.shrink_dispatch(before.dispatch);
        self.fns.truncate(before.depth);
        self.cx().flow = before.flow;
        self.cx().assigned.truncate(before.assigned);
        self.is_guess = before.is_guess;
        if let Some(ask) = &mut self.ask {
            ask.uses.undo(before.uses);
        }
    }

    pub(crate) fn keep(&mut self, before: Before) {
        self.trials -= 1;
        let new = std::mem::replace(&mut self.diags, before.diags);
        self.seen = before.seen;
        for d in new {
            self.report(d);
        }
        self.is_guess |= before.is_guess;
    }

    /// Finds something out and undoes what that did. Gives nothing if there was a mistake.
    pub(crate) fn quietly<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> Option<T> {
        let before = self.before();
        let result = f(self);
        let is_fine = self.diags.is_empty();
        self.undo(before);
        is_fine.then_some(result)
    }

    /// Checks an argument before it is known what type it should have. Gives nothing if that
    /// makes a difference: then the argument has to wait until the function is known.
    pub(crate) fn try_argument(&mut self, e: &ast::Expr, hint: &mut Hint) -> Option<ir::Expr> {
        let before = self.before();
        self.failed = None;
        let value = match &strip_parens(e).kind {
            Ast::Switch(s) => self.switch_expr(s, Goal::Argument, e.span),
            _ => self.expr(e, None),
        };
        let class = self.types.class_of(value.ty);
        let is_array = self.types.elem(value.ty).is_some();
        let is_open = self.is_guess && (is_array || class.is_some_and(|c| !self.class(c).args.is_empty()));
        let is_mistake = value.ty.is_error();
        if is_mistake || is_open {
            self.undo(before);
            let class = class.or(self.failed).or_else(|| self.class_for(value.ty).filter(|_| is_array));
            *hint = Hint::Waiting { class, is_mistake };
            return None;
        }
        self.keep(before);
        Some(value)
    }

    /// Checks an expression. If its type arguments are only guesses, as those of `List.of()`
    /// are, and something else of the type `other` has to go with it, it takes them from there.
    pub(crate) fn expr_like(
        &mut self,
        e: &ast::Expr,
        want: Option<Ty>,
        other: impl FnOnce(&mut Self) -> Option<Ty>,
    ) -> ir::Expr {
        // `map["x"] ?? []`
        if let (None, ast::ExprKind::ListLit(_) | ast::ExprKind::MapLit(_)) = (want, &crate::parser::strip_parens(e).kind) {
            let other = self.scoped(|c| other(c)).filter(|t| !t.is_error() && !self.types.is_open(*t));
            let other = other.filter(|t| self.item_of(*t).is_some() || self.entry_of(*t).is_some() || self.with_parts(*t).is_some());
            return self.expr_wanted(e, other);
        }
        // `isEmpty ? x -> 0 : code(x)`
        if let (None, ast::ExprKind::Lambda(lambda)) = (want, &crate::parser::strip_parens(e).kind) {
            if lambda.params.iter().any(|p| p.ty.is_none()) {
                let other = self.scoped(|c| other(c)).filter(|t| !t.is_error() && self.is_callable(*t));
                return self.expr(e, other);
            }
        }
        if want.is_some() || !super::call::is_flexible(e) {
            return self.expr(e, want);
        }
        let before = self.before();
        let value = self.expr(e, None);
        let class = self.types.class_of(value.ty);
        if !class.is_some_and(|c| self.is_guess && !self.class(c).args.is_empty()) {
            self.keep(before);
            return value;
        }
        self.undo(before);
        let other = self.scoped(|c| other(c)).filter(|t| self.types.class_of(*t).is_some());
        self.expr_wanted(e, other)
    }

    /// Checks an expression that should have the type `want`, but may also have another one.
    pub(crate) fn expr_wanted(&mut self, e: &ast::Expr, want: Option<Ty>) -> ir::Expr {
        if let Some(want) = want {
            let before = self.before();
            let value = self.expr(e, Some(want));
            if self.diags.is_empty() && self.can_coerce(&value, want) {
                self.keep(before);
                return value;
            }
            self.undo(before);
        }
        self.expr(e, None)
    }

    // ----- lambdas and method references -----

    /// Finds out what helps to decide between parameters of these types.
    pub(crate) fn function_hint(&mut self, types: &[Ty], e: &ast::Expr) -> Hint {
        match &strip_parens(e).kind {
            Ast::Lambda(l) => {
                // The lambda is only checked now if the shape of its code does not decide.
                let mut fitting = types.to_vec();
                fitting.retain(|ty| self.function_fits(*ty, e, &Hint::None));
                if fitting.len() < 2 {
                    return Hint::None;
                }
                let params: Option<Vec<Ty>> = self
                    .quietly(|c| l.params.iter().map(|p| Some(c.resolve_value_type(p.ty.as_ref()?))).collect())
                    .flatten();
                let ret = params.as_ref().and_then(|types| self.lambda_result(l, types, e.span));
                Hint::Lambda { params, ret }
            }
            Ast::MethodRef(r) => {
                self.quietly(|c| c.methods_meant(r)).flatten().map_or(Hint::None, Hint::Method)
            }
            _ => Hint::None,
        }
    }

    /// The type of what a lambda returns. The lambda is checked again later on.
    pub(crate) fn lambda_result(&mut self, l: &Lambda, types: &[Ty], span: Span) -> Option<Ty> {
        let ret = self.quietly(|c| c.lambda_code(l, types, None, span).ret);
        ret.filter(|t| !t.is_error())
    }

    fn methods_meant(&mut self, r: &MethodRef) -> Option<Vec<(TemplateId, bool)>> {
        self.suggest_references(r);
        if r.name.as_str() == "new" {
            return None;
        }
        if r.is_function() {
            let found = self.functions_called(r.name, Span::default());
            // `print` takes everything.
            return (!found.is_empty()).then(|| found.into_iter().map(|m| (m, false)).collect());
        }
        let is_type = match &r.base {
            None => true,
            Some(base) => r.ty.is_some() && self.is_type_name(base),
        };
        if is_type {
            let of = self.resolve_type(r.ty.as_ref()?);
            let class = self.class_for(of)?;
            let found = self.methods_named(class, r.name);
            return Some(found.into_iter().map(|m| (m, !self.template(m).is_static)).collect());
        }
        let base = r.base.as_ref()?;
        if matches!(base.kind, Ast::This | Ast::Super) {
            return None;
        }
        let object = self.expr(base, None);
        let class = self.class_for(object.ty)?;
        Some(self.methods_named(class, r.name).into_iter().map(|m| (m, false)).collect())
    }

    /// Whether a lambda or method reference could be passed for a parameter of type `ty`.
    pub(crate) fn function_fits(&mut self, ty: Ty, e: &ast::Expr, hint: &Hint) -> bool {
        let implicit = self.implicit_constructors(ty);
        if !implicit.is_empty() {
            let mut fitting = implicit.into_iter().map(|(_, param)| param);
            return fitting.any(|param| self.function_fits(param, e, hint));
        }
        let Some(f) = self.types.class_of(ty).and_then(|c| self.function_of(c)) else { return false };
        let Ast::Lambda(l) = &strip_parens(e).kind else {
            let Hint::Method(methods) = hint else { return true };
            let methods = methods.clone();
            return methods.iter().any(|m| {
                let gives_value = f.ret == Ty::VOID || self.signature(m.0).ret != Ty::VOID;
                gives_value && self.can_mean(*m, f.params.len())
            });
        };
        let is_key = self.allows_keys && self.is_key(l, ty);
        if f.params.len() != l.params.len() && !is_key {
            return false;
        }
        // `None` if it can be used both with and without its value.
        let gives_value = match &l.body {
            LambdaBody::Expr(e) => Some(true).filter(|_| !is_statement(e)),
            LambdaBody::Block(b) => {
                let throws = b.stmts.last().is_some_and(|s| matches!(s.kind, ast::StmtKind::Throw(_)));
                Some(returns_value(&b.stmts)).filter(|v| *v || !throws)
            }
        };
        let is_void = f.ret == Ty::VOID;
        if gives_value.is_some_and(|v| v == is_void) {
            return false;
        }
        if is_key {
            return true;
        }
        let Hint::Lambda { params: Some(params), ret } = hint else { return true };
        let same = |c: &Self, a: Ty, b: Ty| a == b || c.types.is_open(b);
        if !params.iter().zip(&f.params).all(|(a, b)| same(self, *a, *b)) {
            return false;
        }
        match ret {
            Some(_) if is_void => true,
            Some(ret) => {
                *ret != Ty::VOID && (self.types.is_open(f.ret) || self.could_convert(*ret, f.ret))
            }
            None => true,
        }
    }

    fn could_convert(&mut self, from: Ty, to: Ty) -> bool {
        let value = ir::Expr::new(ir::ExprKind::Local(LocalId(0)), from, Span::default());
        self.can_coerce(&value, to)
    }

    /// Whether a method can be what a reference with `count` parameters calls.
    fn can_mean(&self, (m, takes_object): (TemplateId, bool), count: usize) -> bool {
        match takes_object {
            true => count > 0 && self.takes(m, count - 1),
            false => self.takes(m, count),
        }
    }

    /// Whether a lambda suits the function type `x` better than `y`, or just as well.
    pub(crate) fn prefers_function(&mut self, x: Ty, y: Ty, hint: &Hint) -> bool {
        let mut function = |t| self.types.class_of(t).and_then(|c| self.function_of(c));
        let (Some(f), Some(g)) = (function(x), function(y)) else { return false };
        let (a, b) = (f.ret, g.ret);
        if a == b || b == Ty::VOID {
            return true;
        }
        if a == Ty::VOID {
            return false;
        }
        if a.is_prim() != b.is_prim() {
            let ret = match hint {
                Hint::Lambda { ret, .. } => *ret,
                Hint::Method(methods) => {
                    let mut fitting = methods.clone();
                    fitting.retain(|m| self.can_mean(*m, f.params.len()));
                    match fitting[..] {
                        [(m, _)] => Some(self.signature(m).ret).filter(|t| !self.types.is_open(*t)),
                        _ => None,
                    }
                }
                _ => None,
            };
            // Not knowing better, plain numbers are the usual choice.
            return ret.is_none_or(|r| r.is_prim()) == a.is_prim();
        }
        self.converts(a, b)
    }
}
