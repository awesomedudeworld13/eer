//! References: other names for places, as in `auto& x = list[i];`, `for (auto& x : list)` and
//! `void swap(int& a, int& b)`.
//!
//! A local reference is no pointer. What its place consists of, such as the list and the index,
//! is worked out once and kept in hidden variables, and each use of the name stands for the place
//! made of those. So it works for everything that `[ ]` can set, and can never point at memory
//! that is gone. A parameter is the address of a place, and lambdas cannot keep it.

use super::names::Named;
use super::*;
use crate::ast::{BinOp, Declarator, ExprKind as Ast, ForEach, Param};
use crate::ir::{Callee, Const, Expr, ExprKind, Stmt, StmtKind};
use crate::parser::strip_parens;

/// What a local reference stands for.
#[derive(Debug)]
pub(crate) struct Alias {
    place: ast::Expr,
    /// The hidden names in it.
    pub parts: Vec<Sym>,
    pub is_final: bool,
    pub span: Span,
}

impl Alias {
    /// The place, as if it was written here.
    pub fn at(&self, span: Span) -> ast::Expr {
        fn moved(e: &ast::Expr, span: Span) -> ast::Expr {
            let kind = match &e.kind {
                Ast::Index(of, index) => {
                    Ast::Index(Box::new(moved(of, span)), index.iter().map(|i| moved(i, span)).collect())
                }
                Ast::Field { base, name, .. } => {
                    Ast::Field { base: Box::new(moved(base, span)), name: *name, name_span: span }
                }
                Ast::Unary(op, of) => Ast::Unary(*op, Box::new(moved(of, span))),
                other => other.clone(),
            };
            super::call::node(kind, span)
        }
        moved(&self.place, span)
    }
}

/// `list[0].x = 5` for a struct or a `string`, which the list only gives a copy of: the copy is
/// changed, and then stored in the list.
pub(crate) struct Borrowed {
    before: Vec<Stmt>,
    load: Stmt,
    store: Expr,
    /// It is only stored if the method that is called changes it.
    is_doubtful: bool,
}

/// Whether a name is one of those that make up a reference.
pub(crate) fn is_part(name: Sym) -> bool {
    name.as_str().ends_with('&')
}

/// Whether working this out can neither fail nor change anything.
fn is_quiet(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Const(_) | ExprKind::Local(_) => true,
        ExprKind::Cast(a) => is_quiet(a),
        ExprKind::Binary(op, a, b) => {
            let may_fail = matches!(op, BinOp::Div | BinOp::Rem) && !e.ty.is_floating();
            e.ty.is_prim() && !may_fail && is_quiet(a) && is_quiet(b)
        }
        _ => false,
    }
}

impl<'a> Checker<'a> {
    // ----- local references -----

    /// `auto& x = place;`
    pub(crate) fn reference(&mut self, v: &Declarator, is_final: bool, out: &mut Vec<Stmt>) {
        let Some(init) = &v.init else {
            self.report(
                Diagnostic::error(v.span, format!("the reference `{}` needs a variable to stand for", v.name))
                    .help(format!("for example `auto& {} = values[0];`", v.name)),
            );
            self.declare_local(v.name, Ty::ERROR, is_final, v.span);
            return;
        };
        let mut parts = Vec::new();
        let place = self.anchor(init, &mut parts, out);
        let ty = match &place {
            Some(place) => self.quietly(|c| c.expr_part(place, None).ty).unwrap_or(Ty::ERROR),
            None => self.expr(init, None).ty,
        };
        if place.is_none() && !ty.is_error() && !is_final {
            self.report(
                Diagnostic::error(init.span, "this is only a value, so nothing can refer to it")
                    .help(format!("write `auto {} = ...` to keep the value", v.name)),
            );
        }
        let Some(place) = place.filter(|_| !ty.is_error()) else {
            // `final auto& x = f();` keeps the value, as in C++.
            if is_final && !ty.is_error() {
                return self.declarator(&Declarator { by_ref: false, ..v.clone() }, true, out);
            }
            self.declare_local(v.name, Ty::ERROR, is_final, v.span);
            return;
        };
        if let Some(written) = &v.ty {
            let wanted = self.resolve_value_type(written);
            self.check_same(ty, wanted, v.name, init.span);
        }
        self.name_place(v.name, place, parts, ty, is_final, v.span);
    }

