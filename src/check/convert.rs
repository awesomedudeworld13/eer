//! Conversions between types, and arithmetic on constants.

use super::*;
use crate::ast::{BinOp, FuncKind};
use crate::ir::{Const, Expr, ExprKind, UnOp};

impl<'a> Checker<'a> {
    /// Converts `e` to `to` if that needs no cast; otherwise explains why not.
    pub(crate) fn coerce(&mut self, e: Expr, to: Ty) -> Expr {
        let span = e.span;
        match self.try_coerce(e, to) {
            Ok(e) => e,
            Err(e) => {
                self.mismatch(&e, to);
                Expr::error(span)
            }
        }
    }

    /// Whether `e` converts to `to` without a cast.
    pub(crate) fn can_coerce(&mut self, e: &Expr, to: Ty) -> bool {
        self.fits_as_it_is(e, to)
            || self.decimal_literal(e, to).is_some()
            || (to == Ty::STRING && self.may_be_string(e.ty))
            || self.implicit_constructor(e, to).is_some()
    }

    /// The constructor of the class `to` that takes `e`, if it is marked with `@Implicit`: then
    /// `Dual d = 1.5;` means `Dual d = new Dual(1.5);`.
    fn implicit_constructor(&mut self, e: &Expr, to: Ty) -> Option<(TemplateId, Ty)> {
        if e.ty == Ty::VOID || e.ty == Ty::NULL {
            return None;
        }
        let all = self.implicit_constructors(to);
        all.into_iter().find(|(_, param)| self.fits_as_it_is(e, *param))
    }

    /// The constructors marked with `@Implicit`, and what each takes.
    pub(crate) fn implicit_constructors(&mut self, to: Ty) -> Vec<(TemplateId, Ty)> {
        let to = self.types.unboxed(to).unwrap_or(to);
        let Some(c) = self.types.class_of(to) else { return Vec::new() };
        if self.types.is_open(to) || !self.class_template(c).ast.methods.iter().any(is_implicit) {
            return Vec::new();
        }
        let mut found = self.constructors(c);
        found.retain(|m| is_implicit(&self.template(*m).ast));
        found.into_iter().map(|m| (m, self.signature(m).params[0])).collect()
    }

    /// Calls a constructor marked with `@Implicit`.
    pub(crate) fn construct_implicitly(&mut self, m: TemplateId, param: Ty, e: Expr, to: Ty) -> Expr {
        let span = e.span;
        let class = self.types.class_of(self.types.unboxed(to).unwrap_or(to)).unwrap();
        let mut values = vec![None; self.signature(m).params.len()];
        values[0] = Some(self.coerce(e, param));
        let m = super::call::Matched { id: m, type_args: Vec::new(), values, ret: Ty::VOID, before: Vec::new() };
        let object = self.make_object(class, Some(m), None, span).unwrap_or_else(|| Expr::error(span));
        self.coerce(object, to)
    }

    fn fits_as_it_is(&mut self, e: &Expr, to: Ty) -> bool {
        let from = e.ty;
        if from == to || from.is_error() || to.is_error() {
            return true;
        }
        if from == Ty::VOID || to == Ty::VOID {
            return false;
        }
        if from.is_numeric() && to.is_numeric() {
            return from.widens_to(to) || constant_fits(e, to);
        }
        let from_prim = self.types.unboxed(from);
        if let (Some(prim), true) = (from_prim, self.types.is_value(to)) {
            // `Integer` to `int`, or to anything that an `int` converts to.
            return prim == to || prim.widens_to(to);
        }
        if let Some(prim) = self.types.unboxed(to) {
            if from.is_prim() {
                return from.widens_to(prim) || (prim.is_numeric() && constant_fits(e, prim));
            }
            // `this` in the class `Integer` is an object that holds an `int`.
            let is_wrapper = self.types.class_of(from).is_some_and(|c| self.wrapped(c) == Some(prim));
            return is_wrapper || from == Ty::NULL;
        }
        let is_held_pointer = self.types.is_ptr(from) && !self.types.is_ptr(to);
        if self.types.is_value(from) || from_prim.is_some() || is_held_pointer {
            let wrapper = self.wrapper(from_prim.unwrap_or(from));
            return match (wrapper, self.types.class_of(to)) {
                (Some(wrapper), Some(target)) => self.is_subclass(wrapper, target),
                _ => false,
            };
        }
        if self.converts(from, to) {
            return true;
        }
        match (self.types.class_of(from), self.types.class_of(to)) {
            (Some(a), Some(b)) => self.can_adapt(a, b),
            _ => false,
        }
    }

