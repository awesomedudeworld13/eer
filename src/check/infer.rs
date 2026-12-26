//! Working out the type arguments of generic functions and classes.

use super::*;

/// What is known about one type argument while a call is checked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Bound {
    Unknown,
    /// Something is needed that takes this type, so the type or a more specific one will do.
    AtMost(Ty),
    /// Something of this type was passed, but a more general type would do as well.
    AtLeast(Ty),
    /// It appears inside another type, as in `List<int>`, so it can be nothing else.
    Exactly(Ty),
}

impl Bound {
    pub fn ty(self) -> Option<Ty> {
        match self {
            Bound::Unknown => None,
            Bound::AtMost(t) | Bound::AtLeast(t) | Bound::Exactly(t) => Some(t),
        }
    }
}

pub(crate) fn known(bounds: &[Bound]) -> Vec<Option<Ty>> {
    bounds.iter().map(|b| b.ty()).collect()
}

impl<'a> Checker<'a> {
    /// Fills in the type arguments that are known.
    pub(crate) fn subst(&mut self, t: Ty, known: &[Option<Ty>]) -> Ty {
        if !self.types.is_open(t) {
            return t;
        }
        match self.types.kind(t).clone() {
            TyKind::Infer(i) => {
                let t = known.get(i as usize).copied().flatten().unwrap_or(t);
                self.types.plain(t)
            }
            TyKind::Nullable(t) | TyKind::Boxed(t) => {
                let t = self.subst(t, known);
                self.types.nullable(t)
            }
            TyKind::Array(e) => {
                let e = self.subst(e, known);
                self.types.array(e)
            }
            TyKind::Ptr(e, volatile) => {
                let e = self.subst(e, known);
                self.types.ptr(e, volatile)
            }
            TyKind::Class(c) | TyKind::Struct(c) => {
                let class = self.class(c);
                let (template, outer, args) = (class.template, class.outer, class.args.clone());
                let is_struct = class.kind == ClassKind::Struct;
                let mut filled = Vec::new();
                for a in args {
                    let a = self.subst_arg(a, known);
                    filled.push(if is_struct { self.types.plain(a) } else { a });
                }
                let args = filled;
                let outer = outer.map(|o| {
                    let ty = self.class(o).ty;
                    let ty = self.subst(ty, known);
                    self.types.class_of(ty).unwrap_or(o)
                });
                let c = self.instantiate(template, outer, args);
                self.class(c).ty
            }
            _ => t,
        }
    }

    /// The same for a type argument, which can be a wildcard.
    fn subst_arg(&mut self, a: Ty, known: &[Option<Ty>]) -> Ty {
        let of = |c: &Self, t: Ty| match *c.types.kind(t) {
            TyKind::Infer(i) => known.get(i as usize).copied().flatten(),
            _ => None,
        };
        if let Some(t) = of(self, a) {
            return t;
        }
        if let TyKind::Any { bound, is_super } = *self.types.kind(a) {
            let t = self.subst(bound, known);
            return match self.uses_any(bound, known) {
                true if is_super => self.types.any(Ty::OBJECT, false),
                _ => self.types.any(t, is_super),
            };
        }
        let t = self.subst(a, known);
        if t != a && self.uses_any(a, known) { self.around_any(t) } else { t }
    }

    /// Whether a wildcard is filled in for one of the type parameters in `t`.
    fn uses_any(&self, t: Ty, known: &[Option<Ty>]) -> bool {
        if !self.types.is_open(t) || !known.iter().flatten().any(|k| self.types.is_any(*k)) {
            return false;
        }
        match self.types.kind(t) {
            TyKind::Infer(i) => known.get(*i as usize).copied().flatten().is_some_and(|k| self.types.is_any(k)),
            TyKind::Nullable(t) | TyKind::Boxed(t) | TyKind::Array(t) | TyKind::Ptr(t, _) => {
                self.uses_any(*t, known)
            }
            TyKind::Any { bound, .. } => self.uses_any(*bound, known),
            TyKind::Class(c) | TyKind::Struct(c) => {
                self.class(*c).args.iter().any(|a| self.uses_any(*a, known))
            }
            _ => false,
        }
    }

