//! Calls: finding the right function and matching arguments to parameters.

use super::access::Base;
use super::infer::{known, Bound};
use super::overload::Hint;
use super::resolve::Big;
use super::*;
use crate::ast::{Arg, BinOp, ExprKind as Ast, FuncKind, StmtKind as AstStmt, TypeExpr};
use crate::ast::UnOp as AstUnOp;
use crate::diag::closest;
use crate::ir::{Const, Callee, Expr, ExprKind, Stmt, UnOp};
use crate::parser::strip_parens;

/// Where the value of one parameter comes from.
#[derive(Clone, Debug, PartialEq)]
enum Source {
    /// The argument at this position.
    Arg(usize),
    /// Any number of arguments: `f(int... values)`.
    Rest(Vec<usize>),
    Default,
}

/// Why arguments do not match a function's parameters.
enum MapError {
    TooMany,
    Missing(Sym),
    NoSuchName(usize),
    Twice(usize),
}

/// A function that a call may mean.
#[derive(Clone)]
struct Candidate {
    id: TemplateId,
    sig: Rc<Sig>,
    map: Vec<Source>,
    bounds: Vec<Bound>,
    /// The arguments for `int... values` are single values and not one array.
    expand: bool,
    /// The argument for `int... values` waits for its type, but it is known to be an array.
    is_array: bool,
    /// What each argument is converted to, as far as that is known without its lambdas.
    types: Vec<Ty>,
}

/// The function that a call turned out to mean.
pub(crate) struct Matched {
    pub id: TemplateId,
    pub type_args: Vec<Ty>,
    /// A value for each parameter; `None` for the default value.
    pub values: Vec<Option<Expr>>,
    pub ret: Ty,
    /// Works out named arguments that are not in the order of the parameters.
    pub before: Vec<Stmt>,
}

/// How hard to try to make arguments fit. As in Java, a function that takes them as they are
/// is better than one that needs boxing.
#[derive(Clone, Copy, PartialEq)]
enum Rule {
    Strict,
    Boxing,
    Any,
}

/// The functions of `Globals` for a list or an array that can also be written after it.
pub(crate) const AFTER_DOT: &[&str] = &[
    "sort", "sorted", "reverse", "shuffle", "swap", "rotate", "fill", "replace", "slice", "resized", "equal", "binarySearch", "lowerBound", "upperBound", "sum", "mean", "dot", "max", "min", "count", "join", "indexOf", "contains",
    "any", "all", "groupBy", "countBy", "toArray", "toIntArray", "toLongArray", "toDoubleArray", "toSet", "toMap",
    "take", "skip", "takeWhile", "skipWhile", "distinct", "flatten", "toList", "reduce", "find",
];

impl<'a> Checker<'a> {
    pub(crate) fn call(
        &mut self,
        callee: &ast::Expr,
        type_args: &[TypeExpr],
        args: &[Arg],
        want: Option<Ty>,
        span: Span,
    ) -> Expr {
        let callee = strip_parens(callee);
        let named = self.with_functions(args);
        let args = named.as_deref().unwrap_or(args);
        let explicit: Vec<Ty> = type_args.iter().map(|t| self.type_arg(t)).collect();
        match &callee.kind {
            Ast::Name(name) => self.call_name(*name, callee.span, &explicit, args, want, span),
            Ast::Field { base, name, name_span } => {
                self.call_member(base, *name, *name_span, &explicit, args, want, span)
            }
            Ast::This | Ast::Super => {
                self.check_anyway(args);
                let word = if matches!(callee.kind, Ast::This) { "this" } else { "super" };
                let msg = format!("`{word}(...)` can only be the first line of a constructor");
                self.error(span, msg);
                Expr::error(span)
            }
            _ => {
                let f = self.expr(callee, None);
                self.call_value(f, args, want, span)
            }
        }
    }

    /// After an error, still looks for mistakes in the arguments.
    pub(crate) fn check_anyway(&mut self, args: &[Arg]) {
        for a in args.iter().filter(|a| !is_deferred(&a.value)) {
            self.expr(&a.value, None);
        }
    }

    fn call_name(
        &mut self,
        name: Sym,
        at: Span,
        explicit: &[Ty],
        args: &[Arg],
        want: Option<Ty>,
        span: Span,
    ) -> Expr {
        let is_unused = std::mem::take(&mut self.is_unused);
        if let Some(id) = self.find_local(name).filter(|id| self.cx().info[id.0 as usize].alias.is_none()) {
            let ty = self.cx().locals[id.0 as usize].ty;
            // Java never calls a variable, so there, a method may share its name.
            let is_function = self.types.class_of(ty).is_some_and(|c| {
                self.special.functions.values().any(|f| *f == self.class(c).template)
            });
            if self.is_callable(ty) && (is_function || !self.has_method(name)) {
                let f = self.name(name, at);
                return self.call_value(f, args, want, span);
            }
        }
        let mut methods = self.find_callable(name, at);
        // In a class with its own `max()`, `max(a, b)` is still the one that everybody has.
        if !methods.found.is_empty() && !self.files[self.env.file].is_java && self.env.file != STD {
            let all = self.global_functions(name);
            let call = Call { name, at, explicit, args, want, span };
            if !all.is_empty()
                && self.quietly(|c| c.call_method(&methods.found, methods.object.clone(), None, call)).is_none()
                && self.quietly(|c| c.call_method(&all, None, None, call)).is_some()
            {
                methods.found = Vec::new();
            }
            // In a record with a function `f`, `f(1)` calls it. Only `f()` is the accessor.
            if !methods.found.iter().any(|m| self.takes(*m, args.len()))
                && self.find_name(name, at).is_some()
                && self.quietly(|c| c.name(name, at)).is_some_and(|f| self.is_callable(f.ty))
            {
                methods.found = Vec::new();
            }
        }
        if !methods.found.is_empty() {
            let call = Call { name, at, explicit, args, want, span };
            return self.call_method(&methods.found, methods.object, None, call);
        }
        let mut found = self.global_functions(name);
        let variable = self.find_name(name, at);
        // In `int max = max(a);` the variable has no value yet, but nobody wants it either.
        let is_plain = match &variable {
            Some(super::names::Named::Local(id)) => {
                let ty = self.cx().locals[id.0 as usize].ty;
                !ty.is_error() && !self.is_callable(ty)
            }
            _ => false,
        };
        let is_variable = variable.is_some();
        if is_variable && !is_plain {
            let f = self.name(name, at);
            if f.ty.is_error() || self.is_callable(f.ty) {
                return self.call_value(f, args, want, span);
            }
        }
        self.explain_built_in(name, at);
        // As in Java, a function and a variable that is none may share a name.
        // If nothing fits, the variable is more likely what was meant.
        let fits = |c: &mut Self| {
            let call = Call { name, at, explicit, args, want, span };
            c.quietly(|c| c.call_method(&found, None, None, call)).is_some()
        };
        let is_known = matches!(name.as_str(), "print" | "input" | "fromJson" | "changed");
        if is_variable && !is_known && (found.is_empty() || !fits(self)) {
            // A mistake in an argument is enough of a reason.
            let before = self.diags.len();
            self.check_anyway(args);
            if found.is_empty() || self.diags.len() == before {
                self.error(at, format!("`{name}` is a variable, not a function"));
            }
            return Expr::error(span);
        }
        if name.as_str() == "changed" && !self.files[self.env.file].is_java {
            return self.changed(args, span);
        }
        if name.as_str() == "print" {
            return self.print(args, span);
        }
        if name.as_str() == "printf" && !self.is_format(args) {
            return self.print_on(args, span);
        }
        if matches!(name.as_str(), "fromJson" | "$fromJson") {
            let call = Call { name, at, explicit, args, want, span };
            return self.from_json(call);
        }
        if name.as_str() == "search" && !self.files[self.env.file].is_java && (2..=4).contains(&args.len()) {
            let variant = self.quietly(|c| c.search_variant(args)).flatten();
            let (variant, types) = variant.unwrap_or(("search", Vec::new()));
            let explicit = if explicit.is_empty() { &types[..] } else { explicit };
            let found = self.global_functions(Sym::new(variant));
            let call = Call { name, at, explicit, args, want, span };
            return self.call_method(&found, None, None, call);
        }
        if name.as_str() == "$memo" {
            return self.memo(args, want, span);
        }
        if name.as_str() == "$constant" {
            let found = self.readers("constant");
            let call = Call { name, at, explicit, args, want, span };
            return self.call_method(&found, None, None, call);
        }
        if name.as_str() == "$default" {
            return self.json_default(args).unwrap_or_else(|| Expr::error(span));
        }
        if name.as_str() == "$json" {
            let holder = self.special.json.expect("part of the standard library");
            let found = self.static_methods(self.class_templates[holder.0 as usize].raw, Sym::new("of"));
            let call = Call { name: Sym::new("fromJson"), at, explicit, args, want, span };
            return self.call_method(&found, None, None, call);
        }
        if matches!(name.as_str(), "input" | "$input") {
            let call = Call { name, at, explicit, args, want, span };
            return self.input(call);
        }
        if !found.is_empty() {
            // Without a list of results that nobody wants, `multithread(n, i -> a[i] = i)` is much
            // faster.
            let is_action = |a: &Arg| match &strip_parens(&a.value).kind {
                Ast::Lambda(l) => matches!(&l.body, ast::LambdaBody::Expr(e) if is_statement(e)),
                _ => false,
            };
            if is_unused && args.last().is_some_and(is_action) {
                found.retain(|m| self.signature(*m).ret == Ty::VOID);
            }
            let named = self.with_model_name(name, args);
            let call = Call { name, at, explicit, args: named.as_deref().unwrap_or(args), want, span };
            return self.call_method(&found, None, None, call);
        }
        self.check_anyway(args);
        if matches!(self.find_type(&[name]), Some(TypeName::Class(..))) {
            self.report(
                Diagnostic::error(at, format!("`{name}` is a class, not a function"))
                    .help(format!("to create an object, write `new {name}(...)`")),
            );
        } else {
            self.unknown_name(name, at, "function");
        }
        Expr::error(span)
    }

    /// `expModel(forest)` saves the model as `forest`, unless the call says another name.
    fn with_model_name(&self, function: Sym, args: &[Arg]) -> Option<Vec<Arg>> {
        // How many arguments come before the name.
        let count = match function.as_str() {
            "expModel" => 2,
            "expBest" => 3,
            _ => return None,
        };
        let Ast::Name(variable) = &strip_parens(&args.first()?.value).kind else { return None };
        if args.len() > count || args.iter().any(|a| a.name.is_some_and(|(n, _)| n.as_str() == "name")) {
            return None;
        }
        let span = args[0].value.span;
        let value = node(Ast::Str(variable.as_str().into()), span);
        let mut all = args.to_vec();
        all.push(Arg { name: Some((Sym::new("name"), span)), value });
        Some(all)
    }

    #[allow(clippy::too_many_arguments)]
    fn call_member(
        &mut self,
        base: &ast::Expr,
        name: Sym,
        at: Span,
        explicit: &[Ty],
        args: &[Arg],
        want: Option<Ty>,
        span: Span,
    ) -> Expr {
        if super::ask::is_mark(name) {
            self.suggest_after(base);
            return Expr::error(span);
        }
        let call = Call { name, at, explicit, args, want, span };
        // In `by(p -> p.age).then(p -> p.name)`, what is wanted in the end tells what `p` is.
        let is_order = matches!(name.as_str(), "then" | "thenComparing" | "reversed");
        if let Some(want) = want.filter(|w| is_order && matches!(base.kind, Ast::Call { .. }) && self.is_comparator(*w)) {
            let object = self.expr(base, Some(want));
            if object.ty.is_error() {
                self.check_anyway(args);
                return Expr::error(span);
            }
            return self.call_on(object, call);
        }
        // `groups[key].add(x)` creates the list if there is none.
        if adds(name.as_str()) && matches!(strip_parens(base).kind, Ast::Index(..)) && !self.files[self.env.file].is_java {
            let object = self.collection(base, false);
            if object.ty.is_error() {
                self.check_anyway(args);
                return Expr::error(span);
            }
            return self.call_on(object, call);
        }
        match self.base(base) {
            Base::Error => {
                // Even without a type for `p`, it is clear that this is an order.
                let failed = self.failed.filter(|c| is_order && self.is_comparator(self.class(*c).ty));
                self.check_anyway(args);
                self.failed = failed;
                Expr::error(span)
            }
            Base::Class(c) => {
                let found = self.methods_named(c, name);
                if !found.is_empty() {
                    self.check_modern(c, name, base.span.to(at));
                    return self.call_method(&found, None, None, call);
                }
                if let Some(id) = self.find_static(c, name) {
                    let f = self.global(id, at);
                    return self.call_value(f, args, want, span);
                }
                self.check_anyway(args);
                let class = self.class_template(c).name.clone();
                self.unknown_method(c, name, at, &class);
                Expr::error(span)
            }
            Base::Super(object, parent) => {
                let found = self.methods_named(parent, name);
                if found.is_empty() {
                    self.check_anyway(args);
                    let class = self.class(parent).name.clone();
                    self.unknown_method(parent, name, at, &class);
                    return Expr::error(span);
                }
                self.call_method(&found, Some(object), Some(parent), call)
            }
            Base::Program => {
                let found = self.find_functions(name);
                if !found.is_empty() {
                    return self.call_method(&found, None, None, call);
                }
                self.check_anyway(args);
                self.unknown_name(name, at, "function");
                Expr::error(span)
            }
            Base::Value(object) => self.call_on(object, call),
        }
    }

