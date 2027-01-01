//! Getting at things inside other things: fields, array elements, `this` and static fields.

use super::names::Named;
use super::*;
use crate::ast::ExprKind as Ast;
use crate::diag::closest;
use crate::ir::{Callee, Expr, ExprKind};
use crate::parser::strip_parens;

/// What stands before the dot in `a.b`.
pub(crate) enum Base {
    Value(Expr),
    /// A class, as in `Math.PI`.
    Class(ClassId),
    /// `super`: this object, but with the methods of the given parent.
    Super(Expr, ClassId),
    /// `this` outside of any class, where it stands for the functions and variables of the
    /// program. Java puts them into a class without a name.
    Program,
    /// Something wrong that has been reported.
    Error,
}

/// Something that can be assigned to.
pub(crate) enum Place {
    /// A variable, field or array element.
    At(Expr),
    /// `object[index]`, where a class says what that means. Holds the getter's result, if the
    /// old value is needed, and what the setter needs.
    Operator { object: Expr, index: Vec<Expr>, ty: Ty },
    Error,
}

/// The parts of `a.b.c`.
fn path_of(e: &ast::Expr) -> Option<Vec<Sym>> {
    match &e.kind {
        Ast::Name(name) => Some(vec![*name]),
        Ast::Field { base, name, .. } => {
            let mut path = path_of(base)?;
            path.push(*name);
            Some(path)
        }
        _ => None,
    }
}

impl<'a> Checker<'a> {
    pub(crate) fn base(&mut self, e: &ast::Expr) -> Base {
        let span = e.span;
        if let Ast::Super = e.kind {
            return self.super_base(None, span);
        }
        if matches!(e.kind, Ast::This) && self.env.class.is_none() {
            return Base::Program;
        }
        if let Ast::Field { base, name, .. } = &e.kind {
            // `Shape.super.describe()` picks one of several interfaces.
            if name.as_str() == "super" {
                if let Some(path) = path_of(base) {
                    self.note_type(&path, base.span);
                }
                return self.super_base(path_of(base), span);
            }
        }
        let Some(path) = path_of(e) else { return self.value_base(e) };
        if self.find_name(path[0], span).is_some() {
            return self.value_base(e);
        }
        self.explain_type(&path, span);
        match self.find_type(&path) {
            Some(TypeName::Class(id, _)) => Base::Class(self.class_templates[id.0 as usize].raw),
            Some(TypeName::Param(ty)) => match self.class_for(ty) {
                Some(c) => Base::Class(c),
                None => Base::Error,
            },
            None if path.len() == 1 => {
                self.unknown_name(path[0], span, "variable");
                Base::Error
            }
            None => self.value_base(e),
        }
    }

    fn value_base(&mut self, e: &ast::Expr) -> Base {
        let value = self.expr_part(e, None);
        if value.ty.is_error() {
            return Base::Error;
        }
        if value.ty == Ty::VOID {
            self.no_value(e.span, "this gives no value, so it has no members");
            return Base::Error;
        }
        if value.ty == Ty::NULL {
            self.error(e.span, "`null` has no members");
            return Base::Error;
        }
        Base::Value(value)
    }

    fn super_base(&mut self, path: Option<Vec<Sym>>, span: Span) -> Base {
        let Some(this) = self.this(span) else {
            self.error(span, "there is no `super` here, because this code belongs to no object");
            return Base::Error;
        };
        let class = self.env.class.unwrap();
        let parent = match path {
            None if self.types.is_struct(this.ty) => ClassId::OBJECT,
            None => match self.supertypes(class).get(1) {
                Some(parent) => *parent,
                None => ClassId::OBJECT,
            },
            Some(path) => {
                let found = match self.find_type(&path) {
                    Some(TypeName::Class(id, _)) => self.super_instance(class, id),
                    _ => None,
                };
                let Some(found) = found.filter(|c| *c != class) else {
                    let name = path.last().unwrap();
                    self.error(span, format!("`{name}` is not a parent of this class"));
                    return Base::Error;
                };
                found
            }
        };
        Base::Super(this, parent)
    }

    /// `Name.class`
    pub(crate) fn class_literal(&mut self, c: ClassId, span: Span) -> Expr {
        let class = self.class(c);
        let (ty, package, name) = (class.ty, class.package.clone(), class.name.clone());
        self.make_class(ty, package, name, span)
    }

