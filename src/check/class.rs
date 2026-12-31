//! Classes: their parents, fields and methods, and which version of a method an object has.

use super::*;
use crate::ast::{FuncDecl, FuncKind, Init, StmtKind, TypeExprKind, Visibility};
use crate::diag::closest;
use crate::ir::{Callee, Expr, ExprKind, InitId, Stmt};

pub(crate) struct ClassTemplate {
    pub ast: Rc<ast::ClassDecl>,
    /// The name with those of the classes around it: `Map.Entry`.
    pub name: String,
    /// Where it is declared.
    pub env: Env,
    pub nested: HashMap<Sym, ClassTemplateId>,
    /// Declared inside a function.
    pub is_local: bool,
    /// Each object belongs to an object of the class around it, and can use its fields.
    pub is_inner: bool,
    pub statics: HashMap<Sym, GlobalId>,
    static_methods: HashMap<usize, TemplateId>,
    /// The class without type arguments, which is where static members live.
    pub raw: ClassId,
    insts: HashMap<(Option<ClassId>, Vec<Ty>), ClassId>,
    /// For `new Base(...) { ... }`: the class or interface before the braces.
    pub base: Option<Ty>,
    /// Variables of the surrounding functions that a local class uses.
    pub captures: Vec<CapturedVar>,
    /// Sets the static fields, once it is known whether that needs any code.
    pub init: Option<Option<InitId>>,
}

#[derive(Clone, Debug)]
pub struct CapturedVar {
    pub name: Sym,
    pub ty: Ty,
    pub cell: CellId,
    pub constant: Option<ir::Const>,
}

/// A class, struct, interface, enum or record with its type arguments filled in.
pub struct Class {
    pub template: ClassTemplateId,
    pub args: Vec<Ty>,
    pub ty: Ty,
    pub name: String,
    pub kind: ClassKind,
    /// The class around this one, with its type arguments.
    pub outer: Option<ClassId>,
    pub parent: Option<ClassId>,
    pub interfaces: Vec<ClassId>,
    pub fields: Vec<Field>,
    pub captures: Vec<CapturedVar>,
    /// The code of a lambda.
    pub lambda: Option<FuncId>,
    /// The name of its struct in the runtime, for classes that the runtime uses itself.
    pub c_struct: Option<String>,
    /// For structs: `@Packed` leaves no gaps between the fields, and `@Align(16)` makes all
    /// addresses a multiple of a number.
    pub is_packed: bool,
    pub align: u32,
    /// One of its type arguments is a wildcard, so it has no objects or code of its own.
    pub has_any: bool,
    /// What Java's `getName` puts before the name: `java.lang.`.
    pub package: String,
    pub span: Span,
    pub(crate) methods: Vec<TemplateId>,
    has_header: Progress,
    has_members: bool,
    supers: Option<Rc<[ClassId]>>,
    /// Some code creates one.
    is_live: bool,
    is_checked: bool,
    /// Runs the field initialisers, once it is known whether there are any.
    pub field_init: Option<Option<FuncId>>,
    /// The only abstract method, if there is exactly one.
    function: Option<Option<Rc<Function>>>,
}

impl Class {
    /// The class itself and everything it extends or implements. Empty until some code asked
    /// for it.
    pub fn supertypes(&self) -> &[ClassId] {
        self.supers.as_deref().unwrap_or(&[])
    }
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: Sym,
    pub ty: Ty,
    pub is_final: bool,
    pub is_volatile: bool,
    pub(crate) vis: Visibility,
    pub span: Span,
    /// The value of a `final` field that is the same in all objects, once somebody asked.
    constant: Option<Option<ir::Const>>,
}

/// The method that a lambda for some interface provides.
#[derive(Debug)]
pub(crate) struct Function {
    pub method: TemplateId,
    pub params: Vec<Ty>,
    pub ret: Ty,
}

/// Name of the hidden field that holds the object around an inner one.
pub(crate) const OUTER: &str = "outer object";

/// Which classes have objects and which methods are called on objects whose class is only known
/// at run time. Each combination needs the version of the method that the class has.
#[derive(Default)]
pub(crate) struct Dispatch {
    live: Vec<ClassId>,
    called: Vec<(FuncId, Member)>,
    bridges: HashMap<(FuncId, Member), FuncId>,
    /// The functions that read a field of an object whose exact class is not known.
    readers: HashMap<(ClassId, u32), FuncId>,
    seen: HashSet<FuncId>,
    pub versions: HashMap<(ClassId, FuncId), FuncId>,
}

/// What a function does that is called through a type like `List<?>`.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Member {
    /// Calls a method with these type arguments.
    Method(TemplateId, Vec<Ty>),
    /// Reads a field.
    Field(ClassId, u32),
}

impl<'a> Checker<'a> {
    // ----- declaring -----

    pub(crate) fn declare_class(&mut self, ast: &Rc<ast::ClassDecl>, env: Env) -> ClassTemplateId {
        let name = match env.class {
            Some(o) => format!("{}.{}", self.class_template(o).name, ast.name),
            None => ast.name.to_string(),
        };
        let outer_kind = env.class.map(|c| self.class(c).kind);
        let is_inner = ast.kind == ClassKind::Class
            && !ast.mods.is_static
            && outer_kind.is_some_and(|k| k != ClassKind::Interface);
        self.add_class(ast, name, env, is_inner, None, Vec::new())
    }

    pub(crate) fn add_class(
        &mut self,
        ast: &Rc<ast::ClassDecl>,
        name: String,
        env: Env,
        is_inner: bool,
        base: Option<Ty>,
        captures: Vec<CapturedVar>,
    ) -> ClassTemplateId {
        let mut ast = synth::expand(ast, base.is_some());
        let has_fields = matches!(ast.kind, ClassKind::Class | ClassKind::Record | ClassKind::Struct);
        if self.uses_json && env.file != STD && has_fields {
            ast = synth::add_save(&ast, self.has_own_parent(&ast));
        }
        let id = ClassTemplateId(self.class_templates.len() as u32);
        for (i, m) in ast.methods.iter().enumerate() {
            let same = |o: &Rc<FuncDecl>| o.name == m.name && o.params.len() == m.params.len();
            if ast.methods[..i].iter().any(same) {
                self.twins.insert(m.name);
            }
        }
        self.class_templates.push(ClassTemplate {
            ast: ast.clone(),
            name,
            env: env.clone(),
            nested: HashMap::new(),
            is_local: !self.fns.is_empty(),
            is_inner,
            statics: HashMap::new(),
            static_methods: HashMap::new(),
            raw: ClassId(0),
            insts: HashMap::new(),
            base,
            captures: captures.clone(),
            init: None,
        });
        let raw = self.instantiate(id, env.class, Vec::new());
        self.class_templates[id.0 as usize].raw = raw;
        // The code of a local class still sees the type parameters of the function around it.
        let inside = Env { class: Some(raw), names: None, ..env };
        for n in &ast.nested {
            let nested = self.declare_class(n, inside.clone());
            self.class_templates[nested.0 as usize].captures = captures.clone();
            let raw = self.class_templates[nested.0 as usize].raw;
            self.classes[raw.0 as usize].captures = captures.clone();
            let first = self.class_templates[id.0 as usize].nested.insert(n.name, nested);
            if let Some(first) = first {
                let first = self.class_templates[first.0 as usize].ast.name_span;
                self.already_declared(n.name, n.name_span, first);
            }
        }
        for i in 0..ast.constants.len() {
            let value = statics::Value::Constant(ast.clone(), i);
            let global = self.declare_global(value, inside.clone(), Some(id));
            self.add_static(id, ast.constants[i].name, global, ast.constants[i].span);
        }
        let is_interface = ast.kind == ClassKind::Interface;
        for f in ast.fields.iter().filter(|f| f.mods.is_static || is_interface) {
            let value = statics::Value::Field(f.clone());
            let global = self.declare_global(value, inside.clone(), Some(id));
            self.add_static(id, f.name, global, f.name_span);
        }
        id
    }

