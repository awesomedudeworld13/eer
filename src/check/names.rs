//! What a name in the code of a function refers to: a local variable, a field, a method or
//! something declared outside of any class.

use super::*;
use crate::ast::Visibility;
use crate::diag::closest;
use crate::ir::{Expr, ExprKind};

/// What a plain name stands for.
pub(crate) enum Named {
    Local(LocalId),
    /// `auto& x`: another name for a place.
    Alias(Rc<super::refs::Alias>),
    /// A field of `this`, or of the object around it.
    Field(Expr, ClassId, u32),
    Global(GlobalId),
    /// A field, but there is no object here that has it.
    NoObject,
}

/// The methods that a plain name in a call stands for.
pub(crate) struct Methods {
    pub found: Vec<TemplateId>,
    /// The object they are called on. Static methods do not need one.
    pub object: Option<Expr>,
}

impl<'a> Checker<'a> {
    // ----- local variables -----

    pub(crate) fn declare_this(&mut self, ty: Ty) -> LocalId {
        let name = Sym::new("this");
        let id = self.new_local(name, ty, true, Span::default());
        self.cx().locals[id.0 as usize].shown = true;
        self.cx().scopes[0].push((name, id));
        id
    }

    pub(crate) fn declare_local(&mut self, name: Sym, ty: Ty, is_final: bool, span: Span) -> LocalId {
        // A lambda cannot reuse the name of a variable around it, as in Java. Only an `each` can stand inside another.
        let is_hidden = name.as_str() == super::fused::EACH_PLACE;
        let mut depth = self.fns.len() - 1;
        while !is_hidden {
            let cx = &self.fns[depth];
            if let Some(first) = find_in(cx, name) {
                let first = cx.info[first.0 as usize].span;
                self.already_declared(name, span, first);
                break;
            }
            if !cx.is_lambda {
                break;
            }
            depth -= 1;
        }
        let id = self.new_local(name, ty, is_final, span);
        self.cx().locals[id.0 as usize].shown = true;
        self.cx().scopes.last_mut().unwrap().push((name, id));
        self.explain_local(id, span);
        if super::ask::is_mark(name) {
            self.no_suggestions();
        }
        id
    }

    /// Creates a variable that no name refers to.
    pub(crate) fn new_local(&mut self, name: Sym, ty: Ty, is_final: bool, span: Span) -> LocalId {
        let cx = self.cx();
        let loop_depth = cx.targets.iter().filter(|t| t.is_loop).count();
        let (cell, mutated, hoisted) = (None, false, false);
        cx.locals.push(ir::Local { name, ty, cell, mutated, hoisted, shown: false });
        cx.info.push(LocalInfo { is_final, loop_depth, span, is_early: false, constant: None, alias: None, place: None, by_ref: false });
        LocalId(cx.locals.len() as u32 - 1)
    }