    /// `int.class` and `String[].class`
    pub(crate) fn type_literal(&mut self, ty: Ty, span: Span) -> Expr {
        let shown = self.show(ty);
        let object = if ty == Ty::VOID { Ty::OBJECT } else { self.types.boxed_if_prim(ty) };
        self.make_class(object, String::new(), shown, span)
    }

    fn make_class(&mut self, ty: Ty, package: String, name: String, span: Span) -> Expr {
        let holder = self.special.class.expect("part of the standard library");
        let raw = self.class_templates[holder.0 as usize].raw;
        let of = self.methods_named(raw, Sym::new("of"))[0];
        let f = self.instance(of, vec![ty]);
        let ret = self.funcs[f.0 as usize].ret;
        let text = |s: String| Expr::constant(crate::ir::Const::Str(s.into()), Ty::STRING, span);
        Expr::new(ExprKind::Call(Callee::Func(f), vec![text(package), text(name)]), ret, span)
    }

    // ----- fields -----

    /// `base.name`
    pub(crate) fn field(&mut self, base: &ast::Expr, name: Sym, name_span: Span, span: Span) -> Expr {
        match name.as_str() {
            super::ask::MARK => {
                self.suggest_after(base);
                return Expr::error(span);
            }
            "this" => return self.outer_this(base, span),
            "super" => {
                self.error(span, "`super` is only used to call a method: `super.method()`");
                return Expr::error(span);
            }
            "class" => {
                return match self.base(base) {
                    Base::Class(c) => self.class_literal(c, span),
                    Base::Error => Expr::error(span),
                    _ => {
                        self.error(span, "`.class` belongs behind the name of a class");
                        Expr::error(span)
                    }
                };
            }
            _ => {}
        }
        match self.base(base) {
            Base::Error => Expr::error(span),
            Base::Class(c) => {
                if let Some(id) = self.find_static(c, name) {
                    self.check_modern(c, name, base.span.to(name_span));
                    return self.global(id, span);
                }
                let class = self.class_template(c).name.clone();
                if self.find_field(c, name).is_some() {
                    self.report(
                        Diagnostic::error(name_span, format!("`{name}` belongs to an object, not to the class"))
                            .help(format!("get it from an object of the class `{class}`")),
                    );
                } else {
                    self.no_member(c, name, name_span, &class, true);
                }
                Expr::error(span)
            }
            Base::Super(object, _) if self.types.is_struct(object.ty) => {
                self.member(object, name, name_span, span)
            }
            Base::Super(object, parent) => {
                let ty = self.class(parent).ty;
                self.member(Expr { ty, ..object }, name, name_span, span)
            }
            Base::Program => match self.find_global(name) {
                Some(id) => self.global(id, span),
                None => {
                    self.unknown_name(name, name_span, "variable");
                    Expr::error(span)
                }
            },
            Base::Value(value) => self.member(value, name, name_span, span),
        }
    }

    /// `Outer.this`
    fn outer_this(&mut self, base: &ast::Expr, span: Span) -> Expr {
        let found = path_of(base).and_then(|p| self.find_type(&p));
        let mut level = self.env.class;
        while let (Some(TypeName::Class(id, _)), Some(c)) = (found, level) {
            if self.class(c).template == id {
                if let Some(object) = self.enclosing(c, span) {
                    return object;
                }
                break;
            }
            level = self.class(c).outer;
        }
        self.error(span, "there is no object of that class around this code");
        Expr::error(span)
    }

    /// The field `name` of a value.
    pub(crate) fn member(&mut self, value: Expr, name: Sym, name_span: Span, span: Span) -> Expr {
        if (self.types.elem(value.ty).is_some() || self.types.fixed(value.ty).is_some()) && name.as_str() == "length" {
            self.explain_text(name_span, "int length");
            return Expr::new(ExprKind::ArrayLength(Box::new(value)), Ty::INT, span);
        }
        let value = self.through_pointer(value, name);
        if value.ty.is_error() {
            return value;
        }
        let shown = self.show(value.ty);
        let Some(c) = self.class_for(value.ty).filter(|_| !self.types.is_ptr(value.ty)) else {
            self.error(name_span, format!("`{shown}` has no fields"));
            return Expr::error(span);
        };
        if let Some((owner, i)) = self.find_field(c, name) {
            return self.field_of(value, owner, i, name_span, span);
        }
        if let Some(id) = self.find_static(c, name) {
            return self.global(id, span);
        }
        self.no_member(c, name, name_span, &shown, false);
        Expr::error(span)
    }