    fn add_static(&mut self, id: ClassTemplateId, name: Sym, global: GlobalId, span: Span) {
        let first = self.class_templates[id.0 as usize].statics.insert(name, global);
        if let Some(first) = first {
            self.already_declared(name, span, self.globals[first.0 as usize].span);
        }
    }

    /// The class with these type arguments. It is only created here; `header` and `members`
    /// find out the rest when it is needed, so that classes can refer to each other.
    pub(crate) fn instantiate(
        &mut self,
        id: ClassTemplateId,
        outer: Option<ClassId>,
        args: Vec<Ty>,
    ) -> ClassId {
        let t = &self.class_templates[id.0 as usize];
        let key = (outer, args);
        if let Some(&c) = t.insts.get(&key) {
            return c;
        }
        let (outer, args) = key.clone();
        let class = ClassId(self.classes.len() as u32);
        let ast = t.ast.clone();
        let captures = t.captures.clone();
        let mut name = t.name.clone();
        if let Some(function) = self.function_name(id, &args) {
            name = function;
        } else if !args.is_empty() {
            name = format!("{name}<{}>", self.show_all(&args));
        }
        if name.len() > 2000 {
            // `void f(T x) { f(new Box<T>(x)); }` would need a new type for every round.
            self.error(ast.name_span, format!("the type arguments of `{}` never end", ast.name));
            return ClassId::OBJECT;
        }
        let ty = if self.special.array == Some(id) && !args.is_empty() {
            self.types.array(args[0])
        } else {
            let inside = args.iter().copied().chain(outer.map(|o| self.class(o).ty));
            let open = inside.map(|t| self.types.open_count(t)).max().unwrap_or(0) as u32;
            let kind = match ast.kind {
                ClassKind::Struct => TyKind::Struct(class),
                _ => TyKind::Class(class),
            };
            self.types.class(kind, open)
        };
        let c_struct = ast.mods.text("Layout").map(String::from);
        let default = if self.class_templates[id.0 as usize].env.file == STD { "java.lang" } else { "" };
        let package = match ast.mods.text("Package").unwrap_or(default) {
            _ if self.has_short_names && self.is_library_exception(id) => String::new(),
            "" => String::new(),
            name => format!("{name}."),
        };
        let has_any = args.iter().any(|a| self.types.is_any(*a)) || outer.is_some_and(|o| self.class(o).has_any);
        self.classes.push(Class {
            template: id,
            args,
            has_any,
            ty,
            name,
            kind: ast.kind,
            outer,
            parent: None,
            interfaces: Vec::new(),
            fields: Vec::new(),
            captures,
            lambda: None,
            c_struct,
            is_packed: ast.kind == ClassKind::Struct && ast.mods.attr("Packed").is_some(),
            align: 1,
            package,
            span: ast.name_span,
            methods: Vec::new(),
            has_header: Progress::Todo,
            has_members: false,
            supers: None,
            is_live: false,
            is_checked: false,
            field_init: None,
            function: None,
        });
        self.class_templates[id.0 as usize].insts.insert(key, class);
        class
    }

    /// Adds the class of a lambda, which implements one interface with a single function.
    pub(crate) fn add_lambda_class(
        &mut self,
        interface: ClassId,
        func: FuncId,
        captures: Vec<CapturedVar>,
        span: Span,
    ) -> ClassId {
        let class = ClassId(self.classes.len() as u32);
        let ty = self.types.class(TyKind::Class(class), 0);
        self.classes.push(Class {
            template: self.class(ClassId::OBJECT).template,
            args: Vec::new(),
            has_any: false,
            ty,
            name: self.class(interface).name.clone(),
            kind: ClassKind::Class,
            outer: None,
            parent: Some(ClassId::OBJECT),
            interfaces: vec![interface],
            fields: Vec::new(),
            captures,
            lambda: Some(func),
            c_struct: None,
            is_packed: false,
            align: 1,
            package: String::new(),
            span,
            methods: Vec::new(),
            has_header: Progress::Done,
            has_members: true,
            supers: None,
            is_live: false,
            is_checked: true,
            field_init: Some(None),
            function: Some(None),
        });
        class
    }

    /// Where the code of a class looks up names.
    pub(crate) fn class_env(&self, c: ClassId) -> Env {
        Env { file: self.class_template(c).env.file, class: Some(c), names: None, sees_all: false }
    }

    pub(crate) fn class(&self, c: ClassId) -> &Class {
        &self.classes[c.0 as usize]
    }

    pub(crate) fn class_template(&self, c: ClassId) -> &ClassTemplate {
        &self.class_templates[self.class(c).template.0 as usize]
    }

    pub(crate) fn this_type(&mut self, c: ClassId) -> Ty {
        let ty = self.class(c).ty;
        match self.types.kind(ty) {
            TyKind::Struct(_) => self.types.ptr(ty, false),
            _ => ty,
        }
    }

    // ----- parents -----

    /// Finds out what a class extends and implements.
    pub(crate) fn header(&mut self, c: ClassId) {
        if self.class(c).has_header != Progress::Todo {
            return;
        }
        self.classes[c.0 as usize].has_header = Progress::Running;
        let t = self.class_template(c);
        let (ast, base) = (t.ast.clone(), t.base);
        let mut parent = None;
        let mut interfaces = Vec::new();
        if let Some(base) = base.and_then(|b| self.types.class_of(b)) {
            match self.class(base).kind {
                ClassKind::Interface => interfaces.push(base),
                _ => parent = Some(base),
            }
        }
        self.in_env(self.class_env(c), |s| {
            match &ast.parent {
                Some(p) if ast.kind == ClassKind::Struct => s.report(
                    Diagnostic::error(p.span, "a struct cannot extend anything")
                        .help("it can implement interfaces, and have another struct as a field"),
                ),
                Some(p) => parent = s.resolve_parent(p, &ast, false),
                None => {}
            }
            for i in &ast.interfaces {
                interfaces.extend(s.resolve_parent(i, &ast, true));
            }
        });
        if !self.class(c).has_any {
            // A local class in a generic function that is called with a `List<?>`.
            parent = parent.map(|p| self.without_wildcards(p));
            for i in &mut interfaces {
                *i = self.without_wildcards(*i);
            }
        }
        let ty = self.class(c).ty;
        let parent = parent.or_else(|| match ast.kind {
            ClassKind::Interface | ClassKind::Struct => None,
            ClassKind::Enum => {
                let id = self.special.enumeration.expect("the standard library has `Enum`");
                Some(self.instantiate(id, None, vec![ty]))
            }
            ClassKind::Record => {
                let id = self.special.record.expect("the standard library has `Record`");
                Some(self.class_templates[id.0 as usize].raw)
            }
            ClassKind::Class => (c != ClassId::OBJECT).then_some(ClassId::OBJECT),
        });
        let class = &mut self.classes[c.0 as usize];
        class.parent = parent;
        class.interfaces = interfaces;
        class.has_header = Progress::Done;
        // Follow the parents up to find classes that extend themselves.
        let template = class.template;
        let mut todo: Vec<ClassId> = parent.into_iter().chain(self.class(c).interfaces.clone()).collect();
        let mut seen = HashSet::new();
        while let Some(p) = todo.pop() {
            if !seen.insert(p) {
                continue;
            }
            if self.class(p).template == template {
                self.error(ast.name_span, format!("`{}` extends itself", ast.name));
                let class = &mut self.classes[c.0 as usize];
                class.parent = (ast.kind != ClassKind::Interface).then_some(ClassId::OBJECT);
                class.interfaces.clear();
                break;
            }
            self.header(p);
            todo.extend(self.class(p).parent);
            todo.extend(self.class(p).interfaces.iter().copied());
        }
    }

