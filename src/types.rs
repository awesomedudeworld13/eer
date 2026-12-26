//! Types. Each distinct type is stored once, so comparing two types compares two integers.

use crate::ast::{BinOp, Prim};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ty(pub u32);

/// A class, struct, interface, enum or record with its type arguments filled in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassId(pub u32);

impl ClassId {
    pub const OBJECT: ClassId = ClassId(0);
    pub const STRING: ClassId = ClassId(1);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IntTy {
    pub bits: u8,
    pub signed: bool,
}

impl IntTy {
    pub fn min(self) -> i128 {
        if self.signed {
            -(1i128 << (self.bits - 1))
        } else {
            0
        }
    }

    pub fn max(self) -> i128 {
        if self.signed {
            (1i128 << (self.bits - 1)) - 1
        } else {
            (1i128 << self.bits) - 1
        }
    }

    pub fn fits(self, v: i128) -> bool {
        v >= self.min() && v <= self.max()
    }

    /// Keeps the low bits, as the hardware does on overflow.
    pub fn wrap(self, v: i128) -> i128 {
        let m = v & ((1i128 << self.bits) - 1);
        if self.signed && m > self.max() {
            m - (1i128 << self.bits)
        } else {
            m
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TyKind {
    /// Stands in after an error was reported, so that one mistake gives one message.
    Error,
    Void,
    /// The type of `null`.
    Null,
    Bool,
    /// One Unicode character, stored in 32 bits.
    Char,
    Int(IntTy),
    Float,
    Double,
    /// A reference to an object.
    Class(ClassId),
    /// A value stored in place.
    Struct(ClassId),
    Array(Ty),
    /// `Integer` and friends, and `Nullable<Point>` for a struct: a value or `null`, stored in
    /// place.
    Boxed(Ty),
    /// `Nullable<T>`, which is `Integer` if `T` is `int` and `T` itself if that is a class.
    /// Only used while `T` is still being worked out.
    Nullable(Ty),
    /// The second part is true for `volatile T*`.
    Ptr(Ty, bool),
    /// `T name[n]`: n values stored in place.
    Fixed(Ty, u32),
    /// A type argument that is still being worked out.
    Infer(u32),
    /// `?`, `? extends Shape` or `? super Circle` between `<` and `>`. Only the type argument of
    /// a class or interface can be one. No object has such a class: it stands for all classes
    /// whose own type argument fits.
    Any { bound: Ty, is_super: bool },
}

impl Ty {
    pub const ERROR: Ty = Ty(0);
    pub const VOID: Ty = Ty(1);
    pub const NULL: Ty = Ty(2);
    pub const BOOL: Ty = Ty(3);
    pub const CHAR: Ty = Ty(4);
    pub const BYTE: Ty = Ty(5);
    pub const SHORT: Ty = Ty(6);
    pub const INT: Ty = Ty(7);
    pub const LONG: Ty = Ty(8);
    pub const UBYTE: Ty = Ty(9);
    pub const USHORT: Ty = Ty(10);
    pub const UINT: Ty = Ty(11);
    pub const ULONG: Ty = Ty(12);
    pub const FLOAT: Ty = Ty(13);
    pub const DOUBLE: Ty = Ty(14);
    /// The standard library declares these two classes first.
    pub const OBJECT: Ty = Ty(15);
    pub const STRING: Ty = Ty(16);

    pub fn from_prim(p: Prim) -> Ty {
        match p {
            Prim::Void => Ty::VOID,
            Prim::Boolean => Ty::BOOL,
            Prim::Char => Ty::CHAR,
            Prim::Byte => Ty::BYTE,
            Prim::Short => Ty::SHORT,
            Prim::Int => Ty::INT,
            Prim::Long => Ty::LONG,
            Prim::Ubyte => Ty::UBYTE,
            Prim::Ushort => Ty::USHORT,
            Prim::Uint => Ty::UINT,
            Prim::Ulong => Ty::ULONG,
            Prim::Float => Ty::FLOAT,
            Prim::Double => Ty::DOUBLE,
        }
    }

    pub fn is_error(self) -> bool {
        self == Ty::ERROR
    }

    /// The name of a primitive type.
    pub fn prim_name(self) -> Option<&'static str> {
        Some(match self {
            Ty::VOID => "void",
            Ty::NULL => "null",
            Ty::BOOL => "boolean",
            Ty::CHAR => "char",
            Ty::BYTE => "byte",
            Ty::SHORT => "short",
            Ty::INT => "int",
            Ty::LONG => "long",
            Ty::UBYTE => "ubyte",
            Ty::USHORT => "ushort",
            Ty::UINT => "uint",
            Ty::ULONG => "ulong",
            Ty::FLOAT => "float",
            Ty::DOUBLE => "double",
            _ => return None,
        })
    }

    /// The range of an integer type or `char`.
    pub fn int_ty(self) -> Option<IntTy> {
        let (bits, signed) = match self {
            Ty::BYTE => (8, true),
            Ty::SHORT => (16, true),
            Ty::INT => (32, true),
            Ty::LONG => (64, true),
            Ty::UBYTE => (8, false),
            Ty::USHORT => (16, false),
            Ty::UINT | Ty::CHAR => (32, false),
            Ty::ULONG => (64, false),
            _ => return None,
        };
        Some(IntTy { bits, signed })
    }

    pub fn is_integral(self) -> bool {
        self.int_ty().is_some()
    }

    pub fn is_floating(self) -> bool {
        self == Ty::FLOAT || self == Ty::DOUBLE
    }

    /// Any type that arithmetic works on. As in Java, `char` is one of them.
    pub fn is_numeric(self) -> bool {
        self.is_integral() || self.is_floating()
    }

    pub fn is_prim(self) -> bool {
        self.is_numeric() || self == Ty::BOOL
    }

    /// True if every value of `self` converts to `to` without a cast.
    pub fn widens_to(self, to: Ty) -> bool {
        if self == to {
            return true;
        }
        if to == Ty::CHAR {
            return false;
        }
        // Every Unicode character is below 2^21, so any 32-bit type holds it.
        if self == Ty::CHAR {
            return to.is_floating() || to.int_ty().is_some_and(|t| t.bits >= 32);
        }
        match (self.int_ty(), to.int_ty()) {
            (Some(a), Some(b)) => a.min() >= b.min() && a.max() <= b.max(),
            // Like Java, allow whole numbers to become floating point even if digits are lost.
            (Some(_), None) => to.is_floating(),
            (None, None) => self == Ty::FLOAT && to == Ty::DOUBLE,
            _ => false,
        }
    }

    /// Arithmetic on anything smaller than `int` happens in `int`.
    pub fn promoted(self) -> Ty {
        match self {
            Ty::BYTE | Ty::SHORT | Ty::UBYTE | Ty::USHORT | Ty::CHAR => Ty::INT,
            _ => self,
        }
    }
}

/// The type in which `a op b` is computed, or `None` if the operands do not mix.
pub fn arithmetic_type(a: Ty, b: Ty, op: BinOp) -> Option<Ty> {
    if !a.is_numeric() || !b.is_numeric() {
        return None;
    }
    if op.is_shift() {
        return if a.is_integral() && b.is_integral() { Some(a.promoted()) } else { None };
    }
    if a == Ty::DOUBLE || b == Ty::DOUBLE {
        return Some(Ty::DOUBLE);
    }
    if a == Ty::FLOAT || b == Ty::FLOAT {
        return Some(Ty::FLOAT);
    }
    let (a, b) = (a.promoted(), b.promoted());
    match (a, b) {
        _ if a == b => Some(a),
        (Ty::ULONG, Ty::UINT) | (Ty::UINT, Ty::ULONG) => Some(Ty::ULONG),
        // A signed number has no safe common type with `ulong`.
        (Ty::ULONG, _) | (_, Ty::ULONG) => None,
        // `long` holds every `int` and every `uint`.
        _ => Some(Ty::LONG),
    }
}

pub struct Types {
    kinds: Vec<TyKind>,
    map: HashMap<TyKind, Ty>,
    /// Types that mention a type argument which is still being worked out.
    /// How many type parameters each type leaves open: one more than the highest it mentions.
    open: Vec<u32>,
}

impl Types {
    pub fn new() -> Types {
        let int = |bits, signed| TyKind::Int(IntTy { bits, signed });
        let mut t = Types { kinds: Vec::new(), map: HashMap::new(), open: Vec::new() };
        // The order matches the constants in `impl Ty`.
        for kind in [
            TyKind::Error,
            TyKind::Void,
            TyKind::Null,
            TyKind::Bool,
            TyKind::Char,
            int(8, true),
            int(16, true),
            int(32, true),
            int(64, true),
            int(8, false),
            int(16, false),
            int(32, false),
            int(64, false),
            TyKind::Float,
            TyKind::Double,
            TyKind::Class(ClassId::OBJECT),
            TyKind::Class(ClassId::STRING),
        ] {
            t.intern(kind);
        }
        t
    }

    pub fn intern(&mut self, kind: TyKind) -> Ty {
        if let Some(&t) = self.map.get(&kind) {
            return t;
        }
        let open = match &kind {
            TyKind::Infer(i) => i + 1,
            TyKind::Array(t)
            | TyKind::Ptr(t, _)
            | TyKind::Fixed(t, _)
            | TyKind::Boxed(t)
            | TyKind::Nullable(t)
            | TyKind::Any { bound: t, .. } => self.open[t.0 as usize],
            _ => 0,
        };
        self.add(kind, open)
    }

    fn add(&mut self, kind: TyKind, open: u32) -> Ty {
        let t = Ty(self.kinds.len() as u32);
        self.kinds.push(kind.clone());
        self.map.insert(kind, t);
        self.open.push(open);
        t
    }

    /// The type of a class. `open` is the most that one of its type arguments leaves open.
    pub fn class(&mut self, kind: TyKind, open: u32) -> Ty {
        match self.map.get(&kind) {
            Some(&t) => t,
            None => self.add(kind, open),
        }
    }

    pub fn is_open(&self, t: Ty) -> bool {
        self.open[t.0 as usize] > 0
    }

    pub fn open_count(&self, t: Ty) -> usize {
        self.open[t.0 as usize] as usize
    }

    pub fn kind(&self, t: Ty) -> &TyKind {
        &self.kinds[t.0 as usize]
    }

    pub fn array(&mut self, elem: Ty) -> Ty {
        self.intern(TyKind::Array(elem))
    }

    pub fn ptr(&mut self, elem: Ty, volatile: bool) -> Ty {
        self.intern(TyKind::Ptr(elem, volatile))
    }

    pub fn infer(&mut self, n: usize) -> Ty {
        self.intern(TyKind::Infer(n as u32))
    }

    /// The nullable type for a primitive one or a struct: `Integer` for `int`.
    pub fn boxed(&mut self, value: Ty) -> Ty {
        self.intern(TyKind::Boxed(value))
    }

    /// References to the objects of a class. For a struct, these are the ones that hold a copy
    /// of it where an object is needed.
    pub fn object(&mut self, class: ClassId, open: u32) -> Ty {
        self.class(TyKind::Class(class), open)
    }

    pub fn boxed_if_prim(&mut self, t: Ty) -> Ty {
        if t.is_prim() {
            self.boxed(t)
        } else {
            t
        }
    }

    /// The type that holds every value of `t` and `null`.
    pub fn nullable(&mut self, t: Ty) -> Ty {
        if self.is_value(t) {
            self.boxed(t)
        } else if matches!(self.kind(t), TyKind::Infer(_)) {
            self.intern(TyKind::Nullable(t))
        } else {
            t
        }
    }

    /// The primitive type or struct inside `Integer` and friends.
    pub fn unboxed(&self, t: Ty) -> Option<Ty> {
        match self.kind(t) {
            TyKind::Boxed(p) => Some(*p),
            _ => None,
        }
    }

    pub fn elem(&self, t: Ty) -> Option<Ty> {
        match self.kind(t) {
            TyKind::Array(e) => Some(*e),
            _ => None,
        }
    }

    /// The type and number of the elements of an array that is stored in place.
    pub fn fixed(&self, t: Ty) -> Option<(Ty, u32)> {
        match self.kind(t) {
            TyKind::Fixed(e, n) => Some((*e, *n)),
            _ => None,
        }
    }

    pub fn class_of(&self, t: Ty) -> Option<ClassId> {
        match self.kind(t) {
            TyKind::Class(c) | TyKind::Struct(c) => Some(*c),
            _ => None,
        }
    }

    pub fn is_struct(&self, t: Ty) -> bool {
        matches!(self.kind(t), TyKind::Struct(_))
    }

    /// True for types whose values are never `null` and only become objects when they have to:
    /// primitive types and structs.
    pub fn is_value(&self, t: Ty) -> bool {
        t.is_prim() || self.is_struct(t)
    }

    /// True for values that need an object to hold them where an object is expected.
    pub fn needs_holder(&self, t: Ty) -> bool {
        self.is_value(t) || self.is_ptr(t)
    }

    /// True for types whose values are references to objects.
    pub fn is_ref(&self, t: Ty) -> bool {
        matches!(self.kind(t), TyKind::Null | TyKind::Class(_) | TyKind::Array(_))
    }

    pub fn is_nullable(&self, t: Ty) -> bool {
        self.is_ref(t) || matches!(self.kind(t), TyKind::Ptr(..) | TyKind::Boxed(_))
    }

    pub fn is_any(&self, t: Ty) -> bool {
        matches!(self.kind(t), TyKind::Any { .. })
    }

    /// The type that values have if all that is known is a type argument like `? extends Shape`.
    /// Other types stay as they are.
    pub fn plain(&self, t: Ty) -> Ty {
        match self.kind(t) {
            TyKind::Any { is_super: true, .. } => Ty::OBJECT,
            TyKind::Any { bound, .. } => *bound,
            _ => t,
        }
    }

    pub fn any(&mut self, bound: Ty, is_super: bool) -> Ty {
        self.intern(TyKind::Any { bound, is_super })
    }

    pub fn is_ptr(&self, t: Ty) -> bool {
        matches!(self.kind(t), TyKind::Ptr(..))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_the_table() {
        let t = Types::new();
        assert_eq!(*t.kind(Ty::ERROR), TyKind::Error);
        assert_eq!(*t.kind(Ty::CHAR), TyKind::Char);
        assert_eq!(*t.kind(Ty::INT), TyKind::Int(IntTy { bits: 32, signed: true }));
        assert_eq!(*t.kind(Ty::ULONG), TyKind::Int(IntTy { bits: 64, signed: false }));
        assert_eq!(*t.kind(Ty::DOUBLE), TyKind::Double);
        assert_eq!(*t.kind(Ty::STRING), TyKind::Class(ClassId::STRING));
    }

    #[test]
    fn widening_follows_java() {
        assert!(Ty::BYTE.widens_to(Ty::INT));
        assert!(Ty::CHAR.widens_to(Ty::INT));
        assert!(!Ty::CHAR.widens_to(Ty::SHORT));
        assert!(Ty::INT.widens_to(Ty::DOUBLE));
        assert!(Ty::LONG.widens_to(Ty::FLOAT));
        assert!(!Ty::LONG.widens_to(Ty::INT));
        assert!(!Ty::DOUBLE.widens_to(Ty::FLOAT));
        assert!(!Ty::INT.widens_to(Ty::CHAR));
        assert!(!Ty::INT.widens_to(Ty::UINT));
        assert!(Ty::UINT.widens_to(Ty::LONG));
    }

    #[test]
    fn mixed_arithmetic() {
        let add = |a, b| arithmetic_type(a, b, BinOp::Add);
        assert_eq!(add(Ty::BYTE, Ty::BYTE), Some(Ty::INT));
        assert_eq!(add(Ty::CHAR, Ty::INT), Some(Ty::INT));
        assert_eq!(add(Ty::INT, Ty::LONG), Some(Ty::LONG));
        assert_eq!(add(Ty::UINT, Ty::INT), Some(Ty::LONG));
        assert_eq!(add(Ty::ULONG, Ty::INT), None);
        assert_eq!(add(Ty::LONG, Ty::FLOAT), Some(Ty::FLOAT));
        assert_eq!(arithmetic_type(Ty::INT, Ty::LONG, BinOp::Shl), Some(Ty::INT));
    }

    #[test]
    fn wrapping() {
        let int = Ty::INT.int_ty().unwrap();
        assert_eq!(int.wrap(1 << 31), -(1 << 31));
        assert_eq!(Ty::UBYTE.int_ty().unwrap().wrap(-1), 255);
    }
}