    /// `object.name(args)`
    fn call_on(&mut self, object: Expr, call: Call) -> Expr {
        let Call { name, at, args, want, span, .. } = call;
        let object = self.through_pointer(object, name);
        if let Some((mut elem, _)) = self.types.fixed(object.ty) {
            if name.as_str() != "clone" || !args.is_empty() {
                self.check_anyway(args);
                self.report(
                    Diagnostic::error(at, "an array stored in place has no methods other than `clone()`")
                        .help(format!("`clone()` makes an ordinary array: `values.clone().{name}(...)`")),
                );
                return Expr::error(span);
            }
            let mut dims = 1;
            while let Some((inner, _)) = self.types.fixed(elem) {
                (elem, dims) = (inner, dims + 1);
            }
            let ty = (0..dims).fold(elem, |ty, _| self.types.array(ty));
            return Expr::new(ExprKind::ToArray(Box::new(object)), ty, span);
        }
        let shown = self.show(object.ty);
        let Some(c) = self.class_for(object.ty) else {
            self.check_anyway(args);
            self.error(at, format!("`{shown}` has no methods"));
            return Expr::error(span);
        };
        if self.types.elem(object.ty).is_some() {
            self.mark_live(c);
        }
        let mut found = self.methods_named(c, name);
        if matches!(name.as_str(), "addAll" | "removeAll" | "retainAll" | "containsAll") {
            if let Some(args) = self.with_lists(c, &found, args) {
                return self.call_on(object, Call { args: &args, ..call });
            }
        }
        self.check_stream(&found, name, at);
        // `c.isDigit()` and `n.toString(2)`, which are `Character.isDigit(c)` and so on in Java.
        if self.wrapped(c).is_some() && !self.files[self.env.file].is_java && self.env.file != STD {
            let (all, own): (Vec<_>, Vec<_>) = found.iter().partition(|m| self.template(**m).is_static);
            let fits = |s: &mut Self| {
                let object = object.clone();
                s.quietly(|s| s.call_method(&own, Some(object), None, call)).is_some()
            };
            if !all.is_empty() && (own.is_empty() || !fits(self)) {
                return self.with_hidden(object, |s, object| {
                    let first = Arg { name: None, value: object };
                    let args: Vec<Arg> = std::iter::once(first).chain(args.iter().cloned()).collect();
                    s.call_method(&all, None, None, Call { args: &args, ..call })
                });
            }
            found = own;
        }
        // `list.sort()`, for which Java wants `null` as the order.
        let mut needs_more = name.as_str() == "sort" && args.is_empty() && !found.iter().any(|m| self.takes(*m, 0));
        if name.as_str() == "toArray" && args.is_empty() && !self.files[self.env.file].is_java {
            // Java only gives an `Object[]`.
            let wants_objects = want.and_then(|ty| self.types.elem(ty)) == Some(Ty::OBJECT);
            needs_more = !wants_objects && self.item_of(object.ty).is_some();
        }
        if found.is_empty() || needs_more {
            if self.may_stand_after(c, name) {
                let all = self.global_functions(name);
                return self.with_items(object, |s, object| {
                    let first = Arg { name: None, value: object };
                    let args: Vec<Arg> = std::iter::once(first).chain(args.iter().cloned()).collect();
                    s.call_method(&all, None, None, Call { args: &args, ..call })
                });
            }
        }
        // In a record with a function `f`, `r.f(1)` calls it. Only `r.f()` is the accessor.
        let is_java = self.files[self.env.file].is_java;
        if !is_java && !found.is_empty() && !found.iter().any(|m| self.takes(*m, args.len())) {
            if let Some((owner, i)) = self.find_field(c, name) {
                let at = object.span.to(at);
                let before = object.clone();
                let f = self.field_of(before, owner, i, call.at, at);
                if self.is_callable(f.ty) {
                    return self.call_value(f, args, want, span);
                }
            }
        }
        if !found.is_empty() {
            // The methods without a result are the ones that change the text.
            if self.may_be_string(object.ty) && self.signature(found[0]).ret == Ty::VOID {
                let mut text = self.unbox(object);
                self.check_text_change(&mut text, span);
                return self.call_method(&found, Some(text), None, call);
            }
            return self.call_changing(object, |c, object| c.call_method(&found, Some(object), None, call));
        }
        // A field that holds a function can be called like a method.
        if let Some((owner, i)) = self.find_field(c, name) {
            let at = object.span.to(at);
            let f = self.field_of(object, owner, i, call.at, at);
            if self.is_callable(f.ty) {
                return self.call_value(f, args, want, span);
            }
            self.check_anyway(args);
            self.error(call.at, format!("`{name}` is a field, not a method"));
            return Expr::error(span);
        }
        if self.may_be_string(object.ty) && !self.methods_named(ClassId::STRING, name).is_empty() {
            // The methods of `String`, which change nothing.
            let text = self.unbox(object);
            let text = self.as_string(text);
            return self.call_on(text, call);
        }
        let is_function = !self.files[self.env.file].is_java && {
            let call = |s: &mut Self| {
                s.with_hidden(object, |s, object| {
                    let first = Arg { name: None, value: object };
                    let args: Vec<Arg> = std::iter::once(first).chain(args.iter().cloned()).collect();
                    s.call_name(name, at, &[], &args, None, span)
                })
            };
            self.quietly(call).is_some()
        };
        if is_function {
            let more = if args.is_empty() { "" } else { ", ..." };
            let d = Diagnostic::error(at, format!("`{shown}` has no method `{name}`"));
            self.report(d.help(format!("`{name}` is a function: write `{name}(value{more})`")));
            return Expr::error(span);
        }
        self.check_anyway(args);
        self.unknown_method(c, name, at, &shown);
        Expr::error(span)
    }

    /// Whether `items.name()` can mean `name(items)`.
    pub(crate) fn may_stand_after(&mut self, c: ClassId, name: Sym) -> bool {
        if !AFTER_DOT.contains(&name.as_str()) || self.files[self.env.file].is_java {
            return false;
        }
        let collection = self.files[STD].classes[&Sym::new("Collection")];
        self.types.elem(self.class(c).ty).is_some() || self.super_instance(c, collection).is_some()
    }

    /// Which function of the library is behind `search(start, v -> next[v])`: that depends on whether the
    /// function gives a list or an array, and on whether the costs are whole numbers.
    /// Also gives the types of the places and roads.
    fn search_variant(&mut self, args: &[Arg]) -> Option<(&'static str, Vec<Ty>)> {
        let start = self.expr(&args[0].value, None).ty;
        let next = self.result_of(&args[1].value, &[start])?;
        let array_of = self.types.elem(next);
        let item = match array_of {
            Some(item) => item,
            None => {
                let list = self.super_instance(self.types.class_of(next)?, self.special.iterable?)?;
                *self.class(list).args.first()?
            }
        };
        let item = self.types.unboxed(item).unwrap_or(item);
        let (types, cost) = match args {
            [_, _] => (vec![item], None),
            [_, _, cost] => (vec![item], self.result_of(&cost.value, &[item, item])),
            [_, _, end, cost] => {
                let place = self.result_of(&end.value, &[item])?;
                (vec![place, item], self.result_of(&cost.value, &[item]))
            }
            _ => return None,
        };
        let is_fraction = cost.is_some_and(|t| self.types.unboxed(t).unwrap_or(t).is_floating());
        let name = match (array_of.is_some(), is_fraction) {
            (false, false) => "search",
            (false, true) => "$searchFractions",
            (true, false) => "$searchArray",
            (true, true) => "$searchArrayFractions",
        };
        Some((name, types))
    }

    /// What a function gives for values of these types.
    fn result_of(&mut self, e: &ast::Expr, params: &[Ty]) -> Option<Ty> {
        match &strip_parens(e).kind {
            Ast::Lambda(l) if l.params.len() == params.len() => self.lambda_result(l, params, e.span),
            Ast::Lambda(_) => None,
            Ast::MethodRef(r) if r.is_function() => {
                let found = self.functions_called(r.name, e.span);
                let id = found.into_iter().find(|m| self.takes(*m, params.len()))?;
                Some(self.signature(id).ret)
            }
            Ast::MethodRef(_) => None,
            _ => {
                let ty = self.expr(e, None).ty;
                let f = self.types.class_of(ty).and_then(|c| self.function_of(c))?;
                Some(f.ret)
            }
        }
    }

    /// `memo (int) -> long f = n -> ...;`
    fn memo(&mut self, args: &[Arg], want: Option<Ty>, span: Span) -> Expr {
        let ty = want.filter(|w| !w.is_error());
        let Some(ty) = ty else { return Expr::error(span) };
        let Some(f) = self.types.class_of(ty).and_then(|c| self.function_of(c)) else {
            self.error(span, "`memo` belongs before the type of a function");
            return Expr::error(span);
        };
        let problem = match f.params.len() {
            _ if f.ret == Ty::VOID => "a function with `memo` has to give a value, which is what it remembers",
            0 => "a function with `memo` needs a parameter",
            1..=4 => "",
            _ => "a function with `memo` has at most four parameters",
        };
        if !problem.is_empty() {
            self.error(span, problem);
            return Expr::error(span);
        }
        let is_table = f.params.len() < 4 && f.params.iter().all(|p| *p == Ty::INT);
        let name = Sym::new(if is_table { "$memoNumbers" } else { "$memoValues" });
        let found = self.global_functions(name);
        let call = Call { name, at: span, explicit: &[], args, want, span };
        self.call_method(&found, None, None, call)
    }

    /// True for functions and for objects with an `operator()`.
    pub(crate) fn is_callable(&mut self, ty: Ty) -> bool {
        let Some(c) = self.types.class_of(ty) else { return false };
        self.function_of(c).is_some() || !self.methods_named(c, Sym::new("operator()")).is_empty()
    }

    /// Calls a function that is the value of an expression.
    pub(crate) fn call_value(&mut self, f: Expr, args: &[Arg], want: Option<Ty>, span: Span) -> Expr {
        if f.ty.is_error() {
            self.check_anyway(args);
            return Expr::error(span);
        }
        let class = self.types.class_of(f.ty);
        let method = match class {
            Some(c) => match self.function_of(c) {
                Some(f) => vec![f.method],
                None => self.methods_named(c, Sym::new("operator()")),
            },
            None => Vec::new(),
        };
        if method.is_empty() {
            self.check_anyway(args);
            let shown = self.show(f.ty);
            self.error(f.span, format!("a value of type `{shown}` cannot be called"));
            return Expr::error(span);
        }
        // Messages speak of the variable, not of the method behind it.
        let name = match &f.kind {
            ExprKind::Local(id) => self.cx().locals[id.0 as usize].name,
            ExprKind::Field(_, owner, i) => self.class(*owner).fields[*i as usize].name,
            _ => self.template(method[0]).ast.name,
        };
        let call = Call { name, at: f.span, explicit: &[], args, want, span };
        self.call_method(&method, Some(f), None, call)
    }

    /// The methods of `Globals` with this name, which can be called from anywhere.
    pub(crate) fn global_functions(&mut self, name: Sym) -> Vec<TemplateId> {
        let holder = self.special.globals.expect("part of the standard library");
        let holder = self.class_templates[holder.0 as usize].raw;
        let mut found = self.methods_named(holder, name);
        found.retain(|m| {
            let t = self.template(*m);
            t.is_static && t.ast.mods.vis != ast::Visibility::Private
        });
        // The functions of `Math` need no `Math.` in front either.
        if name.as_str() != "random" {
            let math = self.special.math.expect("part of the standard library");
            let math = self.class_templates[math.0 as usize].raw;
            let mut more = self.methods_named(math, name);
            more.retain(|m| {
                let t = self.template(*m);
                t.is_static && t.ast.mods.vis != ast::Visibility::Private
            });
            found.extend(more);
        }
        found
    }

