//! Expressions.

use super::access::Place;
use super::names::Named;
use super::resolve::Big;
use super::switch::Goal;
use super::*;
use crate::ast::{Arg, BinOp, ExprKind as Ast, TypeExpr, TypeExprKind, UnOp as AstUnOp};
use crate::ir::{Const, Expr, ExprKind, Stmt, StmtKind, UnOp};
use crate::lexer::IntSuffix;
use crate::parser::strip_parens;
use crate::types::arithmetic_type;

impl<'a> Checker<'a> {
    /// Checks an expression and converts it to `to`.
    pub(crate) fn expr_to(&mut self, e: &ast::Expr, to: Ty) -> Expr {
        if let Ast::Switch(s) = &strip_parens(e).kind {
            // Each value converts on its own.
            return self.switch_expr(s, Goal::Exactly(to), e.span);
        }
        let value = self.expr(e, Some(to));
        self.coerce(value, to)
    }

    /// Checks an expression. `want` is the type its surroundings would like it to have, which
    /// decides the type of literals and lambdas; the result may still have another type.
    pub(crate) fn expr(&mut self, e: &ast::Expr, want: Option<Ty>) -> Expr {
        let value = self.expr_part(e, want);
        if self.types.fixed(value.ty).is_none() || want == Some(value.ty) {
            return value;
        }
        let shown = self.show(value.ty);
        let d = Diagnostic::error(value.span, format!("this `{shown}` is stored in place, so nothing can refer to it"));
        let d = match self.sources.text_of(value.span) {
            text if text.contains('\n') => d,
            text => d
                .help(format!("`{text}.clone()` makes an ordinary array with the same elements"))
                .help(format!("in `unsafe` code, `&{text}[0]` points at the first element")),
        };
        self.report(d);
        Expr::error(value.span)
    }

    /// The same where only a part of the value is used, so that it can be an array in place.
    pub(crate) fn expr_part(&mut self, e: &ast::Expr, want: Option<Ty>) -> Expr {
        let first = self.borrowed.len();
        let value = self.expr_alone(e, want);
        self.give_back(first, value)
    }

    fn expr_alone(&mut self, e: &ast::Expr, want: Option<Ty>) -> Expr {
        let span = e.span;
        // `(int) -> boolean test = isEven && !isBig;`
        if matches!(e.kind, Ast::Name(_) | Ast::And(..) | Ast::Or(..) | Ast::Unary(AstUnOp::Not, _)) {
            let class = want.and_then(|w| self.types.class_of(w));
            if class.is_some_and(|c| self.function_of(c).is_some()) {
                if let Some(f) = self.as_function(e) {
                    return self.expr_alone(&f, want);
                }
            }
        }
        match &e.kind {
            Ast::Int { value, suffix, decimal } => {
                self.int_literal(*value, *suffix, *decimal, false, want, span)
            }
            Ast::Float { value, single } => {
                let want = want.map(|w| self.types.unboxed(w).unwrap_or(w));
                if *single || want == Some(Ty::FLOAT) {
                    let value = f64::from(*value as f32);
                    return Expr::constant(Const::Float(value), Ty::FLOAT, span);
                }
                Expr::constant(Const::Float(*value), Ty::DOUBLE, span)
            }
            Ast::Str(s) if self.is_bytes(want) => self.bytes_in_place(s, want.unwrap(), span),
            Ast::Str(s) => Expr::constant(Const::Str(s.clone()), Ty::STRING, span),
            Ast::Char(c) => Expr::constant(Const::Int(i128::from(*c)), Ty::CHAR, span),
            Ast::Bool(b) => Expr::constant(Const::Bool(*b), Ty::BOOL, span),
            Ast::Null => Expr::constant(Const::Null, Ty::NULL, span),
            Ast::Name(name) => self.name(*name, span),
            Ast::Default(t) => {
                let ty = self.resolve_value_type(t);
                let zero = match ty {
                    Ty::BOOL => Const::Bool(false),
                    ty if ty.is_floating() => Const::Float(0.0),
                    ty if ty.is_prim() => Const::Int(0),
                    _ => Const::Null,
                };
                Expr::constant(zero, ty, span)
            }
            Ast::This => match self.this(span) {
                Some(this) => {
                    if self.cx().before_super {
                        self.no_object(Sym::new("this"), span);
                    }
                    this
                }
                None => {
                    self.report(
                        Diagnostic::error(span, "there is no `this` here")
                            .help("this code is `static`, or outside of any class"),
                    );
                    Expr::error(span)
                }
            },
            Ast::Super => {
                self.error(span, "`super` is only used to call a method: `super.method()`");
                Expr::error(span)
            }
            Ast::Paren(inner) => {
                let mut value = self.expr_part(inner, want);
                value.span = span;
                value
            }
            Ast::Unary(AstUnOp::Not, _) | Ast::And(..) | Ast::Or(..) | Ast::InstanceOf(..) | Ast::Found { .. } => {
                self.condition(e).0
            }
            Ast::Unary(op, operand) => self.unary(*op, operand, want, span),
            Ast::Binary(op, l, r) => self.binary(*op, l, r, want, span),
            Ast::Each { lists, body, is_asked } => self.each(lists, body, *is_asked, want, span),
            Ast::Within(test, limit) => self.within(test, limit, span),
            Ast::Ternary(c, a, b) => self.ternary(c, a, b, want, span),
            Ast::OrElse(a, b) => self.or_else(a, b, want, span),
            Ast::OrAssign(a, b) => self.or_assign(a, b, span),
            Ast::Become(a, rest) => self.become_result(a, rest, span),
            Ast::IfPresent(a, rest) => self.if_present(a, rest, span),
            Ast::Assign { target, op: None, value } => self.assign(target, value, span),
            Ast::Assign { target, op: Some(op), value } => self.op_assign(*op, target, value, span),
            Ast::IncDec { target, inc, prefix } => self.inc_dec(target, *inc, *prefix, span),
            Ast::Call { callee, type_args, args } => self.call(callee, type_args, args, want, span),
            Ast::Index(base, index) => self.index(base, index, span),
            Ast::Field { base, name, name_span } => self.field(base, *name, *name_span, span),
            Ast::Cast(ty, operand) => self.cast(ty, operand, span),
            Ast::New { ty, args, body } => self.new_object(ty, args, body.as_ref(), None, want, span),
            Ast::InnerNew(outer, new) => {
                let outer = self.expr(outer, None);
                let Ast::New { ty, args, body } = &new.kind else {
                    self.error(new.span, "expected an inner class here");
                    return Expr::error(span);
                };
                if outer.ty.is_error() {
                    return outer;
                }
                self.new_object(ty, args, body.as_ref(), Some(outer), want, span)
            }
            Ast::NewArray { elem, dims, extra_dims } => {
                let elem = self.array_elem(elem, dims.len() + extra_dims, want);
                self.new_array(elem, dims, *extra_dims, span)
            }
            Ast::NewFilled(array, args) => self.new_filled(array, args, want, span),
            Ast::ArrayLit(ty, items) => {
                let ty = self.resolve_value_type(ty);
                self.array_literal(ty, items, span)
            }
            Ast::ArrayInit(items) => match want {
                Some(ty) if self.types.elem(ty).or(self.types.fixed(ty).map(|f| f.0)).is_some() || ty.is_error() => {
                    self.array_literal(ty, items, span)
                }
                _ => {
                    // `Matrix m = {{1, 2}, {3, 4}};`
                    let makers = want.map_or(Vec::new(), |ty| self.implicit_constructors(ty));
                    if let Some((m, param)) = makers.into_iter().find(|(_, p)| self.types.elem(*p).is_some()) {
                        let array = self.array_literal(param, items, span);
                        return self.construct_implicitly(m, param, array, want.unwrap());
                    }
                    if let Some(ty) = want.filter(|ty| *ty != Ty::VOID) {
                        let shown = self.show(ty);
                        self.error(span, format!("`{{ ... }}` makes an array, which cannot be used as `{shown}`"));
                        return Expr::error(span);
                    }
                    self.report(
                        Diagnostic::error(span, "`{ ... }` only makes an array when the type is known")
                            .help("write `new int[] {1, 2, 3}`"),
                    );
                    Expr::error(span)
                }
            },
            Ast::ListLit(items) => self.list_literal(items, want, span),
            Ast::MapLit(entries) => self.map_literal(entries, want, span),
            Ast::Lambda(lambda) => self.lambda(lambda, want, span),
            Ast::MethodRef(r) => self.method_ref(r, want, span),
            Ast::Switch(s) => self.switch_expr(s, Goal::About(want), span),
            Ast::ClassOf(ty) => {
                let ty = self.resolve_type(ty);
                if ty.is_error() { Expr::error(span) } else { self.type_literal(ty, span) }
            }
            Ast::Sizeof(ty) => {
                let ty = self.resolve_value_type(ty);
                Expr::new(ExprKind::Size(ty), Ty::LONG, span)
            }
        }
    }

    // ----- literals and names -----

    fn int_literal(
        &mut self,
        value: u64,
        suffix: IntSuffix,
        decimal: bool,
        negative: bool,
        want: Option<Ty>,
        span: Span,
    ) -> Expr {
        let v = if negative { -i128::from(value) } else { i128::from(value) };
        let natural = match suffix {
            IntSuffix::None => Ty::INT,
            IntSuffix::Long => Ty::LONG,
            IntSuffix::Uint => Ty::UINT,
            IntSuffix::Ulong => Ty::ULONG,
            IntSuffix::Big => return self.big_literal(negative, span),
        };
        // Hexadecimal and binary literals may set the sign bit, as in Java: 0xFFFFFFFF is -1.
        let sets_sign = |ty: Ty| {
            let t = ty.int_ty().unwrap();
            !decimal && !negative && v < (1i128 << t.bits)
        };
        let want = want.map(|w| self.types.unboxed(w).unwrap_or(w));
        if let (IntSuffix::None, Some(want)) = (suffix, want) {
            if self.big_kind(want).is_some() {
                let ty = [Ty::INT, Ty::LONG, Ty::ULONG].into_iter().find(|t| t.int_ty().unwrap().fits(v));
                return match ty {
                    Some(ty) => Expr::constant(Const::Int(v), ty, span),
                    None => self.big_literal(negative, span),
                };
            }
            let like_java = want == Ty::LONG && sets_sign(Ty::INT);
            if want != Ty::CHAR && want.int_ty().is_some_and(|t| t.fits(v)) && !like_java {
                return Expr::constant(Const::Int(v), want, span);
            }
        }
        let t = natural.int_ty().unwrap();
        if !t.fits(v) && !sets_sign(natural) {
            let name = self.show(natural);
            let mut d = Diagnostic::error(span, format!("this number is too large for `{name}`"));
            if natural == Ty::INT && Ty::LONG.int_ty().unwrap().fits(v) {
                d = d.help("add `L` to make it a `long`");
            } else if !negative {
                d = d.help("add `UL` to make it a `ulong`");
            }
            self.report(d);
        }
        Expr::constant(Const::Int(t.wrap(v)), natural, span)
    }

