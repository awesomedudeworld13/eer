//! The type checker. It resolves names, works out types, reports mistakes, and turns the
//! syntax tree into the typed IR.
//!
//! Generic code is checked once for each set of type arguments it is used with, starting from
//! `main`. That is also how the checker finds out which classes and methods a program uses.

mod access;
mod ask;
mod call;
mod class;
mod construct;
mod convert;
mod exceptions;
mod expr;
pub(crate) mod fused;
mod infer;
mod json;
mod lambda;
mod modern;
mod names;
mod numbers;
mod overload;
mod pattern;
mod refs;
mod resolve;
mod statics;
mod stmt;
mod structs;
mod switch;
mod text;
mod synth;
mod unsafe_code;
mod uses;
pub(crate) use unsafe_code::is_volatile;

pub use ask::{Ask, Question, MARK};
pub use uses::Uses;
pub use class::Class;

use self::resolve::Big;
use crate::ast::{self, ClassKind};
use crate::diag::Diagnostic;
use crate::ir::{self, CellId, FuncId, GlobalId, LocalId, TargetId};
use crate::source::{SourceMap, Span, Sym};
use crate::types::{ClassId, Ty, TyKind, Types};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::rc::Rc;

/// A function as declared. Generic functions produce one `ir::Func` per set of type arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TemplateId(pub u32);

/// A class as declared; a `ClassId` is one with its type arguments filled in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClassTemplateId(pub u32);

pub(crate) struct Template {
    pub ast: Rc<ast::FuncDecl>,
    /// Where its types and names are looked up.
    pub env: Env,
    /// The class it is a method of.
    pub owner: Option<ClassId>,
    pub is_static: bool,
    /// Parameter and result types, worked out on first use.
    pub sig: Option<Rc<Sig>>,
    pub insts: HashMap<Vec<Ty>, FuncId>,
}

#[derive(Clone, Debug)]
pub(crate) struct Sig {
    pub params: Vec<Ty>,
    pub ret: Ty,
    /// `f(int... xs)`: the last parameter takes any number of arguments.
    pub variadic: bool,
    /// What to use for each unknown type argument when nothing else is known about it.
    /// The parameters and result refer to them as `TyKind::Infer(0)`, `Infer(1)`, ...
    pub fallbacks: Vec<Ty>,
    /// What ties them together.
    pub relations: Vec<Relation>,
    /// How many of them are written `<T, ...>` before the result type. The others stand for `?`.
    pub declared: usize,
}

/// Something that is declared about a type parameter, or about the type that a `?` stands for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Relation {
    pub param: usize,
    /// `? super T` instead of `? extends T`.
    pub is_super: bool,
    pub of: Ty,
}

/// The type parameters of a function while its header is read.
#[derive(Default)]
struct Header {
    fallbacks: Vec<Ty>,
    relations: Vec<Relation>,
}

/// Where code stands, which decides what its names mean.
#[derive(Clone, Debug, Default)]
pub(crate) struct Env {
    /// Index into `Checker::files`.
    pub file: usize,
    pub class: Option<ClassId>,
    /// Type parameters and classes that the surrounding functions declare.
    pub names: Option<Rc<TypeNames>>,
    /// The code is the compiler's own and may use what is private.
    pub sees_all: bool,
}

