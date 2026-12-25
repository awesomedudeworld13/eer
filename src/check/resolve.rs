//! From written types to the types they refer to.

use super::*;
use crate::ast::{TypeExpr, TypeExprKind, TypeParam};
use crate::diag::closest;
use crate::parser;

/// Classes of the standard library that the language itself knows about.
#[derive(Default)]
pub(crate) struct Special {
    /// `Array<T>` has the methods of `T[]`.
    pub array: Option<ClassTemplateId>,
    pub nullable: Option<ClassTemplateId>,
    /// The class of objects that hold a pointer.
    pub pointer: Option<ClassTemplateId>,
    pub record: Option<ClassTemplateId>,
    pub enumeration: Option<ClassTemplateId>,
    pub iterable: Option<ClassTemplateId>,
    pub iterator: Option<ClassTemplateId>,
    pub throwable: Option<ClassTemplateId>,
    pub closeable: Option<ClassTemplateId>,
    /// `(A, B) -> R` is short for the interface `Fn2<A, B, R>`. This lists them by the number
    /// of their parameters.
    pub functions: HashMap<usize, ClassTemplateId>,
    /// `Integer` for `int` and so on.
    pub wrappers: HashMap<Ty, ClassTemplateId>,
    pub wrapped: HashMap<ClassTemplateId, Ty>,
}

/// A generic class or function whose type arguments must keep to the bounds of its declaration.
pub(crate) enum BoundCheck {
    Class(ClassId, Span),
    Func(TemplateId, Vec<Ty>, Span),
}

/// Those that did not.
#[derive(Default)]
pub(crate) struct Misused {
    pub classes: HashSet<ClassId>,
    pub funcs: HashSet<(TemplateId, Vec<Ty>)>,
}

impl<'a> Checker<'a> {
    pub(crate) fn find_special_classes(&mut self) {
        let find = |c: &Self, name: &str| c.files[STD].classes.get(&Sym::new(name)).copied();
        self.special.array = find(self, "Array");
        self.special.pointer = find(self, "Pointer");
        self.special.nullable = find(self, "Nullable");
        self.special.record = find(self, "Record");
        self.special.enumeration = find(self, "Enum");
        self.special.iterable = find(self, "Iterable");
        self.special.iterator = find(self, "Iterator");
        self.special.throwable = find(self, "Throwable");
        self.special.closeable = find(self, "AutoCloseable");
        for n in 0..10 {
            if let Some(id) = find(self, &format!("Fn{n}")) {
                self.special.functions.insert(n, id);
            }
        }
        for p in PRIMITIVES {
            if let Some(id) = find(self, wrapper_name(p)) {
                self.special.wrappers.insert(p, id);
                self.special.wrapped.insert(id, p);
            }
        }
    }

    pub(crate) fn resolve_type(&mut self, t: &TypeExpr) -> Ty {
        match &t.kind {
            TypeExprKind::Prim(p) => Ty::from_prim(*p),
            TypeExprKind::Named { path, args } => {
                let Some(found) = self.find_type(path) else {
                    self.unknown_type(path, t.span);
                    return Ty::ERROR;
                };
                let args: Vec<Ty> = args.iter().map(|a| self.type_arg(a)).collect();
                match found {
                    TypeName::Param(ty) => {
                        if !args.is_empty() {
                            self.error(t.span, "a type parameter cannot have type arguments");
                        }
                        ty
                    }
                    TypeName::Class(id, outer) => self.class_type(id, outer, args, t.span),
                }
            }
            TypeExprKind::Diamond { .. } => {
                self.error(t.span, "`<>` is only allowed after `new`");
                Ty::ERROR
            }
            TypeExprKind::Array(elem) => {
                let elem = self.resolve_value_type(elem);
                if elem.is_error() {
                    return elem;
                }
                self.types.array(elem)
            }
            TypeExprKind::Ptr(elem, volatile) => {
                let elem = self.resolve_type(elem);
                if elem.is_error() {
                    return elem;
                }
                self.types.ptr(elem, *volatile)
            }
            TypeExprKind::Fn(params, ret) => {
                let params: Vec<Ty> = params.iter().map(|p| self.resolve_value_type(p)).collect();
                let ret = self.resolve_type(ret);
                if ret.is_error() || params.iter().any(|p| p.is_error()) {
                    return Ty::ERROR;
                }
                self.function_type(params, ret)
            }
            TypeExprKind::Fixed(..) => {
                self.error(t.span, "arrays stored in place are not supported yet");
                Ty::ERROR
            }
            TypeExprKind::Wildcard(_) => {
                self.error(t.span, "`?` is only allowed between `<` and `>`");
                Ty::ERROR
            }
        }
    }