    pub(crate) fn name(&mut self, name: Sym, span: Span) -> Expr {
        self.explain_name(name, span);
        if let Some((value, ty)) = self.local_constant(name) {
            return Expr::constant(value, ty, span);
        }
        match self.find_name(name, span) {
            Some(Named::Local(id)) => {
                let cx = self.cx();
                let ty = cx.locals[id.0 as usize].ty;
                if let Some(value) = cx.info[id.0 as usize].constant.clone() {
                    return Expr::constant(value, ty, span);
                }
                let is_early = std::mem::take(&mut cx.info[id.0 as usize].is_early);
                if cx.flow.live && (cx.flow.unset.contains(&id) || is_early) {
                    // Report it once per variable.
                    cx.flow.unset.remove(&id);
                    let mut d = Diagnostic::error(span, format!("`{name}` might not have a value yet"));
                    let class = self.types.class_of(ty).filter(|_| !is_early && self.types.elem(ty).is_none());
                    if let Some(c) = class {
                        let ast = self.class_template(c).ast.clone();
                        if ast.kind == ast::ClassKind::Class && !ast.mods.is_abstract && c != ClassId::STRING {
                            let shown = self.show(ty);
                            d = d.help(format!("an object has to be created: `{shown} {name} = new {shown}(...);`"));
                        }
                    }
                    if class.is_none() && !is_early {
                        let shown = self.show(ty);
                        let start = if ty == Ty::BOOL { "false" } else { "0" };
                        if ty.is_prim() {
                            d = d.help(format!("give it one at the start: `{shown} {name} = {start};`"));
                        }
                    }
                    self.report(d);
                }
                self.variable_value(id, span)
            }
            Some(Named::Alias(alias)) => {
                let place = alias.at(span);
                self.expr_part(&place, None)
            }
            Some(Named::Field(object, owner, i)) => match self.field_constant(owner, i) {
                Some(value) => {
                    let ty = self.class(owner).fields[i as usize].ty;
                    Expr::constant(value, ty, span)
                }
                None => self.field_of(object, owner, i, span, span),
            },
            Some(Named::Global(id)) => self.global(id, span),
            Some(Named::NoObject) => {
                self.no_object(name, span);
                Expr::error(span)
            }
            None => {
                self.unknown_name(name, span, "variable");
                Expr::error(span)
            }
        }
    }

    // ----- operators -----

    /// Takes the `int` out of an `Integer`. Other values stay as they are.
    pub(crate) fn unbox(&mut self, e: Expr) -> Expr {
        match self.types.unboxed(e.ty) {
            Some(prim) => {
                let span = e.span;
                Expr::new(ExprKind::Unwrap(Box::new(e)), prim, span)
            }
            None => e,
        }
    }

    fn unary(&mut self, op: AstUnOp, operand: &ast::Expr, want: Option<Ty>, span: Span) -> Expr {
        if let (AstUnOp::Neg, Ast::Int { value, suffix, decimal: true }) = (op, &operand.kind) {
            return self.int_literal(*value, *suffix, true, true, want, span);
        }
        if op == AstUnOp::AddrOf {
            return self.pointer_to(operand, span);
        }
        let value = self.expr(operand, want.filter(|w| w.is_numeric() || self.big_kind(*w).is_some()));
        if op == AstUnOp::Deref && !value.ty.is_error() {
            return self.pointee_of(value, span);
        }
        if self.types.class_of(value.ty).is_some() && value.ty != Ty::STRING {
            if let Some(result) = self.unary_operator(op, value.clone(), span) {
                return result;
            }
        }
        let value = self.unbox(value);
        let ty = value.ty.promoted();
        match op {
            _ if ty.is_error() => return Expr::error(span),
            AstUnOp::Neg if ty.is_numeric() => {
                if ty == Ty::ULONG || ty == Ty::UINT {
                    let t = self.show(ty);
                    self.report(
                        Diagnostic::error(span, format!("`{t}` has no negative numbers"))
                            .help("convert it first: `-(long) value`"),
                    );
                    return Expr::error(span);
                }
                let value = self.cast_number(value, ty);
                return self.make_unary(UnOp::Neg, value, span);
            }
            AstUnOp::Plus if ty.is_numeric() => return self.cast_number(value, ty),
            AstUnOp::BitNot if ty.is_integral() => {
                let value = self.cast_number(value, ty);
                return self.make_unary(UnOp::BitNot, value, span);
            }
            _ => {}
        }
        let t = self.show(value.ty);
        self.error(span, format!("`{}` does not work on `{t}`", op.text()));
        Expr::error(span)
    }

    /// Checks both operands. A plain number beside a `long` or an unsigned value takes its type,
    /// so that `x * 31` works whatever `x` is.
    fn operands(&mut self, op: BinOp, l: &ast::Expr, r: &ast::Expr, want: Option<Ty>) -> (Expr, Expr) {
        if op.is_shift() {
            // How far to shift says nothing about the number.
            return (self.expr(l, None), self.expr(r, None));
        }
        let is_literal = |e: &ast::Expr| {
            matches!(strip_parens(e).kind, Ast::Int { suffix: IntSuffix::None, .. })
        };
        // In `int rest = 10 - sum(a)`, the sum is an `int` as well, and `int i = input() - 1` reads one.
        let want = want.filter(|_| !op.is_comparison());
        let part = |e: &ast::Expr| want.filter(|_| takes_type(e));
        let adapts = |c: &Self, t: Ty| {
            let t = c.types.unboxed(t).unwrap_or(t);
            let is_big = c.big_kind(t).is_some();
            (t == Ty::LONG || t == Ty::UINT || t == Ty::ULONG || is_big).then_some(t)
        };
        if is_literal(l) && !is_literal(r) {
            let r = self.expr(r, part(r));
            let want = adapts(self, r.ty);
            return (self.expr(l, want), r);
        }
        let l = self.expr(l, part(l));
        let want = if is_literal(r) { adapts(self, l.ty) } else { part(r) };
        let r = self.expr(r, want);
        (l, r)
    }

    fn binary(&mut self, op: BinOp, l: &ast::Expr, r: &ast::Expr, want: Option<Ty>, span: Span) -> Expr {
        if op.is_comparison() && !self.files[self.env.file].is_java {
            if let Some(result) = self.compare_several(op, l, r, None, span) {
                return result;
            }
        }
        let is_input = |e: &ast::Expr| {
            matches!(&strip_parens(e).kind, Ast::Call { callee, .. }
                if matches!(&callee.kind, Ast::Name(n) if n.as_str() == "input"))
        };
        let inputs = [is_input(l), is_input(r)];
        let (l, r) = self.operands(op, l, r, want);
        for (read, other) in [(&l, r.ty), (&r, l.ty)].into_iter().zip(inputs).filter(|x| x.1).map(|x| x.0) {
            // `2 * input()`: the text beside a number was meant to be one.
            if read.ty == Ty::STRING && other.is_numeric() && op != BinOp::Add {
                let t = self.show(other);
                self.report(
                    Diagnostic::error(read.span, "`input()` gives text here, because nothing says what to read")
                        .help(format!("write `({t}) input()`")),
                );
                return Expr::error(span);
            }
        }
        self.binary_values(op, l, r, span)
    }

