//! The type checker. It resolves names, works out types, reports mistakes, and turns the
//! syntax tree into the typed IR.

mod call;
mod convert;
mod expr;
mod resolve;
mod stmt;

use crate::ast;
use crate::diag::Diagnostic;
use crate::ir::{self, FuncId, GlobalId, LocalId, TargetId};
use crate::source::{SourceMap, Span, Sym};
use crate::types::{Ty, TyKind, Types};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;

/// A function as declared. Generic functions produce one `ir::Func` per set of type arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TemplateId(pub u32);

pub(crate) struct Template {
    pub ast: Rc<ast::FuncDecl>,
    pub file: usize,
    /// Parameter and result types, worked out on first use.
    pub sig: Option<Rc<Sig>>,
    pub inst: Option<FuncId>,
}

#[derive(Debug)]
pub(crate) struct Sig {
    pub params: Vec<Ty>,
    pub ret: Ty,
    /// `f(int... xs)`: the last parameter takes any number of arguments.
    pub variadic: bool,
}

/// The names one source file declares.
#[derive(Default)]
pub(crate) struct FileScope {
    pub is_std: bool,
    pub funcs: HashMap<Sym, Vec<TemplateId>>,
    pub globals: HashMap<Sym, GlobalId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Progress {
    Todo,
    Running,
    Done,
}

pub(crate) struct GlobalDecl {
    ast: Rc<ast::FieldDecl>,
    file: usize,
    progress: Progress,
}

/// What is known at one point of a function about the paths that lead there.
#[derive(Clone, Debug, Default)]
pub(crate) struct Flow {
    /// False after `return`, `break` and the like.
    pub live: bool,
    /// Variables declared without a value that may not have one yet.
    pub unset: BTreeSet<LocalId>,
    /// Variables declared without a value that may have been given one.
    pub set: BTreeSet<LocalId>,
}

impl Flow {
    /// The state where two paths meet.
    fn join(self, other: Flow) -> Flow {
        if !self.live {
            return other;
        }
        if !other.live {
            return self;
        }
        Flow {
            live: true,
            unset: self.unset.union(&other.unset).copied().collect(),
            set: self.set.union(&other.set).copied().collect(),
        }
    }
}

/// Something that `break` or `continue` can refer to.
pub(crate) struct Target {
    pub id: TargetId,
    pub label: Option<Sym>,
    pub is_loop: bool,
    /// The state after all `break`s out of this target.
    pub breaks: Option<Flow>,
    pub continues: Option<Flow>,
}

pub(crate) struct LocalInfo {
    pub is_final: bool,
    /// How many loops surround the declaration.
    pub loop_depth: usize,
    pub span: Span,
}

/// The state of the function being checked.
pub(crate) struct FnCtx {
    pub file: usize,
    pub ret: Ty,
    pub locals: Vec<ir::Local>,
    pub info: Vec<LocalInfo>,
    pub scopes: Vec<Vec<(Sym, LocalId)>>,
    pub flow: Flow,
    pub targets: Vec<Target>,
    pub unsafe_depth: usize,
}

pub struct Checker<'a> {
    pub sources: &'a SourceMap,
    pub diags: Vec<Diagnostic>,
    seen: HashSet<(Span, String)>,
    pub types: Types,
    pub(crate) files: Vec<FileScope>,
    pub(crate) templates: Vec<Template>,
    pub funcs: Vec<ir::Func>,
    /// The template each function in `funcs` came from.
    origins: Vec<TemplateId>,
    pub globals: Vec<ir::Global>,
    global_decls: Vec<GlobalDecl>,
    queue: VecDeque<FuncId>,
    fns: Vec<FnCtx>,
    next_target: u32,
}

/// The checked program, ready for code generation.
pub struct Program {
    pub types: Types,
    pub funcs: Vec<ir::Func>,
    pub globals: Vec<ir::Global>,
    pub main: FuncId,
}