    /// Converts `e` to `to` if that needs no cast, or gives `e` back.
    pub(crate) fn try_coerce(&mut self, e: Expr, to: Ty) -> Result<Expr, Expr> {
        let (from, span) = (e.ty, e.span);
        if !self.fits_as_it_is(&e, to) {
            if let Some((digits, scale)) = self.decimal_literal(&e, to) {
                let value = self.make_decimal(&digits, scale, span);
                return Ok(self.coerce(value, to));
            }
            if to == Ty::STRING && self.may_be_string(from) {
                return Ok(self.as_string(e));
            }
            return match self.implicit_constructor(&e, to) {
                Some((m, param)) => Ok(self.construct_implicitly(m, param, e, to)),
                None => Err(e),
            };
        }
        if from == to || from.is_error() || to.is_error() || from == Ty::NULL {
            return Ok(Expr { ty: to, ..e });
        }
        if self.types.is_value(to) {
            let value = self.unbox(e);
            return Ok(self.cast_number(value, to));
        }
        if let Some(prim) = self.types.unboxed(to) {
            if !self.types.is_value(from) {
                if let Some(c) = self.types.class_of(from) {
                    self.members(c);
                }
                return Ok(Expr::new(ExprKind::Unbox(Box::new(e)), to, span));
            }
            let value = self.cast_number(e, prim);
            return Ok(Expr::new(ExprKind::Wrap(Box::new(value)), to, span));
        }
        let is_held_pointer = self.types.is_ptr(from) && !self.types.is_ptr(to);
        if self.types.is_value(from) || self.types.unboxed(from).is_some() || is_held_pointer {
            // An object that holds the value, for a type like `Object` or `Comparable`.
            let wrapper = self.wrapper(self.types.unboxed(from).unwrap_or(from)).unwrap();
            self.mark_live(wrapper);
            let ty = self.object_type(wrapper);
            let object = Expr::new(ExprKind::Box(Box::new(e)), ty, span);
            return Ok(self.upcast(object, to));
        }
        if self.converts(from, to) {
            self.note_array_upcast(from, to);
            if let (Some(_), Some(class)) = (self.types.elem(from), self.class_for(from)) {
                self.mark_live(class);
            }
            return Ok(self.upcast(e, to));
        }
        Ok(self.adapt_function(e, to))
    }

    /// Whether a value of type `from` can be used where `to` is expected without changing how
    /// it is stored, except that numbers may get larger.
    pub(crate) fn converts(&mut self, from: Ty, to: Ty) -> bool {
        if from == to || from.is_error() || to.is_error() || from.widens_to(to) {
            return true;
        }
        if from == Ty::NULL {
            return self.types.is_nullable(to);
        }
        if let (TyKind::Ptr(a, from_volatile), TyKind::Ptr(b, to_volatile)) =
            (self.types.kind(from), self.types.kind(to))
        {
            return (a == b || *b == Ty::VOID) && (*to_volatile || !from_volatile);
        }
        if !self.types.is_ref(from) || !self.types.is_ref(to) {
            return false;
        }
        match (self.types.elem(from), self.types.elem(to)) {
            // As in Java, a `Circle[]` can be used as a `Shape[]`.
            (Some(a), Some(b)) => self.types.is_ref(a) && self.types.is_ref(b) && self.converts(a, b),
            (None, Some(_)) => false,
            _ => match (self.class_for(from), self.class_for(to)) {
                (Some(a), Some(b)) => self.is_subclass(a, b),
                _ => false,
            },
        }
    }