    /// The values in `any(a, b)` or `all(a, b)`, if that is not the call of a function.
    fn several<'e>(&mut self, e: &'e ast::Expr) -> Option<(bool, &'e [ast::Arg])> {
        let Ast::Call { callee, args, .. } = &strip_parens(e).kind else { return None };
        let Ast::Name(name) = strip_parens(callee).kind else { return None };
        let is_any = match name.as_str() {
            "any" => true,
            "all" => false,
            _ => return None,
        };
        let is_test = args.last().is_some_and(|a| super::call::is_deferred(&a.value));
        if is_test || args.iter().any(|a| a.name.is_some()) || self.find_local(name).is_some() {
            return None;
        }
        if !self.find_callable(name, callee.span).found.is_empty() {
            return None;
        }
        // `any(list, test) == true`
        if args.len() == 2 && self.quietly(|c| c.expr(e, None)).is_some_and(|e| !e.ty.is_error()) {
            return None;
        }
        if self.is_asked(callee.span) {
            let which = if is_any { "at least one of the values passes" } else { "all of the values pass" };
            let doc = format!("Whether {which} the comparison: `{name}(a, b) > 0`.");
            self.explain(callee.span, format!("{name}(... values)"), None, doc);
        }
        Some((is_any, args))
    }

    /// `all(a, b) > 0` is `a > 0 && b > 0`, and `x == any(a, b)` is `x == a || x == b`.
    fn compare_several(
        &mut self,
        op: BinOp,
        l: &ast::Expr,
        r: &ast::Expr,
        limit: Option<&ast::Expr>,
        span: Span,
    ) -> Option<Expr> {
        let left = self.several(l);
        let right = self.several(r);
        let ((is_any, args), other, is_left) = match (left, right) {
            (None, None) => return None,
            (Some(_), Some(_)) => {
                self.error(span, "only one side of a comparison can be `any(...)` or `all(...)`");
                return Some(Expr::error(span));
            }
            (Some(several), None) => (several, r, true),
            (None, Some(several)) => (several, l, false),
        };
        let word = if is_any { "any" } else { "all" };
        let place = if is_left { l.span } else { r.span };
        if args.len() < 2 {
            let d = Diagnostic::error(place, format!("`{word}(...)` compares at least two values"));
            self.report(d.help(format!("for the items of a list, write `list.{word}(x -> x {} ...)`", op.text())));
            return Some(Expr::error(span));
        }
        if is_any && !is_left && op == BinOp::Ne {
            // With `||`, this would be true for nearly everything.
            let d = Diagnostic::error(span, "this is true as soon as one of the values is different");
            self.report(d.help("write `x != all(a, b)` if it should be none of them"));
            return Some(Expr::error(span));
        }
        let mut stmts = Vec::new();
        let result = self.scoped(|c| {
            // From left to right, as always.
            let mut first = args[0].value.clone();
            if is_left && !is_literal(other) {
                first = c.put_aside(&first, "hidden first", &mut stmts)?;
            }
            let other = c.put_aside(other, "hidden other", &mut stmts)?;
            let limit = match limit {
                Some(e) => Some(c.put_aside(e, "hidden limit", &mut stmts)?),
                None => None,
            };
            let mut result: Option<Expr> = None;
            for (i, arg) in args.iter().enumerate() {
                let value = if i == 0 { &first } else { &arg.value };
                let (l, r) = if is_left { (value, &other) } else { (&other, value) };
                let compare = |c: &mut Self| match &limit {
                    Some(limit) => c.is_near(op, l, r, limit, value.span),
                    None => c.binary(op, l, r, None, value.span),
                };
                let test = if i == 0 { compare(c) } else { c.maybe_run(compare) };
                if test.ty.is_error() {
                    return None;
                }
                result = Some(match result {
                    None => test,
                    Some(before) => {
                        let (before, test) = (Box::new(before), Box::new(test));
                        let kind = if is_any { ExprKind::Or(before, test) } else { ExprKind::And(before, test) };
                        Expr::new(kind, Ty::BOOL, span)
                    }
                });
            }
            result
        });
        Some(match result {
            Some(result) => super::call::after(stmts, result),
            None => Expr::error(span),
        })
    }

    /// Works something out before the rest, and gives it a hidden name. A literal stays, as its
    /// type depends on what is next to it.
    fn put_aside(&mut self, e: &ast::Expr, name: &str, stmts: &mut Vec<Stmt>) -> Option<ast::Expr> {
        if is_literal(e) {
            return Some(e.clone());
        }
        let value = self.expr(e, None);
        if value.ty == Ty::VOID {
            self.no_value(e.span, "this gives no value to compare".to_string());
        }
        if value.ty.is_error() || value.ty == Ty::VOID {
            return None;
        }
        let value = self.once_into(value, stmts);
        self.name_value(name, value);
        Some(ast::Expr { kind: Ast::Name(Sym::new(name)), span: e.span })
    }

    /// `a == b within 0.1`
    fn within(&mut self, test: &ast::Expr, limit: &ast::Expr, span: Span) -> Expr {
        let Ast::Binary(op, l, r) = &test.kind else { unreachable!("the parser only allows a comparison") };
        if let Some(result) = self.compare_several(*op, l, r, Some(limit), span) {
            return result;
        }
        self.scoped(|c| c.is_near(*op, l, r, limit, span))
    }

    fn is_near(&mut self, op: BinOp, l: &ast::Expr, r: &ast::Expr, limit: &ast::Expr, span: Span) -> Expr {
        let mut stmts = Vec::new();
        let mut names = Vec::new();
        for (e, name) in [(l, "hidden left"), (r, "hidden right"), (limit, "hidden distance")] {
            if is_literal(e) && !matches!(strip_parens(e).kind, Ast::Str(_) | Ast::Null) {
                names.push(e.clone());
                continue;
            }
            let value = self.expr(e, None);
            if value.ty.is_error() {
                return value;
            }
            let ty = self.types.unboxed(value.ty).unwrap_or(value.ty);
            if !ty.is_numeric() && self.big_kind(ty).is_none() {
                let shown = self.show(value.ty);
                self.error(e.span, format!("`within` compares numbers, and this is a `{shown}`"));
                return Expr::error(span);
            }
            // The difference of two `int`s may not fit in one.
            let mut value = self.unbox(value);
            if ty.is_numeric() && !ty.is_floating() && ty.promoted() == Ty::INT {
                value = self.cast_number(value, Ty::LONG);
            }
            let value = self.once_into(value, &mut stmts);
            self.name_value(name, value);
            names.push(ast::Expr { kind: Ast::Name(Sym::new(name)), span: e.span });
        }
        let [l, r, limit] = &names[..] else { unreachable!("there are three") };
        let before = self.diags.len();
        let is_more = self.binary(BinOp::Gt, l, r, None, span);
        if is_more.ty.is_error() {
            return is_more;
        }
        let there = self.binary(BinOp::Sub, l, r, None, span);
        if there.ty.is_floating() {
            // Without `||`, the C compiler can test several at once. Two infinite numbers are the
            // same, and have no distance.
            let distance = self.once_into(there, &mut stmts);
            self.name_value("hidden difference", distance);
            let distance = ast::Expr { kind: Ast::Name(Sym::new("hidden difference")), span };
            let found = self.global_functions(Sym::new("abs"));
            let args = [ast::Arg { name: None, value: distance }];
            let name = Sym::new("abs");
            let call = super::call::Call { name, at: span, explicit: &[], args: &args, want: None, span };
            let distance = self.call_method(&found, None, None, call);
            let limit = self.expr(limit, Some(distance.ty));
            let is_near = self.binary_values(BinOp::Le, distance, limit, span);
            let is_same = self.binary(BinOp::Eq, l, r, None, span);
            let either = self.make_binary(BinOp::BitOr, is_near, is_same, Ty::BOOL, span);
            let result = if op == BinOp::Ne { self.make_unary(UnOp::Not, either, span) } else { either };
            return super::call::after(stmts, result);
        }
        let back = self.binary(BinOp::Sub, r, l, None, span);
        let ty = there.ty;
        let distance = Expr::new(ExprKind::Cond(Box::new(is_more), Box::new(there), Box::new(back)), ty, span);
        let mut code = Vec::new();
        let distance = self.once_into(distance, &mut code);
        self.name_value("hidden difference", distance);
        let distance = ast::Expr { kind: Ast::Name(Sym::new("hidden difference")), span };
        let zero = ast::Expr { kind: Ast::Int { value: 0, suffix: crate::lexer::IntSuffix::None, decimal: true }, span };
        // It is negative if it does not fit in a `long`.
        let fits = self.binary(BinOp::Ge, &distance, &zero, None, span);
        let is_near = self.binary(BinOp::Le, &distance, limit, None, limit.span);
        // Two infinite numbers are the same, and have no distance.
        let is_same = self.binary(BinOp::Eq, l, r, None, span);
        if self.diags.len() > before && [&fits, &is_near, &is_same].iter().any(|e| e.ty.is_error()) {
            return Expr::error(span);
        }
        let both = Expr::new(ExprKind::And(Box::new(fits), Box::new(is_near)), Ty::BOOL, span);
        let near = super::call::after(code, both);
        let result = Expr::new(ExprKind::Or(Box::new(is_same), Box::new(near)), Ty::BOOL, span);
        let result = if op == BinOp::Ne { self.make_unary(UnOp::Not, result, span) } else { result };
        super::call::after(stmts, result)
    }

    pub(crate) fn binary_values(&mut self, op: BinOp, l: Expr, r: Expr, span: Span) -> Expr {
        for side in [&l, &r] {
            if side.ty == Ty::VOID {
                self.no_value(side.span, format!("this gives no value, which `{}` needs", op.text()));
                return Expr::error(span);
            }
        }
        if l.ty.is_error() || r.ty.is_error() {
            return Expr::error(span);
        }
        let is_text = |c: &Self, ty: Ty| ty == Ty::STRING || c.may_be_string(ty);
        if op == BinOp::Add && (is_text(self, l.ty) || is_text(self, r.ty)) {
            return self.concat(l, r, span);
        }
        if let Some(result) = self.text_equality(op, &l, &r, span) {
            return result;
        }
        if let Some(result) = self.pointer_binary(op, &l, &r, span) {
            return result;
        }
        let is_equality = matches!(op, BinOp::Eq | BinOp::Ne);
        let is_nullable = |c: &Self, t: Ty| c.types.unboxed(t).is_some_and(|t| c.types.is_struct(t));
        let (l, r) = match is_equality {
            false if is_nullable(self, l.ty) || is_nullable(self, r.ty) => (self.unbox(l), self.unbox(r)),
            _ => (l, r),
        };
        let is_object = |c: &Self, t: Ty| c.types.class_of(t).is_some() && t != Ty::STRING;
        if (is_object(self, l.ty) || is_object(self, r.ty)) && l.ty != Ty::NULL && r.ty != Ty::NULL {
            if let Some(result) = self.binary_operator(op, &l, &r, span) {
                return result;
            }
        }
        if is_equality {
            if let Some(same) = self.nullable_equality(&l, &r, span) {
                return if op == BinOp::Ne { self.make_unary(UnOp::Not, same, span) } else { same };
            }
            if let Some(result) = self.reference_equality(op, &l, &r, span) {
                return result;
            }
        }
        let (lt, rt) = (l.ty, r.ty);
        let (l, r) = (self.unbox(l), self.unbox(r));
        if let Some(ty) = arithmetic_type(l.ty, r.ty, op) {
            let is_bits = matches!(op, BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor) || op.is_shift();
            if !(is_bits && ty.is_floating()) {
                // A shift count keeps its own type.
                let count = if op.is_shift() { r.ty.promoted() } else { ty };
                let (l, r) = (self.cast_number(l, ty), self.cast_number(r, count));
                let result = if op.is_comparison() { Ty::BOOL } else { ty };
                return self.make_binary(op, l, r, result, span);
            }
        }
        let on_bool = matches!(op, BinOp::Eq | BinOp::Ne | BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor);
        if l.ty == Ty::BOOL && r.ty == Ty::BOOL && on_bool {
            return self.make_binary(op, l, r, Ty::BOOL, span);
        }
        self.operator_mismatch(op, lt, rt, span);
        Expr::error(span)
    }

    /// `==` between values that can be `null`. Strings and boxed numbers are equal if their
    /// contents are; other objects are equal only to themselves.
    fn reference_equality(&mut self, op: BinOp, l: &Expr, r: &Expr, span: Span) -> Option<Expr> {
        let (lt, rt) = (l.ty, r.ty);
        for (value, other) in [(l, r), (r, l)] {
            // With `T` as `int`, a check for `null` in generic code is simply never true.
            if self.types.is_value(value.ty) && other.ty == Ty::NULL && self.in_generic_code() {
                let result = Expr::constant(Const::Bool(op == BinOp::Ne), Ty::BOOL, span);
                let run = Stmt { kind: StmtKind::Expr(value.clone()), span };
                return Some(Expr::new(ExprKind::Block(vec![run], Box::new(result)), Ty::BOOL, span));
            }
        }
        if !self.types.is_nullable(lt) || !self.types.is_nullable(rt) {
            return None;
        }
        let boxed = self.types.unboxed(lt).is_some() || self.types.unboxed(rt).is_some();
        let ty = if lt == rt || rt == Ty::NULL {
            lt
        } else if lt == Ty::NULL {
            rt
        } else if boxed {
            return None;
        } else if self.converts(lt, rt) {
            rt
        } else if self.converts(rt, lt) {
            lt
        } else {
            let (a, b) = (self.class_for(lt)?, self.class_for(rt)?);
            if !self.may_be(a, b) && !self.in_generic_code() {
                let (a, b) = (self.show(lt), self.show(rt));
                self.error(span, format!("a `{a}` and a `{b}` can never be the same object"));
                return Some(Expr::error(span));
            }
            Ty::OBJECT
        };
        let (l, r) = (self.coerce(l.clone(), ty), self.coerce(r.clone(), ty));
        Some(self.make_binary(op, l, r, Ty::BOOL, span))
    }

    fn operator_mismatch(&mut self, op: BinOp, lt: Ty, rt: Ty, span: Span) {
        let (l, r) = (self.show(lt), self.show(rt));
        let msg = if lt == rt {
            format!("`{}` does not work on `{l}`", op.text())
        } else {
            format!("`{}` does not work on `{l}` and `{r}`", op.text())
        };
        let mut d = Diagnostic::error(span, msg);
        let unsigned = lt == Ty::ULONG || rt == Ty::ULONG;
        let is_text = |c: &Self, t: Ty| t == Ty::STRING || c.may_be_string(t);
        let is_class = |c: &Self, t: Ty| c.types.class_of(t).is_some() && !is_text(c, t);
        if lt.is_integral() && rt.is_integral() && unsigned {
            d = d.help("one side can be negative and the other cannot; cast one of them");
        } else if is_text(self, lt) && is_text(self, rt) && op.is_comparison() {
            d = d.help(format!("write `a.compareTo(b) {} 0`", op.text()));
        } else if op == BinOp::Mul && (is_text(self, lt) && rt.is_integral() || lt.is_integral() && is_text(self, rt)) {
            d = d.help("to repeat a text, write `text.repeat(count)`");
        } else if let (true, Some(big)) = (lt.is_floating() || rt.is_floating(), self.big_kind(lt).or(self.big_kind(rt))) {
            let name = if big == Big::Int { "bigint" } else { "decimal" };
            d = d.help(format!("a `double` is not exact, so cast one side: `({name}) x` or `(double) x`"));
        } else if matches!(op, BinOp::BitAnd | BinOp::BitOr) && (lt == Ty::BOOL) != (rt == Ty::BOOL) {
            // `x & 1 == 0` groups as `x & (1 == 0)`, as in Java and C.
            d = d.help(format!("comparisons bind tighter than `{}`; add parentheses", op.text()));
        } else if let Some(c) = self.types.class_of(lt).filter(|_| is_class(self, lt) && !op.is_comparison()) {
            let kind = match self.class(c).kind.text() {
                "interface" => "an interface",
                "class" => "a class",
                "enum" => "an enum",
                "record" => "a record",
                _ => "a struct",
            };
            let is_library = self.class_template(c).env.file == STD;
            d = d.help(match op {
                BinOp::Add if is_library => "to put all items of one list into another, write `a.addAll(b)`".into(),
                _ => format!("{kind} can define it: `{l} operator{}({r} other) {{ ... }}`", op.text()),
            });
        } else if [lt, rt].contains(&Ty::CHAR) && (is_text(self, lt) || is_text(self, rt)) {
            d = d.help("a single character stands in single quotes: 'a'");
        } else if (lt == Ty::NULL && self.types.is_value(rt)) || (rt == Ty::NULL && self.types.is_value(lt)) {
            d = d.help(format!("`{}` is never `null`", if lt == Ty::NULL { &r } else { &l }));
        }
        self.report(d);
    }

    /// Joins text. `a + b + c` becomes one operation instead of two.
    fn concat(&mut self, l: Expr, r: Expr, span: Span) -> Expr {
        let (l, r) = (self.text_part(l), self.text_part(r));
        if l.ty.is_error() || r.ty.is_error() {
            return Expr::error(span);
        }
        let mut parts = Vec::new();
        // Only a chain that already joins text can be extended; `1 + 2 + "a"` adds first.
        for side in [l, r] {
            match side.kind {
                ExprKind::Concat(inner) => parts.extend(inner),
                _ => parts.push(side),
            }
        }
        // Join neighbouring constants now.
        let mut joined: Vec<Expr> = Vec::new();
        for p in parts {
            if let (Some(prev), Some(text)) = (joined.last_mut(), constant_text(&p)) {
                if let Some(before) = constant_text(prev) {
                    let both = prev.span.to(p.span);
                    *prev = Expr::constant(Const::Str(Rc::from(before + &text)), Ty::STRING, both);
                    continue;
                }
            }
            joined.push(p);
        }
        if joined.len() == 1 && joined[0].ty == Ty::STRING && joined[0].as_const().is_some() {
            return Expr { span, ..joined.pop().unwrap() };
        }
        Expr::new(ExprKind::Concat(joined), Ty::STRING, span)
    }

    fn ternary(
        &mut self,
        c: &ast::Expr,
        a: &ast::Expr,
        b: &ast::Expr,
        want: Option<Ty>,
        span: Span,
    ) -> Expr {
        let (c, bindings) = self.condition(c);
        let before = self.cx().flow.clone();
        let a = self.scoped(|s| {
            s.bind(&bindings.if_true);
            s.expr_like(a, want, |s| {
                let ty = s.quietly(|s| {
                    s.bind(&bindings.if_false);
                    s.expr(b, None).ty
                });
                ty.filter(|_| !s.is_guess)
            })
        });
        let after_then = std::mem::replace(&mut self.cx().flow, before);
        let b = self.scoped(|s| {
            s.bind(&bindings.if_false);
            s.expr_like(b, want, |_| Some(a.ty))
        });
        let after_else = std::mem::take(&mut self.cx().flow);
        self.cx().flow = after_then.join(after_else);
        if a.ty.is_error() || b.ty.is_error() || c.ty.is_error() {
            return Expr::error(span);
        }
        let Some(ty) = self.common_type(&a, &b, want) else {
            let (x, y) = (self.show(a.ty), self.show(b.ty));
            self.error(span, format!("the two results have different types: `{x}` and `{y}`"));
            return Expr::error(span);
        };
        let (a, b) = (self.coerce(a, ty), self.coerce(b, ty));
        if let (Some(Const::Bool(c)), Some(_), Some(_)) = (c.as_const(), a.as_const(), b.as_const()) {
            return Expr { span, ..if *c { a } else { b } };
        }
        Expr::new(ExprKind::Cond(Box::new(c), Box::new(a), Box::new(b)), ty, span)
    }

    /// `a ?? b`: `a`, or `b` if that is `null`.
    fn or_else(&mut self, a: &ast::Expr, b: &ast::Expr, want: Option<Ty>, span: Span) -> Expr {
        let a = self.expr(a, want.filter(|w| self.types.is_nullable(*w)));
        if a.ty.is_error() {
            self.expr(b, want);
            return Expr::error(span);
        }
        if !self.types.is_nullable(a.ty) {
            let shown = self.show(a.ty);
            let mut d = Diagnostic::error(a.span, format!("`{shown}` is never `null`, so nothing after `??` is ever used"));
            if a.ty == Ty::VOID {
                d = Diagnostic::error(a.span, "this gives no value");
            }
            self.report(d);
            self.expr(b, want);
            return Expr::error(span);
        }
        let mut stmts = Vec::new();
        let a = self.once_into(a, &mut stmts);
        let inner = self.types.unboxed(a.ty).unwrap_or(a.ty);
        let b = self.maybe_run(|s| s.expr_like(b, want, |_| Some(inner)));
        if b.ty.is_error() {
            return Expr::error(span);
        }
        let null = Expr::constant(Const::Null, a.ty, span);
        let is_null = self.make_binary(BinOp::Eq, a.clone(), null, Ty::BOOL, span);
        let there = if a.ty == b.ty { a } else { self.unbox(a) };
        let Some(ty) = self.common_type(&there, &b, want) else {
            let (x, y) = (self.show(there.ty), self.show(b.ty));
            self.error(span, format!("the two results have different types: `{x}` and `{y}`"));
            return Expr::error(span);
        };
        // If both can be `null`, so can the result, even if one of them is another kind of number.
        let ty = if self.types.unboxed(b.ty).is_some() { self.types.boxed_if_prim(ty) } else { ty };
        // Then only one of the two is wrong.
        if let Some(want) = want.filter(|w| !ty.is_prim() && self.can_coerce(&there, *w) && !self.can_coerce(&b, *w)) {
            return self.coerce(b, want);
        }
        let (there, b) = (self.coerce(there, ty), self.coerce(b, ty));
        let result = Expr::new(ExprKind::Cond(Box::new(is_null), Box::new(b), Box::new(there)), ty, span);
        super::call::after(stmts, result)
    }

    /// `a ??= b`: sets `a` to `b` if it is `null`. The result is what `a` is then.
    fn or_assign(&mut self, target: &ast::Expr, value: &ast::Expr, span: Span) -> Expr {
        let mut stmts = Vec::new();
        let (place, before, ty) = match self.place(target, true) {
            Place::At(place) => {
                let place = self.once_place(place, &mut stmts);
                (Place::At(place.clone()), place.clone(), place.ty)
            }
            Place::Operator { object, index, ty } => {
                let (object, index) = self.once_element(object, index, &mut stmts);
                let value = self.get_element(object.clone(), index.clone(), span);
                let value = self.once_into(value, &mut stmts);
                (Place::Operator { object, index, ty }, value, ty)
            }
            Place::Error => {
                self.expr(value, None);
                return Expr::error(span);
            }
        };
        if !before.ty.is_error() && !self.types.is_nullable(before.ty) {
            let shown = self.show(before.ty);
            self.error(target.span, format!("`{shown}` is never `null`, so `??=` never sets it"));
        }
        let value = self.maybe_run(|c| c.expr(value, Some(ty)));
        if value.ty.is_error() || before.ty.is_error() || !self.types.is_nullable(before.ty) {
            return Expr::error(span);
        }
        let null = Expr::constant(Const::Null, before.ty, span);
        let is_null = self.make_binary(BinOp::Eq, before.clone(), null, Ty::BOOL, span);
        let value = self.coerce(value, ty);
        let set = match place {
            Place::At(place) => Expr::new(ExprKind::Assign(Box::new(place), Box::new(value)), ty, span),
            Place::Operator { object, index, .. } => {
                let mut code = Vec::new();
                let value = self.once_into(value, &mut code);
                let set = self.set_element(object, index, value.clone(), span);
                code.push(Stmt { kind: StmtKind::Expr(set), span });
                Expr::new(ExprKind::Block(code, Box::new(value)), ty, span)
            }
            Place::Error => unreachable!("it was handled above"),
        };
        let there = self.coerce(before, ty);
        let result = Expr::new(ExprKind::Cond(Box::new(is_null), Box::new(set), Box::new(there)), ty, span);
        super::call::after(stmts, result)
    }

    /// `a?.b.c()`: `null` if `a` is, or else `a.b.c()`.
    fn if_present(&mut self, a: &ast::Expr, rest: &ast::Expr, span: Span) -> Expr {
        let a = self.expr(a, None);
        if a.ty.is_error() {
            return a;
        }
        if !self.types.is_nullable(a.ty) {
            let shown = self.show(a.ty);
            let d = Diagnostic::error(a.span, format!("`{shown}` is never `null`"));
            self.report(d.help("write `.` instead of `?.`"));
            return Expr::error(span);
        }
        let mut stmts = Vec::new();
        // A struct stays where it is, so that its methods can change it.
        let is_struct = self.types.unboxed(a.ty).is_some_and(|t| self.types.is_struct(t));
        let a = match is_struct && a.is_place(&self.types) {
            true => self.once_place(a, &mut stmts),
            false => self.once_into(a, &mut stmts),
        };
        let null = Expr::constant(Const::Null, a.ty, span);
        let is_null = self.make_binary(BinOp::Eq, a.clone(), null, Ty::BOOL, span);
        let a = if is_struct { a } else { self.unbox(a) };
        let value = self.maybe_run(|c| c.expr_on(a, rest, None));
        if value.ty.is_error() {
            return Expr::error(span);
        }
        let result = if value.ty == Ty::VOID {
            let run = Stmt { kind: StmtKind::Expr(value), span };
            let test = Stmt { kind: StmtKind::If(is_null, Vec::new(), vec![run]), span };
            let yes = Expr::constant(Const::Bool(true), Ty::BOOL, span);
            Expr::new(ExprKind::Block(vec![test], Box::new(yes)), Ty::VOID, span)
        } else {
            let ty = self.types.nullable(value.ty);
            let none = Expr::constant(Const::Null, ty, span);
            let value = self.coerce(value, ty);
            Expr::new(ExprKind::Cond(Box::new(is_null), Box::new(none), Box::new(value)), ty, span)
        };
        super::call::after(stmts, result)
    }

    /// Checks the `.b.c()` that the parser took from behind `a`.
    fn expr_on(&mut self, a: Expr, rest: &ast::Expr, want: Option<Ty>) -> Expr {
        self.scoped(|c| {
            c.name_value(ast::HIDDEN, a);
            c.expr(rest, want)
        })
    }

    /// Gives a hidden name to a place or a value that is worked out already.
    pub(crate) fn name_value(&mut self, name: &str, place: Expr) {
        let name = Sym::new(name);
        let id = self.new_local(name, place.ty, false, place.span);
        self.cx().info[id.0 as usize].place = Some(place);
        self.cx().scopes.last_mut().unwrap().push((name, id));
    }

    /// `changed(a = b)`: assigns, and tells if `a` is something else than before.
    pub(crate) fn changed(&mut self, args: &[ast::Arg], span: Span) -> Expr {
        let at = |kind, span| ast::Expr { kind, span };
        let hidden = |name: &str, span| Box::new(at(Ast::Name(Sym::new(name)), span));
        let whole = match args {
            // The parser takes the `a = b` for an argument with a name.
            [ast::Arg { name: Some((name, name_span)), value }] => {
                let target = Box::new(at(Ast::Name(*name), *name_span));
                at(Ast::Assign { target, op: None, value: Box::new(value.clone()) }, name_span.to(value.span))
            }
            [ast::Arg { name: None, value }] => strip_parens(value).clone(),
            _ => at(Ast::Null, span),
        };
        let (target, value) = match whole.kind {
            Ast::Assign { target, op, value } => {
                (target, Ast::Assign { target: hidden("hidden place", span), op, value })
            }
            Ast::OrAssign(target, value) => (target, Ast::OrAssign(hidden("hidden place", span), value)),
            Ast::Become(target, rest) => (target, Ast::Become(hidden("hidden place", span), rest)),
            // Nothing changes if there is no `a` in `changed(a?.b = c)`.
            Ast::IfPresent(a, rest) => {
                let args = vec![ast::Arg { name: None, value: *rest }];
                let callee = hidden("changed", span);
                let call = at(Ast::Call { callee, type_args: Vec::new(), args }, whole.span);
                let there = at(Ast::IfPresent(a, Box::new(call)), whole.span);
                return self.expr(&at(Ast::OrElse(Box::new(there), Box::new(at(Ast::Bool(false), span))), span), None);
            }
            _ => {
                self.check_anyway(args);
                let d = Diagnostic::error(span, "`changed` needs an assignment");
                self.report(d.help("write `if (changed(best .= max(x)))` or `if (changed(name = input()))`"));
                return Expr::error(span);
            }
        };
        let mut stmts = Vec::new();
        self.scoped(|c| {
            let (before, target) = match c.place(&target, true) {
                Place::At(place) => {
                    let place = c.once_place(place, &mut stmts);
                    c.name_value("hidden place", place.clone());
                    (place, None)
                }
                Place::Operator { object, index, .. } => {
                    let (object, index) = c.once_element(object, index, &mut stmts);
                    c.name_value("hidden object", object.clone());
                    let mut names = Vec::new();
                    for (i, part) in index.iter().enumerate() {
                        let name = format!("hidden index {i}");
                        c.name_value(&name, part.clone());
                        names.push(*hidden(&name, span));
                    }
                    let element = Ast::Index(hidden("hidden object", span), names);
                    (c.get_element(object, index, span), Some(Box::new(at(element, target.span))))
                }
                Place::Error => return Expr::error(span),
            };
            let before = c.once_into(before, &mut stmts);
            let value = match (value, target) {
                (value, None) => value,
                (Ast::Assign { op, value, .. }, Some(target)) => Ast::Assign { target, op, value },
                (Ast::OrAssign(_, value), Some(target)) => Ast::OrAssign(target, value),
                (Ast::Become(_, rest), Some(target)) => Ast::Become(target, rest),
                _ => unreachable!("these are all assignments"),
            };
            let after = c.expr(&at(value, whole.span), None);
            if before.ty.is_error() || after.ty.is_error() {
                return Expr::error(span);
            }
            let after = c.once_into(after, &mut stmts);
            let ty = before.ty;
            c.name_value("hidden before", before);
            c.name_value("hidden after", after);
            let (before, after) = (hidden("hidden before", span), hidden("hidden after", span));
            // Lists and other objects are compared by what is in them.
            let is_object = matches!(c.types.kind(ty), TyKind::Class(_) | TyKind::Array(_)) && ty != Ty::STRING;
            let is_same = if is_object {
                let found = c.global_functions(Sym::new("equal"));
                let args = [before, after].map(|value| ast::Arg { name: None, value: *value });
                let name = Sym::new("equal");
                let call = super::call::Call { name, at: span, explicit: &[], args: &args, want: None, span };
                c.call_method(&found, None, None, call)
            } else {
                let mut same = at(Ast::Binary(BinOp::Eq, before.clone(), after.clone()), span);
                if ty.is_floating() {
                    // `double.nan` does not equal itself, but it is still the same value.
                    let is_nan = |x: &Box<ast::Expr>| Box::new(at(Ast::Binary(BinOp::Ne, x.clone(), x.clone()), span));
                    let both = at(Ast::And(is_nan(&before), is_nan(&after)), span);
                    same = at(Ast::Or(Box::new(same), Box::new(both)), span);
                }
                c.expr(&same, None)
            };
            let differs = c.make_unary(UnOp::Not, is_same, span);
            super::call::after(std::mem::take(&mut stmts), differs)
        })
    }

    /// `a .= trim()`: `a = a.trim()`, where the parts of `a` are worked out only once.
    fn become_result(&mut self, target: &ast::Expr, rest: &ast::Expr, span: Span) -> Expr {
        let mut stmts = Vec::new();
        let (place, before, ty) = match self.place(target, true) {
            Place::At(place) => {
                let place = self.once_place(place, &mut stmts);
                (Place::At(place.clone()), place.clone(), place.ty)
            }
            Place::Operator { object, index, ty } => {
                let (object, index) = self.once_element(object, index, &mut stmts);
                let value = self.get_element(object.clone(), index.clone(), span);
                (Place::Operator { object, index, ty }, self.once_into(value, &mut stmts), ty)
            }
            Place::Error => return Expr::error(span),
        };
        if before.ty.is_error() {
            return Expr::error(span);
        }
        let value = self.expr_on(before, rest, Some(ty));
        if value.ty == Ty::VOID {
            let d = Diagnostic::error(rest.span, "this gives no value that could be assigned");
            self.report(d.help("write `.` instead of `.=` if it changes the object itself"));
            return Expr::error(span);
        }
        if value.ty.is_error() {
            return Expr::error(span);
        }
        let value = self.coerce(value, ty);
        let result = match place {
            Place::At(place) => Expr::new(ExprKind::Assign(Box::new(place), Box::new(value)), ty, span),
            Place::Operator { object, index, .. } => {
                let value = self.once_into(value, &mut stmts);
                let set = self.set_element(object, index, value.clone(), span);
                stmts.push(Stmt { kind: StmtKind::Expr(set), span });
                value
            }
            Place::Error => unreachable!("it was handled above"),
        };
        super::call::after(stmts, result)
    }

    /// Checks something that may not run, so that a variable that it sets might still have no value.
    fn maybe_run(&mut self, f: impl FnOnce(&mut Self) -> Expr) -> Expr {
        let before = self.cx().flow.clone();
        let value = self.scoped(f);
        let after = std::mem::replace(&mut self.cx().flow, before.clone());
        self.cx().flow = before.join(after);
        value
    }

    /// The type that both values can take, as for the two results of `? :`.
    pub(crate) fn common_type(&mut self, a: &Expr, b: &Expr, want: Option<Ty>) -> Option<Ty> {
        if a.ty == b.ty {
            return Some(a.ty);
        }
        if a.ty == Ty::VOID || b.ty == Ty::VOID {
            return None;
        }
        // `int? x = isKnown ? age : 0;` stays `null` if `age` is.
        if let Some(want) = want.filter(|w| self.types.unboxed(*w).is_some() && !self.files[self.env.file].is_java) {
            let may_be_null = [a, b].iter().any(|e| self.types.is_nullable(e.ty));
            if may_be_null && self.can_coerce(a, want) && self.can_coerce(b, want) {
                return Some(want);
            }
        }
        // As in Java, an `Integer` beside an `int` is unboxed.
        let prim = |c: &Self, t: Ty| c.types.unboxed(t).unwrap_or(t);
        let (x, y) = (prim(self, a.ty), prim(self, b.ty));
        if x.is_numeric() && y.is_numeric() {
            // `flag ? 'a' : 98` is a `char`, because the constant fits in one.
            for (t, other) in [(x, b), (y, a)] {
                let is_small = t.promoted() == Ty::INT && other.ty == Ty::INT;
                if is_small && other.as_const().is_some() && self.can_coerce(other, t) {
                    return Some(t);
                }
            }
            let is_small = |t: Ty| t != Ty::CHAR && t.promoted() != t;
            return match (is_small(x) && is_small(y), x.widens_to(y), y.widens_to(x)) {
                _ if x == y => Some(x),
                (true, true, _) => Some(y),
                (true, _, true) => Some(x),
                _ => arithmetic_type(x, y, BinOp::Add),
            };
        }
        if x == Ty::BOOL && y == Ty::BOOL {
            return Some(Ty::BOOL);
        }
        if x == y && self.types.fixed(x).is_some() {
            return Some(x);
        }
        if x == y && self.types.is_struct(x) {
            let nullable = want.filter(|w| self.types.unboxed(*w) == Some(x));
            return Some(nullable.unwrap_or(x));
        }
        // Where an object is expected, both only have to fit there.
        if let Some(want) = want.filter(|w| self.types.is_nullable(*w)) {
            if self.can_coerce(a, want) && self.can_coerce(b, want) {
                return Some(want);
            }
        }
        for (from, to) in [(a, b.ty), (b, a.ty)] {
            if !self.implicit_constructors(to).is_empty() && self.can_coerce(from, to) {
                return Some(to);
            }
        }
        let (a, b) = (self.types.boxed_if_prim(a.ty), self.types.boxed_if_prim(b.ty));
        self.common_supertype(a, b)
    }

    // ----- casts -----

    fn cast(&mut self, ty: &TypeExpr, operand: &ast::Expr, span: Span) -> Expr {
        // `(T[]) new Object[n]` is how Java makes an array of a type parameter. Here such an
        // array has the right type from the start.
        if let (TypeExprKind::Array(elem), Ast::NewArray { elem: made, dims, extra_dims }) =
            (&ty.kind, &strip_parens(operand).kind)
        {
            let elem = self.resolve_value_type(elem);
            let made = self.array_elem(made, 1, None);
            if self.types.is_ref(made) && !elem.is_error() {
                let mut base = elem;
                for _ in 1..dims.len() + extra_dims {
                    base = self.types.elem(base).unwrap_or(base);
                }
                return self.new_array(base, dims, *extra_dims, span);
            }
        }
        let to = self.resolve_type(ty);
        // The digits of an address are taken as they are: `(Uart*) 0xFE20_0000`.
        let is_number = matches!(strip_parens(operand).kind, Ast::Int { .. });
        let want = if is_number && self.types.is_ptr(to) { Ty::ULONG } else { to };
        // `(byte) switch (x) { ... }` casts the number that comes out.
        let is_standalone = to.is_numeric() && matches!(strip_parens(operand).kind, Ast::Switch(_));
        let value = self.expr(operand, if is_standalone { None } else { Some(want) });
        if value.ty.is_error() || to.is_error() {
            return Expr::error(span);
        }
        Expr { span, ..self.cast_value(value, to, span) }
    }

    /// `(int) (Object) x` is `x` if that is an `int`, as it can be in generic code. No object is needed
    /// on the way.
    fn unwrapped(&mut self, value: Expr, to: Ty) -> Result<Expr, Expr> {
        let ExprKind::Upcast(object) = &value.kind else { return Err(value) };
        let ExprKind::Box(inner) = &object.kind else { return Err(value) };
        if inner.ty != to || !to.is_prim() {
            return Err(value);
        }
        let ExprKind::Upcast(object) = value.kind else { unreachable!() };
        let ExprKind::Box(inner) = object.kind else { unreachable!() };
        Ok(*inner)
    }

    /// `(to) value`
    pub(crate) fn cast_value(&mut self, value: Expr, to: Ty, span: Span) -> Expr {
        let value = match self.unwrapped(value, to) {
            Ok(number) => return number,
            Err(value) => value,
        };
        let from = value.ty;
        let target = self.types.unboxed(to).unwrap_or(to);
        let source = self.types.unboxed(from).unwrap_or(from);
        if source.is_numeric() && target.is_numeric() && (from == source || to == target) {
            if source == target {
                return self.coerce(value, to);
            }
            let value = self.unbox(value);
            let value = self.cast_number(value, target);
            return self.coerce(value, to);
        }
        if let Some(result) = self.cast_big(&value, to, span) {
            return result;
        }
        let value = match self.try_coerce(value, to) {
            Ok(v) => return v,
            Err(v) => v,
        };
        if let Some(result) = self.pointer_cast(&value, to, span) {
            return result;
        }
        let is_prim = source.is_prim() || from == Ty::VOID;
        let class = self.class_for(to);
        if let (Some(a), Some(b), false) = (self.class_for(from), class, is_prim) {
            let are_arrays = self.types.elem(from).is_some() && self.types.elem(to).is_some();
            if self.may_be(a, b) || (are_arrays && self.converts(to, from)) {
                return self.downcast(value, to);
            }
        }
        let (f, t) = (self.show(from), self.show(to));
        let mut d = Diagnostic::error(span, format!("`{f}` cannot be cast to `{t}`"));
        if to == Ty::STRING {
            d = d.help("write `\"\" + value` to turn it into text");
        } else if from == Ty::BOOL {
            d = d.help("write `value ? 1 : 0`");
        } else if from == Ty::STRING && target.is_numeric() {
            d = d.help("to read a number from text, write `text.toInt()`");
        }
        self.report(d);
        Expr::error(span)
    }

    // ----- arrays -----

    /// The type `T` in `new T[10]`. Java only allows `new List[10]` for a `List<int>[]`, so there
    /// the surroundings tell the rest.
    fn array_elem(&mut self, elem: &TypeExpr, dims: usize, want: Option<Ty>) -> Ty {
        let TypeExprKind::Named { path, args } = &elem.kind else { return self.resolve_value_type(elem) };
        let found = self.find_type(path).filter(|_| args.is_empty());
        let Some(TypeName::Class(id, outer)) = found else { return self.resolve_value_type(elem) };
        let ast = &self.class_templates[id.0 as usize].ast;
        if ast.type_params.is_empty() || ast.kind == ClassKind::Struct {
            return self.resolve_value_type(elem);
        }
        self.explain_type(path, elem.span);
        let mut wanted = want;
        for _ in 0..dims {
            wanted = wanted.and_then(|w| self.types.elem(w));
        }
        if let Some(c) = wanted.and_then(|w| self.infer_class(id, outer, w)) {
            return self.class(c).ty;
        }
        self.is_guess = true;
        let args = self.default_args(id, outer).into_iter().map(|a| self.types.any(a, false)).collect();
        self.class_type(id, outer, args, elem.span)
    }

    pub(crate) fn new_array(&mut self, elem: Ty, dims: &[ast::Expr], extra: usize, span: Span) -> Expr {
        let lengths: Vec<Expr> = dims.iter().map(|d| self.expr_to(d, Ty::INT)).collect();
        if elem.is_error() {
            return Expr::error(span);
        }
        let mut ty = elem;
        for _ in 0..dims.len() + extra {
            ty = self.types.array(ty);
        }
        Expr::new(ExprKind::NewArray(lengths), ty, span)
    }

    /// `new int[3](-1)` puts a value into each place, and `new ArrayList<int>[3]()` a new object.
    fn new_filled(&mut self, array: &ast::Expr, args: &[Arg], want: Option<Ty>, span: Span) -> Expr {
        let Ast::NewArray { elem, dims, .. } = &array.kind else { unreachable!("it was parsed as one") };
        let of = self.array_elem(elem, dims.len(), want);
        if of.is_error() {
            return Expr::error(span);
        }
        if dims.len() > 3 {
            self.error(span, "only arrays with up to three dimensions can be filled like this");
            return Expr::error(span);
        }
        let inner = self.types.unboxed(of).unwrap_or(of);
        let class = self.types.class_of(inner);
        let is_known = class.is_some_and(|c| matches!(self.class(c).name.as_str(), "bigint" | "decimal" | "string"));
        let is_enum = class.is_some_and(|c| self.class_template(c).ast.kind == ClassKind::Enum);
        let is_value = inner.is_prim() || inner == Ty::STRING || is_known || is_enum;
        let (name, content) = match args {
            [Arg { name: None, value }] if is_value => ("$filled", value.clone()),
            _ if is_value => {
                let shown = self.show(of);
                let d = Diagnostic::error(span, format!("this needs one value for all places, of type `{shown}`"));
                self.report(d.help("write `new int[3](-1)`, or `new int[3]` for zeros"));
                return Expr::error(span);
            }
            _ => {
                let make = Ast::New { ty: elem.clone(), args: args.to_vec(), body: None };
                let body = ast::LambdaBody::Expr(super::call::node(make, span));
                let make = Ast::Lambda(Rc::new(ast::Lambda { params: Vec::new(), body }));
                ("$made", super::call::node(make, span))
            }
        };
        let found = self.global_functions(Sym::new(&format!("{name}{}", dims.len())));
        let args = [array.clone(), content].map(|value| Arg { name: None, value });
        let call = super::call::Call { name: Sym::new("new"), at: span, explicit: &[of], args: &args, want: None, span };
        self.call_method(&found, None, None, call)
    }

    fn array_literal(&mut self, ty: Ty, items: &[ast::Expr], span: Span) -> Expr {
        let fixed = self.types.fixed(ty);
        let Some(elem) = self.types.elem(ty).or(fixed.map(|(elem, _)| elem)) else {
            for i in items {
                self.expr(i, None);
            }
            return Expr::error(span);
        };
        if let Some(extra) = fixed.and_then(|(_, n)| items.get(n as usize)) {
            let (shown, count) = (self.show(ty), items.len());
            self.error(extra.span, format!("{count} values do not fit in `{shown}`"));
        }
        let items = items.iter().map(|i| self.expr_to(i, elem)).collect();
        Expr::new(ExprKind::ArrayLit(items), ty, span)
    }

    /// `[1, 2]`: a list that can change, or an array or a set where one is expected.
    fn list_literal(&mut self, items: &[ast::Expr], want: Option<Ty>, span: Span) -> Expr {
        let want = want.filter(|w| *w != Ty::VOID && !self.types.is_open(*w));
        if let Some(ty) = want {
            if ty.is_error() || self.types.elem(ty).is_some() || self.types.fixed(ty).is_some() {
                return self.array_literal(ty, items, span);
            }
            // `Matrix m = [[1, 2], [3, 4]];`
            let makers = self.implicit_constructors(ty);
            if let Some((m, param)) = makers.into_iter().find(|(_, p)| self.types.elem(*p).is_some()) {
                let array = self.array_literal(param, items, span);
                return self.construct_implicitly(m, param, array, ty);
            }
        }
        // `queue.add([to, length])` for a queue of records, without `new` and the name.
        let object = want.map(|ty| (ty, self.types.unboxed(ty).unwrap_or(ty)));
        let object = object.filter(|_| !self.files[self.env.file].is_java);
        if let Some((ty, c)) = object.and_then(|(ty, of)| Some((ty, self.with_parts(of)?))) {
            let args: Vec<Arg> = items.iter().map(|i| Arg { name: None, value: i.clone() }).collect();
            let object = self.construct(c, &args, None, span).unwrap_or_else(|| Expr::error(span));
            return if object.ty.is_error() { object } else { self.coerce(object, ty) };
        }
        let known = want.and_then(|ty| self.item_of(ty).or_else(|| self.object_of(ty)));
        if want.is_some_and(|ty| self.entry_of(ty).is_some()) {
            if items.is_empty() {
                return self.map_literal(&[], want, span);
            }
            let d = Diagnostic::error(span, "a map needs a key for each value");
            self.report(d.help("write `[\"a\": 1, \"b\": 2]`"));
            return Expr::error(span);
        }
        let own = |c: &mut Self| c.own_array_type(items).and_then(|a| c.types.elem(a));
        let Some(elem) = known.or_else(|| own(self)) else {
            let mut is_wrong = false;
            for i in items {
                is_wrong |= self.expr(i, None).ty.is_error();
            }
            if !is_wrong {
                let (what, help) = match items.is_empty() {
                    true => ("what this list is for is not clear", "write its type: `List<int> numbers = [];`"),
                    false => ("these values have no type in common", "write the type of the list: `List<Object> all = [1, \"a\"];`"),
                };
                self.report(Diagnostic::error(span, what).help(help));
            }
            return Expr::error(span);
        };
        let ty = self.types.array(elem);
        let array = self.array_literal(ty, items, span);
        for how in ["listOf", "arrayListOf", "setOf", "dequeOf", "treeSetOf", "priorityQueueOf"] {
            let made = self.stream_helper(how, vec![elem], vec![array.clone()], span);
            if let Some(made) = made.filter(|m| want.is_none_or(|w| self.can_coerce(m, w))) {
                return made;
            }
        }
        let want = want.expect("a list fits everywhere else");
        let shown = self.show(want);
        let mut d = Diagnostic::error(span, format!("`[...]` cannot be used as `{shown}`"));
        if known.is_some() {
            d = d.help(format!("write `new {shown}([...])`"));
        } else {
            d = d.help("it can be a list, a set or an array");
        }
        self.report(d);
        Expr::error(span)
    }

    /// `Way` for a `Collection<? extends Way>`, if it is a record or struct.
    pub(crate) fn object_of(&mut self, ty: Ty) -> Option<Ty> {
        let class = self.class_for(ty)?;
        let iterable = self.super_instance(class, self.special.iterable?)?;
        let of = self.types.plain(*self.class(iterable).args.first()?);
        self.with_parts(of).map(|_| of)
    }

    /// The types of the keys and the values in a map.
    pub(crate) fn entry_of(&mut self, ty: Ty) -> Option<(Ty, Ty)> {
        let map = self.files[STD].classes[&Sym::new("Map")];
        let map = self.super_instance(self.types.class_of(ty)?, map)?;
        let [key, value] = self.class(map).args[..] else { return None };
        Some((key, value))
    }

    /// `["a": 1, "b": 2]`: a map that can change.
    fn map_literal(&mut self, entries: &[(ast::Expr, ast::Expr)], want: Option<Ty>, span: Span) -> Expr {
        let want = want.filter(|w| *w != Ty::VOID && !w.is_error() && !self.types.is_open(*w));
        let known = want.and_then(|ty| self.entry_of(ty)).filter(|(k, v)| !self.types.is_any(*k) && !self.types.is_any(*v));
        let own = |c: &mut Self| {
            let keys: Vec<ast::Expr> = entries.iter().map(|e| e.0.clone()).collect();
            let values: Vec<ast::Expr> = entries.iter().map(|e| e.1.clone()).collect();
            let (keys, values) = (c.own_array_type(&keys)?, c.own_array_type(&values)?);
            Some((c.types.elem(keys)?, c.types.elem(values)?))
        };
        let Some((key, value)) = known.or_else(|| own(self)) else {
            let mut is_wrong = false;
            for (k, v) in entries {
                is_wrong |= self.expr(k, None).ty.is_error() | self.expr(v, None).ty.is_error();
            }
            if !is_wrong {
                let d = Diagnostic::error(span, "these keys or values have no type in common");
                self.report(d.help("write the type of the map: `Map<String, Object> all = [\"a\": 1, \"b\": \"x\"];`"));
            }
            return Expr::error(span);
        };
        let mut seen: Vec<&Ast> = Vec::new();
        for (k, _) in entries {
            let is_same = |a: &Ast| match (a, &k.kind) {
                (Ast::Str(a), Ast::Str(b)) => a == b,
                (Ast::Char(a), Ast::Char(b)) => a == b,
                (Ast::Int { value: a, .. }, Ast::Int { value: b, .. }) => a == b,
                _ => false,
            };
            if seen.iter().any(|a| is_same(a)) {
                self.error(k.span, "this key is already in the map");
            }
            if entries.len() <= 1000 {
                seen.push(&k.kind);
            }
        }
        let size = Expr::constant(Const::Int(entries.len() as i128), Ty::INT, span);
        for how in ["mapOf", "linkedMapOf", "treeMapOf"] {
            let made = self.stream_helper(how, vec![key, value], vec![size.clone()], span);
            let Some(made) = made.filter(|m| want.is_none_or(|w| self.can_coerce(m, w))) else { continue };
            let mut stmts = Vec::new();
            let map = self.store("map", made, &mut stmts);
            for (k, v) in entries {
                let (k, v) = (self.expr_to(k, key), self.expr_to(v, value));
                if k.ty.is_error() || v.ty.is_error() {
                    continue;
                }
                let put = self.call_known(map.clone(), "put", vec![k, v]);
                stmts.push(Stmt { kind: StmtKind::Expr(put), span });
            }
            return super::call::after(stmts, map);
        }
        let shown = self.show(want.expect("a map fits everywhere else"));
        let mut d = Diagnostic::error(span, format!("a map cannot be used as `{shown}`"));
        if known.is_some() {
            d = d.help(format!("write `new {shown}([...])`"));
        }
        self.report(d);
        Expr::error(span)
    }

    fn is_bytes(&self, want: Option<Ty>) -> bool {
        matches!(want.and_then(|ty| self.types.fixed(ty)), Some((Ty::BYTE | Ty::UBYTE, _)))
    }

    /// `byte name[16] = "eer";`: the text as C stores it, with zeros behind it.
    fn bytes_in_place(&mut self, text: &str, ty: Ty, span: Span) -> Expr {
        let (elem, n) = self.types.fixed(ty).unwrap();
        if text.len() > n as usize {
            let shown = self.show(ty);
            self.error(span, format!("this text has {} bytes, which do not fit in `{shown}`", text.len()));
            return Expr::error(span);
        }
        let byte = |b: u8| if elem == Ty::BYTE { i128::from(b as i8) } else { i128::from(b) };
        let items = text.bytes().map(|b| Expr::constant(Const::Int(byte(b)), elem, span)).collect();
        Expr::new(ExprKind::ArrayLit(items), ty, span)
    }

    // ----- assignment -----

    pub(crate) fn assign(&mut self, target: &ast::Expr, value: &ast::Expr, span: Span) -> Expr {
        let is_unused = std::mem::take(&mut self.is_unused);
        // The value is worked out before a variable counts as assigned: `x = x + 1`.
        let want = match &strip_parens(target).kind {
            Ast::Name(name) => self.find_local(*name).filter(|id| self.is_plain(*id)).map(|id| self.cx().locals[id.0 as usize].ty),
            _ => None,
        };
        let first = self.borrowed.len();
        if let Ast::Name(name) = &strip_parens(target).kind {
            if want.is_none() && self.find_name(*name, target.span).is_none() {
                // `x = 5;` from languages where this makes a variable.
                let value = self.expr(value, None);
                let has_type = !value.ty.is_error() && value.ty != Ty::VOID && value.ty != Ty::NULL;
                self.unknown_name_or_new(*name, target.span, has_type.then(|| self.show(value.ty)));
                return Expr::error(span);
            }
        }
        let (place, value) = match want {
            Some(want) => {
                let value = self.expr(value, Some(want));
                (self.place(target, false), value)
            }
            None => {
                let place = self.place(target, false);
                let want = match &place {
                    Place::At(p) => Some(p.ty),
                    Place::Operator { ty, .. } => Some(*ty),
                    Place::Error => None,
                };
                let value = self.expr(value, want);
                (place, value)
            }
        };
        match place {
            Place::Error => Expr::error(span),
            Place::At(place) => {
                let ty = place.ty;
                let value = self.coerce(value, ty);
                let value = self.before_borrowed(first, value);
                let ty = if self.types.fixed(ty).is_some() { Ty::VOID } else { ty };
                Expr::new(ExprKind::Assign(Box::new(place), Box::new(value)), ty, span)
            }
            Place::Operator { object, index, ty } => {
                if value.ty.is_error() {
                    return Expr::error(span);
                }
                if is_unused || !self.can_coerce(&value, ty) {
                    return self.set_element(object, index, value, span);
                }
                // `return known[n] = sum;`
                let mut stmts = Vec::new();
                let (object, index) = self.once_element(object, index, &mut stmts);
                let value = self.coerce(value, ty);
                let value = self.once_into(value, &mut stmts);
                let set = self.set_element(object, index, value.clone(), span);
                stmts.push(Stmt { kind: StmtKind::Expr(set), span });
                Expr::new(ExprKind::Block(stmts, Box::new(value)), ty, span)
            }
        }
    }

    fn op_assign(&mut self, op: BinOp, target: &ast::Expr, value: &ast::Expr, span: Span) -> Expr {
        let first = self.borrowed.len();
        let place = self.place(target, true);
        let ty = match &place {
            Place::At(p) => p.ty,
            Place::Operator { ty, .. } => *ty,
            Place::Error => Ty::ERROR,
        };
        let prim = self.types.unboxed(ty).unwrap_or(ty);
        let is_long = prim == Ty::LONG || prim == Ty::UINT || prim == Ty::ULONG;
        let adapts = (is_long || self.big_kind(prim).is_some()) && !op.is_shift();
        let value = self.expr(value, (adapts || takes_type(value)).then_some(prim));
        let value = self.before_borrowed(first, value);
        self.update(op, place, ty, value, false, span)
    }

    fn inc_dec(&mut self, target: &ast::Expr, inc: bool, prefix: bool, span: Span) -> Expr {
        let place = self.place(target, true);
        let ty = match &place {
            Place::At(p) => p.ty,
            Place::Operator { ty, .. } => *ty,
            Place::Error => return Expr::error(span),
        };
        let prim = self.types.unboxed(ty).unwrap_or(ty);
        let name = Sym::new(if inc { "operator+" } else { "operator-" });
        let class = self.types.class_of(prim).filter(|_| ty != Ty::STRING);
        let has_operator = class.is_some_and(|c| !self.methods_named(c, name).is_empty());
        if !prim.is_numeric() && !self.types.is_ptr(ty) && !has_operator {
            let t = self.show(ty);
            let sign = if inc { "++" } else { "--" };
            self.error(span, format!("`{sign}` does not work on `{t}`"));
            return Expr::error(span);
        }
        let op = if inc { BinOp::Add } else { BinOp::Sub };
        let one = Expr::constant(Const::Int(1), Ty::INT, span);
        let one = match prim.is_numeric() {
            true => self.cast_number(one, prim.promoted()),
            false if has_operator => one,
            false => self.cast_number(one, Ty::LONG),
        };
        self.update(op, place, ty, one, !prefix, span)
    }

    /// `place op= value`. With `old`, the result is the value from before.
    fn update(&mut self, op: BinOp, place: Place, ty: Ty, value: Expr, old: bool, span: Span) -> Expr {
        if ty.is_error() || value.ty.is_error() {
            return Expr::error(span);
        }
        // In Java, a `char` starts again at 0 after 65535, which takes a cast of its own.
        let is_short_char = ty == Ty::CHAR && self.files[self.env.file].is_java;
        if let (Place::At(at), false) = (&place, is_short_char) {
            // The common case: a number, text or a truth value in a variable.
            if op == BinOp::Add && self.is_string(ty) {
                return self.append_text(at.clone(), value, span);
            }
            if ty == Ty::STRING && op == BinOp::Add {
                let value = self.text_part(value);
                return self.make_op_assign(op, at.clone(), value, Ty::STRING, false, span);
            }
            let rhs = self.unbox(value.clone());
            let is_bits = matches!(op, BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor);
            if ty == Ty::BOOL && rhs.ty == Ty::BOOL && is_bits {
                return self.make_op_assign(op, at.clone(), rhs, Ty::BOOL, false, span);
            }
            let compute = arithmetic_type(ty, rhs.ty, op)
                .filter(|t| !(t.is_floating() && (is_bits || op.is_shift())));
            if let Some(compute) = compute {
                // As in Java, the result is cast back to the type of the variable.
                let to = if op.is_shift() { rhs.ty.promoted() } else { compute };
                let rhs = self.cast_number(rhs, to);
                return self.make_op_assign(op, at.clone(), rhs, compute, old, span);
            }
        }
        // Everything else is written out as `place = place op value`, with the parts of the
        // place worked out only once.
        let mut stmts = Vec::new();
        let place = match place {
            Place::At(place) => Place::At(self.once_place(place, &mut stmts)),
            Place::Operator { object, index, ty } => {
                let (object, index) = self.once_element(object, index, &mut stmts);
                Place::Operator { object, index, ty }
            }
            other => other,
        };
        let before = match &place {
            Place::At(e) => e.clone(),
            Place::Operator { object, index, .. } => {
                let value = self.get_element(object.clone(), index.clone(), span);
                match matches!(op, BinOp::Add | BinOp::Sub) && self.is_map(object.ty) {
                    true => self.or_nothing(value, &mut stmts),
                    false => value,
                }
            }
            Place::Error => return Expr::error(span),
        };
        let before = if old { self.once_into(before, &mut stmts) } else { before };
        let result = self.binary_values(op, before.clone(), value, span);
        if result.ty.is_error() {
            return result;
        }
        let result = match self.can_coerce(&result, ty) {
            true => self.coerce(result, ty),
            false => self.cast_value(result, ty, span),
        };
        let result = self.once_into(result, &mut stmts);
        let set = match place {
            Place::At(place) => {
                let ty = place.ty;
                Expr::new(ExprKind::Assign(Box::new(place), Box::new(result.clone())), ty, span)
            }
            Place::Operator { object, index, .. } => self.set_element(object, index, result.clone(), span),
            Place::Error => return Expr::error(span),
        };
        stmts.push(Stmt { kind: StmtKind::Expr(set), span });
        let value = if old && before.ty != ty { self.coerce(before, ty) } else if old { before } else { result };
        Expr::new(ExprKind::Block(stmts, Box::new(value)), ty, span)
    }

    /// Works out the parts of `object[index]` only once.
    fn once_element(&mut self, object: Expr, index: Vec<Expr>, stmts: &mut Vec<Stmt>) -> (Expr, Vec<Expr>) {
        let object = match object.is_place(&self.types) && self.types.is_struct(object.ty) {
            true => self.once_place(object, stmts),
            false => self.once_into(object, stmts),
        };
        (object, index.into_iter().map(|i| self.once_into(i, stmts)).collect())
    }

    /// Whether something is a `Map` in code that is not Java's.
    fn is_map(&mut self, ty: Ty) -> bool {
        let map = self.special.map.expect("part of the standard library");
        let class = self.types.class_of(ty).filter(|_| !self.files[self.env.file].is_java);
        class.is_some_and(|c| self.super_instance(c, map).is_some())
    }

    /// What `counts[word]++` starts from: 0 or an empty text if there is nothing yet.
    fn or_nothing(&mut self, value: Expr, stmts: &mut Vec<Stmt>) -> Expr {
        let span = value.span;
        let nothing = match self.types.unboxed(value.ty) {
            Some(p) if p.is_numeric() => {
                let zero = Expr::constant(Const::Int(0), Ty::INT, span);
                self.cast_number(zero, p)
            }
            Some(p) if self.big_kind(p).is_some() => {
                let zero = Expr::constant(Const::Int(0), Ty::INT, span);
                self.coerce(zero, p)
            }
            _ if value.ty == Ty::STRING => Expr::constant(Const::Str("".into()), Ty::STRING, span),
            _ => return value,
        };
        let value = self.once_into(value, stmts);
        let null = Expr::constant(Const::Null, value.ty, span);
        let is_null = self.make_binary(BinOp::Eq, value.clone(), null, Ty::BOOL, span);
        let ty = nothing.ty;
        let there = self.unbox(value);
        Expr::new(ExprKind::Cond(Box::new(is_null), Box::new(nothing), Box::new(there)), ty, span)
    }

    fn make_op_assign(
        &mut self,
        op: BinOp,
        place: Expr,
        value: Expr,
        compute: Ty,
        old: bool,
        span: Span,
    ) -> Expr {
        let ty = place.ty;
        let (place, value) = (Box::new(place), Box::new(value));
        Expr::new(ExprKind::OpAssign { op, place, value, compute, old }, ty, span)
    }
}

