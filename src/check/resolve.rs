//! From written types to the types they refer to.

use super::*;
use crate::ast::{TypeExpr, TypeExprKind, TypeParam};
use crate::diag::closest;
use crate::parser;

/// More than this would not fit on the stack anyway.
const MAX_IN_PLACE: i128 = 1 << 24;

/// Classes of the standard library that the language itself knows about.
#[derive(Default)]
pub(crate) struct Special {
    /// `Array<T>` has the methods of `T[]`.
    pub array: Option<ClassTemplateId>,
    pub nullable: Option<ClassTemplateId>,
    /// The class of objects that hold a pointer.
    pub pointer: Option<ClassTemplateId>,
    pub class: Option<ClassTemplateId>,
    pub objects: Option<ClassTemplateId>,
    pub arrays: Option<ClassTemplateId>,
    pub collections: Option<ClassTemplateId>,
    /// `Collection` and `Map`, which can be copied to change what they hold.
    pub converted: Vec<ClassTemplateId>,
    pub record: Option<ClassTemplateId>,
    pub enumeration: Option<ClassTemplateId>,
    pub iterable: Option<ClassTemplateId>,
    pub iterator: Option<ClassTemplateId>,
    /// `Cell`, a place in a grid
    pub cell: Option<ClassTemplateId>,
    pub throwable: Option<ClassTemplateId>,
    pub locks: Option<ClassTemplateId>,
    pub input: Option<ClassTemplateId>,
    pub json: Option<ClassTemplateId>,
    pub json_reader: Option<ClassTemplateId>,
    /// `JsonReader.make`, whose code is made for every type.
    pub make_json: Option<TemplateId>,
    pub globals: Option<ClassTemplateId>,
    pub math: Option<ClassTemplateId>,
    pub comparator: Option<ClassTemplateId>,
    pub order: Option<ClassTemplateId>,
    pub map: Option<ClassTemplateId>,
    pub closeable: Option<ClassTemplateId>,
    pub list: Option<ClassTemplateId>,
    /// `(A, B) -> R` is short for the interface `Fn2<A, B, R>`. This lists them by the number
    /// of their parameters.
    pub functions: HashMap<usize, ClassTemplateId>,
    /// `Integer` for `int` and so on.
    pub wrappers: HashMap<Ty, ClassTemplateId>,
    pub wrapped: HashMap<ClassTemplateId, Ty>,
    /// The text that can be changed.
    pub string: Option<ClassTemplateId>,
    pub bigint: Option<ClassTemplateId>,
    pub decimal: Option<ClassTemplateId>,
}

/// The numbers of any size, which are structs in the standard library.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Big {
    Int,
    Decimal,
}