    /// Remembers which arrays are used as arrays of a more general type. Storing something in
    /// one of those has to check that it fits.
    fn note_array_upcast(&mut self, from: Ty, to: Ty) {
        if let (Some(a), Some(b)) = (self.types.elem(from), self.types.elem(to)) {
            if a != b {
                // The check needs to know what belongs to each of them.
                for ty in [from, to, a, b] {
                    self.class_for(ty);
                }
                self.shared_elems.insert(b);
                self.note_array_upcast(a, b);
            }
        }
    }

    fn mismatch(&mut self, e: &Expr, to: Ty) {
        let (from, span) = (e.ty, e.span);
        let (f, t) = (self.show(from), self.show(to));
        if from == Ty::VOID {
            self.no_value(span, format!("this gives no value, but `{t}` is expected"));
            return;
        }
        let mut d = Diagnostic::error(span, format!("cannot use `{f}` as `{t}`"))
            .label(format!("expected `{t}`, found `{f}`"));
        let (from_prim, to_prim) =
            (self.types.unboxed(from).unwrap_or(from), self.types.unboxed(to).unwrap_or(to));
        let has_other_layout = matches!((self.types.elem(from), self.types.elem(to)), (Some(a), Some(b))
            if self.types.is_value(a) && self.types.is_ref(b) || self.types.unboxed(a).is_some() && b == Ty::OBJECT);
        if has_other_layout {
            let elem = self.types.elem(to).unwrap();
            let elem = self.show(elem);
            d = d.help(format!("its elements are stored as plain values, so copy them one by one into a `new {elem}[...]`"));
        } else if from_prim.is_numeric() && to_prim.is_numeric() {
            let p = self.show(to_prim);
            if let (Some(Const::Int(v)), Some(range)) = (e.as_const(), to_prim.int_ty()) {
                let max = if to_prim == Ty::CHAR { 0x10FFFF } else { range.max() };
                if !range.fits(*v) || *v > max {
                    d = Diagnostic::error(span, format!("`{v}` does not fit in `{t}`"))
                        .help(format!("`{t}` holds {} to {max}", range.min()));
                } else {
                    d = d.help(format!("write `({p}) value` if losing digits is fine"));
                }
            } else if from_prim.is_floating() && to_prim.is_integral() {
                d = d.help(format!("write `({p}) value` to drop the fraction"));
            } else {
                d = d.help(format!("write `({p}) value` if losing digits is fine"));
            }
        } else if let (Some(big), true) = (self.big_kind(from), to_prim.is_integral() || self.big_kind(to).is_some()) {
            let p = self.show(to_prim);
            d = d.help(match big {
                Big::Int => format!("write `({p}) value` if it is small enough"),
                Big::Decimal => format!("write `({p}) value` to drop the fraction"),
            });
        } else if let (Some(big), true) = (self.big_kind(to), from_prim.is_floating()) {
            d = d.help(match big {
                Big::Int => "write `(bigint) value` to drop the fraction".into(),
                Big::Decimal => "a `double` is not exact; write `(decimal) value` for the number that it prints".to_string(),
            });
        } else if from == Ty::STRING && self.big_kind(to).is_some() {
            let parse = if self.big_kind(to) == Some(Big::Int) { "toBigint" } else { "toDecimal" };
            d = d.help(format!("to read a number from text, write `text.{parse}()`"));
        } else if self.is_string(to) && from_prim.is_prim() {
            d = d.help("write `\"\" + value` to turn it into text");
        } else if to == Ty::STRING && from_prim.is_prim() {
            d = d.help("write `\"\" + value` to turn it into text");
        } else if (from == Ty::STRING || self.may_be_string(from)) && to_prim == Ty::CHAR {
            d = d.help("a single character stands in single quotes: 'a'").help("the first one of a text is `text[0]`");
        } else if (from == Ty::STRING || self.may_be_string(from)) && to_prim.is_numeric() {
            let parse = match to_prim {
                Ty::INT => "text.toInt()",
                Ty::LONG => "text.toLong()",
                _ => "text.toDouble()",
            };
            d = d.help(format!("to read a number from text, write `{parse}`"));
        } else if to == Ty::BOOL && from.is_numeric() {
            d = d.help("compare it with a number: `value != 0`");
        } else if to == Ty::BOOL && self.types.is_ptr(from) {
            d = d.help("compare it with `null`: `pointer != null`");
        } else if self.types.is_ptr(to) && (self.types.is_ptr(from) || from.is_integral()) {
            d = d.help(format!("in `unsafe` code, `({t}) value` treats it as one"));
        } else if from == Ty::BOOL && to_prim.is_numeric() {
            d = d.help("write `value ? 1 : 0`");
        } else if from == Ty::NULL {
            d = Diagnostic::error(span, format!("`{t}` is never `null`"));
            if self.is_string(to) {
                d = d.help("the empty text is `\"\"`; a `String` can also be `null`");
            } else if self.types.is_value(to) {
                let nullable = self.types.nullable(to);
                d = d.help(format!("`{}` can also be `null`", self.show(nullable)));
            }
        } else if self.converts(to, from) || self.is_held_by(to_prim, from) {
            d = d.help(format!("if you know that it is one, write `({t}) value`"));
        } else {
            for (outer, inner) in [(from, to), (to, from)] {
                let elem = self.types.elem(outer);
                if elem == Some(inner) {
                    let word = if outer == from { "take one element with `[i]`" } else { "put it in braces: `{value}`" };
                    d = d.help(word);
                }
            }
            let (a, b) = (self.types.class_of(from), self.types.class_of(to));
            if let (Some(a), Some(b)) = (a, b) {
                let same = self.super_instance(a, self.class(b).template);
                if let Some(same) = same {
                    let (have, need) = (self.class(same).args.clone(), self.class(b).args.clone());
                    let differs = have.iter().zip(&need).find(|(x, y)| x != y);
                    if let Some((x, y)) = differs {
                        let is_any = self.types.is_any(*y);
                        let (x, y) = (self.show(*x), self.show(*y));
                        if is_any {
                            d = d.help(format!("`{x}` does not fit `{y}`"));
                            return self.report(d);
                        }
                        d = d.help(format!("the types between `<` and `>` must be equal: `{x}` is not `{y}`"));
                    } else if same != b && self.class_template(b).is_inner && self.class(b).outer != self.class(same).outer {
                        // `Tree.Node`, which leaves out what the tree is made of.
                        let have = self.show(self.class(same).ty);
                        if have != t {
                            d = d.help(format!("write the type as `{have}`"));
                        }
                    }
                }
            }
        }
        self.report(d);
    }