    fn check_same(&mut self, ty: Ty, wanted: Ty, name: Sym, span: Span) {
        if ty != wanted && !ty.is_error() && !wanted.is_error() {
            let (is, wanted) = (self.show(ty), self.show(wanted));
            self.report(
                Diagnostic::error(span, format!("`{name}` refers to a `{wanted}`, but this is of type `{is}`"))
                    .help(format!("the types have to be the same: `{is}& {name}`, or `auto& {name}`")),
            );
        }
    }

    fn name_place(&mut self, name: Sym, place: ast::Expr, parts: Vec<Sym>, ty: Ty, is_final: bool, span: Span) {
        let id = self.declare_local(name, ty, is_final, span);
        // It holds nothing itself.
        self.cx().locals[id.0 as usize].shown = false;
        self.cx().info[id.0 as usize].alias = Some(Rc::new(Alias { place, parts, is_final, span }));
    }

    /// Makes a reference known in a lambda, too.
    pub(crate) fn alias_at(&mut self, depth: usize, name: Sym, alias: Rc<Alias>) -> LocalId {
        let cx = &mut self.fns[depth];
        let id = LocalId(cx.locals.len() as u32);
        let (cell, mutated, hoisted) = (None, false, false);
        cx.locals.push(ir::Local { name, ty: Ty::ERROR, cell, mutated, hoisted, shown: false });
        cx.info.push(LocalInfo {
            is_final: alias.is_final,
            loop_depth: 0,
            span: alias.span,
            is_early: false,
            constant: None,
            alias: Some(alias),
            by_ref: false,
            place: None,
        });
        cx.scopes[0].push((name, id));
        id
    }

    fn part_name(&mut self, parts: &mut Vec<Sym>) -> Sym {
        self.next_target += 1;
        let name = Sym::new(&format!("{}&", self.next_target));
        parts.push(name);
        name
    }

    /// Works out what a place consists of, and gives the place made of the results. `None` if it
    /// is no place, or has a mistake that will be found by checking it.
    fn anchor(&mut self, e: &ast::Expr, parts: &mut Vec<Sym>, out: &mut Vec<Stmt>) -> Option<ast::Expr> {
        let e = strip_parens(e);
        let span = e.span;
        let named = |name| super::call::node(Ast::Name(name), span);
        let field = |base, name| super::call::node(Ast::Field { base: Box::new(base), name, name_span: span }, span);
        match &e.kind {
            Ast::This => {
                let id = self.find_local(Sym::new("this"))?;
                Some(named(self.pin(id, parts)))
            }
            Ast::Name(name) => match self.find_name(*name, span)? {
                Named::Alias(alias) => {
                    self.note_reference(span, alias.span);
                    parts.extend(&alias.parts);
                    Some(alias.at(span))
                }
                Named::Local(id) => {
                    // Reports it if there is no value yet.
                    self.name(*name, span);
                    Some(named(self.pin(id, parts)))
                }
                Named::Global(id) => Some(named(self.pin_global(id, parts))),
                Named::Field(object, ..) => {
                    let this = self.find_local(Sym::new("this"))?;
                    let is_own = match &object.kind {
                        ExprKind::Deref(p) => matches!(p.kind, ExprKind::Local(id) if id == this),
                        kind => matches!(kind, ExprKind::Local(id) if *id == this),
                    };
                    let base = if is_own { self.pin(this, parts) } else { self.keep_part(object, parts, out) };
                    Some(field(named(base), *name))
                }
                Named::NoObject => None,
            },
            Ast::Field { base, name, .. } => {
                if let Some(id) = self.static_field(base, *name) {
                    return Some(named(self.pin_global(id, parts)));
                }
                let base = self.anchor_base(base, parts, out)?;
                Some(field(base, *name))
            }
            Ast::Index(base, index) => {
                let base = self.anchor_base(base, parts, out)?;
                let mut fixed = Vec::new();
                for i in index {
                    let value = self.expr(i, None);
                    if value.ty.is_error() {
                        return None;
                    }
                    fixed.push(match &strip_parens(i).kind {
                        Ast::Int { .. } | Ast::Str(_) | Ast::Char(_) => i.clone(),
                        _ => named(self.keep_part(value, parts, out)),
                    });
                }
                Some(super::call::node(Ast::Index(Box::new(base), fixed), span))
            }
            Ast::Unary(ast::UnOp::Deref, pointer) => {
                let value = self.expr(pointer, None);
                let pointer = named(self.keep_part(value, parts, out));
                Some(super::call::node(Ast::Unary(ast::UnOp::Deref, Box::new(pointer)), span))
            }
            _ => None,
        }
    }