    fn resolve_parent(
        &mut self,
        t: &ast::TypeExpr,
        child: &ast::ClassDecl,
        want_interface: bool,
    ) -> Option<ClassId> {
        let ty = self.resolve_type(t);
        if ty.is_error() {
            return None;
        }
        if let TypeExprKind::Named { args, .. } = &t.kind {
            if let Some(a) = args.iter().find(|a| matches!(a.kind, TypeExprKind::Wildcard(..))) {
                self.error(a.span, "a class has to say what it extends or implements, without `?`");
                return None;
            }
        }
        let name = self.show(ty);
        let class = match self.types.kind(ty) {
            TyKind::Class(c) => *c,
            TyKind::Struct(_) => {
                self.report(
                    Diagnostic::error(t.span, format!("`{name}` is a struct, so it cannot be extended"))
                        .help("use a class instead, or have the struct as a field"),
                );
                return None;
            }
            _ => {
                self.error(t.span, format!("`{name}` cannot be extended"));
                return None;
            }
        };
        let kind = self.class(class).kind;
        if want_interface != (kind == ClassKind::Interface) {
            let d = if want_interface && child.kind == ClassKind::Interface {
                Diagnostic::error(t.span, "an interface can only extend other interfaces")
            } else if want_interface {
                Diagnostic::error(t.span, format!("`{name}` is a {}, not an interface", kind.text()))
                    .help(format!("write `extends {name}`"))
            } else {
                Diagnostic::error(t.span, format!("`{name}` is an interface"))
                    .help(format!("write `implements {name}`"))
            };
            self.report(d);
            return None;
        }
        let is_final = self.class_template(class).ast.mods.is_final;
        if is_final || matches!(kind, ClassKind::Enum | ClassKind::Record) {
            let what = match kind {
                _ if is_final => "`final`",
                ClassKind::Enum => "an enum",
                _ => "a record",
            };
            self.error(t.span, format!("`{name}` is {what}, so it cannot be extended"));
            return None;
        }
        Some(class)
    }

    /// The class itself, the classes it extends from the nearest up, and then all interfaces.
    pub(crate) fn supertypes(&mut self, c: ClassId) -> Rc<[ClassId]> {
        if let Some(s) = &self.class(c).supers {
            return s.clone();
        }
        let mut all = Vec::new();
        let mut next = Some(c);
        while let Some(p) = next {
            self.header(p);
            all.push(p);
            next = self.class(p).parent.filter(|p| !all.contains(p));
        }
        let mut i = 0;
        while i < all.len() {
            self.header(all[i]);
            for f in self.class(all[i]).interfaces.clone() {
                if !all.contains(&f) {
                    all.push(f);
                }
            }
            i += 1;
        }
        // Anything behind an interface is also an object.
        if !all.contains(&ClassId::OBJECT) {
            all.push(ClassId::OBJECT);
        }
        let all: Rc<[ClassId]> = all.into();
        if all.iter().all(|c| self.class(*c).has_header == Progress::Done) {
            self.classes[c.0 as usize].supers = Some(all.clone());
        }
        all
    }

    pub(crate) fn is_subclass(&mut self, c: ClassId, of: ClassId) -> bool {
        if c == of || of == ClassId::OBJECT || self.supertypes(c).contains(&of) {
            return true;
        }
        self.class(of).has_any && self.instance_for(c, of).is_some()
    }

    /// The supertype of `c` that `of`, which has a wildcard, stands for: `List<int>` for an
    /// `ArrayList<int>` and `List<?>`.
    fn instance_for(&mut self, c: ClassId, of: ClassId) -> Option<ClassId> {
        let template = self.class(of).template;
        let found = self.super_instance(c, template)?;
        let (own, wanted) = (self.class(found), self.class(of));
        let args: Vec<(Ty, Ty)> = own.args.iter().copied().zip(wanted.args.iter().copied()).collect();
        if own.args.len() != wanted.args.len() {
            return None;
        }
        let fits_around = match (own.outer, wanted.outer) {
            (Some(a), Some(b)) => a == b || self.is_subclass(a, b),
            (a, b) => a == b,
        };
        (fits_around && args.into_iter().all(|(a, b)| self.arg_fits(a, b))).then_some(found)
    }

    /// Whether something with the type argument `arg` can be used where `wanted` is expected.
    fn arg_fits(&mut self, arg: Ty, wanted: Ty) -> bool {
        if arg == wanted {
            return true;
        }
        let TyKind::Any { bound, is_super } = *self.types.kind(wanted) else { return false };
        match (is_super, self.types.kind(arg)) {
            (false, _) => {
                let arg = self.types.plain(arg);
                self.is_within(arg, bound)
            }
            (true, &TyKind::Any { bound: b, is_super: true }) => self.is_within(bound, b),
            (true, TyKind::Any { .. }) => false,
            (true, _) => self.is_within(bound, arg),
        }
    }

    /// Whether every value of the type `a`, as an object if need be, is a `b`.
    pub(crate) fn is_within(&mut self, a: Ty, b: Ty) -> bool {
        let value = |c: &Self, t: Ty| c.types.unboxed(t).unwrap_or(t);
        let (a, b) = (value(self, a), value(self, b));
        if a == b || b == Ty::OBJECT {
            return true;
        }
        if self.types.is_ref(a) && self.types.is_ref(b) {
            return self.converts(a, b);
        }
        if !self.types.is_ref(b) {
            return false;
        }
        match (self.class_for(a), self.class_for(b)) {
            (Some(a), Some(b)) => self.is_subclass(a, b),
            _ => false,
        }
    }

    /// The version of the generic class `id` among the supertypes of `c`: for `ArrayList<int>`
    /// and `List` that is `List<int>`.
    pub(crate) fn super_instance(&mut self, c: ClassId, id: ClassTemplateId) -> Option<ClassId> {
        self.supertypes(c).iter().copied().find(|s| self.class(*s).template == id)
    }

    // ----- members -----

    /// Works out the types of a class's own fields and lists its methods.
    pub(crate) fn members(&mut self, c: ClassId) -> &Class {
        if self.class(c).has_members {
            return self.class(c);
        }
        self.classes[c.0 as usize].has_members = true;
        let t = self.class_template(c);
        let (ast, raw, is_inner) = (t.ast.clone(), t.raw, t.is_inner);
        let env = self.class_env(c);
        let mut fields = Vec::new();
        // Without its type arguments, a generic class only has static members.
        let is_static_part = c == raw && !ast.type_params.is_empty();
        if !is_static_part && ast.kind != ClassKind::Interface {
            for f in ast.fields.iter().filter(|f| !f.mods.is_static) {
                let ty = match &f.ty {
                    Some(t) => self.in_env(env.clone(), |s| s.resolve_stored_type(t, false)),
                    None => {
                        self.report(
                            Diagnostic::error(f.name_span, format!("the field `{}` needs a type", f.name))
                                .help("`var` only works inside functions"),
                        );
                        Ty::ERROR
                    }
                };
                fields.push(Field {
                    name: f.name,
                    ty,
                    is_final: f.mods.is_final,
                    is_volatile: f.mods.is_volatile,
                    vis: f.mods.vis,
                    span: f.name_span,
                    constant: None,
                });
            }
            if let (true, Some(outer)) = (is_inner, self.class(c).outer) {
                fields.push(Field {
                    name: Sym::new(OUTER),
                    ty: self.class(outer).ty,
                    is_final: true,
                    is_volatile: false,
                    vis: Visibility::Public,
                    span: ast.name_span,
                    constant: None,
                });
            }
        }
        let mut methods = Vec::new();
        for (i, m) in ast.methods.iter().enumerate() {
            if m.mods.attr("Implied").is_some() && !is_static_part {
                let theirs = self.parents_constructors(c, &ast);
                if !theirs.is_empty() {
                    methods.extend(theirs);
                    continue;
                }
            }
            if m.mods.is_static {
                let known = self.class_template(c).static_methods.get(&i).copied();
                methods.push(known.unwrap_or_else(|| {
                    let id = self.add_template(m.clone(), self.class_env(raw), Some(raw), true);
                    let template = self.class(c).template;
                    self.class_templates[template.0 as usize].static_methods.insert(i, id);
                    id
                }));
            } else if !is_static_part {
                methods.push(self.add_template(m.clone(), env.clone(), Some(c), false));
            }
        }
        let class = &mut self.classes[c.0 as usize];
        class.fields = fields;
        class.methods = methods;
        if ast.kind == ClassKind::Struct {
            self.check_size(c);
        }
        self.class(c)
    }