    /// Resolves the type of a variable, which cannot be `void`.
    pub(crate) fn resolve_value_type(&mut self, t: &TypeExpr) -> Ty {
        let ty = self.resolve_type(t);
        if ty == Ty::VOID {
            self.error(t.span, "a variable cannot have the type `void`");
            return Ty::ERROR;
        }
        ty
    }

    pub(crate) fn type_arg(&mut self, t: &TypeExpr) -> Ty {
        if let TypeExprKind::Wildcard(bound) = &t.kind {
            let bound = bound.as_ref().map_or(Ty::OBJECT, |b| self.resolve_type(b));
            // In a parameter, `?` stands for whatever is passed. Elsewhere it is taken for
            // the type that it says it is at least or at most.
            return match &mut self.wildcards {
                Some(w) if !bound.is_error() => {
                    w.push(bound);
                    let n = w.len() - 1;
                    self.types.infer(n)
                }
                _ => bound,
            };
        }
        let ty = self.resolve_type(t);
        if ty == Ty::VOID {
            self.error(t.span, "`void` cannot be a type argument");
            return Ty::ERROR;
        }
        ty
    }

    /// A class with the type arguments that were written after its name.
    pub(crate) fn class_type(
        &mut self,
        id: ClassTemplateId,
        outer: Option<ClassId>,
        mut args: Vec<Ty>,
        span: Span,
    ) -> Ty {
        if args.iter().any(|a| a.is_error()) {
            return Ty::ERROR;
        }
        if let Some(prim) = self.special.wrapped.get(&id) {
            return self.types.boxed(*prim);
        }
        let ast = self.class_templates[id.0 as usize].ast.clone();
        let count = ast.type_params.len();
        if args.is_empty() && count > 0 {
            // `List` alone holds anything, as in Java.
            args = self.default_args(id, outer);
        } else if args.len() != count {
            let name = &self.class_templates[id.0 as usize].name;
            let takes = match count {
                0 => "no type arguments".to_string(),
                1 => "1 type argument".to_string(),
                n => format!("{n} type arguments"),
            };
            self.error(span, format!("`{name}` takes {takes}, but got {}", args.len()));
            return Ty::ERROR;
        }
        if self.special.nullable == Some(id) {
            return self.types.nullable(args[0]);
        }
        if count == 0 {
            let c = self.instantiate(id, outer, args);
            return self.class(c).ty;
        }
        let c = self.instantiate(id, outer, args);
        if ast.type_params.iter().any(|p| !p.bounds.is_empty()) && !self.sources.is_std(span) {
            self.bound_checks.push(BoundCheck::Class(c, span));
        }
        self.class(c).ty
    }

    /// What a generic class gets for its type parameters when nothing is written.
    pub(crate) fn default_args(&mut self, id: ClassTemplateId, outer: Option<ClassId>) -> Vec<Ty> {
        let ast = self.class_templates[id.0 as usize].ast.clone();
        let env = Env { class: outer, ..self.class_templates[id.0 as usize].env.clone() };
        let mut args = Vec::new();
        for p in &ast.type_params {
            let bound = p.bounds.first().filter(|b| !mentions(b, &ast.type_params));
            args.push(bound.map_or(Ty::OBJECT, |b| self.in_env(env.clone(), |c| c.resolve_type(b))));
        }
        args
    }

    // ----- functions as types -----

    /// The type of functions `(params) -> ret`.
    pub(crate) fn function_type(&mut self, params: Vec<Ty>, ret: Ty) -> Ty {
        let n = params.len();
        let id = match self.special.functions.get(&n) {
            Some(id) => *id,
            None => {
                let names: Vec<String> = (0..n).map(|i| format!("P{i}")).collect();
                let params: Vec<String> = (0..n).map(|i| format!("P{i} p{i}")).collect();
                let source = format!(
                    "interface Fn{n}<{}, R> {{ R call({}); }}",
                    names.join(", "),
                    params.join(", ")
                );
                let holder = parser::parse_members(&source, Sym::new("Fn"), ClassKind::Class, Span::default());
                let env = Env::default();
                let id = self.add_class(&holder.nested[0], format!("Fn{n}"), env, false, None, Vec::new());
                self.special.functions.insert(n, id);
                id
            }
        };
        let mut args = params;
        args.push(ret);
        let c = self.instantiate(id, None, args);
        self.class(c).ty
    }

