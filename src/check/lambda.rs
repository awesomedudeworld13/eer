//! Lambdas, method references, and turning one kind of function into another.
//!
//! A lambda becomes an object of a class of its own, which implements the interface that is
//! expected and holds the variables that the lambda uses from around it.

use super::call::{node, Call};
use super::class::CapturedVar;
use super::infer::{known, Bound};
use super::*;
use crate::ast::{Arg, ExprKind as Ast, Lambda, LambdaBody, MethodRef, Param, TypeExpr, TypeExprKind};
use crate::parser::strip_parens;
use crate::ir::{Expr, ExprKind, New, Stmt, StmtKind};

/// The code of a lambda while its result type is still open.
pub(crate) struct Code {
    params: Vec<LocalId>,
    stmts: Vec<Stmt>,
    /// The type of what it returns.
    pub ret: Ty,
}

impl<'a> Checker<'a> {
    pub(crate) fn lambda(&mut self, lambda: &Lambda, want: Option<Ty>, span: Span) -> Expr {
        if self.is_arrow_of_c(lambda, span) {
            return Expr::error(span);
        }
        if let Some(want) = want {
            if self.implicit_function(want, lambda.params.len()).is_some() {
                return self.lambda_for(lambda, want, &mut [], &[], None, span);
            }
        }
        let is_function = match want {
            Some(want) if want.is_error() => return Expr::error(span),
            Some(want) => self.types.class_of(want).is_some_and(|c| self.function_of(c).is_some()),
            None => false,
        };
        if let (true, Some(want)) = (is_function, want) {
            return self.lambda_for(lambda, want, &mut [], &[], None, span);
        }
        if let Some(want) = want.filter(|w| *w != Ty::OBJECT) {
            let shown = self.show(want);
            let mut d = Diagnostic::error(span, format!("a lambda cannot be used as `{shown}`"));
            if let Some(c) = self.types.class_of(want) {
                if self.class(c).kind == ClassKind::Interface {
                    d = d.help("a lambda needs an interface with exactly one method without a body");
                }
            }
            self.report(d);
            return Expr::error(span);
        }
        // With nothing else to go by, the lambda has to say what it takes.
        let mut types = Vec::new();
        for p in &lambda.params {
            types.push(match &p.ty {
                Some(t) => self.resolve_value_type(t),
                None => self.unknown_param(p),
            });
        }
        if types.iter().any(|t| t.is_error()) {
            return Expr::error(span);
        }
        if let Some(p) = lambda.params.iter().find(|p| p.by_ref) {
            self.report(
                Diagnostic::error(p.span, format!("nothing here says that `{}` is a reference", p.name))
                    .help("an interface can: `interface Change { void run(int& value); }`"),
            );
            return Expr::error(span);
        }
        let mut code = self.lambda_code(lambda, &types, None, span);
        if code.ret == Ty::NULL {
            code.ret = Ty::OBJECT;
        }
        let ty = self.function_type(types.clone(), code.ret);
        self.finish_lambda(ty, code, span)
    }

    /// The constructor marked with `@Implicit` that takes a function with `count` parameters.
    pub(crate) fn implicit_function(&mut self, ty: Ty, count: usize) -> Option<(TemplateId, Ty)> {
        self.implicit_constructors(ty).into_iter().find(|(_, param)| {
            let f = self.types.class_of(*param).and_then(|c| self.function_of(c));
            f.is_some_and(|f| f.params.len() == count)
        })
    }

    fn unknown_param(&mut self, p: &Param) -> Ty {
        self.report(
            Diagnostic::error(p.span, format!("the type of `{}` is not known here", p.name))
                .help(format!("write it before the name: `(int {}) -> ...`", p.name)),
        );
        Ty::ERROR
    }