    /// A class that has no constructors gets those of its parent, with the same parameters.
    fn parents_constructors(&mut self, c: ClassId, ast: &ast::ClassDecl) -> Vec<TemplateId> {
        self.header(c);
        let Some(parent) = self.class(c).parent.filter(|p| *p != ClassId::OBJECT) else {
            return Vec::new();
        };
        let env = self.class_env(c);
        let mut made = Vec::new();
        for m in self.constructors(parent) {
            let theirs = self.template(m).ast.clone();
            if theirs.mods.vis == Visibility::Private {
                continue;
            }
            // The types that `?` stands for are numbered after the type parameters of the class.
            let mut sig = (*self.signature(m)).clone();
            let (first, open) = (sig.declared, self.open_args(c));
            let moved = |i: usize| if i < first { i } else { i - first + open };
            let map: Vec<Option<Ty>> =
                (0..sig.fallbacks.len()).map(|i| Some(self.types.infer(moved(i)))).collect();
            sig.params = sig.params.iter().map(|p| self.subst(*p, &map)).collect();
            let wild: Vec<Ty> = sig.fallbacks[first..].iter().map(|f| self.subst(*f, &map)).collect();
            sig.fallbacks = vec![Ty::OBJECT; open];
            sig.fallbacks.extend(wild);
            for r in &mut sig.relations {
                *r = Relation { param: moved(r.param), of: self.subst(r.of, &map), ..*r };
            }
            sig.declared = open;
            let id = self.add_template(synth::passing_constructor(ast, &theirs), env.clone(), Some(c), false);
            self.templates[id.0 as usize].sig = Some(Rc::new(sig));
            made.push(id);
        }
        made
    }

    /// Finds an instance field, looking through the parents. Returns the class that has it.
    pub(crate) fn find_field(&mut self, c: ClassId, name: Sym) -> Option<(ClassId, u32)> {
        let mut next = Some(c);
        while let Some(p) = next {
            self.header(p);
            if let Some(i) = self.members(p).fields.iter().position(|f| f.name == name) {
                return Some((p, i as u32));
            }
            next = self.class(p).parent;
        }
        None
    }

    pub(crate) fn find_static(&mut self, c: ClassId, name: Sym) -> Option<GlobalId> {
        let supers = self.supertypes(c);
        supers.iter().find_map(|s| self.class_template(*s).statics.get(&name).copied())
    }

    /// The hidden field with the object around an inner one.
    pub(crate) fn outer_field(&mut self, c: ClassId) -> Option<u32> {
        let name = Sym::new(OUTER);
        self.members(c).fields.iter().position(|f| f.name == name).map(|i| i as u32)
    }

    pub(crate) fn constructors(&mut self, c: ClassId) -> Vec<TemplateId> {
        let methods = self.members(c).methods.clone();
        methods.into_iter().filter(|m| self.template(*m).ast.kind == FuncKind::Constructor).collect()
    }

    /// All methods with this name that an object of the class has. Methods of parents that are
    /// overridden are left out.
    pub(crate) fn methods_named(&mut self, c: ClassId, name: Sym) -> Vec<TemplateId> {
        let mut found: Vec<TemplateId> = Vec::new();
        for s in self.supertypes(c).iter().copied() {
            for m in self.members(s).methods.clone() {
                let ast = &self.template(m).ast;
                if ast.name != name || ast.kind == FuncKind::Constructor {
                    continue;
                }
                let sig = self.signature(m);
                let mut is_new = true;
                for old in &mut found {
                    if self.signature(*old).params != sig.params || !self.is_version(c, *old, m) {
                        continue;
                    }
                    is_new = false;
                    // A default method can override one of an interface that was seen first.
                    let first = self.template(*old).owner.unwrap();
                    if self.class(first).kind == ClassKind::Interface && self.is_subclass(s, first) {
                        *old = m;
                    }
                }
                if is_new {
                    found.push(m);
                }
            }
        }
        found
    }

    /// Whether two methods that `c` has with the same name and parameters are versions of one
    /// method. In a `List<int>`, `remove(int index)` and `remove(T item)` are not.
    fn is_version(&mut self, c: ClassId, a: TemplateId, b: TemplateId) -> bool {
        let name = self.template(a).ast.name;
        if a == b || !self.twins.contains(&name) {
            return true;
        }
        let params = self.signature(a).params.clone();
        for s in self.supertypes(c).iter().copied() {
            let mut twins = Vec::new();
            for m in self.members(s).methods.clone() {
                if self.template(m).ast.name == name && self.signature(m).params == params {
                    twins.push(m);
                }
            }
            if twins.len() > 1 {
                return self.twin_of(a, &twins) == self.twin_of(b, &twins);
            }
        }
        true
    }

    /// Which of several methods with the same parameters another one is a version of.
    fn twin_of(&mut self, m: TemplateId, twins: &[TemplateId]) -> TemplateId {
        if twins.contains(&m) {
            return m;
        }
        let ret = self.signature(m).ret;
        let same: Vec<TemplateId> =
            twins.iter().copied().filter(|t| self.signature(*t).ret == ret).collect();
        if let [one] = same[..] {
            return one;
        }
        let shape = self.generic_params(m);
        let fits = |t: &TemplateId| self.generic_params(*t) == shape;
        twins.iter().copied().find(fits).unwrap_or(twins[0])
    }

    /// For each parameter whether its type is just a type parameter, like that of `add(T item)`.
    pub(crate) fn generic_params(&self, m: TemplateId) -> Vec<bool> {
        let t = self.template(m);
        let owner = t.owner.map(|c| self.class_template(c).ast.clone());
        let names = |name: Sym| {
            let of_class = owner.iter().flat_map(|c| &c.type_params);
            t.ast.type_params.iter().chain(of_class).any(|p| p.name == name)
        };
        let is_generic = |ty: &ast::TypeExpr| match &ty.kind {
            TypeExprKind::Named { path, args } => args.is_empty() && path.len() == 1 && names(path[0]),
            _ => false,
        };
        t.ast.params.iter().map(|p| p.ty.as_ref().is_some_and(is_generic)).collect()
    }

    /// The version of method `m` that objects of the concrete class `c` have.
    pub(crate) fn implementation(&mut self, c: ClassId, m: TemplateId) -> Option<TemplateId> {
        let name = self.template(m).ast.name;
        let sig = self.signature(m);
        let mut best: Option<TemplateId> = None;
        for s in self.supertypes(c).iter().copied() {
            let is_interface = self.class(s).kind == ClassKind::Interface;
            if best.is_some() && !is_interface {
                continue;
            }
            for v in self.members(s).methods.clone() {
                let t = self.template(v);
                let has_body = t.ast.body.is_some() || t.ast.mods.is_native;
                if t.ast.name != name || t.is_static || !has_body {
                    continue;
                }
                if self.signature(v).params != sig.params || !self.is_version(c, v, m) {
                    continue;
                }
                let Some(old) = best else {
                    best = Some(v);
                    continue;
                };
                // A class always wins over an interface, and a more specific interface over a
                // more general one.
                let first = self.template(old).owner.unwrap();
                if self.class(first).kind == ClassKind::Interface && self.is_subclass(s, first) {
                    best = Some(v);
                }
            }
        }
        best
    }