    /// `(int, String) -> double`, if the class is one of those that stand for function types.
    pub(crate) fn function_name(&self, id: ClassTemplateId, args: &[Ty]) -> Option<String> {
        let (ret, params) = args.split_last()?;
        if self.special.functions.get(&params.len()) != Some(&id) {
            return None;
        }
        Some(format!("({}) -> {}", self.show_all(params), self.show(*ret)))
    }

    /// The class with the methods that values of a type have.
    pub(crate) fn class_for(&mut self, ty: Ty) -> Option<ClassId> {
        match *self.types.kind(ty) {
            TyKind::Class(c) | TyKind::Struct(c) => Some(c),
            TyKind::Array(e) => {
                let array = self.special.array?;
                Some(self.instantiate(array, None, vec![e]))
            }
            TyKind::Boxed(p) => self.wrapper(p),
            _ => self.wrapper(ty),
        }
    }

    /// The class of the object that holds a value that is no object, such as `Integer` for
    /// `int`. The objects that hold a struct belong to the struct itself.
    pub(crate) fn wrapper(&self, value: Ty) -> Option<ClassId> {
        let id = match self.types.kind(value) {
            TyKind::Struct(c) => return Some(*c),
            TyKind::Ptr(..) => self.special.pointer?,
            _ => *self.special.wrappers.get(&value)?,
        };
        Some(self.class_templates[id.0 as usize].raw)
    }

    /// The type whose values the objects of this class hold.
    pub(crate) fn wrapped(&self, c: ClassId) -> Option<Ty> {
        let class = self.class(c);
        if class.kind == ClassKind::Struct {
            return Some(class.ty);
        }
        self.special.wrapped.get(&class.template).copied()
    }

    // ----- names of types -----

    pub(crate) fn find_type(&mut self, path: &[Sym]) -> Option<TypeName> {
        let mut found = self.find_type_name(path[0]);
        let mut rest = &path[1..];
        if found.is_none() {
            // `java.util.List`: the package is not needed to find a class.
            let first = path.iter().position(|s| s.as_str().starts_with(char::is_uppercase))?;
            if first > 0 {
                found = self.find_type_name(path[first]);
                rest = &path[first + 1..];
            }
        }
        for name in rest {
            let TypeName::Class(id, _) = found? else { return None };
            let raw = self.class_templates[id.0 as usize].raw;
            found = self.nested_type(raw, *name);
        }
        found
    }

    fn find_type_name(&mut self, name: Sym) -> Option<TypeName> {
        let mut env = self.env.clone();
        loop {
            let mut names = env.names.as_ref();
            while let Some(n) = names {
                if n.name == name {
                    return Some(n.meaning);
                }
                names = n.next.as_ref();
            }
            let Some(c) = env.class else { break };
            let class = self.class(c);
            let (args, outer) = (class.args.clone(), class.outer);
            let template = self.class_template(c);
            if let Some(i) = template.ast.type_params.iter().position(|p| p.name == name) {
                // Static code belongs to the class as a whole, where `T` has no meaning.
                return Some(TypeName::Param(args.get(i).copied().unwrap_or(Ty::OBJECT)));
            }
            env = Env { class: outer, ..template.env.clone() };
            if let Some(found) = self.nested_type(c, name) {
                return Some(found);
            }
        }
        let id = self.search_order().find_map(|f| self.files[f].classes.get(&name).copied())?;
        Some(TypeName::Class(id, None))
    }

    /// A class declared inside another one or its parents.
    pub(crate) fn nested_type(&mut self, c: ClassId, name: Sym) -> Option<TypeName> {
        for s in self.supertypes(c).iter().copied() {
            let template = self.class_template(s);
            if let Some(&id) = template.nested.get(&name) {
                let nested = &self.class_templates[id.0 as usize];
                let outer = if nested.is_inner { Some(s) } else { nested.env.class };
                return Some(TypeName::Class(id, outer));
            }
        }
        None
    }