    /// Checks a lambda for an interface whose type arguments may not all be known yet, and
    /// adds what it says about them to `bounds`. `hint` is the type of the first parameter if
    /// nothing else tells.
    pub(crate) fn lambda_for(
        &mut self,
        lambda: &Lambda,
        target: Ty,
        bounds: &mut [Bound],
        fallbacks: &[Ty],
        hint: Option<Ty>,
        span: Span,
    ) -> Expr {
        if let Some((m, param)) = self.implicit_function(target, lambda.params.len()) {
            let e = self.lambda_for(lambda, param, bounds, fallbacks, hint, span);
            return if e.ty.is_error() { e } else { self.construct_implicitly(m, param, e, target) };
        }
        if self.is_key(lambda, target) {
            let target = self.close(target, bounds, fallbacks);
            if let LambdaBody::Expr(body) = &lambda.body {
                if let Some(keys) = keys_of(body) {
                    let lambda = by_keys(&lambda.params[0], keys, span);
                    return self.lambda_for(&lambda, target, bounds, fallbacks, None, span);
                }
            }
            return self.order_by_key(lambda, target, span);
        }
        let class = self.types.class_of(target);
        if let Some(c) = class.filter(|c| self.class(*c).has_any && lambda.params.iter().any(|p| p.ty.is_some())) {
            // `Function<?, ?> f = (Integer x) -> x + 1`: the lambda says what `?` is.
            if !self.types.is_open(target) {
                return self.lambda_for_any(lambda, c, target, span);
            }
        }
        let Some((class, f)) = class.and_then(|c| Some((c, self.function_of(c)?))) else {
            let want = self.close(target, bounds, fallbacks);
            let e = self.lambda(lambda, Some(want), span);
            self.unify(target, e.ty, bounds);
            return e;
        };
        if lambda.params.len() != f.params.len() {
            let count = |n: usize| if n == 1 { "1 parameter".to_string() } else { format!("{n} parameters") };
            let (has, needs) = (count(lambda.params.len()), count(f.params.len()));
            let shown = self.close(target, bounds, fallbacks);
            let shown = self.show(shown);
            self.error(span, format!("this lambda has {has}, but `{shown}` needs {needs}"));
            return Expr::error(span);
        }
        let mut types = Vec::new();
        let mut is_guess = false;
        for (i, p) in lambda.params.iter().enumerate() {
            let param = f.params[i];
            let ty = match &p.ty {
                Some(t) => self.resolve_value_type(t),
                None => {
                    let mut ty = self.subst(param, &known(bounds));
                    if let TyKind::Infer(i) = *self.types.kind(ty) {
                        // `? super T` is a `T`.
                        let of = fallbacks.get(i as usize).copied().unwrap_or(Ty::OBJECT);
                        if self.types.is_open(of) {
                            ty = self.subst(of, &known(bounds));
                        }
                    }
                    if !self.types.is_open(ty) {
                        ty
                    } else if let Some(hint) = hint.filter(|_| i == 0) {
                        // `Map.Entry::getKey` leaves open what is in the entry.
                        is_guess = self.types.class_of(hint).is_some_and(|c| !self.class(c).args.is_empty());
                        hint
                    } else {
                        match self.close(param, bounds, fallbacks) {
                            Ty::OBJECT if matches!(self.types.kind(param), TyKind::Infer(_)) => {
                                self.unknown_param(p)
                            }
                            ty => ty,
                        }
                    }
                }
            };
            if ty.is_error() {
                return Expr::error(span);
            }
            // The body relies on this type, so later arguments cannot change it.
            self.unify_exactly(param, ty, bounds);
            types.push(ty);
        }
        let want = self.subst(f.ret, &known(bounds));
        let ret = Some(want).filter(|t| !self.types.is_open(*t));
        self.is_order = ret == Some(Ty::INT) && self.is_comparator(target);
        // The method of the interface decides which parameters are references.
        let mut lambda = lambda.clone();
        let method = self.template(f.method).ast.clone();
        for (p, first) in lambda.params.iter_mut().zip(&method.params) {
            if p.ty.is_some() && p.by_ref != first.by_ref {
                let is = if first.by_ref { "a reference" } else { "no reference" };
                self.report(
                    Diagnostic::error(p.span, format!("`{}` is {is} in the method that this lambda is for", p.name))
                        .note(first.span, "it is declared here"),
                );
                return Expr::error(span);
            }
            p.by_ref = first.by_ref;
            p.is_final |= first.by_ref && first.is_final;
        }
        let lambda = &lambda;
        let code = self.lambda_code(lambda, &types, ret, span);
        self.is_guess |= is_guess;
        if ret.is_none() {
            let is_plain = self.function_name(self.class(class).template, &self.class(class).args).is_some();
            if code.ret == Ty::VOID {
                self.fns.pop();
                self.error(span, "this lambda has to give a value");
                return Expr::error(span);
            }
            if is_plain && code.ret != Ty::NULL {
                self.unify_exactly(f.ret, code.ret, bounds);
            } else {
                self.unify(f.ret, code.ret, bounds);
            }
        }
        let ty = self.close(target, bounds, fallbacks);
        // A parameter with a type of its own has to agree with the interface.
        let f = self.types.class_of(ty).and_then(|c| self.function_of(c)).unwrap();
        for (i, (have, need)) in types.iter().zip(&f.params).enumerate() {
            if have != need {
                let p = &lambda.params[i];
                let (have, need) = (self.show(*have), self.show(*need));
                self.error(p.span, format!("`{}` is `{have}` here, but it will get `{need}`", p.name));
                self.fns.pop();
                return Expr::error(span);
            }
        }
        self.finish_lambda(ty, code, span)
    }