    /// The method that a lambda has to provide to become an object of this class. Only an
    /// interface with exactly one abstract method can be written as a lambda.
    pub(crate) fn function_of(&mut self, c: ClassId) -> Option<Rc<Function>> {
        if self.class(c).kind != ClassKind::Interface {
            return None;
        }
        if let Some(f) = &self.class(c).function {
            return f.clone();
        }
        let mut found: Option<TemplateId> = None;
        let mut count = 0;
        for s in self.supertypes(c).iter().copied() {
            if self.class(s).kind != ClassKind::Interface {
                continue;
            }
            for m in self.members(s).methods.clone() {
                let ast = self.template(m).ast.clone();
                // `Comparator` declares `equals`, but every object has that anyway.
                let is_abstract = ast.body.is_none() && !ast.mods.is_native && !ast.mods.is_static;
                if !is_abstract || self.implementation(c, m).is_some() {
                    continue;
                }
                let sig = self.signature(m);
                let repeats = found.is_some_and(|f| {
                    self.template(f).ast.name == ast.name
                        && self.signature(f).params == sig.params
                        && self.is_version(c, f, m)
                });
                if !repeats {
                    count += 1;
                    found = found.or(Some(m));
                }
            }
        }
        let result = found.filter(|_| count == 1).and_then(|method| {
            let is_generic = !self.template(method).ast.type_params.is_empty();
            let sig = self.signature(method);
            (!is_generic).then(|| Rc::new(Function { method, params: sig.params.clone(), ret: sig.ret }))
        });
        self.classes[c.0 as usize].function = Some(result.clone());
        result
    }

    // ----- which methods run -----

    /// Whether the class of the object decides which version of the method runs.
    pub(crate) fn is_virtual(&self, m: TemplateId) -> bool {
        let t = self.template(m);
        let Some(owner) = t.owner else { return false };
        if self.class(owner).has_any {
            return !t.is_static && t.ast.kind != FuncKind::Constructor;
        }
        let class = self.class_template(owner);
        let is_closed = match class.ast.kind {
            ClassKind::Record | ClassKind::Struct => true,
            ClassKind::Enum => class.ast.constants.iter().all(|c| c.body.is_none()),
            _ => class.ast.mods.is_final,
        };
        !t.is_static
            && t.ast.kind != FuncKind::Constructor
            && !t.ast.mods.is_final
            && t.ast.mods.vis != Visibility::Private
            && !is_closed
    }

    /// How to call an instance method on some object.
    pub(crate) fn method_callee(&mut self, m: TemplateId, args: Vec<Ty>) -> Callee {
        let f = self.instance(m, args.clone());
        if !self.is_virtual(m) {
            return Callee::Func(f);
        }
        self.add_called(f, Member::Method(m, args));
        Callee::Virtual(f)
    }

    fn add_called(&mut self, f: FuncId, member: Member) {
        if self.dispatch.seen.insert(f) {
            self.dispatch.called.push((f, member));
            for i in 0..self.dispatch.live.len() {
                self.add_version(self.dispatch.live[i], self.dispatch.called.len() - 1);
            }
        }
    }

    /// The function that reads a field of an object whose class is only known to be one that
    /// `owner` stands for. Each of them may keep the field in another form.
    pub(crate) fn reader(&mut self, owner: ClassId, index: u32) -> Callee {
        let f = match self.dispatch.readers.get(&(owner, index)) {
            Some(f) => *f,
            None => {
                let field = &self.class(owner).fields[index as usize];
                let (name, ret, span) = (field.name.to_string(), field.ty, field.span);
                let this = self.class(owner).ty;
                let f = self.add_func(hidden_func(name, vec![this], ret, span), Origin::Finished);
                self.dispatch.readers.insert((owner, index), f);
                f
            }
        };
        self.add_called(f, Member::Field(owner, index));
        Callee::Virtual(f)
    }

    /// How many classes are live and how many methods are called so far.
    pub(crate) fn dispatch_size(&self) -> (usize, usize) {
        (self.dispatch.live.len(), self.dispatch.called.len())
    }

    /// Forgets what code that was only tried out needed.
    pub(crate) fn shrink_dispatch(&mut self, (live, called): (usize, usize)) {
        if self.dispatch_size() == (live, called) {
            return;
        }
        for c in self.dispatch.live.split_off(live) {
            self.classes[c.0 as usize].is_live = false;
        }
        for (f, _) in self.dispatch.called.split_off(called) {
            self.dispatch.seen.remove(&f);
        }
        let (classes, seen) = (&self.classes, &self.dispatch.seen);
        self.dispatch.versions.retain(|(c, f), _| classes[c.0 as usize].is_live && seen.contains(f));
    }

    /// Notes that the program creates objects of a class.
    pub(crate) fn mark_live(&mut self, c: ClassId) {
        if std::mem::replace(&mut self.classes[c.0 as usize].is_live, true) {
            return;
        }
        self.lasting(|s| s.check_declaration(c));
        self.dispatch.live.push(c);
        for i in 0..self.dispatch.called.len() {
            self.add_version(c, i);
        }
    }

    fn add_version(&mut self, c: ClassId, call: usize) {
        let (f, member) = self.dispatch.called[call].clone();
        let (mut m, mut args) = match member {
            Member::Method(m, args) => (m, args),
            Member::Field(owner, index) => {
                if let Some(own) = self.instance_for(c, owner) {
                    let version = self.bridge(f, Member::Field(own, index));
                    self.dispatch.versions.insert((c, f), version);
                }
                return;
            }
        };
        let owner = self.template(m).owner.unwrap();
        if self.class(owner).has_any {
            // The same method in the class that the object has.
            let Some(own) = self.instance_for(c, owner) else { return };
            let ast = self.template(m).ast.clone();
            let methods = self.members(own).methods.clone();
            let same = methods.into_iter().find(|o| Rc::ptr_eq(&self.template(*o).ast, &ast));
            m = same.expect("a class has the same methods with any type arguments");
            args = self.fitting_args(m, args);
            let direct = self.instance(m, args.clone());
            if !self.is_same_shape(f, direct) {
                let version = self.bridge(f, Member::Method(m, args));
                self.dispatch.versions.insert((c, f), version);
                return;
            }
            if !self.is_virtual(m) {
                self.dispatch.versions.insert((c, f), direct);
                return;
            }
        } else if !self.is_subclass(c, owner) {
            return;
        }
        let version = match self.implementation(c, m) {
            Some(v) => self.instance(v, args),
            None => match self.class(c).lambda {
                Some(lambda) => lambda,
                None => return,
            },
        };
        self.dispatch.versions.insert((c, f), version);
    }

    /// The type arguments for a method that was called through a type with wildcards. What
    /// they have to do with those of the class is only known now, so some may not fit.
    fn fitting_args(&mut self, m: TemplateId, mut args: Vec<Ty>) -> Vec<Ty> {
        let sig = self.signature(m);
        let known = |args: &[Ty]| args.iter().copied().map(Some).collect::<Vec<_>>();
        for i in 0..args.len().min(sig.fallbacks.len()) {
            let relation = sig.relations.iter().find(|r| r.param == i);
            let (of, is_super) = relation.map_or((sig.fallbacks[i], false), |r| (r.of, r.is_super));
            let of = self.subst(of, &known(&args));
            let arg = self.types.plain(args[i]);
            let fits = if is_super { self.is_within(of, arg) } else { self.is_within(arg, of) };
            if !fits {
                args[i] = of;
            }
        }
        args
    }