    /// What stands before `.name` or `[i]`. An object or array is kept, so that the reference
    /// stays the same if the variable gets another one. Structs and texts are part of the place.
    fn anchor_base(&mut self, e: &ast::Expr, parts: &mut Vec<Sym>, out: &mut Vec<Stmt>) -> Option<ast::Expr> {
        let ty = self.quietly(|c| c.expr_part(e, None).ty)?;
        let inner = self.types.unboxed(ty).unwrap_or(ty);
        if self.types.is_struct(inner) || self.types.fixed(ty).is_some() {
            if let Some(place) = self.anchor(e, parts, out) {
                return Some(place);
            }
        }
        let value = self.expr_part(e, None);
        if value.ty.is_error() || value.ty == Ty::VOID || value.ty == Ty::NULL {
            return None;
        }
        Some(super::call::node(Ast::Name(self.keep_part(value, parts, out)), e.span))
    }

    /// Keeps a value in a hidden variable.
    fn keep_part(&mut self, value: Expr, parts: &mut Vec<Sym>, out: &mut Vec<Stmt>) -> Sym {
        let name = self.part_name(parts);
        let span = value.span;
        let id = self.new_local(name, value.ty, true, span);
        self.cx().scopes.last_mut().unwrap().push((name, id));
        out.push(Stmt { kind: StmtKind::Let(id, Some(value)), span });
        name
    }

    /// Gives a variable a second name that nothing in between can hide.
    fn pin(&mut self, id: LocalId, parts: &mut Vec<Sym>) -> Sym {
        let name = self.part_name(parts);
        self.cx().scopes.last_mut().unwrap().push((name, id));
        name
    }

    fn pin_global(&mut self, id: GlobalId, parts: &mut Vec<Sym>) -> Sym {
        let name = self.part_name(parts);
        self.anchored.insert(name, id);
        name
    }

    // ----- loops -----

    /// `for (auto& x : values)`, where `values` is an array or a list. Other things can only be
    /// read, which an ordinary loop does.
    pub(crate) fn for_each_place(
        &mut self,
        f: &ForEach,
        position: Option<LocalId>,
        label: Option<Sym>,
        span: Span,
    ) -> Option<Vec<Stmt>> {
        let ty = self.quietly(|c| c.expr_part(&f.iter, None).ty)?;
        let at = f.iter.span;
        let is_array = self.types.elem(ty).is_some() || self.types.fixed(ty).is_some();
        let list = self.special.list;
        let is_list = self.types.class_of(ty).zip(list).is_some_and(|(c, l)| self.super_instance(c, l).is_some());
        if !is_array && !is_list && !self.is_string(ty) {
            return None;
        }
        let mut code = Vec::new();
        self.cx().scopes.push(Vec::new());
        let mut parts = Vec::new();
        let Some(base) = self.anchor_base(&f.iter, &mut parts, &mut code) else {
            self.cx().scopes.pop();
            return None;
        };
        let base = match is_list {
            true => {
                // Something that goes through the list and can change the item it is at.
                let list = self.expr(&base, None);
                let walk = self.call_plain(list, "places");
                super::call::node(Ast::Name(self.keep_part(walk, &mut parts, &mut code)), at)
            }
            false => base,
        };
        let int = |n| Expr::constant(Const::Int(n), Ty::INT, at);
        let (cond, step, index) = if is_list {
            let walk = self.expr(&base, None);
            let zero = Ast::Int { value: 0, suffix: crate::lexer::IntSuffix::None, decimal: true };
            (self.call_plain(walk, "next"), Vec::new(), super::call::node(zero, at))
        } else {
            let i = self.keep_part(int(0), &mut parts, &mut code);
            let id = self.find_local(i).unwrap();
            self.cx().locals[id.0 as usize].mutated = true;
            let place = Expr::new(ExprKind::Local(id), Ty::INT, at);
            let count = match self.is_string(ty) {
                true => {
                    let text = self.expr_part(&base, None);
                    self.call_plain(text, "length")
                }
                false => {
                    let array = self.expr_part(&base, None);
                    Expr::new(ExprKind::ArrayLength(Box::new(array)), Ty::INT, at)
                }
            };
            let cond = ExprKind::Binary(BinOp::Lt, Box::new(place.clone()), Box::new(count));
            let next = ExprKind::OpAssign {
                op: BinOp::Add,
                place: Box::new(place),
                value: Box::new(int(1)),
                compute: Ty::INT,
                old: false,
            };
            (Expr::new(cond, Ty::BOOL, at), vec![Expr::new(next, Ty::INT, at)], super::call::node(Ast::Name(i), at))
        };
        let place = super::call::node(Ast::Index(Box::new(base), vec![index]), at);
        let (target, body) = self.for_each_body_of(label, f.name_span, |c| {
            let ty = c.expr_part(&place, None).ty;
            if let Some(written) = &f.ty {
                let wanted = c.resolve_value_type(written);
                c.check_same(ty, wanted, f.name, at);
            }
            c.name_place(f.name, place, parts, ty, f.is_final, f.name_span);
            let mut body = Vec::new();
            c.name_position(f, position, &mut body);
            c.stmt(&f.body, None, &mut body);
            body
        });
        self.cx().scopes.pop();
        let fresh = Vec::new();
        code.push(Stmt { kind: StmtKind::Loop { target, cond: Some(cond), test_first: true, step, body, fresh }, span });
        Some(code)
    }

