//! Calls: finding the right function and matching arguments to parameters.

use super::*;
use crate::ast::{Arg, ExprKind as Ast};
use crate::diag::closest;
use crate::ir::{Callee, Expr, ExprKind, Stmt, StmtKind};

/// Where the value of one parameter comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    /// The argument at this position.
    Arg(usize),
    Default,
}

/// Why arguments do not match a function's parameters.
enum MapError {
    TooMany,
    Missing(Sym),
    NoSuchName(usize),
    Twice(usize),
}

impl<'a> Checker<'a> {
    pub(crate) fn call(
        &mut self,
        callee: &ast::Expr,
        type_args: &[ast::TypeExpr],
        args: &[Arg],
        span: Span,
    ) -> Expr {
        let Ast::Name(name) = callee.kind else {
            self.check_args_anyway(args);
            self.error(callee.span, "calling this is not supported yet");
            return Expr::error(span);
        };
        if let Some(t) = type_args.first() {
            self.error(t.span, "type arguments are not supported yet");
        }
        if self.find_local(name).is_some() {
            self.check_args_anyway(args);
            self.error(callee.span, format!("`{name}` is a variable, not a function"));
            return Expr::error(span);
        }
        let candidates = self.find_functions(name);
        if candidates.is_empty() {
            if name.as_str() == "print" {
                return self.print(args, span);
            }
            self.check_args_anyway(args);
            self.unknown_name(name, callee.span, "function");
            return Expr::error(span);
        }
        self.call_best(&candidates, name, args, span)
    }

    /// After an error, still looks for mistakes in the arguments.
    fn check_args_anyway(&mut self, args: &[Arg]) {
        for a in args {
            self.expr(&a.value, None);
        }
    }

    /// `print(a, b, sep=" ", end="\n")`
    fn print(&mut self, args: &[Arg], span: Span) -> Expr {
        let mut parts = Vec::new();
        let (mut sep, mut end) = (None, None);
        for a in args {
            match a.name {
                None => {
                    let value = self.expr(&a.value, None);
                    if value.ty == Ty::VOID {
                        self.error(value.span, "this gives no value to print");
                        return Expr::error(span);
                    }
                    if sep.is_some() || end.is_some() {
                        self.error(a.value.span, "values to print come before `sep` and `end`");
                    }
                    parts.push(value);
                }
                Some((name, _)) if name.as_str() == "sep" => {
                    sep = Some(Box::new(self.expr_to(&a.value, Ty::STRING)));
                }
                Some((name, _)) if name.as_str() == "end" => {
                    end = Some(Box::new(self.expr_to(&a.value, Ty::STRING)));
                }
                Some((name, at)) => {
                    let d = Diagnostic::error(at, format!("`print` has no parameter `{name}`"))
                        .help("it has `sep`, printed between values, and `end`, printed last");
                    self.report_named(d, name);
                }
            }
        }
        Expr::new(ExprKind::Print(parts, sep, end), Ty::VOID, span)
    }

    /// Reports a named argument that does not exist. It may have been meant as an assignment.
    fn report_named(&mut self, mut d: Diagnostic, name: Sym) {
        if self.find_local(name).is_some() {
            d = d.help(format!("to change the variable `{name}`, write `({name} = ...)`"));
        }
        self.report(d);
    }

    /// Calls the candidate that fits the arguments best.
    fn call_best(&mut self, candidates: &[TemplateId], name: Sym, args: &[Arg], span: Span) -> Expr {
        if let [only] = candidates {
            return self.call_only(*only, args, span);
        }
        let mut values: Vec<Expr> = Vec::new();
        for a in args {
            let value = self.expr(&a.value, None);
            values.push(value);
        }
        if values.iter().any(|v| v.ty.is_error()) {
            return Expr::error(span);
        }
        let mut best = self.applicable(candidates, args, &values, false);
        if best.is_empty() {
            best = self.applicable(candidates, args, &values, true);
        }
        // Keep the functions that no other one beats.
        let all = best.clone();
        best.retain(|b| !all.iter().any(|a| self.more_specific(a, b) && !self.more_specific(b, a)));
        if best.len() == 1 {
            let (id, map) = best.pop().unwrap();
            let sig = self.signature(id);
            let mut slots: Vec<Option<Expr>> = values.into_iter().map(Some).collect();
            let mut out = Vec::new();
            for (i, source) in map.iter().enumerate() {
                out.push(match source {
                    Source::Arg(a) => {
                        let value = slots[*a].take().unwrap();
                        self.coerce(value, sig.params[i])
                    }
                    Source::Default => self.default_value(id, i),
                });
            }
            return self.finish_call(id, &map, out, span);
        }
        let types: Vec<String> = values.iter().map(|v| self.show(v.ty)).collect();
        let types = types.join(", ");
        let mut d = if best.is_empty() {
            Diagnostic::error(span, format!("no `{name}` takes these arguments: ({types})"))
        } else {
            Diagnostic::error(span, format!("this call fits more than one `{name}`: ({types})"))
                .help("cast an argument to choose one")
        };
        for &id in candidates.iter().take(5) {
            let text = self.describe(id);
            d = d.help(format!("there is `{text}`"));
        }
        self.report(d);
        Expr::error(span)
    }

