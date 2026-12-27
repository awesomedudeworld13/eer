//! `fromJson(text)`: finds out how to make a value of the type that is needed.
//!
//! The standard library has a method for every type of its own, such as `JsonReader.readList`. For a
//! class of the program, this file writes the code that creates an object and sets its fields.

use super::call::{node, Call};
use super::*;
use crate::ast::{Arg, ClassKind, ExprKind as Ast, FuncKind, StmtKind as AstStmt, TypeExprKind};
use crate::ir::Expr;
use crate::parser::parse_members;
use std::fmt::Write;

/// How a type is read.
enum Reader {
    /// By a method of `JsonReader`, with these type arguments.
    Method(TemplateId, Vec<Ty>),
    /// By code that is made for the class.
    Class(ClassId),
}

/// A field that JSON sets.
struct Part {
    name: Sym,
    json: String,
    ty: Ty,
    is_final: bool,
}

/// Why a type cannot be read, and which field has it.
struct Problem {
    ty: Ty,
    why: Option<String>,
    field: Option<String>,
}

impl<'a> Checker<'a> {
    /// Notes whether the program needs methods that write JSON, and what classes it has.
    pub(crate) fn find_json(&mut self, modules: &[(u32, ast::Module)]) {
        fn names(classes: &[Rc<ast::ClassDecl>], all: &mut HashSet<Sym>) {
            for c in classes {
                all.insert(c.name);
                names(&c.nested, all);
            }
        }
        for (file, module) in modules {
            let file = self.sources.file(*file);
            if !file.is_std {
                // All of these turn objects into JSON.
                self.uses_json |= ["toJson", "fetch", "serve", "WebServer", "Response"].iter().any(|f| file.text.contains(f));
                names(&module.classes, &mut self.own_classes);
            }
        }
    }

    /// Whether a variable of another type of the program can hold objects of this class.
    pub(crate) fn has_own_parent(&self, ast: &ast::ClassDecl) -> bool {
        ast.parent.iter().chain(&ast.interfaces).any(|t| match &t.kind {
            TypeExprKind::Named { path, .. } => path.last().is_some_and(|n| self.own_classes.contains(n)),
            _ => false,
        })
    }

    /// The methods of `JsonReader` whose names start like this.
    pub(crate) fn readers(&mut self, start: &str) -> Vec<TemplateId> {
        let holder = self.special.json_reader.expect("part of the standard library");
        let mut found = self.members(self.class_templates[holder.0 as usize].raw).methods.to_vec();
        found.retain(|m| self.template(*m).ast.name.as_str().starts_with(start));
        found
    }

    pub(crate) fn from_json(&mut self, call: Call) -> Expr {
        let Call { at, args, want, span, .. } = call;
        if args.len() != 1 {
            for a in args {
                self.expr(&a.value, None);
            }
            self.error(span, "`fromJson` takes one value: the text".to_string());
            return Expr::error(span);
        }
        let json = self.special.json.expect("part of the standard library");
        let json = self.class(self.class_templates[json.0 as usize].raw).ty;
        let want = want.filter(|t| *t != Ty::VOID && !t.is_error() && !self.types.is_open(*t)).unwrap_or(json);
        if let Some(p) = self.json_problem(want, &mut HashSet::new()) {
            self.expr(&args[0].value, None);
            let mut d = Diagnostic::error(span, format!("`fromJson` cannot make a `{}`", self.show(p.ty)));
            if let Some(why) = p.why {
                d = d.help(why);
            }
            if let Some(field) = p.field {
                d = d.help(format!("{field} has this type; with `transient` in front, JSON leaves it out"));
            }
            self.report(d);
            return Expr { ty: want, ..Expr::error(span) };
        }
        let (method, explicit) = match self.json_reader(want) {
            Some(Reader::Method(method, args)) => (method, args),
            _ => (self.special.make_json.expect("part of the standard library"), vec![want]),
        };
        let callee = Box::new(node(Ast::Name(Sym::new("$json")), at));
        let value = node(Ast::Call { callee, type_args: Vec::new(), args: args.to_vec() }, span);
        let args = [Arg { name: None, value }];
        let call = Call { name: Sym::new("fromJson"), at, explicit: &explicit, args: &args, want: Some(want), span };
        self.call_method(&[method], None, None, call)
    }