    /// Matches the type of a parameter with the type of what is passed for it.
    pub(crate) fn unify(&mut self, param: Ty, actual: Ty, bounds: &mut [Bound]) {
        if !self.types.is_open(param) || actual.is_error() || actual == Ty::VOID {
            return;
        }
        let actual = self.types.plain(actual);
        match self.types.kind(param).clone() {
            TyKind::Infer(i) => {
                let Some(old) = bounds.get(i as usize).copied() else { return };
                if actual == Ty::NULL {
                    return;
                }
                bounds[i as usize] = match old {
                    // Type arguments are classes in Java, so an `int` makes it `Integer`.
                    Bound::Unknown | Bound::AtMost(_) => Bound::AtLeast(self.types.boxed_if_prim(actual)),
                    Bound::AtLeast(old) => {
                        let actual = self.types.boxed_if_prim(actual);
                        Bound::AtLeast(self.common_supertype(old, actual).unwrap_or(old))
                    }
                    exact => exact,
                };
            }
            TyKind::Nullable(t) | TyKind::Boxed(t) => {
                let actual = self.types.unboxed(actual).unwrap_or(actual);
                self.unify(t, actual, bounds);
            }
            TyKind::Array(e) => {
                if let Some(actual) = self.types.elem(actual) {
                    self.unify_exactly(e, actual, bounds);
                }
            }
            TyKind::Ptr(e, _) => {
                if let TyKind::Ptr(actual, _) = *self.types.kind(actual) {
                    self.unify_exactly(e, actual, bounds);
                }
            }
            TyKind::Class(c) | TyKind::Struct(c) => {
                let template = self.class(c).template;
                let Some(actual) = self.class_for(actual) else { return };
                let Some(found) = self.super_instance(actual, template) else {
                    self.unify_functions(c, actual, bounds);
                    return;
                };
                self.unify_args(c, found, bounds);
            }
            _ => {}
        }
    }

    pub(crate) fn unify_args(&mut self, param: ClassId, actual: ClassId, bounds: &mut [Bound]) {
        let params = self.class(param).args.clone();
        let args = self.class(actual).args.clone();
        for (p, a) in params.into_iter().zip(args) {
            self.unify_exactly(p, a, bounds);
        }
        if let (Some(p), Some(a)) = (self.class(param).outer, self.class(actual).outer) {
            if p != a {
                self.unify_args(p, a, bounds);
            }
        }
    }

    /// Matches types inside other types, where they have to be equal.
    pub(crate) fn unify_exactly(&mut self, param: Ty, actual: Ty, bounds: &mut [Bound]) {
        if !self.types.is_open(param) || actual.is_error() {
            return;
        }
        // `List<T>` gets a `List<?>`: then `T` is the unknown type itself.
        let whole = actual;
        let actual = self.types.plain(actual);
        match (self.types.kind(param).clone(), self.types.kind(actual).clone()) {
            (TyKind::Any { bound, .. }, _) => self.unify_exactly(bound, actual, bounds),
            (TyKind::Infer(i), _) => {
                if let Some(b) = bounds.get_mut(i as usize) {
                    if !matches!(b, Bound::Exactly(_)) {
                        *b = Bound::Exactly(whole);
                    }
                }
            }
            (TyKind::Nullable(p) | TyKind::Boxed(p), _) => {
                let actual = self.types.unboxed(actual).unwrap_or(actual);
                self.unify_exactly(p, actual, bounds);
            }
            (TyKind::Array(p), TyKind::Array(a)) => self.unify_exactly(p, a, bounds),
            (TyKind::Ptr(p, _), TyKind::Ptr(a, _)) => self.unify_exactly(p, a, bounds),
            (TyKind::Class(p), TyKind::Class(a)) | (TyKind::Struct(p), TyKind::Struct(a)) => {
                if self.class(p).template == self.class(a).template {
                    self.unify_args(p, a, bounds);
                } else if let Some(a) = self.super_instance(a, self.class(p).template) {
                    self.unify_args(p, a, bounds);
                }
            }
            _ => {}
        }
    }