    /// Whether a type is a `Comparator` in code that is not Java's.
    pub(crate) fn is_comparator(&self, ty: Ty) -> bool {
        let class = self.types.class_of(ty).map(|c| self.class(c).template);
        class.is_some() && class == self.special.comparator && !self.files[self.env.file].is_java
    }

    /// Whether a lambda such as `p -> p.age` says what to sort by.
    pub(crate) fn is_key(&self, lambda: &Lambda, target: Ty) -> bool {
        lambda.params.len() == 1 && self.is_comparator(target)
    }

    /// `Comparator.comparing(lambda)`
    fn order_by_key(&mut self, lambda: &Lambda, target: Ty, span: Span) -> Expr {
        let holder = self.special.comparator.expect("part of the standard library");
        let holder = self.class_templates[holder.0 as usize].raw;
        let name = Sym::new("comparing");
        let found = self.methods_named(holder, name);
        let args = [Arg { name: None, value: node(Ast::Lambda(Rc::new(lambda.clone())), span) }];
        let call = Call { name, at: span, explicit: &[], args: &args, want: Some(target), span };
        let order = self.call_method(&found, None, None, call);
        self.coerce(order, target)
    }

    /// What a function returns that compares two values. A difference may be any number, but
    /// only its sign counts, so 0.5 must not become 0.
    pub(crate) fn order_value(&mut self, e: &ast::Expr) -> Expr {
        let value = self.expr(e, Some(Ty::INT));
        let ty = value.ty;
        if !(matches!(ty, Ty::LONG | Ty::DOUBLE | Ty::FLOAT) || self.big_kind(ty).is_some()) {
            return self.coerce(value, Ty::INT);
        }
        let holder = self.special.order.expect("part of the standard library");
        let holder = self.class_templates[holder.0 as usize].raw;
        let ty = if ty == Ty::FLOAT { Ty::DOUBLE } else { ty };
        let value = self.coerce(value, ty);
        let found = self.methods_named(holder, Sym::new("sign"));
        let method = found.into_iter().find(|m| self.signature(*m).params[..] == [ty]).expect("one for each");
        let callee = ir::Callee::Func(self.instance(method, Vec::new()));
        Expr::new(ExprKind::Call(callee, vec![value]), Ty::INT, e.span)
    }

    fn lambda_for_any(&mut self, lambda: &Lambda, class: ClassId, target: Ty, span: Span) -> Expr {
        let (template, outer, args) = {
            let c = self.class(class);
            (c.template, c.outer, c.args.clone())
        };
        let mut fallbacks = Vec::new();
        let mut open = Vec::new();
        for a in args {
            open.push(match self.types.is_any(a) {
                true => {
                    fallbacks.push(self.types.plain(a));
                    self.types.infer(fallbacks.len() - 1)
                }
                false => a,
            });
        }
        let open = self.instantiate(template, outer, open);
        let ty = self.class(open).ty;
        let mut bounds = vec![Bound::Unknown; fallbacks.len()];
        let e = self.lambda_for(lambda, ty, &mut bounds, &fallbacks, None, span);
        self.coerce(e, target)
    }

    /// Checks the body of a lambda. The function stays open until `finish_lambda`, because the
    /// type of its result may only be known then.
    pub(crate) fn lambda_code(&mut self, lambda: &Lambda, types: &[Ty], ret: Option<Ty>, span: Span) -> Code {
        let unsafe_depth = self.fns.last().map_or(0, |cx| cx.unsafe_depth);
        let has_outer = !self.fns.is_empty();
        let body_want = self.body_want.take();
        let gives_order = std::mem::take(&mut self.is_order);
        self.enter(ret);
        self.cx().gives_order = gives_order;
        self.cx().is_lambda = has_outer;
        self.cx().unsafe_depth = unsafe_depth;
        // The object with the captured variables comes first.
        let object = self.new_local(Sym::new("lambda"), Ty::OBJECT, true, span);
        let mut params = vec![object];
        for (p, ty) in lambda.params.iter().zip(types) {
            let ty = if p.by_ref { self.types.ptr(*ty, false) } else { *ty };
            let id = self.declare_local(p.name, ty, p.is_final, p.span);
            self.cx().info[id.0 as usize].by_ref = p.by_ref;
            params.push(id);
        }
        let names = self.env.names.clone();
        let (stmts, found) = match &lambda.body {
            LambdaBody::Expr(e) => {
                let is_void = ret == Some(Ty::VOID);
                let value = match body_want.filter(|_| ret.is_none()) {
                    _ if gives_order => self.order_value(e),
                    Some(want) => self.expr_wanted(e, Some(want)),
                    None => self.expr(e, ret.filter(|_| !is_void)),
                };
                let found = value.ty;
                let kind = if is_void || (found == Ty::VOID && ret.is_none()) {
                    StmtKind::Expr(value)
                } else {
                    StmtKind::Return(Some(match ret {
                        Some(ret) => self.coerce(value, ret),
                        None => value,
                    }))
                };
                (vec![Stmt { kind, span: e.span }], found)
            }
            LambdaBody::Block(b) => {
                let is_guess = self.is_guess;
                let stmts = self.stmts(&b.stmts);
                self.is_guess = is_guess;
                let returns = std::mem::take(&mut self.cx().returns);
                // A lambda that only throws fits any type of result, like `null` does.
                let nothing = if self.cx().flow.live { Ty::VOID } else { Ty::NULL };
                let mut found = returns.first().copied().unwrap_or(nothing);
                for ty in returns.iter().skip(1) {
                    found = self.join_types(found, *ty);
                }
                let result = ret.unwrap_or(found);
                if self.cx().flow.live && result != Ty::VOID && !result.is_error() {
                    self.missing_return(result, "this lambda", b.span);
                }
                (stmts, found)
            }
        };
        self.env.names = names;
        Code { params, stmts, ret: ret.unwrap_or(found) }
    }