/// The text of a constant, if it is known without running the program.
fn constant_text(e: &Expr) -> Option<String> {
    match e.as_const()? {
        Const::Str(s) => Some(s.to_string()),
        Const::Bool(b) => Some(b.to_string()),
        Const::Int(v) if e.ty == Ty::CHAR => char::from_u32(*v as u32).map(|c| c.to_string()),
        Const::Int(v) if e.ty.is_prim() => Some(v.to_string()),
        Const::Null => Some("null".into()),
        // Numbers with a fraction are left to the runtime, which knows how to print them.
        Const::Float(_) | Const::Int(_) => None,
    }
}

/// If a calculation has a `sum(...)` or `input()` in it, whose type depends on what is needed.
fn takes_type(e: &ast::Expr) -> bool {
    match &strip_parens(e).kind {
        Ast::Call { callee, .. } => matches!(&callee.kind, Ast::Name(n) if matches!(n.as_str(), "sum" | "input")),
        Ast::Unary(AstUnOp::Neg, e) => takes_type(e),
        Ast::Binary(_, l, r) => takes_type(l) || takes_type(r),
        _ => false,
    }
}

/// A number or text that was written down, so that it can be repeated.
fn is_literal(e: &ast::Expr) -> bool {
    match &strip_parens(e).kind {
        Ast::Int { .. } | Ast::Float { .. } | Ast::Str(_) | Ast::Char(_) | Ast::Null => true,
        Ast::Unary(AstUnOp::Neg, value) => matches!(value.kind, Ast::Int { .. } | Ast::Float { .. }),
        _ => false,
    }
}