    // ----- parts of elements -----

    /// If a place is part of an element that `[ ]` gives a copy of, the copy goes into a variable
    /// and the place becomes a part of that. `give_back` stores it in the end.
    pub(crate) fn borrow_element(&mut self, place: &mut Expr, is_doubtful: Option<()>) -> bool {
        let root = place.root(&self.types);
        let ExprKind::Call(Callee::Func(f) | Callee::Virtual(f), args) = &root.kind else { return false };
        let is_getter = match &self.origins[f.0 as usize] {
            Origin::Function(m, _) => self.template(*m).ast.name.as_str() == "operator[]",
            _ => false,
        };
        if !is_getter {
            return false;
        }
        let (span, ty) = (root.span, root.ty);
        let object = match &args[0].kind {
            ExprKind::AddrOf(of) if of.is_place(&self.types) => (**of).clone(),
            ExprKind::AddrOf(_) => return false,
            _ => args[0].clone(),
        };
        let has_setter = self
            .class_for(object.ty)
            .is_some_and(|c| !self.methods_named(c, Sym::new("operator[]=")).is_empty());
        if !has_setter {
            return false;
        }
        let index = args[1..].to_vec();
        let mut before = Vec::new();
        let object = match self.types.is_struct(object.ty) {
            true => self.once_place(object, &mut before),
            false => self.once_into(object, &mut before),
        };
        let index: Vec<Expr> = index.into_iter().map(|i| self.once_into(i, &mut before)).collect();
        let copy = self.new_local(Sym::new("element"), ty, false, span);
        let element = self.get_element(object.clone(), index.clone(), span);
        let load = Stmt { kind: StmtKind::Let(copy, Some(element)), span };
        let copy = Expr::new(ExprKind::Local(copy), ty, span);
        let store = self.set_element(object, index, copy.clone(), span);
        self.borrowed.push(Borrowed { before, load, store, is_doubtful: is_doubtful.is_some() });
        *place.root_mut(&self.types) = copy;
        true
    }

    /// Makes sure that a value is worked out before the elements are taken from their lists,
    /// because that may change those.
    pub(crate) fn before_borrowed(&mut self, first: usize, value: Expr) -> Expr {
        if self.borrowed.len() == first || value.ty.is_error() || value.ty == Ty::VOID || value.ty == Ty::NULL {
            return value;
        }
        // `list[9].x = f()` does not call `f` if there is no `list[9]`.
        let test = match &self.borrowed[first].load.kind {
            StmtKind::Let(_, Some(element)) if !is_quiet(&value) && self.is_from_std(element) => Some(element.clone()),
            _ => None,
        };
        let (value, store) = self.once(value);
        let before = &mut self.borrowed[first].before;
        before.extend(test.map(|e| Stmt { span: e.span, kind: StmtKind::Expr(e) }));
        before.extend(store);
        value
    }

    /// Whether this calls a function of the library, which may run twice.
    fn is_from_std(&self, e: &Expr) -> bool {
        let ExprKind::Call(Callee::Func(f) | Callee::Virtual(f), _) = &e.kind else { return false };
        matches!(&self.origins[f.0 as usize], Origin::Function(m, _) if self.template(*m).env.file == STD)
    }

