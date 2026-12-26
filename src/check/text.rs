//! `string`, the text that can be changed. It is a struct in `std/lang.eer`; here is what the
//! language adds: it turns into a `String` by itself, `==` compares the text, and `+=` adds to it.

use super::*;
use crate::ast::BinOp;
use crate::ir::{Const, Expr, ExprKind, Stmt, StmtKind, UnOp};

impl Checker<'_> {
    /// Whether a type is `string`.
    pub(crate) fn is_string(&self, ty: Ty) -> bool {
        let class = self.special.string.map(|id| self.class_templates[id.0 as usize].raw);
        self.types.is_struct(ty) && self.types.class_of(ty) == class
    }

    /// Whether a type is `string` or the same with `null`.
    pub(crate) fn may_be_string(&self, ty: Ty) -> bool {
        self.is_string(self.types.unboxed(ty).unwrap_or(ty))
    }

    /// Turns a `string` into a `String` with the same text, and leaves everything else alone.
    pub(crate) fn as_string(&mut self, e: Expr) -> Expr {
        if self.is_string(e.ty) {
            return self.text_part(e);
        }
        if !self.may_be_string(e.ty) {
            return e;
        }
        let span = e.span;
        let (value, store) = self.once(e);
        let null = Expr::constant(Const::Null, value.ty, span);
        let is_null = self.make_binary(BinOp::Eq, value.clone(), null, Ty::BOOL, span);
        let text = self.unbox(value);
        let text = self.text_part(text);
        let none = Expr::constant(Const::Null, Ty::STRING, span);
        let result = ExprKind::Cond(Box::new(is_null), Box::new(none), Box::new(text));
        super::call::after(store.into_iter().collect(), Expr::new(result, Ty::STRING, span))
    }

    /// `a == b` for two texts of which at least one is a `string`.
    pub(crate) fn text_equality(&mut self, op: BinOp, l: &Expr, r: &Expr, span: Span) -> Option<Expr> {
        let is_text = |c: &Self, ty: Ty| ty == Ty::STRING || c.is_string(ty);
        if !matches!(op, BinOp::Eq | BinOp::Ne) || !is_text(self, l.ty) || !is_text(self, r.ty) {
            return None;
        }
        if !self.is_string(l.ty) && !self.is_string(r.ty) {
            return None;
        }
        let (mut l, mut r) = (l.clone(), r.clone());
        let mut before = Vec::new();
        if !matches!(r.kind, ExprKind::Const(_) | ExprKind::Local(_)) {
            // What the right side does must not change the left one.
            l = self.once_into(l, &mut before);
        }
        if !self.is_string(l.ty) {
            std::mem::swap(&mut l, &mut r);
        }
        let class = self.types.class_of(l.ty)?;
        let found = self.methods_named(class, Sym::new("equals"));
        let method = found.into_iter().find(|m| self.signature(*m).params[..] == [r.ty])?;
        let (callee, object) = self.callee_on(l, method, Vec::new());
        let mut same = Expr::new(ExprKind::Call(callee, vec![object, r]), Ty::BOOL, span);
        if op == BinOp::Ne {
            same = self.make_unary(UnOp::Not, same, span);
        }
        Some(super::call::after(before, same))
    }

    /// `place += value` for a `string`, which adds to the text that is there.
    pub(crate) fn append_text(&mut self, place: Expr, value: Expr, span: Span) -> Expr {
        let mut stmts = Vec::new();
        let place = self.once_place(place, &mut stmts);
        let own = [Ty::CHAR, Ty::INT, Ty::LONG, Ty::ULONG, Ty::DOUBLE, Ty::BOOL];
        let value = if own.contains(&value.ty) { value } else { self.make_text(value) };
        if value.ty.is_error() {
            return value;
        }
        let class = self.types.class_of(place.ty).expect("a struct");
        let found = self.methods_named(class, Sym::new("append"));
        let method = found.into_iter().find(|m| self.signature(*m).params[..] == [value.ty]);
        let (callee, object) = self.callee_on(place.clone(), method.expect("one for each"), Vec::new());
        // The value may read the text, so it comes first.
        let value = self.once_into(value, &mut stmts);
        let add = Expr::new(ExprKind::Call(callee, vec![object, value]), Ty::VOID, span);
        stmts.push(Stmt { kind: StmtKind::Expr(add), span });
        let ty = place.ty;
        Expr::new(ExprKind::Block(stmts, Box::new(place)), ty, span)
    }

    /// Any value as a `String`, as in `"" + value`.
    fn make_text(&mut self, e: Expr) -> Expr {
        let (span, part) = (e.span, self.text_part(e));
        match part.ty {
            Ty::STRING | Ty::ERROR => part,
            _ => Expr::new(ExprKind::Concat(vec![part]), Ty::STRING, span),
        }
    }
}
