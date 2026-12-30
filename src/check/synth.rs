//! Members that every class of some kind has without writing them, such as the `equals` of a
//! record. They are added as Eer source, before anything is checked.

use crate::ast::*;
use crate::parser::parse_members;
use crate::source::Sym;
use std::fmt::Write;
use std::rc::Rc;

pub(crate) fn expand(ast: &Rc<ClassDecl>, is_anonymous: bool) -> Rc<ClassDecl> {
    let has_constructor = ast.methods.iter().any(|m| m.kind == FuncKind::Constructor);
    match ast.kind {
        ClassKind::Record => Rc::new(record(ast)),
        ClassKind::Enum => Rc::new(enumeration(ast, has_constructor)),
        ClassKind::Struct => Rc::new(structure(ast, has_constructor)),
        ClassKind::Class if !has_constructor && !is_anonymous => {
            let mut decl = (**ast).clone();
            add(&mut decl, &format!("@Implied {}() {{}}", ast.name));
            Rc::new(decl)
        }
        _ => ast.clone(),
    }
}

/// The hidden method that writes all fields as JSON. With `is_typed`, the class is mentioned, too.
pub(crate) fn add_save(ast: &Rc<ClassDecl>, is_typed: bool) -> Rc<ClassDecl> {
    let mut source = "boolean $save($JsonOutput out) { ".to_string();
    if is_typed {
        let _ = write!(source, "out.type(\"{}\"); ", ast.name);
    }
    if ast.kind == ClassKind::Class {
        source.push_str("super.$save(out); ");
    }
    for f in ast.fields.iter().filter(|f| !f.mods.is_static && !f.mods.is_transient) {
        let value = match f.ty.as_ref().map(|t| &t.kind) {
            Some(TypeExprKind::Fn(..) | TypeExprKind::Ptr(..)) => continue,
            Some(TypeExprKind::Fixed(..)) => format!("this.{}.clone()", f.name),
            _ => format!("this.{}", f.name),
        };
        let _ = write!(source, "out.field({}, {value}); ", quoted(json_name(f)));
    }
    source.push_str("return true; }");
    let mut decl = (**ast).clone();
    add(&mut decl, &source);
    Rc::new(decl)
}

/// What a field is called in JSON: `@Name("first_name") String firstName;`.
pub(crate) fn json_name(f: &FieldDecl) -> &str {
    f.mods.text("Name").unwrap_or(f.name.as_str())
}

pub(crate) fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"))
}

/// A constructor that only passes its parameters on to one of the parent.
pub(crate) fn passing_constructor(class: &ClassDecl, parent: &FuncDecl) -> Rc<FuncDecl> {
    let args: Vec<&str> = parent.params.iter().map(|p| p.name.as_str()).collect();
    let source = format!("{}() {{ super({}); }}", class.name, args.join(", "));
    let made = parse_members(&source, class.name, class.kind, class.name_span).methods.remove(0);
    let mut made = Rc::into_inner(made).unwrap();
    made.params = parent.params.clone();
    made.mods.vis = parent.mods.vis;
    made.mods.is_unsafe = parent.mods.is_unsafe;
    Rc::new(made)
}

fn add(decl: &mut ClassDecl, source: &str) {
    let added = parse_members(source, decl.name, decl.kind, decl.name_span);
    decl.methods.extend(added.methods);
    decl.fields.extend(added.fields);
    decl.inits.extend(added.inits);
}

fn has_method(decl: &ClassDecl, name: &str, params: usize) -> bool {
    decl.methods.iter().any(|m| m.name.as_str() == name && m.params.len() == params)
}