/// Checks a program made of the given files. The standard library comes first.
pub fn check(
    sources: &SourceMap,
    modules: Vec<(u32, ast::Module)>,
) -> (Option<Program>, Vec<Diagnostic>) {
    let mut c = Checker {
        sources,
        diags: Vec::new(),
        seen: HashSet::new(),
        types: Types::new(),
        files: Vec::new(),
        templates: Vec::new(),
        funcs: Vec::new(),
        origins: Vec::new(),
        globals: Vec::new(),
        global_decls: Vec::new(),
        queue: VecDeque::new(),
        fns: Vec::new(),
        next_target: 0,
    };
    for (file, module) in &modules {
        c.declare(*file, module);
    }
    c.check_all();
    let main = c.find_main();
    let failed = c.diags.iter().any(|d| d.severity == crate::diag::Severity::Error);
    let program = match main {
        Some(main) if !failed => {
            Some(Program { types: c.types, funcs: c.funcs, globals: c.globals, main })
        }
        _ => None,
    };
    (program, c.diags)
}

impl<'a> Checker<'a> {
    pub(crate) fn report(&mut self, d: Diagnostic) {
        // Generic code is checked once per use, but one mistake needs one message.
        if self.seen.insert((d.span, d.message.clone())) {
            self.diags.push(d);
        }
    }

    pub(crate) fn error(&mut self, span: Span, msg: impl Into<String>) {
        self.report(Diagnostic::error(span, msg));
    }

    pub(crate) fn cx(&mut self) -> &mut FnCtx {
        self.fns.last_mut().expect("inside a function")
    }

    // ----- declarations -----

    fn declare(&mut self, file: u32, module: &ast::Module) {
        let index = self.files.len();
        let mut scope = FileScope { is_std: self.sources.file(file).is_std, ..Default::default() };
        for f in &module.funcs {
            let id = TemplateId(self.templates.len() as u32);
            self.templates.push(Template { ast: f.clone(), file: index, sig: None, inst: None });
            scope.funcs.entry(f.name).or_default().push(id);
        }
        for g in &module.globals {
            let id = GlobalId(self.globals.len() as u32);
            self.globals.push(ir::Global {
                name: g.name.to_string(),
                ty: Ty::ERROR,
                init: None,
                init_locals: Vec::new(),
                span: g.name_span,
            });
            self.global_decls.push(GlobalDecl { ast: g.clone(), file: index, progress: Progress::Todo });
            if let Some(&first) = scope.globals.get(&g.name) {
                let first = self.globals[first.0 as usize].span;
                self.report(
                    Diagnostic::error(g.name_span, format!("`{}` is already declared", g.name))
                        .note(first, "the first declaration is here"),
                );
                continue;
            }
            scope.globals.insert(g.name, id);
        }
        for c in &module.classes {
            self.error(c.name_span, "classes are not supported yet");
        }
        self.files.push(scope);
    }

    /// Checks everything the program declares, whether or not it is used.
    fn check_all(&mut self) {
        for i in 0..self.globals.len() {
            self.check_global(GlobalId(i as u32));
        }
        for i in 0..self.templates.len() {
            let id = TemplateId(i as u32);
            self.check_duplicates(id);
            if !self.files[self.templates[i].file].is_std {
                self.instance(id);
            }
        }
        while let Some(f) = self.queue.pop_front() {
            self.check_body(f);
        }
    }

    /// Two functions may share a name only if their parameters differ.
    fn check_duplicates(&mut self, id: TemplateId) {
        let t = &self.templates[id.0 as usize];
        let (ast, file) = (t.ast.clone(), t.file);
        let sig = self.signature(id);
        for other in self.files[file].funcs[&ast.name].clone() {
            if other.0 >= id.0 {
                break;
            }
            if self.signature(other).params == sig.params {
                let first = self.templates[other.0 as usize].ast.name_span;
                let msg = format!("`{}` is already declared with these parameters", ast.name);
                self.report(
                    Diagnostic::error(ast.name_span, msg).note(first, "the first declaration is here"),
                );
                return;
            }
        }
    }

    fn find_main(&mut self) -> Option<FuncId> {
        let name = Sym::new("main");
        let file = self.files.len() - 1;
        let Some(&id) = self.files[file].funcs.get(&name).and_then(|f| f.first()) else {
            let span = Span::new(self.last_file(), 0, 0);
            self.report(
                Diagnostic::error(span, "this program has no `main` function")
                    .help("add one: `void main() { ... }`"),
            );
            return None;
        };
        let sig = self.signature(id);
        let span = self.templates[id.0 as usize].ast.name_span;
        if !sig.params.is_empty() {
            self.error(span, "`main` cannot take these parameters");
        }
        if sig.ret != Ty::VOID && sig.ret != Ty::INT {
            self.report(
                Diagnostic::error(span, "`main` must return `void` or `int`")
                    .help("an `int` becomes the exit code of the program"),
            );
        }
        Some(self.instance(id))
    }