    /// The type of a lambda that returns values of both types.
    fn join_types(&mut self, a: Ty, b: Ty) -> Ty {
        let value = |ty| Expr::new(ExprKind::Local(LocalId(0)), ty, Span::default());
        if a == b || b.is_error() {
            return a;
        }
        self.common_type(&value(a), &value(b), None).unwrap_or(a)
    }

    /// Creates the object for a lambda whose type is now known.
    fn finish_lambda(&mut self, ty: Ty, code: Code, span: Span) -> Expr {
        let interface = self.types.class_of(ty).expect("an interface");
        let interface = self.without_wildcards(interface);
        let f = self.function_of(interface).expect("a functional interface");
        let mut stmts = code.stmts;
        if code.ret != f.ret && f.ret != Ty::VOID {
            convert_returns(&mut stmts, &mut |e| self.coerce(e, f.ret));
        }
        let cx = self.cx();
        let captured: Vec<CapturedVar> = cx
            .captures
            .iter()
            .map(|&(cell, local)| {
                let local = &cx.locals[local.0 as usize];
                CapturedVar { name: local.name, ty: local.ty, cell, constant: None }
            })
            .collect();
        let params = code.params.iter().map(|p| cx.locals[p.0 as usize].ty).collect();
        let body = self.leave(code.params, stmts);
        let func = self.add_func(
            ir::Func {
                name: "lambda".into(),
                linkage: ir::Linkage::Eer,
                params,
                has_this: false,
                changes_this: false,
                c_variadic: false,
                ret: f.ret,
                body: Some(body),
                span,
                is_std: self.sources.is_std(span),
                inline: false,
                class: None,
                class_init: None,
                has_effects: false,
            },
            Origin::Finished,
        );
        let class = self.add_lambda_class(interface, func, captured.clone(), span);
        self.mark_live(class);
        let captures = captured
            .iter()
            .enumerate()
            .map(|(slot, v)| (class, slot as u32, self.variable(v.cell).expect("it was captured from here")))
            .collect();
        let new = New {
            class,
            constructor: None,
            args: Vec::new(),
            presets: Vec::new(),
            captures,
            after: None,
        };
        let object = Expr::new(ExprKind::New(Box::new(new)), self.class(class).ty, span);
        self.upcast(object, ty)
    }

    // ----- method references -----

    pub(crate) fn method_ref(&mut self, r: &MethodRef, want: Option<Ty>, span: Span) -> Expr {
        if self.suggest_references(r) {
            return Expr::error(span);
        }
        match want {
            Some(want) if want.is_error() => Expr::error(span),
            Some(want) => self.method_ref_for(r, want, &mut [], &[], span),
            None if r.is_function() => {
                self.function_without_type(r.name, span);
                Expr::error(span)
            }
            None => {
                self.report(
                    Diagnostic::error(span, "the type of this method reference is not known here")
                        .help("give the variable a type: `(int) -> String show = Integer::toString;`"),
                );
                Expr::error(span)
            }
        }
    }

    /// The functions that a plain name can call, if it is not a variable.
    pub(crate) fn functions_called(&mut self, name: Sym, span: Span) -> Vec<TemplateId> {
        if self.files[self.env.file].is_java || self.find_name(name, span).is_some() {
            return Vec::new();
        }
        let found = self.find_callable(name, span).found;
        if found.is_empty() { self.global_functions(name) } else { found }
    }

