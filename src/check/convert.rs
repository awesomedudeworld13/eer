//! Conversions between types, and arithmetic on constants.

use super::*;
use crate::ast::BinOp;
use crate::ir::{Const, Expr, ExprKind, UnOp};

impl<'a> Checker<'a> {
    /// Converts `e` to `to` if that needs no cast; otherwise explains why not.
    pub(crate) fn coerce(&mut self, e: Expr, to: Ty) -> Expr {
        let (from, span) = (e.ty, e.span);
        match self.try_coerce(e, to) {
            Ok(e) => e,
            Err(e) => {
                self.mismatch(&e, from, to, span);
                Expr::error(span)
            }
        }
    }

    /// Converts `e` to `to` if that needs no cast, or gives `e` back.
    pub(crate) fn try_coerce(&mut self, e: Expr, to: Ty) -> Result<Expr, Expr> {
        let from = e.ty;
        if from == to || from.is_error() || to.is_error() {
            return Ok(Expr { ty: to, ..e });
        }
        if from == Ty::VOID || to == Ty::VOID {
            return Err(e);
        }
        if from.is_numeric() && to.is_numeric() {
            if from.widens_to(to) || constant_fits(&e, to) {
                return Ok(self.cast_number(e, to));
            }
            return Err(e);
        }
        if from == Ty::NULL && (self.types.is_ref(to) || self.types.is_ptr(to)) {
            return Ok(Expr { ty: to, ..e });
        }
        Err(e)
    }

    /// Whether a value of type `from` can be used where `to` is expected.
    pub(crate) fn converts(&self, from: Ty, to: Ty) -> bool {
        from == to
            || from.is_error()
            || to.is_error()
            || from.widens_to(to)
            || (from == Ty::NULL && (self.types.is_ref(to) || self.types.is_ptr(to)))
    }

    fn mismatch(&mut self, e: &Expr, from: Ty, to: Ty, span: Span) {
        let (f, t) = (self.show(from), self.show(to));
        if from == Ty::VOID {
            self.error(span, format!("this gives no value, but `{t}` is expected"));
            return;
        }
        let mut d = Diagnostic::error(span, format!("cannot use `{f}` as `{t}`"))
            .label(format!("expected `{t}`, found `{f}`"));
        if from.is_numeric() && to.is_numeric() {
            if let (Some(Const::Int(v)), Some(range)) = (e.as_const(), to.int_ty()) {
                let max = if to == Ty::CHAR { 0x10FFFF } else { range.max() };
                d = Diagnostic::error(span, format!("`{v}` does not fit in `{t}`"))
                    .help(format!("`{t}` holds {} to {max}", range.min()));
            } else if from.is_floating() && to.is_integral() {
                d = d.help(format!("write `({t}) value` to drop the fraction"));
            } else {
                d = d.help(format!("write `({t}) value` if losing digits is fine"));
            }
        } else if to == Ty::STRING && from.is_prim() {
            d = d.help("write `\"\" + value` to turn it into text");
        } else if from == Ty::STRING && from != to && to.is_numeric() {
            d = d.help("a string is not a number, even if it holds digits");
        } else if to == Ty::BOOL && from.is_numeric() {
            d = d.help("compare it with a number: `value != 0`");
        } else if from == Ty::BOOL && to.is_numeric() {
            d = d.help("write `value ? 1 : 0`");
        } else if from == Ty::NULL {
            d = Diagnostic::error(span, format!("`{t}` is never `null`"));
        }
        self.report(d);
    }

    /// Converts between number types, as a cast does.
    pub(crate) fn cast_number(&mut self, e: Expr, to: Ty) -> Expr {
        if e.ty == to {
            return e;
        }
        if let Some(c) = e.as_const() {
            if let Some(c) = cast_const(c, to) {
                return Expr::constant(c, to, e.span);
            }
        }
        let span = e.span;
        Expr::new(ExprKind::Cast(Box::new(e)), to, span)
    }

    pub(crate) fn make_binary(&mut self, op: BinOp, l: Expr, r: Expr, ty: Ty, span: Span) -> Expr {
        if let (Some(a), Some(b)) = (l.as_const(), r.as_const()) {
            if let Some(c) = fold_binary(op, a, b, l.ty) {
                return Expr::constant(c, ty, span);
            }
        }
        Expr::new(ExprKind::Binary(op, Box::new(l), Box::new(r)), ty, span)
    }