    /// Whether `to` can be called in place of `from` as it is.
    fn is_same_shape(&mut self, from: FuncId, to: FuncId) -> bool {
        let (a, b) = (&self.funcs[from.0 as usize], &self.funcs[to.0 as usize]);
        let (a_ret, b_ret) = (a.ret, b.ret);
        let params: Vec<(Ty, Ty)> = a.params.iter().copied().zip(b.params.iter().copied()).skip(1).collect();
        let mut fits = |from: Ty, to: Ty| {
            from == to || (self.types.is_ref(from) && self.types.is_ref(to) && self.converts(from, to))
        };
        fits(b_ret, a_ret) && params.into_iter().all(|(a, b)| fits(a, b))
    }

    /// A function that is called like `f` but passes everything on to a member whose types are
    /// known.
    fn bridge(&mut self, f: FuncId, member: Member) -> FuncId {
        let key = (f, member);
        if let Some(&bridge) = self.dispatch.bridges.get(&key) {
            if self.dormant.remove(&bridge) {
                self.queue.push_back(bridge);
            }
            return bridge;
        }
        let func = &self.funcs[f.0 as usize];
        let func = hidden_func(func.name.clone(), func.params.clone(), func.ret, func.span);
        let bridge = self.add_func(func, Origin::Bridge(f, key.1.clone()));
        self.dispatch.bridges.insert(key, bridge);
        bridge
    }

    pub(crate) fn check_bridge(&mut self, bridge: FuncId, f: FuncId, member: Member) {
        let func = &self.funcs[bridge.0 as usize];
        let (types, ret, span) = (func.params.clone(), func.ret, func.span);
        let owner = match &member {
            Member::Method(m, _) => self.template(*m).owner.unwrap(),
            Member::Field(owner, _) => *owner,
        };
        let is_question = match &member {
            Member::Method(m, _) => {
                let t = self.template(*m);
                t.env.file == STD && asks_for_equal(t.ast.name.as_str()) && self.generic_params(*m).first() == Some(&true)
            }
            _ => false,
        };
        let body = self.in_env(self.class_env(owner), |c| {
            c.enter(Some(ret));
            let params: Vec<LocalId> =
                types.iter().map(|ty| c.new_local(Sym::new("value"), *ty, true, span)).collect();
            let mut values = params.iter().zip(&types).map(|(p, ty)| ir::Expr::new(ir::ExprKind::Local(*p), *ty, span));
            let own = c.class(owner).ty;
            let this = c.upcast(values.next().unwrap(), own);
            let result = match member {
                Member::Field(_, index) => {
                    let ty = c.members(owner).fields[index as usize].ty;
                    ir::Expr::new(ir::ExprKind::Field(Box::new(this), owner, index), ty, span)
                }
                Member::Method(m, args) => {
                    let values: Vec<ir::Expr> = values.collect();
                    let (callee, this) = c.callee_on(this, m, args);
                    let (Callee::Func(target) | Callee::Virtual(target)) = callee;
                    let target = &c.funcs[target.0 as usize];
                    let (wanted, given) = (target.params[1..].to_vec(), target.ret);
                    // `list.contains("a")` is `false` for a `List<int>`.
                    let mut answer = None;
                    if is_question {
                        let name = c.template(m).ast.name;
                        let mut test = ir::Expr::constant(ir::Const::Bool(true), Ty::BOOL, span);
                        for (i, (v, to)) in values.iter().zip(&wanted).enumerate() {
                            if !is_answer(name.as_str(), i) {
                                let next = c.has_type(v.clone(), *to);
                                test = super::pattern::both(test, next, span);
                            }
                        }
                        let other = match (name.as_str(), ret) {
                            ("getOrDefault", _) => values[1].clone(),
                            (_, Ty::BOOL) => ir::Expr::constant(ir::Const::Bool(false), ret, span),
                            (_, Ty::INT) => ir::Expr::constant(ir::Const::Int(-1), ret, span),
                            _ => ir::Expr::constant(ir::Const::Null, ret, span),
                        };
                        answer = Some((test, other));
                    }
                    let mut all = vec![this];
                    all.extend(values.into_iter().zip(wanted).map(|(v, to)| c.turn_into(v, to)));
                    let call = ir::Expr::new(ir::ExprKind::Call(callee, all), given, span);
                    match answer {
                        Some((test, other)) => {
                            let call = c.turn_into(call, ret);
                            let kind = ir::ExprKind::Cond(Box::new(test), Box::new(call), Box::new(other));
                            ir::Expr::new(kind, ret, span)
                        }
                        None => call,
                    }
                }
            };
            let kind = match ret {
                Ty::VOID => ir::StmtKind::Expr(result),
                _ => ir::StmtKind::Return(Some(c.turn_into(result, ret))),
            };
            c.leave(params, vec![Stmt { kind, span }])
        });
        debug_assert!(self.funcs[f.0 as usize].params.len() == types.len());
        self.funcs[bridge.0 as usize].body = Some(body);
    }

    /// Whether an object, or `null`, can be used as a `to`.
    fn has_type(&mut self, value: ir::Expr, to: Ty) -> ir::Expr {
        let span = value.span;
        if self.can_coerce(&value, to) {
            return ir::Expr::constant(ir::Const::Bool(true), Ty::BOOL, span);
        }
        let Some(class) = self.class_for(to) else { return ir::Expr::error(span) };
        let test = ir::Expr::new(ir::ExprKind::InstanceOf(Box::new(value.clone()), class), Ty::BOOL, span);
        if !self.types.is_nullable(to) {
            return test;
        }
        let null = ir::Expr::constant(ir::Const::Null, value.ty, span);
        let is_null = self.make_binary(ast::BinOp::Eq, value, null, Ty::BOOL, span);
        ir::Expr::new(ir::ExprKind::Or(Box::new(is_null), Box::new(test)), Ty::BOOL, span)
    }

    /// Converts a value to a type that only the running program can say it has.
    fn turn_into(&mut self, e: ir::Expr, to: Ty) -> ir::Expr {
        if e.ty == to || self.can_coerce(&e, to) {
            return self.coerce(e, to);
        }
        let span = e.span;
        if let (Some(from), Some(elem)) = (self.types.elem(e.ty), self.types.elem(to)) {
            // An `int[]` as an `Object[]`, or the other way around.
            let arrays = self.special.arrays.expect("part of the standard library");
            let raw = self.class_templates[arrays.0 as usize].raw;
            let copy = self.methods_named(raw, Sym::new("converted"))[0];
            let f = self.instance(copy, vec![from, elem]);
            return ir::Expr::new(ir::ExprKind::Call(Callee::Func(f), vec![e]), to, span);
        }
        if let Some(c) = self.types.class_of(to) {
            // A new list of objects can hold just the numbers that a `List<int>` needs.
            let (template, args) = (self.class(c).template, self.class(c).args.clone());
            let raw = self.special.collections.map(|c| self.class_templates[c.0 as usize].raw);
            if let (Some(raw), true) = (raw, self.special.converted.contains(&template)) {
                let name = self.class_templates[template.0 as usize].name.clone();
                let found = self.methods_named(raw, Sym::new(&format!("converted{name}")));
                if let [convert] = found[..] {
                    let mut all = args.clone();
                    // Its own type parameters come first, and then what `?` stands for.
                    let from = self.types.class_of(e.ty).and_then(|c| self.super_instance(c, template));
                    all.extend(from.map_or(vec![Ty::OBJECT; args.len()], |c| self.class(c).args.clone()));
                    let f = self.instance(convert, all);
                    return ir::Expr::new(ir::ExprKind::Call(Callee::Func(f), vec![e]), to, span);
                }
            }
        }
        let e = match self.types.is_ref(e.ty) {
            true => e,
            false => self.coerce(e, Ty::OBJECT),
        };
        self.downcast(e, to)
    }

    // ----- checking declarations -----