    /// The method that `player.score` calls outside of the record, where it is short for
    /// `player.score()`.
    fn part_of_record(&mut self, owner: ClassId, name: Sym) -> Option<TemplateId> {
        if self.class(owner).kind != ClassKind::Record || self.files[self.env.file].is_java {
            return None;
        }
        let found = self.members(owner).methods.clone();
        found.into_iter().find(|m| {
            let ast = &self.template(*m).ast;
            ast.name == name && ast.params.is_empty() && !self.template(*m).is_static
        })
    }

    pub(crate) fn field_of(
        &mut self,
        object: Expr,
        owner: ClassId,
        index: u32,
        name_span: Span,
        span: Span,
    ) -> Expr {
        self.explain_field(owner, index, name_span);
        let field = &self.class(owner).fields[index as usize];
        let (ty, vis, name, first) = (field.ty, field.vis, field.name, field.span);
        if !self.may_use(owner, vis) {
            if let Some(m) = self.part_of_record(owner, name) {
                let (callee, object) = self.callee_on(object, m, Vec::new());
                let ret = self.signature(m).ret;
                return Expr::new(ExprKind::Call(callee, vec![object]), ret, span);
            }
            let class = self.class_template(owner).name.clone();
            self.report(
                Diagnostic::error(name_span, format!("`{name}` is private in `{class}`"))
                    .note(first, "it is declared here"),
            );
        }
        let object = match self.class(owner).kind {
            ClassKind::Struct => self.unbox(object),
            _ => object,
        };
        if self.class(owner).has_any {
            let callee = self.reader(owner, index);
            let object = self.receiver(object, owner);
            return Expr::new(ExprKind::Call(callee, vec![object]), ty, span);
        }
        Expr::new(ExprKind::Field(Box::new(object), owner, index), ty, span)
    }

    fn no_member(&mut self, c: ClassId, name: Sym, span: Span, shown: &str, is_static: bool) {
        let what = if is_static { "static field" } else { "field" };
        let mut d = Diagnostic::error(span, format!("`{shown}` has no {what} `{name}`"));
        if !self.methods_named(c, name).is_empty() {
            d = d.help(format!("it has a method with that name; call it with `{name}()`"));
        } else {
            let mut names: Vec<&str> = Vec::new();
            for s in self.supertypes(c).iter().copied() {
                names.extend(self.class_template(s).statics.keys().map(|s| s.as_str()));
                if !is_static {
                    names.extend(self.members(s).fields.iter().map(|f| f.name.as_str()));
                }
            }
            if self.types.elem(self.class(c).ty).is_some() {
                names.push("length");
            }
            let instead = match name.as_str() {
                "size" | "len" | "count" if names.contains(&"length") => Some("length"),
                n => closest(n, names.into_iter()),
            };
            if let Some(n) = instead {
                d = d.help(format!("did you mean `{n}`?"));
            }
        }
        self.report(d);
    }

    // ----- global variables and static fields -----

    pub(crate) fn global(&mut self, id: GlobalId, span: Span) -> Expr {
        self.use_global(id);
        self.explain_global(id, span);
        let decl = self.global_decl(id);
        let (is_final, class) = (decl.is_final, decl.class);
        let vis = match &decl.value {
            statics::Value::Field(f) => f.mods.vis,
            statics::Value::Constant(..) => ast::Visibility::Public,
        };
        let g = &self.globals[id.0 as usize];
        let (ty, value, first) = (g.ty, g.value.clone(), g.span);
        if let Some(class) = class {
            if !self.may_use(self.class_templates[class.0 as usize].raw, vis) {
                let name = self.globals[id.0 as usize].name.clone();
                self.report(
                    Diagnostic::error(span, format!("`{name}` is private"))
                        .note(first, "it is declared here"),
                );
            }
        }
        // A `final` variable with a constant value is as good as the value itself.
        if let (true, Some(value)) = (is_final, value) {
            return Expr::constant(value, ty, span);
        }
        Expr::new(ExprKind::Global(id), ty, span)
    }

    // ----- elements -----

    /// `base[index]`
    pub(crate) fn index(&mut self, base: &ast::Expr, index: &[ast::Expr], span: Span) -> Expr {
        match self.index_place(base, index, span) {
            Place::Error => Expr::error(span),
            Place::At(e) => e,
            Place::Operator { object, index, .. } => self.get_element(object, index, span),
        }
    }