    fn unknown_type(&mut self, path: &[Sym], span: Span) {
        let name = path.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(".");
        let mut d = Diagnostic::error(span, format!("there is no type `{name}`"));
        // Names from other languages that are not close to the right one.
        let instead = match name.as_str() {
            "bool" => Some("boolean"),
            "str" | "string" => Some("String"),
            "u8" | "uint8_t" => Some("ubyte"),
            "u16" | "uint16_t" => Some("ushort"),
            "u32" | "uint32_t" | "unsigned" => Some("uint"),
            "u64" | "uint64_t" | "size_t" => Some("ulong"),
            "i8" | "int8_t" => Some("byte"),
            "i16" | "int16_t" => Some("short"),
            "i32" | "int32_t" => Some("int"),
            "i64" | "int64_t" => Some("long"),
            "f32" => Some("float"),
            "f64" => Some("double"),
            _ => {
                let mut known = vec![
                    "boolean", "char", "byte", "short", "int", "long", "ubyte", "ushort", "uint",
                    "ulong", "float", "double",
                ];
                for f in &self.files {
                    known.extend(f.classes.keys().map(|s| s.as_str()));
                }
                let mut level = self.env.class;
                while let Some(c) = level {
                    known.extend(self.class_template(c).nested.keys().map(|s| s.as_str()));
                    level = self.class(c).outer;
                }
                closest(&name, known.into_iter())
            }
        };
        if let Some(n) = instead {
            d = d.help(format!("did you mean `{n}`?"));
        }
        self.report(d);
    }

    // ----- bounds -----

    /// Checks type arguments against bounds like `T extends Comparable<T>`.
    pub(crate) fn check_bounds(&mut self, check: BoundCheck) {
        let (params, args, env, span) = match &check {
            BoundCheck::Class(c, span) => {
                let ast = &self.class_template(*c).ast;
                (ast.type_params.clone(), self.class(*c).args.clone(), self.class_env(*c), *span)
            }
            BoundCheck::Func(id, args, span) => {
                let t = self.template(*id);
                let params = t.ast.type_params.clone();
                let mut env = t.env.clone();
                // Constructors also have the type arguments of their class.
                let args = args[args.len() - params.len()..].to_vec();
                for (p, a) in params.iter().zip(&args) {
                    env.declare(p.name, TypeName::Param(*a));
                }
                (params, args, env, *span)
            }
        };
        let mut all_fit = true;
        for (p, arg) in params.iter().zip(args) {
            if arg.is_error() || self.types.is_open(arg) {
                continue;
            }
            for bound in &p.bounds {
                let bound = self.in_env(env.clone(), |c| c.resolve_type(bound));
                let fits = match (self.class_for(arg), self.class_for(bound)) {
                    (Some(a), Some(b)) => self.is_subclass(a, b),
                    _ => true,
                };
                if !fits {
                    all_fit = false;
                    let (a, b) = (self.show(arg), self.show(bound));
                    let word = match self.class_for(bound).map(|c| self.class(c).kind) {
                        Some(ClassKind::Interface) => "implement",
                        _ => "extend",
                    };
                    let msg = format!("`{a}` does not {word} `{b}`, which `{}` requires", p.name);
                    self.report(Diagnostic::error(span, msg).note(p.span, "it is required here"));
                }
            }
        }
        match check {
            _ if all_fit => {}
            BoundCheck::Class(c, _) => {
                self.misused.classes.insert(c);
            }
            BoundCheck::Func(id, args, _) => {
                self.misused.funcs.insert((id, args));
            }
        }
    }
}

/// True if the type refers to one of the type parameters.
fn mentions(t: &TypeExpr, params: &[TypeParam]) -> bool {
    match &t.kind {
        TypeExprKind::Named { path, args } => {
            params.iter().any(|p| path[0] == p.name) || args.iter().any(|a| mentions(a, params))
        }
        TypeExprKind::Array(t) | TypeExprKind::Ptr(t, _) => mentions(t, params),
        TypeExprKind::Fn(args, ret) => mentions(ret, params) || args.iter().any(|a| mentions(a, params)),
        TypeExprKind::Wildcard(b) => b.as_ref().is_some_and(|b| mentions(b, params)),
        _ => false,
    }
}