    fn json_reader(&mut self, ty: Ty) -> Option<Reader> {
        let readers = self.readers("read");
        let named = |c: &Self, name: &str| {
            readers.iter().copied().find(|m| c.template(*m).ast.name.as_str() == name)
        };
        match self.types.kind(ty).clone() {
            TyKind::Array(elem) => return named(self, "readArray").map(|m| Reader::Method(m, vec![elem])),
            TyKind::Boxed(inner) => return named(self, "readNullable").map(|m| Reader::Method(m, vec![inner])),
            _ => {}
        }
        let class = self.types.class_of(ty);
        for m in readers {
            let sig = self.signature(m);
            if sig.fallbacks.is_empty() {
                if sig.ret == ty {
                    return Some(Reader::Method(m, Vec::new()));
                }
                continue;
            }
            let (Some(c), Some(made)) = (class, self.types.class_of(sig.ret)) else { continue };
            if self.class(c).template == self.class(made).template {
                return Some(Reader::Method(m, self.class(c).args.clone()));
            }
        }
        let class = class?;
        (self.class_template(class).env.file != STD).then_some(Reader::Class(class))
    }

    /// Finds the first type inside this one that cannot be read.
    fn json_problem(&mut self, ty: Ty, seen: &mut HashSet<Ty>) -> Option<Problem> {
        if !seen.insert(ty) {
            return None;
        }
        let problem = |why: Option<String>| Some(Problem { ty, why, field: None });
        let class = match self.json_reader(ty) {
            None => return problem(None),
            Some(Reader::Method(_, args)) => {
                return args.into_iter().find_map(|t| self.json_problem(t, seen));
            }
            Some(Reader::Class(c)) => c,
        };
        let template = self.class_template(class);
        let (kind, name) = (template.ast.kind, template.name.clone());
        if template.is_inner {
            return problem(Some(format!("an object of `{name}` needs one of the class around it; make it `static`")));
        }
        if kind == ClassKind::Enum {
            return None;
        }
        for t in self.json_subclasses(class) {
            if let Some(p) = self.json_problem(t, seen) {
                return Some(p);
            }
        }
        if kind == ClassKind::Interface || self.class_template(class).ast.mods.is_abstract {
            if self.json_subclasses(class).is_empty() {
                return problem(Some(format!("no class of the program is a `{name}`")));
            }
            return None;
        }
        let parts = self.json_parts(class);
        if self.json_constructor(class, &parts).is_none() {
            return problem(Some(
                "it needs a constructor without parameters, or one whose parameters are called like the fields".into(),
            ));
        }
        for p in parts {
            let ty = match *self.types.kind(p.ty) {
                TyKind::Fixed(elem, _) => elem,
                _ => p.ty,
            };
            if let Some(mut found) = self.json_problem(ty, seen) {
                found.field.get_or_insert_with(|| format!("the field `{}` of `{name}`", p.name));
                return Some(found);
            }
        }
        None
    }

    /// The classes of the program whose objects also fit where one of this class is needed.
    fn json_subclasses(&mut self, class: ClassId) -> Vec<Ty> {
        let mut found = Vec::new();
        for i in 0..self.class_templates.len() {
            let t = &self.class_templates[i];
            let is_usable = t.env.file != STD
                && !matches!(t.ast.kind, ClassKind::Interface | ClassKind::Enum)
                && !(t.ast.mods.is_abstract || t.is_inner || t.is_local || t.base.is_some())
                && t.ast.type_params.is_empty();
            let raw = t.raw;
            if is_usable && raw != class && self.supertypes(raw).contains(&class) {
                found.push(self.class(raw).ty);
            }
        }
        found
    }

    /// The fields that JSON sets, those of the parents first.
    fn json_parts(&mut self, class: ClassId) -> Vec<Part> {
        let mut parts = Vec::new();
        for c in self.supertypes(class).iter().rev().copied() {
            let ast = self.class_template(c).ast.clone();
            if self.class_template(c).env.file == STD || ast.kind == ClassKind::Interface {
                continue;
            }
            let fields: Vec<_> = self.members(c).fields.iter().map(|f| (f.name, f.ty, f.is_final)).collect();
            for (name, ty, is_final) in fields {
                let Some(decl) = ast.fields.iter().find(|d| d.name == name && !d.mods.is_static) else { continue };
                let is_function = self
                    .types
                    .class_of(ty)
                    .is_some_and(|c| self.special.functions.values().any(|t| *t == self.class(c).template));
                if decl.mods.is_transient || is_function || matches!(self.types.kind(ty), TyKind::Ptr(..)) {
                    continue;
                }
                let json = synth::json_name(decl).to_string();
                parts.push(Part { name, json, ty, is_final });
            }
        }
        parts
    }

    /// The constructor to use, and which part each parameter gets. One without parameters is best,
    /// because then fields that JSON does not mention keep their first values. But it cannot set
    /// `final` fields.
    fn json_constructor(&mut self, class: ClassId, parts: &[Part]) -> Option<(TemplateId, Vec<usize>)> {
        let mut best: Option<(TemplateId, Vec<usize>)> = None;
        let rank = |c: &[usize]| (c.iter().filter(|i| parts[**i].is_final).count(), c.is_empty(), c.len());
        for m in self.constructors(class) {
            let params = self.template(m).ast.params.clone();
            let find = |p: &ast::Param| parts.iter().rposition(|f| f.name == p.name);
            let Some(chosen) = params.iter().map(find).collect::<Option<Vec<usize>>>() else { continue };
            if best.as_ref().is_none_or(|b| rank(&chosen) > rank(&b.1)) {
                best = Some((m, chosen));
            }
        }
        best
    }