/// The struct for a name that can also be `null`. The last two are for Java's code.
fn big_wrapper(name: &str, is_java: bool) -> Option<&'static str> {
    match name {
        "BigInt" => Some("bigint"),
        "Decimal" => Some("decimal"),
        "BigInteger" if is_java => Some("bigint"),
        "BigDecimal" if is_java => Some("decimal"),
        _ => None,
    }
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
        self.special.class = find(self, "Class");
        self.special.objects = find(self, "Objects");
        self.special.arrays = find(self, "Arrays");
        self.special.collections = find(self, "Collections");
        self.special.converted = ["Collection", "Map"].into_iter().filter_map(|n| find(self, n)).collect();
        self.special.string = find(self, "string");
        self.special.bigint = find(self, "bigint");
        self.special.decimal = find(self, "decimal");
        self.special.enumeration = find(self, "Enum");
        self.special.list = find(self, "List");
        self.special.iterable = find(self, "Iterable");
        self.special.iterator = find(self, "Iterator");
        self.special.cell = find(self, "Cell");
        self.special.locks = find(self, "Locks");
        self.special.input = find(self, "Input");
        self.special.json = find(self, "Json");
        self.special.json_reader = find(self, "JsonReader");
        self.special.make_json = self.readers("make").first().copied();
        self.special.globals = find(self, "Globals");
        self.special.math = find(self, "Math");
        self.special.comparator = find(self, "Comparator");
        self.special.order = find(self, "Order");
        self.special.map = find(self, "Map");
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
                self.explain_type(path, t.span);
                let Some(found) = self.find_type(path) else {
                    self.unknown_type(path, t.span);
                    return Ty::ERROR;
                };
                let written = args;
                let before = std::mem::take(&mut self.used_any);
                let mut args: Vec<Ty> = args.iter().map(|a| self.type_arg(a)).collect();
                let used = std::mem::replace(&mut self.used_any, before);
                self.used_any |= used;
                match found {
                    TypeName::Param(ty) => {
                        if !args.is_empty() {
                            self.error(t.span, "a type parameter cannot have type arguments");
                        }
                        self.used_any |= self.types.is_any(ty);
                        self.types.plain(ty)
                    }
                    TypeName::Class(id, outer) => {
                        // `BigInt` is a `bigint` that can be `null`.
                        let is_big = Some(id) == self.special.bigint || Some(id) == self.special.decimal;
                        if is_big && big_wrapper(path.last().unwrap().as_str(), true).is_some() {
                            let ty = self.class_type(id, outer, args, t.span);
                            return self.types.nullable(ty);
                        }
                        self.reject_exact_wrapper(id, t.span);
                        if !used && args.iter().any(|a| self.types.is_any(*a)) {
                            self.settle_wildcards(id, outer, written, &mut args);
                        }
                        self.class_type(id, outer, args, t.span)
                    }
                }
            }
            TypeExprKind::Inner { outer, name, name_span, args } => {
                let around = self.resolve_type(outer);
                if around.is_error() {
                    return around;
                }
                let args = args.iter().map(|a| self.type_arg(a)).collect();
                let class = self.types.class_of(around);
                let Some(TypeName::Class(id, outer)) = class.and_then(|c| self.nested_type(c, *name)) else {
                    let shown = self.show(around);
                    self.error(*name_span, format!("`{shown}` has no class `{name}` inside"));
                    return Ty::ERROR;
                };
                let template = &self.class_templates[id.0 as usize];
                let (is_inner, full_name, declared) = (template.is_inner, template.name.clone(), template.ast.name_span);
                self.note_use(*name_span, declared);
                if self.is_asked(*name_span) {
                    self.explain_class(id, *name_span);
                }
                if !is_inner {
                    let shown = self.show(around);
                    self.report(
                        Diagnostic::error(t.span, format!("`{name}` does not belong to a certain `{shown}`"))
                            .help(format!("write `{full_name}`, without the type arguments in front of it")),
                    );
                    return Ty::ERROR;
                }
                self.class_type(id, outer, args, t.span)
            }
            TypeExprKind::Diamond { path } => {
                match self.find_type(path) {
                    Some(_) => self.error(t.span, "`<>` is only allowed after `new`"),
                    None => self.unknown_type(path, t.span),
                }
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
                self.report(
                    Diagnostic::error(t.span, "only a variable or a field can store an array in place")
                        .help("here, `int[]` refers to an array, and `int*` points at its first element"),
                );
                Ty::ERROR
            }
            TypeExprKind::Wildcard(..) => {
                self.error(t.span, "`?` is only allowed between `<` and `>`");
                Ty::ERROR
            }
        }
    }

    /// `Short` and `Float` go with `short` and `float`, which are only for hardware code.
    fn reject_exact_wrapper(&mut self, id: ClassTemplateId, span: Span) {
        if self.env.file == STD || self.files[self.env.file].is_java || self.sources.is_std(span) {
            return;
        }
        let instead = match self.special.wrapped.get(&id) {
            Some(&(Ty::SHORT | Ty::USHORT)) => "Integer",
            Some(&Ty::FLOAT) => "Double",
            _ => return,
        };
        let name = &self.class_templates[id.0 as usize].name;
        self.error(span, format!("`{name}` is only for hardware code; use `{instead}`"));
    }

    /// Which number of any size a type is.
    pub(crate) fn big_number(&self, ty: Ty) -> Option<Big> {
        let TyKind::Struct(c) = self.types.kind(ty) else { return None };
        let template = Some(self.class(*c).template);
        match () {
            _ if template == self.special.bigint => Some(Big::Int),
            _ if template == self.special.decimal => Some(Big::Decimal),
            _ => None,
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

    /// Resolves the type of a variable or field, which can be an array in place: `int data[16]`.
    /// `in_code` is false for fields, whose types can be needed in the middle of other code.
    pub(crate) fn resolve_stored_type(&mut self, t: &TypeExpr, in_code: bool) -> Ty {
        let TypeExprKind::Fixed(elem, length) = &t.kind else { return self.resolve_value_type(t) };
        let elem = self.resolve_stored_type(elem, in_code);
        let mut value = ir::Expr::error(length.span);
        if super::statics::may_be_constant(length) {
            if in_code {
                value = self.expr_to(length, Ty::INT);
            } else {
                self.enter(Some(Ty::VOID));
                value = self.expr_to(length, Ty::INT);
                self.leave(Vec::new(), Vec::new());
            }
            if value.ty.is_error() {
                return Ty::ERROR;
            }
        }
        let Some(ir::Const::Int(length)) = value.as_const().cloned() else {
            self.report(
                Diagnostic::error(length.span, "the length of an array in place has to be a constant")
                    .help("for a length that is only known later, use `new int[length]`"),
            );
            return Ty::ERROR;
        };
        let mut all = length;
        let mut inner = elem;
        while let Some((e, n)) = self.types.fixed(inner) {
            all *= i128::from(n);
            inner = e;
        }
        if length < 1 || all > MAX_IN_PLACE {
            let mut d = Diagnostic::error(value.span, format!("an array in place has 1 to {MAX_IN_PLACE} elements"));
            if length > 0 {
                d = d.help("larger ones belong on the heap: `new int[length]`");
            }
            self.report(d);
            return Ty::ERROR;
        }
        if elem.is_error() {
            return Ty::ERROR;
        }
        self.types.intern(TyKind::Fixed(elem, length as u32))
    }

    /// A function like `Comparator<? super T>` is turned into the kind that is needed when it is
    /// passed on, so there the bound can stand for the wildcard. That makes calls faster.
    fn settle_wildcards(
        &mut self,
        id: ClassTemplateId,
        outer: Option<ClassId>,
        written: &[TypeExpr],
        args: &mut [Ty],
    ) {
        let is_function = self.is_plain_function(id);
        let mut bounds = None;
        for (i, arg) in args.iter_mut().enumerate() {
            let TyKind::Any { bound, .. } = *self.types.kind(*arg) else { continue };
            match &written[i].kind {
                TypeExprKind::Wildcard(None, _) => {
                    // `class Box<T extends Shape>`: what is in a `Box<?>` is a `Shape`.
                    let bounds = bounds.get_or_insert_with(|| self.default_args(id, outer));
                    if let Some(bound) = bounds.get(i).filter(|b| !b.is_error()) {
                        *arg = self.types.any(*bound, false);
                    }
                }
                _ if is_function => *arg = bound,
                _ => {}
            }
        }
    }

    /// Whether this is an interface with one abstract method, in which type parameters are only
    /// used by themselves and not as part of other types.
    pub(crate) fn is_plain_function(&mut self, id: ClassTemplateId) -> bool {
        self.plain_methods(id, 0) == Some(1)
    }

    fn plain_methods(&mut self, id: ClassTemplateId, depth: usize) -> Option<usize> {
        let t = &self.class_templates[id.0 as usize];
        if t.ast.kind != ClassKind::Interface || depth > 20 {
            return None;
        }
        let (ast, env) = (t.ast.clone(), t.env.clone());
        let mut count = 0;
        for m in &ast.methods {
            let is_objects = matches!(m.name.as_str(), "equals" | "hashCode" | "toString");
            if m.body.is_some() || m.mods.is_static || m.mods.is_native || is_objects {
                continue;
            }
            count += 1;
            let is_fine = |t: &TypeExpr| match &t.kind {
                TypeExprKind::Named { args, .. } if args.is_empty() => true,
                _ => !mentions(t, &ast.type_params),
            };
            if !m.params.iter().filter_map(|p| p.ty.as_ref()).chain(&m.ret).all(is_fine) {
                return None;
            }
        }
        for i in &ast.interfaces {
            let TypeExprKind::Named { path, .. } = &i.kind else { return None };
            let Some(TypeName::Class(parent, _)) = self.in_env(env.clone(), |c| c.find_type(path)) else {
                return None;
            };
            count += self.plain_methods(parent, depth + 1)?;
        }
        Some(count)
    }

    /// The type of a type argument. If it is written with a type parameter that stands for a
    /// wildcard, it is one too: in a `Map<?, ?>`, a `Set<Map.Entry<K, V>>` is a
    /// `Set<? extends Map.Entry<?, ?>>`.
    pub(crate) fn type_arg(&mut self, t: &TypeExpr) -> Ty {
        if let TypeExprKind::Named { path, args } = &t.kind {
            if let (true, Some(TypeName::Param(ty))) = (args.is_empty(), self.find_type(path)) {
                if self.types.is_any(ty) {
                    self.explain_type(path, t.span);
                    self.used_any = true;
                    return ty;
                }
            }
        }
        let before = std::mem::take(&mut self.used_any);
        let ty = self.written_arg(t);
        let used = std::mem::replace(&mut self.used_any, before);
        self.used_any |= used;
        match used && !ty.is_error() && !matches!(self.types.kind(ty), TyKind::Any { .. } | TyKind::Infer(_)) {
            true => self.around_any(ty),
            false => ty,
        }
    }

    /// `? extends List<?>` for a type argument `List<?>` that came from a `List<T>`.
    pub(crate) fn around_any(&mut self, ty: Ty) -> Ty {
        // An `int[]` is no `Object[]`.
        let bound = if self.types.elem(ty).is_some() { Ty::OBJECT } else { ty };
        self.types.any(bound, false)
    }

    fn written_arg(&mut self, t: &TypeExpr) -> Ty {
        if let TypeExprKind::Wildcard(bound, is_super) = &t.kind {
            let bound = bound.as_ref().map_or(Ty::OBJECT, |b| self.resolve_type(b));
            // In a parameter, `?` stands for whatever is passed, so that the function is made
            // for exactly that.
            return match &mut self.wildcards {
                Some(w) if !bound.is_error() => {
                    let n = w.fallbacks.len();
                    w.fallbacks.push(bound);
                    if *is_super || self.types.is_open(bound) {
                        w.relations.push(Relation { param: n, is_super: *is_super, of: bound });
                    }
                    self.types.infer(n)
                }
                _ if bound.is_error() => bound,
                _ if *is_super && self.used_any => self.types.any(Ty::OBJECT, false),
                _ => self.types.any(bound, *is_super),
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
            let ty = self.types.plain(args[0]);
            return self.types.nullable(ty);
        }
        if ast.kind == ClassKind::Struct && args.iter().any(|a| self.types.is_any(*a)) {
            let name = &self.class_templates[id.0 as usize].name;
            self.report(
                Diagnostic::error(span, format!("`{name}` is a struct, so its type arguments have to be known"))
                    .help("structs are stored in place; a class or interface can have `?`"),
            );
            return Ty::ERROR;
        }
        if count == 0 {
            let c = self.instantiate(id, outer, args);
            return self.class(c).ty;
        }
        let c = self.instantiate(id, outer, args);
        let is_open = self.class(c).args.contains(&Ty::OBJECT) && self.in_raw_class();
        if ast.type_params.iter().any(|p| !p.bounds.is_empty()) && !self.sources.is_std(span) && !is_open {
            self.bound_checks.push(BoundCheck::Class(c, span));
        }
        self.class(c).ty
    }

    /// Whether this is part of a generic class without type arguments. There, `Object` stands for
    /// type parameters like `K extends Comparable<K>`, which it does not fit.
    fn in_raw_class(&self) -> bool {
        let mut level = self.env.class;
        while let Some(c) = level {
            let template = self.class_template(c);
            if template.raw == c && !template.ast.type_params.is_empty() {
                return true;
            }
            level = self.class(c).outer;
        }
        false
    }

    /// The class with ordinary type arguments instead of wildcards, for creating an object.
    pub(crate) fn without_wildcards(&mut self, c: ClassId) -> ClassId {
        let class = self.class(c);
        if !class.args.iter().any(|a| self.types.is_any(*a)) {
            return c;
        }
        let args = class.args.iter().map(|a| self.types.plain(*a)).collect();
        self.instantiate(class.template, class.outer, args)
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
        if !self.files[self.env.file].classes.contains_key(&name) {
            if let Some(found) = self.imported_type(name) {
                return Some(found);
            }
        }
        let find = |c: &Self, name: Sym| c.search_order().find_map(|f| c.files[f].classes.get(&name).copied());
        let is_java = self.files[self.env.file].is_java;
        // `FileException` is Java's `IOException`.
        let long = super::modern::long_exception(name.as_str()).filter(|_| !is_java);
        let id = find(self, name).or_else(|| find(self, Sym::new(long?)))
            // Java's code can use this name for anything.
            .filter(|id| !is_java || Some(*id) != self.special.string)
            .or_else(|| find(self, Sym::new(big_wrapper(name.as_str(), is_java)?)))?;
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
        if super::ask::is_mark(*path.last().unwrap()) {
            self.suggest_type_in(path);
        }
        let name = path.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(".");
        if let Some(help) = path.last().and_then(|n| self.help_for_missing(*n)) {
            self.report(Diagnostic::error(span, format!("`{name}` only exists in Java's code")).help(help));
            return;
        }
        let mut d = Diagnostic::error(span, format!("there is no type `{name}`"));
        // Names from other languages that are not close to the right one.
        let instead = match name.as_str() {
            "bool" => Some("boolean"),
            "string" => Some("String"),
            "str" => Some("string"),
            "u8" | "uint8_t" => Some("ubyte"),
            "u16" | "uint16_t" => Some("ushort"),
            "u32" | "uint32_t" | "unsigned" => Some("uint"),
            "u64" | "uint64_t" | "size_t" => Some("ulong"),
            "i8" | "int8_t" => Some("byte"),
            "i16" | "int16_t" => Some("short"),
            "BigInteger" => Some("bigint"),
            "BigDecimal" => Some("decimal"),
            "i32" | "int32_t" => Some("int"),
            "i64" | "int64_t" => Some("long"),
            "f32" => Some("float"),
            "f64" => Some("double"),
            "let" | "val" => Some("var"),
            "vector" | "list" => Some("ArrayList"),
            "dict" | "unordered_map" => Some("HashMap"),
            "unordered_set" => Some("HashSet"),
            "map" => Some("TreeMap"),
            "set" => Some("TreeSet"),
            "deque" | "queue" => Some("ArrayDeque"),
            "stack" => Some("Stack"),
            "priority_queue" => Some("PriorityQueue"),
            _ => {
                let mut known = vec![
                    "boolean", "char", "byte", "int", "long", "ubyte", "uint", "ulong", "double",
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
                let (args, env) = self.declared_args(*id, args);
                (self.template(*id).ast.type_params.clone(), args, env, *span)
            }
        };
        let mut all_fit = true;
        let waiting = self.bound_checks.len();
        for (p, arg) in params.iter().zip(args) {
            if arg.is_error() || self.types.is_open(arg) || self.types.is_any(arg) {
                continue;
            }
            for bound in &p.bounds {
                if !self.in_env(env.clone(), |c| c.satisfies(arg, bound)) {
                    all_fit = false;
                    let bound = self.in_env(env.clone(), |c| c.resolve_type(bound));
                    let (a, b) = (self.show(arg), self.show(bound));
                    let word = match self.class_for(bound).map(|c| self.class(c).kind) {
                        Some(ClassKind::Interface) => "implement",
                        _ => "extend",
                    };
                    let msg = format!("`{a}` does not {word} `{b}`, which `{}` requires", p.name);
                    let mut d = Diagnostic::error(span, msg).note(p.span, "it is required here");
                    let is_order = self.class_for(bound).is_some_and(|c| self.class(c).name.starts_with("Comparable<"));
                    let is_list = is_order && self.class_for(arg).is_some_and(|c| self.class(c).name.starts_with("List<"));
                    if is_list && !self.files[self.env.file].is_java {
                        d = d.help("to sort by several values, write `sort(people, p -> [p.age, p.name])`");
                    }
                    self.report(d);
                }
            }
        }
        // `class Shape<T extends Shape<T>>`: the bound itself would be checked again and again.
        self.bound_checks.truncate(waiting);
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

impl<'a> Checker<'a> {
    /// The type arguments for the parameters that a function declares itself, and what its
    /// code sees. The others are those of its class and those that `?` stands for.
    pub(crate) fn declared_args(&mut self, id: TemplateId, args: &[Ty]) -> (Vec<Ty>, Env) {
        let declared = self.signature(id).declared;
        let t = self.template(id);
        let mut env = t.env.clone();
        let args = args[declared - t.ast.type_params.len()..declared].to_vec();
        for (p, a) in t.ast.type_params.iter().zip(&args) {
            env.declare(p.name, p.span, TypeName::Param(*a));
        }
        (args, env)
    }

    /// Whether a type argument fits a bound like `Comparable<? super T>`.
    fn satisfies(&mut self, arg: Ty, bound: &TypeExpr) -> bool {
        let arg = self.types.plain(arg);
        let ty = self.resolve_type(bound);
        let (Some(a), Some(b)) = (self.class_for(arg), self.class_for(ty)) else { return true };
        if self.is_subclass(a, b) {
            return true;
        }
        let Some(found) = self.super_instance(a, self.class(b).template) else { return false };
        let TypeExprKind::Named { args: wanted, .. } = &bound.kind else { return false };
        let has = self.class(found).args.clone();
        // An `int` is as good as an `Integer`.
        let plain = |c: &Self, ty: Ty| c.types.unboxed(ty).unwrap_or(ty);
        wanted.len() == has.len()
            && wanted.iter().zip(has).all(|(want, has)| {
                let has = plain(self, has);
                let (want, is_super) = match &want.kind {
                    TypeExprKind::Wildcard(None, _) => return true,
                    TypeExprKind::Wildcard(Some(of), is_super) => (&**of, Some(*is_super)),
                    _ => (want, None),
                };
                let want = self.resolve_type(want);
                let want = plain(self, want);
                match is_super {
                    Some(true) => self.converts(want, has),
                    Some(false) => self.converts(has, want),
                    None => want == has,
                }
            })
    }

    /// Whether what is known about the type parameters of a function agrees with their bounds.
    pub(crate) fn within_bounds(&mut self, id: TemplateId, known: &[Option<Ty>]) -> bool {
        let ast = self.template(id).ast.clone();
        if ast.type_params.iter().all(|p| p.bounds.is_empty()) {
            return true;
        }
        let all: Vec<Ty> = known.iter().map(|k| k.unwrap_or(Ty::ERROR)).collect();
        let (args, env) = self.declared_args(id, &all);
        let is_open = |p: &TypeParam, arg: &Ty| arg.is_error().then(|| p.clone());
        let unknown: Vec<TypeParam> =
            ast.type_params.iter().zip(&args).filter_map(|(p, a)| is_open(p, a)).collect();
        ast.type_params.iter().zip(&args).all(|(p, arg)| {
            arg.is_error()
                || self.types.is_open(*arg)
                || p.bounds.iter().all(|b| {
                    // Even if it is not known of what, an array is no `Collection`.
                    let is_generic = matches!(&b.kind, TypeExprKind::Named { args, .. } if !args.is_empty());
                    if is_generic && self.types.elem(*arg).is_some() {
                        return false;
                    }
                    mentions(b, &unknown) || self.in_env(env.clone(), |c| c.satisfies(*arg, b))
                })
        })
    }
}

/// True if the type refers to one of the type parameters.
fn mentions(t: &TypeExpr, params: &[TypeParam]) -> bool {
    match &t.kind {
        TypeExprKind::Named { path, args } => {
            params.iter().any(|p| path[0] == p.name) || args.iter().any(|a| mentions(a, params))
        }
        TypeExprKind::Inner { outer, args, .. } => {
            mentions(outer, params) || args.iter().any(|a| mentions(a, params))
        }
        TypeExprKind::Array(t) | TypeExprKind::Ptr(t, _) => mentions(t, params),
        TypeExprKind::Fn(args, ret) => mentions(ret, params) || args.iter().any(|a| mentions(a, params)),
        TypeExprKind::Wildcard(b, _) => b.as_ref().is_some_and(|b| mentions(b, params)),
        _ => false,
    }
}
