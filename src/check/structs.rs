//! Structs: values that are stored right where they are used and copied when they are passed on.

use super::class::OUTER;
use super::*;
use crate::ir::{Callee, Const, Expr, ExprKind, Stmt};

impl<'a> Checker<'a> {
    // ----- types -----

    /// The type of references to the objects of a class. Those of a struct hold a copy of it.
    pub(crate) fn object_type(&mut self, c: ClassId) -> Ty {
        let ty = self.class(c).ty;
        match self.types.is_struct(ty) {
            true => self.types.object(c, self.types.open_count(ty) as u32),
            false => ty,
        }
    }

    /// Whether an object of the type `object` can hold a value of the type `value`.
    pub(crate) fn is_held_by(&mut self, value: Ty, object: Ty) -> bool {
        let holder = if self.types.needs_holder(value) { self.wrapper(value) } else { None };
        match (holder, self.types.class_of(object)) {
            (Some(holder), Some(class)) => self.types.is_ref(object) && self.is_subclass(holder, class),
            _ => false,
        }
    }

    /// Checks `@Packed` and `@Align(n)`.
    fn check_attributes(&mut self, c: ClassId) {
        let ast = self.class_template(c).ast.clone();
        if let Some(attr) = ast.mods.attr("Packed") {
            for i in 0..self.class(c).fields.len() {
                let field = &self.class(c).fields[i];
                let (ty, span) = (field.ty, field.span);
                if self.has_references(ty) {
                    self.report(
                        Diagnostic::error(span, "a packed struct cannot refer to objects")
                            .label("the garbage collector would not find this")
                            .help(format!("remove `@{}`, or use a pointer", attr.name)),
                    );
                }
            }
        }
        if let Some(attr) = ast.mods.attr("Align") {
            match attr.args.first().map(|a| &a.kind) {
                Some(ast::ExprKind::Int { value, .. }) if [1, 2, 4, 8, 16].contains(value) => {
                    self.classes[c.0 as usize].align = *value as u32;
                }
                _ => self.error(attr.span, "the alignment has to be 1, 2, 4, 8 or 16: `@Align(16)`"),
            }
        }
    }

    fn has_references(&mut self, ty: Ty) -> bool {
        match *self.types.kind(ty) {
            TyKind::Struct(c) => {
                self.members(c);
                (0..self.class(c).fields.len()).any(|i| self.has_references(self.class(c).fields[i].ty))
            }
            TyKind::Boxed(of) | TyKind::Fixed(of, _) => self.has_references(of),
            _ => self.types.is_ref(ty),
        }
    }

    /// A struct is stored inside whatever has it as a field, so it cannot be in itself.
    pub(crate) fn check_size(&mut self, c: ClassId) {
        self.check_attributes(c);
        for i in 0..self.class(c).fields.len() {
            let field = &self.class(c).fields[i];
            let (ty, span) = (field.ty, field.span);
            if !self.contains(ty, c, &mut HashSet::new()) {
                continue;
            }
            let name = self.class(c).name.clone();
            self.report(
                Diagnostic::error(span, format!("a `{name}` cannot contain another `{name}`"))
                    .help(format!("point to it with `{name}*`, or make it a class")),
            );
            self.classes[c.0 as usize].fields[i].ty = Ty::ERROR;
        }
    }

    /// Whether a struct of the class `c` is stored inside every value of a type.
    fn contains(&mut self, ty: Ty, c: ClassId, seen: &mut HashSet<Ty>) -> bool {
        if !seen.insert(ty) {
            return false;
        }
        match *self.types.kind(ty) {
            TyKind::Struct(s) if s == c => true,
            TyKind::Struct(s) => {
                let fields: Vec<Ty> = self.members(s).fields.iter().map(|f| f.ty).collect();
                fields.into_iter().any(|ty| self.contains(ty, c, seen))
            }
            TyKind::Boxed(ty) | TyKind::Fixed(ty, _) => self.contains(ty, c, seen),
            _ => false,
        }
    }

    // ----- places -----

    /// Checks that changing a place changes more than a copy.
    pub(crate) fn check_change(&mut self, place: &mut Expr, span: Span) {
        self.borrow_element(place, None);
        self.check_place(place, span);
    }

    pub(crate) fn check_place(&mut self, place: &Expr, span: Span) {
        let root = place.root(&self.types);
        if !place.is_place(&self.types) {
            let (ty, at) = (self.show(root.ty), root.span);
            self.report(
                Diagnostic::error(at, "this would only change a copy")
                    .label(format!("this gives a copy of the `{ty}`"))
                    .help("put the copy into a variable, change it there, and store it again"),
            );
            return;
        }
        if self.is_copy_of_this(root, &self.fns.last().unwrap().locals) {
            self.report_copy_of_this(span);
        }
    }