    /// The arguments of a call, with a lambda for each that is the name of a function.
    pub(crate) fn with_functions(&mut self, args: &[Arg]) -> Option<Vec<Arg>> {
        let mut changed = None;
        for (i, arg) in args.iter().enumerate() {
            if let Some(value) = self.as_function(&arg.value) {
                changed.get_or_insert_with(|| args.to_vec())[i].value = value;
            }
        }
        changed
    }

    /// The arguments of `list.addAll(items)` or `new HashSet<int>(items)`, where an array is used as a list.
    /// `found` is what could be called. Gives nothing if no argument is an array.
    pub(crate) fn with_lists(&mut self, class: ClassId, found: &[TemplateId], args: &[Arg]) -> Option<Vec<Arg>> {
        if self.files[self.env.file].is_java || self.env.file == STD || args.is_empty() {
            return None;
        }
        let collection = self.files[STD].classes[&Sym::new("Collection")];
        self.super_instance(class, collection)?;
        let takes_array = |c: &mut Self, m: &TemplateId| {
            let sig = c.signature(*m);
            sig.params.iter().any(|ty| c.types.elem(*ty).is_some())
        };
        if found.iter().any(|m| takes_array(self, m)) {
            return None;
        }
        let mut changed = None;
        for (i, arg) in args.iter().enumerate() {
            let is_open = matches!(strip_parens(&arg.value).kind, Ast::ListLit(_) | Ast::MapLit(_) | Ast::ArrayInit(_));
            if is_open || super::call::is_deferred(&arg.value) {
                continue;
            }
            let ty = self.quietly(|c| c.expr(&arg.value, None).ty);
            if ty.is_some_and(|ty| self.types.elem(ty).is_some()) {
                let at = arg.value.span;
                let callee = Box::new(node(Ast::Name(Sym::new("$listOf")), at));
                let given = vec![Arg { name: None, value: arg.value.clone() }];
                let list = node(Ast::Call { callee, type_args: Vec::new(), args: given }, at);
                changed.get_or_insert_with(|| args.to_vec())[i].value = list;
            }
        }
        changed
    }

    /// `isEven` as a function, or `isEven && !isBig`, which is short for
    /// `x -> isEven(x) && !isBig(x)`. Gives nothing for other expressions.
    pub(crate) fn as_function(&mut self, e: &ast::Expr) -> Option<ast::Expr> {
        let plain = strip_parens(e);
        if let Ast::Name(name) = plain.kind {
            let is_print = name.as_str() == "print" && !self.files[self.env.file].is_java;
            if self.functions_called(name, e.span).is_empty() && !(is_print && self.find_name(name, e.span).is_none()) {
                return None;
            }
            let r = MethodRef { ty: None, base: None, type_args: Vec::new(), name };
            return Some(node(Ast::MethodRef(Box::new(r)), plain.span));
        }
        if !matches!(plain.kind, Ast::And(..) | Ast::Or(..) | Ast::Unary(ast::UnOp::Not, _)) {
            return None;
        }
        if self.files[self.env.file].is_java {
            return None;
        }
        let mut counts = None;
        if !self.count_params(plain, &mut counts) {
            return None;
        }
        // With several to choose from, the usual one has a single parameter.
        let counts = counts?;
        let count = if counts.contains(&1) { 1 } else { *counts.first()? };
        let names: Vec<Sym> = (0..count).map(|i| Sym::new(&format!("argument {}", i + 1))).collect();
        let param = |&name: &Sym| Param {
            name, span: e.span, ty: None, default: None, variadic: false, is_final: false, by_ref: false,
        };
        let params = names.iter().map(param).collect();
        let body = LambdaBody::Expr(call_each(plain, &names));
        Some(node(Ast::Lambda(Rc::new(Lambda { params, body })), e.span))
    }

    /// Whether this only consists of functions. `counts` gets the numbers of parameters that all
    /// of them can have.
    fn count_params(&mut self, e: &ast::Expr, counts: &mut Option<Vec<usize>>) -> bool {
        let name = match &strip_parens(e).kind {
            Ast::And(a, b) | Ast::Or(a, b) => return self.count_params(a, counts) && self.count_params(b, counts),
            Ast::Unary(ast::UnOp::Not, a) => return self.count_params(a, counts),
            Ast::Name(name) => *name,
            _ => return false,
        };
        let found = self.functions_called(name, e.span);
        if found.is_empty() && self.find_name(name, e.span).is_none() {
            // A wrong name, next to a right one. The call says so.
            return true;
        }
        let mut own: Vec<usize> = found.iter().map(|m| self.template(*m).ast.params.len()).collect();
        if own.is_empty() {
            let ty = match self.quietly(|c| c.name(name, e.span).ty) {
                Some(ty) if !ty.is_error() => ty,
                _ => return false,
            };
            let Some(f) = self.types.class_of(ty).and_then(|c| self.function_of(c)) else { return false };
            own.push(f.params.len());
        }
        own.sort();
        own.dedup();
        if let Some(others) = counts {
            own.retain(|n| others.contains(n));
        }
        *counts = Some(own);
        true
    }