    /// Calls the only function of its name. Mistakes can then be explained precisely.
    fn call_only(&mut self, id: TemplateId, args: &[Arg], span: Span) -> Expr {
        let ast = self.templates[id.0 as usize].ast.clone();
        let map = match self.map_args(id, args) {
            Ok(map) => map,
            Err(e) => {
                self.check_args_anyway(args);
                self.wrong_args(id, &ast, args, e, span);
                return Expr::error(span);
            }
        };
        let sig = self.signature(id);
        // Check the arguments in the order they are written.
        let mut values: Vec<Option<Expr>> = Vec::new();
        for (a, arg) in args.iter().enumerate() {
            let param = map.iter().position(|s| *s == Source::Arg(a)).unwrap();
            values.push(Some(self.expr_to(&arg.value, sig.params[param])));
        }
        let mut out = Vec::new();
        for (i, source) in map.iter().enumerate() {
            out.push(match source {
                Source::Arg(a) => values[*a].take().unwrap(),
                Source::Default => self.default_value(id, i),
            });
        }
        self.finish_call(id, &map, out, span)
    }

    fn finish_call(&mut self, id: TemplateId, map: &[Source], values: Vec<Expr>, span: Span) -> Expr {
        let func = self.instance(id);
        let ret = self.funcs[func.0 as usize].ret;
        // Named arguments may come in any order, but run in the order they are written.
        let order: Vec<usize> =
            map.iter().filter_map(|s| if let Source::Arg(a) = s { Some(*a) } else { None }).collect();
        if order.is_sorted() {
            return Expr::new(ExprKind::Call(Callee::Func(func), values), ret, span);
        }
        let mut lets: Vec<(usize, Stmt)> = Vec::new();
        let mut finals = Vec::new();
        for (source, value) in map.iter().zip(values) {
            let Source::Arg(a) = source else {
                finals.push(value);
                continue;
            };
            let (ty, at) = (value.ty, value.span);
            let temp = self.new_local(Sym::new("arg"), ty, true, at);
            lets.push((*a, Stmt { kind: StmtKind::Let(temp, Some(value)), span: at }));
            finals.push(Expr::new(ExprKind::Local(temp), ty, at));
        }
        lets.sort_by_key(|(a, _)| *a);
        let call = Expr::new(ExprKind::Call(Callee::Func(func), finals), ret, span);
        let lets = lets.into_iter().map(|(_, s)| s).collect();
        Expr::new(ExprKind::Block(lets, Box::new(call)), ret, span)
    }

    /// Checks a default value where the function is declared, not where it is called.
    fn default_value(&mut self, id: TemplateId, param: usize) -> Expr {
        let t = &self.templates[id.0 as usize];
        let (ast, file) = (t.ast.clone(), t.file);
        let ty = self.signature(id).params[param];
        let default = ast.params[param].default.as_ref().expect("has a default");
        let scopes = std::mem::replace(&mut self.cx().scopes, vec![Vec::new()]);
        let own_file = std::mem::replace(&mut self.cx().file, file);
        let value = self.expr_to(default, ty);
        self.cx().scopes = scopes;
        self.cx().file = own_file;
        value
    }

    /// Matches arguments to parameters by position and name.
    fn map_args(&self, id: TemplateId, args: &[Arg]) -> Result<Vec<Source>, MapError> {
        let ast = &self.templates[id.0 as usize].ast;
        let mut map: Vec<Option<Source>> = vec![None; ast.params.len()];
        for (a, arg) in args.iter().enumerate() {
            let param = match arg.name {
                None if a >= ast.params.len() => return Err(MapError::TooMany),
                None => a,
                Some((name, _)) => match ast.params.iter().position(|p| p.name == name) {
                    Some(i) => i,
                    None => return Err(MapError::NoSuchName(a)),
                },
            };
            if map[param].is_some() {
                return Err(MapError::Twice(a));
            }
            map[param] = Some(Source::Arg(a));
        }
        map.into_iter()
            .zip(&ast.params)
            .map(|(source, p)| match source {
                Some(s) => Ok(s),
                None if p.default.is_some() => Ok(Source::Default),
                None => Err(MapError::Missing(p.name)),
            })
            .collect()
    }