    /// Checks all the code of a class. That of a generic class is checked where it is used.
    pub(crate) fn check_class_template(&mut self, id: ClassTemplateId) {
        let c = self.class_templates[id.0 as usize].raw;
        let mut level = c;
        loop {
            let t = self.class_template(level);
            if !t.ast.type_params.is_empty() {
                return;
            }
            let Some(outer) = self.class(level).outer.filter(|_| t.is_inner) else { break };
            level = outer;
        }
        self.check_declaration(c);
        for m in self.members(c).methods.clone() {
            if self.signature(m).fallbacks.is_empty() {
                self.instance(m, Vec::new());
            }
        }
        self.field_init(c);
    }

    /// Checks how the members of a class fit together and with those of its parents.
    pub(crate) fn check_declaration(&mut self, c: ClassId) {
        if std::mem::replace(&mut self.classes[c.0 as usize].is_checked, true) {
            return;
        }
        if self.class_template(c).env.file == STD {
            return;
        }
        let ast = self.class_template(c).ast.clone();
        self.supertypes(c);
        let methods = self.members(c).methods.clone();
        for (i, f) in ast.fields.iter().enumerate() {
            if let Some(first) = ast.fields[..i].iter().find(|g| g.name == f.name) {
                self.already_declared(f.name, f.name_span, first.name_span);
            }
        }
        for &m in &methods {
            let (name, kind) = (self.template(m).ast.name, self.template(m).ast.kind);
            let is_same = |o: &TemplateId| {
                let ast = &self.template(*o).ast;
                ast.name == name && ast.kind == kind
            };
            let same: Vec<TemplateId> = methods.iter().copied().filter(is_same).collect();
            self.check_duplicates(m, &same);
            self.check_override(c, m);
        }
        if !ast.mods.is_abstract && ast.kind != ClassKind::Interface {
            self.check_complete(c, &ast);
        }
        self.check_sealed(c);
    }

    /// A sealed class lists the classes that extend it, or has them all in its own file.
    fn check_sealed(&mut self, c: ClassId) {
        self.supertypes(c);
        let class = self.class(c);
        let (template, span) = (class.template, class.span);
        let parents: Vec<ClassId> = class.parent.iter().chain(&class.interfaces).copied().collect();
        for p in parents {
            let t = self.class_template(p);
            if !t.ast.mods.is_sealed {
                continue;
            }
            let (ast, env) = (t.ast.clone(), self.class_env(p));
            let is_permitted = if ast.permits.is_empty() {
                env.file == self.class_template(c).env.file && self.class_template(c).base.is_none()
            } else {
                ast.permits.iter().any(|t| {
                    let TypeExprKind::Named { path, .. } = &t.kind else { return false };
                    let found = self.in_env(env.clone(), |s| s.find_type(path));
                    matches!(found, Some(TypeName::Class(id, _)) if id == template)
                })
            };
            if !is_permitted {
                let (name, parent) = (self.class(c).name.clone(), self.class(p).name.clone());
                let mut d = Diagnostic::error(span, format!("`{parent}` is sealed and does not allow `{name}`"));
                d = d.help(match ast.permits.is_empty() {
                    true => "without `permits`, only named classes in the same file can extend it",
                    false => "add the class to the `permits` list",
                });
                self.report(d);
            }
        }
    }

    /// A class without `abstract` must have a body for every method.
    fn check_complete(&mut self, c: ClassId, ast: &ast::ClassDecl) {
        let constants_have_bodies = ast.constants.iter().any(|c| c.body.is_some());
        let mut missing = Vec::new();
        for s in self.supertypes(c).iter().copied() {
            let in_interface = self.class(s).kind == ClassKind::Interface;
            for m in self.members(s).methods.clone() {
                let t = self.template(m);
                let is_abstract = t.ast.mods.is_abstract
                    || (in_interface && t.ast.body.is_none() && !t.ast.mods.is_native);
                if !is_abstract || t.is_static || self.implementation(c, m).is_some() {
                    continue;
                }
                // An enum may leave a method to its constants.
                if !(constants_have_bodies && (s == c || in_interface)) {
                    missing.push((s, m));
                }
            }
        }
        let Some(&(owner, m)) = missing.first() else { return };
        let text = self.describe(m);
        let name = self.class_template(c).name.clone();
        let d = if owner == c {
            Diagnostic::error(
                self.template(m).ast.name_span,
                format!("`{name}` has an abstract method, so it must be `abstract` too"),
            )
            .help(format!("write `abstract class {name}`, or give the method a body"))
        } else {
            let owner = self.class(owner).name.clone();
            let mut d = Diagnostic::error(
                ast.name_span,
                format!("`{name}` does not have the method `{text}` that `{owner}` requires"),
            );
            for (_, m) in missing.iter().skip(1).take(4) {
                let text = self.describe(*m);
                d = d.help(format!("`{text}` is missing too"));
            }
            d
        };
        self.report(d);
    }

    fn check_override(&mut self, c: ClassId, m: TemplateId) {
        let ast = self.template(m).ast.clone();
        if ast.kind == FuncKind::Constructor {
            return;
        }
        let sig = self.signature(m);
        let mut overridden = None;
        let mut names = Vec::new();
        for s in self.supertypes(c).iter().copied().skip(1) {
            for o in self.members(s).methods.clone() {
                let first = self.template(o).ast.clone();
                if first.kind == FuncKind::Constructor || first.mods.vis == Visibility::Private {
                    continue;
                }
                names.push(first.name.as_str());
                if first.name == ast.name
                    && overridden.is_none()
                    && self.signature(o).params == sig.params
                    && self.is_version(c, m, o)
                {
                    overridden = Some(o);
                }
            }
        }
        let Some(o) = overridden else {
            // `@Override` also marks the accessor of a record.
            let components = &self.class_template(c).ast.components;
            if ast.params.is_empty() && components.iter().any(|p| p.name == ast.name) {
                return;
            }
            if let Some(attr) = ast.mods.attr("Override") {
                let msg = format!("`{}` does not override anything", ast.name);
                let mut d = Diagnostic::error(attr.span, msg);
                if names.contains(&ast.name.as_str()) {
                    d = d.help("a parent has a method with this name, but with other parameters");
                } else if let Some(n) = closest(ast.name.as_str(), names.into_iter()) {
                    d = d.help(format!("did you mean `{n}`?"));
                }
                self.report(d);
            }
            return;
        };
        let first = self.template(o).ast.clone();
        let ret = self.signature(o).ret;
        let problem = if first.mods.is_final {
            Some(format!("`{}` is `final` in the parent, so it cannot be overridden", ast.name))
        } else if first.mods.is_static != ast.mods.is_static {
            Some(format!("one `{}` is `static` and the other is not", ast.name))
        } else if first.params.iter().map(|p| p.by_ref).ne(ast.params.iter().map(|p| p.by_ref)) {
            Some(format!("`{}` has a `&` at other parameters than the method it overrides", ast.name))
        } else if ast.mods.is_unsafe && !first.mods.is_unsafe {
            Some(format!("`{}` is not `unsafe` in the parent, so it cannot be here", ast.name))
        } else if ret != sig.ret && !self.is_narrower(sig.ret, ret) {
            let (new, old) = (self.show(sig.ret), self.show(ret));
            Some(format!("this returns `{new}`, but the method it overrides returns `{old}`"))
        } else {
            None
        };
        if let Some(msg) = problem {
            self.report(
                Diagnostic::error(ast.name_span, msg).note(first.name_span, "it overrides this one"),
            );
        }
    }

    /// An overriding method may return a more specific class.
    fn is_narrower(&mut self, ty: Ty, than: Ty) -> bool {
        ty.is_error()
            || than.is_error()
            || (self.types.is_ref(ty) && self.types.is_ref(than) && self.converts(ty, than))
    }

    // ----- constructors -----