    /// Calls the one of these methods that fits best. `parent` is the class to start from in
    /// `super.method()`.
    pub(crate) fn call_method(
        &mut self,
        found: &[TemplateId],
        object: Option<Expr>,
        parent: Option<ClassId>,
        call: Call,
    ) -> Expr {
        let Call { name, at, explicit, args, want, span } = call;
        let Some(mut m) = self.match_call(found, name.as_str(), explicit, args, want, None, span) else {
            return Expr::error(span);
        };
        if self.template(m.id).ast.name == name {
            self.explain_function(m.id, Some(m.ret), at);
        }
        self.fit_sum(&mut m, want);
        let t = self.template(m.id);
        let (ast, owner, is_static) = (t.ast.clone(), t.owner, t.is_static);
        if let Some(owner) = owner.filter(|_| ast.name == name) {
            if !self.may_use(owner, ast.mods.vis) {
                let class = self.class_template(owner).name.clone();
                self.report(
                    Diagnostic::error(at, format!("`{name}` is private in `{class}`"))
                        .note(ast.name_span, "it is declared here"),
                );
            }
        }
        self.check_unsafe_call(&ast, at);
        if is_static || owner.is_none() {
            let f = self.instance(m.id, m.type_args.clone());
            return self.finish_call(Callee::Func(f), None, m, span);
        }
        let Some(object) = object else {
            self.no_object(name, at);
            return Expr::error(span);
        };
        let is_copy = owner == Some(ClassId::OBJECT) && name.as_str() == "clone";
        if is_copy && parent.is_none() && !self.may_copy(object.ty) {
            let shown = self.show(object.ty);
            let mut d = Diagnostic::error(at, format!("`{shown}` has no `clone()` that can be used here"));
            if self.class_for(object.ty).is_some_and(|c| !self.sources.is_std(self.class(c).span)) {
                let text = format!("{shown} clone() {{ return super.clone(); }}");
                d = d.help(format!("the class can implement `Cloneable` and have its own: `{text}`"));
            }
            self.report(d);
            return Expr::error(span);
        }
        let callee = match parent {
            None => {
                if self.class(owner.unwrap()).has_any {
                    self.check_known(m.id, &m.values);
                }
                let (callee, object) = self.callee_on(object, m.id, m.type_args.clone());
                return self.finish_call(callee, Some(object), m, span);
            }
            Some(parent) => {
                let Some(v) = self.implementation(parent, m.id) else {
                    self.error(at, format!("`{name}` is abstract in the parent, so it has no code to run"));
                    return Expr::error(span);
                };
                m.id = match *self.types.kind(object.ty) {
                    TyKind::Struct(c) => self.version_for(c, v),
                    _ => v,
                };
                Callee::Func(self.instance(m.id, m.type_args.clone()))
            }
        };
        let owner = self.template(m.id).owner.unwrap();
        let own = object.ty;
        let object = self.receiver(object, owner);
        let result = self.finish_call(callee, Some(object), m, span);
        // The copy has the class of the object, so nobody has to cast it.
        if is_copy && owner == ClassId::OBJECT && self.types.is_ref(own) {
            return Expr::new(ExprKind::Downcast(Box::new(result)), own, span);
        }
        result
    }

    /// Only the code of a class can use the `clone` that all objects have, and only for its own objects.
    fn may_copy(&mut self, ty: Ty) -> bool {
        let Some(c) = self.class_for(ty) else { return false };
        let mut level = self.env.class;
        while let Some(own) = level {
            if own == c || self.is_subclass(c, own) {
                return true;
            }
            level = self.class(own).outer;
        }
        false
    }

    /// The sum of `int`s is a `long`, unless an `int` is needed; that of `long`s can be a `bigint`.
    fn fit_sum(&mut self, m: &mut Matched, want: Option<Ty>) {
        let t = self.template(m.id);
        let holder = self.class_templates[self.special.globals.expect("part of the standard library").0 as usize].raw;
        if t.ast.name.as_str() != "sum" || t.owner != Some(holder) {
            return;
        }
        let want = want.map(|ty| self.types.unboxed(ty).unwrap_or(ty));
        // With a lambda, the result is what the lambda gives.
        let is_lambda = m.values.len() == 2;
        let (name, ret) = match want {
            Some(ty) if self.big_kind(ty) == Some(Big::Int) && !(is_lambda && m.ret != Ty::LONG) => ("bigSum", ty),
            _ if is_lambda && m.ret != Ty::INT => return,
            Some(Ty::INT) => ("intSum", Ty::INT),
            _ if is_lambda => ("longSum", Ty::LONG),
            _ => return,
        };
        let params = |c: &mut Self, id| {
            let text = c.describe(id);
            text[text.find('(').unwrap_or(0)..].to_string()
        };
        let wanted = params(self, m.id);
        let instead = self.methods_named(holder, Sym::new(name));
        if let Some(id) = instead.into_iter().find(|id| params(self, *id) == wanted) {
            (m.id, m.ret) = (id, ret);
        }
    }

    /// `list.add(1)` is a mistake if all that is known is that it is a `List<?>`.
    pub(crate) fn check_known(&mut self, m: TemplateId, values: &[Option<Expr>]) {
        let t = self.template(m);
        let (ast, owner, env) = (t.ast.clone(), t.owner.unwrap(), t.env.clone());
        let name = match ast.name.as_str() {
            "operator[]=" => "[ ]",
            name => name,
        };
        let is_question = env.file == STD && class::asks_for_equal(ast.name.as_str());
        if self.is_for_wildcard() {
            return;
        }
        let params = self.class_template(owner).ast.type_params.clone();
        let args = self.class(owner).args.clone();
        for (i, (p, value)) in ast.params.iter().zip(values).enumerate() {
            if is_question && !class::is_answer(name, i) {
                continue;
            }
            let (Some(ty), Some(value)) = (&p.ty, value) else { continue };
            if value.ty == Ty::NULL || matches!(value.kind, ExprKind::Const(ir::Const::Null)) {
                continue;
            }
            for (param, arg) in params.iter().zip(&args) {
                let TyKind::Any { bound, is_super } = *self.types.kind(*arg) else { continue };
                if !self.takes_exactly(ty, param, &env) {
                    continue;
                }
                let is_bare = matches!(&ty.kind, ast::TypeExprKind::Named { args, .. } if args.is_empty());
                if is_super {
                    // It has been turned into an `Object` already.
                    let mut given = value;
                    while let ExprKind::Upcast(e) | ExprKind::Box(e) = &given.kind {
                        given = &**e;
                    }
                    let given = given.ty;
                    if !is_bare || self.is_within(given, bound) {
                        continue;
                    }
                }
                let (shown, unknown) = (self.show(self.class(owner).ty), self.show(*arg));
                let d = match is_super {
                    true => format!("a `{shown}` only takes values of the type `{}`", self.show(bound)),
                    false => format!("`{name}` cannot take this, because nobody knows what `{unknown}` in `{shown}` is"),
                };
                let mut d = Diagnostic::error(value.span, d);
                if !is_super {
                    d = d.help("write the type instead of `?`, or make the function generic: `<T> void f(List<T> list)`");
                }
                self.report(d);
                return;
            }
        }
    }

    /// Whether a parameter of this type needs to know what the type parameter stands for.
    fn takes_exactly(&mut self, ty: &TypeExpr, param: &ast::TypeParam, env: &Env) -> bool {
        use ast::TypeExprKind::*;
        match &ty.kind {
            Named { path, args } if args.is_empty() => path.len() == 1 && path[0] == param.name,
            Named { path, args } => {
                let found = self.in_env(env.clone(), |c| c.find_type(path));
                // A lambda for it can take any object.
                let is_function = match found {
                    Some(TypeName::Class(id, _)) => self.is_plain_function(id),
                    _ => false,
                };
                !is_function && args.iter().any(|a| self.takes_exactly(a, param, env))
            }
            Inner { outer, args, .. } => {
                self.takes_exactly(outer, param, env) || args.iter().any(|a| self.takes_exactly(a, param, env))
            }
            Array(of) => self.takes_exactly(of, param, env),
            Wildcard(Some(of), false) => self.takes_exactly(of, param, env),
            _ => false,
        }
    }

    /// Whether this is the code of a generic function that was called with something like a
    /// `List<?>`. Its types agree with each other, even if nobody knows what they are.
    fn is_for_wildcard(&self) -> bool {
        let mut names = self.env.names.as_ref();
        while let Some(n) = names {
            if matches!(n.meaning, TypeName::Param(ty) if self.types.is_any(ty)) {
                return true;
            }
            names = n.next.as_ref();
        }
        false
    }

    /// Turns a value into the `this` of a method.
    pub(crate) fn receiver(&mut self, object: Expr, owner: ClassId) -> Expr {
        let span = object.span;
        let to = self.this_type(owner);
        let object = self.unbox(object);
        if self.types.is_ptr(to) {
            return self.address_of(object);
        }
        if self.types.needs_holder(object.ty) {
            let Some(wrapper) = self.wrapper(object.ty) else { return Expr::error(span) };
            let ty = self.object_type(wrapper);
            if owner != wrapper {
                self.mark_live(wrapper);
            }
            let object = Expr::new(ExprKind::StackBox(Box::new(object)), ty, span);
            return self.upcast(object, to);
        }
        self.upcast(object, to)
    }

    pub(crate) fn upcast(&mut self, e: Expr, to: Ty) -> Expr {
        if e.ty == to {
            return e;
        }
        let span = e.span;
        Expr::new(ExprKind::Upcast(Box::new(e)), to, span)
    }

    fn finish_call(&mut self, callee: Callee, object: Option<Expr>, m: Matched, span: Span) -> Expr {
        let ret = m.ret;
        let mut before = m.before;
        let mut values = Vec::new();
        if let Some(object) = object {
            if before.is_empty() {
                values.push(object);
            } else {
                // The object comes first, even if the arguments are worked out early.
                let (object, store) = self.once(object);
                before.splice(0..0, store);
                values.push(object);
            }
        }
        values.extend(self.with_defaults(m.id, &m.type_args, m.values));
        let call = Expr::new(ExprKind::Call(callee, values), ret, span);
        if before.is_empty() {
            return self.fuse(call);
        }
        Expr::new(ExprKind::Block(before, Box::new(call)), ret, span)
    }

    // ----- print -----

    /// `print(a, b, sep=" ", end="\n")`
    fn print(&mut self, args: &[Arg], span: Span) -> Expr {
        let mut parts = Vec::new();
        let (mut sep, mut end) = (None, None);
        for a in args {
            match a.name {
                None => {
                    let value = self.expr(&a.value, None);
                    if value.ty == Ty::VOID {
                        self.no_value(value.span, "this gives no value to print");
                        return Expr::error(span);
                    }
                    if sep.is_some() || end.is_some() {
                        self.error(a.value.span, "values to print come before `sep` and `end`");
                    }
                    parts.push(self.text_part(value));
                }
                Some((name, _)) if name.as_str() == "sep" => {
                    sep = Some(Box::new(self.expr_to(&a.value, Ty::STRING)));
                }
                Some((name, _)) if name.as_str() == "end" => {
                    end = Some(Box::new(self.expr_to(&a.value, Ty::STRING)));
                }
                Some((name, at)) => {
                    let d = Diagnostic::error(at, format!("`print` has no parameter `{name}`"))
                        .help("it has `sep`, printed between values, and `end`, printed last");
                    self.report_named(d, name);
                }
            }
        }
        Expr::new(ExprKind::Print(parts, sep, end), Ty::VOID, span)
    }

    /// Whether the first argument of `printf` says how to write the others, as in
    /// `printf("%.2f %s", price, name)`. Only a `%` in the source counts: the value of a
    /// variable, such as "100%", must not change what the call does.
    fn is_format(&mut self, args: &[Arg]) -> bool {
        let Some((first, rest)) = args.split_first() else { return false };
        if rest.iter().all(|a| a.name.is_some()) {
            return false;
        }
        fn has_percent(e: &ast::Expr) -> bool {
            match &strip_parens(e).kind {
                Ast::Str(text) => text.contains('%'),
                Ast::Binary(_, a, b) => has_percent(a) || has_percent(b),
                _ => false,
            }
        }
        has_percent(&first.value)
            || self.quietly(|c| c.expr(&first.value, None)).is_some_and(
                |e| matches!(&e.kind, ExprKind::Const(Const::Str(text)) if text.contains('%')),
            )
    }

    /// `printf(a, b)` prints like `print`, but stays on the line.
    fn print_on(&mut self, args: &[Arg], span: Span) -> Expr {
        let mut args = args.to_vec();
        if let Some(first) = args.first_mut() {
            // Alone, a text is no format, but these two mean the same in every `printf`.
            if let Ast::Str(text) = &strip_parens(&first.value).kind {
                let text = text.replace("%%", "%").replace("%n", "\n");
                first.value = node(Ast::Str(text.into()), first.value.span);
            }
        }
        let mut result = self.print(&args, span);
        if let ExprKind::Print(_, _, end @ None) = &mut result.kind {
            *end = Some(Box::new(Expr::constant(Const::Str("".into()), Ty::STRING, span)));
        }
        result
    }