    fn last_file(&self) -> u32 {
        self.sources.files.len() as u32 - 1
    }

    /// The types in a function's header.
    pub(crate) fn signature(&mut self, id: TemplateId) -> Rc<Sig> {
        let t = &self.templates[id.0 as usize];
        if let Some(sig) = &t.sig {
            return sig.clone();
        }
        let ast = t.ast.clone();
        let mut params = Vec::new();
        let mut variadic = false;
        for p in &ast.params {
            variadic |= p.variadic;
            if let Some(ty) = &p.ty {
                let ty = self.resolve_value_type(ty);
                params.push(ty);
            }
        }
        let ret = ast.ret.as_ref().map_or(Ty::VOID, |t| self.resolve_type(t));
        let sig = Rc::new(Sig { params, ret, variadic });
        self.templates[id.0 as usize].sig = Some(sig.clone());
        sig
    }

    /// The compiled form of a function. Its body is checked later.
    pub(crate) fn instance(&mut self, id: TemplateId) -> FuncId {
        if let Some(f) = self.templates[id.0 as usize].inst {
            return f;
        }
        let sig = self.signature(id);
        let t = &self.templates[id.0 as usize];
        let ast = t.ast.clone();
        let is_std = self.files[t.file].is_std;
        let func = FuncId(self.funcs.len() as u32);
        let linkage = if ast.mods.is_native {
            ir::Linkage::C(ast.name.to_string())
        } else {
            ir::Linkage::Eer
        };
        if ast.body.is_none() && !ast.mods.is_native {
            self.report(
                Diagnostic::error(ast.name_span, format!("`{}` has no body", ast.name))
                    .help("add one in braces, or mark the function `native` if it is written in C"),
            );
        }
        if let (Some(body), true) = (&ast.body, ast.mods.is_native) {
            self.error(body.span, "a `native` function has no body");
        }
        self.funcs.push(ir::Func {
            name: ast.name.to_string(),
            linkage,
            params: sig.params.clone(),
            c_variadic: sig.variadic && ast.mods.is_native,
            ret: sig.ret,
            body: None,
            span: ast.name_span,
            is_std,
            inline: false,
        });
        self.origins.push(id);
        self.templates[id.0 as usize].inst = Some(func);
        self.queue.push_back(func);
        func
    }

    fn check_body(&mut self, func: FuncId) {
        let t = &self.templates[self.origins[func.0 as usize].0 as usize];
        let (ast, file) = (t.ast.clone(), t.file);
        let Some(body) = &ast.body else { return };
        let params = self.funcs[func.0 as usize].params.clone();
        let ret = self.funcs[func.0 as usize].ret;
        self.enter(file, ret);
        if ast.mods.is_unsafe {
            self.cx().unsafe_depth += 1;
        }
        let mut ids = Vec::new();
        for (p, ty) in ast.params.iter().zip(params) {
            ids.push(self.declare_local(p.name, ty, false, p.span));
        }
        // A function's body shares the scope of its parameters, as in Java.
        let code = self.stmts(&body.stmts);
        if self.cx().flow.live && ret != Ty::VOID && !ret.is_error() {
            let end = Span { lo: body.span.hi.saturating_sub(1), ..body.span };
            let msg = format!("`{}` can end without returning a value", ast.name);
            let ret = self.show(ret);
            self.report(
                Diagnostic::error(end, msg).help(format!("every path must return a value of type `{ret}`")),
            );
        }
        let cx = self.fns.pop().unwrap();
        self.funcs[func.0 as usize].body = Some(ir::Body { locals: cx.locals, params: ids, code });
    }

    /// Starts checking the code of a function or initialiser.
    fn enter(&mut self, file: usize, ret: Ty) {
        self.fns.push(FnCtx {
            file,
            ret,
            locals: Vec::new(),
            info: Vec::new(),
            scopes: vec![Vec::new()],
            flow: Flow { live: true, ..Flow::default() },
            targets: Vec::new(),
            unsafe_depth: 0,
        });
    }

    // ----- global variables -----

