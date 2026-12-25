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
            TyKind::Infer(i) => known.get(i as usize).copied().flatten().unwrap_or(t),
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
                let args = args.into_iter().map(|a| self.subst(a, known)).collect();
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

    /// Matches the type of a parameter with the type of what is passed for it.
    pub(crate) fn unify(&mut self, param: Ty, actual: Ty, bounds: &mut [Bound]) {
        if !self.types.is_open(param) || actual.is_error() || actual == Ty::VOID {
            return;
        }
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

    fn unify_args(&mut self, param: ClassId, actual: ClassId, bounds: &mut [Bound]) {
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
        match (self.types.kind(param).clone(), self.types.kind(actual).clone()) {
            (TyKind::Infer(i), _) => {
                if let Some(b) = bounds.get_mut(i as usize) {
                    if !matches!(b, Bound::Exactly(_)) {
                        *b = Bound::Exactly(actual);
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
                    self.unify_args(r, w, bounds);
                }
            }
            _ => {}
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
        let best = class.or_else(|| shared.iter().find(|c| !is_general(c)));
        Some(self.class(best.copied().unwrap_or(ClassId::OBJECT)).ty)
    }
}
