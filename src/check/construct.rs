//! Creating objects: `new`, anonymous and local classes, and the calls between constructors.

use super::call::{node, Matched};
use super::class::CapturedVar;
use super::*;
use crate::ast::{Arg, ClassDecl, ExprKind as Ast, TypeExpr, TypeExprKind};
use crate::diag::closest;
use crate::ir::{Callee, Expr, ExprKind, New, Stmt, StmtKind};

/// `new String(...)` calls the static method with this name, because the size of a string is
/// part of the object.
const MAKE_STRING: &str = "make";

impl<'a> Checker<'a> {
    /// `new Type(args) { body }`, or `outer.new Type(args)`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new_object(
        &mut self,
        t: &TypeExpr,
        args: &[Arg],
        body: Option<&Rc<ClassDecl>>,
        outer: Option<Expr>,
        want: Option<Ty>,
        span: Span,
    ) -> Expr {
        let named = self.with_functions(args);
        let args = named.as_deref().unwrap_or(args);
        let (path, is_open) = match &t.kind {
            TypeExprKind::Named { path, args } => (path, args.is_empty()),
            TypeExprKind::Diamond { path } => (path, true),
            _ => {
                self.check_anyway(args);
                let ty = self.resolve_type(t);
                if !ty.is_error() {
                    let shown = self.show(ty);
                    self.report(
                        Diagnostic::error(t.span, format!("`{shown}` is not a class"))
                            .help(format!("for an array, write `new {shown}[length]`")),
                    );
                }
                return Expr::error(span);
            }
        };
        // A class inside that of `outer` can have the same name as another one.
        if outer.is_none() {
            self.explain_type(path, t.span);
        }
        let found = match &outer {
            Some(o) => self.types.class_of(o.ty).and_then(|c| self.nested_type(c, path[0])),
            None => self.find_type(path),
        };
        if let (Some(TypeName::Class(id, _)), true) = (found, outer.is_some()) {
            self.note_use(t.span, self.class_templates[id.0 as usize].ast.name_span);
        }
        if let Some(TypeName::Class(id, _)) = found.filter(|_| body.is_none()) {
            let raw = self.class_templates[id.0 as usize].raw;
            let constructors = if args.is_empty() { Vec::new() } else { self.constructors(raw) };
            if let Some(args) = self.with_lists(raw, &constructors, args) {
                return self.new_object(t, &args, body, outer, want, span);
            }
        }
        if let Some(TypeName::Class(id, _)) = found {
            self.suggest_field_args(id, args);
            let (own, fields) = self.split_field_args(id, args);
            if own.len() < args.len() {
                let object = self.new_object(t, &own, body, outer, want, span);
                if object.ty.is_error() {
                    return object;
                }
                return self.set_fields(object, fields);
            }
        }
        if let Some(TypeName::Class(id, around)) = found {
            let template = &self.class_templates[id.0 as usize];
            if is_open && !template.ast.type_params.is_empty() {
                if let Some(body) = body {
                    let c = self.infer_class(id, around, want.unwrap_or(Ty::ERROR));
                    let c = c.unwrap_or_else(|| {
                        let args = self.default_args(id, around);
                        self.instantiate(id, around, args)
                    });
                    let c = self.without_wildcards(c);
                    return self.new_anonymous(c, args, body, outer, span);
                }
                return self.new_inferred(id, around, args, outer, want, t.span, span);
            }
        }
        let ty = match (&found, &outer) {
            (Some(TypeName::Class(id, around)), Some(_)) => {
                let TypeExprKind::Named { args, .. } = &t.kind else { return Expr::error(span) };
                let args = args.iter().map(|a| self.type_arg(a)).collect();
                self.class_type(*id, *around, args, t.span)
            }
            _ => self.resolve_type(t),
        };
        if ty.is_error() {
            self.check_anyway(args);
            return Expr::error(span);
        }
        // `new BigInt("5")` makes a `bigint`.
        if let Some(value) = self.types.unboxed(ty).filter(|t| self.types.is_struct(*t)) {
            let class = self.types.class_of(value).unwrap();
            let value = self.construct(class, args, outer, span).unwrap_or_else(|| Expr::error(span));
            return self.coerce(value, ty);
        }
        // `new Integer(5)` is just the number.
        if let (Some(prim), [arg]) = (self.types.unboxed(ty), args) {
            let value = self.expr_to(&arg.value, prim);
            return self.coerce(value, ty);
        }
        if ty == Ty::STRING {
            let found = self.methods_named(ClassId::STRING, Sym::new(MAKE_STRING));
            let Some(m) = self.match_call(&found, "String", &[], args, None, None, span) else {
                return Expr::error(span);
            };
            let f = self.instance(m.id, m.type_args.clone());
            let values = self.with_defaults(m.id, &m.type_args, m.values);
            let call = Expr::new(ExprKind::Call(Callee::Func(f), values), ty, span);
            return super::call::after(m.before, call);
        }
        let Some(class) = self.types.class_of(ty) else {
            self.check_anyway(args);
            let shown = self.show(ty);
            self.error(t.span, format!("`{shown}` cannot be created with `new`"));
            return Expr::error(span);
        };
        let class = self.without_wildcards(class);
        if let Some(body) = body {
            return self.new_anonymous(class, args, body, outer, span);
        }
        if !self.check_creatable(class, t.span) {
            self.check_anyway(args);
            return Expr::error(span);
        }
        self.construct(class, args, outer, span).unwrap_or_else(|| Expr::error(span))
    }

    /// Separates the arguments that no constructor has a parameter for, but that are named like a
    /// field: `new XGBoost(rounds = 200)` creates an object and then sets its field `rounds`.
    fn split_field_args(&mut self, id: ClassTemplateId, args: &[Arg]) -> (Vec<Arg>, Vec<Arg>) {
        if args.iter().all(|a| a.name.is_none()) {
            return (args.to_vec(), Vec::new());
        }
        let raw = self.class_templates[id.0 as usize].raw;
        let mut params: Vec<Sym> = Vec::new();
        for m in self.constructors(raw) {
            params.extend(self.template(m).ast.params.iter().map(|p| p.name));
        }
        // The fields of a generic class are only known as they are written.
        let ast = self.class_templates[id.0 as usize].ast.clone();
        let mut fields: Vec<(Sym, ast::Visibility)> = ast.fields.iter().map(|f| (f.name, f.mods.vis)).collect();
        let mut next = Some(raw);
        while let Some(c) = next {
            self.header(c);
            fields.extend(self.members(c).fields.iter().map(|f| (f.name, f.vis)));
            next = self.class(c).parent;
        }
        let (mut own, mut set) = (Vec::new(), Vec::new());
        for arg in args {
            let Some((name, span)) = arg.name.filter(|(name, _)| !params.contains(name)) else {
                own.push(arg.clone());
                continue;
            };
            if fields.iter().any(|(f, _)| *f == name) {
                set.push(arg.clone());
                continue;
            }
            let open = fields.iter().filter(|(_, vis)| *vis != ast::Visibility::Private);
            let mut known: Vec<&str> = params.iter().map(|p| p.as_str()).collect();
            for (f, _) in open {
                if !known.contains(&f.as_str()) {
                    known.push(f.as_str());
                }
            }
            let help = match closest(name.as_str(), known.iter().copied()) {
                Some(n) => format!("did you mean `{n}`?"),
                None if known.len() > params.len() => {
                    let more = if known.len() > 20 { ", ..." } else { "" };
                    let shown: Vec<String> = known.iter().take(20).map(|n| format!("`{n}`")).collect();
                    format!("it has {}{more}", shown.join(", "))
                }
                None => {
                    own.push(arg.clone());
                    continue;
                }
            };
            let message = format!("`{}` has no parameter or field `{name}`", ast.name);
            self.report(Diagnostic::error(span, message).help(help));
            self.expr(&arg.value, None);
        }
        (own, set)
    }

    fn set_fields(&mut self, object: Expr, fields: Vec<Arg>) -> Expr {
        self.with_hidden(object, |c, object| {
            let mut stmts = Vec::new();
            for field in fields {
                let (name, name_span) = field.name.expect("it has a name");
                let span = field.value.span;
                let target = node(Ast::Field { base: Box::new(object.clone()), name, name_span }, name_span);
                let set = Ast::Assign { target: Box::new(target), op: None, value: Box::new(field.value) };
                let set = c.expr(&node(set, span), None);
                if set.ty.is_error() {
                    return set;
                }
                stmts.push(Stmt { kind: StmtKind::Expr(set), span });
            }
            let object = c.expr(&object, None);
            super::call::after(stmts, object)
        })
    }

    /// Reports classes that have no objects of their own.
    fn check_creatable(&mut self, class: ClassId, span: Span) -> bool {
        let ast = self.class_template(class).ast.clone();
        let name = self.class(class).name.clone();
        let d = match ast.kind {
            ClassKind::Interface => {
                let usual = match ast.name.as_str() {
                    "List" | "Collection" => Some("ArrayList"),
                    "Map" => Some("HashMap"),
                    "Set" => Some("HashSet"),
                    "Queue" | "Deque" => Some("ArrayDeque"),
                    _ => None,
                };
                Diagnostic::error(span, format!("`{name}` is an interface, so it has no objects of its own"))
                    .help(match usual {
                        Some(usual) => format!("the usual class for it is `{usual}`: `new {usual}<>()`"),
                        None => "create a class that implements it, or add its methods in braces".into(),
                    })
            }
            ClassKind::Enum => {
                Diagnostic::error(span, format!("the constants of `{name}` are its only objects"))
            }
            _ if ast.mods.is_abstract => {
                Diagnostic::error(span, format!("`{name}` is abstract, so it has no objects of its own"))
                    .help("create a class that extends it, or add its methods in braces")
            }
            _ => return true,
        };
        self.report(d);
        false
    }

    /// `new Box<>(5)`: the arguments and the surroundings tell the type arguments.
    #[allow(clippy::too_many_arguments)]
    fn new_inferred(
        &mut self,
        id: ClassTemplateId,
        around: Option<ClassId>,
        args: &[Arg],
        outer: Option<Expr>,
        want: Option<Ty>,
        at: Span,
        span: Span,
    ) -> Expr {
        let count = self.class_templates[id.0 as usize].ast.type_params.len();
        let open: Vec<Ty> = (0..count).map(|i| self.types.infer(i)).collect();
        let open = self.instantiate(id, around, open);
        if !self.check_creatable(open, at) {
            self.check_anyway(args);
            return Expr::error(span);
        }
        let name = self.class_template(open).name.clone();
        let constructors = self.constructors(open);
        let ret = self.class(open).ty;
        let Some(mut m) = self.match_call(&constructors, &name, &[], args, want, Some(ret), span) else {
            return Expr::error(span);
        };
        let own = m.type_args.split_off(count);
        for arg in &mut m.type_args {
            *arg = self.types.plain(*arg);
        }
        let ty = self.class_type(id, around, m.type_args, at);
        let Some(class) = self.types.class_of(ty) else { return Expr::error(span) };
        // The same constructor in the class with its real type arguments.
        let position = self.members(open).methods.iter().position(|c| *c == m.id).unwrap();
        m.id = self.members(class).methods[position];
        m.type_args = own;
        self.make_object(class, Some(m), outer, span).unwrap_or_else(|| Expr::error(span))
    }

    /// `new Shape() { ... }`: a class without a name that is only used here.
    fn new_anonymous(
        &mut self,
        base: ClassId,
        args: &[Arg],
        body: &Rc<ClassDecl>,
        outer: Option<Expr>,
        span: Span,
    ) -> Expr {
        let ast = self.class_template(base).ast.clone();
        if ast.mods.is_final || matches!(ast.kind, ClassKind::Record | ClassKind::Enum | ClassKind::Struct) {
            self.check_anyway(args);
            let name = self.class(base).name.clone();
            self.error(span, format!("`{name}` cannot be extended"));
            return Expr::error(span);
        }
        let name = format!("{}$", self.class_template(base).name);
        let (captures, aliases) = self.used_variables(body);
        let is_inner = self.this(span).is_some();
        let ty = self.class(base).ty;
        let id = self.add_class(body, name, self.env.clone(), is_inner, Some(ty), captures);
        self.class_aliases.insert(id, aliases);
        self.check_class_template(id);
        let class = self.class_templates[id.0 as usize].raw;
        match self.construct(class, args, outer, span) {
            Some(e) => self.upcast(e, ty),
            None => Expr::error(span),
        }
    }

    /// `class Helper { ... }` inside a function.
    pub(crate) fn local_class(&mut self, decl: &Rc<ClassDecl>) {
        // The class can refer to itself, so its name is declared first.
        let id = ClassTemplateId(self.class_templates.len() as u32);
        self.env.declare(decl.name, decl.name_span, TypeName::Class(id, self.env.class));
        let env = self.env.clone();
        // Records, enums and interfaces do not belong to the code around them, as in Java.
        let is_class = decl.kind == ClassKind::Class;
        let (captures, aliases) = if is_class { self.used_variables(decl) } else { Default::default() };
        let is_inner = is_class && self.this(decl.name_span).is_some();
        let made = self.add_class(decl, decl.name.to_string(), env, is_inner, None, captures);
        debug_assert_eq!(id, made);
        self.class_aliases.insert(id, aliases);
        self.check_class_template(id);
    }

    /// The variables of the surrounding functions that the code of a class mentions.
    fn used_variables(&mut self, decl: &ClassDecl) -> (Vec<CapturedVar>, Vec<(Sym, Rc<refs::Alias>)>) {
        self.suggest_around(decl);
        let mut found: Vec<CapturedVar> = Vec::new();
        let mut aliases = Vec::new();
        let mut names = decl.names.clone();
        let mut next = 0;
        while let Some(name) = names.get(next).copied() {
            next += 1;
            let name = &name;
            let mut ids = Vec::new();
            // Fields come before captured variables only if they are declared further in.
            match self.find_name(*name, decl.name_span) {
                Some(names::Named::Local(id)) => ids.push(id),
                Some(names::Named::Alias(alias)) => {
                    names.extend(&alias.parts);
                    aliases.push((*name, alias));
                }
                _ => {}
            }
            // Creating an object of another local class needs the variables that it uses.
            if let Some(TypeName::Class(id, _)) = self.find_type(&[*name]) {
                // The class itself has a name already, but is not there yet.
                let class = self.class_templates.get(id.0 as usize);
                for v in class.map_or(Vec::new(), |c| c.captures.clone()) {
                    ids.extend(self.variable(v.cell));
                }
            }
            for id in ids {
                let depth = self.fns.len() - 1;
                if self.fns[depth].flow.unset.contains(&id) {
                    continue;
                }
                let cell = self.cell_of(depth, id);
                let cx = &self.fns[depth];
                let (local, constant) = (&cx.locals[id.0 as usize], &cx.info[id.0 as usize].constant);
                // The parts of a reference are found by names of their own.
                let name = if refs::is_part(*name) { *name } else { local.name };
                if !found.iter().any(|v| v.cell == cell && v.name == name) {
                    let constant = constant.clone();
                    let (mut ty, info) = (local.ty, &cx.info[id.0 as usize]);
                    if info.by_ref {
                        let span = info.span;
                        self.keeps_reference(name, span);
                        if let TyKind::Ptr(to, _) = *self.types.kind(ty) {
                            ty = to;
                        }
                    }
                    found.push(CapturedVar { name, ty, cell, constant });
                }
            }
        }
        (found, aliases)
    }

    /// Creates an object of a class whose type arguments are known.
    pub(crate) fn construct(
        &mut self,
        class: ClassId,
        args: &[Arg],
        outer: Option<Expr>,
        span: Span,
    ) -> Option<Expr> {
        // A class without a name uses the constructors of its parent.
        let mut from = class;
        if self.class_template(class).base.is_some() {
            self.supertypes(class);
            from = self.class(class).parent.unwrap_or(ClassId::OBJECT);
        }
        let constructors = self.constructors(from);
        let m = self.match_constructor(from, &constructors, args, span)?;
        self.make_object(class, m, outer, span)
    }

    fn match_constructor(
        &mut self,
        class: ClassId,
        constructors: &[TemplateId],
        args: &[Arg],
        span: Span,
    ) -> Option<Option<Matched>> {
        let name = self.class_template(class).name.clone();
        if constructors.is_empty() {
            if let Some(a) = args.first() {
                self.error(a.value.span, format!("`{name}` has no constructor that takes arguments"));
                return None;
            }
            return Some(None);
        }
        let m = self.match_call(constructors, &name, &[], args, None, None, span)?;
        let ast = self.template(m.id).ast.clone();
        self.check_unsafe_call(&ast, span);
        if !self.may_use(class, ast.mods.vis) {
            self.report(
                Diagnostic::error(span, format!("this constructor of `{name}` is private"))
                    .note(ast.name_span, "it is declared here"),
            );
        }
        Some(Some(m))
    }

    pub(crate) fn make_object(
        &mut self,
        class: ClassId,
        m: Option<Matched>,
        mut outer: Option<Expr>,
        span: Span,
    ) -> Option<Expr> {
        let mut presets = Vec::new();
        let mut captures = Vec::new();
        let mut prepare = Vec::new();
        // The object that this one belongs to, and its class. Parents that are inner classes
        // too look for theirs from there.
        let mut inside: Option<(Expr, ClassId)> = None;
        for c in self.supertypes(class).iter().copied() {
            if self.class(c).kind == ClassKind::Interface {
                continue;
            }
            if let Some(field) = self.outer_field(c) {
                let around = self.class(c).outer.unwrap();
                let object = match (outer.take(), &inside) {
                    (Some(o), _) => {
                        let ty = self.class(around).ty;
                        let object = self.coerce(o, ty);
                        let id = self.new_local(Sym::new("outer"), ty, true, span);
                        prepare.push(Stmt { kind: StmtKind::Let(id, Some(object)), span });
                        Some(Expr::new(ExprKind::Local(id), ty, span))
                    }
                    (None, Some((object, level))) => {
                        self.outward(object.clone(), *level, around, span)
                    }
                    (None, None) => self.enclosing(around, span),
                };
                let Some(object) = object else {
                    let (inner, around) = (self.class(c).name.clone(), self.class(around).name.clone());
                    self.report(
                        Diagnostic::error(span, format!("an `{inner}` belongs to a `{around}`, but there is none here"))
                            .help(format!("write `object.new {inner}(...)`, or make the class `{inner}` static")),
                    );
                    return None;
                };
                inside.get_or_insert_with(|| (object.clone(), around));
                presets.push((c, field, object));
            }
            for (slot, v) in self.class(c).captures.clone().iter().enumerate() {
                if let Some(local) = self.variable(v.cell) {
                    captures.push((c, slot as u32, local));
                }
            }
        }
        if self.class(class).kind == ClassKind::Struct {
            // It is no object until something needs one.
            self.check_declaration(class);
        } else {
            self.mark_live(class);
        }
        let after = match self.class_template(class).base {
            Some(_) => self.field_init(class),
            None => None,
        };
        let (mut constructor, mut args, mut before) = (None, Vec::new(), Vec::new());
        if let Some(m) = m {
            constructor = Some(self.instance(m.id, m.type_args.clone()));
            args = self.with_defaults(m.id, &m.type_args, m.values);
            before = m.before;
        }
        prepare.extend(before);
        let new = New { class, constructor, args, presets, captures, after };
        let ty = self.class(class).ty;
        Some(super::call::after(prepare, Expr::new(ExprKind::New(Box::new(new)), ty, span)))
    }

    /// `super(...)` and `this(...)`: runs another constructor on this object.
    pub(crate) fn construct_part(&mut self, class: ClassId, args: &[Arg], span: Span) -> Option<Expr> {
        let constructors = self.constructors(class);
        let m = self.match_constructor(class, &constructors, args, span)??;
        let this = self.this(span)?;
        let mut values = vec![self.receiver(this, class)];
        let f = self.instance(m.id, m.type_args.clone());
        values.extend(self.with_defaults(m.id, &m.type_args, m.values));
        let call = Expr::new(ExprKind::Call(Callee::Func(f), values), Ty::VOID, span);
        Some(super::call::after(m.before, call))
    }
}