    pub(crate) fn check_global(&mut self, id: GlobalId) {
        let g = &self.global_decls[id.0 as usize];
        let (ast, file) = (g.ast.clone(), g.file);
        match g.progress {
            Progress::Done => return,
            Progress::Running => {
                if ast.ty.is_none() {
                    let msg = format!("the type of `{}` depends on itself", ast.name);
                    self.report(Diagnostic::error(ast.name_span, msg).help("write its type"));
                }
                return;
            }
            Progress::Todo => {}
        }
        self.global_decls[id.0 as usize].progress = Progress::Running;
        self.enter(file, Ty::VOID);
        if let Some(t) = &ast.ty {
            let ty = self.resolve_value_type(t);
            self.globals[id.0 as usize].ty = ty;
        }
        if let Some(init) = &ast.init {
            let declared = ast.ty.as_ref().map(|_| self.globals[id.0 as usize].ty);
            let value = self.initial_value(init, declared);
            self.globals[id.0 as usize].ty = declared.unwrap_or(value.ty);
            self.globals[id.0 as usize].init = Some(value);
        } else if ast.ty.is_none() {
            let msg = format!("`var {}` needs a value to take its type from", ast.name);
            self.error(ast.name_span, msg);
        }
        let cx = self.fns.pop().unwrap();
        self.globals[id.0 as usize].init_locals = cx.locals;
        self.global_decls[id.0 as usize].progress = Progress::Done;
    }

    /// Checks the value a variable starts with. Without a declared type, the value decides.
    pub(crate) fn initial_value(&mut self, init: &ast::Expr, declared: Option<Ty>) -> ir::Expr {
        if let Some(ty) = declared {
            return self.expr_to(init, ty);
        }
        let mut value = self.expr(init, None);
        if value.ty == Ty::VOID || value.ty == Ty::NULL {
            let msg = format!("`var` cannot take its type from `{}`", self.show(value.ty));
            self.report(Diagnostic::error(init.span, msg).help("write the type of the variable"));
            value.ty = Ty::ERROR;
        }
        value
    }

    // ----- local variables -----

    pub(crate) fn declare_local(&mut self, name: Sym, ty: Ty, is_final: bool, span: Span) -> LocalId {
        if let Some(first) = self.find_local(name) {
            let first = self.cx().info[first.0 as usize].span;
            self.report(
                Diagnostic::error(span, format!("`{name}` is already declared"))
                    .note(first, "the first declaration is here"),
            );
        }
        let id = self.new_local(name, ty, is_final, span);
        self.cx().scopes.last_mut().unwrap().push((name, id));
        id
    }

    /// Creates a variable that no name refers to.
    pub(crate) fn new_local(&mut self, name: Sym, ty: Ty, is_final: bool, span: Span) -> LocalId {
        let cx = self.cx();
        let loop_depth = cx.targets.iter().filter(|t| t.is_loop).count();
        cx.locals.push(ir::Local { name, ty, captured: false, mutated: false, in_try: false });
        cx.info.push(LocalInfo { is_final, loop_depth, span });
        LocalId(cx.locals.len() as u32 - 1)
    }

    pub(crate) fn find_local(&self, name: Sym) -> Option<LocalId> {
        let cx = self.fns.last()?;
        cx.scopes.iter().rev().flat_map(|s| s.iter().rev()).find(|(n, _)| *n == name).map(|(_, id)| *id)
    }

    /// Runs `f` in a scope of its own.
    pub(crate) fn scoped<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.cx().scopes.push(Vec::new());
        let result = f(self);
        self.cx().scopes.pop();
        result
    }

    // ----- names for messages -----

    /// How a type is written in Eer.
    pub fn show(&self, t: Ty) -> String {
        if let Some(name) = t.prim_name() {
            return name.to_string();
        }
        match self.types.kind(t) {
            TyKind::Error => "?".into(),
            TyKind::Array(e) => format!("{}[]", self.show(*e)),
            TyKind::Ptr(e, volatile) => {
                format!("{}{}*", if *volatile { "volatile " } else { "" }, self.show(*e))
            }
            TyKind::Fixed(e, n) => format!("{}[{n}]", self.show(*e)),
            TyKind::Fn(params, ret) => {
                let params: Vec<String> = params.iter().map(|p| self.show(*p)).collect();
                format!("({}) -> {}", params.join(", "), self.show(*ret))
            }
            TyKind::Infer(_) => "?".into(),
            _ if t == Ty::STRING => "String".into(),
            other => format!("{other:?}"),
        }
    }
}