    /// Stores the elements that `e` changed.
    pub(crate) fn give_back(&mut self, first: usize, e: Expr) -> Expr {
        if self.borrowed.len() <= first {
            return e;
        }
        let borrowed = self.borrowed.split_off(first);
        if e.ty.is_error() {
            return e;
        }
        let span = e.span;
        let called = method_of(&e);
        let (mut code, mut stores) = (Vec::new(), Vec::new());
        for b in borrowed {
            code.extend(b.before);
            code.push(b.load);
            let store = Stmt { kind: StmtKind::Expr(b.store), span };
            stores.push(match (b.is_doubtful, called) {
                (false, _) => store,
                (true, Some(f)) => {
                    let changes = Expr::new(ExprKind::ChangesThis(f), Ty::BOOL, span);
                    Stmt { kind: StmtKind::If(changes, vec![store], Vec::new()), span }
                }
                (true, None) => continue,
            });
        }
        let ty = e.ty;
        let value = if ty == Ty::VOID {
            code.push(Stmt { kind: StmtKind::Expr(e), span });
            Expr::constant(Const::Int(0), Ty::INT, span)
        } else {
            self.once_into(e, &mut code)
        };
        code.extend(stores);
        Expr::new(ExprKind::Block(code, Box::new(value)), ty, span)
    }

    /// Calls a method on a value. If that is a struct in a list, the method may change it.
    pub(crate) fn call_changing(&mut self, mut object: Expr, call: impl FnOnce(&mut Self, Expr) -> Expr) -> Expr {
        let inner = self.types.unboxed(object.ty).unwrap_or(object.ty);
        if let TyKind::Struct(c) = *self.types.kind(inner) {
            self.members(c);
            let can_change = self.class(c).fields.iter().any(|f| !f.is_final);
            if can_change && !self.files[self.env.file].is_java && self.env.file != STD {
                self.borrow_element(&mut object, Some(()));
            }
        }
        call(self, object)
    }

    // ----- parameters -----

    /// Whether a variable holds its value itself.
    pub(crate) fn is_plain(&mut self, id: LocalId) -> bool {
        let info = &self.cx().info[id.0 as usize];
        info.alias.is_none() && !info.by_ref
    }

    /// What a variable holds, or what it refers to.
    pub(crate) fn variable_value(&mut self, id: LocalId, span: Span) -> Expr {
        let cx = self.cx();
        if let Some(place) = &cx.info[id.0 as usize].place {
            return Expr { span, ..place.clone() };
        }
        let ty = cx.locals[id.0 as usize].ty;
        let is_address = cx.info[id.0 as usize].by_ref || cx.locals[id.0 as usize].name.as_str() == "this";
        let value = Expr::new(ExprKind::Local(id), ty, span);
        if is_address { self.pointee(value) } else { value }
    }

    pub(crate) fn is_reference(&self, pointer: &Expr) -> bool {
        matches!(pointer.kind, ExprKind::Local(id) if self.fns.last().unwrap().info[id.0 as usize].by_ref)
    }

    pub(crate) fn keeps_reference(&mut self, name: Sym, span: Span) {
        self.report(
            Diagnostic::error(span, format!("a lambda or class inside the function uses the reference `{name}`"))
                .help(format!("it could run when the variable is gone; give it a copy: `auto copy = {name};`")),
        );
    }

    /// The address that a function gets for a parameter such as `int& count`.
    pub(crate) fn reference_to(&mut self, mut value: Expr, ty: Ty, param: &Param) -> Expr {
        let span = value.span;
        if param.is_final {
            let value = self.coerce(value, ty);
            return if value.ty.is_error() { value } else { self.address_of(value) };
        }
        if value.ty.is_error() || ty.is_error() {
            return Expr::error(span);
        }
        if value.ty != ty {
            let (is, wanted) = (self.show(value.ty), self.show(ty));
            let msg = format!("`{}` refers to a `{wanted}`, but this is of type `{is}`", param.name);
            self.report(Diagnostic::error(span, msg).help(format!("give it a variable of type `{wanted}`")));
            return Expr::error(span);
        }
        self.borrow_element(&mut value, None);
        if !value.is_place(&self.types) {
            let msg = format!("`{}` is a reference, so it needs a variable that the function can change", param.name);
            self.report(Diagnostic::error(span, msg).help("put the value into a variable that is not `final` first"));
            return Expr::error(span);
        }
        let failed = self.diags.len();
        self.check_text_change(&mut value, span);
        if self.diags.len() > failed {
            return Expr::error(span);
        }
        self.address_of(value)
    }
}

/// The method that an expression calls.
fn method_of(e: &Expr) -> Option<FuncId> {
    match &e.kind {
        ExprKind::Call(Callee::Func(f), _) => Some(*f),
        ExprKind::Block(_, value) | ExprKind::Copy(value) => method_of(value),
        _ => None,
    }
}