    /// Whether a place is the copy of a struct that code inside its methods has: a lambda in a
    /// captured variable, an inner class in the field for the object around it.
    fn is_copy_of_this(&self, place: &Expr, locals: &[ir::Local]) -> bool {
        let is_this = match &place.kind {
            ExprKind::Local(id) => locals[id.0 as usize].name.as_str() == "this",
            ExprKind::Field(_, owner, i) => self.class(*owner).fields[*i as usize].name.as_str() == OUTER,
            _ => false,
        };
        is_this && self.types.is_struct(place.ty)
    }

    fn report_copy_of_this(&mut self, span: Span) {
        self.report(
            Diagnostic::error(span, "this would only change a copy of the struct")
                .help("a lambda or an inner class inside a struct has a copy of `this`"),
        );
    }

    /// The address of a place, or of a copy of any other value.
    pub(crate) fn address_of(&mut self, e: Expr) -> Expr {
        let span = e.span;
        let ty = self.types.ptr(e.ty, false);
        Expr::new(ExprKind::AddrOf(Box::new(e)), ty, span)
    }

    /// What `this` is called with: the address of a struct, or a reference to an object.
    pub(crate) fn as_receiver(&mut self, object: Expr) -> Expr {
        match self.types.is_struct(object.ty) {
            true => self.address_of(object),
            false => object,
        }
    }

    /// What a pointer points at.
    pub(crate) fn pointee(&self, e: Expr) -> Expr {
        let TyKind::Ptr(ty, _) = *self.types.kind(e.ty) else { return e };
        let span = e.span;
        Expr::new(ExprKind::Deref(Box::new(e)), ty, span)
    }

    /// Makes a value that can be read several times, and adds a statement that gets it ready.
    pub(crate) fn once_into(&mut self, e: Expr, stmts: &mut Vec<Stmt>) -> Expr {
        let (value, store) = self.once(e);
        stmts.extend(store);
        value
    }

    /// Works out the parts of a place, so that it can be used twice.
    pub(crate) fn once_place(&mut self, place: Expr, stmts: &mut Vec<Stmt>) -> Expr {
        let kind = match place.kind {
            ExprKind::Field(of, owner, i) if self.types.is_struct(of.ty) => {
                ExprKind::Field(Box::new(self.once_place(*of, stmts)), owner, i)
            }
            ExprKind::Field(of, owner, i) => ExprKind::Field(Box::new(self.once_into(*of, stmts)), owner, i),
            ExprKind::Index(of, index) => {
                let of = match self.types.elem(of.ty) {
                    None => self.once_place(*of, stmts),
                    Some(_) => self.once_into(*of, stmts),
                };
                ExprKind::Index(Box::new(of), Box::new(self.once_into(*index, stmts)))
            }
            ExprKind::Deref(p) => ExprKind::Deref(Box::new(self.once_into(*p, stmts))),
            ExprKind::Unwrap(of) => ExprKind::Unwrap(Box::new(self.once_place(*of, stmts))),
            other => other,
        };
        Expr { kind, ..place }
    }

    // ----- methods -----

    /// The version of a method for a struct. The default methods of an interface get one of
    /// their own, in which `this` is the struct itself and not an object with a copy of it.
    pub(crate) fn version_for(&mut self, c: ClassId, m: TemplateId) -> TemplateId {
        let t = self.template(m);
        let owner = t.owner.expect("a method belongs to a class");
        if self.class(owner).kind != ClassKind::Interface {
            return m;
        }
        if let Some(own) = self.default_methods.get(&(c, m)) {
            return *own;
        }
        let (ast, env) = (t.ast.clone(), t.env.clone());
        let own = self.add_template(ast, env, Some(c), false);
        self.default_methods.insert((c, m), own);
        own
    }

    /// How to call a method on a value, and what the method gets as `this`.
    pub(crate) fn callee_on(&mut self, object: Expr, m: TemplateId, args: Vec<Ty>) -> (Callee, Expr) {
        let object = self.unbox(object);
        let (callee, m) = match *self.types.kind(object.ty) {
            TyKind::Struct(c) => {
                // Nothing can extend a struct, so it is known now what runs.
                let own = self.implementation(c, m).unwrap_or(m);
                let own = self.version_for(c, own);
                (Callee::Func(self.instance(own, args)), own)
            }
            _ => (self.method_callee(m, args), m),
        };
        let owner = self.template(m).owner.expect("a method belongs to a class");
        (callee, self.receiver(object, owner))
    }