    /// Uses what is known about some type parameters for others that they are tied to, as in
    /// `Predicate<? super T>`.
    pub(crate) fn relate(&mut self, relations: &[Relation], bounds: &mut [Bound]) {
        // One can lead to the next.
        for _ in 0..relations.len().min(3) {
            for r in relations {
                let Some(ty) = bounds.get(r.param).and_then(|b| b.ty()) else { continue };
                if !r.is_super {
                    self.unify(r.of, ty, bounds);
                    continue;
                }
                let ty = match *self.types.kind(ty) {
                    TyKind::Any { is_super: false, .. } => continue,
                    TyKind::Any { bound, .. } => bound,
                    _ => ty,
                };
                let TyKind::Infer(i) = *self.types.kind(r.of) else { continue };
                match bounds[i as usize] {
                    Bound::Unknown => bounds[i as usize] = Bound::AtMost(ty),
                    Bound::AtMost(old) if old != ty && self.converts(ty, old) => {
                        bounds[i as usize] = Bound::AtMost(ty);
                    }
                    _ => {}
                }
            }
        }
    }

    /// A function value passed for another kind of function, such as `(int) -> int` for a
    /// `Function<A, B>`: their parameters and results have to match.
    fn unify_functions(&mut self, param: ClassId, actual: ClassId, bounds: &mut [Bound]) {
        let (Some(p), Some(a)) = (self.function_of(param), self.function_of(actual)) else { return };
        if p.params.len() != a.params.len() {
            return;
        }
        for (p, a) in p.params.iter().zip(&a.params) {
            self.unify(*p, *a, bounds);
        }
        self.unify(p.ret, a.ret, bounds);
    }

    /// Uses the type that the surroundings of a call expect of its result.
    ///
    /// Only what stands inside a class counts at first: in `List<int> xs = List.of(1, 2)` it
    /// says that the elements are `int`, but `double d = max(1, 2)` compares two `int`s.
    pub(crate) fn unify_result(&mut self, ret: Ty, want: Ty, bounds: &mut [Bound], late: bool) {
        if want.is_error() || want == Ty::VOID || !self.types.is_open(ret) {
            return;
        }
        match self.types.kind(ret).clone() {
            TyKind::Infer(i) => {
                if late && bounds.get(i as usize) == Some(&Bound::Unknown) {
                    bounds[i as usize] = Bound::AtLeast(self.types.boxed_if_prim(want));
                }
            }
            TyKind::Nullable(t) => self.unify_result(t, want, bounds, late),
            TyKind::Boxed(t) => {
                let want = self.types.unboxed(want).unwrap_or(want);
                self.unify_result(t, want, bounds, late);
            }
            TyKind::Array(r) => {
                if let Some(w) = self.types.elem(want) {
                    self.unify_exactly(r, w, bounds);
                }
            }
            TyKind::Class(r) | TyKind::Struct(r) => {
                // `Collection<int> c = new ArrayList<>()`: look at `ArrayList` as a `Collection`.
                let Some(w) = self.types.class_of(want) else { return };
                if let Some(r) = self.super_instance(r, self.class(w).template) {
                    self.unify_wanted(r, w, bounds, late);
                }
            }
            _ => {}
        }
    }

    /// `List<? extends Shape> shapes = List.of(circle)` leaves open what is in the list. Only if
    /// nothing else tells, it is a `List<Shape>`.
    fn unify_wanted(&mut self, ret: ClassId, want: ClassId, bounds: &mut [Bound], late: bool) {
        if !self.class(want).has_any {
            return self.unify_args(ret, want, bounds);
        }
        let params = self.class(ret).args.clone();
        for (p, a) in params.into_iter().zip(self.class(want).args.clone()) {
            match (self.types.kind(p).clone(), self.types.kind(a).clone()) {
                (TyKind::Infer(i), TyKind::Any { bound, .. }) => {
                    if late && bounds.get(i as usize) == Some(&Bound::Unknown) {
                        bounds[i as usize] = Bound::AtLeast(self.types.boxed_if_prim(bound));
                    }
                }
                _ => self.unify_exactly(p, a, bounds),
            }
        }
    }

