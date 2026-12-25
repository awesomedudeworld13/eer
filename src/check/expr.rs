//! Expressions.

use super::*;
use crate::ast::{BinOp, ExprKind as Ast, UnOp as AstUnOp};
use crate::ir::{Const, Expr, ExprKind, UnOp};
use crate::lexer::IntSuffix;
use crate::parser::strip_parens;
use crate::types::arithmetic_type;

impl<'a> Checker<'a> {
    /// Checks an expression and converts it to `to`.
    pub(crate) fn expr_to(&mut self, e: &ast::Expr, to: Ty) -> Expr {
        let value = self.expr(e, Some(to));
        self.coerce(value, to)
    }

    pub(crate) fn condition(&mut self, e: &ast::Expr) -> Expr {
        if let Ast::Assign { op: None, target, .. } = &strip_parens(e).kind {
            // `if (x = 5)`; with a boolean variable it is legal, as in Java.
            let value = self.expr(e, Some(Ty::BOOL));
            if value.ty != Ty::BOOL && !value.ty.is_error() {
                self.report(
                    Diagnostic::error(e.span, "this assigns a value where a condition is expected")
                        .help(format!("use `==` to compare: `{} == ...`", self.sources.text_of(target.span))),
                );
                return Expr::error(e.span);
            }
            return value;
        }
        self.expr_to(e, Ty::BOOL)
    }