    pub(crate) fn function_without_type(&mut self, name: Sym, span: Span) {
        let d = Diagnostic::error(span, format!("`{name}` is a function, and nothing says what to do with it here"));
        self.report(d.help(format!("to call it, write `{name}(...)`")).help(format!(
            "to store it, give the variable a type: `(int) -> boolean test = {name};`"
        )));
    }

    /// `Type::method` is short for a lambda that calls the method.
    pub(crate) fn method_ref_for(
        &mut self,
        r: &MethodRef,
        target: Ty,
        bounds: &mut [Bound],
        fallbacks: &[Ty],
        span: Span,
    ) -> Expr {
        if self.suggest_references(r) {
            return Expr::error(span);
        }
        let implicit = self.implicit_constructors(target);
        let mut functions = implicit.iter().filter(|(_, p)| self.types.class_of(*p).is_some());
        if let Some(&(m, param)) = functions.next() {
            let e = self.method_ref_for(r, param, bounds, fallbacks, span);
            return if e.ty.is_error() { e } else { self.construct_implicitly(m, param, e, target) };
        }
        let Some(f) = self.types.class_of(target).and_then(|c| self.function_of(c)) else {
            let want = self.close(target, bounds, fallbacks);
            if want != target {
                let e = self.method_ref_for(r, want, &mut [], &[], span);
                self.unify(target, e.ty, bounds);
                return e;
            }
            let shown = self.show(want);
            self.error(span, format!("a method reference cannot be used as `{shown}`"));
            return Expr::error(span);
        };
        let count = f.params.len();
        let names: Vec<Sym> = (0..count).map(|i| Sym::new(&format!("argument {}", i + 1))).collect();
        let arg = |i: usize| Arg { name: None, value: node(Ast::Name(names[i]), span) };
        let args: Vec<Arg> = (0..count).map(arg).collect();
        let call = |base: ast::Expr, args: Vec<Arg>| {
            let callee = Ast::Field { base: Box::new(base), name: r.name, name_span: span };
            let type_args = r.type_args.clone();
            node(Ast::Call { callee: Box::new(node(callee, span)), type_args, args }, span)
        };
        let params = names.iter().map(|&name| Param { name, span, ty: None, default: None, variadic: false, is_final: false, by_ref: false });
        let mut lambda = |c: &mut Self, body: ast::Expr, hint: Option<Ty>| {
            let lambda = Lambda { params: params.clone().collect(), body: LambdaBody::Expr(body) };
            c.lambda_for(&lambda, target, bounds, fallbacks, hint, span)
        };
        if r.is_function() {
            let callee = Box::new(node(Ast::Name(r.name), span));
            return lambda(self, node(Ast::Call { callee, type_args: Vec::new(), args }, span), None);
        }
        // `value::method`, unless the name before `::` is a type.
        let is_type = match &r.base {
            None => true,
            Some(base) => r.ty.is_some() && self.is_type_name(base),
        };
        if !is_type {
            let base = r.base.as_ref().unwrap();
            if matches!(base.kind, Ast::This | Ast::Super) {
                return lambda(self, call(base.clone(), args), None);
            }
            // The object is worked out once, when the reference is made.
            let object = self.expr(base, None);
            if object.ty.is_error() {
                return object;
            }
            let mut object = object;
            let is_new = matches!(object.kind, ExprKind::New(_));
            if self.types.is_ref(object.ty) && !is_new {
                // Java finds out now if there is no object.
                let class = self.special.objects.expect("part of the standard library");
                let raw = self.class_templates[class.0 as usize].raw;
                let checks = self.methods_named(raw, Sym::new("requireNonNull"));
                let check = checks.into_iter().find(|m| self.template(*m).ast.params.len() == 1);
                let f = self.instance(check.expect("part of the library"), vec![object.ty]);
                let (ty, span) = (object.ty, object.span);
                object = Expr::new(ExprKind::Call(ir::Callee::Func(f), vec![object]), ty, span);
            }
            return self.with_hidden(object, |c, object| lambda(c, call(object, args), None));
        }
        let ty = r.ty.as_ref().unwrap();
        if r.name.as_str() == "new" {
            let kind = match &ty.kind {
                // `int[]::new`
                TypeExprKind::Array(elem) => {
                    let dims = args.into_iter().map(|a| a.value).collect();
                    Ast::NewArray { elem: (**elem).clone(), dims, extra_dims: 0 }
                }
                // `ArrayList::new` works out the type arguments, like `new ArrayList<>()`.
                TypeExprKind::Named { path, args: written } if written.is_empty() => {
                    let is_generic = match self.find_type(path) {
                        Some(TypeName::Class(id, _)) => {
                            !self.class_templates[id.0 as usize].ast.type_params.is_empty()
                        }
                        _ => false,
                    };
                    let kind = match is_generic {
                        true => TypeExprKind::Diamond { path: path.clone() },
                        false => ty.kind.clone(),
                    };
                    Ast::New { ty: TypeExpr { kind, span: ty.span }, args, body: None }
                }
                _ => Ast::New { ty: ty.clone(), args, body: None },
            };
            return lambda(self, node(kind, span), None);
        }
        let of = self.resolve_type(ty);
        if of.is_error() {
            return Expr::error(span);
        }
        let Some(class) = self.class_for(of) else {
            let shown = self.show(of);
            self.error(span, format!("`{shown}` has no methods"));
            return Expr::error(span);
        };
        let found = self.methods_named(class, r.name);
        let is_static = found.iter().any(|m| self.template(*m).is_static && self.takes(*m, count));
        if is_static {
            let TypeExprKind::Named { path, .. } = &ty.kind else {
                self.error(span, "this type has no static methods");
                return Expr::error(span);
            };
            let mut base = node(Ast::Name(path[0]), ty.span);
            for name in &path[1..] {
                base = node(Ast::Field { base: Box::new(base), name: *name, name_span: ty.span }, ty.span);
            }
            return lambda(self, call(base, args), None);
        }
        let on_object = |m: &TemplateId| !self.template(*m).is_static && count > 0 && self.takes(*m, count - 1);
        if !found.iter().any(on_object) {
            let shown = self.show(of);
            let msg = format!("`{shown}` has no method `{}` that takes these arguments", r.name);
            let mut d = Diagnostic::error(span, msg);
            for m in found.iter().take(3) {
                let text = self.describe(*m);
                d = d.help(format!("there is `{text}`"));
            }
            self.report(d);
            return Expr::error(span);
        }
        // The first argument is the object that the method is called on.
        let mut args = args.into_iter();
        let object = args.next().unwrap().value;
        lambda(self, call(object, args.collect()), Some(of))
    }