    /// Runs `f` in a scope of its own.
    pub(crate) fn scoped<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let names = self.env.names.clone();
        self.cx().scopes.push(Vec::new());
        let result = f(self);
        self.cx().scopes.pop();
        self.env.names = names;
        result
    }

    /// Finds a local variable of this function, or of the functions around a lambda.
    pub(crate) fn find_local(&mut self, name: Sym) -> Option<LocalId> {
        self.find_local_at(self.fns.len().checked_sub(1)?, name)
    }

    fn find_local_at(&mut self, depth: usize, name: Sym) -> Option<LocalId> {
        let cx = &self.fns[depth];
        if let Some(id) = find_in(cx, name) {
            return Some(id);
        }
        if !cx.is_lambda {
            return None;
        }
        let outer = self.find_local_at(depth - 1, name)?;
        if let Some(alias) = self.fns[depth - 1].info[outer.0 as usize].alias.clone() {
            // The lambda captures what the place consists of.
            return Some(self.alias_at(depth, name, alias));
        }
        Some(self.capture(depth, outer))
    }

    /// Makes a variable of the function below visible in the lambda at `depth`.
    fn capture(&mut self, depth: usize, outer: LocalId) -> LocalId {
        let cell = self.cell_of(depth - 1, outer);
        let cx = &self.fns[depth - 1];
        let local = &cx.locals[outer.0 as usize];
        let (name, mut ty) = (local.name, local.ty);
        if cx.info[outer.0 as usize].by_ref {
            let span = cx.info[outer.0 as usize].span;
            self.keeps_reference(name, span);
            if let TyKind::Ptr(to, _) = *self.types.kind(ty) {
                ty = to;
            }
        }
        let cx = &self.fns[depth - 1];
        let is_unset = cx.flow.live && cx.flow.unset.contains(&outer);
        let is_early = (is_unset && cx.initializing != Some(outer)) || cx.info[outer.0 as usize].is_early;
        if is_unset {
            // It gets its value after the lambda is made, so they have to share it.
            self.cells[cell.0 as usize].mutated = true;
        }
        if let (TyKind::Ptr(this, _), "this") = (self.types.kind(ty), name.as_str()) {
            // The struct may be gone when the lambda runs, so that has a copy.
            ty = *this;
        }
        let id = self.add_capture(depth, cell, name, ty);
        self.fns[depth].info[id.0 as usize].is_early |= is_early;
        id
    }

    fn add_capture(&mut self, depth: usize, cell: CellId, name: Sym, ty: Ty) -> LocalId {
        let cx = &mut self.fns[depth];
        if let Some((_, id)) = cx.captures.iter().find(|(c, _)| *c == cell) {
            return *id;
        }
        let id = LocalId(cx.locals.len() as u32);
        let (mutated, hoisted) = (false, false);
        cx.locals.push(ir::Local { name, ty, cell: Some(cell), mutated, hoisted, shown: true });
        let is_final = name.as_str() == "this";
        let span = self.cell_spans[cell.0 as usize];
        cx.info.push(LocalInfo { is_final, loop_depth: 0, span, is_early: false, constant: None, alias: None, place: None, by_ref: false });
        cx.captures.push((cell, id));
        id
    }

    /// The value of a `final` variable that is known already. It needs no capture.
    pub(crate) fn local_constant(&self, name: Sym) -> Option<(ir::Const, Ty)> {
        let mut depth = self.fns.len().checked_sub(1)?;
        loop {
            let cx = &self.fns[depth];
            if let Some(id) = find_in(cx, name) {
                let value = cx.info[id.0 as usize].constant.clone()?;
                return Some((value, cx.locals[id.0 as usize].ty));
            }
            if !cx.is_lambda {
                return None;
            }
            depth -= 1;
        }
    }

    /// The identity that a variable has in all functions that use it.
    pub(crate) fn cell_of(&mut self, depth: usize, id: LocalId) -> CellId {
        let local = &mut self.fns[depth].locals[id.0 as usize];
        if let Some(cell) = local.cell {
            return cell;
        }
        let cell = CellId(self.cells.len() as u32);
        local.cell = Some(cell);
        self.cells.push(ir::Cell { mutated: local.mutated });
        self.cell_spans.push(self.fns[depth].info[id.0 as usize].span);
        cell
    }

    /// A variable that the local class around this code took from the function around it.
    fn class_variable(&mut self, class: ClassId, name: Sym) -> Option<LocalId> {
        let var = self.class(class).captures.iter().find(|v| v.name == name)?.clone();
        let depth = self.fns.len().checked_sub(1)?;
        let id = self.variable_at(depth, var.cell)?;
        self.fns[depth].info[id.0 as usize].constant = var.constant;
        Some(id)
    }

    /// Finds a variable by its identity, wherever this function can get at it.
    pub(crate) fn variable(&mut self, cell: CellId) -> Option<LocalId> {
        self.variable_at(self.fns.len().checked_sub(1)?, cell)
    }

    fn variable_at(&mut self, depth: usize, cell: CellId) -> Option<LocalId> {
        let cx = &self.fns[depth];
        if let Some(i) = cx.locals.iter().position(|l| l.cell == Some(cell)) {
            return Some(LocalId(i as u32));
        }
        if cx.is_lambda {
            let outer = self.variable_at(depth - 1, cell)?;
            return Some(self.capture(depth, outer));
        }
        // A static method has no object that could hold the variable.
        find_in(cx, Sym::new("this"))?;
        let class = self.env.class?;
        let var = self.class(class).captures.iter().find(|v| v.cell == cell)?.clone();
        Some(self.add_capture(depth, cell, var.name, var.ty))
    }

    // ----- fields and other variables -----

    /// The object that this code belongs to.
    pub(crate) fn this(&mut self, span: Span) -> Option<Expr> {
        let id = self.find_local(Sym::new("this"))?;
        let ty = self.cx().locals[id.0 as usize].ty;
        let this = Expr::new(ExprKind::Local(id), ty, span);
        // The methods of a struct get its address.
        Some(self.pointee(this))
    }

    /// The object of the given class that this code belongs to, which may be one around `this`.
    pub(crate) fn enclosing(&mut self, class: ClassId, span: Span) -> Option<Expr> {
        let object = self.this(span)?;
        self.outward(object, self.env.class?, class, span)
    }

    /// Goes from an object of the class `level` to the object of `class` around it.
    pub(crate) fn outward(
        &mut self,
        mut object: Expr,
        mut level: ClassId,
        class: ClassId,
        span: Span,
    ) -> Option<Expr> {
        while !self.is_subclass(level, class) {
            let field = self.outer_field(level)?;
            let outer = self.class(level).outer?;
            let ty = self.class(outer).ty;
            object = Expr::new(ExprKind::Field(Box::new(object), level, field), ty, span);
            level = outer;
        }
        Some(object)
    }

    /// True in the arguments of `super(...)`, where `this` cannot be used yet.
    fn is_before_super(&self) -> bool {
        self.fns.iter().rev().take_while(|cx| cx.is_lambda || cx.before_super).any(|cx| cx.before_super)
    }

    pub(crate) fn find_name(&mut self, name: Sym, span: Span) -> Option<Named> {
        if let Some(id) = self.find_local(name) {
            return Some(match &self.cx().info[id.0 as usize].alias {
                Some(alias) => Named::Alias(alias.clone()),
                None => Named::Local(id),
            });
        }
        if let Some(id) = self.anchored.get(&name) {
            return Some(Named::Global(*id));
        }
        let mut level = self.env.class;
        while let Some(c) = level {
            if let Some((owner, i)) = self.find_field(c, name) {
                if self.is_before_super() && level == self.env.class {
                    return Some(Named::NoObject);
                }
                return Some(match self.enclosing(c, span) {
                    Some(object) => Named::Field(object, owner, i),
                    None => Named::NoObject,
                });
            }
            if let Some(global) = self.find_static(c, name) {
                return Some(Named::Global(global));
            }
            if let Some(id) = self.class_variable(c, name) {
                return Some(Named::Local(id));
            }
            let aliases = self.class_aliases.get(&self.class(c).template);
            if let Some((_, alias)) = aliases.and_then(|a| a.iter().find(|(n, _)| *n == name)) {
                return Some(Named::Alias(alias.clone()));
            }
            level = self.class(c).outer;
        }
        let constant = |c: &mut Self| {
            let is_known = matches!(name.as_str(), "PI" | "E") && !c.files[c.env.file].is_java;
            let math = c.special.math.filter(|_| is_known && c.find_type(&[name]).is_none())?;
            c.find_static(c.class_templates[math.0 as usize].raw, name)
        };
        self.find_global(name).or_else(|| constant(self)).map(Named::Global)
    }

    /// Finds what a call of a plain name can refer to: methods of the classes around the code,
    /// from the inside out, and then functions.
    pub(crate) fn find_callable(&mut self, name: Sym, span: Span) -> Methods {
        let mut level = self.env.class;
        while let Some(c) = level {
            let found = self.methods_named(c, name);
            if !found.is_empty() && !self.is_basic_copy(&found) {
                let object = if self.is_before_super() && level == self.env.class {
                    None
                } else {
                    self.enclosing(c, span)
                };
                return Methods { found, object };
            }
            level = self.class(c).outer;
        }
        let mut found = self.find_functions(name);
        let mut object = None;
        if let (true, Some(c)) = (found.is_empty() && name.as_str() == "clone", self.env.class) {
            found = self.methods_named(c, name);
            object = if self.is_before_super() { None } else { self.enclosing(c, span) };
        }
        Methods { found, object }
    }

    /// Whether this is only the `clone()` that every object has. It must not get in the way of a
    /// function of the program.
    fn is_basic_copy(&self, found: &[TemplateId]) -> bool {
        let of_object = |m: &TemplateId| self.template(*m).owner == Some(ClassId::OBJECT);
        matches!(found, [m] if self.template(*m).ast.name.as_str() == "clone" && of_object(m))
    }

    /// Whether one of the classes around this code has a method with this name.
    pub(crate) fn has_method(&mut self, name: Sym) -> bool {
        let mut level = self.env.class;
        while let Some(c) = level {
            let found = self.methods_named(c, name);
            if !found.is_empty() && !self.is_basic_copy(&found) {
                return true;
            }
            level = self.class(c).outer;
        }
        false
    }

    /// Finds a variable that is declared outside any function and class, or imported.
    pub(crate) fn find_global(&mut self, name: Sym) -> Option<GlobalId> {
        let own = self.files[self.env.file].globals.get(&name).copied();
        own.or_else(|| self.imported_static(name)).or_else(|| {
            self.search_order().find_map(|f| self.files[f].globals.get(&name).copied())
        })
    }

    /// All functions called `name` in the nearest file that declares one, or the imported ones.
    pub(crate) fn find_functions(&mut self, name: Sym) -> Vec<TemplateId> {
        if let Some(own) = self.files[self.env.file].funcs.get(&name) {
            return own.clone();
        }
        let mut imported = Vec::new();
        for class in self.classes_with_static(name) {
            imported.extend(self.static_methods(class, name));
        }
        if !imported.is_empty() {
            return imported;
        }
        self.search_order().find_map(|f| self.files[f].funcs.get(&name).cloned()).unwrap_or_default()
    }

    fn imported_static(&mut self, name: Sym) -> Option<GlobalId> {
        let classes = self.classes_with_static(name);
        classes.into_iter().find_map(|c| self.find_static(c, name))
    }

    pub(crate) fn static_methods(&mut self, class: ClassId, name: Sym) -> Vec<TemplateId> {
        let mut found = self.methods_named(class, name);
        found.retain(|m| {
            let t = self.template(*m);
            t.is_static && t.ast.mods.vis != Visibility::Private
        });
        found
    }

    /// The classes from which `import static` may take this name. One that asks for just this
    /// name goes before one that asks for all.
    fn classes_with_static(&mut self, name: Sym) -> Vec<ClassId> {
        let imports = &self.files[self.env.file].static_imports;
        if imports.is_empty() {
            return Vec::new();
        }
        let of = |what: &str| imports.iter().filter(|i| i.1.as_str() == what).map(|i| i.0.clone()).collect();
        let (named, all): (Vec<Vec<Sym>>, Vec<Vec<Sym>>) = (of(name.as_str()), of("*"));
        named.iter().chain(&all).filter_map(|path| self.imported_class(path)).collect()
    }

    /// The class that an import names, seen from outside all classes.
    pub(crate) fn imported_class(&mut self, path: &[Sym]) -> Option<ClassId> {
        let env = Env { file: self.env.file, ..Env::default() };
        let env = std::mem::replace(&mut self.env, env);
        let before = std::mem::replace(&mut self.in_import, true);
        let first = path.iter().position(|s| s.as_str().starts_with(char::is_uppercase));
        let found = first.and_then(|first| self.find_type(&path[first..]));
        self.env = env;
        self.in_import = before;
        match found? {
            TypeName::Class(id, _) => Some(self.class_templates[id.0 as usize].raw),
            TypeName::Param(_) => None,
        }
    }

    /// Finds `Entry` after `import java.util.Map.Entry;` or `import java.util.Map.*;`.
    pub(crate) fn imported_type(&mut self, name: Sym) -> Option<TypeName> {
        // Imports do not depend on each other.
        if self.in_import {
            return None;
        }
        let scope = &self.files[self.env.file];
        let imports = scope.imports.iter().chain(&scope.static_imports);
        let fits = |i: &&(Vec<Sym>, Sym)| i.1 == name || i.1.as_str() == "*";
        let is_class = |s: &Sym| s.as_str().starts_with(char::is_uppercase);
        let paths: Vec<Vec<Sym>> = imports
            .filter(fits)
            .filter(|i| i.0.iter().any(is_class) && !i.0.contains(&name))
            .map(|i| i.0.clone())
            .collect();
        paths.iter().find_map(|path| {
            let class = self.imported_class(path)?;
            self.nested_type(class, name)
        })
    }

    /// A file sees its own declarations first, then those of the files that it imports, those of
    /// all others, and the standard library's last. The standard library sees nothing but itself.
    pub(crate) fn search_order(&self) -> impl Iterator<Item = usize> + '_ {
        let own = self.env.file;
        let near = &self.files[own].near;
        let others = 1..if own == STD { 1 } else { self.files.len() };
        let others = others.filter(move |f| *f != own && !near.contains(f));
        let std = if own == STD { None } else { Some(STD) };
        std::iter::once(own).chain(near.iter().copied()).chain(others).chain(std)
    }

    // ----- access -----

    /// Whether this code may use a member with the given visibility. Everything inside one
    /// outermost class shares its private members.
    pub(crate) fn may_use(&self, owner: ClassId, vis: Visibility) -> bool {
        if vis != Visibility::Private || self.env.sees_all {
            return true;
        }
        let Some(own) = self.env.class else { return false };
        self.outermost(own) == self.outermost(owner)
    }

    fn outermost(&self, mut c: ClassId) -> ClassTemplateId {
        while let Some(outer) = self.class(c).outer {
            c = outer;
        }
        self.class(c).template
    }

    // ----- mistakes -----

    pub(crate) fn no_object(&mut self, name: Sym, span: Span) {
        let d = if self.is_before_super() {
            Diagnostic::error(span, format!("`{name}` cannot be used before the object is ready"))
                .help("the arguments of `super(...)` and `this(...)` come first")
        } else {
            Diagnostic::error(span, format!("`{name}` belongs to an object, but there is none here"))
                .help(format!("this code is `static`; call it on an object: `object.{name}`"))
        };
        self.report(d);
    }

    /// An assignment to a name that does not exist. With a type, it may be meant as a declaration.
    pub(crate) fn unknown_name_or_new(&mut self, name: Sym, span: Span, ty: Option<String>) {
        let Some(ty) = ty else { return self.unknown_name(name, span, "variable") };
        let count = self.diags.len();
        self.unknown_name(name, span, "variable");
        if let Some(d) = self.diags.get_mut(count).filter(|d| d.help.is_empty()) {
            d.help.push(format!("to make a new one, start with its type: `{ty} {name} = ...;`"));
            // One message is enough.
            let id = self.new_local(name, Ty::ERROR, false, span);
            self.cx().scopes.last_mut().unwrap().push((name, id));
        }
    }

    pub(crate) fn unknown_name(&mut self, name: Sym, span: Span, what: &str) {
        if super::ask::is_mark(name) {
            self.suggest_names();
        }
        if let Some(help) = self.help_for_missing(name) {
            self.report(Diagnostic::error(span, format!("`{name}` only exists in Java's code")).help(help));
            return;
        }
        if what == "variable" && !self.functions_called(name, span).is_empty() {
            self.function_without_type(name, span);
            return;
        }
        let mut d = Diagnostic::error(span, format!("there is no {what} called `{name}`"));
        let help = match name.as_str() {
            "len" => Some("it is `text.length()`, `array.length` or `list.size()`"),
            "range" => Some("it is `range(10)` or `range(1, 11)`"),
            "str" => Some("to make a text, write `\"\" + x`"),
            "endl" => Some("`print` ends the line by itself"),
            _ => None,
        };
        if let Some(help) = help {
            self.report(d.help(help));
            return;
        }
        let instead = match name.as_str() {
            "None" | "nil" | "nullptr" | "NULL" | "undefined" => Some("null"),
            "True" => Some("true"),
            "False" => Some("false"),
            "self" => Some("this"),
            "BigInteger" => Some("bigint"),
            "BigDecimal" => Some("decimal"),
            "println" | "echo" | "puts" | "cout" => Some("print"),
            "nextInt" | "nextLong" | "nextDouble" | "nextLine" | "readInt" => Some("input"),
            "cin" | "scanf" | "readLine" | "readln" | "gets" => Some("input"),
            "readWord" | "nextWord" | "inputToken" => Some("inputWord"),
            _ => None,
        };
        let is_function = what == "function";
        let mut candidates: Vec<&str> = Vec::new();
        if is_function {
            candidates.extend(["print", "input", "fromJson"]);
            for holder in [self.special.globals, self.special.math] {
                let holder = self.class_templates[holder.expect("part of the standard library").0 as usize].raw;
                for m in self.members(holder).methods.clone() {
                    let t = self.template(m);
                    if t.is_static && t.ast.mods.vis != ast::Visibility::Private {
                        candidates.push(t.ast.name.as_str());
                    }
                }
            }
        } else {
            for cx in &self.fns {
                candidates.extend(cx.scopes.iter().flatten().map(|(s, _)| s.as_str()));
            }
        }
        let mut level = self.env.class;
        while let Some(c) = level {
            for s in self.supertypes(c).iter().copied() {
                if is_function {
                    let methods = self.members(s).methods.clone();
                    candidates.extend(methods.iter().map(|m| self.template(*m).ast.name.as_str()));
                } else {
                    candidates.extend(self.members(s).fields.iter().map(|f| f.name.as_str()));
                    candidates.extend(self.class_template(s).statics.keys().map(|s| s.as_str()));
                }
            }
            level = self.class(c).outer;
        }
        for f in &self.files {
            if is_function {
                candidates.extend(f.funcs.keys().map(|s| s.as_str()));
            } else {
                candidates.extend(f.globals.keys().map(|s| s.as_str()));
                candidates.extend(f.classes.keys().map(|s| s.as_str()));
            }
        }
        if let Some(n) = instead.or_else(|| closest(name.as_str(), candidates.into_iter())) {
            d = d.help(format!("did you mean `{n}`?"));
        } else if what == "variable" && !self.find_functions(name).is_empty() {
            d = d.help(format!("`{name}` is a function; call it with `{name}(...)`"));
        }
        self.report(d);
    }
}

fn find_in(cx: &FnCtx, name: Sym) -> Option<LocalId> {
    cx.scopes.iter().rev().flat_map(|s| s.iter().rev()).find(|(n, _)| *n == name).map(|(_, id)| *id)
}
