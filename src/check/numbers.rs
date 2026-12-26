//! `bigint` and `decimal`, the numbers of any size: their literals, and casts from and to them.
//! Everything else about them is written in Eer, in `std/bigint.eer` and `std/decimal.eer`.

use super::resolve::Big;
use super::*;
use crate::ir::{Callee, Const, Expr, ExprKind};

impl Checker<'_> {
    /// Which number of any size a type is, whether it can be `null` or not.
    pub(crate) fn big_kind(&self, ty: Ty) -> Option<Big> {
        self.big_number(self.types.unboxed(ty).unwrap_or(ty))
    }

    /// Calls a function of `bigint` or `decimal` by its name, which only one of them has.
    fn call_big(&mut self, big: Big, name: &str, mut args: Vec<Expr>, span: Span) -> Expr {
        let id = match big {
            Big::Int => self.special.bigint,
            Big::Decimal => self.special.decimal,
        };
        let class = self.class_templates[id.unwrap().0 as usize].raw;
        let found = self.methods_named(class, Sym::new(name));
        let ret = self.signature(found[0]).ret;
        if !self.template(found[0]).is_static {
            // Methods of a struct take its address.
            let object = Expr { kind: ExprKind::Copy(Box::new(args[0].clone())), ..args[0].clone() };
            let (callee, object) = self.callee_on(object, found[0], Vec::new());
            args[0] = object;
            return Expr::new(ExprKind::Call(callee, args), ret, span);
        }
        let f = self.instance(found[0], Vec::new());
        Expr::new(ExprKind::Call(Callee::Func(f), args), ret, span)
    }

    /// A whole number of more than 64 bits.
    pub(crate) fn big_literal(&mut self, negative: bool, span: Span) -> Expr {
        let (digits, base) = self.sources.number_of(span);
        // The span starts with the sign.
        let digits = digits.trim_start_matches(['-', ' ', '\n', '\r', '\t']);
        let text = format!("{}{digits}", if negative { "-" } else { "" });
        let text = Expr::constant(Const::Str(Rc::from(text)), Ty::STRING, span);
        let base = Expr::constant(Const::Int(i128::from(base)), Ty::INT, span);
        self.call_big(Big::Int, "literal", vec![text, base], span)
    }

    /// The digits and the scale of `e`, if it is a number such as `0.1` that is about to become a
    /// `decimal`. It has to come from the source text, as the `double` is only close to it.
    pub(crate) fn decimal_literal(&self, e: &Expr, to: Ty) -> Option<(String, i32)> {
        let (Some(Const::Float(_)), Some(Big::Decimal)) = (e.as_const(), self.big_kind(to)) else {
            return None;
        };
        let text = self.sources.text_of(e.span).replace(['_', '(', ')', ' '], "").to_lowercase();
        let (sign, rest) = text.strip_prefix('-').map_or(("", &text[..]), |rest| ("-", rest));
        let rest = rest.strip_suffix('d').unwrap_or(rest);
        let (number, power) = rest.split_once('e').unwrap_or((rest, "0"));
        let (whole, part) = number.split_once('.').unwrap_or((number, ""));
        let digits = format!("{whole}{part}");
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let power: i32 = power.parse().ok()?;
        let mut digits = digits.trim_start_matches('0').to_string();
        let mut scale = part.len() as i32 - power;
        if digits.is_empty() {
            digits.push('0');
        } else if (-40..0).contains(&scale) {
            digits.push_str(&"0".repeat(-scale as usize));
            scale = 0;
        }
        Some((format!("{sign}{digits}"), scale))
    }

    pub(crate) fn make_decimal(&mut self, digits: &str, scale: i32, span: Span) -> Expr {
        let scale = Expr::constant(Const::Int(i128::from(scale)), Ty::INT, span);
        if let Ok(v) = digits.parse::<i64>() {
            let digits = Expr::constant(Const::Int(i128::from(v)), Ty::LONG, span);
            return self.call_big(Big::Decimal, "literal", vec![digits, scale], span);
        }
        let digits = Expr::constant(Const::Str(Rc::from(digits)), Ty::STRING, span);
        self.call_big(Big::Decimal, "longLiteral", vec![digits, scale], span)
    }

    /// `(int) big`, `(double) price`, `(decimal) x` and so on: casts that may lose something.
    pub(crate) fn cast_big(&mut self, value: &Expr, to: Ty, span: Span) -> Option<Expr> {
        let target = self.types.unboxed(to).unwrap_or(to);
        let (from, into) = (self.big_kind(value.ty), self.big_kind(target));
        let source = self.types.unboxed(value.ty).unwrap_or(value.ty);
        let result = match (from, into) {
            (Some(big), None) if target.is_numeric() => {
                let name = if target.is_floating() { "doubleValue" } else { "longValue" };
                let value = self.unbox(value.clone());
                let number = self.call_big(big, name, vec![value], span);
                self.cast_number(number, target)
            }
            (Some(Big::Decimal), Some(Big::Int)) => {
                let value = self.unbox(value.clone());
                self.call_big(Big::Decimal, "toBigInt", vec![value], span)
            }
            (None, Some(big)) if source.is_floating() => {
                if self.decimal_literal(value, to).is_some() {
                    return None; // This one is exact.
                }
                let value = self.unbox(value.clone());
                let value = self.cast_number(value, Ty::DOUBLE);
                self.call_big(big, "from", vec![value], span)
            }
            _ => return None,
        };
        Some(self.coerce(result, to))
    }
}