    /// Writes the body of `static <T> T make(Json v)` for one type.
    pub(crate) fn reader_body(&mut self, ty: Ty, env: &mut Env) -> ast::Block {
        let class = self.types.class_of(ty).expect("a class of the program");
        let template = self.class_template(class);
        let (kind, span, name) = (template.ast.kind, template.ast.name_span, template.ast.name);
        let is_abstract = kind == ClassKind::Interface || template.ast.mods.is_abstract;
        env.class = Some(class);
        env.sees_all = true;
        let mut code = String::new();
        let mut defaults = Vec::new();
        let mut types = 0;
        let mut type_name = |ty: Ty| {
            types += 1;
            env.declare(Sym::new(&format!("$T{types}")), Span::default(), TypeName::Param(ty));
            format!("$T{types}")
        };
        let own = type_name(ty);
        if kind == ClassKind::Enum {
            let _ = write!(code, "return $constant(v, {own}.values());");
        } else {
            if kind != ClassKind::Struct {
                code.push_str("if (v.isNull()) return null; ");
            }
            let mut known = Vec::new();
            for sub in self.json_subclasses(class) {
                let sub_name = self.types.class_of(sub).map(|c| self.class_template(c).ast.name).unwrap();
                let sub = type_name(sub);
                let _ = write!(code, "if (v.isClass(\"{sub_name}\")) {{ {sub} $sub = $fromJson(v); return $sub; }} ");
                known.push(sub_name.as_str());
            }
            if is_abstract {
                let _ = write!(code, "throw v.noClass(\"{name}\", \"{}\");", known.iter().map(|k| format!("\\\"{k}\\\"")).collect::<Vec<_>>().join(" or "));
            } else {
                self.reader_of_fields(class, &own, &mut type_name, &mut code, &mut defaults);
            }
        }
        let made = parse_members(&format!("Object $make() {{ {code} }}"), name, ClassKind::Class, span);
        let mut body = made.methods[0].body.clone().unwrap();
        // What a parameter gets if it is missing was written by the program.
        for s in &mut body.stmts {
            let AstStmt::Var(decl) = &mut s.kind else { continue };
            if let Some(Ast::Ternary(_, _, other)) = decl.vars[0].init.as_mut().map(|e| &mut e.kind) {
                let Ast::Int { value, .. } = other.kind else { continue };
                **other = defaults[value as usize].clone();
            }
        }
        body
    }

    fn reader_of_fields(
        &mut self,
        class: ClassId,
        own: &str,
        type_name: &mut dyn FnMut(Ty) -> String,
        code: &mut String,
        defaults: &mut Vec<ast::Expr>,
    ) {
        let parts = self.json_parts(class);
        let (constructor, chosen) = self.json_constructor(class, &parts).expect("found before");
        debug_assert!(self.template(constructor).ast.kind == FuncKind::Constructor);
        code.push_str("v.fields(); ");
        let sig = self.signature(constructor);
        let params = self.template(constructor).ast.params.clone();
        for (i, part) in chosen.iter().enumerate() {
            let (ty, json) = (type_name(sig.params[i]), synth::quoted(&parts[*part].json));
            let _ = match &params[i].default {
                Some(value) => {
                    defaults.push(value.clone());
                    let n = defaults.len() - 1;
                    write!(code, "{ty} $a{i} = v.has({json}) ? $fromJson(v[{json}]) : {n}; ")
                }
                None => write!(code, "{ty} $a{i} = $fromJson(v[{json}]); "),
            };
        }
        let args: Vec<String> = (0..chosen.len()).map(|i| format!("$a{i}")).collect();
        let _ = write!(code, "{own} $made = new {own}({}); ", args.join(", "));
        for (i, p) in parts.iter().enumerate() {
            if p.is_final || chosen.contains(&i) {
                continue;
            }
            let (name, json) = (p.name, synth::quoted(&p.json));
            let _ = match *self.types.kind(p.ty) {
                TyKind::Fixed(elem, count) => {
                    let ty = type_name(elem);
                    write!(
                        code,
                        "if (v.has({json})) {{ for (int $i = 0; $i < {count}; $i++) {{ \
                         {ty} $x = $fromJson(v[{json}][$i]); $made.{name}[$i] = $x; }} }} "
                    )
                }
                _ => {
                    let ty = type_name(p.ty);
                    write!(code, "if (v.has({json})) {{ {ty} $x = $fromJson(v[{json}]); $made.{name} = $x; }} ")
                }
            };
        }
        code.push_str("return $made;");
    }
}