    /// `input("Your age: ")` gives the type that is needed where it stands, or else text.
    fn input(&mut self, call: Call) -> Expr {
        if let Some(all) = self.input_many(&call) {
            return all;
        }
        if let Some(object) = self.input_object(&call) {
            return object;
        }
        let holder = self.special.input.expect("part of the standard library");
        let holder = self.class_templates[holder.0 as usize].raw;
        let mut readers = self.members(holder).methods.to_vec();
        readers.retain(|m| self.template(*m).ast.name.as_str().starts_with("read"));
        let find = |c: &mut Self, ty: Ty| {
            readers.iter().copied().find(|m| {
                let sig = c.signature(*m);
                sig.fallbacks.is_empty() && sig.ret == ty
            })
        };
        // Text of the kind that is needed comes from a `String`.
        let method = call.want.and_then(|ty| find(self, ty)).or_else(|| find(self, Ty::STRING));
        self.call_method(&[method.unwrap()], None, None, call)
    }

    /// `Planet[] all = input(n);` reads `n` of them, each like `Planet p = input();`.
    fn input_many(&mut self, call: &Call) -> Option<Expr> {
        let [Arg { name: None, value: count }] = call.args else { return None };
        let of = self.quietly(|c| c.expr(count, None).ty)?;
        if !self.types.unboxed(of).unwrap_or(of).is_integral() || of == Ty::CHAR {
            return None;
        }
        let item = call.want.and_then(|ty| match self.types.elem(ty) {
            Some(item) => Some((item, false)),
            None => {
                let c = self.types.class_of(ty)?;
                let name = self.class(c).name.split('<').next()?;
                let is_list = matches!(name, "List" | "ArrayList") && self.class(c).args.len() == 1;
                is_list.then(|| (self.class(c).args[0], true))
            }
        });
        let Some((item, is_list)) = item else {
            let d = Diagnostic::error(call.span, "`input` with a number reads that many values, so it needs an array or a list");
            self.report(d.help("write `int[] numbers = input(n);`, or `input()` for one value"));
            return Some(Expr::error(call.span));
        };
        let read = Ast::Call { callee: Box::new(node(Ast::Name(Sym::new("$input")), call.at)), type_args: Vec::new(), args: Vec::new() };
        let read = ast::Lambda { params: Vec::new(), body: ast::LambdaBody::Expr(node(read, call.span)) };
        let read = node(Ast::Lambda(Rc::new(read)), call.span);
        let args = [Arg { name: None, value: count.clone() }, Arg { name: None, value: read }];
        let found = self.global_functions(Sym::new(if is_list { "$inputList" } else { "$inputArray" }));
        let all = Call { name: call.name, at: call.at, explicit: &[item], args: &args, want: call.want, span: call.span };
        Some(self.call_method(&found, None, None, all))
    }

    /// The class, if it is a record or a struct of the program, or a `Cell`: something made of its parts.
    pub(crate) fn with_parts(&self, ty: Ty) -> Option<ClassId> {
        let c = self.types.class_of(ty)?;
        let template = self.class_template(c);
        let is_own = template.env.file != STD || self.special.cell == Some(self.class(c).template);
        let has_parts = self.types.is_struct(ty) || template.ast.kind == ClassKind::Record;
        (is_own && has_parts).then_some(c)
    }

    /// `Planet p = input();` reads the parts of a record or struct one after the other. A `String` among them is one word.
    fn input_object(&mut self, call: &Call) -> Option<Expr> {
        let ty = call.want?;
        let c = self.with_parts(ty)?;
        let is_struct = self.types.is_struct(ty);
        if self.inputs.contains(&c) {
            let shown = self.show(ty);
            self.error(call.span, format!("`input` cannot read a `{shown}`, because it has another one in it"));
            return Some(Expr::error(call.span));
        }
        self.members(c);
        let parts: Vec<Ty> = self.class(c).fields.iter().map(|f| f.ty).collect();
        let mut code = Vec::new();
        self.inputs.push(c);
        let object = self.scoped(|checker| {
            let mut args = Vec::new();
            for (i, part) in parts.into_iter().enumerate() {
                let name = Sym::new(if part == Ty::STRING { "inputWord" } else { "$input" });
                let given = if i == 0 && is_struct { call.args } else { &[] };
                let value = if part == Ty::STRING {
                    let found = checker.global_functions(name);
                    let read = Call { name, at: call.at, explicit: &[], args: given, want: Some(part), span: call.span };
                    checker.call_method(&found, None, None, read)
                } else {
                    checker.input(Call { name, at: call.at, explicit: &[], args: given, want: Some(part), span: call.span })
                };
                let value = checker.coerce(value, part);
                let value = checker.once_into(value, &mut code);
                let name = Sym::new(&format!("part {i}"));
                checker.name_value(name.as_str(), value);
                args.push(Arg { name: None, value: node(Ast::Name(name), call.span) });
            }
            checker.construct(c, &args, None, call.span)
        });
        self.inputs.pop();
        let object = object.unwrap_or_else(|| Expr::error(call.span));
        if object.ty.is_error() || is_struct {
            return Some(after(code, object));
        }
        // At the end of the input there is no object.
        let found = self.global_functions(Sym::new("$inputEnds"));
        let ask = Call { name: call.name, at: call.at, explicit: &[], args: call.args, want: None, span: call.span };
        let has_ended = self.call_method(&found, None, None, ask);
        let nothing = Expr::constant(Const::Null, ty, call.span);
        let object = self.coerce(after(code, object), ty);
        let kind = ExprKind::Cond(Box::new(has_ended), Box::new(nothing), Box::new(object));
        Some(Expr::new(kind, ty, call.span))
    }

    /// Reports a named argument that does not exist. It may have been meant as an assignment.
    fn report_named(&mut self, mut d: Diagnostic, name: Sym) {
        if self.find_local(name).is_some() {
            d = d.help(format!("to change the variable `{name}`, write `({name} = ...)`"));
        }
        self.report(d);
    }

    // ----- choosing a function -----