    /// Converts between number types, as a cast does.
    pub(crate) fn cast_number(&mut self, e: Expr, to: Ty) -> Expr {
        if e.ty == to {
            return e;
        }
        // Java's `char` has 16 bits. Here it holds any character.
        if to == Ty::CHAR && e.ty != Ty::USHORT && self.files[self.env.file].is_java {
            let e = self.cast_number(e, Ty::USHORT);
            return self.cast_number(e, to);
        }
        if let Some(c) = e.as_const() {
            if let Some(c) = cast_const(c, to) {
                return Expr::constant(c, to, e.span);
            }
        }
        let span = e.span;
        Expr::new(ExprKind::Cast(Box::new(e)), to, span)
    }

    /// `(type) e`, where the type is more specific than that of `e`: checked when it runs.
    pub(crate) fn downcast(&mut self, e: Expr, to: Ty) -> Expr {
        let span = e.span;
        let Some(class) = self.class_for(to) else { return Expr::error(span) };
        let ty = self.object_type(class);
        let object = Expr::new(ExprKind::Downcast(Box::new(e)), ty, span);
        let value = self.types.unboxed(to).unwrap_or(to);
        if !self.types.is_value(value) {
            return self.coerce(object, to);
        }
        // The object holds the value; it can still be `null`.
        let boxed = self.types.boxed(value);
        let boxed = self.coerce(object, boxed);
        self.coerce(boxed, to)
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

fn is_implicit(f: &std::rc::Rc<ast::FuncDecl>) -> bool {
    f.kind == FuncKind::Constructor
        && f.mods.attr("Implicit").is_some()
        && !f.params.is_empty()
        && f.params[1..].iter().all(|p| p.default.is_some())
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
            if t.bits >= 32 && to != Ty::CHAR {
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
