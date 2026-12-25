//! From written types and names to the things they refer to.

use super::*;
use crate::ast::{TypeExpr, TypeExprKind};
use crate::diag::closest;

impl<'a> Checker<'a> {
    pub(crate) fn resolve_type(&mut self, t: &TypeExpr) -> Ty {
        match &t.kind {
            TypeExprKind::Prim(p) => Ty::from_prim(*p),
            TypeExprKind::Named { path, args } => {
                let name = path.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(".");
                if name == "String" && args.is_empty() {
                    return Ty::STRING;
                }
                self.unknown_type(&name, t.span);
                Ty::ERROR
            }
            TypeExprKind::Diamond { .. } => Ty::ERROR,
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
                self.types.func(params, ret)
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

    fn unknown_type(&mut self, name: &str, span: Span) {
        let known = [
            "boolean", "char", "byte", "short", "int", "long", "ubyte", "ushort", "uint", "ulong",
            "float", "double", "String",
        ];
        let mut d = Diagnostic::error(span, format!("there is no type `{name}`"));
        // Names from other languages that are not close to the right one.
        let instead = match name {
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
            _ => closest(name, known.into_iter()),
        };
        if let Some(n) = instead {
            d = d.help(format!("did you mean `{n}`?"));
        }
        self.report(d);
    }

    /// Finds a variable that is declared outside any function.
    pub(crate) fn find_global(&self, name: Sym) -> Option<GlobalId> {
        let own = self.fns.last()?.file;
        self.search_order(own).find_map(|f| self.files[f].globals.get(&name).copied())
    }

    /// All functions called `name` in the nearest file that declares one.
    pub(crate) fn find_functions(&self, name: Sym) -> Vec<TemplateId> {
        let own = self.fns.last().map_or(0, |cx| cx.file);
        self.search_order(own).find_map(|f| self.files[f].funcs.get(&name).cloned()).unwrap_or_default()
    }

    /// A file sees its own declarations first and the standard library's last.
    fn search_order(&self, own: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::once(own).chain((0..self.files.len()).filter(move |&f| f != own))
    }

    pub(crate) fn unknown_name(&mut self, name: Sym, span: Span, what: &str) {
        let mut d = Diagnostic::error(span, format!("there is no {what} called `{name}`"));
        let instead = match name.as_str() {
            "None" | "nil" | "nullptr" | "NULL" | "undefined" => Some("null"),
            "True" => Some("true"),
            "False" => Some("false"),
            "self" => Some("this"),
            "println" | "echo" | "puts" | "cout" => Some("print"),
            _ => None,
        };
        let mut candidates: Vec<&str> = Vec::new();
        if what == "function" {
            candidates.push("print");
            for f in &self.files {
                candidates.extend(f.funcs.keys().map(|s| s.as_str()));
            }
        } else {
            if let Some(cx) = self.fns.last() {
                candidates.extend(cx.scopes.iter().flatten().map(|(s, _)| s.as_str()));
            }
            for f in &self.files {
                candidates.extend(f.globals.keys().map(|s| s.as_str()));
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