    /// Whether the text before `::` names a type and not a variable.
    pub(crate) fn is_type_name(&mut self, e: &ast::Expr) -> bool {
        let mut path = Vec::new();
        let mut e = e;
        loop {
            match &e.kind {
                Ast::Name(name) => {
                    path.push(*name);
                    break;
                }
                Ast::Field { base, name, .. } => {
                    path.push(*name);
                    e = base;
                }
                _ => return false,
            }
        }
        path.reverse();
        self.find_name(path[0], e.span).is_none() && self.find_type(&path).is_some()
    }

    /// Works out a value once and lets `f` refer to it by a name that no program can use.
    pub(crate) fn with_hidden(&mut self, value: Expr, f: impl FnOnce(&mut Self, ast::Expr) -> Expr) -> Expr {
        let span = value.span;
        let name = Sym::new(ast::HIDDEN);
        let id = self.new_local(name, value.ty, true, span);
        let store = Stmt { kind: StmtKind::Let(id, Some(value)), span };
        let result = self.scoped(|c| {
            c.cx().scopes.last_mut().unwrap().push((name, id));
            f(c, node(Ast::Name(name), span))
        });
        super::call::after(vec![store], result)
    }

    // ----- from one kind of function to another -----

    /// Whether a function value can be wrapped to become another kind of function, such as
    /// `(int) -> int` for `Function<Integer, Integer>`.
    pub(crate) fn can_adapt(&mut self, class: ClassId, target: ClassId) -> bool {
        let (Some(from), Some(to)) = (self.function_of(class), self.function_of(target)) else {
            return false;
        };
        let value = |ty| Expr::new(ExprKind::Local(LocalId(0)), ty, Span::default());
        from.params.len() == to.params.len()
            && to.params.iter().zip(&from.params).all(|(a, b)| self.can_coerce(&value(*a), *b))
            && (to.ret == Ty::VOID || self.can_coerce(&value(from.ret), to.ret))
    }