    /// Finds out which function a call means, and works out its type arguments and the values
    /// of its parameters. `ret` replaces the result type, for constructors.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn match_call(
        &mut self,
        found: &[TemplateId],
        name: &str,
        explicit: &[Ty],
        args: &[Arg],
        want: Option<Ty>,
        ret: Option<Ty>,
        span: Span,
    ) -> Option<Matched> {
        self.note_call(found, span);
        self.suggest_arguments(found, args);
        let matched = self.find_match(found, name, explicit, args, want, ret, span);
        if matched.is_none() {
            // Even so, this may say which class the result would have.
            let ret = ret.unwrap_or_else(|| self.signature(found[0]).ret);
            self.failed = self.types.class_of(ret);
        }
        if let Some(m) = &matched {
            self.note_arguments(m.id, args);
        }
        matched
    }

    #[allow(clippy::too_many_arguments)]
    fn find_match(
        &mut self,
        found: &[TemplateId],
        name: &str,
        explicit: &[Ty],
        args: &[Arg],
        want: Option<Ty>,
        ret: Option<Ty>,
        span: Span,
    ) -> Option<Matched> {
        let mut list = Vec::new();
        let mut problem = None;
        for &id in found {
            match self.map_args(id, args) {
                Ok(map) => list.push(self.candidate(id, map, explicit, args.len())),
                Err(e) => problem = Some((id, e)),
            }
        }
        if !explicit.is_empty() {
            let wrong = |c: &Candidate| c.sig.declared != explicit.len();
            if let Some(c) = list.first().filter(|_| list.iter().all(wrong)) {
                let takes = match c.sig.declared {
                    0 => "no type arguments".to_string(),
                    1 => "1 type argument".to_string(),
                    n => format!("{n} type arguments"),
                };
                self.error(span, format!("`{name}` takes {takes}, but got {}", explicit.len()));
                self.check_anyway(args);
                return None;
            }
            list.retain(|c| !wrong(c));
        }
        if list.is_empty() {
            let (id, e) = problem?;
            self.check_anyway(args);
            if let [_] = found {
                self.wrong_args(id, name, args, e, span);
            } else {
                let count = count(args.len(), "argument");
                let msg = format!("no `{name}` takes {count} like these");
                self.report_choices(Diagnostic::error(span, msg), found);
            }
            return None;
        }
        if let ([only], Some(want)) = (&mut list[..], want) {
            let ret = ret.unwrap_or(only.sig.ret);
            self.unify_result(ret, want, &mut only.bounds, false);
        }
        // Lambdas and the like wait until the function is known, because that decides the
        // types of their parameters.
        let mut values: Vec<Option<Expr>> = Vec::new();
        let mut hints = vec![Hint::None; args.len()];
        for (a, arg) in args.iter().enumerate() {
            if let Ast::ArrayInit(items) | Ast::ListLit(items) = &strip_parens(&arg.value).kind {
                let ty = match &strip_parens(&arg.value).kind {
                    Ast::ListLit(_) => self.list_wanted(&list, a, items),
                    _ => self.array_wanted(&list, a, items),
                };
                values.push(Some(self.expr(&arg.value, ty)));
                continue;
            }
            if is_deferred(&arg.value) {
                values.push(None);
                continue;
            }
            let want = self.expected(&list, a);
            values.push(match want.is_none() && is_flexible(&arg.value) {
                true => self.try_argument(&arg.value, &mut hints[a]),
                false => Some(self.expr(&arg.value, want)),
            });
        }
        let mut is_wrong = false;
        for v in values.iter().flatten() {
            is_wrong |= v.ty.is_error();
            if v.ty == Ty::VOID {
                self.no_value(v.span, "this gives no value that could be passed on");
                is_wrong = true;
            }
        }
        if is_wrong {
            return None;
        }
        if let Some(plain) = self.without_object_casts(args, &values) {
            let mut fits = |values: &[Option<Expr>]| {
                list.iter().any(|c| {
                    self.fits(c, args, values, &hints, Rule::Any, false).is_some()
                        || self.fits(c, args, values, &hints, Rule::Any, true).is_some()
                })
            };
            if !fits(&values) && fits(&plain) {
                values = plain;
            }
        }
        if list.len() > 1 {
            for (a, arg) in args.iter().enumerate().filter(|(_, arg)| is_deferred(&arg.value)) {
                let types: Vec<Ty> = list
                    .iter()
                    .filter_map(|c| self.pairs(c).into_iter().find(|(i, _)| *i == a).map(|(_, ty)| ty))
                    .collect();
                hints[a] = self.function_hint(&types, &arg.value);
            }
            let mut best = Vec::new();
            if name.to_string() == "compare" && list.iter().all(|c| self.template(c.id).env.file == STD) {
                // Those for `long` and `double` are only there for two different types.
                let for_one_type = |c: &&Candidate| !self.template(c.id).ast.type_params.is_empty();
                let general: Vec<Candidate> = list.iter().filter(for_one_type).cloned().collect();
                best = self.pick(&general, args, &values, &hints);
            }
            if best.is_empty() {
                best = self.pick(&list, args, &values, &hints);
            }
            if best.is_empty() {
                let before = std::mem::replace(&mut self.allows_keys, true);
                best = self.pick(&list, args, &values, &hints);
                self.allows_keys = before;
            }
            if let [one] = &best[..] {
                if self.needs_missing_value(one, &list, args) {
                    let id = one.id;
                    let others: Vec<Candidate> = list.iter().filter(|c| c.id != id).cloned().collect();
                    let instead = self.pick(&others, args, &values, &hints);
                    if !instead.is_empty() {
                        best = instead;
                    }
                }
            }
            if best.len() != 1 {
                let is_mistake = |h: &Hint| matches!(h, Hint::Waiting { is_mistake: true, .. });
                if hints.iter().any(is_mistake) {
                    for (arg, _) in args.iter().zip(&hints).filter(|(_, h)| is_mistake(h)) {
                        self.expr(&arg.value, None);
                    }
                    return None;
                }
                let types: Vec<String> = values
                    .iter()
                    .map(|v| v.as_ref().map_or("a function".into(), |v| self.show(v.ty)))
                    .collect();
                let types = types.join(", ");
                let d = if best.is_empty() {
                    let d = Diagnostic::error(span, format!("no `{name}` takes these arguments: ({types})"));
                    match &*name.to_string() {
                        "any" | "all" if args.len() > 1 && !self.files[self.env.file].is_java => {
                            d.help(format!("to test several values, compare them: `{name}(a, b) > 0`"))
                        }
                        _ => d,
                    }
                } else {
                    Diagnostic::error(span, format!("this call fits more than one `{name}`: ({types})"))
                        .help("cast an argument to choose one")
                };
                let shown = if best.is_empty() { found.to_vec() } else { best.iter().map(|c| c.id).collect() };
                self.report_choices(d, &shown);
                return None;
            }
            list = best;
        }
        let mut only = list.pop().unwrap();
        if let (Some(Source::Rest(rest)), Some(array)) = (only.map.last(), self.special.array) {
            only.is_array = rest.iter().any(|a| match hints[*a] {
                Hint::Waiting { class: Some(c), .. } => self.class(c).template == array,
                _ => false,
            });
        }
        self.complete(only, args, values, want, ret, span)
    }

    /// The arguments without casts to `Object`, if there are any. Java code writes
    /// `list.remove((Object) x)` to say that it means the item and not its position.
    fn without_object_casts(&mut self, args: &[Arg], values: &[Option<Expr>]) -> Option<Vec<Option<Expr>>> {
        let object = self.class(ClassId::OBJECT).ty;
        let mut plain = values.to_vec();
        let mut is_changed = false;
        for (arg, v) in args.iter().zip(&mut plain) {
            let is_cast = matches!(strip_parens(&arg.value).kind, Ast::Cast(..));
            let Some(value) = v.as_ref().filter(|v| is_cast && v.ty == object) else { continue };
            let ExprKind::Upcast(inner) = &value.kind else { continue };
            *v = Some(match &inner.kind {
                ExprKind::Box(number) => {
                    let ty = self.types.boxed_if_prim(number.ty);
                    self.coerce((**number).clone(), ty)
                }
                _ => (**inner).clone(),
            });
            is_changed = true;
        }
        is_changed.then_some(plain)
    }

    fn report_choices(&mut self, mut d: Diagnostic, found: &[TemplateId]) {
        for &id in found.iter().take(5) {
            let text = self.describe(id);
            d = d.help(format!("there is `{text}`"));
        }
        if found.len() > 5 {
            d = d.help(format!("and {} more", found.len() - 5));
        }
        self.report(d);
    }

    fn candidate(&mut self, id: TemplateId, map: Vec<Source>, explicit: &[Ty], args: usize) -> Candidate {
        let sig = self.signature(id);
        let mut bounds = vec![Bound::Unknown; sig.fallbacks.len()];
        for r in sig.relations.iter().filter(|r| r.is_super && !self.types.is_open(r.of)) {
            bounds[r.param] = Bound::AtMost(r.of);
        }
        for (b, ty) in bounds.iter_mut().zip(explicit) {
            *b = Bound::Exactly(*ty);
        }
        let expand = matches!(map.last(), Some(Source::Rest(rest)) if rest.len() != 1);
        Candidate { id, sig, map, bounds, expand, is_array: false, types: vec![Ty::ERROR; args] }
    }

    /// Which arguments go to which parameters, and the types of those.
    fn pairs(&self, c: &Candidate) -> Vec<(usize, Ty)> {
        let mut pairs = Vec::new();
        for (source, &ty) in c.map.iter().zip(&c.sig.params) {
            match source {
                Source::Arg(a) => pairs.push((*a, ty)),
                Source::Rest(rest) => {
                    let ty = if c.expand { self.types.elem(ty).unwrap_or(ty) } else { ty };
                    pairs.extend(rest.iter().map(|a| (*a, ty)));
                }
                Source::Default => {}
            }
        }
        pairs
    }

    /// The type that an argument should have, if that is clear before looking at it.
    /// The type of `{1, 2}` as an argument: that of the parameter, or if there is a choice the one that
    /// the elements have by themselves.
    fn array_wanted(&mut self, list: &[Candidate], arg: usize, items: &[ast::Expr]) -> Option<Ty> {
        if self.files[self.env.file].is_java {
            return None;
        }
        if let Some(ty) = self.expected(list, arg) {
            return Some(ty);
        }
        let mut choices = self.choices(list, arg);
        let own = self.own_array_type(items);
        if own.is_some_and(|own| choices.iter().any(|t| *t == own || self.types.is_open(*t))) {
            return own;
        }
        choices.retain(|t| self.array_fits(*t, items));
        match choices[..] {
            [one] => Some(one),
            _ => own,
        }
    }

    /// The same for `[1, 2]`, which is a list if it can be one.
    fn list_wanted(&mut self, list: &[Candidate], arg: usize, items: &[ast::Expr]) -> Option<Ty> {
        if let Some(ty) = self.expected(list, arg) {
            return Some(ty);
        }
        // `addAll(Collection<? extends Way> items)` takes `[[1, 2], [3, 4]]`.
        if let [only] = list {
            let ty = self.pairs(only).into_iter().find(|(a, _)| *a == arg).map(|(_, ty)| ty);
            let ty = ty.map(|ty| self.close(ty, &only.bounds, &only.sig.fallbacks));
            if ty.is_some_and(|ty| self.object_of(ty).is_some()) && !self.files[self.env.file].is_java {
                return ty;
            }
        }
        let mut choices = self.choices(list, arg);
        let own = self.own_array_type(items);
        if let Some(elem) = own.and_then(|own| self.types.elem(own)) {
            let made = self.stream_helper("listOf", vec![elem], Vec::new(), Span::default())?;
            for &ty in &choices {
                let is_list = match (self.types.is_open(ty), self.types.class_of(ty), self.types.class_of(made.ty)) {
                    (true, Some(c), Some(list)) => self.super_instance(list, self.class(c).template).is_some(),
                    (true, ..) => matches!(self.types.kind(ty), TyKind::Infer(_) | TyKind::Nullable(_)),
                    _ => self.can_coerce(&made, ty),
                };
                if is_list {
                    return Some(made.ty);
                }
            }
        }
        if own.is_some_and(|own| choices.iter().any(|t| *t == own || self.types.is_open(*t) && self.types.elem(*t).is_some())) {
            return own;
        }
        let objects: Vec<Ty> = choices.iter().copied().filter(|t| self.with_parts(*t).is_some()).collect();
        choices.retain(|t| {
            let of = if self.types.is_open(*t) { None } else { self.item_of(*t) };
            let array = of.map(|of| self.types.array(of));
            array.is_some_and(|array| self.array_fits(array, items))
        });
        match (&choices[..], &objects[..]) {
            ([one], _) | ([], [one]) => Some(*one),
            _ => None,
        }
    }

    /// The types that the functions of a call have for an argument.
    fn choices(&mut self, list: &[Candidate], arg: usize) -> Vec<Ty> {
        let mut choices = Vec::new();
        for c in list {
            for (source, &ty) in c.map.iter().zip(&c.sig.params) {
                let ty = self.subst(ty, &known(&c.bounds));
                match source {
                    Source::Arg(a) if *a == arg => choices.push(ty),
                    // For `double... values`, it is all of them or a single one.
                    Source::Rest(rest) if rest.contains(&arg) => {
                        choices.extend(self.types.elem(ty));
                        choices.extend(Some(ty).filter(|_| rest.len() == 1));
                    }
                    _ => {}
                }
            }
        }
        choices.sort_by_key(|t| t.0);
        choices.dedup();
        choices
    }

    pub(crate) fn own_array_type(&mut self, items: &[ast::Expr]) -> Option<Ty> {
        let mut all: Option<Expr> = None;
        for i in items {
            let ty = match &i.kind {
                Ast::ArrayInit(inner) => self.own_array_type(inner)?,
                _ => self.quietly(|c| c.expr(i, None).ty)?,
            };
            let value = Expr { ty, ..Expr::error(i.span) };
            let ty = match &all {
                Some(before) => self.common_type(before, &value, None)?,
                None => ty,
            };
            all = Some(Expr { ty, ..value });
        }
        let ty = all?.ty;
        let is_fine = ty != Ty::VOID && ty != Ty::NULL && !ty.is_error();
        is_fine.then(|| self.types.array(ty))
    }

    fn array_fits(&mut self, ty: Ty, items: &[ast::Expr]) -> bool {
        let Some(elem) = self.types.elem(ty) else {
            let made = self.implicit_constructors(ty);
            return made.into_iter().any(|(_, p)| self.types.elem(p).is_some() && self.array_fits(p, items));
        };
        items.iter().all(|i| match &i.kind {
            Ast::ArrayInit(inner) => self.array_fits(elem, inner),
            _ => self.quietly(|c| {
                let value = c.expr(i, Some(elem));
                c.can_coerce(&value, elem)
            }) == Some(true),
        })
    }

    fn expected(&mut self, list: &[Candidate], arg: usize) -> Option<Ty> {
        let mut want = None;
        for c in list {
            // One argument for `int... values` may be a number or an array.
            if matches!(c.map.last(), Some(Source::Rest(rest)) if rest[..] == [arg]) {
                return None;
            }
            let (_, ty) = self.pairs(c).into_iter().find(|(a, _)| *a == arg)?;
            let ty = self.subst(ty, &known(&c.bounds));
            if self.types.is_open(ty) || want.is_some_and(|w| w != ty) {
                return None;
            }
            want = Some(ty);
        }
        want
    }

    /// Whether a function needs the value of a lambda such as `x -> save(x)` that turns out to
    /// have none, while another function does without. In Java, such a call is ambiguous.
    fn needs_missing_value(&mut self, one: &Candidate, list: &[Candidate], args: &[Arg]) -> bool {
        args.iter().enumerate().any(|(i, arg)| {
            let Ast::Lambda(l) = &strip_parens(&arg.value).kind else { return false };
            let ast::LambdaBody::Expr(body) = &l.body else { return false };
            if l.params.is_empty() || !is_statement(body) {
                return false;
            }
            let function = |c: &mut Self, ty| c.types.class_of(ty).and_then(|class| c.function_of(class));
            let Some(f) = function(self, one.types[i]).filter(|f| f.ret != Ty::VOID) else { return false };
            let has_other = list.iter().any(|c| {
                let ty = self.pairs(c).into_iter().find(|(a, _)| *a == i).map(|(_, ty)| ty);
                ty.and_then(|ty| function(self, ty)).is_some_and(|f| f.ret == Ty::VOID)
            });
            has_other && f.params.len() == l.params.len() && self.lambda_result(l, &f.params, arg.value.span) == Some(Ty::VOID)
        })
    }

    /// The candidates that fit best. More than one is left if the call is ambiguous.
    fn pick(
        &mut self,
        list: &[Candidate],
        args: &[Arg],
        values: &[Option<Expr>],
        hints: &[Hint],
    ) -> Vec<Candidate> {
        let mut best = Vec::new();
        // Java looks for a function in the first three ways. The others are for what only Eer
        // allows, such as a `byte` for a `Long`.
        for (rule, expand) in [
            (Rule::Strict, false),
            (Rule::Boxing, false),
            (Rule::Boxing, true),
            (Rule::Any, false),
            (Rule::Any, true),
        ] {
            for c in list {
                best.extend(self.fits(c, args, values, hints, rule, expand));
            }
            if !best.is_empty() {
                break;
            }
        }
        // Keep the functions that no other one beats.
        let all = best.clone();
        best.retain(|b| {
            !all.iter().any(|a| {
                a.id != b.id
                    && self.more_specific(a, b, args, values, hints)
                    && !self.more_specific(b, a, args, values, hints)
            })
        });
        best
    }

    fn fits(
        &mut self,
        c: &Candidate,
        args: &[Arg],
        values: &[Option<Expr>],
        hints: &[Hint],
        rule: Rule,
        expand: bool,
    ) -> Option<Candidate> {
        let mut c = c.clone();
        let rest = match c.map.last() {
            Some(Source::Rest(rest)) => Some(rest.len()),
            _ => None,
        };
        // Without expanding, `int... values` is an array like any other.
        if if expand { rest.is_none() } else { rest.is_some_and(|n| n != 1) } {
            return None;
        }
        c.expand = expand;
        let pairs = self.pairs(&c);
        let mut bounds = c.bounds.clone();
        for (a, ty) in &pairs {
            if let Some(v) = &values[*a] {
                self.unify(*ty, v.ty, &mut bounds);
            }
        }
        self.relate(&c.sig.relations, &mut bounds);
        let known = known(&bounds);
        if !self.within_bounds(c.id, &known) || self.misfit(&c.sig, &known).is_some() {
            return None;
        }
        for (a, ty) in pairs {
            let ty = self.subst(ty, &known);
            let is_open = self.types.is_open(ty);
            let is_ok = match &values[a] {
                None => self.may_accept(ty, &args[a].value, &hints[a]),
                Some(v) if is_open => {
                    v.ty == Ty::NULL || matches!(self.types.kind(ty), TyKind::Infer(_) | TyKind::Nullable(_))
                }
                Some(v) => match rule {
                    Rule::Strict => self.fits_strictly(v.ty, ty),
                    Rule::Boxing => self.fits_strictly(v.ty, ty) || self.fits_boxed(v.ty, ty),
                    Rule::Any => self.can_coerce(v, ty),
                },
            };
            if !is_ok {
                return None;
            }
            c.types[a] = if is_open { self.close(ty, &bounds, &c.sig.fallbacks) } else { ty };
        }
        Some(c)
    }

    /// Whether a value can be passed without boxing or unboxing.
    fn fits_strictly(&mut self, from: Ty, to: Ty) -> bool {
        if self.converts(from, to) {
            return true;
        }
        // An `Integer` counts as an object already.
        self.types.unboxed(from).is_some_and(|p| self.is_held_by(p, to))
    }

    /// Whether a value fits after boxing or unboxing it, as Java does: an `int` can become an
    /// `Integer` or an `Object`, but not a `Long`.
    fn fits_boxed(&mut self, from: Ty, to: Ty) -> bool {
        match self.types.unboxed(from) {
            Some(prim) => prim == to || prim.widens_to(to),
            None => {
                let boxed = self.types.nullable(from);
                self.types.is_value(from) && self.fits_strictly(boxed, to)
            }
        }
    }

    /// Whether a lambda or something like it could be passed for a parameter.
    fn may_accept(&mut self, ty: Ty, e: &ast::Expr, hint: &Hint) -> bool {
        let e = strip_parens(e);
        if matches!(self.types.kind(ty), TyKind::Infer(_)) {
            return true;
        }
        match &e.kind {
            Ast::Lambda(_) | Ast::MethodRef(_) => self.function_fits(ty, e, hint),
            Ast::New { ty: t, .. } => {
                let path = match &t.kind {
                    ast::TypeExprKind::Named { path, .. } | ast::TypeExprKind::Diamond { path } => path,
                    _ => return false,
                };
                let Some(TypeName::Class(id, _)) = self.find_type(path) else { return false };
                let Some(c) = self.types.class_of(ty) else { return false };
                let raw = self.class_templates[id.0 as usize].raw;
                c == ClassId::OBJECT || self.super_instance(raw, self.class(c).template).is_some()
            }
            _ => match hint {
                Hint::Waiting { class: Some(from), .. } if self.types.elem(self.class(*from).ty).is_some() => {
                    ty == Ty::OBJECT || self.types.elem(ty).is_some()
                }
                Hint::Waiting { class: Some(from), .. } => {
                    let Some(c) = self.types.class_of(ty) else { return false };
                    c == ClassId::OBJECT || self.super_instance(*from, self.class(c).template).is_some()
                }
                _ => true,
            },
        }
    }

    /// True if every argument that `a` accepts would also suit `b`.
    fn more_specific(
        &mut self,
        a: &Candidate,
        b: &Candidate,
        args: &[Arg],
        values: &[Option<Expr>],
        hints: &[Hint],
    ) -> bool {
        let mut same = true;
        for (i, arg) in args.iter().enumerate() {
            let (x, y) = (a.types[i], b.types[i]);
            if x == y {
                continue;
            }
            same = false;
            if self.fits_strictly(x, y) {
                continue;
            }
            // A `ubyte` fits in an `int` and in a `ulong`; the signed type is the usual one.
            if let (Some(p), Some(q)) = (x.int_ty(), y.int_ty()) {
                if p.signed && !q.signed && !self.fits_strictly(y, x) {
                    continue;
                }
            }
            // Every number that fits in a `long` fits in a `bigint`, and those in a `decimal`.
            let size = |c: &Self, t: Ty| match c.big_kind(t) {
                Some(Big::Decimal) => 2,
                Some(Big::Int) => 1,
                None => i32::from(!c.types.unboxed(t).unwrap_or(t).is_integral()) * 3,
            };
            if size(self, x) < size(self, y) && size(self, y) < 3 {
                continue;
            }
            if !is_deferred(&arg.value) || !self.prefers_function(x, y, &hints[i]) {
                return false;
            }
        }
        if !same {
            return true;
        }
        // With the same types, the more ordinary function wins: one without `...`, without type
        // parameters, and then the one that leaves fewer parameters to their defaults. One that
        // asks more of its type parameters is made for them.
        let is_bounded = |c: &Candidate| {
            self.template(c.id).ast.type_params.iter().any(|p| !p.bounds.is_empty())
        };
        // A parameter of type `T[]` or `int` says more than one of type `T`. But an `Integer`
        // is an object, so in a `List<int>`, `remove((Integer) 2)` means the item and not the
        // position.
        let misfits = |c: &Candidate| {
            let is_generic = self.generic_params(c.id);
            let is_boxed = |v: &Expr| !v.ty.is_prim() && self.types.unboxed(v.ty).is_some();
            let is_misfit = |(source, is_generic): (&Source, &bool)| match source {
                Source::Arg(a) => values[*a].as_ref().is_some_and(|v| is_boxed(v) != *is_generic),
                _ => false,
            };
            c.map.iter().zip(&is_generic).filter(|x| is_misfit(*x)).count()
        };
        let rank = |c: &Candidate| {
            let is_plain = c.sig.fallbacks.is_empty();
            (c.expand, c.sig.variadic, !is_plain, !is_bounded(c), misfits(c), c.map.len())
        };
        rank(a) <= rank(b)
    }

    /// Lambdas turn into each other, and so do `string` and `String`.
    fn turns_into(&mut self, from: Ty, to: Ty) -> bool {
        let is_text = |t: Ty| t == Ty::STRING || self.is_string(self.types.unboxed(t).unwrap_or(t));
        if is_text(from) && is_text(to) {
            return true;
        }
        let function = |c: &mut Self, t: Ty| c.types.class_of(t).and_then(|c2| c.function_of(c2)).is_some();
        function(self, from) && function(self, to) && {
            let any = Expr { ty: from, ..Expr::error(Span::default()) };
            self.can_coerce(&any, to)
        }
    }

    /// The first type that does not fit the wildcard which it stands for, such as `Integer` for
    /// `? extends CharSequence`.
    fn misfit(&mut self, sig: &Sig, known: &[Option<Ty>]) -> Option<(Ty, Relation)> {
        let is_clear = |c: &Self, t: Ty| !(t.is_error() || c.types.is_open(t) || c.types.is_any(t));
        for param in sig.declared..known.len() {
            let Some(ty) = known[param] else { continue };
            let plain = Relation { param, is_super: false, of: sig.fallbacks[param] };
            let r = sig.relations.iter().find(|r| r.param == param).copied().unwrap_or(plain);
            let of = self.subst(r.of, known);
            if !is_clear(self, ty) || !is_clear(self, of) {
                continue;
            }
            let (inner, outer) = if r.is_super { (of, ty) } else { (ty, of) };
            if !self.is_within(inner, outer) && !self.turns_into(inner, outer) {
                return Some((ty, Relation { of, ..r }));
            }
        }
        None
    }

    // ----- finishing a call -----

    /// Replaces the types that are still being worked out: with what is known about them, or
    /// else with what their declaration says.
    pub(crate) fn close(&mut self, t: Ty, bounds: &[Bound], fallbacks: &[Ty]) -> Ty {
        let known = known(bounds);
        let mut t = self.subst(t, &known);
        // A fallback can mention other type parameters: `? super T`.
        for _ in 0..3 {
            if !self.types.is_open(t) {
                return t;
            }
            let all: Vec<Option<Ty>> =
                known.iter().zip(fallbacks).map(|(k, f)| Some(k.unwrap_or(*f))).collect();
            t = self.subst(t, &all);
        }
        if self.types.is_open(t) {
            let all = vec![Some(Ty::OBJECT); fallbacks.len()];
            t = self.subst(t, &all);
        }
        t
    }

    fn complete(
        &mut self,
        mut c: Candidate,
        args: &[Arg],
        mut values: Vec<Option<Expr>>,
        want: Option<Ty>,
        ret: Option<Ty>,
        span: Span,
    ) -> Option<Matched> {
        let ret = ret.unwrap_or(c.sig.ret);
        let is_guess = std::mem::take(&mut self.is_guess);
        // Is a single argument for `int... values` the array itself?
        if let Some(Source::Rest(rest)) = c.map.last() {
            if let [a] = rest[..] {
                let array = *c.sig.params.last().unwrap();
                c.expand = match &values[a] {
                    Some(v) if v.ty == Ty::NULL => false,
                    Some(v) => match (self.types.elem(v.ty), self.types.elem(array)) {
                        (Some(from), Some(to)) => {
                            let mut bounds = c.bounds.clone();
                            self.unify(array, v.ty, &mut bounds);
                            let to = self.close(to, &bounds, &c.sig.fallbacks);
                            !(self.converts(from, to) && (from == to || !from.is_prim()))
                        }
                        _ => true,
                    },
                    None => !c.is_array,
                };
            }
        }
        if let Some(want) = want {
            self.unify_result(ret, want, &mut c.bounds, false);
        }
        let pairs = self.pairs(&c);
        for (a, ty) in &pairs {
            if let Some(v) = &values[*a] {
                self.unify(*ty, v.ty, &mut c.bounds);
            }
        }
        self.relate(&c.sig.relations, &mut c.bounds);
        // `TreeMap::new` says nothing about the type arguments, so it comes last.
        let (loose, mut open): (Vec<_>, Vec<_>) = pairs.iter().partition(|(a, ty)| {
            // Unless the surroundings of the call tell what they are.
            let gives = self.types.class_of(*ty).and_then(|c| self.function_of(c)).map(|f| f.ret);
            self.is_loose(&args[*a].value) && !(want.is_some() && gives == Some(ret))
        });
        open.extend(loose);
        let mistakes = self.diags.len();
        for (a, ty) in &open {
            if values[*a].is_none() {
                let e = &args[*a].value;
                let value = match self.deferred_wanted(e, *ty, ret, want, &c) {
                    Some(value) => {
                        self.unify(*ty, value.ty, &mut c.bounds);
                        value
                    }
                    None => self.deferred(e, *ty, want.map(|w| (ret, w)), &mut c.bounds, &c.sig),
                };
                if value.ty.is_error() {
                    return None;
                }
                self.relate(&c.sig.relations, &mut c.bounds);
                values[*a] = Some(value);
            }
        }
        // After a mistake in a lambda, nobody knows what `list.map(x -> ...)` gives.
        let known_ret = self.subst(ret, &known(&c.bounds));
        if self.diags.len() > mistakes && want.is_none() && self.types.is_open(known_ret) {
            return None;
        }
        if let Some(want) = want {
            self.unify_result(ret, want, &mut c.bounds, true);
        }
        let result = self.subst(ret, &known(&c.bounds));
        self.is_guess = is_guess
            || self.types.is_open(result)
            || self.is_guess && self.types.is_open(ret);
        let type_args: Vec<Ty> = (0..c.bounds.len())
            .map(|i| {
                if let Some(ty) = c.bounds[i].ty().filter(|t| self.types.is_any(*t)) {
                    return ty;
                }
                let ty = self.types.infer(i);
                self.close(ty, &c.bounds, &c.sig.fallbacks)
            })
            .collect();
        let all: Vec<Option<Ty>> = type_args.iter().copied().map(Some).collect();
        let ast = self.template(c.id).ast.clone();
        if ast.type_params.iter().any(|p| !p.bounds.is_empty()) && !self.sources.is_std(span) {
            self.bound_checks.push(resolve::BoundCheck::Func(c.id, type_args.clone(), span));
        }
        if let Some((ty, r)) = self.misfit(&c.sig, &all) {
            let (ty, of) = (self.show(ty), self.show(r.of));
            let word = if r.is_super { "super" } else { "extends" };
            self.error(span, format!("`{ty}` does not fit `? {word} {of}`"));
            return None;
        }
        let ret = self.subst(ret, &all);

        // Convert the arguments, and put them in the order of the parameters.
        let mut out = Vec::new();
        let mut order = Vec::new();
        let mut failed = false;
        for (source, &ty) in c.map.iter().zip(&c.sig.params) {
            let ty = self.subst(ty, &all);
            match source {
                Source::Default => out.push(None),
                Source::Arg(a) => {
                    order.push((*a, out.len()));
                    let value = values[*a].take().unwrap();
                    let param = &ast.params[out.len()];
                    let value = match param.by_ref {
                        true => self.reference_to(value, ty, param),
                        false => self.coerce(value, ty),
                    };
                    out.push(Some(value));
                }
                Source::Rest(rest) if !c.expand => {
                    let a = rest[0];
                    order.push((a, out.len()));
                    out.push(Some(self.coerce(values[a].take().unwrap(), ty)));
                }
                Source::Rest(rest) => {
                    let elem = self.types.elem(ty).unwrap_or(ty);
                    let items: Vec<Expr> =
                        rest.iter().map(|a| self.coerce(values[*a].take().unwrap(), elem)).collect();
                    failed |= items.iter().any(|v| v.ty.is_error());
                    if let Some(first) = rest.first() {
                        order.push((*first, out.len()));
                    }
                    out.push(Some(Expr::new(ExprKind::ArrayLit(items), ty, span)));
                }
            }
            failed |= matches!(out.last(), Some(Some(v)) if v.ty.is_error());
        }
        if ast.mods.is_native {
            // The `...` of a C function has no type, so it is not among the parameters.
            if let Some(Source::Rest(rest)) = c.map.get(c.sig.params.len()) {
                for a in rest {
                    let value = values[*a].take().unwrap();
                    out.push(Some(self.c_argument(value)));
                }
            }
        }
        if failed {
            return None;
        }
        // Named arguments may come in any order, but run in the order they are written.
        let mut before = Vec::new();
        if !order.is_sorted() {
            order.sort();
            for (_, i) in order {
                let (value, store) = self.once(out[i].take().unwrap());
                before.extend(store);
                out[i] = Some(value);
            }
        }
        Some(Matched { id: c.id, type_args, values: out, ret, before })
    }

    /// What C does to an argument that its function does not name.
    fn c_argument(&mut self, e: Expr) -> Expr {
        let e = self.unbox(e);
        let to = if e.ty == Ty::FLOAT { Ty::DOUBLE } else { e.ty.promoted() };
        if e.ty.is_numeric() {
            return self.cast_number(e, to);
        }
        e
    }

    /// Whether an argument creates an object whose type arguments have to come from elsewhere.
    fn is_loose(&mut self, e: &ast::Expr) -> bool {
        let is_diamond = |e: &ast::Expr| match &strip_parens(e).kind {
            Ast::New { ty, .. } => matches!(ty.kind, ast::TypeExprKind::Diamond { .. }),
            _ => false,
        };
        match &strip_parens(e).kind {
            Ast::Lambda(l) => matches!(&l.body, ast::LambdaBody::Expr(e) if is_diamond(e)),
            Ast::MethodRef(r) if r.name.as_str() == "new" => match r.ty.as_ref().map(|t| &t.kind) {
                Some(ast::TypeExprKind::Named { path, args }) => {
                    let of = self.find_type(path).filter(|_| args.is_empty());
                    let Some(TypeName::Class(id, _)) = of else { return false };
                    !self.class_templates[id.0 as usize].ast.type_params.is_empty()
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// Checks a call such as `toList()` in `List<int> xs = values.collect(toList())`, where what
    /// is expected of the outer call says something about the inner one. Gives nothing if that
    /// does not lead anywhere.
    fn deferred_wanted(&mut self, e: &ast::Expr, ty: Ty, ret: Ty, want: Option<Ty>, c: &Candidate) -> Option<Expr> {
        let want = want.filter(|w| *w != Ty::OBJECT && self.types.is_nullable(*w))?;
        let TyKind::Infer(i) = *self.types.kind(ret) else { return None };
        if c.bounds[i as usize] != Bound::Unknown || !matches!(strip_parens(e).kind, Ast::Call { .. }) {
            return None;
        }
        let mut bounds = c.bounds.clone();
        bounds[i as usize] = Bound::Exactly(want);
        let to = self.outline(ty, &bounds, &c.sig);
        let before = self.before();
        let value = self.expr(e, Some(to));
        if self.diags.is_empty() && !value.ty.is_error() {
            self.unify(ty, value.ty, &mut bounds);
            // It has to be what was asked for, except for the types that nobody knows.
            let mut found = vec![Bound::Unknown; bounds.len()];
            self.unify(ty, value.ty, &mut found);
            if found[i as usize].ty() == Some(want) {
                self.keep(before);
                return Some(value);
            }
        }
        self.undo(before);
        None
    }

    /// Checks a lambda or something like it, now that the function is known. `result` is the
    /// type of what the function gives, and what is expected of that.
    fn deferred(&mut self, e: &ast::Expr, ty: Ty, result: Option<(Ty, Ty)>, bounds: &mut [Bound], sig: &Sig) -> Expr {
        if self.is_loose(e) {
            let ret = self.types.class_of(ty).and_then(|c| self.function_of(c)).map(|f| f.ret);
            if let Some(ret) = ret {
                let is_unknown = |i: u32| matches!(bounds[i as usize], Bound::Unknown | Bound::AtMost(_));
                // `C extends Collection<T>` says enough about a `C` to create one.
                let mut like = self.subst(ret, &known(bounds));
                // Something else may still ask for another type.
                self.is_guess |= self.types.is_open(like);
                if let TyKind::Infer(i) = *self.types.kind(like) {
                    let above = sig.relations.iter().find(|r| r.param == i as usize && !r.is_super);
                    like = self.subst(above.map_or(like, |r| r.of), &known(bounds));
                }
                let mut want = self.close(like, bounds, &sig.fallbacks);
                if let (TyKind::Infer(_), Some((r, w))) = (self.types.kind(ret), result) {
                    if r == ret && matches!(*self.types.kind(ret), TyKind::Infer(i) if is_unknown(i)) {
                        want = w;
                    }
                }
                self.body_want = Some(want).filter(|w| self.types.class_of(*w).is_some());
            }
        }
        if matches!(strip_parens(e).kind, Ast::Lambda(_) | Ast::MethodRef(_)) {
            self.settle_result(ty, bounds, sig);
        }
        match &strip_parens(e).kind {
            Ast::Lambda(l) => self.lambda_for(l, ty, bounds, &sig.fallbacks, None, e.span),
            Ast::MethodRef(r) => self.method_ref_for(r, ty, bounds, &sig.fallbacks, e.span),
            kind => {
                let want = match kind {
                    Ast::Call { .. } | Ast::New { .. } => self.outline(ty, bounds, sig),
                    _ => self.close(ty, bounds, &sig.fallbacks),
                };
                let value = self.expr(e, Some(want).filter(|w| !w.is_error()));
                self.unify(ty, value.ty, bounds);
                value
            }
        }
    }

    /// A lambda for a `Function<? super K, ? extends V>` should give a `V`, if that is known.
    fn settle_result(&mut self, ty: Ty, bounds: &mut [Bound], sig: &Sig) {
        let function = self.types.class_of(ty).and_then(|c| self.function_of(c));
        let Some(ret) = function.map(|f| f.ret) else { return };
        let TyKind::Infer(i) = *self.types.kind(ret) else { return };
        let i = i as usize;
        if i < sig.declared || bounds[i] != Bound::Unknown {
            return;
        }
        let of = self.subst(sig.fallbacks[i], &known(bounds));
        if of != Ty::OBJECT && !self.types.is_open(of) {
            bounds[i] = Bound::Exactly(of);
        }
    }

    /// The type that an argument should have, with `Ty::ERROR` for what is not known yet.
    fn outline(&mut self, ty: Ty, bounds: &[Bound], sig: &Sig) -> Ty {
        let mut all = known(bounds);
        for (i, known) in all.iter_mut().enumerate().filter(|(_, known)| known.is_none()) {
            // A `? super T` is as good as `T`.
            let of = if i < sig.declared { Ty::OBJECT } else { sig.fallbacks[i] };
            *known = Some(if of == Ty::OBJECT { Ty::ERROR } else { of });
        }
        let mut ty = ty;
        for _ in 0..4 {
            ty = self.subst(ty, &all);
        }
        if self.types.is_open(ty) { Ty::ERROR } else { ty }
    }

    /// Fills in the default values of parameters that got no argument.
    pub(crate) fn with_defaults(
        &mut self,
        id: TemplateId,
        type_args: &[Ty],
        values: Vec<Option<Expr>>,
    ) -> Vec<Expr> {
        let mut out = Vec::new();
        for (i, v) in values.into_iter().enumerate() {
            out.push(match v {
                Some(v) => v,
                None => self.default_value(id, type_args, i),
            });
        }
        out
    }

    /// Checks a default value where the function is declared, not where it is called.
    pub(crate) fn default_value(&mut self, id: TemplateId, type_args: &[Ty], param: usize) -> Expr {
        let ast = self.template(id).ast.clone();
        let known: Vec<Option<Ty>> = type_args.iter().copied().map(Some).collect();
        let ty = self.signature(id).params[param];
        let ty = self.subst(ty, &known);
        let (_, env) = self.declared_args(id, type_args);
        let Some(default) = &ast.params[param].default else {
            // `int... values` without any.
            return Expr::new(ExprKind::ArrayLit(Vec::new()), ty, ast.name_span);
        };
        let scopes = std::mem::replace(&mut self.cx().scopes, vec![Vec::new()]);
        let is_lambda = std::mem::replace(&mut self.cx().is_lambda, false);
        let value = self.in_env(env, |c| c.expr_to(default, ty));
        self.cx().scopes = scopes;
        self.cx().is_lambda = is_lambda;
        value
    }

    /// Matches arguments to parameters by position and name.
    fn map_args(&self, id: TemplateId, args: &[Arg]) -> Result<Vec<Source>, MapError> {
        let ast = &self.template(id).ast;
        let mut map: Vec<Option<Source>> = vec![None; ast.params.len()];
        for (a, arg) in args.iter().enumerate() {
            let param = match arg.name {
                None => match ast.params.last() {
                    Some(last) if last.variadic && a >= ast.params.len() - 1 => {
                        match map.last_mut().unwrap() {
                            Some(Source::Rest(rest)) => rest.push(a),
                            Some(_) => return Err(MapError::Twice(a)),
                            empty => *empty = Some(Source::Rest(vec![a])),
                        }
                        continue;
                    }
                    _ if a >= ast.params.len() => return Err(MapError::TooMany),
                    _ => a,
                },
                Some((name, _)) => match ast.params.iter().position(|p| p.name == name) {
                    Some(i) => i,
                    None => return Err(MapError::NoSuchName(a)),
                },
            };
            if map[param].is_some() {
                return Err(MapError::Twice(a));
            }
            map[param] = Some(Source::Arg(a));
        }
        map.into_iter()
            .zip(&ast.params)
            .map(|(source, p)| match source {
                Some(s) => Ok(s),
                None if p.variadic => Ok(Source::Rest(Vec::new())),
                None if p.default.is_some() => Ok(Source::Default),
                None => Err(MapError::Missing(p.name)),
            })
            .collect()
    }

    /// Whether a function can be called with this many arguments.
    pub(crate) fn takes(&self, id: TemplateId, count: usize) -> bool {
        let params = &self.template(id).ast.params;
        let needed = params.iter().filter(|p| p.default.is_none() && !p.variadic).count();
        let is_variadic = params.last().is_some_and(|p| p.variadic);
        count >= needed && (count <= params.len() || is_variadic)
    }

    fn wrong_args(&mut self, id: TemplateId, name: &str, args: &[Arg], e: MapError, span: Span) {
        let ast = self.template(id).ast.clone();
        let required = ast.params.iter().filter(|p| p.default.is_none()).count();
        let mut d = match e {
            MapError::TooMany => {
                let at = args[ast.params.len()].value.span;
                let most = if required < ast.params.len() { "at most " } else { "" };
                let takes = count(ast.params.len(), "argument");
                let d = Diagnostic::error(at, format!("`{name}` takes {most}{takes}, but got {}", args.len()));
                if ast.kind == FuncKind::Constructor && ast.params.is_empty() && !self.files[self.env.file].is_java {
                    let class = self.template(id).owner.expect("a constructor has a class");
                    let method = self.methods_named(class, Sym::new(name)).first().copied();
                    if method.is_some() {
                        let help = format!("a constructor has no `void` in front of it: `{name}(...) {{ ... }}`");
                        self.report(d.help(help));
                        return;
                    }
                    let fields: Vec<Sym> = self.class(class).fields.iter().map(|f| f.name).collect();
                    self.report(match fields.first() {
                        Some(f) => d
                            .help(format!("name the field: `new {name}({f} = ...)`"))
                            .help(format!("or write a constructor: `{name}(...) {{ ... }}`")),
                        None => d.help(format!("write a constructor: `{name}(...) {{ ... }}`")),
                    });
                    return;
                }
                d
            }
            MapError::Missing(p) => {
                Diagnostic::error(span, format!("the argument `{p}` of `{name}` is missing"))
            }
            MapError::NoSuchName(a) => {
                let (wrong, at) = args[a].name.unwrap();
                let mut d = Diagnostic::error(at, format!("`{name}` has no parameter `{wrong}`"));
                let names = ast.params.iter().map(|p| p.name.as_str());
                if let Some(n) = closest(wrong.as_str(), names) {
                    d = d.help(format!("did you mean `{n}`?"));
                } else if self.find_local(wrong).is_some() {
                    d = d.help(format!("to change the variable `{wrong}`, write `({wrong} = ...)`"));
                }
                d
            }
            MapError::Twice(a) => {
                let at = args[a].name.map_or(args[a].value.span, |(_, at)| at);
                Diagnostic::error(at, "this parameter already has a value")
            }
        };
        let owner = self.template(id).owner.map(|c| self.class(c).ty);
        let function = owner.map(|ty| self.show(ty)).filter(|shown| shown.starts_with('('));
        d = d.help(match function {
            Some(ty) => format!("its type is `{ty}`"),
            None => format!("its declaration is `{}`", self.describe(id)),
        });
        self.report(d);
    }

    fn unknown_method(&mut self, c: ClassId, name: Sym, at: Span, shown: &str) {
        let mut d = Diagnostic::error(at, format!("`{shown}` has no method `{name}`"));
        let is_java = self.files[self.env.file].is_java;
        let string = self.special.string.map(|id| self.class_templates[id.0 as usize].raw);
        if let Some(string) = string.filter(|_| c == ClassId::STRING && !is_java) {
            if !self.methods_named(string, name).is_empty() {
                self.report(d.help("a `String` never changes; make it a `string`, which can"));
                return;
            }
        }
        let mut names: Vec<&str> = Vec::new();
        for s in self.supertypes(c).iter().copied() {
            let methods = self.members(s).methods.clone();
            for m in methods {
                let ast = &self.template(m).ast;
                if ast.kind == FuncKind::Normal && !ast.name.as_str().contains('$') {
                    names.push(ast.name.as_str());
                }
            }
        }
        let is_array = self.types.elem(self.class(c).ty).is_some();
        if self.may_stand_after(c, Sym::new("take")) {
            // What is called differently with Java's streams.
            let help = match name.as_str() {
                "limit" => "write `take(3)`",
                "dropWhile" => "write `skipWhile(...)`",
                "flatMap" => "write `items.map(x -> ...).flatten()`",
                "anyMatch" => "write `any(...)`",
                "allMatch" => "write `all(...)`",
                "noneMatch" => "write `!items.any(...)`",
                "findFirst" | "findAny" => "write `find(x -> ...)`, which gives `null` if there is none",
                "mapToInt" | "mapToLong" | "mapToDouble" | "mapToObj" | "boxed" => "`map(...)` works for every type",
                "average" => "write `mean()`",
                "collect" => "write `toList()`, `toSet()`, `toMap(key, value)`, `groupBy(key)`, `countBy(key)` or `join(\", \")`",
                "peek" => "write `forEach(...)`, or print inside of `map`",
                _ => "",
            };
            if !help.is_empty() {
                return self.report(d.help(help));
            }
        }
        // The names that other languages and other classes use for the same thing.
        let instead = match name.as_str() {
            "length" | "size" | "len" | "count" if is_array => {
                d = d.help("the length of an array is a field: `array.length`");
                self.report(d);
                return;
            }
            "push" | "add" | "append" | "push_back" | "remove" | "pop" if is_array => {
                d = d.help("an array keeps its length; use an `ArrayList` for one that grows");
                self.report(d);
                return;
            }
            "last" | "back" | "peekLast" | "end" if names.contains(&"getLast") => Some("getLast"),
            "first" | "front" | "peekFirst" | "begin" if names.contains(&"getFirst") => Some("getFirst"),
            "length" | "len" | "count" if names.contains(&"size") => Some("size"),
            "add" | "set" | "insert" if names.contains(&"put") => Some("put"),
            "size" | "len" | "count" if names.contains(&"length") => Some("length"),
            "push" | "append" | "push_back" if names.contains(&"add") => Some("add"),
            "has" | "includes" if names.contains(&"contains") => Some("contains"),
            "has" | "contains" if names.contains(&"containsKey") => Some("containsKey"),
            "upper" | "toUpper" if names.contains(&"toUpperCase") => Some("toUpperCase"),
            "lower" | "toLower" if names.contains(&"toLowerCase") => Some("toLowerCase"),
            n => closest(n, names.iter().copied()),
        };
        let part = name.as_str().strip_prefix("get").map(|n| n.to_lowercase()).filter(|n| names.contains(&n.as_str()));
        if let Some(n) = part {
            d = d.help(format!("write `value.{n}`"));
        } else if let Some(n) = instead {
            d = d.help(format!("did you mean `{n}`?"));
        } else if self.find_field(c, name).is_some() || self.find_static(c, name).is_some() {
            d = d.help(format!("`{name}` is a field; write it without `()`"));
        }
        self.report(d);
    }

    /// A function's header, for messages.
    pub(crate) fn describe(&mut self, id: TemplateId) -> String {
        self.describe_parts(id).0
    }

    /// The same, and which parts of it are the parameters.
    pub(crate) fn describe_parts(&mut self, id: TemplateId) -> (String, Vec<std::ops::Range<usize>>) {
        let sig = self.signature(id);
        let ast = self.template(id).ast.clone();
        let mut types = sig.params.iter();
        let mut params = Vec::new();
        for p in &ast.params {
            let Some(written) = &p.ty else {
                params.push("...".to_string());
                continue;
            };
            let ty = *types.next().unwrap();
            let (ty, dots) = match self.types.elem(ty).filter(|_| p.variadic) {
                Some(elem) => (elem, "..."),
                None => (ty, ""),
            };
            // A type parameter has no name of its own once it is resolved.
            let ty = match self.types.is_open(ty) {
                true => self.sources.text_of(written.span).to_string(),
                false => self.show(ty),
            };
            let default = match &p.default {
                Some(d) => format!(" = {}", self.sources.text_of(d.span)),
                None => String::new(),
            };
            let and = if p.by_ref { "&" } else { "" };
            params.push(format!("{ty}{and}{dots} {}{default}", p.name));
        }
        let mut text = match &ast.ret {
            _ if ast.kind == FuncKind::Constructor => String::new(),
            Some(written) if self.types.is_open(sig.ret) => format!("{} ", self.sources.text_of(written.span)),
            _ => format!("{} ", self.show(sig.ret)),
        };
        text += &format!("{}(", ast.name);
        let mut places = Vec::new();
        for (i, p) in params.iter().enumerate() {
            text += if i > 0 { ", " } else { "" };
            places.push(text.len()..text.len() + p.len());
            text += p;
        }
        text.push(')');
        (text, places)
    }

    // ----- operators -----

    /// Calls the `operator` function for `l op r`, if a class has one that fits.
    pub(crate) fn binary_operator(&mut self, op: BinOp, l: &Expr, r: &Expr, span: Span) -> Option<Expr> {
        // `!=` follows from `==`, and the other comparisons follow from `<`.
        let (name, swap, negate) = match op {
            BinOp::Ne => ("operator==".to_string(), false, true),
            BinOp::Gt => ("operator<".to_string(), true, false),
            BinOp::Le => ("operator<".to_string(), true, true),
            BinOp::Ge => ("operator<".to_string(), false, true),
            _ => (format!("operator{}", op.text()), false, false),
        };
        let mut before = Vec::new();
        let (mut l, mut r) = (l.clone(), r.clone());
        if swap {
            let (first, second) = (self.once(l), self.once(r));
            before.extend(first.1.into_iter().chain(second.1));
            (l, r) = (second.0, first.0);
        }
        let mut result = self.call_operator_function(&name, vec![l, r], span)?;
        if negate && !result.ty.is_error() {
            let value = self.coerce(result, Ty::BOOL);
            result = self.make_unary(UnOp::Not, value, span);
        }
        if before.is_empty() {
            return Some(result);
        }
        let ty = result.ty;
        Some(Expr::new(ExprKind::Block(before, Box::new(result)), ty, span))
    }

    pub(crate) fn unary_operator(&mut self, op: AstUnOp, e: Expr, span: Span) -> Option<Expr> {
        self.call_operator_function(&format!("operator{}", op.text()), vec![e], span)
    }

    /// An operator is a method of its first operand, or a function that takes all of them.
    fn call_operator_function(&mut self, name: &str, operands: Vec<Expr>, span: Span) -> Option<Expr> {
        let sym = Sym::new(name);
        let mut methods = Vec::new();
        let mut functions = Vec::new();
        for (i, o) in operands.iter().enumerate() {
            let Some(c) = self.types.class_of(o.ty) else { continue };
            for m in self.methods_named(c, sym) {
                if self.template(m).is_static {
                    if !functions.contains(&m) {
                        functions.push(m);
                    }
                } else if i == 0 {
                    methods.push(m);
                }
            }
        }
        functions.extend(self.find_functions(sym));
        for (found, is_method) in [(methods, true), (functions, false)] {
            let given = if is_method { &operands[1..] } else { &operands[..] };
            let args: Vec<Arg> = given
                .iter()
                .map(|e| Arg { name: None, value: ast::Expr { kind: Ast::Null, span: e.span } })
                .collect();
            let values: Vec<Option<Expr>> = given.iter().cloned().map(Some).collect();
            let mut list = Vec::new();
            for id in found {
                if let Ok(map) = self.map_args(id, &args) {
                    list.push(self.candidate(id, map, &[], args.len()));
                }
            }
            let mut best = self.pick(&list, &args, &values, &[]);
            let Some(best) = best.pop().filter(|_| best.is_empty()) else { continue };
            let m = self.complete(best, &args, values, None, None, span)?;
            if !is_method {
                let f = self.instance(m.id, m.type_args.clone());
                return Some(self.finish_call(Callee::Func(f), None, m, span));
            }
            let mut object = operands[0].clone();
            if self.types.is_struct(object.ty) {
                // An operator works on values, so what follows cannot change the first one.
                object = Expr { kind: ExprKind::Copy(Box::new(object.clone())), ..object };
            }
            let (callee, object) = self.callee_on(object, m.id, m.type_args.clone());
            return Some(self.finish_call(callee, Some(object), m, span));
        }
        None
    }
}

/// The parts of a call that do not depend on what is called.
#[derive(Clone, Copy)]
pub(crate) struct Call<'c> {
    pub name: Sym,
    pub at: Span,
    pub explicit: &'c [Ty],
    pub args: &'c [Arg],
    pub want: Option<Ty>,
    pub span: Span,
}

fn count(n: usize, what: &str) -> String {
    if n == 1 {
        format!("1 {what}")
    } else {
        format!("{n} {what}s")
    }
}

/// True for arguments whose type depends on the parameter they are passed for.
pub(crate) fn is_deferred(e: &ast::Expr) -> bool {
    match &strip_parens(e).kind {
        Ast::Lambda(_) | Ast::MethodRef(_) | Ast::ArrayInit(_) => true,
        Ast::New { ty, .. } => matches!(ty.kind, ast::TypeExprKind::Diamond { .. }),
        Ast::Ternary(_, a, b) => is_deferred(a) || is_deferred(b),
        _ => false,
    }
}

/// True for expressions whose type can depend on what they are used for.
pub(crate) fn is_flexible(e: &ast::Expr) -> bool {
    match &strip_parens(e).kind {
        Ast::Call { .. } | Ast::Switch(_) | Ast::NewArray { .. } => true,
        Ast::Ternary(_, a, b) => is_flexible(a) || is_flexible(b),
        Ast::OrElse(_, b) => is_flexible(b),
        _ => false,
    }
}

/// True for expressions that can also stand alone, so that a lambda does not need a result.
pub(crate) fn is_statement(e: &ast::Expr) -> bool {
    matches!(
        strip_parens(e).kind,
        Ast::Call { .. } | Ast::Assign { .. } | Ast::OrAssign(..) | Ast::Become(..) | Ast::IncDec { .. } | Ast::New { .. } | Ast::InnerNew(..)
    ) || matches!(&strip_parens(e).kind, Ast::IfPresent(_, rest) if is_statement(rest))
}

/// Whether some `return` in the body of a lambda has a value.
pub(crate) fn returns_value(stmts: &[ast::Stmt]) -> bool {
    let block = |b: &ast::Block| returns_value(&b.stmts);
    let one = |s: &ast::Stmt| returns_value(std::slice::from_ref(s));
    stmts.iter().any(|s| match &s.kind {
        AstStmt::Return(value) => value.is_some(),
        AstStmt::If { then, els, .. } => one(then) || els.as_ref().is_some_and(|e| one(e)),
        AstStmt::While { body, .. } | AstStmt::DoWhile { body, .. } | AstStmt::For { body, .. } => one(body),
        AstStmt::ForEach(f) => one(&f.body),
        AstStmt::Labeled(_, s) => one(s),
        AstStmt::Block(b) | AstStmt::Unsafe(b) | AstStmt::Synchronized(_, b) => block(b),
        AstStmt::Try(t) => {
            block(&t.body)
                || t.catches.iter().any(|c| block(&c.body))
                || t.finally.as_ref().is_some_and(block)
        }
        AstStmt::Switch(s) => s.cases.iter().any(|c| match &c.body {
            ast::CaseBody::Old(stmts) => returns_value(stmts),
            ast::CaseBody::Expr(_) => false,
            ast::CaseBody::Stmt(s) => one(s),
        }),
        _ => false,
    })
}

/// Makes a syntax node for code that the compiler adds itself.
pub(crate) fn node(kind: Ast, span: Span) -> ast::Expr {
    ast::Expr { kind, span }
}

/// Methods that put something into a collection.
fn adds(name: &str) -> bool {
    matches!(
        name,
        "add" | "addAll" | "addFirst" | "addLast" | "push" | "offer" | "offerFirst" | "offerLast" | "put" | "putAll"
            | "putIfAbsent" | "computeIfAbsent" | "merge"
    )
}

/// Lets a statement run before an expression.
pub(crate) fn after(before: Vec<Stmt>, e: Expr) -> Expr {
    if before.is_empty() {
        return e;
    }
    let (ty, span) = (e.ty, e.span);
    Expr::new(ExprKind::Block(before, Box::new(e)), ty, span)
}