fn record(ast: &ClassDecl) -> ClassDecl {
    let mut decl = ast.clone();
    let name = ast.name;
    let mods = Modifiers { vis: Visibility::Private, is_final: true, ..Modifiers::default() };
    let mut fields = Vec::new();
    let mut set_fields = String::new();
    for c in &ast.components {
        // `record Row(int... values)` stores an array.
        let ty = c.ty.clone().map(|t| match c.variadic {
            true => TypeExpr { span: t.span, kind: TypeExprKind::Array(Box::new(t)) },
            false => t,
        });
        let (name, name_span) = (c.name, c.span);
        fields.push(Rc::new(FieldDecl { name, name_span, ty: ty.clone(), init: None, mods: mods.clone() }));
        let _ = write!(set_fields, "this.{0} = {0}; ", c.name);
        if !has_method(ast, c.name.as_str(), 0) {
            let getter = parse_members(
                &format!("Object {0}() {{ return this.{0}; }}", c.name),
                ast.name,
                ClassKind::Class,
                c.span,
            );
            let mut getter = Rc::into_inner(getter.methods.into_iter().next().unwrap()).unwrap();
            getter.ret = ty;
            decl.methods.push(Rc::new(getter));
        }
    }
    decl.fields.splice(0..0, fields);

    // The constructor takes the components in order. A compact one only checks or adjusts them.
    let mut constructor = parse_members(&format!("{name}() {{ {set_fields} }}"), name, ast.kind, ast.name_span)
        .methods
        .into_iter()
        .map(|m| Rc::into_inner(m).unwrap())
        .next()
        .unwrap();
    constructor.params = ast.components.clone();
    if let Some(i) = decl.methods.iter().position(|m| m.mods.attr("Compact").is_some()) {
        let compact = decl.methods.remove(i);
        let own = &compact.body.as_ref().unwrap().stmts;
        let body = constructor.body.as_mut().unwrap();
        body.stmts.splice(0..0, own.iter().cloned());
        constructor.name_span = compact.name_span;
        constructor.mods = compact.mods.clone();
        decl.methods.push(Rc::new(constructor));
    } else {
        let is_written = decl.methods.iter().any(|m| {
            m.kind == FuncKind::Constructor
                && m.params.len() == ast.components.len()
                && m.params.iter().zip(&ast.components).all(|(p, c)| match (&p.ty, &c.ty) {
                    (Some(p), Some(c)) => same_type(p, c),
                    _ => false,
                })
        });
        if !is_written {
            decl.methods.push(Rc::new(constructor));
        }
    }

    let mut source = String::new();
    if !has_method(ast, "equals", 1) {
        let test = |ty: &str| {
            let mut test = format!("o instanceof {ty} other");
            for c in &ast.components {
                let _ = match &c.ty {
                    // `NaN` is equal to itself here, unlike with `==`.
                    Some(TypeExpr { kind: TypeExprKind::Prim(p), .. }) if !matches!(p, Prim::Double | Prim::Float) => {
                        write!(test, " && this.{0} == other.{0}", c.name)
                    }
                    _ => write!(test, " && Objects.equals(this.{0}, other.{0})", c.name),
                };
            }
            test
        };
        // Every part of a large program needs its code, so that no objects are made just for this.
        // That does not work for one that can hold another one like it.
        let is_simple = |c: &Param| match c.ty.as_ref().map(|t| &t.kind) {
            Some(TypeExprKind::Prim(_)) => true,
            Some(TypeExprKind::Named { path, args }) => args.is_empty() && path.len() == 1 && path[0].as_str() == "String",
            _ => false,
        };
        let is_short = ast.components.len() <= 4 && ast.components.iter().all(is_simple);
        let inline = if is_short { "@Inline " } else { "" };
        let _ = match ast.type_params.len() {
            0 => writeln!(source, "{inline}public boolean equals(Object o) {{ return {}; }}", test(name.as_str())),
            // One with other type arguments can still hold the same.
            n => writeln!(
                source,
                "{inline}public boolean equals(Object o) {{ return {} || {}; }}",
                test(name.as_str()).replacen("other", "same", 1).replace("other.", "same."),
                test(&format!("{name}<{}>", vec!["?"; n].join(", "))),
            ),
        };
    }
    if !has_method(ast, "hashCode", 0) {
        source.push_str("public int hashCode() { int hash = 0; ");
        for c in &ast.components {
            let _ = write!(source, "hash = 31 * hash + Objects.hashCode(this.{}); ", c.name);
        }
        source.push_str("return hash; }\n");
    }
    if !has_method(ast, "toString", 0) {
        let _ = write!(source, "public String toString() {{ return \"{name}[");
        for (i, c) in ast.components.iter().enumerate() {
            let comma = if i > 0 { ", " } else { "" };
            let _ = write!(source, "{comma}{0}=\" + this.{0} + \"", c.name);
        }
        source.push_str("]\"; }\n");
    }
    add(&mut decl, &source);
    decl
}