    pub(crate) fn adapt_function(&mut self, e: Expr, to: Ty) -> Expr {
        let span = e.span;
        let class = self.types.class_of(e.ty).unwrap();
        let from = self.function_of(class).unwrap();
        let name = self.template(from.method).ast.name;
        let method = MethodRef { ty: None, base: None, type_args: Vec::new(), name };
        self.with_hidden(e, |c, object| {
            let method = MethodRef { base: Some(object), ..method };
            c.method_ref_for(&method, to, &mut [], &[], span)
        })
    }
}

/// Changes the value of every `return` in the code of a lambda.
fn convert_returns(stmts: &mut [Stmt], f: &mut dyn FnMut(Expr) -> Expr) {
    ir::change_stmts(stmts, &mut |s| {
        if let StmtKind::Return(Some(e)) = s {
            let value = std::mem::replace(e, Expr::error(e.span));
            *e = f(value);
        }
    });
}

/// Calls every function in `isEven && !isBig` with these arguments.
fn call_each(e: &ast::Expr, names: &[Sym]) -> ast::Expr {
    let both = |a: &ast::Expr, b: &ast::Expr| (Box::new(call_each(a, names)), Box::new(call_each(b, names)));
    let kind = match &e.kind {
        Ast::Paren(a) => Ast::Paren(Box::new(call_each(a, names))),
        Ast::Unary(op, a) => Ast::Unary(*op, Box::new(call_each(a, names))),
        Ast::And(a, b) => {
            let (a, b) = both(a, b);
            Ast::And(a, b)
        }
        Ast::Or(a, b) => {
            let (a, b) = both(a, b);
            Ast::Or(a, b)
        }
        _ => {
            let args = names.iter().map(|n| Arg { name: None, value: node(Ast::Name(*n), e.span) }).collect();
            Ast::Call { callee: Box::new(e.clone()), type_args: Vec::new(), args }
        }
    };
    node(kind, e.span)
}

/// The keys in `p -> [p.age, p.name]`.
fn keys_of(body: &ast::Expr) -> Option<&[ast::Expr]> {
    match &strip_parens(body).kind {
        Ast::ListLit(keys) if !keys.is_empty() => Some(keys),
        _ => None,
    }
}

/// `p -> [p.age, p.name]` for a `Comparator`: compares the first keys, and the next ones only if those are equal.
/// It is the same as this, where `p` is first one and then the other:
/// `(a, b) -> { var p = a; var x = p.age; p = b; int order = $compare(x, p.age); if (order != 0) return order; ... }`
fn by_keys(param: &Param, keys: &[ast::Expr], span: Span) -> Lambda {
    let name = |text: &str, at| node(Ast::Name(Sym::new(text)), at);
    let stmt = |kind, span| ast::Stmt { kind, span };
    let var = |name, ty, init, span| {
        let vars = vec![ast::Declarator { name, span, ty, init: Some(init), by_ref: false }];
        stmt(ast::StmtKind::Var(ast::VarDecl { is_final: false, vars }), span)
    };
    let of = |value: &str| {
        let (place, value) = (node(Ast::Name(param.name), param.span), name(value, param.span));
        let set = Ast::Assign { op: None, target: Box::new(place), value: Box::new(value) };
        stmt(ast::StmtKind::Expr(node(set, param.span)), param.span)
    };
    let mut stmts = vec![var(param.name, None, name("one of two", param.span), param.span)];
    for (i, key) in keys.iter().enumerate() {
        let (at, first, order) = (key.span, format!("key {i}"), format!("order {i}"));
        if i > 0 {
            stmts.push(of("one of two"));
        }
        stmts.push(var(Sym::new(&first), None, key.clone(), at));
        stmts.push(of("other of two"));
        let args = [name(&first, at), key.clone()].map(|value| Arg { name: None, value }).to_vec();
        let call = Ast::Call { callee: Box::new(name("$compare", at)), type_args: Vec::new(), args };
        if i + 1 == keys.len() {
            stmts.push(stmt(ast::StmtKind::Return(Some(node(call, at))), at));
            break;
        }
        stmts.push(var(Sym::new(&order), None, node(call, at), at));
        let zero = node(Ast::Int { value: 0, suffix: crate::lexer::IntSuffix::None, decimal: true }, at);
        let differs = Ast::Binary(ast::BinOp::Ne, Box::new(name(&order, at)), Box::new(zero));
        let then = Box::new(stmt(ast::StmtKind::Return(Some(name(&order, at))), at));
        stmts.push(stmt(ast::StmtKind::If { cond: node(differs, at), then, els: None }, at));
    }
    let params = ["one of two", "other of two"].map(|name| Param { name: Sym::new(name), ..param.clone() }).to_vec();
    Lambda { params, body: LambdaBody::Block(ast::Block { stmts, span }) }
}