    fn index_place(&mut self, base: &ast::Expr, index: &[ast::Expr], span: Span) -> Place {
        let object = self.expr_part(base, None);
        self.element_place(object, index, span)
    }

    /// `groups[key]` in front of `.add(x)` or, with `is_outer`, of `[x] = y`: a collection that is missing in
    /// a map is created and put there.
    pub(crate) fn collection(&mut self, e: &ast::Expr, is_outer: bool) -> Expr {
        let Ast::Index(base, index) = &strip_parens(e).kind else { return self.expr_part(e, None) };
        if self.files[self.env.file].is_java {
            return self.expr_part(e, None);
        }
        let map = self.collection(base, true);
        let made = match index.len() {
            1 => self.made_for(map.ty, is_outer),
            _ => None,
        };
        let Some((key_type, class)) = made else {
            return match self.element_place(map, index, e.span) {
                Place::Error => Expr::error(e.span),
                Place::At(e) => e,
                Place::Operator { object, index, .. } => self.get_element(object, index, e.span),
            };
        };
        let key = self.expr_to(&index[0], key_type);
        if key.ty.is_error() {
            return Expr::error(e.span);
        }
        let mut code = Vec::new();
        let map = self.once_into(map, &mut code);
        let key = self.once_into(key, &mut code);
        let found = self.get_element(map.clone(), vec![key.clone()], e.span);
        let found = self.once_into(found, &mut code);
        let Some(made) = self.construct(class, &[], None, e.span) else { return Expr::error(e.span) };
        let mut add = Vec::new();
        let made = self.coerce(made, found.ty);
        let made = self.once_into(made, &mut add);
        // Another thread may have put one there in the meantime. Then that one counts.
        let before = self.call_operator("putIfAbsent", map, vec![key, made.clone()], e.span);
        let before = self.once_into(before, &mut add);
        let made = self.unless_null(before, made, e.span);
        let value = self.unless_null(found, super::call::after(add, made), e.span);
        super::call::after(code, value)
    }

    /// `value`, or `other` if it is `null`. It must be a variable.
    fn unless_null(&mut self, value: Expr, other: Expr, span: Span) -> Expr {
        let ty = value.ty;
        let null = Expr::constant(ir::Const::Null, ty, span);
        let is_null = self.make_binary(ast::BinOp::Eq, value.clone(), null, Ty::BOOL, span);
        Expr::new(ExprKind::Cond(Box::new(is_null), Box::new(other), Box::new(value)), ty, span)
    }

    /// The type of the keys of a map, and the class of a new value, if its values are collections; with
    /// `is_outer` only if they are maps.
    fn made_for(&mut self, map: Ty, is_outer: bool) -> Option<(Ty, ClassId)> {
        let map = self.types.class_of(map)?;
        let of_maps = self.special.map?;
        let map = self.super_instance(map, of_maps)?;
        let (key, value) = (self.class(map).args[0], self.types.class_of(self.class(map).args[1])?);
        if is_outer && self.super_instance(value, of_maps).is_none() {
            return None;
        }
        if self.types.is_any(key) || self.class_template(value).env.file != STD {
            return None;
        }
        let args = self.class(value).args.clone();
        let name = self.class(value).name.split('<').next()?.to_string();
        let name = match name.as_str() {
            "List" => "ArrayList",
            "Set" => "HashSet",
            "Map" => "HashMap",
            "Queue" | "Deque" => "ArrayDeque",
            "SortedSet" | "NavigableSet" => "TreeSet",
            "SortedMap" | "NavigableMap" => "TreeMap",
            "ArrayList" | "LinkedList" | "HashSet" | "LinkedHashSet" | "TreeSet" | "HashMap" | "LinkedHashMap" | "TreeMap" | "ArrayDeque"
            | "PriorityQueue" => return Some((key, value)),
            _ => return None,
        };
        let id = *self.files[STD].classes.get(&Sym::new(name))?;
        Some((key, self.instantiate(id, None, args)))
    }