/// A struct can be made from all its fields or from none, unless it has constructors, and is
/// compared and printed field by field.
fn structure(ast: &ClassDecl, has_constructor: bool) -> ClassDecl {
    let mut decl = ast.clone();
    let name = ast.name;
    let own = match &ast.type_params[..] {
        [] => name.to_string(),
        params => {
            let params: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
            format!("{name}<{}>", params.join(", "))
        }
    };
    let fields: Vec<&Rc<FieldDecl>> = ast.fields.iter().filter(|f| !f.mods.is_static).collect();
    // Arrays in place go by their elements. Whether they have rows is the second argument.
    let each_way = |plain: &dyn Fn(Sym) -> String, in_place: &dyn Fn(Sym, bool) -> String| -> Vec<String> {
        let text = |f: &&Rc<FieldDecl>| match f.ty.as_ref().map(|t| &t.kind) {
            Some(TypeExprKind::Fixed(elem, _)) => in_place(f.name, matches!(elem.kind, TypeExprKind::Fixed(..))),
            _ => plain(f.name),
        };
        fields.iter().map(text).collect()
    };
    let equal = |f: Sym, deep: bool| {
        let name = if deep { "deepEquals" } else { "equals" };
        format!("Arrays.{name}(this.{f}.clone(), other.{f}.clone())")
    };
    let mut source = String::new();
    if !has_constructor {
        let _ = writeln!(source, "@Inline {name}() {{}}");
        if !fields.is_empty() && fields.iter().all(|f| f.ty.is_some()) {
            let made = from_all_fields(ast, &fields);
            if !made.params.is_empty() {
                decl.methods.push(Rc::new(made));
            }
        }
    }
    if !has_method(ast, "operator==", 1) && !has_method(ast, "operator==", 2) {
        let same = each_way(&|f| format!("this.{f} == other.{f}"), &|f, deep| equal(f, deep)).join(" && ");
        let same = if fields.is_empty() { "true" } else { &same };
        let _ = writeln!(source, "@Inline public boolean operator==({own} other) {{ return {same}; }}");
    }
    let compares = |to: &str| {
        ast.methods.iter().any(|m| {
            let param = m.params.first().and_then(|p| p.ty.as_ref()).map(|t| &t.kind);
            let is_same = matches!(param, Some(TypeExprKind::Named { path, .. }) if path.last().unwrap().as_str() == to);
            m.name.as_str() == "equals" && m.params.len() == 1 && is_same
        })
    };
    if !compares("Object") {
        let _ = writeln!(
            source,
            "public boolean equals(Object o) {{ return o instanceof {own} other && this.equals(other); }}"
        );
        if !compares(name.as_str()) {
            let same = each_way(&|f| format!("Objects.equals(this.{f}, other.{f})"), &|f, deep| equal(f, deep)).join(" && ");
            let same = if fields.is_empty() { "true" } else { &same };
            let _ = writeln!(source, "public boolean equals({own} other) {{ return {same}; }}");
        }
    }
    if !has_method(ast, "hashCode", 0) {
        let add = each_way(&|f| format!("Objects.hashCode(this.{f})"), &|f, deep| match deep {
            true => format!("Arrays.deepHashCode(this.{f}.clone())"),
            false => format!("Arrays.hashCode(this.{f}.clone())"),
        });
        let add: String = add.iter().map(|hash| format!("hash = 31 * hash + {hash}; ")).collect();
        let _ = writeln!(source, "public int hashCode() {{ int hash = 0; {add}return hash; }}");
    }
    if !has_method(ast, "toString", 0) {
        let text = each_way(&|f| format!("{f}=\" + this.{f} + \""), &|f, deep| match deep {
            true => format!("{f}=\" + Arrays.deepToString(this.{f}.clone()) + \""),
            false => format!("{f}=\" + Arrays.toString(this.{f}.clone()) + \""),
        })
        .join(", ");
        let _ = writeln!(source, "public String toString() {{ return \"{name}[{text}]\"; }}");
    }
    add(&mut decl, &source);
    decl
}