#[derive(Debug)]
pub(crate) struct TypeNames {
    pub name: Sym,
    pub meaning: TypeName,
    /// Where a type parameter is declared.
    pub span: Span,
    pub next: Option<Rc<TypeNames>>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum TypeName {
    /// A type parameter and what it stands for here.
    Param(Ty),
    /// A class, and the object around it if it is an inner one.
    Class(ClassTemplateId, Option<ClassId>),
}

impl Env {
    fn declare(&mut self, name: Sym, span: Span, meaning: TypeName) {
        self.names = Some(Rc::new(TypeNames { name, meaning, span, next: self.names.take() }));
    }
}

/// The names one source file declares. The standard library is a single scope.
#[derive(Default)]
pub(crate) struct FileScope {
    pub funcs: HashMap<Sym, Vec<TemplateId>>,
    pub globals: HashMap<Sym, GlobalId>,
    pub classes: HashMap<Sym, ClassTemplateId>,
    /// In a `.java` file, `BigInteger` and `float` mean what they do in Java.
    pub is_java: bool,
    /// The files that this one imports, and those beside it whose classes it uses.
    pub near: Vec<usize>,
    /// The paths of all imports, without the ones that are only a file.
    pub imports: Vec<(Vec<Sym>, Sym)>,
    pub static_imports: Vec<(Vec<Sym>, Sym)>,
}

/// Index of the standard library in `Checker::files`.
pub(crate) const STD: usize = 0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Progress {
    #[default]
    Todo,
    Running,
    Done,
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
    fn start() -> Flow {
        Flow { live: true, ..Flow::default() }
    }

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
    /// For a `switch` that gives a value: where `yield` puts it.
    pub result: Option<switch::Outcome>,
}

pub(crate) struct LocalInfo {
    pub is_final: bool,
    /// How many loops surround the declaration.
    pub loop_depth: usize,
    pub span: Span,
    /// In a lambda: the variable had no value yet when the lambda was made.
    pub is_early: bool,
    /// What a `final` variable holds, if that is known before the program runs.
    pub constant: Option<ir::Const>,
    /// The variable is only another name for this place, and holds nothing itself.
    pub alias: Option<Rc<refs::Alias>>,
    /// The same for a place that is worked out already, in `point?.move()`.
    pub place: Option<ir::Expr>,
    /// A parameter that is the address of a variable of the caller.
    pub by_ref: bool,
}

/// The state of the function being checked.
pub(crate) struct FnCtx {
    /// `None` in a lambda whose result type is still being worked out.
    pub ret: Option<Ty>,
    /// The types it returned so far in that case.
    pub returns: Vec<Ty>,
    pub locals: Vec<ir::Local>,
    pub info: Vec<LocalInfo>,
    pub scopes: Vec<Vec<(Sym, LocalId)>>,
    /// The variables that the compiler made for chains such as `a.map(f).sum()`.
    pub chains: Vec<fused::Chain>,
    /// The expressions with `each`, and what has to run before the loop that is being made.
    pub eaches: Vec<fused::Each>,
    pub before_chain: Vec<ir::Stmt>,
    pub flow: Flow,
    /// All variables that were given a value so far, in the order of the source.
    pub assigned: Vec<LocalId>,
    pub targets: Vec<Target>,
    pub unsafe_depth: usize,
    /// This statement was already reported for not being in `unsafe` code.
    pub reported_unsafe: bool,
    /// A lambda also sees the variables of the function below it on the stack.
    pub is_lambda: bool,
    /// Only the sign of what it returns matters: `(a, b) -> a.size - b.size`.
    pub gives_order: bool,
    /// The class that is being constructed: its `final` fields get their values here.
    pub constructs: Option<ClassId>,
    /// In the arguments of `super(...)`, before the object is ready.
    pub before_super: bool,
    /// The variable whose first value is being worked out. A lambda there can call itself.
    pub initializing: Option<LocalId>,
    /// Variables of surrounding functions that are used here.
    pub captures: Vec<(CellId, LocalId)>,
}

/// The code that a function gets its body from.
#[derive(Clone)]
enum Origin {
    Function(TemplateId, Vec<Ty>),
    /// Field initialisers and `{ }` blocks of a class.
    Fields(ClassId),
    /// Static fields and `static { }` blocks of a class.
    Statics(ClassTemplateId),
    Global(GlobalId),
    /// Called like the function, but for an object whose class has other types.
    Bridge(FuncId, class::Member),
    /// Nothing left to do.
    Finished,
}

pub struct Checker<'a> {
    /// What an editor wants to know.
    ask: Option<Ask>,
    /// Elements like `list[i]` that the expression being checked changes in part.
    borrowed: Vec<refs::Borrowed>,
    /// The references that the code of a local class can use.
    class_aliases: HashMap<ClassTemplateId, Vec<(Sym, Rc<refs::Alias>)>>,
    /// Static fields and global variables that references stand for.
    anchored: HashMap<Sym, GlobalId>,
    pub sources: &'a SourceMap,
    pub diags: Vec<Diagnostic>,
    seen: HashSet<(Span, String)>,
    pub types: Types,
    pub(crate) files: Vec<FileScope>,
    pub(crate) class_templates: Vec<class::ClassTemplate>,
    pub(crate) classes: Vec<Class>,
    pub(crate) templates: Vec<Template>,
    pub funcs: Vec<ir::Func>,
    origins: Vec<Origin>,
    pub globals: Vec<ir::Global>,
    global_decls: Vec<statics::GlobalDecl>,
    pub inits: Vec<ir::Init>,
    cells: Vec<ir::Cell>,
    /// Where their variables are declared.
    cell_spans: Vec<Span>,
    /// The labels so far, and where they are.
    labels: Vec<(Sym, Span)>,
    queue: VecDeque<FuncId>,
    /// Functions that only code that was tried out has used.
    dormant: HashSet<FuncId>,
    /// Names that some class uses for several methods with the same number of parameters. With
    /// some type arguments, such methods may have the same parameters.
    twins: HashSet<Sym>,
    /// Whether the program has methods with the names `stream` and `iterator`.
    own_steps: Vec<Sym>,
    own_iterator: bool,
    /// The classes of which `input()` is reading the parts.
    inputs: Vec<ClassId>,
    /// How many pieces of code are being tried out, one inside the other.
    trials: u32,
    /// Mistakes in declarations, found while something was tried out.
    late_diags: Vec<Diagnostic>,
    /// Whether the program mentions JSON, and the names of all its classes.
    uses_json: bool,
    own_classes: HashSet<Sym>,
    /// Whether the class of an import is being looked for.
    in_import: bool,
    /// The file with `main`.
    main_file: u32,
    fns: Vec<FnCtx>,
    pub(crate) env: Env,
    /// While the parameters of a function are read, each `?` becomes a type parameter.
    wildcards: Option<Header>,
    next_target: u32,
    dispatch: class::Dispatch,
    /// The versions of default methods that structs have.
    default_methods: HashMap<(ClassId, TemplateId), TemplateId>,
    special: resolve::Special,
    bound_checks: Vec<resolve::BoundCheck>,
    /// Whether the type of the last value was partly guessed, for lack of a type it should have.
    is_guess: bool,
    /// Nothing uses the value of the call of `multithread` that is checked next.
    is_unused: bool,
    /// Whether the program is written in Eer, where exceptions have shorter names than in Java.
    has_short_names: bool,
    /// The next lambda compares two values, so it may return any number.
    is_order: bool,
    /// Whether `x -> x.age` can stand for a `Comparator`, because nothing else fits.
    allows_keys: bool,
    /// The type that the body of the next lambda should have if possible.
    body_want: Option<Ty>,
    /// The class that the result of the last call that was wrong would have had.
    failed: Option<ClassId>,
    misused: resolve::Misused,
    /// The type that was just resolved mentions a type parameter that stands for a wildcard.
    used_any: bool,
    shared_elems: HashSet<Ty>,
    libraries: BTreeSet<String>,
}