    /// The most specific type that values of both types have.
    pub(crate) fn common_supertype(&mut self, a: Ty, b: Ty) -> Option<Ty> {
        if a == b || self.converts(b, a) {
            return Some(a);
        }
        if self.converts(a, b) {
            return Some(b);
        }
        if a == Ty::NULL || b == Ty::NULL {
            let other = if a == Ty::NULL { b } else { a };
            return (other != Ty::VOID).then(|| self.types.nullable(other));
        }
        let value = |c: &Self, t: Ty| c.types.unboxed(t).unwrap_or(t);
        if value(self, a) == value(self, b) {
            return Some(self.types.nullable(value(self, a)));
        }
        // Any number that is not exact would be an error later, which is better than an `Object`.
        for (big, other) in [(a, b), (b, a)] {
            let fits = |c: &Self, t: Ty| match c.big_kind(big) {
                Some(Big::Int) => value(c, t).is_integral(),
                Some(Big::Decimal) => value(c, t).is_numeric() || c.big_kind(t) == Some(Big::Int),
                None => false,
            };
            if value(self, other) != Ty::CHAR && fits(self, other) {
                let is_nullable = self.types.unboxed(a).is_some() || self.types.unboxed(b).is_some();
                return Some(if is_nullable { self.types.nullable(value(self, big)) } else { big });
            }
        }
        let (a, b) = (self.class_for(a)?, self.class_for(b)?);
        let above: Vec<ClassId> = self.supertypes(b).to_vec();
        let shared: Vec<ClassId> = self.supertypes(a).iter().copied().filter(|c| above.contains(c)).collect();
        // A class says more than an interface, except for `Object`, which says nothing, and the
        // parents that all enums and records have.
        let is_general = |c: &ClassId| {
            *c == ClassId::OBJECT || Some(self.class(*c).template) == self.special.record
        };
        let is_interface = |c: &ClassId| self.class(*c).kind == ClassKind::Interface;
        let class = shared.iter().find(|c| !is_interface(c) && !is_general(c));
        let best = class.or_else(|| shared.iter().find(|c| !is_general(c))).copied();
        let best = best.or_else(|| self.common_instance(a, b, 0));
        Some(self.class(best.unwrap_or(ClassId::OBJECT)).ty)
    }

    /// What a `List<int>` and a `List<String>` have in common: they are a `List<?>`.
    fn common_instance(&mut self, a: ClassId, b: ClassId, depth: usize) -> Option<ClassId> {
        for s in self.supertypes(a).iter().copied() {
            let (template, outer, args) = (self.class(s).template, self.class(s).outer, self.class(s).args.clone());
            // Many classes that have nothing else in common are `Comparable`.
            if args.is_empty() || self.is_plain_function(template) || self.class(s).kind == ClassKind::Struct {
                continue;
            }
            let Some(other) = self.super_instance(b, template).filter(|o| self.class(*o).outer == outer) else {
                continue;
            };
            let theirs = self.class(other).args.clone();
            let mut common = Vec::new();
            for (x, y) in args.into_iter().zip(theirs) {
                if x == y {
                    common.push(x);
                    continue;
                }
                let (x, y) = (self.types.plain(x), self.types.plain(y));
                let bound = match (self.types.class_of(x), self.types.class_of(y)) {
                    _ if self.is_within(x, y) => y,
                    _ if self.is_within(y, x) => x,
                    (Some(p), Some(q)) if depth < 2 => {
                        let above = self.common_instance(p, q, depth + 1);
                        above.map_or(Ty::OBJECT, |c| self.class(c).ty)
                    }
                    _ => Ty::OBJECT,
                };
                let bound = self.types.boxed_if_prim(bound);
                common.push(self.types.any(bound, false));
            }
            return Some(self.instantiate(template, outer, common));
        }
        None
    }
}