    /// `==` for two values of which at least one is a struct that can be `null`.
    pub(crate) fn nullable_equality(&mut self, l: &Expr, r: &Expr, span: Span) -> Option<Expr> {
        let value = |c: &Self, t: Ty| c.types.unboxed(t).unwrap_or(t);
        let (mut l, mut r) = (l.clone(), r.clone());
        // `count == 4` for a `BigInt`
        for _ in 0..2 {
            std::mem::swap(&mut l, &mut r);
            let (a, b) = (&l, &mut r);
            let ty = value(self, a.ty);
            if self.types.is_struct(ty) && b.ty != Ty::NULL && value(self, b.ty) != ty && self.can_coerce(b, ty) {
                *b = self.coerce(b.clone(), ty);
            }
        }
        let (lt, rt) = (l.ty, r.ty);
        let ty = value(self, lt);
        if ty != value(self, rt) || !self.types.is_struct(ty) {
            return None;
        }
        let (l, first) = self.once(l);
        let (r, second) = self.once(r);
        let exists = |c: &mut Self, e: &Expr| match c.types.unboxed(e.ty) {
            Some(_) => {
                let null = Expr::constant(Const::Null, e.ty, span);
                c.make_binary(ast::BinOp::Ne, e.clone(), null, Ty::BOOL, span)
            }
            None => Expr::constant(Const::Bool(true), Ty::BOOL, span),
        };
        let (has_l, has_r) = (exists(self, &l), exists(self, &r));
        let (a, b) = (self.unbox(l), self.unbox(r));
        let same = self.binary_values(ast::BinOp::Eq, a, b, span);
        let both = Expr::new(ExprKind::And(Box::new(has_r.clone()), Box::new(same)), Ty::BOOL, span);
        let neither = self.make_unary(ir::UnOp::Not, has_r, span);
        let result = ExprKind::Cond(Box::new(has_l), Box::new(both), Box::new(neither));
        let result = Expr::new(result, Ty::BOOL, span);
        Some(super::call::after(first.into_iter().chain(second).collect(), result))
    }

    /// The text of a struct, or `null` if it can be that and is.
    pub(crate) fn struct_text(&mut self, e: Expr, to_string: Callee) -> Expr {
        let span = e.span;
        let text = |c: &mut Self, value: Expr| {
            let this = c.address_of(value);
            Expr::new(ExprKind::Call(to_string.clone(), vec![this]), Ty::STRING, span)
        };
        if self.types.is_struct(e.ty) {
            return text(self, e);
        }
        let ty = e.ty;
        let (value, store) = self.once(e);
        let null = Expr::constant(Const::Null, ty, span);
        let is_null = self.make_binary(ast::BinOp::Eq, value.clone(), null, Ty::BOOL, span);
        let value = self.unbox(value);
        let text = text(self, value);
        let none = Expr::constant(Const::Str("null".into()), Ty::STRING, span);
        let result = ExprKind::Cond(Box::new(is_null), Box::new(none), Box::new(text));
        super::call::after(store.into_iter().collect(), Expr::new(result, Ty::STRING, span))
    }

    // ----- what changes -----

    /// Finds the methods that change the struct they are called on, and the variables that
    /// change because such a method is called on them.
    pub(crate) fn find_changes(&mut self) {
        let of_struct = |f: &ir::Func| f.has_this && f.params.first().is_some_and(|t| self.types.is_ptr(*t));
        let methods: Vec<usize> = (0..self.funcs.len()).filter(|i| of_struct(&self.funcs[*i])).collect();
        loop {
            let mut found = Vec::new();
            for &i in methods.iter().filter(|i| !self.funcs[**i].changes_this) {
                let Some(body) = &self.funcs[i].body else {
                    found.push(i);
                    continue;
                };
                let this = body.params[0];
                let mut changes = false;
                ir::changed_places(&body.code, &self.funcs, &self.types, &mut |place, _| {
                    if let ExprKind::Deref(p) = &place.kind {
                        changes |= matches!(p.kind, ExprKind::Local(id) if id == this);
                    }
                });
                if changes {
                    found.push(i);
                }
            }
            if found.is_empty() {
                break;
            }
            found.into_iter().for_each(|i| self.funcs[i].changes_this = true);
        }
        for i in 0..self.funcs.len() {
            let Some(body) = &self.funcs[i].body else { continue };
            let (mut changed, mut copies) = (Vec::new(), Vec::new());
            ir::changed_places(&body.code, &self.funcs, &self.types, &mut |place, _| {
                if self.is_copy_of_this(place, &body.locals) {
                    copies.push(place.span);
                } else if let ExprKind::Local(id) = place.kind {
                    changed.push(id);
                }
            });
            for id in changed {
                let local = &mut self.funcs[i].body.as_mut().unwrap().locals[id.0 as usize];
                local.mutated = true;
                if let Some(cell) = local.cell {
                    self.cells[cell.0 as usize].mutated = true;
                }
            }
            copies.into_iter().for_each(|span| self.report_copy_of_this(span));
        }
    }
}