/// The checked program, ready for code generation.
pub struct Program {
    pub types: Types,
    pub classes: Vec<Class>,
    pub funcs: Vec<ir::Func>,
    pub globals: Vec<ir::Global>,
    pub inits: Vec<ir::Init>,
    pub cells: Vec<ir::Cell>,
    pub main: FuncId,
    /// The text that can be changed.
    pub string: Option<ClassId>,
    /// For each virtual method that is called: the version each class has.
    pub versions: HashMap<(ClassId, FuncId), FuncId>,
    /// Arrays with these elements may in fact be arrays of something more specific.
    pub shared_elems: HashSet<Ty>,
    /// Functions that the runtime calls.
    pub exported: Vec<FuncId>,
    /// Libraries that `@Link` names.
    pub libraries: BTreeSet<String>,
    /// The class with the methods of each type of array.
    pub array_classes: HashMap<Ty, ClassId>,
    /// The classes that each class with wildcards stands for.
    pub instances: HashMap<ClassId, HashSet<ClassId>>,
}

impl Program {
    /// The class whose methods a value of this type has.
    pub fn class_for(&self, ty: Ty) -> Option<ClassId> {
        self.types.class_of(ty).or_else(|| self.array_classes.get(&ty).copied())
    }
}

pub const NO_MAIN: &str = "this program has no `main` function";

/// Checks a program made of the given files. Those of the standard library come first and the
/// main file comes last.
pub fn check(
    sources: &SourceMap,
    modules: Vec<(u32, ast::Module)>,
) -> (Option<Program>, Vec<Diagnostic>) {
    let (program, diags, _) = check_and_ask(sources, modules, None);
    (program, diags)
}