/// `Point(double x, double y)`. A field with a constant as its first value makes the parameter
/// optional. A `final` field that has a value gets no parameter, and neither does an array in place.
fn from_all_fields(ast: &ClassDecl, fields: &[&Rc<FieldDecl>]) -> FuncDecl {
    let is_in_place = |f: &FieldDecl| f.ty.as_ref().is_some_and(|t| matches!(t.kind, TypeExprKind::Fixed(..)));
    let fields: Vec<&Rc<FieldDecl>> =
        fields.iter().copied().filter(|f| !is_in_place(f) || f.init.is_some()).collect();
    let fixed = |f: &FieldDecl| f.init.clone().filter(|_| f.mods.is_final || is_in_place(f));
    let set: String = fields.iter().map(|f| format!("this.{0} = {0}; ", f.name)).collect();
    let source = format!("@Inline @{EVERY_FIELD} {}() {{ {set}}}", ast.name);
    let made = parse_members(&source, ast.name, ast.kind, ast.name_span).methods.remove(0);
    let mut made = Rc::into_inner(made).unwrap();
    for (f, s) in fields.iter().zip(&mut made.body.as_mut().unwrap().stmts) {
        if let (Some(init), StmtKind::Expr(e)) = (fixed(f), &mut s.kind) {
            let ExprKind::Assign { value, .. } = &mut e.kind else { continue };
            **value = init;
        }
    }
    let is_plain = |e: &Expr| {
        super::statics::may_be_constant(e) && !fields.iter().any(|f| mentions(e, f.name))
    };
    let param = |f: &&Rc<FieldDecl>| Param {
        name: f.name,
        span: f.name_span,
        ty: f.ty.clone(),
        default: f.init.clone().filter(is_plain),
        variadic: false,
        is_final: false,
        by_ref: false,
    };
    made.params = fields.iter().filter(|f| fixed(f).is_none()).map(param).collect();
    made
}

/// Marks the constructor that gives every field a value, so that their own first values are
/// not needed.
pub(crate) const EVERY_FIELD: &str = "EveryField";

/// Whether a simple expression uses the variable `name`.
fn mentions(e: &Expr, name: Sym) -> bool {
    match &e.kind {
        ExprKind::Name(n) => *n == name,
        ExprKind::Paren(a) | ExprKind::Unary(_, a) | ExprKind::Cast(_, a) => mentions(a, name),
        ExprKind::Field { base, .. } => mentions(base, name),
        ExprKind::Binary(_, a, b) | ExprKind::And(a, b) | ExprKind::Or(a, b) | ExprKind::OrElse(a, b) => mentions(a, name) || mentions(b, name),
        ExprKind::Ternary(a, b, c) => [a, b, c].into_iter().any(|e| mentions(e, name)),
        _ => false,
    }
}

fn enumeration(ast: &ClassDecl, has_constructor: bool) -> ClassDecl {
    let mut decl = ast.clone();
    let name = ast.name;
    let constants: Vec<&str> = ast.constants.iter().map(|c| c.name.as_str()).collect();
    let mut source = format!(
        "private static final {name}[] $VALUES = {{ {} }};
         public static {name}[] values() {{ return $VALUES.clone(); }}
         public static {name} valueOf(String name) {{ return Enum.find($VALUES, name, {name}.class); }}
        ",
        constants.join(", ")
    );
    if !has_constructor {
        let _ = write!(source, "{name}() {{}}");
    }
    let before = decl.inits.len();
    add(&mut decl, &source);
    // Static fields that the program declares may already use `values()`.
    let added = decl.inits.len() - before;
    decl.inits.rotate_right(added);
    decl
}

/// Whether the type parameters of two functions ask the same of their types.
pub(crate) fn same_bounds(a: &FuncDecl, b: &FuncDecl) -> bool {
    fn bounds(f: &FuncDecl) -> Vec<&TypeExpr> {
        f.type_params.iter().flat_map(|p| &p.bounds).collect()
    }
    let (a, b) = (bounds(a), bounds(b));
    a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| same_type(a, b))
}

fn same_type(a: &TypeExpr, b: &TypeExpr) -> bool {
    let all = |a: &[TypeExpr], b: &[TypeExpr]| {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_type(a, b))
    };
    match (&a.kind, &b.kind) {
        (TypeExprKind::Prim(a), TypeExprKind::Prim(b)) => a == b,
        (TypeExprKind::Named { path: p, args: a }, TypeExprKind::Named { path: q, args: b }) => {
            p.last() == q.last() && all(a, b)
        }
        (
            TypeExprKind::Inner { outer: o, name: n, args: a, .. },
            TypeExprKind::Inner { outer: p, name: m, args: b, .. },
        ) => n == m && same_type(o, p) && all(a, b),
        (TypeExprKind::Array(a), TypeExprKind::Array(b)) => same_type(a, b),
        (TypeExprKind::Ptr(a, v), TypeExprKind::Ptr(b, w)) => v == w && same_type(a, b),
        (TypeExprKind::Fn(a, r), TypeExprKind::Fn(b, s)) => all(a, b) && same_type(r, s),
        (TypeExprKind::Wildcard(a, x), TypeExprKind::Wildcard(b, y)) => match (a, b) {
            (Some(a), Some(b)) => x == y && same_type(a, b),
            (a, b) => a.is_none() && b.is_none(),
        },
        _ => false,
    }
}