    pub(crate) fn make_unary(&mut self, op: UnOp, e: Expr, span: Span) -> Expr {
        let ty = e.ty;
        if let Some(c) = e.as_const() {
            let folded = match (op, c) {
                (UnOp::Neg, Const::Int(v)) => ty.int_ty().map(|t| Const::Int(t.wrap(-v))),
                (UnOp::Neg, Const::Float(v)) => Some(Const::Float(-v)),
                (UnOp::BitNot, Const::Int(v)) => ty.int_ty().map(|t| Const::Int(t.wrap(!v))),
                (UnOp::Not, Const::Bool(v)) => Some(Const::Bool(!v)),
                _ => None,
            };
            if let Some(c) = folded {
                return Expr::constant(c, ty, span);
            }
        }
        Expr::new(ExprKind::Unary(op, Box::new(e)), ty, span)
    }
}

/// A constant converts to a smaller type if its value fits: `byte b = 10;`. As in Java, this
/// does not go for `long` constants, so `int i = 10L;` is still an error.
fn constant_fits(e: &Expr, to: Ty) -> bool {
    match e.as_const() {
        Some(Const::Int(v)) if e.ty.promoted() == Ty::INT || to == Ty::ULONG => {
            to.int_ty().is_some_and(|t| t.fits(*v)) && (to != Ty::CHAR || *v <= 0x10FFFF)
        }
        Some(Const::Float(_)) => to == Ty::FLOAT,
        _ => false,
    }
}

fn cast_const(c: &Const, to: Ty) -> Option<Const> {
    Some(match (c, to.int_ty()) {
        (Const::Int(v), Some(t)) => Const::Int(t.wrap(*v)),
        (Const::Int(v), None) if to == Ty::DOUBLE => Const::Float(*v as f64),
        (Const::Int(v), None) if to == Ty::FLOAT => Const::Float((*v as f32) as f64),
        (Const::Float(v), None) if to == Ty::DOUBLE => Const::Float(*v),
        (Const::Float(v), None) if to == Ty::FLOAT => Const::Float((*v as f32) as f64),
        // Like Java: truncate, saturate at the ends of the range, and turn NaN into 0.
        (Const::Float(v), Some(t)) => {
            if t.bits >= 32 {
                Const::Int((*v as i128).clamp(t.min(), t.max()))
            } else {
                Const::Int(t.wrap((*v as i32) as i128))
            }
        }
        _ => return None,
    })
}

/// Computes `a op b` at compile time. `ty` is the type of the operands.
pub(crate) fn fold_binary(op: BinOp, a: &Const, b: &Const, ty: Ty) -> Option<Const> {
    use BinOp::*;
    match (a, b) {
        (Const::Int(a), Const::Int(b)) => {
            let (a, b) = (*a, *b);
            let t = ty.int_ty()?;
            let shift = (b & (t.bits as i128 - 1)) as u32;
            Some(match op {
                Eq => Const::Bool(a == b),
                Ne => Const::Bool(a != b),
                Lt => Const::Bool(a < b),
                Le => Const::Bool(a <= b),
                Gt => Const::Bool(a > b),
                Ge => Const::Bool(a >= b),
                _ => Const::Int(t.wrap(match op {
                    Add => a + b,
                    Sub => a - b,
                    Mul => a.wrapping_mul(b),
                    // Dividing by zero must fail when the program runs.
                    Div => a.checked_div(b)?,
                    Rem => a.checked_rem(b)?,
                    BitAnd => a & b,
                    BitOr => a | b,
                    BitXor => a ^ b,
                    Shl => a << shift,
                    Shr => a >> shift,
                    UShr => (a & ((1i128 << t.bits) - 1)) >> shift,
                    _ => return None,
                })),
            })
        }
        (Const::Float(a), Const::Float(b)) => {
            let (a, b) = (*a, *b);
            let round = |v: f64| Const::Float(if ty == Ty::FLOAT { (v as f32) as f64 } else { v });
            Some(match op {
                Eq => Const::Bool(a == b),
                Ne => Const::Bool(a != b),
                Lt => Const::Bool(a < b),
                Le => Const::Bool(a <= b),
                Gt => Const::Bool(a > b),
                Ge => Const::Bool(a >= b),
                Add => round(a + b),
                Sub => round(a - b),
                Mul => round(a * b),
                Div => round(a / b),
                Rem => round(a % b),
                _ => return None,
            })
        }
        (Const::Bool(a), Const::Bool(b)) => Some(Const::Bool(match op {
            Eq => a == b,
            Ne | BitXor => a != b,
            BitAnd => a & b,
            BitOr => a | b,
            _ => return None,
        })),
        (Const::Str(a), Const::Str(b)) => match op {
            Eq => Some(Const::Bool(a == b)),
            Ne => Some(Const::Bool(a != b)),
            _ => None,
        },
        _ => None,
    }
}
