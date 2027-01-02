//! Turns tokens into a syntax tree. The grammar is Java's with additions: function types,
//! default and named arguments, operators, structs, pointers, `unsafe` and `asm`.

use crate::ast::*;
use crate::diag::Diagnostic;
use crate::lexer::{Kw, Tok, Token, P};
use crate::source::{Span, Sym};
use std::collections::HashSet;
use std::rc::Rc;

/// An error that has already been added to the diagnostics.
#[derive(Debug)]
pub struct Reported;
type PResult<T> = Result<T, Reported>;

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
    diags: Vec<Diagnostic>,
    /// Above zero while trying out a parse that may be abandoned: errors are not recorded.
    quiet: usize,
    /// True in `case` labels, where `x ->` starts the body and not a lambda.
    in_case_label: bool,
    /// True in the type after `instanceof`, where `?` asks what the test found.
    in_test: bool,
    /// The lists with `each` in the expression that is being read.
    each: Vec<(Sym, Span)>,
    /// The unfinished name that an editor asks about, with what stands before it.
    marked: Option<Expr>,
    /// The parts of the file, as positions of tokens, that may use `short` and `float`.
    hardware: Vec<std::ops::Range<usize>>,
    /// True where a value can stand for a parameter: `int f(0) { ... }`.
    allows_cases: bool,
    /// True for the library and for `.java` files, which may have what is a mistake in Eer.
    is_java: bool,
}

/// With `all_types`, `short` and `float` are allowed everywhere and not just in code for hardware.
pub fn parse(tokens: Vec<Token>, all_types: bool) -> (Module, Vec<Diagnostic>) {
    // Not `list.stream()` or `list .= filter(f)`.
    let declares = |name: &str| {
        tokens.windows(3).any(|t| {
            matches!(t[1].tok, Tok::Ident(n) if n.as_str() == name)
                && t[2].tok == Tok::P(P::LParen)
                && !matches!(t[0].tok, Tok::P(P::Dot | P::SafeDot | P::DotEq))
        })
    };
    let own_steps = ["stream", "map", "filter", "forEach"].into_iter().filter(|n| declares(n)).map(Sym::new).collect();
    let own_iterator = declares("iterator");
    let mut p = Parser::new(tokens);
    p.is_java = all_types;
    let mut module = p.module();
    (module.own_steps, module.own_iterator) = (own_steps, own_iterator);
    if !all_types && p.diags.is_empty() {
        p.reject_exact_types();
        p.reject_old_words();
    }
    (module, p.diags)
}

/// Parses members that the compiler adds to a class itself, such as the `equals` of a record.
/// Messages about them point to `span`.
pub fn parse_members(source: &str, class: Sym, kind: ClassKind, span: Span) -> ClassDecl {
    let (mut tokens, _) = crate::lexer::lex(&format!("{{ {source} }}"), span.file);
    tokens.iter_mut().for_each(|t| t.span = span);
    let mut p = Parser::new(tokens);
    let mut decl = ClassDecl::empty(class, span);
    // Only a class body with constants is parsed differently.
    decl.kind = if kind == ClassKind::Enum { ClassKind::Class } else { kind };
    let result = p.class_body(&mut decl);
    debug_assert!(result.is_ok() && p.diags.is_empty(), "{source}\n{:?}", p.diags);
    decl
}

fn prim_of(tok: &Tok) -> Option<Prim> {
    let Tok::Kw(k) = tok else { return None };
    Some(match k {
        Kw::Void => Prim::Void,
        Kw::Boolean => Prim::Boolean,
        Kw::Char => Prim::Char,
        Kw::Byte => Prim::Byte,
        Kw::Short => Prim::Short,
        Kw::Int => Prim::Int,
        Kw::Long => Prim::Long,
        Kw::Ubyte => Prim::Ubyte,
        Kw::Ushort => Prim::Ushort,
        Kw::Uint => Prim::Uint,
        Kw::Ulong => Prim::Ulong,
        Kw::Float => Prim::Float,
        Kw::Double => Prim::Double,
        _ => return None,
    })
}

/// What one declaration in a file or class body turned out to be.
enum Member {
    Func(Rc<FuncDecl>),
    Fields(Vec<Rc<FieldDecl>>),
    Class(Rc<ClassDecl>),
    Init { is_static: bool, body: Block },
}

impl Parser {
    fn new(toks: Vec<Token>) -> Parser {
        Parser { toks, pos: 0, diags: Vec::new(), quiet: 0, in_case_label: false, in_test: false, each: Vec::new(), marked: None, hardware: Vec::new(), allows_cases: false, is_java: false }
    }

    /// `short`, `ushort` and `float` only exist for code that has to match hardware or C, where
    /// the exact size matters: structs, pointers, `native` functions and `unsafe` code.
    fn reject_exact_types(&mut self) {
        let mut at = 0;
        while at < self.toks.len() {
            if let Some(end) = self.hardware.iter().filter(|r| r.contains(&at)).map(|r| r.end).max() {
                at = end;
                continue;
            }
            let span = self.toks[at].span;
            let is_pointer = self.toks.get(at + 1).is_some_and(|t| t.tok == Tok::P(P::Star));
            let found = match self.toks[at].tok {
                Tok::Kw(k @ (Kw::Short | Kw::Ushort)) if !is_pointer => Some((k.text(), "int")),
                Tok::Kw(k @ Kw::Float) if !is_pointer => Some((k.text(), "double")),
                Tok::Float { single: true, .. } => {
                    let d = Diagnostic::error(span, "the suffix `f` is only for hardware code")
                        .help("write the number without it: it is a `double`");
                    self.diags.push(d);
                    None
                }
                _ => None,
            };
            if let Some((name, instead)) = found {
                self.diags.push(
                    Diagnostic::error(span, format!("`{name}` is only for hardware code; use `{instead}`"))
                        .help("structs, pointers, `native` functions and `unsafe` code can use it"),
                );
            }
            at += 1;
        }
    }

    /// Words that Java needs but that say nothing in Eer. Only `.java` files have them.
    fn reject_old_words(&mut self) {
        let is = |i: usize, k: Kw| matches!(self.toks.get(i), Some(t) if t.tok == Tok::Kw(k));
        let name = |i: usize| match self.toks.get(i).map(|t| &t.tok) {
            Some(Tok::Ident(n)) => n.as_str(),
            _ => "",
        };
        let mut found = Vec::new();
        let (mut depth, mut at) = (0, 0);
        while at < self.toks.len() {
            let span = self.toks[at].span;
            let mut report = |span, title: String, help: &str| {
                found.push(Diagnostic::error(span, title).help(help.to_string()));
            };
            match self.toks[at].tok {
                Tok::P(P::LBrace) => depth += 1,
                Tok::P(P::RBrace) => depth -= 1,
                Tok::Kw(Kw::Public) if is(at + 1, Kw::Static) && is(at + 2, Kw::Void) && name(at + 3) == "main" => {
                    let span = span.to(self.toks[at + 3].span);
                    report(span, "a program starts with `void main()`".into(), "it stands on its own, outside of any class");
                    at += 3;
                }
                Tok::Kw(Kw::Public) => {
                    report(span, "`public` is not needed".into(), "leave it out: everything is public that is not `private`");
                }
                Tok::Kw(Kw::Throws) => {
                    report(span, "`throws` is not needed".into(), "leave it out: every function can throw any exception");
                }
                Tok::Kw(Kw::Import) => {
                    let first = at + 1 + is(at + 1, Kw::Static) as usize;
                    if matches!(name(first), "java" | "javax") {
                        let what = "nothing from Java's library has to be imported";
                        let end = (first..self.toks.len()).find(|i| self.toks[*i].tok == Tok::P(P::Semi));
                        let span = span.to(self.toks[end.unwrap_or(first)].span);
                        report(span, what.into(), "leave out this line: the whole standard library is always there");
                    }
                    at = first;
                }
                Tok::Kw(Kw::Static) if depth == 0 => {
                    let what = "`static` is not needed outside of a class";
                    report(span, what.into(), "leave it out: what belongs to no class belongs to no object either");
                }
                Tok::P(P::At) => {
                    let word = name(at + 1).to_string();
                    let help = match word.as_str() {
                        "" | "Override" | "Implicit" | "Name" | "Inline" | "Packed" | "Align" | "Link" | "Symbol"
                        | "Export" | "Pure" | "Separate" => {
                            at += 1;
                            continue;
                        }
                        "SuppressWarnings" | "SafeVarargs" => "leave it out: the compiler gives no such warnings",
                        "FunctionalInterface" => "leave it out: every interface with one method can be a lambda",
                        "ForceInline" | "IntrinsicCandidate" | "HotSpotIntrinsicCandidate" => {
                            "leave it out: the compiler decides; `@Inline` asks for it"
                        }
                        "Contended" => "leave it out; `@Align(64)` gives a struct cache lines of its own",
                        "Deprecated" => "leave it out, and say in a comment what to use instead",
                        _ => "leave it out: it does nothing here",
                    };
                    report(span.to(self.toks[at + 1].span), format!("there is no annotation `@{word}`"), help);
                }
                _ => {}
            }
            at += 1;
        }
        self.diags.extend(found);
    }

    // ----- token access -----