    fn element_place(&mut self, object: Expr, index: &[ast::Expr], span: Span) -> Place {
        if object.ty.is_error() {
            index.iter().for_each(|i| drop(self.expr(i, None)));
            return Place::Error;
        }
        if let [_, second, ..] = index {
            if [self.types.elem(object.ty), self.types.fixed(object.ty).map(|f| f.0)].iter().any(|e| e.is_some())
                || self.types.is_ptr(object.ty)
            {
                let d = Diagnostic::error(second.span, "arrays take one index at a time");
                self.report(d.help("write `a[i][j]`"));
                return Place::Error;
            }
        }
        if let Some(elem) = self.types.elem(object.ty) {
            let mut index = self.expr(&index[0], Some(Ty::INT));
            if self.is_cell(index.ty) {
                return self.cell_place(object, elem, index, span);
            }
            index = self.coerce(index, Ty::INT);
            let e = ExprKind::Index(Box::new(object), Box::new(index));
            return Place::At(Expr::new(e, elem, span));
        }
        if let Some((elem, length)) = self.types.fixed(object.ty) {
            let index = self.expr_to(&index[0], Ty::INT);
            if let Some(&ir::Const::Int(i)) = index.as_const() {
                if i < 0 || i >= i128::from(length) {
                    self.report(
                        Diagnostic::error(index.span, format!("there is no element {i}"))
                            .help(format!("the array has {length} elements, and the first one is 0")),
                    );
                    return Place::Error;
                }
            }
            let e = ExprKind::Index(Box::new(object), Box::new(index));
            return Place::At(Expr::new(e, elem, span));
        }
        if self.types.is_ptr(object.ty) {
            let index = self.expr(&index[0], None);
            return self.place_or_error(index, |c, index| c.pointer_element(object, index, span));
        }
        let shown = self.show(object.ty);
        let getters = self.operators_on(object.ty, self.getter(object.ty));
        if getters.is_empty() {
            index.iter().for_each(|i| drop(self.expr(i, None)));
            self.error(span, format!("`{shown}` has no elements to take with `[ ]`"));
            return Place::Error;
        }
        let mut sigs: Vec<_> = getters.into_iter().map(|m| self.signature(m)).collect();
        let takes_two = sigs.iter().all(|s| s.params.len() == 2);
        sigs.retain(|s| s.params.len() == index.len());
        if let [sig] = &sigs[..] {
            let index = index.iter().zip(&sig.params).map(|(i, ty)| self.expr_to(i, *ty)).collect();
            return Place::Operator { object, index, ty: sig.ret };
        }
        let index: Vec<Expr> = index.iter().map(|i| self.expr(i, None)).collect();
        if index.iter().any(|i| i.ty.is_error()) {
            return Place::Error;
        }
        let Some(sig) = sigs.into_iter().find(|s| self.all_fit(&index, &s.params)) else {
            let types: Vec<String> = index.iter().map(|i| self.show(i.ty)).collect();
            let given = types.join(", ");
            let mut d = Diagnostic::error(span, format!("`{shown}` has no elements for an index of `{given}`"));
            if takes_two && index.len() == 1 {
                d = d.help("it takes two at once: `x[row, column]`");
            }
            self.report(d);
            return Place::Error;
        };
        let index = index.into_iter().zip(&sig.params).map(|(i, ty)| self.coerce(i, *ty)).collect();
        Place::Operator { object, index, ty: sig.ret }
    }

    fn is_cell(&self, ty: Ty) -> bool {
        let TyKind::Struct(c) = *self.types.kind(ty) else { return false };
        self.special.cell == Some(self.class(c).template)
    }

    /// `grid[cell]`, which is `grid[cell.row][cell.column]`
    fn cell_place(&mut self, grid: Expr, row: Ty, cell: Expr, span: Span) -> Place {
        let at = cell.span;
        let TyKind::Struct(class) = *self.types.kind(cell.ty) else { unreachable!("it is a `Cell`") };
        let mut store = Vec::new();
        let cell = self.once_into(cell, &mut store);
        let part = |i| Box::new(Expr::new(ExprKind::Field(Box::new(cell.clone()), class, i), Ty::INT, at));
        // The cell is worked out first, and is still known behind the block.
        let grid = Expr { ty: grid.ty, span: grid.span, kind: ExprKind::Block(store, Box::new(grid)) };
        let shown = self.show(grid.ty);
        let row_of = Expr::new(ExprKind::Index(Box::new(grid), part(0)), row, span);
        if let Some(elem) = self.types.elem(row) {
            return Place::At(Expr::new(ExprKind::Index(Box::new(row_of), part(1)), elem, span));
        }
        let getters = self.operators_on(row, self.getter(row));
        let sig = getters.into_iter().map(|m| self.signature(m)).find(|s| s.params == [Ty::INT]);
        let Some(sig) = sig else {
            let d = Diagnostic::error(at, format!("`{shown}` has only rows, so it cannot be used with a `Cell`"));
            self.report(d.help("a grid is an array of arrays or of texts, such as `char[][]` or `String[]`"));
            return Place::Error;
        };
        Place::Operator { object: row_of, index: vec![*part(1)], ty: sig.ret }
    }