    /// A constructor first calls another one, then sets the fields that have initial values,
    /// and then runs its own code.
    pub(crate) fn constructor_body(&mut self, c: ClassId, ast: &FuncDecl, body: &ast::Block) -> Vec<Stmt> {
        let mut code = Vec::new();
        let mut rest = &body.stmts[..];
        let explicit = rest.first().and_then(|s| {
            let StmtKind::Expr(e) = &s.kind else { return None };
            let ast::ExprKind::Call { callee, args, .. } = &e.kind else { return None };
            match callee.kind {
                ast::ExprKind::This => Some((true, args, s.span)),
                ast::ExprKind::Super => Some((false, args, s.span)),
                _ => None,
            }
        });
        self.header(c);
        let parent = self.class(c).parent;
        let mut calls_this = false;
        if let Some((is_this, args, span)) = explicit {
            rest = &rest[1..];
            calls_this = is_this;
            let target = if is_this { Some(c) } else { parent };
            if let Some(target) = target {
                self.cx().before_super = true;
                let call = self.construct_part(target, args, span);
                self.cx().before_super = false;
                code.extend(call.map(|e| Stmt { kind: ir::StmtKind::Expr(e), span }));
            }
        } else if let Some(parent) = parent {
            code.extend(self.implicit_super(parent, ast.name_span));
        }
        let sets_all = ast.mods.attr(synth::EVERY_FIELD).is_some() && !self.has_init_block(c);
        if !calls_this && !sets_all {
            code.extend(self.field_init_call(c, ast.name_span));
        }
        code.extend(self.stmts(rest));
        code
    }

    /// Calls the constructor of the parent without arguments.
    fn implicit_super(&mut self, parent: ClassId, span: Span) -> Option<Stmt> {
        let id = Some(self.class(parent).template);
        if parent == ClassId::OBJECT || id == self.special.enumeration || id == self.special.record {
            return None;
        }
        let constructors = self.constructors(parent);
        let needs_none = |m: &TemplateId| {
            self.template(*m).ast.params.iter().all(|p| p.default.is_some() || p.variadic)
        };
        if !constructors.iter().any(needs_none) {
            let name = self.class_template(parent).name.clone();
            let mut d = Diagnostic::error(span, format!("the constructor of `{name}` needs arguments"))
                .help("call it in the first line of this constructor: `super(...);`");
            for m in constructors.iter().take(3) {
                let text = self.describe(*m);
                d = d.help(format!("there is `{text}`"));
            }
            self.report(d);
            return None;
        }
        let call = self.construct_part(parent, &[], span)?;
        Some(Stmt { kind: ir::StmtKind::Expr(call), span })
    }

    fn field_init_call(&mut self, c: ClassId, span: Span) -> Option<Stmt> {
        let f = self.field_init(c)?;
        let this = self.this(span)?;
        let this = self.as_receiver(this);
        let call = Expr::new(ExprKind::Call(Callee::Func(f), vec![this]), Ty::VOID, span);
        Some(Stmt { kind: ir::StmtKind::Expr(call), span })
    }

    /// Whether a class has code in braces that runs whenever an object is made.
    fn has_init_block(&self, c: ClassId) -> bool {
        let inits = &self.class_template(c).ast.inits;
        inits.iter().any(|i| matches!(i, Init::Block { is_static: false, .. }))
    }

    /// The function that gives fields their initial values, if any have one.
    pub(crate) fn field_init(&mut self, c: ClassId) -> Option<FuncId> {
        if let Some(f) = self.class(c).field_init {
            return f;
        }
        let t = self.class_template(c);
        let needed = t.ast.kind != ClassKind::Interface
            && t.ast.inits.iter().any(|i| match i {
                Init::Field(f) => !f.mods.is_static && f.init.is_some(),
                Init::Block { is_static, .. } => !is_static,
            });
        let (name, span, is_std) = (t.name.clone(), t.ast.name_span, t.env.file == STD);
        let this = self.this_type(c);
        let f = needed.then(|| {
            let func = ir::Func {
                name: format!("{name}.new"),
                linkage: ir::Linkage::Eer,
                params: vec![this],
                has_this: true,
                changes_this: false,
                c_variadic: false,
                ret: Ty::VOID,
                body: None,
                span,
                is_std,
                inline: false,
                class: Some(self.class(c).template.0),
                class_init: None,
                has_effects: false,
            };
            self.add_func(func, Origin::Fields(c))
        });
        self.classes[c.0 as usize].field_init = Some(f);
        f
    }

    /// `final int size = 10;`: like in Java, the plain name `size` means the number itself.
    pub(crate) fn field_constant(&mut self, owner: ClassId, index: u32) -> Option<ir::Const> {
        let field = &self.class(owner).fields[index as usize];
        let (name, ty) = (field.name, field.ty);
        if !field.is_final || !(ty.is_prim() || ty == Ty::STRING) {
            return None;
        }
        if let Some(known) = &field.constant {
            return known.clone();
        }
        // A value that depends on itself is not known.
        self.classes[owner.0 as usize].fields[index as usize].constant = Some(None);
        let ast = self.class_template(owner).ast.clone();
        let init = ast.fields.iter().find(|f| f.name == name && !f.mods.is_static)?.init.as_ref()?;
        if !super::statics::may_be_constant(init) {
            return None;
        }
        let value = self.in_env(self.class_env(owner), |s| {
            s.enter(Some(Ty::VOID));
            let this = s.this_type(owner);
            s.declare_this(this);
            let value = s.expr_to(init, ty);
            s.leave(Vec::new(), Vec::new());
            value.as_const().cloned()
        });
        self.classes[owner.0 as usize].fields[index as usize].constant = Some(value.clone());
        value
    }

    pub(super) fn check_field_inits(&mut self, func: FuncId, c: ClassId) {
        let ast = self.class_template(c).ast.clone();
        let body = self.in_env(self.class_env(c), |s| {
            s.enter(Some(Ty::VOID));
            s.cx().constructs = Some(c);
            let this = s.this_type(c);
            let this = s.declare_this(this);
            let mut code = Vec::new();
            for init in &ast.inits {
                match init {
                    Init::Field(f) if !f.mods.is_static => {
                        let Some(init) = &f.init else { continue };
                        let Some((owner, i)) = s.find_field(c, f.name) else { continue };
                        let ty = s.class(owner).fields[i as usize].ty;
                        let value = s.first_value(f, init, ty);
                        let Some(this) = s.this(f.name_span) else { continue };
                        let place = Expr::new(ExprKind::Field(Box::new(this), owner, i), ty, f.name_span);
                        let set = ExprKind::Assign(Box::new(place), Box::new(value));
                        let set = Expr::new(set, ty, f.name_span);
                        code.push(Stmt { kind: ir::StmtKind::Expr(set), span: f.name_span });
                    }
                    Init::Block { is_static: false, body } => {
                        let inner = s.scoped(|s| s.stmts(&body.stmts));
                        code.push(Stmt { kind: ir::StmtKind::Block(None, inner), span: body.span });
                    }
                    _ => {}
                }
            }
            s.leave(vec![this], code)
        });
        self.funcs[func.0 as usize].body = Some(body);
    }
}

/// Methods that Java lets ask for any object, even one that cannot be there.
pub(crate) fn asks_for_equal(name: &str) -> bool {
    matches!(
        name,
        "contains" | "indexOf" | "lastIndexOf" | "containsKey" | "containsValue" | "remove" | "get"
            | "getOrDefault" | "search" | "removeFirstOccurrence" | "removeLastOccurrence" | "removeKey"
    )
}

/// The second argument of `getOrDefault` is what it gives back.
pub(crate) fn is_answer(name: &str, param: usize) -> bool {
    name == "getOrDefault" && param == 1
}

/// A method that the compiler adds. Stack traces leave it out.
fn hidden_func(name: String, params: Vec<Ty>, ret: Ty, span: Span) -> ir::Func {
    ir::Func {
        name,
        linkage: ir::Linkage::Eer,
        params,
        has_this: true,
        changes_this: false,
        c_variadic: false,
        ret,
        body: None,
        span,
        is_std: true,
        inline: false,
        class: None,
        class_init: None,
        has_effects: false,
    }
}
