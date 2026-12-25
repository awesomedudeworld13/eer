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
        ClassKind::Class if !has_constructor && !is_anonymous => {
            let mut decl = (**ast).clone();
            add(&mut decl, &format!("@Implied {}() {{}}", ast.name));
            Rc::new(decl)
        }
        _ => ast.clone(),
    }
}

/// A constructor that only passes its parameters on to one of the parent.
pub(crate) fn passing_constructor(class: &ClassDecl, parent: &FuncDecl) -> Rc<FuncDecl> {
    let args: Vec<&str> = parent.params.iter().map(|p| p.name.as_str()).collect();
    let source = format!("{}() {{ super({}); }}", class.name, args.join(", "));
    let made = parse_members(&source, class.name, class.kind, class.name_span).methods.remove(0);
    let mut made = Rc::into_inner(made).unwrap();
    made.params = parent.params.clone();
    made.mods.vis = parent.mods.vis;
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
        let _ = write!(source, "public boolean equals(Object o) {{ return o instanceof {name} other");
        for c in &ast.components {
            let _ = write!(source, " && Objects.equals(this.{0}, other.{0})", c.name);
        }
        source.push_str("; }\n");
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

fn enumeration(ast: &ClassDecl, has_constructor: bool) -> ClassDecl {
    let mut decl = ast.clone();
    let name = ast.name;
    let constants: Vec<&str> = ast.constants.iter().map(|c| c.name.as_str()).collect();
    let mut source = format!(
        "private static final {name}[] $VALUES = {{ {} }};
         public static {name}[] values() {{ return $VALUES.clone(); }}
         public static {name} valueOf(String name) {{ return Enum.find($VALUES, name, \"{name}\"); }}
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

/// The hidden array with all constants of an enum.
pub(crate) fn values_field() -> Sym {
    Sym::new("$VALUES")
}