    fn tok(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn tok_at(&self, n: usize) -> &Tok {
        &self.toks[(self.pos + n).min(self.toks.len() - 1)].tok
    }

    fn span(&self) -> Span {
        self.toks[self.pos].span
    }

    fn prev_span(&self) -> Span {
        self.toks[self.pos.saturating_sub(1)].span
    }

    fn bump(&mut self) -> Token {
        let t = self.toks[self.pos].clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn at(&self, p: P) -> bool {
        *self.tok() == Tok::P(p)
    }

    fn at_kw(&self, k: Kw) -> bool {
        *self.tok() == Tok::Kw(k)
    }

    fn at_name(&self, name: &str) -> bool {
        matches!(self.tok(), Tok::Ident(s) if s.as_str() == name)
    }

    fn eat(&mut self, p: P) -> bool {
        let found = self.at(p);
        if found {
            self.bump();
        }
        found
    }

    fn eat_kw(&mut self, k: Kw) -> bool {
        let found = self.at_kw(k);
        if found {
            self.bump();
        }
        found
    }

    /// True if token `n` from here directly follows the one before it, with no space.
    fn adjacent(&self, n: usize) -> bool {
        let i = self.pos + n;
        i < self.toks.len() && self.toks[i - 1].span.hi == self.toks[i].span.lo
    }

    fn fail<T>(&mut self, d: Diagnostic) -> PResult<T> {
        self.report(d);
        Err(Reported)
    }

    fn report(&mut self, d: Diagnostic) {
        if self.quiet == 0 {
            self.diags.push(d);
        }
    }

    fn expect(&mut self, p: P) -> PResult<Span> {
        if self.at(p) {
            return Ok(self.bump().span);
        }
        let msg = format!("expected `{}`, found {}", p.text(), self.tok().describe());
        self.fail(Diagnostic::error(self.span(), msg))
    }

    fn expect_name(&mut self, what: &str) -> PResult<(Sym, Span)> {
        if let Tok::Ident(s) = *self.tok() {
            let span = self.bump().span;
            return Ok((s, span));
        }
        let mut d = Diagnostic::error(
            self.span(),
            format!("expected {what}, found {}", self.tok().describe()),
        );
        if let Tok::Kw(k) = self.tok() {
            d = d.help(format!("`{}` is a keyword and cannot be used as a name", k.text()));
        }
        if self.at(P::LBracket) {
            d = d.help("the length of an array belongs to the value: `int[] data = new int[4];`")
                .help("only an array in place, for hardware, has it behind the name: `int data[4];`");
        }
        self.fail(d)
    }

    /// Requires a `;`. A missing one is reported where it belongs, and parsing goes on as if
    /// it were there.
    fn expect_semi(&mut self) {
        if self.eat(P::Semi) {
            return;
        }
        let end = self.prev_span();
        let span = Span { lo: end.hi.saturating_sub(1).max(end.lo), ..end };
        let mut d = Diagnostic::error(span, "expected `;` after this");
        if self.at(P::Colon) {
            d = Diagnostic::error(self.span(), "expected `;`, found `:`")
                .help("blocks go in braces: `{ ... }`");
            self.bump();
        }
        self.report(d);
    }

    /// Runs `f`; if it fails, goes back to where it started and returns `None`.
    fn attempt<T>(&mut self, f: impl FnOnce(&mut Self) -> PResult<T>) -> Option<T> {
        let start = self.pos;
        let lists = self.each.len();
        self.quiet += 1;
        let result = f(self);
        self.quiet -= 1;
        match result {
            Ok(v) => Some(v),
            Err(Reported) => {
                self.pos = start;
                self.each.truncate(lists);
                None
            }
        }
    }

    /// Checks what follows without moving.
    fn looks_like(&mut self, f: impl FnOnce(&mut Self) -> PResult<bool>) -> bool {
        let start = self.pos;
        let lists = self.each.len();
        self.quiet += 1;
        let result = f(self);
        self.quiet -= 1;
        self.pos = start;
        self.each.truncate(lists);
        result.unwrap_or(false)
    }

    /// After an error, moves to where the next statement or member is likely to start.
    fn recover(&mut self, start: usize) {
        let mut depth = 0usize;
        if self.pos == start {
            // Always make progress.
            if self.at(P::LBrace) {
                depth = 1;
            } else if self.at(P::RBrace) || *self.tok() == Tok::Eof {
                return;
            }
            self.bump();
        }
        loop {
            match self.tok() {
                Tok::Eof => return,
                Tok::P(P::LBrace) => depth += 1,
                Tok::P(P::RBrace) => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                    if depth == 0 {
                        self.bump();
                        return;
                    }
                }
                Tok::P(P::Semi) if depth == 0 => {
                    self.bump();
                    return;
                }
                Tok::Kw(
                    Kw::If | Kw::For | Kw::While | Kw::Return | Kw::Class | Kw::Public | Kw::Private
                    | Kw::Static | Kw::Try | Kw::Switch | Kw::Throw,
                ) if depth == 0 => return,
                _ => {}
            }
            self.bump();
        }
    }

    // ----- declarations -----

    fn module(&mut self) -> Module {
        let mut m = Module::default();
        while *self.tok() != Tok::Eof {
            let start = self.pos;
            if self.eat(P::Semi) {
                continue;
            }
            if self.at(P::RBrace) {
                self.report(Diagnostic::error(self.span(), "this `}` closes nothing"));
                self.bump();
                continue;
            }
            if self.at_kw(Kw::Import) || self.at_kw(Kw::Package) {
                let is_package = self.at_kw(Kw::Package);
                match self.import() {
                    Ok(i) if is_package => m.package = i.path,
                    Ok(i) => m.imports.push(i),
                    Err(Reported) => self.recover(start),
                }
                continue;
            }
            match self.member(None) {
                Ok(Member::Func(f)) => m.funcs.push(f),
                Ok(Member::Fields(fields)) => m.globals.extend(fields),
                Ok(Member::Class(c)) => m.classes.push(c),
                Ok(Member::Init { body, .. }) => self.report(
                    Diagnostic::error(body.span, "statements go inside a function")
                        .help("a program starts in `void main() { ... }`"),
                ),
                Err(Reported) => self.recover(start),
            }
        }
        self.join_cases(&mut m.funcs);
        m
    }

    /// `import a.b.C;`, or a `package` line.
    fn import(&mut self) -> PResult<Import> {
        let start = self.bump().span;
        let is_static = self.eat_kw(Kw::Static);
        let mut path = vec![self.expect_name("a name to import")?.0];
        while self.eat(P::Dot) {
            if self.at(P::Star) {
                self.bump();
                path.push(Sym::new("*"));
                break;
            }
            path.push(self.expect_name("a name")?.0);
        }
        let span = start.to(self.prev_span());
        self.expect_semi();
        Ok(Import { path, is_static, span })
    }

    fn modifiers(&mut self) -> PResult<Modifiers> {
        let mut m = Modifiers::default();
        loop {
            match self.tok() {
                Tok::Kw(Kw::Public) => m.vis = Visibility::Public,
                Tok::Kw(Kw::Protected) => m.vis = Visibility::Protected,
                Tok::Kw(Kw::Private) => m.vis = Visibility::Private,
                Tok::Kw(Kw::Static) => m.is_static = true,
                Tok::Kw(Kw::Final) => m.is_final = true,
                Tok::Kw(Kw::Abstract) => m.is_abstract = true,
                Tok::Kw(Kw::Native) => m.is_native = true,
                Tok::Kw(Kw::Default) => m.is_default = true,
                Tok::Kw(Kw::Volatile) => m.is_volatile = true,
                Tok::Kw(Kw::Synchronized) => m.is_synchronized = true,
                Tok::Kw(Kw::Transient) => m.is_transient = true,
                Tok::Ident(s) if s.as_str() == "sealed" && self.is_modifier(1) => m.is_sealed = true,
                Tok::Ident(s) if s.as_str() == "non" && self.is_non_sealed() => {
                    self.bump();
                    self.bump();
                }
                Tok::Kw(Kw::Unsafe) if *self.tok_at(1) != Tok::P(P::LBrace) => m.is_unsafe = true,
                Tok::Kw(Kw::Const) => {
                    let d = Diagnostic::error(self.span(), "`const` is not used in Eer")
                        .help("write `final` for a value that never changes");
                    self.report(d);
                    m.is_final = true;
                }
                Tok::P(P::At) => {
                    let start = self.bump().span;
                    let (name, _) = self.expect_name("an annotation name")?;
                    let mut args = Vec::new();
                    if self.eat(P::LParen) {
                        while !self.at(P::RParen) {
                            args.push(self.expr()?);
                            if !self.eat(P::Comma) {
                                break;
                            }
                        }
                        self.expect(P::RParen)?;
                    }
                    m.attrs.push(Attr { name, args, span: start.to(self.prev_span()) });
                    continue;
                }
                _ => return Ok(m),
            }
            self.bump();
        }
    }

    /// Whether a word like `sealed`, which can also be a name, is followed by a declaration.
    fn is_modifier(&self, next: usize) -> bool {
        match self.tok_at(next) {
            Tok::Kw(_) => true,
            Tok::Ident(s) => matches!(s.as_str(), "record" | "sealed"),
            _ => false,
        }
    }

    fn is_non_sealed(&self) -> bool {
        *self.tok_at(1) == Tok::P(P::Minus)
            && matches!(self.tok_at(2), Tok::Ident(s) if s.as_str() == "sealed")
            && self.is_modifier(3)
    }

    /// Parses one declaration. `class` is the name of the class it is in, if any.
    fn member(&mut self, class: Option<(Sym, ClassKind)>) -> PResult<Member> {
        let start = self.pos;
        let mods = self.modifiers()?;
        let is_hardware = mods.is_native || mods.is_unsafe || mods.attr("Export").is_some();
        let member = self.member_after(mods, class);
        if is_hardware {
            self.hardware.push(start..self.pos);
        }
        member
    }

    fn member_after(&mut self, mut mods: Modifiers, class: Option<(Sym, ClassKind)>) -> PResult<Member> {
        if self.at_class_start() {
            return Ok(Member::Class(self.class(mods)?));
        }
        if self.at(P::LBrace) {
            return Ok(Member::Init { is_static: mods.is_static, body: self.block()? });
        }
        self.reject_foreign_syntax()?;
        let type_params = self.type_params()?;

        // A constructor has the name of its class and no return type.
        if let (Tok::Ident(name), Some((class_name, kind))) = (self.tok().clone(), class) {
            let next = self.tok_at(1).clone();
            if name == class_name && next == Tok::P(P::LParen) {
                let name_span = self.bump().span;
                let params = self.params(false)?;
                let throws = self.throws()?;
                let body = Some(self.block()?);
                return Ok(Member::Func(Rc::new(FuncDecl {
                    kind: FuncKind::Constructor,
                    name,
                    name_span,
                    type_params,
                    params,
                    ret: None,
                    throws,
                    body,
                    mods,
                    cases: Vec::new(),
                })));
            }
            // `Point { ... }` in a record checks or adjusts the components.
            if name == class_name && kind == ClassKind::Record && next == Tok::P(P::LBrace) {
                let name_span = self.bump().span;
                let body = Some(self.block()?);
                mods.attrs.push(Attr {
                    name: Sym::new("Compact"),
                    args: Vec::new(),
                    span: name_span,
                });
                return Ok(Member::Func(Rc::new(FuncDecl {
                    kind: FuncKind::Constructor,
                    name,
                    name_span,
                    type_params,
                    params: Vec::new(),
                    ret: None,
                    throws: Vec::new(),
                    body,
                    mods,
                    cases: Vec::new(),
                })));
            }
        }

        let is_memo = self.eat_memo()?;
        let is_var = self.at_auto();
        let mut ty = if is_var {
            self.bump();
            None
        } else {
            Some(self.ty()?)
        };
        if self.at(P::Amp) && matches!(self.tok_at(1), Tok::Ident(_)) {
            let d = match self.tok_at(2) {
                Tok::P(P::LParen) => Diagnostic::error(self.span(), "a function cannot return a reference")
                    .help("objects are never copied; return numbers and structs as values"),
                _ => Diagnostic::error(self.span(), "only local variables and parameters can be references")
                    .help("a field can hold an object, which is never copied"),
            };
            return self.fail(d);
        }
        // `volatile int* p` points at a volatile int, as in C.
        if let (true, Some(t)) = (mods.is_volatile, &mut ty) {
            if make_pointee_volatile(t) {
                mods.is_volatile = false;
            }
        }
        // A method may have this name, too; only `operator()(...)` starts like one. The same goes
        // for fields.
        let is_operator = match (self.tok_at(1), self.tok_at(2), self.tok_at(3)) {
            (Tok::P(P::LParen), a, b) => *a == Tok::P(P::RParen) && *b == Tok::P(P::LParen),
            (Tok::P(p), ..) => !matches!(p, P::Semi | P::Eq | P::Comma),
            _ => false,
        };
        if is_operator && self.at_name("operator") {
            let (name, name_span) = self.operator_name()?;
            return self.func(FuncKind::Operator, mods, type_params, ty, name, name_span);
        }
        if let (Tok::P(P::LParen), Some(t)) = (self.tok(), &ty) {
            let span = t.span;
            let is_call = self.looks_like(|p| {
                p.args()?;
                Ok(p.at(P::Semi))
            });
            let d = if is_call {
                Diagnostic::error(span, "statements go inside a function")
                    .help("a program starts in `void main() { ... }`")
            } else {
                Diagnostic::error(span, "this function has no return type")
                    .help("write its return type first, or `void` if it returns nothing")
            };
            return self.fail(d);
        }
        let (name, name_span) = self.expect_name("a name")?;
        if self.at(P::LParen) {
            if is_memo {
                return self.fail(Diagnostic::error(name_span, "`memo` belongs before a variable with a lambda, not a function"));
            }
            if ty.is_none() {
                let d = Diagnostic::error(name_span, "`var` cannot be a return type")
                    .help("write the type that the function returns, or `void`");
                return self.fail(d);
            }
            return self.func(FuncKind::Normal, mods, type_params, ty, name, name_span);
        }
        if self.at(P::LBrace) && matches!(&ty, Some(TypeExpr { kind: TypeExprKind::Prim(Prim::Void), .. })) {
            let d = Diagnostic::error(name_span, format!("expected `(` after `{name}`"));
            self.fail::<()>(d.help(format!("a function has parentheses, even without parameters: `void {name}() {{ ... }}`"))).ok();
            self.block()?;
            return Ok(Member::Fields(Vec::new()));
        }
        // One or more fields.
        let mut fields = Vec::new();
        let (mut name, mut name_span) = (name, name_span);
        loop {
            let ty = self.dims_after_name(ty.clone())?;
            let init = if self.eat(P::Eq) { Some(self.initializer()?) } else { None };
            let init = self.remembered(is_memo, init, name_span)?;
            fields.push(Rc::new(FieldDecl { name, name_span, ty, init, mods: mods.clone() }));
            if !self.eat(P::Comma) {
                break;
            }
            (name, name_span) = self.expect_name("a name")?;
        }
        self.expect_semi();
        Ok(Member::Fields(fields))
    }

    /// Explains how to write things that people bring from other languages.
    fn reject_foreign_syntax(&mut self) -> PResult<()> {
        let Tok::Ident(word) = self.tok() else {
            if let Tok::Kw(Kw::If | Kw::For | Kw::While | Kw::Return | Kw::Switch | Kw::Try) = self.tok() {
                let d = Diagnostic::error(self.span(), "statements go inside a function")
                    .help("a program starts in `void main() { ... }`");
                return self.fail(d);
            }
            return Ok(());
        };
        let followed_by_name = matches!(self.tok_at(1), Tok::Ident(_));
        let help = match word.as_str() {
            "def" | "func" | "fn" | "function" | "fun" if followed_by_name => {
                "functions start with their return type: `int add(int a, int b) { ... }`"
            }
            "let" | "val" | "auto" if followed_by_name => "write `var x = ...;` or give the type",
            "namespace" | "using" if followed_by_name => "use `import file;` to share code",
            _ => return Ok(()),
        };
        let msg = format!("`{word}` is not used in Eer");
        self.fail(Diagnostic::error(self.span(), msg).help(help))
    }

    fn func(
        &mut self,
        kind: FuncKind,
        mods: Modifiers,
        type_params: Vec<TypeParam>,
        ret: Option<TypeExpr>,
        name: Sym,
        name_span: Span,
    ) -> PResult<Member> {
        self.allows_cases = true;
        let params = self.params(mods.is_native);
        self.allows_cases = false;
        let params = params?;
        let throws = self.throws()?;
        let body = if self.at(P::LBrace) {
            Some(self.block()?)
        } else if self.eat(P::Arrow) {
            // `int twice(int x) -> 2 * x;`
            let value = self.expr()?;
            self.expect_semi();
            let span = value.span;
            let returns_nothing =
                matches!(&ret, Some(TypeExpr { kind: TypeExprKind::Prim(Prim::Void), .. }));
            let kind =
                if returns_nothing { StmtKind::Expr(value) } else { StmtKind::Return(Some(value)) };
            Some(Block { stmts: vec![Stmt { kind, span }], span })
        } else {
            if !self.eat(P::Semi) {
                let msg = format!("expected the body of `{name}`, found {}", self.tok().describe());
                let d = Diagnostic::error(self.span(), msg)
                    .help("a function's body goes in braces: `{ ... }`");
                return self.fail(d);
            }
            None
        };
        Ok(Member::Func(Rc::new(FuncDecl {
            kind,
            name,
            name_span,
            type_params,
            params,
            ret,
            throws,
            body,
            mods,
            cases: Vec::new(),
        })))
    }

    /// `throws A, B` is accepted for Java's sake. Eer does not check it.
    fn throws(&mut self) -> PResult<Vec<TypeExpr>> {
        let mut types = Vec::new();
        if self.eat_kw(Kw::Throws) {
            types.push(self.ty()?);
            while self.eat(P::Comma) {
                types.push(self.ty()?);
            }
        }
        Ok(types)
    }

    fn operator_name(&mut self) -> PResult<(Sym, Span)> {
        let start = self.bump().span;
        let Tok::P(p) = *self.tok() else { unreachable!("checked by the caller") };
        self.bump();
        let mut text = p.text().to_string();
        match p {
            P::LBracket => {
                self.expect(P::RBracket)?;
                text.push(']');
                if self.at(P::Eq) && self.adjacent(0) {
                    self.bump();
                    text.push('=');
                }
            }
            P::LParen => {
                self.expect(P::RParen)?;
                text.push(')');
            }
            P::Gt => {
                while self.at(P::Gt) && self.adjacent(0) {
                    self.bump();
                    text.push('>');
                }
            }
            P::Plus | P::Minus | P::Star | P::Slash | P::Percent | P::Amp | P::Pipe | P::Caret
            | P::Tilde | P::Bang | P::Shl | P::EqEq | P::Lt => {}
            _ => {
                let mut d = Diagnostic::error(
                    start.to(self.prev_span()),
                    format!("`{}` cannot be defined by a class", p.text()),
                );
                d = match p {
                    P::Ne => d.help("define `operator==`; `!=` is its opposite"),
                    P::Le | P::Ge => d.help("define `operator<`; `>`, `<=` and `>=` follow from it"),
                    _ => d,
                };
                return self.fail(d);
            }
        }
        Ok((Sym::new(&format!("operator{text}")), start.to(self.prev_span())))
    }

    fn type_params(&mut self) -> PResult<Vec<TypeParam>> {
        let mut params = Vec::new();
        if !self.eat(P::Lt) {
            return Ok(params);
        }
        loop {
            let (name, span) = self.expect_name("a type parameter")?;
            let mut bounds = Vec::new();
            if self.eat_kw(Kw::Extends) {
                bounds.push(self.ty()?);
                while self.eat(P::Amp) {
                    bounds.push(self.ty()?);
                }
            }
            params.push(TypeParam { name, span, bounds });
            if !self.eat(P::Comma) {
                break;
            }
        }
        self.expect(P::Gt)?;
        Ok(params)
    }

    fn params(&mut self, native: bool) -> PResult<Vec<Param>> {
        self.expect(P::LParen)?;
        let mut params = Vec::new();
        while !self.at(P::RParen) {
            if native && self.at(P::Ellipsis) {
                let span = self.bump().span;
                params.push(Param { name: Sym::new(""), span, ty: None, default: None, variadic: true, is_final: false, by_ref: false });
                break;
            }
            if let Some(value) = self.case_value()? {
                let span = value.span;
                let name = Sym::new("");
                params.push(Param { name, span, ty: None, default: Some(value), variadic: false, is_final: false, by_ref: false });
                if !self.eat(P::Comma) {
                    break;
                }
                continue;
            }
            let mods = self.modifiers()?;
            let (is_volatile, is_final) = (mods.is_volatile, mods.is_final);
            let mut ty = self.ty()?;
            if is_volatile && !make_pointee_volatile(&mut ty) {
                let d = Diagnostic::error(ty.span, "a parameter cannot be `volatile`")
                    .help("a pointer can point at something `volatile`: `volatile int* p`");
                return self.fail(d);
            }
            let by_ref = self.eat(P::Amp);
            let variadic = self.eat(P::Ellipsis);
            if let (true, Tok::P(P::Eq)) = (by_ref, self.tok_at(1)) {
                let d = Diagnostic::error(self.span(), "a reference has no default value")
                    .help("the caller has to say which variable it means");
                return self.fail(d);
            }
            if by_ref && variadic {
                return self.fail(Diagnostic::error(ty.span, "`...` takes values, not references"));
            }
            if !matches!(self.tok(), Tok::Ident(_)) && matches!(self.tok(), Tok::P(P::Comma | P::RParen)) {
                // `f(x)` where a type was expected: most likely the type is missing.
                let d = Diagnostic::error(ty.span, "a parameter needs a type and a name")
                    .help("for example `int count`");
                return self.fail(d);
            }
            let (name, span) = self.expect_name("a parameter name")?;
            let ty = self.dims_after_name(Some(ty))?;
            let default = if self.eat(P::Eq) { Some(self.expr()?) } else { None };
            params.push(Param { name, span, ty, default, variadic, is_final, by_ref });
            if !self.eat(P::Comma) {
                break;
            }
        }
        self.expect(P::RParen)?;
        Ok(params)
    }

    /// The `0` of `int f(0, int x)`.
    fn case_value(&mut self) -> PResult<Option<Expr>> {
        let is_value = |t: &Tok| {
            matches!(t, Tok::Int { .. } | Tok::Float { .. } | Tok::Str(_) | Tok::Char(_) | Tok::Kw(Kw::True | Kw::False | Kw::Null))
        };
        if !is_value(self.tok()) && !(self.at(P::Minus) && is_value(self.tok_at(1))) {
            return Ok(None);
        }
        if !self.allows_cases {
            let d = Diagnostic::error(self.span(), format!("expected a type, found {}", self.tok().describe()));
            return self.fail(d.help("only functions and methods can have cases for certain values, not constructors"));
        }
        self.unary().map(Some)
    }

    /// Puts functions such as `int f(0) { ... }` into the one for all other values, which comes
    /// right after them.
    fn join_cases(&mut self, funcs: &mut Vec<Rc<FuncDecl>>) {
        if !funcs.iter().any(|f| is_case(f)) {
            return;
        }
        let mut cases: Vec<Rc<FuncDecl>> = Vec::new();
        for mut f in std::mem::take(funcs) {
            let belongs = |c: &Rc<FuncDecl>| c.name == f.name && c.params.len() == f.params.len();
            if cases.first().is_some_and(|c| !belongs(c)) {
                self.case_alone(&cases[0]);
                cases.clear();
            }
            if is_case(&f) {
                let covers = |c: &Rc<FuncDecl>| {
                    c.params.iter().zip(&f.params).all(|(a, b)| match (&a.default, &b.default) {
                        (Some(a), Some(b)) if a.span != b.span => self.is_same_text(a.span, b.span),
                        _ => a.ty.is_some(),
                    })
                };
                if let Some(first) = cases.iter().find(|c| covers(c)) {
                    let d = Diagnostic::error(f.name_span, format!("this case of `{}` is never used", f.name));
                    self.report(d.note(first.name_span, "this one comes first, and takes the same values"));
                }
                if f.body.is_none() {
                    self.report(Diagnostic::error(f.name_span, format!("this case of `{}` needs a body", f.name)));
                }
                cases.push(f);
                continue;
            }
            if !cases.is_empty() {
                let cases = std::mem::take(&mut cases);
                self.put_cases_in(&cases, Rc::get_mut(&mut f).expect("nobody else has it yet"));
            }
            funcs.push(f);
        }
        if let Some(c) = cases.first() {
            self.case_alone(c);
        }
    }

    fn case_alone(&mut self, c: &FuncDecl) {
        let d = Diagnostic::error(c.name_span, format!("`{}` has a case for certain values, but none for all others", c.name));
        self.report(d.help(format!("write the function with names for all parameters right after it: `{}(int x) {{ ... }}`", c.name)));
    }

    /// `if (x == 0) { ... } else { ... }`, so that each part has to give a value.
    fn put_cases_in(&mut self, cases: &[Rc<FuncDecl>], f: &mut FuncDecl) {
        let Some(body) = f.body.take() else {
            let d = Diagnostic::error(f.name_span, format!("`{}` has cases for certain values, so it needs a body", f.name));
            self.report(d);
            return;
        };
        let span = body.span;
        let mut rest = body.stmts;
        for c in cases.iter().rev() {
            let mut test: Option<Expr> = None;
            f.cases.push((c.name_span, f.name_span));
            let is_same = match (&c.ret, &f.ret) {
                (Some(a), Some(b)) => self.is_same_text(a.span, b.span),
                _ => true,
            };
            if !is_same || c.mods.is_static != f.mods.is_static || c.mods.vis != f.mods.vis {
                let d = Diagnostic::error(c.name_span, format!("all cases of `{}` have to start in the same way", f.name));
                self.report(d.note(f.name_span, "the one for all other values is here"));
            }
            for (a, b) in c.params.iter().zip(&f.params) {
                let Some(value) = &a.default else {
                    self.check_same_param(a, b);
                    f.cases.push((a.span, b.span));
                    continue;
                };
                let kind = |kind| Expr { kind, span: value.span };
                let name = Box::new(kind(ExprKind::Name(b.name)));
                let is_equal = kind(ExprKind::Binary(BinOp::Eq, name, Box::new(value.clone())));
                test = Some(match test {
                    None => is_equal,
                    Some(before) => kind(ExprKind::And(Box::new(before), Box::new(is_equal))),
                });
            }
            let (Some(test), Some(body)) = (test, &c.body) else { continue };
            let block = |stmts: Vec<Stmt>, span: Span| Stmt { kind: StmtKind::Block(Block { stmts, span }), span };
            let then = Box::new(block(body.stmts.clone(), body.span));
            let other = Some(Box::new(block(rest, span)));
            rest = vec![Stmt { kind: StmtKind::If { cond: test, then, els: other }, span: c.name_span }];
        }
        f.body = Some(Block { stmts: rest, span });
    }

    fn check_same_param(&mut self, a: &Param, b: &Param) {
        let is_same_type = match (&a.ty, &b.ty) {
            (Some(x), Some(y)) => self.is_same_text(x.span, y.span),
            _ => true,
        };
        if is_same_type && a.name == b.name && a.by_ref == b.by_ref && a.variadic == b.variadic {
            return;
        }
        let d = Diagnostic::error(a.span, format!("this parameter has to be written like `{}` in the function below", b.name));
        self.report(d.note(b.span, "it is declared here"));
    }

    /// Whether two parts of the file consist of the same words and signs.
    fn is_same_text(&self, a: Span, b: Span) -> bool {
        let part = |s: Span| self.toks.iter().filter(move |t| t.span.lo >= s.lo && t.span.hi <= s.hi).map(|t| &t.tok);
        part(a).eq(part(b))
    }

    /// C-style brackets after a name: `int a[]` is an array, `int a[16]` is stored in place.
    fn dims_after_name(&mut self, ty: Option<TypeExpr>) -> PResult<Option<TypeExpr>> {
        let Some(ty) = ty else { return Ok(None) };
        let mut dims = Vec::new();
        while self.eat(P::LBracket) {
            dims.push(if self.at(P::RBracket) { None } else { Some(self.expr()?) });
            self.expect(P::RBracket)?;
        }
        // `int a[2][3]` is two rows of three, so the last brackets belong to the innermost type.
        let end = self.prev_span();
        Ok(Some(dims.into_iter().rev().fold(ty, |elem, dim| {
            let span = elem.span.to(end);
            let kind = match dim {
                None => TypeExprKind::Array(Box::new(elem)),
                Some(len) => TypeExprKind::Fixed(Box::new(elem), Box::new(len)),
            };
            TypeExpr { kind, span }
        })))
    }

    fn at_class_start(&self) -> bool {
        match self.tok() {
            Tok::Kw(Kw::Class | Kw::Interface | Kw::Enum | Kw::Struct) => true,
            // `record` is an ordinary name unless it is followed by a declaration.
            Tok::Ident(s) if s.as_str() == "record" => {
                matches!(self.tok_at(1), Tok::Ident(_))
                    && matches!(self.tok_at(2), Tok::P(P::LParen | P::Lt))
            }
            _ => false,
        }
    }

    fn class(&mut self, mods: Modifiers) -> PResult<Rc<ClassDecl>> {
        let kind = match self.bump().tok {
            Tok::Kw(Kw::Interface) => ClassKind::Interface,
            Tok::Kw(Kw::Enum) => ClassKind::Enum,
            Tok::Kw(Kw::Struct) => ClassKind::Struct,
            Tok::Kw(Kw::Class) => ClassKind::Class,
            _ => ClassKind::Record,
        };
        let (name, name_span) = self.expect_name(&format!("the name of the {}", kind.text()))?;
        let type_params = self.type_params()?;
        let components = if kind == ClassKind::Record { self.params(false)? } else { Vec::new() };
        let mut parent = None;
        let mut interfaces = Vec::new();
        let mut permits = Vec::new();
        loop {
            if self.eat_kw(Kw::Extends) {
                if kind == ClassKind::Interface {
                    interfaces.push(self.ty()?);
                    while self.eat(P::Comma) {
                        interfaces.push(self.ty()?);
                    }
                } else {
                    parent = Some(self.ty()?);
                    if self.at(P::Comma) {
                        let d = Diagnostic::error(self.span(), "a class can extend only one class")
                            .help("use `implements` for interfaces");
                        return self.fail(d);
                    }
                }
            } else if self.eat_kw(Kw::Implements) {
                interfaces.push(self.ty()?);
                while self.eat(P::Comma) {
                    interfaces.push(self.ty()?);
                }
            } else if self.at_name("permits") {
                self.bump();
                permits.push(self.ty()?);
                while self.eat(P::Comma) {
                    permits.push(self.ty()?);
                }
            } else if self.eat(P::Colon) {
                let d = Diagnostic::error(self.prev_span(), "expected `extends` or `implements`")
                    .help("for example `class Dog extends Animal`");
                return self.fail(d);
            } else {
                break;
            }
        }
        let mut decl = ClassDecl {
            kind,
            name,
            name_span,
            type_params,
            parent,
            interfaces,
            permits,
            fields: Vec::new(),
            methods: Vec::new(),
            inits: Vec::new(),
            nested: Vec::new(),
            constants: Vec::new(),
            components,
            mods,
            names: Vec::new(),
        };
        let start = self.pos;
        self.class_body(&mut decl)?;
        if kind == ClassKind::Struct {
            self.hardware.push(start..self.pos);
        }
        // C and C++ end a class with `};`.
        self.eat(P::Semi);
        Ok(Rc::new(decl))
    }

    fn class_body(&mut self, decl: &mut ClassDecl) -> PResult<()> {
        let start = self.pos;
        let result = self.class_members(decl);
        let mut seen = HashSet::new();
        for t in &self.toks[start..self.pos] {
            if let Tok::Ident(name) = t.tok {
                if seen.insert(name) {
                    decl.names.push(name);
                }
            }
        }
        result
    }

    fn class_members(&mut self, decl: &mut ClassDecl) -> PResult<()> {
        self.all_members(decl)?;
        self.join_cases(&mut decl.methods);
        Ok(())
    }

    fn all_members(&mut self, decl: &mut ClassDecl) -> PResult<()> {
        let open = self.expect(P::LBrace)?;
        if decl.kind == ClassKind::Enum {
            self.enum_constants(decl)?;
        }
        loop {
            if self.eat(P::RBrace) {
                return Ok(());
            }
            if *self.tok() == Tok::Eof {
                return self.fail(Diagnostic::error(open, "this `{` is never closed"));
            }
            if self.eat(P::Semi) {
                continue;
            }
            // C++ writes access levels as labels.
            if matches!(self.tok(), Tok::Kw(Kw::Public | Kw::Private | Kw::Protected))
                && *self.tok_at(1) == Tok::P(P::Colon)
            {
                let word = self.tok().describe();
                let d = Diagnostic::error(self.span(), format!("{word} goes on each member"))
                    .help("for example `private int count;`");
                self.report(d);
                self.bump();
                self.bump();
                continue;
            }
            let start = self.pos;
            match self.member(Some((decl.name, decl.kind))) {
                Ok(Member::Func(f)) => decl.methods.push(f),
                Ok(Member::Fields(fields)) => {
                    for f in fields {
                        decl.inits.push(Init::Field(f.clone()));
                        decl.fields.push(f);
                    }
                }
                Ok(Member::Class(c)) => decl.nested.push(c),
                Ok(Member::Init { is_static, body }) => {
                    decl.inits.push(Init::Block { is_static, body })
                }
                Err(Reported) => self.recover(start),
            }
        }
    }

    fn enum_constants(&mut self, decl: &mut ClassDecl) -> PResult<()> {
        while !self.at(P::Semi) && !self.at(P::RBrace) {
            let (name, span) = self.expect_name("a constant")?;
            let args = if self.at(P::LParen) { self.args()? } else { Vec::new() };
            let body = if self.at(P::LBrace) { Some(self.anonymous_body(decl.name, span)?) } else { None };
            decl.constants.push(EnumConstant { name, span, args, body });
            if !self.eat(P::Comma) {
                break;
            }
        }
        if !self.at(P::RBrace) {
            self.expect(P::Semi)?;
        }
        Ok(())
    }

    /// The `{ ... }` after `new Type(...)` or an enum constant.
    fn anonymous_body(&mut self, name: Sym, name_span: Span) -> PResult<Rc<ClassDecl>> {
        let mut decl = ClassDecl::empty(name, name_span);
        self.class_body(&mut decl)?;
        Ok(Rc::new(decl))
    }

    // ----- types -----

    fn prim(&self) -> Option<Prim> {
        prim_of(self.tok())
    }

    fn ty(&mut self) -> PResult<TypeExpr> {
        let base = self.base_type(false)?;
        self.type_suffix(base)
    }

    /// A type without any `[]` or `*` after it.
    fn base_type(&mut self, allow_diamond: bool) -> PResult<TypeExpr> {
        let start = self.span();
        if self.eat_kw(Kw::Volatile) {
            let mut ty = self.ty()?;
            if !make_pointee_volatile(&mut ty) {
                let d = Diagnostic::error(start, "`volatile` here needs a pointer type")
                    .help("for example `volatile int*`");
                return self.fail(d);
            }
            ty.span = start.to(ty.span);
            return Ok(ty);
        }
        if self.at(P::LParen) {
            // `(int, int) -> int`, or a type in parentheses.
            self.bump();
            let mut params = Vec::new();
            let mut has_names = false;
            while !self.at(P::RParen) {
                params.push(self.ty()?);
                // Names are allowed, as documentation: `(double actual, double guess) -> double`.
                if matches!(self.tok(), Tok::Ident(_)) {
                    self.bump();
                    has_names = true;
                }
                if !self.eat(P::Comma) {
                    break;
                }
            }
            self.expect(P::RParen)?;
            // `(a * b)` is no type.
            if !self.at(P::Arrow) && params.len() == 1 && !has_names {
                let mut ty = params.pop().unwrap();
                ty.span = start.to(self.prev_span());
                return Ok(ty);
            }
            self.expect(P::Arrow)?;
            let ret = self.ty()?;
            let span = start.to(ret.span);
            return Ok(TypeExpr { kind: TypeExprKind::Fn(params, Box::new(ret)), span });
        }
        if let Some(p) = self.prim() {
            self.bump();
            return Ok(TypeExpr { kind: TypeExprKind::Prim(p), span: start });
        }
        if !matches!(self.tok(), Tok::Ident(_)) {
            let msg = format!("expected a type, found {}", self.tok().describe());
            return self.fail(Diagnostic::error(start, msg));
        }
        let mut path = vec![self.expect_name("a type")?.0];
        let mut args = Vec::new();
        loop {
            if self.at(P::Lt) {
                self.bump();
                if allow_diamond && self.eat(P::Gt) {
                    let span = start.to(self.prev_span());
                    return Ok(TypeExpr { kind: TypeExprKind::Diamond { path }, span });
                }
                args = self.type_args()?;
                break;
            }
            if self.at(P::Dot) && matches!(self.tok_at(1), Tok::Ident(_)) {
                self.bump();
                path.push(self.expect_name("a type")?.0);
                continue;
            }
            break;
        }
        let has_args = !args.is_empty();
        let span = start.to(self.prev_span());
        let mut ty = TypeExpr { kind: TypeExprKind::Named { path, args }, span };
        while has_args && self.at(P::Dot) && matches!(self.tok_at(1), Tok::Ident(_)) {
            self.bump();
            let (name, name_span) = self.expect_name("a type")?;
            let mut args = Vec::new();
            if self.eat(P::Lt) {
                args = self.type_args()?;
            }
            let span = start.to(self.prev_span());
            ty = TypeExpr { kind: TypeExprKind::Inner { outer: Box::new(ty), name, name_span, args }, span };
        }
        Ok(ty)
    }

    /// The rest of `<int, String>` after the `<`.
    fn type_args(&mut self) -> PResult<Vec<TypeExpr>> {
        // `x instanceof List<int?>` is clear.
        let outside = std::mem::replace(&mut self.in_test, false);
        let args = self.type_arg_list();
        self.in_test = outside;
        args
    }

    fn type_arg_list(&mut self) -> PResult<Vec<TypeExpr>> {
        let mut args = vec![self.type_arg()?];
        while self.eat(P::Comma) {
            args.push(self.type_arg()?);
        }
        self.expect(P::Gt)?;
        Ok(args)
    }

    fn type_arg(&mut self) -> PResult<TypeExpr> {
        let start = self.span();
        if !self.eat(P::Question) {
            return self.ty();
        }
        let is_super = self.eat_kw(Kw::Super);
        let bound = if is_super || self.eat_kw(Kw::Extends) { Some(Box::new(self.ty()?)) } else { None };
        let span = start.to(self.prev_span());
        Ok(TypeExpr { kind: TypeExprKind::Wildcard(bound, is_super), span })
    }

    fn type_suffix(&mut self, mut ty: TypeExpr) -> PResult<TypeExpr> {
        loop {
            if self.at(P::LBracket) && *self.tok_at(1) == Tok::P(P::RBracket) {
                self.bump();
                let end = self.bump().span;
                let span = ty.span.to(end);
                ty = TypeExpr { kind: TypeExprKind::Array(Box::new(ty)), span };
            } else if self.at(P::Star) {
                let end = self.bump().span;
                let span = ty.span.to(end);
                ty = TypeExpr { kind: TypeExprKind::Ptr(Box::new(ty), false), span };
            } else if self.at(P::Question) && self.may_be_optional() {
                // `int?`: a value or `null`.
                ty = optional(ty, self.bump().span);
            } else {
                return Ok(ty);
            }
        }
    }

    /// Whether the `?` here belongs to the type before it, and does not ask, as in `x instanceof Dog ? 1 : 2`.
    fn may_be_optional(&self) -> bool {
        let next = match self.tok_at(1) {
            Tok::Ident(_) => true,
            Tok::P(p) => matches!(p, P::Gt | P::Comma | P::RParen | P::LBracket | P::Star | P::Arrow | P::Ellipsis),
            _ => false,
        };
        next && !self.in_test
    }

    // ----- statements -----

    fn block(&mut self) -> PResult<Block> {
        let open = self.expect(P::LBrace)?;
        let mut stmts = Vec::new();
        loop {
            if self.at(P::RBrace) {
                let end = self.bump().span;
                return Ok(Block { stmts, span: open.to(end) });
            }
            if *self.tok() == Tok::Eof {
                return self.fail(Diagnostic::error(open, "this `{` is never closed"));
            }
            let start = self.pos;
            match self.stmt() {
                Ok(s) => stmts.push(s),
                Err(Reported) => {
                    // What is asked about counts even if the rest of the statement makes no sense.
                    if let Some(marked) = self.marked_since(start) {
                        stmts.push(marked);
                    } else if self.quiet > 0 {
                        return Err(Reported);
                    }
                    self.recover(start);
                }
            }
        }
    }

    /// The unfinished name that an editor asks about, if it is in the statement that began here.
    fn marked_since(&mut self, start: usize) -> Option<Stmt> {
        let e = self.marked.take().filter(|e| e.span.lo >= self.toks[start].span.lo)?;
        Some(Stmt { span: e.span, kind: StmtKind::Expr(e) })
    }

    fn stmt(&mut self) -> PResult<Stmt> {
        let start = self.span();
        let kind = self.stmt_kind()?;
        Ok(Stmt { kind, span: start.to(self.prev_span()) })
    }

    /// `repeat (n) { ... }` or `repeat (n) step();`. Without anything behind it, it calls a function with that name.
    fn at_repeat(&self) -> bool {
        if *self.tok_at(1) != Tok::P(P::LParen) {
            return false;
        }
        let (mut depth, mut n) = (1, 2);
        while depth > 0 {
            match self.tok_at(n) {
                Tok::P(P::LParen | P::LBracket | P::LBrace) => depth += 1,
                Tok::P(P::RParen | P::RBracket | P::RBrace) => depth -= 1,
                Tok::Eof => return false,
                _ => {}
            }
            n += 1;
        }
        match self.tok_at(n) {
            Tok::Ident(_) | Tok::P(P::LBrace | P::PlusPlus | P::MinusMinus) => true,
            Tok::Kw(k) => !matches!(k, Kw::Instanceof),
            _ => false,
        }
    }

    fn condition(&mut self, word: &str) -> PResult<Expr> {
        if !self.at(P::LParen) {
            let d = Diagnostic::error(self.span(), format!("expected `(` after `{word}`"))
                .help(format!("the condition goes in parentheses: `{word} (x > 0)`"));
            return self.fail(d);
        }
        self.bump();
        let cond = self.expr()?;
        self.expect(P::RParen)?;
        Ok(cond)
    }

    /// The condition of `if` and `while`, which can also be `(auto user = find(name))`, or several
    /// with `&&` between them, of which some are like that.
    fn condition_or_found(&mut self, word: &str) -> PResult<Expr> {
        let has_found = self.at(P::LParen)
            && self.may_be_found()
            && self.looks_like(|p| {
                p.bump();
                while !p.at_found() {
                    p.part_of_condition()?;
                    if !p.eat(P::AndAnd) {
                        return Ok(false);
                    }
                }
                Ok(true)
            });
        if !has_found {
            return self.condition(word);
        }
        self.bump();
        let mut all: Option<Expr> = None;
        loop {
            let next = if self.at_found() { self.found()? } else { self.part_of_condition()? };
            all = Some(match all {
                Some(first) => {
                    let span = first.span.to(next.span);
                    self.make(ExprKind::And(Box::new(first), Box::new(next)), span)
                }
                None => next,
            });
            if !self.eat(P::AndAnd) {
                break;
            }
        }
        self.expect(P::RParen)?;
        Ok(all.unwrap())
    }

    /// Whether there is a `=` between these parentheses, and not only inside of others.
    fn may_be_found(&self) -> bool {
        let mut depth = 0;
        for tok in (0..).map(|i| self.tok_at(i)) {
            match tok {
                Tok::P(P::LParen | P::LBrace | P::LBracket) => depth += 1,
                Tok::P(P::RParen | P::RBrace | P::RBracket) => depth -= 1,
                Tok::P(P::Eq) if depth == 1 => return true,
                Tok::Eof => return false,
                _ => {}
            }
            if depth == 0 {
                return false;
            }
        }
        false
    }

    /// Up to the next `&&` or the end.
    fn part_of_condition(&mut self) -> PResult<Expr> {
        let is_short = self.looks_like(|p| {
            p.binary(AND_BINDS + 1)?;
            Ok(p.at(P::AndAnd) || p.at(P::RParen))
        });
        if is_short { self.binary(AND_BINDS + 1) } else { self.expr() }
    }

    fn at_found(&mut self) -> bool {
        self.looks_like(|p| {
                p.eat_kw(Kw::Final);
                if p.at_auto() {
                    p.bump();
                } else {
                    p.ty()?;
                }
                Ok(matches!(p.tok(), Tok::Ident(_)) && *p.tok_at(1) == Tok::P(P::Eq))
            })
    }
    fn found(&mut self) -> PResult<Expr> {
        let start = self.span();
        let is_final = self.eat_kw(Kw::Final);
        let ty = if self.at_auto() {
            self.bump();
            None
        } else {
            Some(self.ty()?)
        };
        let (name, name_span) = self.expect_name("a variable name")?;
        self.expect(P::Eq)?;
        let value = Box::new(self.part_of_condition()?);
        Ok(self.make(ExprKind::Found { ty, name, name_span, is_final, value }, start))
    }

    fn stmt_kind(&mut self) -> PResult<StmtKind> {
        match self.tok().clone() {
            Tok::P(P::Semi) => {
                self.bump();
                return Ok(StmtKind::Empty);
            }
            Tok::P(P::LBrace) => return Ok(StmtKind::Block(self.block()?)),
            Tok::Kw(k) => {
                if let Some(s) = self.keyword_stmt(k)? {
                    return Ok(s);
                }
            }
            Tok::Ident(name) => {
                if *self.tok_at(1) == Tok::P(P::Colon) {
                    self.bump();
                    self.bump();
                    return Ok(StmtKind::Labeled(name, Box::new(self.stmt()?)));
                }
                match name.as_str() {
                    "yield"
                        if !matches!(
                            self.tok_at(1),
                            Tok::P(P::Eq | P::Dot | P::LBracket | P::PlusPlus | P::MinusMinus | P::Semi)
                        ) =>
                    {
                        self.bump();
                        let value = self.expr()?;
                        self.expect_semi();
                        return Ok(StmtKind::Yield(value));
                    }
                    "repeat" if self.at_repeat() => {
                        self.bump();
                        self.bump();
                        if self.at(P::RParen) || prim_of(self.tok()).is_some() && matches!(self.tok_at(1), Tok::Ident(_)) {
                            let d = Diagnostic::error(self.span(), "expected how many times to repeat this");
                            return self.fail(d.help("write `repeat (3)`, or `for (int i < 3)` to count with a variable"));
                        }
                        let count = self.expr()?;
                        self.expect(P::RParen)?;
                        return Ok(StmtKind::Repeat { count, body: Box::new(self.stmt()?) });
                    }
                    "asm" if *self.tok_at(1) == Tok::P(P::LParen) => return self.asm(),
                    "record" if self.at_class_start() => {
                        return Ok(StmtKind::Class(self.class(Modifiers::default())?));
                    }
                    "sealed" if self.is_modifier(1) => {
                        let mods = self.modifiers()?;
                        return Ok(StmtKind::Class(self.class(mods)?));
                    }
                    "non" if self.is_non_sealed() => {
                        let mods = self.modifiers()?;
                        return Ok(StmtKind::Class(self.class(mods)?));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        if self.at_local_function() {
            return self.local_function();
        }
        // `each dogs.bark();`
        if !self.at_each() && self.at_local_var() {
            let decl = self.local_var()?;
            self.expect_semi();
            return Ok(StmtKind::Var(decl));
        }
        let e = self.expr()?;
        // `user?.save();`
        let mut last = &e;
        while let ExprKind::IfPresent(_, rest) | ExprKind::Each { body: rest, .. } = &last.kind {
            last = rest;
        }
        if !matches!(
            last.kind,
            ExprKind::Assign { .. } | ExprKind::OrAssign(..) | ExprKind::Become(..) | ExprKind::IncDec { .. } | ExprKind::Call { .. } | ExprKind::New { .. }
        ) {
            let mut d = Diagnostic::error(e.span, "this value is not used");
            match &e.kind {
                // `greet "Ann";`
                ExprKind::Name(name) if matches!(self.tok(), Tok::Str(_) | Tok::Int { .. }) => {
                    let d = Diagnostic::error(self.span(), format!("expected `(` after `{name}`"));
                    return self.fail(d.help(format!("what goes to a function stands in parentheses: `{name}(...)`")));
                }
                ExprKind::Binary(BinOp::Eq, ..) => d = d.help("`==` compares; use `=` to assign"),
                ExprKind::Binary(BinOp::Shl | BinOp::Shr, left, _) => match first_shifted(left) {
                    Some("cout" | "cerr") => d = d.help("to print, write `print(a, b);`"),
                    Some("cin") => d = d.help("to read numbers and words, write `input(a, b);`"),
                    _ => {}
                },
                ExprKind::Lambda(l) if matches!(&l.params[..], [p] if p.ty.is_none()) => {
                    let name = l.params[0].name;
                    d = d.help(format!("this is a lambda; what a pointer points at is `{name}.field`"));
                }
                _ => {}
            }
            self.report(d);
        }
        self.expect_semi();
        Ok(StmtKind::Expr(e))
    }

    fn keyword_stmt(&mut self, k: Kw) -> PResult<Option<StmtKind>> {
        let start = self.span();
        Ok(Some(match k {
            Kw::If => {
                self.bump();
                let cond = self.condition_or_found("if")?;
                if self.at(P::Semi) && !self.is_java {
                    let d = Diagnostic::error(self.span(), "this `;` ends the `if`, so it does nothing");
                    return self.fail(d.help("leave out the `;`: `if (x > 0) print(x);`"));
                }
                if matches!((self.tok(), self.tok_at(1)), (Tok::Ident(n), Tok::Ident(_)) if n.as_str() == "then") {
                    let d = Diagnostic::error(self.span(), "`then` is not used in Eer");
                    return self.fail(d.help("write `if (x > 0) print(x);`"));
                }
                let then = Box::new(self.stmt()?);
                let is_elif = |n: Sym| matches!(n.as_str(), "elif" | "elsif" | "elseif");
                if matches!((self.tok(), self.tok_at(1)), (Tok::Ident(n), Tok::P(P::LParen)) if is_elif(*n)) && !self.is_java {
                    let d = Diagnostic::error(self.span(), format!("{} is not used in Eer", self.tok().describe()));
                    return self.fail(d.help("write `else if (...)`"));
                }
                let els = if self.eat_kw(Kw::Else) { Some(Box::new(self.stmt()?)) } else { None };
                StmtKind::If { cond, then, els }
            }
            Kw::Else => {
                return self.fail(Diagnostic::error(start, "this `else` has no `if`"));
            }
            Kw::While => {
                self.bump();
                let cond = self.condition_or_found("while")?;
                self.reject_empty_loop()?;
                StmtKind::While { cond, body: Box::new(self.stmt()?) }
            }
            Kw::Do => {
                self.bump();
                let body = Box::new(self.stmt()?);
                if !self.eat_kw(Kw::While) {
                    let d = Diagnostic::error(self.span(), "expected `while` after the body of `do`");
                    return self.fail(d);
                }
                let cond = self.condition("while")?;
                self.expect_semi();
                StmtKind::DoWhile { body, cond }
            }
            Kw::For => {
                self.bump();
                self.for_stmt()?
            }
            Kw::Switch => {
                self.bump();
                StmtKind::Switch(Rc::new(self.switch(start)?))
            }
            Kw::Return => {
                self.bump();
                let value = if self.at(P::Semi) || self.at(P::RBrace) { None } else { Some(self.expr()?) };
                self.expect_semi();
                StmtKind::Return(value)
            }
            Kw::Break | Kw::Continue => {
                self.bump();
                let label = match *self.tok() {
                    Tok::Ident(s) => Some((s, self.bump().span)),
                    _ => None,
                };
                self.expect_semi();
                if k == Kw::Break {
                    StmtKind::Break(label)
                } else {
                    StmtKind::Continue(label)
                }
            }
            Kw::Throw => {
                self.bump();
                let value = self.expr()?;
                self.expect_semi();
                StmtKind::Throw(value)
            }
            Kw::Try => {
                self.bump();
                self.try_stmt()?
            }
            Kw::Unsafe => {
                self.bump();
                let start = self.pos;
                let block = self.block()?;
                self.hardware.push(start..self.pos);
                StmtKind::Unsafe(block)
            }
            Kw::Synchronized => {
                self.bump();
                let lock = self.condition("synchronized")?;
                StmtKind::Synchronized(lock, self.block()?)
            }
            Kw::Assert => {
                self.bump();
                let cond = self.expr()?;
                let message =
                    if self.eat(P::Colon) || self.eat(P::Comma) { Some(self.expr()?) } else { None };
                self.expect_semi();
                StmtKind::Assert { cond, message }
            }
            Kw::Case | Kw::Default => {
                let msg = format!("this `{}` is not in a `switch`", k.text());
                return self.fail(Diagnostic::error(start, msg));
            }
            Kw::Class | Kw::Interface | Kw::Enum | Kw::Struct | Kw::Abstract | Kw::Static => {
                let mods = self.modifiers()?;
                if !self.at_class_start() {
                    let d = Diagnostic::error(start, "a local variable cannot be `static` or `abstract`");
                    return self.fail(d);
                }
                StmtKind::Class(self.class(mods)?)
            }
            Kw::Final if matches!(self.tok_at(1), Tok::Kw(Kw::Class)) => {
                let mods = self.modifiers()?;
                StmtKind::Class(self.class(mods)?)
            }
            Kw::Const => {
                let d = Diagnostic::error(start, "`const` is not used in Eer")
                    .help("write `final` for a value that never changes");
                return self.fail(d);
            }
            Kw::Goto => return self.fail(Diagnostic::error(start, "Eer has no `goto`")),
            Kw::Private | Kw::Public | Kw::Protected => {
                let d = Diagnostic::error(start, format!("a local variable cannot be `{}`", k.text()));
                return self.fail(d);
            }
            _ => return Ok(None),
        }))
    }

    /// Is this `Type name`, `var name` or `final ...`?
    fn at_local_var(&mut self) -> bool {
        if self.at_kw(Kw::Final) || self.at(P::At) {
            return true;
        }
        if let Some(p) = self.prim() {
            // `int` can only start a declaration, or something like `int[]::new`.
            let next = self.tok_at(1);
            let is_type = p != Prim::Void || *next == Tok::P(P::Star);
            return is_type && !matches!(next, Tok::P(P::ColonColon | P::Dot | P::LParen));
        }
        if self.at_auto() {
            return true;
        }
        self.at_memo()
            || self.looks_like(|p| {
                p.ty()?;
                Ok(matches!(p.tok(), Tok::Ident(_)) || p.at_reference())
            })
    }

    /// `memo (int, int) -> long ways = ...;`: a function that remembers its results.
    fn at_memo(&mut self) -> bool {
        self.at_name("memo")
            && self.looks_like(|p| {
                p.bump();
                p.ty()?;
                Ok(matches!(p.tok(), Tok::Ident(_)))
            })
    }

    /// The type and the names after `memo`.
    fn eat_memo(&mut self) -> PResult<bool> {
        if !self.at_memo() {
            return Ok(false);
        }
        self.bump();
        if !self.at(P::LParen) {
            let d = Diagnostic::error(self.span(), "`memo` belongs before the type of a lambda");
            return self.fail(d.help("for example `memo (int) -> long fib = n -> n < 2 ? n : fib(n - 1) + fib(n - 2);`"));
        }
        Ok(true)
    }

    /// The value of a variable that starts with `memo`.
    fn remembered(&mut self, is_memo: bool, init: Option<Expr>, name: Span) -> PResult<Option<Expr>> {
        if !is_memo {
            return Ok(init);
        }
        let Some(init) = init else {
            return self.fail(Diagnostic::error(name, "a variable with `memo` needs its lambda right away"));
        };
        let span = init.span;
        let callee = Box::new(Expr { kind: ExprKind::Name(Sym::new("$memo")), span });
        let args = vec![Arg { name: None, value: init }];
        Ok(Some(self.make(ExprKind::Call { callee, type_args: Vec::new(), args }, span)))
    }

    /// `int square(int x) {`
    fn at_local_function(&mut self) -> bool {
        (self.prim().is_some() || matches!(self.tok(), Tok::Ident(_)))
            && self.looks_like(|p| {
                p.ty()?;
                p.expect_name("a function name")?;
                if !p.at(P::LParen) {
                    return Ok(false);
                }
                p.params(false)?;
                Ok(p.at(P::LBrace))
            })
    }

    /// A function inside a function is a variable that holds a lambda:
    /// `(int) -> int square = (int x) -> { ... };`
    fn local_function(&mut self) -> PResult<StmtKind> {
        let ret = self.ty()?;
        let (name, span) = self.expect_name("a function name")?;
        let params = self.params(false)?;
        for p in &params {
            if p.by_ref || p.variadic || p.default.is_some() {
                let what = if p.by_ref { "`&`" } else if p.variadic { "`...`" } else { "default values" };
                let d = Diagnostic::error(p.span, format!("a function inside a function has no {what}"))
                    .help("move it out of the function, or let it use the variables around it");
                return self.fail(d);
            }
        }
        let start = self.span();
        let body = LambdaBody::Block(self.block()?);
        let types = params.iter().filter_map(|p| p.ty.clone()).collect();
        let ty = TypeExpr { kind: TypeExprKind::Fn(types, Box::new(ret)), span };
        let whole = start.to(self.prev_span());
        let init = self.make(ExprKind::Lambda(Rc::new(Lambda { params, body })), whole);
        let var = Declarator { name, span, ty: Some(ty), init: Some(init), by_ref: false };
        Ok(StmtKind::Var(VarDecl { is_final: true, vars: vec![var] }))
    }

    /// `var x`, or the same as `auto x` and `auto& x`.
    fn at_auto(&self) -> bool {
        let is_word = self.at_name("var") || self.at_name("auto");
        is_word
            && match self.tok_at(1) {
                Tok::Ident(_) => true,
                Tok::P(P::Amp) => {
                    matches!(self.tok_at(2), Tok::Ident(_)) && matches!(self.tok_at(3), Tok::P(P::Eq | P::Colon | P::Semi))
                }
                _ => false,
            }
    }

    /// The `& x =` of `int& x = values[i];`. Nobody writes `a & b = c;` or `a & b;`.
    fn at_reference(&self) -> bool {
        self.at(P::Amp)
            && matches!(self.tok_at(1), Tok::Ident(_))
            && matches!(self.tok_at(2), Tok::P(P::Eq | P::Semi))
    }

    fn local_var(&mut self) -> PResult<VarDecl> {
        let mods = self.modifiers()?;
        let is_memo = self.eat_memo()?;
        let ty = if self.at_auto() {
            self.bump();
            None
        } else {
            let start = self.span();
            let mut ty = self.ty()?;
            if mods.is_volatile && !make_pointee_volatile(&mut ty) {
                let d = Diagnostic::error(start, "a local variable cannot be `volatile`")
                    .help("use a pointer: `volatile int* p`");
                return self.fail(d);
            }
            Some(ty)
        };
        let mut vars = Vec::new();
        loop {
            // As in C++, the `&` belongs to one name: `int& a = x, b = 1;`.
            let by_ref = self.eat(P::Amp);
            let (name, span) = self.expect_name("a variable name")?;
            let ty = self.dims_after_name(ty.clone())?;
            let init = if self.eat(P::Eq) { Some(self.initializer()?) } else { None };
            let init = self.remembered(is_memo, init, span)?;
            vars.push(Declarator { name, span, ty, init, by_ref });
            if !self.eat(P::Comma) {
                break;
            }
        }
        if let (Tok::P(P::LParen), Some(_)) = (self.tok(), &ty) {
            // `Point p(1, 2);` from C++, or a function inside a function.
            let name = vars[0].name;
            let d = Diagnostic::error(self.span(), "expected `=` or `;` after the variable name")
                .help(format!("to create an object: `var {name} = new Type(...);`"))
                .help(format!("to define a function: `int {name}(int x) {{ ... }}`"));
            return self.fail(d);
        }
        Ok(VarDecl { is_final: mods.is_final, vars })
    }

    /// The value after `=` in a declaration, where `{1, 2, 3}` makes an array.
    fn initializer(&mut self) -> PResult<Expr> {
        if !self.at(P::LBrace) {
            return self.expr();
        }
        let (items, span) = self.array_items()?;
        Ok(self.make(ExprKind::ArrayInit(items), span))
    }

    fn array_items(&mut self) -> PResult<(Vec<Expr>, Span)> {
        let start = self.expect(P::LBrace)?;
        let mut items = Vec::new();
        while !self.at(P::RBrace) {
            items.push(self.initializer()?);
            if self.at(P::Colon) {
                let d = Diagnostic::error(self.span(), "expected `}`, found `:`");
                self.fail::<()>(d.help("a map with values stands in `[ ]`: `[\"a\": 1, \"b\": 2]`")).ok();
                while !matches!(self.tok(), Tok::P(P::RBrace | P::Semi) | Tok::Eof) {
                    self.bump();
                }
                let end = self.span();
                self.eat(P::RBrace);
                return Ok((items, start.to(end)));
            }
            if !self.eat(P::Comma) {
                break;
            }
        }
        let end = self.expect(P::RBrace)?;
        Ok((items, start.to(end)))
    }

    /// The type of a variable of a loop over values, `None` for `var`.
    fn each_type(&mut self) -> PResult<Option<TypeExpr>> {
        if self.at_auto() {
            self.bump();
            return Ok(None);
        }
        Ok(Some(self.ty()?))
    }

    fn for_stmt(&mut self) -> PResult<StmtKind> {
        if !self.at(P::LParen) {
            let d = Diagnostic::error(self.span(), "expected `(` after `for`")
                .help("write `for (int i < n)` or `for (int x : list)`");
            return self.fail(d);
        }
        self.bump();
        let is_each = self.looks_like(|p| {
            p.modifiers()?;
            if !p.at_auto() {
                p.ty()?;
            } else {
                p.bump();
            }
            p.eat(P::Amp);
            p.expect_name("")?;
            if p.eat(P::Comma) {
                if *p.tok_at(1) != Tok::P(P::Colon) {
                    if p.at_auto() { drop(p.bump()) } else { drop(p.ty()?) }
                    p.eat(P::Amp);
                }
                p.expect_name("")?;
            }
            Ok(p.at(P::Colon))
        });
        if is_each {
            let is_final = self.modifiers()?.is_final;
            let mut ty = self.each_type()?;
            let amp = self.span();
            let mut by_ref = self.eat(P::Amp);
            let (mut name, mut name_span) = self.expect_name("a variable name")?;
            let mut first = None;
            if self.eat(P::Comma) {
                if by_ref {
                    let d = Diagnostic::error(amp, "the key or position cannot be changed")
                        .help("only the second variable can have a `&`");
                    return self.fail(d);
                }
                // `for (var key, value : map)`: one type for both.
                let second = if *self.tok_at(1) == Tok::P(P::Colon) { ty.clone() } else { self.each_type()? };
                first = Some((std::mem::replace(&mut ty, second), name, name_span));
                by_ref = self.eat(P::Amp);
                (name, name_span) = self.expect_name("a variable name")?;
            }
            self.expect(P::Colon)?;
            let iter = self.expr()?;
            self.expect(P::RParen)?;
            self.reject_empty_loop()?;
            let body = self.stmt_or_marked()?;
            return Ok(StmtKind::ForEach(Box::new(ForEach { first, ty, by_ref, name, name_span, is_final, iter, body })));
        }
        if matches!(self.tok(), Tok::Ident(_)) && matches!(self.tok_at(1), Tok::Ident(n) if n.as_str() == "in") {
            let name = self.bump();
            let d = Diagnostic::error(self.span(), "expected `:`, found `in`");
            let Tok::Ident(name) = name.tok else { unreachable!() };
            return self.fail(d.help(format!("write `for (int {name} : list)`, or `for (int {name} < 10)` to count")));
        }
        if self.at_count() {
            let start = self.pos;
            return self.count_loop().or_else(|Reported| {
                // The unfinished name can still be one of the variables.
                let body = Box::new(self.marked_since(start).ok_or(Reported)?);
                self.recover(start);
                Ok(StmtKind::For { init: Vec::new(), cond: None, step: Vec::new(), body })
            });
        }
        let mut init = Vec::new();
        if !self.at(P::Semi) {
            let start = self.span();
            if self.at_local_var() {
                let decl = self.local_var()?;
                init.push(Stmt { kind: StmtKind::Var(decl), span: start.to(self.prev_span()) });
            } else {
                loop {
                    let e = self.expr()?;
                    init.push(Stmt { span: e.span, kind: StmtKind::Expr(e) });
                    if !self.eat(P::Comma) {
                        break;
                    }
                }
            }
        }
        if let Some(word) = ["in", "of"].into_iter().find(|w| matches!(self.tok(), Tok::Ident(s) if s.as_str() == *w)) {
            let d = Diagnostic::error(self.span(), format!("expected `:`, found `{word}`"))
                .help("write `for (int x : list)`");
            return self.fail(d);
        }
        if !self.at(P::Semi) {
            let msg = format!("expected `;`, found {}", self.tok().describe());
            let d = Diagnostic::error(self.span(), msg);
            if self.at(P::Colon) {
                return self.fail(d.help("write the types, too: `for (int x : list)`, `for (String key, int value : map)`"));
            }
            return self.fail(d.help("the three parts of a loop stand between `;`: `for (int i = 0; i < 10; i++)`"));
        }
        let start = self.pos;
        match self.for_rest() {
            Ok((cond, step, body)) => Ok(StmtKind::For { init, cond, step, body: Box::new(body) }),
            Err(Reported) => {
                // The unfinished name can still be one of the variables.
                let body = Box::new(self.marked_since(start).ok_or(Reported)?);
                self.recover(start);
                Ok(StmtKind::For { init, cond: None, step: Vec::new(), body })
            }
        }
    }

    /// `while (x < 5); { ... }`
    fn reject_empty_loop(&mut self) -> PResult<()> {
        if self.is_java || !self.at(P::Semi) || *self.tok_at(1) != Tok::P(P::LBrace) {
            return Ok(());
        }
        let d = Diagnostic::error(self.span(), "this `;` ends the loop, so the block after it runs only once");
        self.fail(d.help("leave out the `;`"))
    }

    /// Whether this is `int i < n` or `1 <= int i <= n`, behind the parenthesis of a `for`.
    fn at_count(&self) -> bool {
        let is_order = |n| matches!(self.tok_at(n), Tok::P(P::Lt | P::Le | P::Gt | P::Ge));
        let is_variable = |n| prim_of(self.tok_at(n)).is_some() && matches!(self.tok_at(n + 1), Tok::Ident(_));
        if is_variable(0) && is_order(2) {
            return true;
        }
        let (mut depth, mut n) = (0, 0);
        loop {
            match self.tok_at(n) {
                Tok::P(P::LParen | P::LBracket | P::LBrace) => depth += 1,
                Tok::P(P::RParen | P::RBracket | P::RBrace) if depth == 0 => return false,
                Tok::P(P::RParen | P::RBracket | P::RBrace) => depth -= 1,
                Tok::P(P::Semi | P::Colon) if depth == 0 => return false,
                Tok::Eof => return false,
                _ if depth == 0 && n > 0 && is_order(n) && is_variable(n + 1) => return true,
                _ => {}
            }
            n += 1;
        }
    }

    /// `int i < n) ...`, `1 <= int i <= n) ...` or `n > int i >= 0) ...`: the same as a loop with `i++` or `i--`,
    /// except that the end is only worked out once.
    fn count_loop(&mut self) -> PResult<StmtKind> {
        const HELP: &str = "write `for (int i < n)`, `for (1 <= int i <= n)`, or `for (n > int i >= 0)` to count down";
        let from = if prim_of(self.tok()).is_some() { None } else { Some(self.binary(8)?) };
        let first = self.tok().clone();
        let first_span = self.span();
        if from.is_some() {
            if !matches!(first, Tok::P(P::Lt | P::Le | P::Gt | P::Ge)) {
                let d = Diagnostic::error(first_span, "expected `<`, `<=`, `>` or `>=` in front of the variable");
                return self.fail(d.help(HELP));
            }
            self.bump();
        }
        let start = self.span();
        let ty = self.ty()?;
        let (name, name_span) = self.expect_name("a variable name")?;
        let order = self.span();
        let (up, op) = match self.tok() {
            Tok::P(P::Lt) => (true, BinOp::Lt),
            Tok::P(P::Le) => (true, BinOp::Le),
            Tok::P(P::Gt) => (false, BinOp::Gt),
            Tok::P(P::Ge) => (false, BinOp::Ge),
            _ => {
                let d = Diagnostic::error(order, format!("this does not say where `{name}` ends"));
                return self.fail(d.help(HELP));
            }
        };
        if from.is_none() && !up {
            let d = Diagnostic::error(start.to(name_span), format!("this does not say where `{name}` starts"));
            return self.fail(d.help(HELP));
        }
        if from.is_some() && up != matches!(first, Tok::P(P::Lt | P::Le)) {
            let d = Diagnostic::error(first_span.to(order), "both signs have to point in the same direction");
            return self.fail(d.help(HELP));
        }
        self.bump();
        let end = self.binary(8)?;
        if self.at(P::Semi) {
            let d = Diagnostic::error(self.span(), format!("this loop already counts `{name}` by itself"));
            let _: PResult<()> = self.fail(d.help("for other steps, write `for (int i = 0; i < n; i += 2)`"));
            let mut depth = 0;
            while !matches!(self.tok(), Tok::Eof | Tok::P(P::LBrace)) && (depth > 0 || !self.at(P::RParen)) {
                depth += self.at(P::LParen) as i32 - self.at(P::RParen) as i32;
                self.bump();
            }
        }
        self.expect(P::RParen)?;

        let starts_behind = matches!(first, Tok::P(P::Lt | P::Gt));
        let zero = ExprKind::Int { value: 0, suffix: crate::lexer::IntSuffix::None, decimal: true };
        let from = from.unwrap_or(Expr { kind: zero, span: start });
        let declare = |name, span, ty, init, is_final| {
            let vars = vec![Declarator { name, span, ty, init: Some(init), by_ref: false }];
            Stmt { kind: StmtKind::Var(VarDecl { is_final, vars }), span }
        };
        let mut init = vec![declare(name, name_span, Some(ty), from, false)];
        let end = if matches!(end.kind, ExprKind::Int { .. } | ExprKind::Char(_)) {
            end
        } else {
            let (hidden, span) = (Sym::new(&format!("end {}", end.span.lo)), end.span);
            init.push(declare(hidden, span, None, end, true));
            Expr { kind: ExprKind::Name(hidden), span }
        };
        let variable = |span| Box::new(Expr { kind: ExprKind::Name(name), span });
        let cond = Expr { span: name_span.to(end.span), kind: ExprKind::Binary(op, variable(name_span), Box::new(end)) };
        let step = Expr { kind: ExprKind::IncDec { target: variable(name_span), inc: up, prefix: false }, span: name_span };
        if starts_behind {
            init.push(Stmt { span: name_span, kind: StmtKind::Expr(step.clone()) });
        }
        self.reject_empty_loop()?;
        Ok(StmtKind::For { init, cond: Some(cond), step: vec![step], body: Box::new(self.stmt_or_marked()?) })
    }

    /// `; i < n; i++) ...`
    fn for_rest(&mut self) -> PResult<(Option<Expr>, Vec<Expr>, Stmt)> {
        self.expect(P::Semi)?;
        let cond = if self.at(P::Semi) { None } else { Some(self.expr()?) };
        self.expect(P::Semi)?;
        let mut step = Vec::new();
        while !self.at(P::RParen) {
            step.push(self.expr()?);
            if !self.eat(P::Comma) {
                break;
            }
        }
        self.expect(P::RParen)?;
        self.reject_empty_loop()?;
        Ok((cond, step, self.stmt_or_marked()?))
    }

    fn stmt_or_marked(&mut self) -> PResult<Stmt> {
        let start = self.pos;
        self.stmt().or_else(|Reported| {
            let marked = self.marked_since(start).ok_or(Reported)?;
            self.recover(start);
            Ok(marked)
        })
    }

    fn try_stmt(&mut self) -> PResult<StmtKind> {
        let try_span = self.prev_span();
        let mut resources = Vec::new();
        if self.eat(P::LParen) {
            while !self.at(P::RParen) {
                if self.at_local_var() {
                    let mut decl = self.local_var()?;
                    resources.append(&mut decl.vars);
                } else {
                    // `try (reader)` closes something that exists already.
                    let value = self.expr()?;
                    let (name, span) = (Sym::new(&format!("resource {}", resources.len())), value.span);
                    resources.push(Declarator { name, ty: None, init: Some(value), span, by_ref: false });
                }
                if !self.eat(P::Semi) {
                    break;
                }
            }
            self.expect(P::RParen)?;
        }
        let body = self.block()?;
        let mut catches = Vec::new();
        while self.eat_kw(Kw::Catch) {
            self.expect(P::LParen)?;
            let is_final = self.modifiers()?.is_final;
            // `catch (e)` takes every exception.
            let is_any = matches!(self.tok(), Tok::Ident(_)) && *self.tok_at(1) == Tok::P(P::RParen);
            let any = TypeExprKind::Named { path: vec![Sym::new("Exception")], args: Vec::new() };
            let mut types = vec![if is_any { TypeExpr { kind: any, span: self.span() } } else { self.ty()? }];
            while self.eat(P::Pipe) {
                types.push(self.ty()?);
            }
            let (name, name_span) = self.expect_name("a name for the exception")?;
            self.expect(P::RParen)?;
            catches.push(Catch { types, name, name_span, is_final, body: self.block()? });
        }
        let finally = if self.eat_kw(Kw::Finally) { Some(self.block()?) } else { None };
        if catches.is_empty() && finally.is_none() && resources.is_empty() {
            let d = Diagnostic::error(try_span, "this `try` has no `catch` or `finally`");
            return self.fail(d);
        }
        Ok(StmtKind::Try(Box::new(Try { resources, body, catches, finally })))
    }

    /// Parses from the `(` after `switch`.
    fn switch(&mut self, start: Span) -> PResult<Switch> {
        let subject = self.condition("switch")?;
        let open = self.expect(P::LBrace)?;
        let mut cases = Vec::new();
        while !self.eat(P::RBrace) {
            if *self.tok() == Tok::Eof {
                return self.fail(Diagnostic::error(open, "this `{` is never closed"));
            }
            cases.push(self.case()?);
        }
        Ok(Switch { subject, cases, span: start.to(self.prev_span()) })
    }

    fn case(&mut self) -> PResult<Case> {
        let start = self.span();
        let mut labels = Vec::new();
        let mut guard = None;
        if self.eat_kw(Kw::Default) {
            labels.push(CaseLabel::Default);
        } else if self.eat_kw(Kw::Case) {
            self.in_case_label = true;
            let result = self.case_labels(&mut labels, &mut guard);
            self.in_case_label = false;
            result?;
        } else {
            let msg = format!("expected `case` or `default`, found {}", self.tok().describe());
            return self.fail(Diagnostic::error(start, msg));
        }
        let span = start.to(self.prev_span());
        let is_unfinished = !self.at(P::Arrow) && !self.at(P::Colon) && self.marked.is_some();
        let body = if is_unfinished {
            self.eat(P::Semi);
            CaseBody::Old(Vec::new())
        } else if self.eat(P::Arrow) {
            if self.at_kw(Kw::Break) && *self.tok_at(1) == Tok::P(P::Semi) {
                let d = Diagnostic::error(self.span(), "`break` would only leave the `switch`, and a case ends by itself")
                    .help("for a case that does nothing, write `{}`")
                    .help("to leave a loop around it, give the loop a name: `all: while (...)` and `break all;`");
                self.report(d);
                self.bump();
                self.bump();
                CaseBody::Old(Vec::new())
            } else if self.at(P::LBrace) || [Kw::Throw, Kw::Return, Kw::Continue, Kw::Break].iter().any(|k| self.at_kw(*k)) {
                CaseBody::Stmt(self.stmt()?)
            } else {
                let value = self.expr()?;
                self.expect_semi();
                CaseBody::Expr(value)
            }
        } else {
            self.expect(P::Colon)?;
            let mut stmts = Vec::new();
            while !matches!(self.tok(), Tok::Kw(Kw::Case | Kw::Default) | Tok::P(P::RBrace) | Tok::Eof) {
                stmts.push(self.stmt_or_marked()?);
            }
            CaseBody::Old(stmts)
        };
        Ok(Case { labels, guard, body, span })
    }

    fn case_labels(&mut self, labels: &mut Vec<CaseLabel>, guard: &mut Option<Expr>) -> PResult<()> {
        loop {
            labels.push(self.case_label()?);
            if !self.eat(P::Comma) {
                break;
            }
        }
        if self.at_name("when") {
            self.bump();
            *guard = Some(self.ternary()?);
        }
        Ok(())
    }

    fn case_label(&mut self) -> PResult<CaseLabel> {
        if self.eat_kw(Kw::Default) {
            return Ok(CaseLabel::Default);
        }
        // `Circle c` and `Point(int x, int y)` are patterns; the rest are values.
        if let Some(p) = self.attempt(|p| {
            let pattern = p.pattern()?;
            match pattern {
                Pattern::Type { name: None, .. } => Err(Reported),
                _ => Ok(pattern),
            }
        }) {
            return Ok(CaseLabel::Pattern(p));
        }
        Ok(CaseLabel::Expr(self.ternary()?))
    }

    fn pattern(&mut self) -> PResult<Pattern> {
        let start = self.span();
        let is_final = self.eat_kw(Kw::Final);
        if self.at_auto() {
            self.bump();
            let (name, span) = self.expect_name("a name")?;
            return Ok(Pattern::Var(name, span, is_final));
        }
        let outside = std::mem::replace(&mut self.in_test, true);
        let ty = self.ty();
        self.in_test = outside;
        let ty = ty?;
        if self.eat(P::LParen) {
            let mut parts = Vec::new();
            while !self.at(P::RParen) {
                parts.push(self.pattern()?);
                if !self.eat(P::Comma) {
                    break;
                }
            }
            self.expect(P::RParen)?;
            return Ok(Pattern::Record { ty, parts, span: start.to(self.prev_span()) });
        }
        let name = match *self.tok() {
            Tok::Ident(s) if s.as_str() != "when" => Some((s, self.bump().span)),
            _ => None,
        };
        Ok(Pattern::Type { ty, name, is_final })
    }

    /// `asm("code" : "=r"(output) : "r"(input) : "memory");`
    fn asm(&mut self) -> PResult<StmtKind> {
        self.bump();
        self.expect(P::LParen)?;
        let mut asm =
            Asm { template: String::new(), outputs: Vec::new(), inputs: Vec::new(), clobbers: Vec::new() };
        let has_code = matches!(self.tok(), Tok::Str(_));
        while let Tok::Str(s) = self.tok().clone() {
            self.bump();
            asm.template.push_str(&s);
        }
        if !has_code {
            let d = Diagnostic::error(self.span(), "expected a string with the assembly code");
            return self.fail(d);
        }
        for section in 0..3 {
            // Two empty sections in a row are lexed as `::`.
            if self.at(P::ColonColon) {
                let t = &mut self.toks[self.pos];
                t.tok = Tok::P(P::Colon);
                t.span.lo += 1;
                continue;
            }
            if !self.eat(P::Colon) {
                break;
            }
            while let Tok::Str(s) = self.tok().clone() {
                self.bump();
                if section == 2 {
                    asm.clobbers.push(s);
                } else {
                    self.expect(P::LParen)?;
                    let e = self.expr()?;
                    self.expect(P::RParen)?;
                    if section == 0 {
                        asm.outputs.push((s, e));
                    } else {
                        asm.inputs.push((s, e));
                    }
                }
                if !self.eat(P::Comma) {
                    break;
                }
            }
        }
        self.expect(P::RParen)?;
        self.expect_semi();
        Ok(StmtKind::Asm(Box::new(asm)))
    }

    // ----- expressions -----

    fn make(&mut self, kind: ExprKind, span: Span) -> Expr {
        let e = Expr { kind, span };
        if let ExprKind::Name(name) | ExprKind::Field { name, .. } = e.kind {
            if name.as_str() == crate::check::MARK {
                self.marked = Some(e.clone());
            }
        }
        e
    }

    pub fn expr(&mut self) -> PResult<Expr> {
        let outer = std::mem::take(&mut self.each);
        let marked = self.marked.take();
        let result = self.part();
        let lists = std::mem::replace(&mut self.each, outer);
        let wrap = |body: Expr, is_asked| {
            let span = body.span;
            Expr { kind: ExprKind::Each { lists: lists.clone(), body: Box::new(body), is_asked }, span }
        };
        self.marked = match self.marked.take() {
            Some(m) if !lists.is_empty() && !matches!(m.kind, ExprKind::Name(_)) => Some(wrap(m, true)),
            Some(m) => Some(m),
            None => marked,
        };
        let e = result?;
        Ok(if lists.is_empty() { e } else { wrap(e, false) })
    }

    /// An expression inside of another one, which share what they say about `each` item.
    fn part(&mut self) -> PResult<Expr> {
        let lhs = self.ternary()?;
        self.assignment(lhs)
    }

    /// `each prices`: an item of a list.
    fn each_item(&mut self) -> PResult<Expr> {
        let start = self.bump().span;
        let (list, span) = self.expect_name("the name of a list")?;
        if self.at(P::LParen) {
            let d = Diagnostic::error(span, "`each` takes the name of a list, not a call");
            return self.fail(d.help(format!("give the list a name first: `var items = {list}(...);`")));
        }
        self.make(ExprKind::Name(list), span);
        if !self.each.iter().any(|(l, _)| *l == list) {
            self.each.push((list, span));
        }
        let name = |n: &str| Expr { kind: ExprKind::Name(Sym::new(n)), span };
        let all = name(&crate::check::fused::each_name(list));
        Ok(Expr { kind: ExprKind::Index(Box::new(all), vec![name(crate::check::fused::EACH_PLACE)]), span: start.to(span) })
    }

    /// `each` reaches through functions for single numbers, so that `sum(abs(each a - each b))` takes the
    /// `abs` of each difference. `all(each a > 0)` looks at each value, too.
    fn join_each(&mut self, name: Sym, args: &mut Vec<Arg>) {
        let is_number_function = match name.as_str() {
            "max" | "min" => args.len() > 1,
            name => NUMBER_FUNCTIONS.contains(&name),
        };
        if is_number_function {
            for arg in args {
                let ExprKind::Each { lists, body, is_asked: false } = &mut arg.value.kind else { continue };
                for list in std::mem::take(lists) {
                    if !self.each.iter().any(|(l, _)| *l == list.0) {
                        self.each.push(list);
                    }
                }
                let body = std::mem::replace(&mut body.kind, ExprKind::Null);
                arg.value.kind = body;
            }
        } else if matches!(name.as_str(), "all" | "any" | "count") {
            let [Arg { name: None, value }] = &args[..] else { return };
            let ExprKind::Each { .. } = value.kind else { return };
            let span = value.span;
            let name = Sym::new("each result");
            let result = Expr { kind: ExprKind::Name(name), span };
            let param = Param { name, span, ty: None, default: None, variadic: false, is_final: true, by_ref: false };
            let test = Lambda { params: vec![param], body: LambdaBody::Expr(result) };
            args.push(Arg { name: None, value: Expr { kind: ExprKind::Lambda(Rc::new(test)), span } });
        }
    }

    /// `each prices`: nothing else starts with this word and a name.
    fn at_each(&self) -> bool {
        self.at_name("each") && matches!(self.tok_at(1), Tok::Ident(_))
    }

    /// The rest of `lhs = value`, if that is what it is.
    fn assignment(&mut self, lhs: Expr) -> PResult<Expr> {
        let is_assigned = matches!(
            self.tok(),
            Tok::P(P::Eq | P::OrElseEq | P::DotEq | P::PlusEq | P::MinusEq | P::StarEq | P::SlashEq | P::PercentEq)
        );
        if is_assigned && !self.each.is_empty() {
            let d = Diagnostic::error(lhs.span, "`each` cannot be on the left of an assignment");
            return self.fail(d.help("write a loop: `for (var item : items) item.count = 0;`"));
        }
        // `dog?.age = 3;` does nothing if there is no dog.
        if let ExprKind::IfPresent(a, rest) = lhs.kind {
            let rest = self.assignment(*rest)?;
            let span = lhs.span.to(rest.span);
            return Ok(self.make(ExprKind::IfPresent(a, Box::new(rest)), span));
        }
        if self.eat(P::OrElseEq) {
            let value = self.expr()?;
            if !matches!(strip_parens(&lhs).kind, ExprKind::Name(_) | ExprKind::Field { .. } | ExprKind::Index(..)) {
                return self.fail(Diagnostic::error(lhs.span, "this cannot be assigned to"));
            }
            let span = lhs.span.to(value.span);
            return Ok(self.make(ExprKind::OrAssign(Box::new(lhs), Box::new(value)), span));
        }
        if self.at(P::DotEq) {
            if !matches!(strip_parens(&lhs).kind, ExprKind::Name(_) | ExprKind::Field { .. } | ExprKind::Index(..)) {
                return self.fail(Diagnostic::error(lhs.span, "this cannot be assigned to"));
            }
            let rest = self.rest_of(&lhs, ExprKind::Become)?;
            if self.infix().is_some() || self.at(P::Question) {
                let d = Diagnostic::error(self.span(), "only calls can follow `.=`");
                return self.fail(d.help("write the whole calculation: `x = x.max(y) + 1;`"));
            }
            let span = lhs.span.to(rest.span);
            return Ok(self.make(ExprKind::Become(Box::new(lhs), Box::new(rest)), span));
        }
        let (op, len) = match self.tok() {
            Tok::P(P::Eq) => (None, 1),
            Tok::P(P::PlusEq) => (Some(BinOp::Add), 1),
            Tok::P(P::MinusEq) => (Some(BinOp::Sub), 1),
            Tok::P(P::StarEq) => (Some(BinOp::Mul), 1),
            Tok::P(P::SlashEq) => (Some(BinOp::Div), 1),
            Tok::P(P::PercentEq) => (Some(BinOp::Rem), 1),
            Tok::P(P::AmpEq) => (Some(BinOp::BitAnd), 1),
            Tok::P(P::PipeEq) => (Some(BinOp::BitOr), 1),
            Tok::P(P::CaretEq) => (Some(BinOp::BitXor), 1),
            Tok::P(P::ShlEq) => (Some(BinOp::Shl), 1),
            Tok::P(P::Gt) if self.adjacent(1) && *self.tok_at(1) == Tok::P(P::Ge) => (Some(BinOp::Shr), 2),
            Tok::P(P::Gt)
                if self.adjacent(1)
                    && *self.tok_at(1) == Tok::P(P::Gt)
                    && self.adjacent(2)
                    && *self.tok_at(2) == Tok::P(P::Ge) =>
            {
                (Some(BinOp::UShr), 3)
            }
            _ => return Ok(lhs),
        };
        let op_span = self.span();
        for _ in 0..len {
            self.bump();
        }
        let value = self.expr()?;
        if !matches!(
            strip_parens(&lhs).kind,
            ExprKind::Name(_)
                | ExprKind::Field { .. }
                | ExprKind::Index(..)
                | ExprKind::Unary(UnOp::Deref, _)
        ) {
            let mut d = Diagnostic::error(lhs.span, "this cannot be assigned to");
            if op.is_none() && matches!(lhs.kind, ExprKind::Str(_)) {
                d = d.help("between a key and its value of a map stands a `:`");
            }
            if op.is_none() && matches!(lhs.kind, ExprKind::Binary(..) | ExprKind::And(..) | ExprKind::Or(..)) {
                d = d.help("use `==` to compare");
            }
            d.span = if matches!(lhs.kind, ExprKind::Binary(..)) { op_span } else { lhs.span };
            return self.fail(d);
        }
        let span = lhs.span.to(value.span);
        Ok(self.make(ExprKind::Assign { target: Box::new(lhs), op, value: Box::new(value) }, span))
    }

    /// `a ?? b ?? c`, which first tries `a`, then `b`.
    fn or_else(&mut self) -> PResult<Expr> {
        let first = self.binary(0)?;
        if !self.eat(P::OrElse) {
            return Ok(first);
        }
        let other = if self.at_lambda() { self.expr()? } else { self.or_else()? };
        let span = first.span.to(other.span);
        Ok(self.make(ExprKind::OrElse(Box::new(first), Box::new(other)), span))
    }

    fn ternary(&mut self) -> PResult<Expr> {
        let cond = self.or_else()?;
        if !self.eat(P::Question) {
            return Ok(cond);
        }
        let then = self.part()?;
        self.expect(P::Colon)?;
        let els = if self.at_lambda() { self.expr()? } else { self.ternary()? };
        let span = cond.span.to(els.span);
        Ok(self.make(ExprKind::Ternary(Box::new(cond), Box::new(then), Box::new(els)), span))
    }

    /// The operator at the current position with its precedence and token count.
    fn infix(&self) -> Option<(Infix, u8, usize)> {
        use Infix::*;
        let Tok::P(p) = self.tok() else {
            return if self.at_kw(Kw::Instanceof) { Some((InstanceOf, 7, 1)) } else { None };
        };
        Some(match p {
            P::OrOr => (Or, 1, 1),
            P::AndAnd => (And, AND_BINDS, 1),
            P::Pipe => (Bin(BinOp::BitOr), 3, 1),
            P::Caret => (Bin(BinOp::BitXor), 4, 1),
            P::Amp => (Bin(BinOp::BitAnd), 5, 1),
            P::EqEq => (Bin(BinOp::Eq), 6, 1),
            P::Ne => (Bin(BinOp::Ne), 6, 1),
            P::Lt => (Bin(BinOp::Lt), 7, 1),
            P::Le => (Bin(BinOp::Le), 7, 1),
            P::Ge => (Bin(BinOp::Ge), 7, 1),
            P::Gt => {
                let next = |n| self.adjacent(n) && *self.tok_at(n) == Tok::P(P::Gt);
                let assigns = |n| self.adjacent(n) && *self.tok_at(n) == Tok::P(P::Ge);
                if next(1) && next(2) {
                    (Bin(BinOp::UShr), 8, 3)
                } else if next(1) {
                    if assigns(2) {
                        return None;
                    }
                    (Bin(BinOp::Shr), 8, 2)
                } else {
                    if assigns(1) {
                        return None;
                    }
                    (Bin(BinOp::Gt), 7, 1)
                }
            }
            P::Shl => (Bin(BinOp::Shl), 8, 1),
            P::Plus => (Bin(BinOp::Add), 9, 1),
            P::Minus => (Bin(BinOp::Sub), 9, 1),
            P::Star => (Bin(BinOp::Mul), 10, 1),
            P::Slash => (Bin(BinOp::Div), 10, 1),
            P::Percent => (Bin(BinOp::Rem), 10, 1),
            _ => return None,
        })
    }

    fn binary(&mut self, min_prec: u8) -> PResult<Expr> {
        let mut lhs = self.unary()?;
        while let Some((op, prec, len)) = self.infix() {
            if prec < min_prec {
                break;
            }
            for _ in 0..len {
                self.bump();
            }
            if op == Infix::InstanceOf {
                let pattern = self.pattern()?;
                let span = lhs.span.to(self.prev_span());
                lhs = self.make(ExprKind::InstanceOf(Box::new(lhs), pattern), span);
                continue;
            }
            let rhs = self.binary(prec + 1)?;
            self.reject_chain(&lhs, op, &rhs);
            let span = lhs.span.to(rhs.span);
            let (l, r) = (Box::new(lhs), Box::new(rhs));
            lhs = self.make(
                match op {
                    Infix::Or => ExprKind::Or(l, r),
                    Infix::And => ExprKind::And(l, r),
                    Infix::Bin(op) => ExprKind::Binary(op, l, r),
                    Infix::InstanceOf => unreachable!(),
                },
                span,
            );
            let is_equality = matches!(op, Infix::Bin(BinOp::Eq | BinOp::Ne));
            if is_equality && matches!(self.tok(), Tok::Ident(n) if n.as_str() == "within") {
                self.bump();
                let limit = self.binary(9)?;
                let span = lhs.span.to(limit.span);
                lhs = self.make(ExprKind::Within(Box::new(lhs), Box::new(limit)), span);
            }
        }
        if min_prec == 0 && matches!(self.tok(), Tok::Ident(n) if n.as_str() == "within") {
            let d = Diagnostic::error(self.span(), "`within` belongs behind `==` or `!=`");
            return self.fail(d.help("write `a == b within 0.001`"));
        }
        self.reject_word_operator()?;
        Ok(lhs)
    }

    /// `1 < x < 10` and `x == 1 || 2`, which compare a truth value, or take a number for one.
    fn reject_chain(&mut self, lhs: &Expr, op: Infix, rhs: &Expr) {
        let span = lhs.span.to(rhs.span);
        let is_order = |op| matches!(op, BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge);
        match (op, &lhs.kind, &rhs.kind) {
            (Infix::Bin(op), ExprKind::Binary(first, ..), _) if is_order(op) && is_order(*first) => {
                let (a, b) = (first.text(), op.text());
                let d = Diagnostic::error(span, "a comparison has only two sides");
                self.report(d.help(format!("write `a {a} b && b {b} c`")));
            }
            (Infix::Or | Infix::And, _, ExprKind::Int { .. } | ExprKind::Str(_) | ExprKind::Char(_)) => {
                let sign = if op == Infix::Or { "||" } else { "&&" };
                let d = Diagnostic::error(rhs.span, format!("`{sign}` stands between two conditions, and this is none"));
                self.report(d.help("to compare with several values, write `x == any(1, 2)`"));
            }
            _ => {}
        }
    }

    /// Catches `a and b` from Python and similar.
    fn reject_word_operator(&mut self) -> PResult<()> {
        let Tok::Ident(word) = self.tok() else { return Ok(()) };
        let instead = match word.as_str() {
            "and" => "&&",
            "or" => "||",
            "is" => "instanceof",
            _ => return Ok(()),
        };
        let msg = format!("`{word}` is not an operator");
        self.fail(Diagnostic::error(self.span(), msg).help(format!("use `{instead}`")))
    }

    fn unary(&mut self) -> PResult<Expr> {
        let start = self.span();
        if self.at_lambda() {
            return self.lambda();
        }
        let op = match self.tok() {
            Tok::P(P::Minus) => UnOp::Neg,
            Tok::P(P::Plus) => UnOp::Plus,
            Tok::P(P::Bang) => UnOp::Not,
            Tok::P(P::Tilde) => UnOp::BitNot,
            Tok::P(P::Star) => UnOp::Deref,
            Tok::P(P::Amp) => UnOp::AddrOf,
            Tok::P(P::PlusPlus | P::MinusMinus) => {
                let inc = self.bump().tok == Tok::P(P::PlusPlus);
                let target = self.unary()?;
                let span = start.to(target.span);
                self.check_assignable(&target)?;
                return Ok(self.make(
                    ExprKind::IncDec { target: Box::new(target), inc, prefix: true },
                    span,
                ));
            }
            Tok::P(P::LParen) => {
                if let Some(ty) = self.cast_type() {
                    let operand = self.unary()?;
                    let span = start.to(operand.span);
                    return Ok(self.make(ExprKind::Cast(ty, Box::new(operand)), span));
                }
                return self.postfix();
            }
            Tok::Ident(s) if s.as_str() == "not" && matches!(self.tok_at(1), Tok::Ident(_) | Tok::Kw(Kw::True | Kw::False)) => {
                let d = Diagnostic::error(start, "`not` is not an operator").help("use `!`");
                return self.fail(d);
            }
            _ => return self.postfix(),
        };
        self.bump();
        let operand = self.unary()?;
        let span = start.to(operand.span);
        Ok(self.make(ExprKind::Unary(op, Box::new(operand)), span))
    }

    /// If a cast like `(int)` starts here, moves past it and returns the type.
    fn cast_type(&mut self) -> Option<TypeExpr> {
        self.attempt(|p| {
            p.expect(P::LParen)?;
            let ty = p.ty()?;
            p.expect(P::RParen)?;
            // `(a) + b` adds, but `(int) +b` casts.
            let unmistakable = match &ty.kind {
                TypeExprKind::Named { path, args } => {
                    !args.is_empty() || matches!(path[..], [name] if p.is_big_number(name))
                }
                _ => true,
            };
            let operand_follows = match p.tok() {
                Tok::Ident(s) => !matches!(s.as_str(), "and" | "or" | "is" | "when"),
                Tok::Int { .. } | Tok::Float { .. } | Tok::Str(_) | Tok::Char(_) => true,
                Tok::P(P::LParen | P::Bang | P::Tilde) => true,
                // `(a)[0]` is an item of `a`, but `(int) [1, 2].sum()` casts.
                Tok::P(P::Minus | P::Plus | P::Star | P::Amp | P::PlusPlus | P::MinusMinus | P::LBracket) => unmistakable,
                Tok::Kw(k) => matches!(
                    k,
                    Kw::This | Kw::Super | Kw::New | Kw::True | Kw::False | Kw::Null | Kw::Switch
                ) || (p.prim().is_some() && *p.tok_at(1) == Tok::P(P::Dot)),
                _ => false,
            };
            if operand_follows {
                Ok(ty)
            } else {
                Err(Reported)
            }
        })
    }

    /// Whether a name means the type of numbers without a limit. In a program that has a variable
    /// called `decimal`, `(decimal) - 1` is a subtraction.
    fn is_big_number(&self, name: Sym) -> bool {
        matches!(name.as_str(), "bigint" | "decimal" | "BigInt" | "Decimal")
            && !self.toks.windows(2).any(|t| {
                let after_type = matches!(t[0].tok, Tok::Ident(_) | Tok::P(P::Gt | P::RBracket)) || prim_of(&t[0].tok).is_some();
                after_type && t[1].tok == Tok::Ident(name)
            })
    }

    fn check_assignable(&mut self, e: &Expr) -> PResult<()> {
        if matches!(
            strip_parens(e).kind,
            ExprKind::Name(_)
                | ExprKind::Field { .. }
                | ExprKind::Index(..)
                | ExprKind::Unary(UnOp::Deref, _)
        ) {
            return Ok(());
        }
        self.fail(Diagnostic::error(e.span, "`++` and `--` need a variable"))
    }

    /// `int.max`, `double.infinity`, `int.parse(text, 2)`: a constant or function of the class
    /// behind a simple type.
    fn of_simple_type(&mut self) -> PResult<Expr> {
        let start = self.bump().span;
        let class = match prim_of(&self.toks[self.pos - 1].tok).unwrap() {
            Prim::Boolean => "Boolean",
            Prim::Char => "Character",
            Prim::Byte => "Byte",
            Prim::Short => "Short",
            Prim::Int => "Integer",
            Prim::Long => "Long",
            Prim::Ubyte => "UByte",
            Prim::Ushort => "UShort",
            Prim::Uint => "UInt",
            Prim::Ulong => "ULong",
            Prim::Float => "Float",
            Prim::Double => "Double",
            Prim::Void => "Void",
        };
        let base = Box::new(self.make(ExprKind::Name(Sym::new(class)), start));
        self.expect(P::Dot)?;
        let (name, name_span) = self.expect_name("a member name")?;
        let span = start.to(name_span);
        let is_real = matches!(class, "Double" | "Float");
        let known = match name.as_str() {
            _ if self.at(P::LParen) => None,
            "max" => Some("MAX_VALUE"),
            // `Double.MIN_VALUE` is the smallest number above 0, which surprises everyone.
            "min" if is_real => {
                let name = Sym::new("MAX_VALUE");
                let max = Box::new(self.make(ExprKind::Field { base, name, name_span }, span));
                return Ok(self.make(ExprKind::Unary(UnOp::Neg, max), span));
            }
            "min" => Some("MIN_VALUE"),
            "infinity" if is_real => Some("POSITIVE_INFINITY"),
            "nan" if is_real => Some("NaN"),
            _ => None,
        };
        let name = known.map_or(name, Sym::new);
        Ok(self.make(ExprKind::Field { base, name, name_span }, span))
    }

    fn postfix(&mut self) -> PResult<Expr> {
        let is_member = *self.tok_at(1) == Tok::P(P::Dot) && matches!(self.tok_at(2), Tok::Ident(_));
        let e = if self.prim().is_some() && is_member { self.of_simple_type()? } else { self.primary()? };
        self.suffixes(e, false)
    }

    /// The `.b.c()` of `a?.b.c()` and `a .= b.c()`, with a hidden name for `a`.
    fn rest_of(&mut self, e: &Expr, whole: fn(Box<Expr>, Box<Expr>) -> ExprKind) -> PResult<Expr> {
        let name = Expr { kind: ExprKind::Name(Sym::new(HIDDEN)), span: e.span };
        let marked = self.marked.take();
        let rest = self.suffixes(name, true);
        self.marked = match self.marked.take() {
            Some(m) => {
                let span = m.span;
                Some(Expr { kind: whole(Box::new(e.clone()), Box::new(m)), span })
            }
            None => marked,
        };
        rest
    }

    /// What follows a value: `.name`, `(1, 2)`, `[i]`, `++`. The first dot may be `?.` if `is_safe`.
    fn suffixes(&mut self, mut e: Expr, mut is_safe: bool) -> PResult<Expr> {
        loop {
            let start = e.span;
            match self.tok() {
                Tok::P(P::SafeDot) if !is_safe => {
                    // Everything behind it is left out if the value is `null`.
                    let rest = self.rest_of(&e, ExprKind::IfPresent)?;
                    let span = start.to(rest.span);
                    e = self.make(ExprKind::IfPresent(Box::new(e), Box::new(rest)), span);
                }
                Tok::P(P::DotEq) if !is_safe => return Ok(e),
                Tok::P(P::Dot | P::SafeDot | P::DotEq) => {
                    is_safe = false;
                    self.bump();
                    if self.at(P::Lt) {
                        // `Lists.<int>of()`
                        self.bump();
                        let mut type_args = vec![self.ty()?];
                        while self.eat(P::Comma) {
                            type_args.push(self.ty()?);
                        }
                        self.expect(P::Gt)?;
                        let (name, name_span) = self.expect_name("a method name")?;
                        let span = start.to(name_span);
                        let callee =
                            Box::new(self.make(ExprKind::Field { base: Box::new(e), name, name_span }, span));
                        let args = self.args()?;
                        let span = start.to(self.prev_span());
                        e = self.make(ExprKind::Call { callee, type_args, args }, span);
                        continue;
                    }
                    // `outer.new Inner()`
                    if self.at_kw(Kw::New) {
                        let new = self.new_expr()?;
                        let span = start.to(new.span);
                        e = self.make(ExprKind::InnerNew(Box::new(e), Box::new(new)), span);
                        continue;
                    }
                    // `Outer.this`, `Shape.super.area()` and `String.class`
                    let word = match self.tok() {
                        Tok::Kw(Kw::This) => Some("this"),
                        Tok::Kw(Kw::Super) => Some("super"),
                        Tok::Kw(Kw::Class) => Some("class"),
                        _ => None,
                    };
                    let (name, name_span) = match word {
                        Some(word) => (Sym::new(word), self.bump().span),
                        None => self.expect_name("a member name")?,
                    };
                    let span = start.to(name_span);
                    e = self.make(ExprKind::Field { base: Box::new(e), name, name_span }, span);
                }
                Tok::P(P::LParen) => {
                    let mut args = self.args()?;
                    if let ExprKind::Name(name) = e.kind {
                        self.join_each(name, &mut args);
                    }
                    let span = start.to(self.prev_span());
                    e = self.make(
                        ExprKind::Call { callee: Box::new(e), type_args: Vec::new(), args },
                        span,
                    );
                }
                Tok::P(P::LBracket) if *self.tok_at(1) == Tok::P(P::RBracket) && expr_as_type(&e).is_some() => {
                    // `String[]::new`
                    let mut ty = expr_as_type(&e).unwrap();
                    while self.at(P::LBracket) && *self.tok_at(1) == Tok::P(P::RBracket) {
                        self.bump();
                        let span = start.to(self.bump().span);
                        ty = TypeExpr { kind: TypeExprKind::Array(Box::new(ty)), span };
                    }
                    if self.at(P::Dot) && *self.tok_at(1) == Tok::Kw(Kw::Class) {
                        self.bump();
                        let span = start.to(self.bump().span);
                        e = self.make(ExprKind::ClassOf(ty), span);
                        continue;
                    }
                    self.expect(P::ColonColon)?;
                    e = self.method_ref(Some(ty), None, start)?;
                }
                Tok::P(P::LBracket) => {
                    self.bump();
                    let mut index = vec![self.part()?];
                    while self.eat(P::Comma) {
                        index.push(self.part()?);
                    }
                    if self.at(P::Colon) {
                        let d = Diagnostic::error(self.span(), "Eer has no slices")
                            .help("use `Arrays.copyOfRange(a, from, to)` or `s.substring(from, to)`");
                        return self.fail(d);
                    }
                    let end = self.expect(P::RBracket)?;
                    e = self.make(ExprKind::Index(Box::new(e), index), start.to(end));
                }
                Tok::P(P::PlusPlus | P::MinusMinus) => {
                    self.check_assignable(&e)?;
                    let t = self.bump();
                    let inc = t.tok == Tok::P(P::PlusPlus);
                    e = self.make(
                        ExprKind::IncDec { target: Box::new(e), inc, prefix: false },
                        start.to(t.span),
                    );
                }
                Tok::P(P::ColonColon) => {
                    self.bump();
                    let ty = expr_as_type(&e);
                    e = self.method_ref(ty, Some(e), start)?;
                }
                _ => return Ok(e),
            }
        }
    }

    /// Parses what follows `::`.
    fn method_ref(&mut self, ty: Option<TypeExpr>, base: Option<Expr>, start: Span) -> PResult<Expr> {
        let mut type_args = Vec::new();
        if self.eat(P::Lt) {
            type_args.push(self.ty()?);
            while self.eat(P::Comma) {
                type_args.push(self.ty()?);
            }
            self.expect(P::Gt)?;
        }
        let name = match self.eat_kw(Kw::New) {
            true => Sym::new("new"),
            false => self.expect_name("a method name")?.0,
        };
        let span = start.to(self.prev_span());
        let method = MethodRef { ty, base, type_args, name };
        Ok(self.make(ExprKind::MethodRef(Box::new(method)), span))
    }

    fn args(&mut self) -> PResult<Vec<Arg>> {
        self.expect(P::LParen)?;
        let mut args = Vec::new();
        while !self.at(P::RParen) {
            let mut name = None;
            if let (Tok::Ident(s), Tok::P(P::Eq)) = (self.tok(), self.tok_at(1)) {
                name = Some((*s, self.span()));
                self.bump();
                self.bump();
            }
            let value = self.initializer()?;
            args.push(Arg { name, value });
            if !self.eat(P::Comma) {
                break;
            }
        }
        if !self.at(P::RParen) {
            let msg = format!("expected `,` or `)`, found {}", self.tok().describe());
            let mut d = Diagnostic::error(self.span(), msg);
            // `print("She said "hi"");`
            let before = self.pos.checked_sub(1).map(|i| &self.toks[i]);
            if before.is_some_and(|t| matches!(t.tok, Tok::Str(_)) && t.span.hi == self.span().lo) && matches!(self.tok(), Tok::Ident(_)) {
                d = d.help("a quote inside of a text needs a backslash: `\"She said \\\"hi\\\"\"`");
            }
            return self.fail(d);
        }
        self.bump();
        Ok(args)
    }

    fn primary(&mut self) -> PResult<Expr> {
        let span = self.span();
        let kind = match self.tok().clone() {
            Tok::Int { value, suffix, decimal } => ExprKind::Int { value, suffix, decimal },
            Tok::Float { value, single } => ExprKind::Float { value, single },
            Tok::Str(s) => ExprKind::Str(s),
            Tok::Char(c) => ExprKind::Char(c),
            Tok::Kw(Kw::True) => ExprKind::Bool(true),
            Tok::Kw(Kw::False) => ExprKind::Bool(false),
            Tok::Kw(Kw::Null) => ExprKind::Null,
            Tok::Kw(Kw::This) => ExprKind::This,
            Tok::Kw(Kw::Super) => ExprKind::Super,
            Tok::Kw(Kw::New) => return self.new_expr(),
            Tok::Kw(Kw::Switch) => {
                self.bump();
                let s = self.switch(span)?;
                let full = s.span;
                return Ok(self.make(ExprKind::Switch(Rc::new(s)), full));
            }
            Tok::P(P::LParen) => {
                self.bump();
                let inner = self.part()?;
                let end = self.expect(P::RParen)?;
                return Ok(self.make(ExprKind::Paren(Box::new(inner)), span.to(end)));
            }
            Tok::P(P::LBracket) => {
                let is_capture = match self.tok_at(1) {
                    Tok::P(P::RBracket) => *self.tok_at(2) == Tok::P(P::LParen),
                    Tok::P(P::Amp | P::Eq) => *self.tok_at(2) == Tok::P(P::RBracket),
                    _ => false,
                };
                if is_capture {
                    let d = Diagnostic::error(span, "a lambda has no `[ ]` in Eer")
                        .help("write `(a, b) -> a + b` or `(a, b) -> { ... }`; it can use the variables around it");
                    return self.fail(d);
                }
                self.bump();
                let mut items = Vec::new();
                let mut entries = Vec::new();
                while !self.at(P::RBracket) {
                    let item = self.expr()?;
                    let is_entry = self.at(P::Colon);
                    if !(items.is_empty() && entries.is_empty()) && is_entry == entries.is_empty() {
                        let d = Diagnostic::error(item.span, "this mixes a list and a map");
                        return self.fail(d.help("write `[1, 2]` for a list, and `[\"a\": 1, \"b\": 2]` for a map"));
                    }
                    if is_entry {
                        self.bump();
                        entries.push((item, self.expr()?));
                    } else {
                        items.push(item);
                    }
                    if !self.eat(P::Comma) {
                        break;
                    }
                }
                let end = self.expect(P::RBracket)?;
                let kind = if entries.is_empty() { ExprKind::ListLit(items) } else { ExprKind::MapLit(entries) };
                return Ok(self.make(kind, span.to(end)));
            }
            Tok::Kw(Kw::Default) if *self.tok_at(1) == Tok::P(P::LParen) => {
                self.bump();
                self.bump();
                let ty = self.ty()?;
                let end = self.expect(P::RParen)?;
                return Ok(self.make(ExprKind::Default(ty), span.to(end)));
            }
            Tok::Ident(_) if self.at_each() => return self.each_item(),
            Tok::Ident(name) => {
                if name.as_str() == "sizeof" && *self.tok_at(1) == Tok::P(P::LParen) {
                    self.bump();
                    self.bump();
                    let ty = self.ty()?;
                    let end = self.expect(P::RParen)?;
                    return Ok(self.make(ExprKind::Sizeof(ty), span.to(end)));
                }
                if let ("f", Tok::Str(_)) = (name.as_str(), self.tok_at(1)) {
                    let d = Diagnostic::error(span, "a text cannot have values inside it")
                        .help("join them: `\"x is \" + x`")
                        .help("to choose the digits, write `\"%.2f\".formatted(x)`");
                    return self.fail(d);
                }
                if let ("std", Tok::P(P::ColonColon)) = (name.as_str(), self.tok_at(1)) {
                    let d = Diagnostic::error(span, "`std::` is not used in Eer")
                        .help("the standard library needs no prefix: `ArrayList<int>`, `sort(list)`, `print(x)`");
                    return self.fail(d);
                }
                // `ArrayList<String>::new`
                if *self.tok_at(1) == Tok::P(P::Lt) {
                    if let Some(e) = self.type_method_ref(span) {
                        return Ok(e);
                    }
                }
                ExprKind::Name(name)
            }
            Tok::Kw(_) if self.prim().is_some() => {
                // `int[]::new`
                if let Some(e) = self.type_method_ref(span) {
                    return Ok(e);
                }
                // `int.class` and `int[].class`
                let ty = self.attempt(|p| {
                    let ty = p.ty()?;
                    p.expect(P::Dot)?;
                    if p.at_kw(Kw::Class) { Ok(ty) } else { Err(Reported) }
                });
                if let Some(ty) = ty {
                    let end = self.bump().span;
                    return Ok(self.make(ExprKind::ClassOf(ty), span.to(end)));
                }
                let word = self.tok().describe();
                let mut d = Diagnostic::error(span, format!("expected a value, found the type {word}"));
                if *self.tok_at(1) == Tok::P(P::LParen) {
                    d = d.help(format!("to convert a value, write `({}) value`", word.trim_matches('`')));
                }
                return self.fail(d);
            }
            Tok::P(P::LBrace) => {
                let d = Diagnostic::error(span, "expected a value, found `{`")
                    .help("to create a list or an array, write `[1, 2, 3]`");
                return self.fail(d);
            }
            other => {
                let msg = format!("expected a value, found {}", other.describe());
                let mut d = Diagnostic::error(span, msg);
                let before = self.pos.checked_sub(1).map(|i| &self.toks[i].tok);
                match (before, &other) {
                    (Some(Tok::P(P::EqEq)), Tok::P(P::Eq)) => d = d.help("to compare, write `==`"),
                    (Some(Tok::P(P::Ne)), Tok::P(P::Eq)) | (Some(Tok::P(P::Lt)), Tok::P(P::Gt)) => {
                        d = d.help("to compare, write `!=`");
                    }
                    _ => {}
                }
                return self.fail(d);
            }
        };
        self.bump();
        Ok(self.make(kind, span))
    }

    fn type_method_ref(&mut self, start: Span) -> Option<Expr> {
        self.attempt(|p| {
            let ty = p.ty()?;
            p.expect(P::ColonColon)?;
            p.method_ref(Some(ty), None, start)
        })
    }

    fn new_expr(&mut self) -> PResult<Expr> {
        let start = self.bump().span;
        let mut ty = self.base_type(true)?;
        while self.at(P::Star) {
            let end = self.bump().span;
            let span = ty.span.to(end);
            ty = TypeExpr { kind: TypeExprKind::Ptr(Box::new(ty), false), span };
        }
        if self.at(P::Question) && *self.tok_at(1) == Tok::P(P::LBracket) {
            ty = optional(ty, self.bump().span);
        }
        if self.at(P::LBracket) {
            let mut dims = Vec::new();
            let mut extra_dims = 0;
            while self.at(P::LBracket) {
                self.bump();
                if self.eat(P::RBracket) {
                    extra_dims += 1;
                    continue;
                }
                if extra_dims > 0 {
                    let d = Diagnostic::error(self.span(), "only the first dimensions can have a length");
                    return self.fail(d);
                }
                dims.push(self.expr()?);
                self.expect(P::RBracket)?;
            }
            if self.at(P::LBrace) {
                if !dims.is_empty() {
                    let d = Diagnostic::error(self.span(), "an array with values takes its length from them")
                        .help("leave the brackets empty: `new int[] {1, 2, 3}`");
                    return self.fail(d);
                }
                for _ in 0..extra_dims {
                    let span = ty.span;
                    ty = TypeExpr { kind: TypeExprKind::Array(Box::new(ty)), span };
                }
                let (items, end) = self.array_items()?;
                return Ok(self.make(ExprKind::ArrayLit(ty, items), start.to(end)));
            }
            if dims.is_empty() {
                let d = Diagnostic::error(self.prev_span(), "this array needs a length or values")
                    .help("for example `new int[10]` or `new int[] {1, 2, 3}`");
                return self.fail(d);
            }
            let span = start.to(self.prev_span());
            let array = self.make(ExprKind::NewArray { elem: ty, dims, extra_dims }, span);
            if !self.at(P::LParen) {
                return Ok(array);
            }
            if extra_dims > 0 {
                let d = Diagnostic::error(span, "an array can only be filled if all its dimensions have a length");
                return self.fail(d.help("for example `new int[3][4](-1)`"));
            }
            let args = self.args()?;
            return Ok(self.make(ExprKind::NewFilled(Box::new(array), args), start.to(self.prev_span())));
        }
        if !self.at(P::LParen) {
            let msg = format!("expected `(` or `[` after `new`, found {}", self.tok().describe());
            return self.fail(Diagnostic::error(self.span(), msg));
        }
        let args = self.args()?;
        let body = if self.at(P::LBrace) {
            let name = match &ty.kind {
                TypeExprKind::Named { path, .. } | TypeExprKind::Diamond { path } => *path.last().unwrap(),
                _ => Sym::new("object"),
            };
            Some(self.anonymous_body(name, ty.span)?)
        } else {
            None
        };
        let span = start.to(self.prev_span());
        Ok(self.make(ExprKind::New { ty, args, body }, span))
    }

    /// Does `x ->` or `(...) ->` start here?
    fn at_lambda(&self) -> bool {
        if self.in_case_label {
            return false;
        }
        match self.tok() {
            Tok::Ident(_) => *self.tok_at(1) == Tok::P(P::Arrow),
            Tok::P(P::LParen) => {
                let mut depth = 0usize;
                for i in self.pos..self.toks.len() {
                    match self.toks[i].tok {
                        Tok::P(P::LParen) => depth += 1,
                        Tok::P(P::RParen) => {
                            depth -= 1;
                            if depth == 0 {
                                return self.toks.get(i + 1).is_some_and(|t| t.tok == Tok::P(P::Arrow));
                            }
                        }
                        // Parameter lists contain no statements or blocks.
                        Tok::P(P::Semi | P::LBrace | P::RBrace) | Tok::Eof => return false,
                        _ => {}
                    }
                }
                false
            }
            _ => false,
        }
    }

    fn lambda(&mut self) -> PResult<Expr> {
        let start = self.span();
        let mut params = Vec::new();
        if self.eat(P::LParen) {
            while !self.at(P::RParen) {
                let is_final = self.modifiers()?.is_final;
                let untyped = matches!(self.tok(), Tok::Ident(_))
                    && matches!(self.tok_at(1), Tok::P(P::Comma | P::RParen));
                let is_var = self.at_auto();
                let ty = if untyped {
                    None
                } else if is_var {
                    self.bump();
                    None
                } else {
                    Some(self.ty()?)
                };
                let by_ref = self.eat(P::Amp);
                let (name, span) = self.expect_name("a parameter name")?;
                let ty = self.dims_after_name(ty)?;
                params.push(Param { name, span, ty, default: None, variadic: false, is_final, by_ref });
                if !self.eat(P::Comma) {
                    break;
                }
            }
            self.expect(P::RParen)?;
        } else {
            let (name, span) = self.expect_name("a parameter name")?;
            params.push(Param { name, span, ty: None, default: None, variadic: false, is_final: false, by_ref: false });
        }
        self.expect(P::Arrow)?;
        let body = if self.at(P::LBrace) {
            LambdaBody::Block(self.block()?)
        } else {
            LambdaBody::Expr(self.expr()?)
        };
        let span = start.to(self.prev_span());
        Ok(self.make(ExprKind::Lambda(Rc::new(Lambda { params, body })), span))
    }
}

/// How much `&&` binds. Everything between two of them binds more.
const AND_BINDS: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Infix {
    Or,
    And,
    Bin(BinOp),
    InstanceOf,
}

pub fn strip_parens(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Paren(inner) => strip_parens(inner),
        _ => e,
    }
}

/// `volatile int*`: marks the innermost pointer as pointing at volatile memory.
fn make_pointee_volatile(ty: &mut TypeExpr) -> bool {
    let TypeExprKind::Ptr(elem, volatile) = &mut ty.kind else { return false };
    if !make_pointee_volatile(elem) {
        *volatile = true;
    }
    true
}

/// `int?`: a value or `null`.
fn optional(ty: TypeExpr, mark: Span) -> TypeExpr {
    let span = ty.span.to(mark);
    TypeExpr { kind: TypeExprKind::Named { path: vec![Sym::new("Nullable")], args: vec![ty] }, span }
}

/// Reads `a.b.C` as a type name, for method references.
/// Functions that always take single numbers.
const NUMBER_FUNCTIONS: &[&str] = &[
    "abs", "sqrt", "cbrt", "pow", "exp", "log", "log10", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh",
    "tanh", "hypot", "floor", "ceil", "round", "sign", "signum", "clamp", "gcd", "toRadians", "toDegrees",
];

fn expr_as_type(e: &Expr) -> Option<TypeExpr> {
    fn path(e: &Expr, out: &mut Vec<Sym>) -> bool {
        match &e.kind {
            ExprKind::Name(s) => out.push(*s),
            ExprKind::Field { base, name, .. } => {
                if !path(base, out) {
                    return false;
                }
                out.push(*name);
            }
            _ => return false,
        }
        true
    }
    let mut names = Vec::new();
    if !path(e, &mut names) {
        return None;
    }
    Some(TypeExpr { kind: TypeExprKind::Named { path: names, args: Vec::new() }, span: e.span })
}

/// The name at the start of `cout << a << b`.
fn first_shifted(e: &Expr) -> Option<&'static str> {
    match &e.kind {
        ExprKind::Binary(BinOp::Shl | BinOp::Shr, left, _) => first_shifted(left),
        ExprKind::Name(name) => Some(name.as_str()),
        _ => None,
    }
}

/// Whether this is only the function for certain values: `int f(0) { ... }`.
fn is_case(f: &FuncDecl) -> bool {
    f.params.iter().any(|p| p.ty.is_none() && p.default.is_some())
}