    fn operators_on(&mut self, ty: Ty, name: &str) -> Vec<TemplateId> {
        self.class_for(ty).map_or(Vec::new(), |c| self.methods_named(c, Sym::new(name)))
    }

    fn all_fit(&mut self, values: &[Expr], params: &[Ty]) -> bool {
        values.len() == params.len() && values.iter().zip(params).all(|(v, ty)| self.can_coerce(v, *ty))
    }

    pub(crate) fn get_element(&mut self, object: Expr, index: Vec<Expr>, span: Span) -> Expr {
        self.call_operator(self.getter(object.ty), object, index, span)
    }

    /// What `x[i]` calls. For a `String`, it is `charAt`, which loops know how to make fast.
    fn getter(&self, ty: Ty) -> &'static str {
        if ty == Ty::STRING { "charAt" } else { "operator[]" }
    }

    pub(crate) fn set_element(&mut self, mut object: Expr, mut index: Vec<Expr>, value: Expr, span: Span) -> Expr {
        if self.is_string(object.ty) {
            self.check_text_change(&mut object, span);
        }
        index.push(value);
        self.call_operator("operator[]=", object, index, span)
    }

    /// Calls an operator method whose arguments have already been checked.
    fn call_operator(&mut self, name: &str, object: Expr, args: Vec<Expr>, span: Span) -> Expr {
        let mut found = self.operators_on(object.ty, name);
        if found.len() > 1 {
            found.retain(|m| {
                let sig = self.signature(*m);
                self.all_fit(&args, &sig.params)
            });
        }
        let Some(m) = found.into_iter().next() else {
            let shown = self.show(object.ty);
            let mut d = Diagnostic::error(span, format!("the elements of `{shown}` cannot be changed with `[ ]`"));
            if object.ty == Ty::STRING {
                d = d.help("a `String` never changes; make it a `string`, which can");
            }
            self.report(d);
            return Expr::error(span);
        };
        let sig = self.signature(m);
        if self.template(m).owner.is_some_and(|c| self.class(c).has_any) && name.ends_with("]=") {
            let values: Vec<Option<Expr>> = args.iter().cloned().map(Some).collect();
            self.check_known(m, &values);
        }
        let (callee, object) = self.callee_on(object, m, Vec::new());
        let mut values = vec![object];
        for (arg, ty) in args.into_iter().zip(&sig.params) {
            values.push(self.coerce(arg, *ty));
        }
        Expr::new(ExprKind::Call(callee, values), sig.ret, span)
    }

    // ----- places -----

    /// Checks something that is assigned to. `reads` is true when the old value is used as
    /// well, as in `x += 1`.
    pub(crate) fn place(&mut self, target: &ast::Expr, reads: bool) -> Place {
        let target = strip_parens(target);
        let span = target.span;
        if let Ast::Name(name) = target.kind {
            self.explain_name(name, span);
        }
        match &target.kind {
            Ast::Name(name) => match self.find_name(*name, span) {
                Some(Named::Local(id)) => {
                    if reads {
                        self.name(*name, span);
                    }
                    self.assign_local(id, span);
                    Place::At(self.variable_value(id, span))
                }
                Some(Named::Alias(alias)) => {
                    if alias.is_final {
                        self.cannot_change(name.as_str(), span, alias.span);
                    }
                    let place = alias.at(span);
                    self.place(&place, reads)
                }
                Some(Named::Field(object, owner, i)) => {
                    self.check_final_field(&object, owner, i, span);
                    let mut place = self.field_of(object, owner, i, span, span);
                    self.check_change(&mut place, span);
                    Place::At(place)
                }
                Some(Named::Global(id)) => self.global_place(id, span),
                Some(Named::NoObject) => {
                    self.no_object(*name, span);
                    Place::Error
                }
                None => {
                    self.unknown_name(*name, span, "variable");
                    Place::Error
                }
            },
            Ast::Field { base, name, name_span } => {
                if let Base::Class(c) = self.quiet_base(base) {
                    if let Some(id) = self.find_static(c, *name) {
                        self.explain_type(&path_of(base).unwrap(), base.span);
                        self.explain_global(id, *name_span);
                        return self.global_place(id, span);
                    }
                }
                let mut e = self.field(base, *name, *name_span, span);
                match &e.kind {
                    ExprKind::Field(object, owner, i) => {
                        let (object, owner, i) = (object.clone(), *owner, *i);
                        self.check_final_field(&object, owner, i, span);
                        self.check_change(&mut e, span);
                        Place::At(e)
                    }
                    ExprKind::Global(id) => self.global_place(*id, span),
                    ExprKind::ArrayLength(_) => {
                        self.report(
                            Diagnostic::error(span, "the length of an array cannot change")
                                .help("a `List` can grow: `new ArrayList<int>()`"),
                        );
                        Place::Error
                    }
                    _ if e.ty.is_error() => Place::Error,
                    ExprKind::Call(_, args)
                        if args.first().and_then(|a| self.types.class_of(a.ty)).is_some_and(|c| self.class(c).kind == ClassKind::Record) =>
                    {
                        let msg = format!("`{name}` is part of a record, so its value cannot change");
                        self.report(Diagnostic::error(span, msg).help("make a new record, or use a class"));
                        Place::Error
                    }
                    ExprKind::Call(..) => {
                        let msg = format!("`{name}` can only be read, because the type of the object has a `?`");
                        self.report(
                            Diagnostic::error(span, msg)
                                .help("write the type instead of `?`, or let a method of the class change it"),
                        );
                        Place::Error
                    }
                    _ => {
                        self.error(span, "this cannot be assigned to");
                        Place::Error
                    }
                }
            }
            Ast::Index(base, index) => {
                let object = self.collection(base, true);
                let mut place = self.element_place(object, index, span);
                if let Place::At(e) = &mut place {
                    self.check_change(e, span);
                }
                place
            }
            Ast::Unary(ast::UnOp::Deref, pointer) => {
                let pointer = self.expr(pointer, None);
                self.place_or_error(pointer, |c, pointer| c.pointee_of(pointer, span))
            }
            _ => {
                let e = self.expr(target, None);
                if !e.ty.is_error() {
                    self.error(span, "this cannot be assigned to");
                }
                Place::Error
            }
        }
    }

    /// The place that `f` finds with the help of a value, unless one of the two has a mistake.
    fn place_or_error(&mut self, value: Expr, f: impl FnOnce(&mut Self, Expr) -> Expr) -> Place {
        if value.ty.is_error() {
            return Place::Error;
        }
        let place = f(self, value);
        if place.ty.is_error() { Place::Error } else { Place::At(place) }
    }

    /// The static field that `base.name` stands for, if it does.
    pub(crate) fn static_field(&mut self, base: &ast::Expr, name: Sym) -> Option<GlobalId> {
        match self.quiet_base(base) {
            Base::Class(c) => self.find_static(c, name),
            _ => None,
        }
    }

    /// Finds out whether something is a class, without reporting mistakes.
    fn quiet_base(&mut self, e: &ast::Expr) -> Base {
        let Some(path) = path_of(e) else { return Base::Error };
        if self.find_name(path[0], e.span).is_some() {
            return Base::Error;
        }
        match self.find_type(&path) {
            Some(TypeName::Class(id, _)) => Base::Class(self.class_templates[id.0 as usize].raw),
            _ => Base::Error,
        }
    }

    fn global_place(&mut self, id: GlobalId, span: Span) -> Place {
        self.use_global(id);
        let decl = self.global_decl(id);
        let in_own_init = decl.class.is_some() && self.fns.last().is_some_and(|cx| {
            cx.constructs.is_some_and(|c| Some(self.class(c).template) == decl.class)
        });
        if decl.is_final && !in_own_init {
            let g = &self.globals[id.0 as usize];
            let (name, first) = (g.name.clone(), g.span);
            self.cannot_change(&name, span, first);
        }
        Place::At(Expr::new(ExprKind::Global(id), self.globals[id.0 as usize].ty, span))
    }

    /// A `final` field only gets its value while the object is made.
    fn check_final_field(&mut self, object: &Expr, owner: ClassId, index: u32, span: Span) {
        let field = &self.class(owner).fields[index as usize];
        if !field.is_final {
            return;
        }
        let (name, first) = (field.name, field.span);
        let is_this = match &object.kind {
            ExprKind::Deref(p) => matches!(p.kind, ExprKind::Local(LocalId(0))),
            kind => matches!(kind, ExprKind::Local(LocalId(0))),
        };
        if !is_this || self.cx().constructs != Some(owner) || self.cx().is_lambda {
            self.cannot_change(name.as_str(), span, first);
        }
    }

    /// Checks that a `string` may be changed where it is, by a method or with `[ ]`.
    pub(crate) fn check_text_change(&mut self, text: &mut Expr, span: Span) {
        self.check_change(text, span);
        let mut place = &*text;
        loop {
            place = match &place.kind {
                ExprKind::Field(object, owner, i) => {
                    self.check_final_field(object, *owner, *i, span);
                    if !self.types.is_struct(object.ty) {
                        return;
                    }
                    object
                }
                ExprKind::Index(array, _) if self.types.fixed(array.ty).is_some() => array,
                ExprKind::Unwrap(of) => of,
                ExprKind::Global(id) => return drop(self.global_place(*id, span)),
                ExprKind::Deref(p) if self.is_reference(p) => p,
                ExprKind::Local(id) => {
                    let (id, cx) = (*id, self.fns.last().unwrap());
                    let (name, info) = (cx.locals[id.0 as usize].name, &cx.info[id.0 as usize]);
                    let is_captured = cx.captures.iter().any(|(_, l)| *l == id);
                    let own = info.is_final.then_some(info.span);
                    let outside = if is_captured { self.final_outside(id) } else { None };
                    if let (Some(decl), true) = (outside.or(own), name.as_str() != "this") {
                        self.cannot_change(name.as_str(), span, decl);
                    }
                    return;
                }
                _ => return,
            }
        }
    }

    pub(crate) fn cannot_change(&mut self, name: &str, span: Span, decl: Span) {
        self.report(
            Diagnostic::error(span, format!("`{name}` is `final`, so its value cannot change"))
                .note(decl, "it is declared here"),
        );
    }

    fn assign_local(&mut self, id: LocalId, span: Span) {
        let cx = self.fns.last_mut().unwrap();
        let info = &cx.info[id.0 as usize];
        let depth = cx.targets.iter().filter(|t| t.is_loop).count();
        let is_captured = cx.captures.iter().any(|(_, l)| *l == id);
        // A variable declared without a value may be given one later, once.
        let is_first = cx.flow.unset.contains(&id)
            && !cx.flow.set.contains(&id)
            && info.loop_depth == depth;
        let (is_final, decl) = (info.is_final, info.span);
        cx.flow.unset.remove(&id);
        cx.flow.set.insert(id);
        cx.assigned.push(id);
        if is_first {
            return;
        }
        let local = &mut cx.locals[id.0 as usize];
        local.mutated = true;
        if let Some(cell) = local.cell {
            self.cells[cell.0 as usize].mutated = true;
        }
        let name = local.name;
        let outside = if is_captured { self.final_outside(id) } else { None };
        if is_final || outside.is_some() {
            self.cannot_change(name.as_str(), span, outside.unwrap_or(decl));
        }
    }

    /// Where a captured variable is declared, if it is `final` there.
    fn final_outside(&self, id: LocalId) -> Option<Span> {
        let cell = self.fns.last().unwrap().locals[id.0 as usize].cell;
        self.fns.iter().rev().skip(1).find_map(|cx| {
            let i = cx.locals.iter().position(|l| l.cell == cell)?;
            cx.info[i].is_final.then_some(cx.info[i].span)
        })
    }

    // ----- text -----

    /// Prepares a value for being printed or joined to other text.
    pub(crate) fn text_part(&mut self, e: Expr) -> Expr {
        let (ty, span) = (e.ty, e.span);
        if ty == Ty::VOID {
            self.no_value(span, "this gives no value that could be turned into text");
            return Expr::error(span);
        }
        if self.types.is_ptr(ty) {
            return self.pointer_text(e);
        }
        let is_struct = self.types.is_struct(self.types.unboxed(ty).unwrap_or(ty));
        if ty == Ty::STRING || !(self.types.is_ref(ty) || is_struct) || ty == Ty::NULL {
            return e;
        }
        let Some(callee) = self.to_string_callee(ty) else { return Expr::error(span) };
        if is_struct {
            return self.struct_text(e, callee);
        }
        Expr::new(ExprKind::Text(Box::new(e), callee), Ty::STRING, span)
    }

    fn to_string_callee(&mut self, ty: Ty) -> Option<Callee> {
        let c = self.class_for(ty)?;
        let found = self.methods_named(c, Sym::new("toString"));
        let m = found.into_iter().find(|m| self.template(*m).ast.params.is_empty())?;
        Some(self.method_callee(m, Vec::new()))
    }
}