    fn wrong_args(&mut self, id: TemplateId, ast: &ast::FuncDecl, args: &[Arg], e: MapError, span: Span) {
        let name = ast.name;
        let count = |n: usize| if n == 1 { "1 argument".to_string() } else { format!("{n} arguments") };
        let required = ast.params.iter().filter(|p| p.default.is_none()).count();
        let mut d = match e {
            MapError::TooMany => {
                let at = args[ast.params.len()].value.span;
                let most = if required < ast.params.len() { "at most " } else { "" };
                Diagnostic::error(
                    at,
                    format!("`{name}` takes {most}{}, but got {}", count(ast.params.len()), args.len()),
                )
            }
            MapError::Missing(p) => {
                Diagnostic::error(span, format!("the argument `{p}` of `{name}` is missing"))
            }
            MapError::NoSuchName(a) => {
                let (wrong, at) = args[a].name.unwrap();
                let mut d = Diagnostic::error(at, format!("`{name}` has no parameter `{wrong}`"));
                let names = ast.params.iter().map(|p| p.name.as_str());
                if let Some(n) = closest(wrong.as_str(), names) {
                    d = d.help(format!("did you mean `{n}`?"));
                } else if self.find_local(wrong).is_some() {
                    d = d.help(format!("to change the variable `{wrong}`, write `({wrong} = ...)`"));
                }
                d
            }
            MapError::Twice(a) => {
                let at = args[a].name.map_or(args[a].value.span, |(_, at)| at);
                Diagnostic::error(at, "this parameter already has a value")
            }
        };
        let text = self.describe(id);
        d = d.help(format!("its declaration is `{text}`"));
        self.report(d);
    }

    /// The functions that can take these arguments. As in Java, conversions that change more than
    /// the size of a number are only considered (`loose`) if nothing fits without them.
    fn applicable(
        &mut self,
        candidates: &[TemplateId],
        args: &[Arg],
        values: &[Expr],
        loose: bool,
    ) -> Vec<(TemplateId, Vec<Source>)> {
        let mut found = Vec::new();
        for &id in candidates {
            let Ok(map) = self.map_args(id, args) else { continue };
            let sig = self.signature(id);
            let fits = map.iter().zip(&sig.params).all(|(source, &to)| match source {
                Source::Default => true,
                Source::Arg(a) if loose => self.try_coerce(values[*a].clone(), to).is_ok(),
                Source::Arg(a) => self.converts(values[*a].ty, to),
            });
            if fits {
                found.push((id, map));
            }
        }
        found
    }

    /// True if every argument that `a` accepts would also suit `b`.
    fn more_specific(&mut self, a: &(TemplateId, Vec<Source>), b: &(TemplateId, Vec<Source>)) -> bool {
        let (sa, sb) = (self.signature(a.0), self.signature(b.0));
        let param = |map: &[Source], arg| map.iter().position(|s| *s == Source::Arg(arg));
        let count = a.1.iter().filter(|s| matches!(s, Source::Arg(_))).count();
        let mut same = true;
        for arg in 0..count {
            let (Some(i), Some(j)) = (param(&a.1, arg), param(&b.1, arg)) else { return false };
            let (x, y) = (sa.params[i], sb.params[j]);
            if !self.converts(x, y) {
                return false;
            }
            same &= x == y;
        }
        // With the same types, the one that leaves fewer parameters to their defaults wins.
        !same || a.1.len() <= b.1.len()
    }

    /// A function's header, for messages.
    fn describe(&mut self, id: TemplateId) -> String {
        let sig = self.signature(id);
        let ast = self.templates[id.0 as usize].ast.clone();
        let params: Vec<String> = ast
            .params
            .iter()
            .zip(&sig.params)
            .map(|(p, t)| {
                let default = match &p.default {
                    Some(d) => format!(" = {}", self.sources.text_of(d.span)),
                    None => String::new(),
                };
                format!("{} {}{default}", self.show(*t), p.name)
            })
            .collect();
        format!("{} {}({})", self.show(sig.ret), ast.name, params.join(", "))
    }
}