/// Checks a program and answers a question about it on the way.
pub fn check_and_ask(
    sources: &SourceMap,
    modules: Vec<(u32, ast::Module)>,
    ask: Option<Ask>,
) -> (Option<Program>, Vec<Diagnostic>, Option<Ask>) {
    let mut c = Checker {
        ask,
        sources,
        diags: Vec::new(),
        seen: HashSet::new(),
        types: Types::new(),
        files: vec![FileScope::default()],
        class_templates: Vec::new(),
        classes: Vec::new(),
        templates: Vec::new(),
        funcs: Vec::new(),
        origins: Vec::new(),
        globals: Vec::new(),
        global_decls: Vec::new(),
        inits: Vec::new(),
        cells: Vec::new(),
        cell_spans: Vec::new(),
        labels: Vec::new(),
        queue: VecDeque::new(),
        dormant: HashSet::new(),
        twins: HashSet::new(),
        own_steps: Vec::new(),
        own_iterator: false,
        inputs: Vec::new(),
        trials: 0,
        late_diags: Vec::new(),
        uses_json: false,
        own_classes: HashSet::new(),
        in_import: false,
        main_file: modules.last().map_or(0, |m| m.0),
        fns: Vec::new(),
        env: Env::default(),
        wildcards: None,
        next_target: 0,
        dispatch: class::Dispatch::default(),
        default_methods: HashMap::new(),
        special: resolve::Special::default(),
        bound_checks: Vec::new(),
        is_guess: false,
        is_unused: false,
        has_short_names: false,
        is_order: false,
        allows_keys: false,
        body_want: None,
        failed: None,
        misused: resolve::Misused::default(),
        borrowed: Vec::new(),
        class_aliases: HashMap::new(),
        anchored: HashMap::new(),
        used_any: false,
        shared_elems: HashSet::new(),
        libraries: BTreeSet::new(),
    };
    c.find_json(&modules);
    for (file, module) in &modules {
        c.declare(*file, module);
    }
    c.shorten_exceptions();
    c.declare_near(&modules);
    c.find_special_classes();
    c.check_static_imports(&modules);
    c.note_imports(&modules);
    let exported = c.check_all();
    let main = c.find_main();
    c.drain_queue();
    c.finish_question();
    c.find_changes();
    for d in std::mem::take(&mut c.late_diags) {
        c.report(d);
    }
    let instances = c.find_instances();
    let failed = !c.diags.is_empty();
    let classes = c.classes.iter().enumerate();
    let array_classes = classes
        .filter(|(_, class)| c.types.elem(class.ty).is_some())
        .map(|(i, class)| (class.ty, ClassId(i as u32)))
        .collect();
    let program = match main {
        Some(main) if !failed => Some(Program {
            types: c.types,
            classes: c.classes,
            funcs: c.funcs,
            globals: c.globals,
            inits: c.inits,
            cells: c.cells,
            main,
            versions: c.dispatch.versions,
            string: c.special.string.map(|id| c.class_templates[id.0 as usize].raw),
            shared_elems: c.shared_elems,
            exported,
            libraries: c.libraries,
            array_classes,
            instances,
        }),
        _ => None,
    };
    (program, c.diags, c.ask)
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

    /// Reports a call that gives nothing, where its value is needed. Many expect that sorting and
    /// the like give the result, while they change what is there.
    pub(crate) fn no_value(&mut self, span: Span, msg: impl Into<String>) {
        const CHANGES: &str =
            "sort reverse shuffle fill append insert delete deleteCharAt clear setLength addFirst addLast";
        let mut d = Diagnostic::error(span, msg);
        let call = self.sources.text_of(span);
        let changed = call.split_once('(').and_then(|(name, rest)| match name.rsplit_once('.') {
            Some((what, name)) if !matches!(what, "Arrays" | "Collections") => Some((what, name)),
            other => Some((rest.split([',', ')']).next()?, other.map_or(name, |o| o.1))),
        });
        if let Some((what, name)) = changed {
            let is_name = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_');
            let is_place = what.split('.').all(is_name) && !what.starts_with(|c: char| c.is_numeric());
            if is_place && CHANGES.split(' ').any(|n| n == name) {
                d = d.help(format!("`{name}` changes `{what}` itself; write `{call};` before this, and then use `{what}`"));
            }
        }
        self.report(d);
    }

    pub(crate) fn cx(&mut self) -> &mut FnCtx {
        self.fns.last_mut().expect("inside a function")
    }

    /// Runs `f` as if at another place in the program.
    pub(crate) fn in_env<T>(&mut self, env: Env, f: impl FnOnce(&mut Self) -> T) -> T {
        let old = std::mem::replace(&mut self.env, env);
        let result = self.lasting(f);
        self.env = old;
        result
    }

    /// Runs `f`, which checks something that does not depend on the current code. Its mistakes
    /// count even if the current code is only tried out.
    fn lasting<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        if self.trials == 0 {
            return f(self);
        }
        let diags = std::mem::take(&mut self.diags);
        let result = f(self);
        let new = std::mem::replace(&mut self.diags, diags);
        self.late_diags.extend(new);
        result
    }

    fn find_instances(&mut self) -> HashMap<ClassId, HashSet<ClassId>> {
        let mut found = HashMap::new();
        let count = self.classes.len();
        for of in (0..count).map(|i| ClassId(i as u32)) {
            if !self.class(of).has_any || self.types.is_open(self.class(of).ty) {
                continue;
            }
            let mut all = HashSet::new();
            for c in (0..count).map(|i| ClassId(i as u32)) {
                let class = self.class(c);
                if !class.supertypes().is_empty() && !self.types.is_open(class.ty) && self.is_subclass(c, of) {
                    all.insert(c);
                }
            }
            found.insert(of, all);
        }
        found
    }

    // ----- declarations -----

    /// Notes what every file imports.
    fn declare_near(&mut self, modules: &[(u32, ast::Module)]) {
        let programs = modules.iter().filter(|m| !self.sources.file(m.0).is_std);
        let index: HashMap<u32, usize> = programs.clone().enumerate().map(|(i, m)| (m.0, i + 1)).collect();
        for (file, module) in programs {
            let scope = &mut self.files[index[file]];
            scope.near = module.near.iter().filter_map(|n| index.get(n).copied()).collect();
            for import in &module.imports {
                let Some((last, path)) = import.path.split_last() else { continue };
                let list = if import.is_static { &mut scope.static_imports } else { &mut scope.imports };
                list.push((path.to_vec(), *last));
            }
        }
    }

    /// Reports static imports of members that do not exist.
    fn check_static_imports(&mut self, modules: &[(u32, ast::Module)]) {
        let programs = modules.iter().filter(|m| !self.sources.file(m.0).is_std);
        for (i, (_, module)) in programs.enumerate() {
            self.env = Env { file: i + 1, ..Env::default() };
            for import in module.imports.iter().filter(|i| i.is_static) {
                let Some((last, path)) = import.path.split_last() else { continue };
                let name = path.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(".");
                let Some(class) = self.imported_class(path) else {
                    self.error(import.span, format!("there is no class `{name}`"));
                    continue;
                };
                let is_known = last.as_str() == "*"
                    || self.find_static(class, *last).is_some()
                    || !self.static_methods(class, *last).is_empty()
                    || self.nested_type(class, *last).is_some();
                if !is_known {
                    self.error(import.span, format!("`{name}` has no static member `{last}`"));
                }
            }
        }
        self.env = Env::default();
    }

    fn declare(&mut self, file: u32, module: &ast::Module) {
        let index = if self.sources.file(file).is_std {
            STD
        } else {
            self.own_steps.extend(&module.own_steps);
            self.own_iterator |= module.own_iterator;
            self.files.push(FileScope { is_java: self.sources.file(file).is_java(), ..FileScope::default() });
            self.files.len() - 1
        };
        let env = Env { file: index, ..Env::default() };
        for c in &module.classes {
            let id = self.declare_class(c, env.clone());
            if let Some(first) = self.files[index].classes.insert(c.name, id) {
                let first = self.class_templates[first.0 as usize].ast.name_span;
                self.already_declared(c.name, c.name_span, first);
            }
        }
        for f in &module.funcs {
            let id = self.add_template(f.clone(), env.clone(), None, true);
            self.files[index].funcs.entry(f.name).or_default().push(id);
        }
        for g in &module.globals {
            let id = self.declare_global(statics::Value::Field(g.clone()), env.clone(), None);
            if let Some(first) = self.files[index].globals.insert(g.name, id) {
                self.already_declared(g.name, g.name_span, self.globals[first.0 as usize].span);
            }
        }
    }

    pub(crate) fn already_declared(&mut self, name: Sym, span: Span, first: Span) {
        self.report(
            Diagnostic::error(span, format!("`{name}` is already declared"))
                .note(first, "the first declaration is here"),
        );
    }

    pub(crate) fn add_template(
        &mut self,
        ast: Rc<ast::FuncDecl>,
        env: Env,
        owner: Option<ClassId>,
        is_static: bool,
    ) -> TemplateId {
        let insts = HashMap::new();
        self.templates.push(Template { ast, env, owner, is_static, sig: None, insts });
        TemplateId(self.templates.len() as u32 - 1)
    }

    pub(crate) fn template(&self, id: TemplateId) -> &Template {
        &self.templates[id.0 as usize]
    }

    /// Checks everything the program declares, whether or not it is used. The standard library
    /// is only checked where it is used. Returns the functions that the runtime calls.
    fn check_all(&mut self) -> Vec<FuncId> {
        // Every program has text, and the runtime makes it too.
        self.mark_live(ClassId::STRING);
        for i in 0..self.class_templates.len() {
            let t = &self.class_templates[i];
            if t.ast.methods.iter().any(|m| m.mods.attr("Export").is_some()) {
                self.members(t.raw);
            }
        }
        let mut exported = Vec::new();
        for i in 0..self.templates.len() {
            let mods = &self.templates[i].ast.mods;
            if mods.attr("Export").is_some() && mods.attr("With").is_none() {
                exported.push(self.instance(TemplateId(i as u32), Vec::new()));
            }
        }
        for i in 0..self.globals.len() {
            if self.global_decls[i].env.file != STD {
                self.use_global(GlobalId(i as u32));
            }
        }
        for i in 0..self.class_templates.len() {
            if self.class_templates[i].env.file != STD {
                self.check_class_template(ClassTemplateId(i as u32));
            }
        }
        for i in 0..self.templates.len() {
            let t = &self.templates[i];
            if t.env.file == STD || t.owner.is_some() {
                continue;
            }
            let id = TemplateId(i as u32);
            let same_name = self.files[t.env.file].funcs[&t.ast.name].clone();
            self.check_duplicates(id, &same_name);
            if self.signature(id).fallbacks.is_empty() {
                self.instance(id, Vec::new());
            }
        }
        self.drain_queue();
        // `@With("f")`: only needed if the program uses `f`.
        for i in 0..self.templates.len() {
            let t = &self.templates[i];
            let Some(other) = t.ast.mods.text("With").map(Sym::new) else { continue };
            let is_other = |o: &Template| o.owner == t.owner && o.ast.name == other;
            if self.templates.iter().any(|o| is_other(o) && !o.insts.is_empty()) {
                exported.push(self.instance(TemplateId(i as u32), Vec::new()));
            }
        }
        self.drain_queue();
        exported
    }

    fn drain_queue(&mut self) {
        loop {
            // Code that got the wrong type arguments is not worth checking, so these come first.
            while let Some(check) = self.bound_checks.pop() {
                self.check_bounds(check);
            }
            let Some(f) = self.queue.pop_front() else { return };
            self.check_body(f);
        }
    }

    /// Two functions may share a name only if their parameters differ.
    fn check_duplicates(&mut self, id: TemplateId, same_name: &[TemplateId]) {
        let ast = self.template(id).ast.clone();
        let sig = self.signature(id);
        for &other in same_name.iter().take_while(|o| **o != id) {
            // `<T extends Comparable<T>>` and `<T>` may differ in nothing else.
            let theirs = self.template(other).ast.clone();
            if self.signature(other).params == sig.params && synth::same_bounds(&ast, &theirs) {
                let first = self.template(other).ast.name_span;
                let msg = format!("`{}` is already declared with these parameters", ast.name);
                self.report(
                    Diagnostic::error(ast.name_span, msg).note(first, "the first declaration is here"),
                );
                return;
            }
        }
    }

    /// Finds where the program starts: a function `main`, or Java's `main` in a class.
    fn find_main(&mut self) -> Option<FuncId> {
        let name = Sym::new("main");
        let file = self.files.len() - 1;
        let mut found = self.files[file].funcs.get(&name).cloned().unwrap_or_default();
        for i in 0..self.class_templates.len() {
            let t = &self.class_templates[i];
            if !found.is_empty() {
                break;
            }
            if t.env.file == file && t.env.class.is_none() && !t.is_local {
                let methods = self.members(t.raw).methods.clone();
                found.extend(methods.into_iter().filter(|m| {
                    let t = self.template(*m);
                    t.ast.name == name && t.is_static
                }));
            }
        }
        let Some(&id) = found.first() else {
            let span = Span::new(self.main_file, 0, 0);
            let names: Vec<Sym> = self.files[file].funcs.keys().copied().collect();
            let other = names.iter().find(|n| n.as_str().eq_ignore_ascii_case("main"));
            let classes: Vec<ClassTemplateId> = self.files[file].classes.values().copied().collect();
            let class = classes.into_iter().map(|c| self.class_templates[c.0 as usize].ast.clone()).find(|ast| {
                ast.methods.iter().any(|m| m.name == name)
            });
            let help = match (other, class) {
                (Some(other), _) => format!("`{other}` has to be called `main`, with small letters"),
                (_, Some(class)) => format!("`main` stands on its own, outside of `{}`", class.name),
                _ => "add one: `void main() { ... }`".to_string(),
            };
            self.report(Diagnostic::error(span, NO_MAIN).help(help));
            return None;
        };
        let sig = self.signature(id);
        let span = self.template(id).ast.name_span;
        let args = self.types.array(Ty::STRING);
        if !(sig.params.is_empty() || sig.params == [args]) {
            self.report(
                Diagnostic::error(span, "`main` cannot take these parameters")
                    .help("write `void main()` or `void main(String[] args)`"),
            );
        }
        if sig.ret != Ty::VOID && sig.ret != Ty::INT {
            self.report(
                Diagnostic::error(span, "`main` must return `void` or `int`")
                    .help("an `int` becomes the exit code of the program"),
            );
        }
        Some(self.instance(id, Vec::new()))
    }

    // ----- functions -----

    /// The types in a function's header.
    pub(crate) fn signature(&mut self, id: TemplateId) -> Rc<Sig> {
        let t = self.template(id);
        if let Some(sig) = &t.sig {
            return sig.clone();
        }
        let ast = t.ast.clone();
        let mut env = t.env.clone();
        // `new Box<>(5)`: the constructor also has to find out what the class's own types are.
        let mut fallbacks = t.owner.map_or(Vec::new(), |owner| vec![Ty::OBJECT; self.open_args(owner)]);
        let first = fallbacks.len();
        for (i, p) in ast.type_params.iter().enumerate() {
            env.declare(p.name, p.span, TypeName::Param(self.types.infer(first + i)));
            fallbacks.push(Ty::OBJECT);
        }
        let declared = fallbacks.len();
        let outer_wildcards = self.wildcards.replace(Header { fallbacks, relations: Vec::new() });
        let (params, ret, variadic) = self.in_env(env, |c| {
            for (i, p) in ast.type_params.iter().enumerate() {
                if let Some(bound) = p.bounds.first() {
                    let bound = c.resolve_type(bound);
                    let is_open = c.types.is_open(bound);
                    let header = c.wildcards.as_mut().unwrap();
                    if is_open {
                        header.relations.push(Relation { param: first + i, is_super: false, of: bound });
                    } else if !bound.is_error() {
                        header.fallbacks[first + i] = bound;
                    }
                }
            }
            let mut params = Vec::new();
            let mut variadic = false;
            for p in &ast.params {
                variadic |= p.variadic;
                if let Some(ty) = &p.ty {
                    let ty = c.resolve_value_type(ty);
                    params.push(if p.variadic && !ty.is_error() { c.types.array(ty) } else { ty });
                }
            }
            let wildcards = c.wildcards.take();
            let ret = ast.ret.as_ref().map_or(Ty::VOID, |t| c.resolve_type(t));
            c.wildcards = wildcards;
            (params, ret, variadic)
        });
        let Header { fallbacks, relations } =
            std::mem::replace(&mut self.wildcards, outer_wildcards).unwrap();
        let sig = Rc::new(Sig { params, ret, variadic, fallbacks, relations, declared });
        self.templates[id.0 as usize].sig = Some(sig.clone());
        sig
    }

    /// How many type parameters a class leaves open. They are numbered from 0.
    pub(crate) fn open_args(&self, c: ClassId) -> usize {
        self.class(c).args.iter().map(|a| self.types.open_count(*a)).max().unwrap_or(0)
    }

    /// The compiled form of a function for the given type arguments. Its body is checked later.
    pub(crate) fn instance(&mut self, id: TemplateId, args: Vec<Ty>) -> FuncId {
        if let Some(&f) = self.template(id).insts.get(&args) {
            if self.dormant.remove(&f) {
                self.queue.push_back(f);
            }
            return f;
        }
        let sig = self.signature(id);
        let bound: Vec<Option<Ty>> = args.iter().copied().map(Some).collect();
        let mut params: Vec<Ty> = sig.params.iter().map(|p| self.subst(*p, &bound)).collect();
        let ret = self.subst(sig.ret, &bound);
        let t = self.template(id);
        let (ast, owner, is_static) = (t.ast.clone(), t.owner, t.is_static);
        let is_std = t.env.file == STD;
        let name = self.full_name(id);
        for (ty, p) in params.iter_mut().zip(&ast.params) {
            if p.by_ref {
                *ty = self.types.ptr(*ty, false);
            }
        }
        if let (Some(owner), false) = (owner, is_static) {
            params.insert(0, self.this_type(owner));
        }
        let symbol = |attr: &str| ast.mods.text(attr).map(String::from);
        let linkage = if let Some(name) = symbol("Export") {
            ir::Linkage::Exported(name)
        } else if !ast.mods.is_native || (!is_static && owner.is_some_and(|c| self.class(c).has_any)) {
            ir::Linkage::Eer
        } else if is_std {
            let default = || format!("eer_{}", name.replace('.', "_"));
            ir::Linkage::Runtime(symbol("Symbol").unwrap_or_else(default))
        } else {
            if let Some(library) = symbol("Link") {
                let is_name = |c: char| c.is_ascii_alphanumeric() || "_+.".contains(c);
                if library.is_empty() || !library.chars().all(is_name) {
                    self.error(ast.name_span, format!("`{library}` is not the name of a library"));
                } else {
                    self.libraries.insert(library);
                }
            }
            ir::Linkage::C(symbol("Symbol").unwrap_or_else(|| ast.name.to_string()))
        };
        let in_interface = owner.is_some_and(|c| self.class(c).kind == ClassKind::Interface);
        let is_abstract = ast.mods.is_abstract || (in_interface && !ast.mods.is_static);
        if ast.body.is_none() && !ast.mods.is_native && !is_abstract {
            self.report(
                Diagnostic::error(ast.name_span, format!("`{}` has no body", ast.name))
                    .help("add one in braces, or mark the function `native` if it is written in C"),
            );
        }
        if let (Some(body), true) = (&ast.body, ast.mods.is_native) {
            self.error(body.span, "a `native` function has no body");
        }
        // Calling one of these makes sure that the static fields of the class are ready.
        let starts = is_static || ast.kind == ast::FuncKind::Constructor;
        let class = owner.map(|c| self.class(c).template);
        let class_init = class.filter(|_| starts).and_then(|c| self.class_init(c));
        let func = self.add_func(
            ir::Func {
                name,
                linkage,
                params,
                has_this: owner.is_some() && !is_static,
                changes_this: false,
                c_variadic: sig.variadic && ast.mods.is_native,
                ret,
                body: None,
                span: ast.name_span,
                is_std,
                inline: ast.mods.attr("Inline").is_some(),
                // An object of a class that implements an interface does not set its fields.
                class: class.filter(|_| starts || !in_interface).map(|c| c.0),
                class_init,
                has_effects: ast.mods.is_native && ast.mods.attr("Pure").is_none(),
            },
            Origin::Function(id, args.clone()),
        );
        self.templates[id.0 as usize].insts.insert(args, func);
        func
    }

    fn add_func(&mut self, func: ir::Func, origin: Origin) -> FuncId {
        let id = FuncId(self.funcs.len() as u32);
        self.funcs.push(func);
        self.origins.push(origin);
        self.queue.push_back(id);
        id
    }

    /// `Dog.speak`, for stack traces and messages.
    fn full_name(&self, id: TemplateId) -> String {
        let t = self.template(id);
        match t.owner {
            Some(c) => {
                let class = &self.class_template(c).name;
                if t.ast.kind == ast::FuncKind::Constructor {
                    format!("{class}.new")
                } else {
                    format!("{class}.{}", t.ast.name)
                }
            }
            None => t.ast.name.to_string(),
        }
    }

    fn check_body(&mut self, func: FuncId) {
        match std::mem::replace(&mut self.origins[func.0 as usize], Origin::Finished) {
            Origin::Function(id, args) => {
                let t = self.template(id);
                let owner = t.owner;
                // Objects have a class without wildcards, and that is where the code is.
                if !t.is_static && owner.is_some_and(|c| self.class(c).has_any) {
                    return;
                }
                if owner.is_none_or(|c| !self.misused.classes.contains(&c)) {
                    let call = (id, args);
                    if !self.misused.funcs.contains(&call) {
                        self.check_function(func, id, &call.1);
                    }
                }
            }
            Origin::Fields(class) => self.check_field_inits(func, class),
            Origin::Statics(class) => self.check_statics(func, class),
            Origin::Global(global) => self.check_global_init(func, global),
            Origin::Bridge(f, member) => self.check_bridge(func, f, member),
            Origin::Finished => {}
        }
    }

    fn check_function(&mut self, func: FuncId, id: TemplateId, args: &[Ty]) {
        let t = self.template(id);
        let (ast, owner, is_static) = (t.ast.clone(), t.owner, t.is_static);
        let Some(mut body) = ast.body.clone() else { return };
        let mut env = t.env.clone();
        for (p, ty) in ast.type_params.iter().zip(args) {
            env.declare(p.name, p.span, TypeName::Param(*ty));
        }
        if Some(id) == self.special.make_json {
            body = self.reader_body(args[0], &mut env);
        }
        let body = &body;
        let types = self.funcs[func.0 as usize].params.clone();
        let ret = self.funcs[func.0 as usize].ret;
        let mut params = Vec::new();
        let is_constructor = ast.kind == ast::FuncKind::Constructor;
        let ir_body = self.in_env(env, |c| {
            c.enter(Some(ret));
            if is_constructor {
                c.cx().constructs = owner;
            }
            if ast.mods.is_unsafe {
                c.cx().unsafe_depth += 1;
            }
            let mut types = types.into_iter();
            if !is_static && owner.is_some() {
                params.push(c.declare_this(types.next().unwrap()));
            }
            for (p, ty) in ast.params.iter().zip(types) {
                let id = c.declare_local(p.name, ty, p.is_final, p.span);
                c.cx().info[id.0 as usize].by_ref = p.by_ref;
                params.push(id);
            }
            // A function's body shares the scope of its parameters, as in Java.
            let code = if is_constructor {
                c.constructor_body(owner.unwrap(), &ast, body)
            } else if ast.mods.is_synchronized {
                let this = call::node(ast::ExprKind::This, ast.name_span);
                let kind = c.synchronized((!is_static).then_some(&this), body, ast.name_span);
                vec![ir::Stmt { kind, span: body.span }]
            } else {
                c.stmts(&body.stmts)
            };
            if c.cx().flow.live && ret != Ty::VOID && !ret.is_error() {
                c.missing_return(ret, &format!("`{}`", ast.name), body.span);
            }
            c.leave(params, code)
        });
        self.funcs[func.0 as usize].body = Some(ir_body);
    }

    pub(crate) fn missing_return(&mut self, ret: Ty, what: &str, body: Span) {
        let end = Span { lo: body.hi.saturating_sub(1), ..body };
        let msg = format!("{what} can end without returning a value");
        let ret = self.show(ret);
        self.report(
            Diagnostic::error(end, msg)
                .help(format!("every path must return a value of type `{ret}`")),
        );
    }

    /// Starts checking the code of a function or initialiser.
    pub(crate) fn enter(&mut self, ret: Option<Ty>) {
        self.fns.push(FnCtx {
            ret,
            returns: Vec::new(),
            locals: Vec::new(),
            info: Vec::new(),
            scopes: vec![Vec::new()],
            chains: Vec::new(),
            eaches: Vec::new(),
            before_chain: Vec::new(),
            flow: Flow::start(),
            assigned: Vec::new(),
            targets: Vec::new(),
            unsafe_depth: 0,
            reported_unsafe: false,
            is_lambda: false,
            gives_order: false,
            constructs: None,
            before_super: false,
            initializing: None,
            captures: Vec::new(),
        });
    }

    /// Finishes the function that `enter` started.
    pub(crate) fn leave(&mut self, params: Vec<LocalId>, code: Vec<ir::Stmt>) -> ir::Body {
        let cx = self.fns.pop().unwrap();
        let captures = match self.env.class {
            // The methods of a local class find each variable where the class keeps it.
            Some(class) if !cx.is_lambda => {
                let stored = &self.class(class).captures;
                let slot = |cell| stored.iter().position(|v| v.cell == cell).unwrap();
                cx.captures.iter().map(|&(cell, local)| ir::Capture { local, slot: slot(cell) }).collect()
            }
            _ => {
                let locals = cx.captures.iter().enumerate();
                locals.map(|(slot, &(_, local))| ir::Capture { local, slot }).collect()
            }
        };
        ir::Body { locals: cx.locals, params, captures, code }
    }

    // ----- names for messages -----

    /// How a type is written in Eer.
    pub fn show(&self, t: Ty) -> String {
        if let Some(name) = t.prim_name() {
            return name.to_string();
        }
        match self.types.kind(t) {
            TyKind::Class(c) | TyKind::Struct(c) => self.show_class(*c),
            TyKind::Boxed(s) if self.big_number(*s) == Some(Big::Int) => "BigInt".into(),
            TyKind::Boxed(s) if self.big_number(*s) == Some(Big::Decimal) => "Decimal".into(),
            TyKind::Boxed(t) | TyKind::Nullable(t) if !self.files[self.env.file].is_java => format!("{}?", self.show(*t)),
            TyKind::Boxed(s) if self.types.is_struct(*s) => format!("Nullable<{}>", self.show(*s)),
            TyKind::Boxed(p) => wrapper_name(*p).to_string(),
            TyKind::Nullable(t) => self.show(*t),
            TyKind::Array(e) => match self.show(*e) {
                e if e.contains("->") => format!("({e})[]"),
                e => format!("{e}[]"),
            },
            TyKind::Ptr(e, volatile) => {
                format!("{}{}*", if *volatile { "volatile " } else { "" }, self.show(*e))
            }
            TyKind::Fixed(e, n) => format!("{}[{n}]", self.show(*e)),
            TyKind::Any { bound: Ty::OBJECT, is_super: false } => "?".into(),
            TyKind::Any { bound, is_super } => {
                let word = if *is_super { "super" } else { "extends" };
                format!("? {word} {}", self.show(*bound))
            }
            _ => "?".into(),
        }
    }

    /// The name of a class, for people: `Tree<Integer>.Node`.
    fn show_class(&self, c: ClassId) -> String {
        let class = self.class(c);
        if let (Some(outer), true) = (class.outer, self.class_template(c).is_inner) {
            let is_generic = !self.class(outer).args.is_empty();
            let own = class.name.strip_prefix(&self.class_template(outer).name).filter(|n| n.starts_with('.'));
            if let (Some(own), true) = (own, is_generic) {
                return self.show_class(outer) + own;
            }
        }
        class.name.clone()
    }

    pub fn show_all(&self, types: &[Ty]) -> String {
        types.iter().map(|t| self.show(*t)).collect::<Vec<_>>().join(", ")
    }
}

/// The class that stands for a primitive type where an object is needed.
pub(crate) fn wrapper_name(prim: Ty) -> &'static str {
    match prim {
        Ty::BOOL => "Boolean",
        Ty::CHAR => "Character",
        Ty::BYTE => "Byte",
        Ty::SHORT => "Short",
        Ty::INT => "Integer",
        Ty::LONG => "Long",
        Ty::UBYTE => "UByte",
        Ty::USHORT => "UShort",
        Ty::UINT => "UInt",
        Ty::ULONG => "ULong",
        Ty::FLOAT => "Float",
        _ => "Double",
    }
}

pub(crate) const PRIMITIVES: [Ty; 12] = [
    Ty::BOOL,
    Ty::CHAR,
    Ty::BYTE,
    Ty::SHORT,
    Ty::INT,
    Ty::LONG,
    Ty::UBYTE,
    Ty::USHORT,
    Ty::UINT,
    Ty::ULONG,
    Ty::FLOAT,
    Ty::DOUBLE,
];