    /// Checks an expression. `want` is the type its surroundings would like it to have, which
    /// decides the type of literals and lambdas; the result may still have another type.
    pub(crate) fn expr(&mut self, e: &ast::Expr, want: Option<Ty>) -> Expr {
        let span = e.span;
        match &e.kind {
            Ast::Int { value, suffix, decimal } => {
                self.int_literal(*value, *suffix, *decimal, false, want, span)
            }
            Ast::Float { value, single } => {
                if *single || want == Some(Ty::FLOAT) {
                    let value = f64::from(*value as f32);
                    return Expr::constant(Const::Float(value), Ty::FLOAT, span);
                }
                Expr::constant(Const::Float(*value), Ty::DOUBLE, span)
            }
            Ast::Str(s) => Expr::constant(Const::Str(s.clone()), Ty::STRING, span),
            Ast::Char(c) => Expr::constant(Const::Int(i128::from(*c)), Ty::CHAR, span),
            Ast::Bool(b) => Expr::constant(Const::Bool(*b), Ty::BOOL, span),
            Ast::Null => Expr::constant(Const::Null, Ty::NULL, span),
            Ast::Name(name) => self.name(*name, span),
            Ast::Paren(inner) => {
                let mut value = self.expr(inner, want);
                value.span = span;
                value
            }
            Ast::Unary(op, operand) => self.unary(*op, operand, want, span),
            Ast::Binary(op, l, r) => self.binary(*op, l, r, span),
            Ast::And(l, r) | Ast::Or(l, r) => {
                let l = self.condition(l);
                let after_left = self.cx().flow.clone();
                let r = self.condition(r);
                // The right side may not run, so nothing it assigns can be relied on.
                self.cx().flow.unset = after_left.unset;
                let (l, r) = (Box::new(l), Box::new(r));
                let is_and = matches!(e.kind, Ast::And(..));
                Expr::new(if is_and { ExprKind::And(l, r) } else { ExprKind::Or(l, r) }, Ty::BOOL, span)
            }
            Ast::Ternary(c, a, b) => self.ternary(c, a, b, want, span),
            Ast::Assign { target, op: None, value } => self.assign(target, value, span),
            Ast::Assign { target, op: Some(op), value } => self.op_assign(*op, target, value, span),
            Ast::IncDec { target, inc, prefix } => self.inc_dec(target, *inc, *prefix, span),
            Ast::Call { callee, type_args, args } => self.call(callee, type_args, args, span),
            Ast::Cast(ty, operand) => self.cast(ty, operand, span),
            Ast::ArrayInit(_) => {
                self.report(
                    Diagnostic::error(span, "`{ ... }` only makes an array when the type is known")
                        .help("write `new int[] {1, 2, 3}`"),
                );
                Expr::error(span)
            }
            _ => {
                self.error(span, "this is not supported yet");
                Expr::error(span)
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
        };
        // Hexadecimal and binary literals may set the sign bit, as in Java: 0xFFFFFFFF is -1.
        let sets_sign = |ty: Ty| {
            let t = ty.int_ty().unwrap();
            !decimal && !negative && v < (1i128 << t.bits)
        };
        if let (IntSuffix::None, Some(want)) = (suffix, want) {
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

    fn name(&mut self, name: Sym, span: Span) -> Expr {
        if let Some(id) = self.find_local(name) {
            let cx = self.cx();
            let ty = cx.locals[id.0 as usize].ty;
            if cx.flow.live && cx.flow.unset.contains(&id) {
                // Report it once per variable.
                cx.flow.unset.remove(&id);
                self.error(span, format!("`{name}` might not have a value yet"));
            }
            return Expr::new(ExprKind::Local(id), ty, span);
        }
        if let Some(id) = self.find_global(name) {
            self.check_global(id);
            let decl = &self.global_decls[id.0 as usize];
            let g = &self.globals[id.0 as usize];
            // A `final` variable with a constant value is as good as the value itself.
            if decl.ast.mods.is_final {
                if let Some(c) = g.init.as_ref().and_then(|e| e.as_const()) {
                    return Expr::constant(c.clone(), g.ty, span);
                }
            }
            return Expr::new(ExprKind::Global(id), g.ty, span);
        }
        self.unknown_name(name, span, "variable");
        Expr::error(span)
    }

    // ----- operators -----

    fn unary(&mut self, op: AstUnOp, operand: &ast::Expr, want: Option<Ty>, span: Span) -> Expr {
        if let (AstUnOp::Neg, Ast::Int { value, suffix, decimal: true }) = (op, &operand.kind) {
            return self.int_literal(*value, *suffix, true, true, want, span);
        }
        if op == AstUnOp::Not {
            let value = self.condition(operand);
            return self.make_unary(UnOp::Not, value, span);
        }
        let value = self.expr(operand, want.filter(|w| w.is_numeric()));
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
            AstUnOp::Deref | AstUnOp::AddrOf => {
                self.error(span, "pointers are not supported yet");
                return Expr::error(span);
            }
            _ => {}
        }
        let t = self.show(value.ty);
        self.error(span, format!("`{}` does not work on `{t}`", op.text()));
        Expr::error(span)
    }

    /// Checks both operands. A plain number beside a `long` or an unsigned value takes its type,
    /// so that `x * 31` works whatever `x` is.
    fn operands(&mut self, l: &ast::Expr, r: &ast::Expr) -> (Expr, Expr) {
        let is_literal = |e: &ast::Expr| {
            matches!(strip_parens(e).kind, Ast::Int { suffix: IntSuffix::None, .. })
        };
        let adapts = |t: Ty| (t == Ty::LONG || t == Ty::UINT || t == Ty::ULONG).then_some(t);
        if is_literal(l) && !is_literal(r) {
            let r = self.expr(r, None);
            return (self.expr(l, adapts(r.ty)), r);
        }
        let l = self.expr(l, None);
        let want = if is_literal(r) { adapts(l.ty) } else { None };
        let r = self.expr(r, want);
        (l, r)
    }

    fn binary(&mut self, op: BinOp, l: &ast::Expr, r: &ast::Expr, span: Span) -> Expr {
        let (l, r) = self.operands(l, r);
        self.binary_values(op, l, r, span)
    }

    pub(crate) fn binary_values(&mut self, op: BinOp, l: Expr, r: Expr, span: Span) -> Expr {
        let (lt, rt) = (l.ty, r.ty);
        if lt.is_error() || rt.is_error() {
            return Expr::error(span);
        }
        if op == BinOp::Add && (lt == Ty::STRING || rt == Ty::STRING) {
            return self.concat(l, r, span);
        }
        if let Some(ty) = arithmetic_type(lt, rt, op) {
            let is_bits = matches!(op, BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor) || op.is_shift();
            if !(is_bits && ty.is_floating()) {
                let l = self.cast_number(l, ty);
                // A shift count keeps its own type.
                let r = if op.is_shift() {
                    let t = rt.promoted();
                    self.cast_number(r, t)
                } else {
                    self.cast_number(r, ty)
                };
                let result = if op.is_comparison() { Ty::BOOL } else { ty };
                return self.make_binary(op, l, r, result, span);
            }
        }
        if lt == Ty::BOOL && rt == Ty::BOOL {
            if matches!(op, BinOp::Eq | BinOp::Ne | BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor) {
                return self.make_binary(op, l, r, Ty::BOOL, span);
            }
        }
        if matches!(op, BinOp::Eq | BinOp::Ne) && self.types.is_ref(lt) && self.types.is_ref(rt) {
            if self.converts(lt, rt) || self.converts(rt, lt) {
                return self.make_binary(op, l, r, Ty::BOOL, span);
            }
        }
        self.operator_mismatch(op, lt, rt, span);
        Expr::error(span)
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
        if lt.is_integral() && rt.is_integral() && unsigned {
            d = d.help("one side can be negative and the other cannot; cast one of them");
        } else if lt == Ty::STRING && rt == Ty::STRING && op.is_comparison() {
            d = d.help(format!("write `a.compareTo(b) {} 0`", op.text()));
        } else if matches!(op, BinOp::BitAnd | BinOp::BitOr) && (lt == Ty::BOOL) != (rt == Ty::BOOL) {
            // `x & 1 == 0` groups as `x & (1 == 0)`, as in Java and C.
            d = d.help(format!("comparisons bind tighter than `{}`; add parentheses", op.text()));
        }
        self.report(d);
    }

    /// Joins text. `a + b + c` becomes one operation instead of two.
    fn concat(&mut self, l: Expr, r: Expr, span: Span) -> Expr {
        for side in [&l, &r] {
            if side.ty == Ty::VOID {
                self.error(side.span, "this gives no value that could be turned into text");
                return Expr::error(span);
            }
        }
        let mut parts = Vec::new();
        // Only a chain that already joins text can be extended; `1 + 2 + "a"` adds first.
        match l.kind {
            ExprKind::Concat(inner) => parts.extend(inner),
            _ => parts.push(l),
        }
        match r.kind {
            ExprKind::Concat(inner) => parts.extend(inner),
            _ => parts.push(r),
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
        let c = self.condition(c);
        let before = self.cx().flow.clone();
        let a = self.expr(a, want);
        let after_then = std::mem::replace(&mut self.cx().flow, before);
        let b = self.expr(b, want);
        let after_else = std::mem::take(&mut self.cx().flow);
        self.cx().flow = after_then.join(after_else);
        if a.ty.is_error() || b.ty.is_error() {
            return Expr::error(span);
        }
        let Some(ty) = self.common_type(&a, &b) else {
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

    /// The type that both values can take, as for the two results of `? :`.
    pub(crate) fn common_type(&mut self, a: &Expr, b: &Expr) -> Option<Ty> {
        if a.ty == b.ty {
            return Some(a.ty);
        }
        if a.ty.is_numeric() && b.ty.is_numeric() {
            // `flag ? 'a' : 98` is a `char`, because the constant fits in one.
            for (x, y) in [(a, b), (b, a)] {
                if x.ty.promoted() == Ty::INT && y.ty == Ty::INT && y.as_const().is_some() {
                    if self.try_coerce(y.clone(), x.ty).is_ok() {
                        return Some(x.ty);
                    }
                }
            }
            return arithmetic_type(a.ty, b.ty, BinOp::Add);
        }
        if self.converts(a.ty, b.ty) {
            return Some(b.ty);
        }
        if self.converts(b.ty, a.ty) {
            return Some(a.ty);
        }
        None
    }

    fn cast(&mut self, ty: &ast::TypeExpr, operand: &ast::Expr, span: Span) -> Expr {
        let to = self.resolve_type(ty);
        let value = self.expr(operand, Some(to));
        let from = value.ty;
        if from.is_error() || to.is_error() {
            return Expr::error(span);
        }
        if from.is_numeric() && to.is_numeric() {
            return Expr { span, ..self.cast_number(value, to) };
        }
        match self.try_coerce(value, to) {
            Ok(v) => Expr { span, ..v },
            Err(_) => {
                let (f, t) = (self.show(from), self.show(to));
                let mut d = Diagnostic::error(span, format!("`{f}` cannot be cast to `{t}`"));
                if to == Ty::STRING {
                    d = d.help("write `\"\" + value` to turn it into text");
                } else if from == Ty::BOOL {
                    d = d.help("write `value ? 1 : 0`");
                }
                self.report(d);
                Expr::error(span)
            }
        }
    }

    // ----- assignment -----

    /// Checks something that is assigned to, and returns it as a place in memory.
    /// `reads` is true when the old value is used as well, as in `x += 1`.
    fn place(&mut self, target: &ast::Expr, reads: bool) -> Expr {
        let target = strip_parens(target);
        if let Ast::Name(name) = target.kind {
            if let Some(id) = self.find_local(name) {
                if reads {
                    self.name(name, target.span);
                }
                self.assign_local(id, target.span);
                let ty = self.cx().locals[id.0 as usize].ty;
                return Expr::new(ExprKind::Local(id), ty, target.span);
            }
            if let Some(id) = self.find_global(name) {
                self.check_global(id);
                if self.global_decls[id.0 as usize].ast.mods.is_final {
                    self.cannot_change(name, target.span, self.globals[id.0 as usize].span);
                }
                return Expr::new(ExprKind::Global(id), self.globals[id.0 as usize].ty, target.span);
            }
        }
        let place = self.expr(target, None);
        if !place.ty.is_error() {
            self.error(target.span, "this cannot be assigned to");
        }
        Expr::error(target.span)
    }

    fn cannot_change(&mut self, name: Sym, span: Span, decl: Span) {
        self.report(
            Diagnostic::error(span, format!("`{name}` is `final`, so its value cannot change"))
                .note(decl, "it is declared here"),
        );
    }

    fn assign_local(&mut self, id: LocalId, span: Span) {
        let cx = self.cx();
        let info = &cx.info[id.0 as usize];
        let depth = cx.targets.iter().filter(|t| t.is_loop).count();
        // A variable declared without a value may be given one later, once.
        let is_first = cx.flow.unset.contains(&id)
            && !cx.flow.set.contains(&id)
            && info.loop_depth == depth;
        let (is_final, decl) = (info.is_final, info.span);
        cx.flow.unset.remove(&id);
        cx.flow.set.insert(id);
        if !is_first {
            cx.locals[id.0 as usize].mutated = true;
            if is_final {
                let name = cx.locals[id.0 as usize].name;
                self.cannot_change(name, span, decl);
            }
        }
    }

    fn assign(&mut self, target: &ast::Expr, value: &ast::Expr, span: Span) -> Expr {
        // The value is worked out before the variable counts as assigned: `int x = x + 1;`.
        let want = match &strip_parens(target).kind {
            Ast::Name(name) => self.find_local(*name).map(|id| self.cx().locals[id.0 as usize].ty),
            _ => None,
        };
        if let Some(want) = want {
            let value = self.expr(value, Some(want));
            let place = self.place(target, false);
            let value = self.coerce(value, place.ty);
            let ty = place.ty;
            return Expr::new(ExprKind::Assign(Box::new(place), Box::new(value)), ty, span);
        }
        let place = self.place(target, false);
        let ty = place.ty;
        let value = self.expr_to(value, ty);
        Expr::new(ExprKind::Assign(Box::new(place), Box::new(value)), ty, span)
    }

    fn op_assign(&mut self, op: BinOp, target: &ast::Expr, value: &ast::Expr, span: Span) -> Expr {
        let place = self.place(target, true);
        let ty = place.ty;
        if ty == Ty::STRING && op == BinOp::Add {
            let value = self.expr(value, None);
            if value.ty == Ty::VOID {
                self.error(value.span, "this gives no value that could be turned into text");
            }
            return self.make_op_assign(op, place, value, Ty::STRING, false, span);
        }
        let adapts = (ty == Ty::LONG || ty == Ty::UINT || ty == Ty::ULONG) && !op.is_shift();
        let value = self.expr(value, adapts.then_some(ty));
        if ty.is_error() || value.ty.is_error() {
            return Expr::error(span);
        }
        let is_bits = matches!(op, BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor);
        if ty == Ty::BOOL && value.ty == Ty::BOOL && is_bits {
            return self.make_op_assign(op, place, value, Ty::BOOL, false, span);
        }
        let compute = arithmetic_type(ty, value.ty, op)
            .filter(|t| !(t.is_floating() && (is_bits || op.is_shift())));
        let Some(compute) = compute else {
            self.operator_mismatch(op, ty, value.ty, span);
            return Expr::error(span);
        };
        // As in Java, the result is cast back to the type of the variable.
        let value = if op.is_shift() {
            let t = value.ty.promoted();
            self.cast_number(value, t)
        } else {
            self.cast_number(value, compute)
        };
        self.make_op_assign(op, place, value, compute, false, span)
    }

    fn inc_dec(&mut self, target: &ast::Expr, inc: bool, prefix: bool, span: Span) -> Expr {
        let place = self.place(target, true);
        let ty = place.ty;
        if ty.is_error() {
            return Expr::error(span);
        }
        let op = if inc { BinOp::Add } else { BinOp::Sub };
        if !ty.is_numeric() {
            let t = self.show(ty);
            let sign = if inc { "++" } else { "--" };
            self.error(span, format!("`{sign}` does not work on `{t}`"));
            return Expr::error(span);
        }
        let compute = ty.promoted();
        let one = Expr::constant(Const::Int(1), Ty::INT, span);
        let one = self.cast_number(one, compute);
        self.make_op_assign(op, place, one, compute, !prefix, span)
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
        Const::Int(v) => Some(v.to_string()),
        // Numbers with a fraction are left to the runtime, which knows how to print them.
        _ => None,
    }
}
