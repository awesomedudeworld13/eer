//! The steps from the command line to a running program.

use crate::build::{self, Options};
use crate::check::{self, Ask, Program};
use crate::diag::{self, Diagnostic};
use crate::editor::{Kind, Request};
use crate::uses;
use crate::source::{SourceMap, Span, Sym};
use crate::lexer::{self, Kw, Tok, Token, P};
use crate::{ast, codegen, parser};
use std::collections::{HashMap, HashSet};
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Run,
    Build,
    Check,
    EmitC,
    /// Runs a program that an editor watches.
    Debug,
}

#[derive(Debug)]
pub struct Command {
    action: Action,
    file: PathBuf,
    /// Arguments for the program itself.
    args: Vec<String>,
    output: Option<PathBuf>,
    options: Options,
    /// Prints mistakes in a form for editors.
    json: bool,
    /// The text of the file comes from the standard input, because it is not saved yet.
    stdin: bool,
    /// Answers this question of an editor instead of looking for mistakes.
    ask: Option<Request>,
    /// The folder with all files that may belong together.
    root: Option<PathBuf>,
    /// Where the editor waits for the program to debug.
    socket: Option<PathBuf>,
}

impl Command {
    /// Reads the command line. An empty error message asks for the help text.
    pub fn parse(args: &[String]) -> Result<Command, String> {
        let mut args = args.iter().peekable();
        let action = match args.peek().map(|s| s.as_str()) {
            None | Some("-h" | "--help" | "help") => return Err(String::new()),
            Some("-V" | "--version") => {
                let commit = option_env!("EER_COMMIT").filter(|c| !c.is_empty()).map_or(String::new(), |c| format!(" ({c})"));
                println!("eer {}{commit}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            Some("run") => Some(Action::Run),
            Some("build") => Some(Action::Build),
            Some("check") => Some(Action::Check),
            Some("emit-c") => Some(Action::EmitC),
            Some("debug") => Some(Action::Debug),
            _ => None,
        };
        if action.is_some() {
            args.next();
        }
        let action = action.unwrap_or(Action::Run);
        let mut options = Options { native: action == Action::Run, ..Options::default() };
        let mut file: Option<PathBuf> = None;
        let (mut output, mut socket) = (None, None);
        if action == Action::Debug {
            (options.debug, options.level) = (true, 1);
        }
        let (mut json, mut stdin, mut ask, mut root) = (false, false, None, None);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-o" => {
                    output = Some(PathBuf::from(args.next().ok_or("`-o` needs a file name")?));
                }
                "-O0" | "-O1" | "-O2" | "-O3" => options.level = arg.as_bytes()[2] - b'0',
                "--native" => options.native = true,
                "--json" if action == Action::Check => json = true,
                "--stdin" if action == Action::Check => stdin = true,
                "--socket" if action == Action::Debug => {
                    socket = Some(PathBuf::from(args.next().ok_or("`--socket` needs a path")?));
                }
                "--ask" if action == Action::Check => {
                    let question = args.next().and_then(|a| Request::parse(a));
                    ask = Some(question.ok_or("`--ask` needs a question like `suggest:3:10`")?);
                }
                "--root" if action == Action::Check => {
                    root = Some(PathBuf::from(args.next().ok_or("`--root` needs a folder")?));
                }
                "-h" | "--help" => return Err(String::new()),
                _ if arg.starts_with('-') => return Err(format!("there is no option `{arg}`")),
                _ => {
                    if file.is_some() {
                        return Err(format!("only one file can be compiled at a time, not `{arg}` too"));
                    }
                    file = Some(PathBuf::from(arg));
                    // Everything after the file belongs to the program.
                    if matches!(action, Action::Run | Action::Debug) {
                        break;
                    }
                }
            }
        }
        if action == Action::Debug && socket.is_none() {
            return Err("`eer debug` needs an editor that waits at `--socket <path>`".into());
        }
        let Some(file) = file else { return Err("which file?".into()) };
        if !file.exists() && file.extension().is_none() {
            return Err(format!("there is no command or file `{}`", file.display()));
        }
        Ok(Command { action, file, args: args.cloned().collect(), output, options, json, stdin, ask, root, socket })
    }

    pub fn run(self) -> ExitCode {
        let mut text = None;
        if self.stdin {
            let mut typed = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut typed) {
                return fail(&format!("cannot read the standard input: {e}"));
            }
            text = Some(typed);
        }
        if let Some(request) = &self.ask {
            return match answer(&self.file, text, request, self.root.as_deref()) {
                Ok(answer) => {
                    println!("{answer}");
                    ExitCode::SUCCESS
                }
                Err(message) => fail(&message),
            };
        }
        // If the program cannot be compiled, the editor learns that from the end of the connection.
        let mut connection = None;
        if let Some(path) = &self.socket {
            match build::connect(path) {
                Ok(stream) => connection = Some(stream),
                Err(e) => return fail(&format!("cannot connect to `{}`: {e}", path.display())),
            }
        }
        let (sources, program, mut diags) = match compile(&self.file, text) {
            Ok(result) => result,
            Err(message) => return fail(&message),
        };
        if self.json {
            // It may be one of the other files of a program.
            diags.retain(|d| d.message != check::NO_MAIN);
            println!("{}", diag::json(&sources, &diags));
            return if diags.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
        }
        let ok = report(&sources, &diags);
        let Some(mut program) = program.filter(|_| ok) else { return ExitCode::FAILURE };
        if self.action == Action::Check {
            return ExitCode::SUCCESS;
        }
        match self.options.debug {
            true => codegen::debug::prepare(&mut program),
            false => codegen::debug::leave_out(&mut program),
        }
        let code = codegen::generate(&program, &sources, self.options.debug);
        if self.action == Action::EmitC {
            let _ = std::io::stdout().write_all(code.as_bytes());
            return ExitCode::SUCCESS;
        }
        let binary = match build::binary(&code, &self.options) {
            Ok(path) => path,
            Err(message) => return fail(&message),
        };
        if matches!(self.action, Action::Run | Action::Debug) {
            if let Some(connection) = connection {
                build::pass_on(connection);
            }
            return build::execute(&binary, &self.args);
        }
        let mut output = self.output.unwrap_or_else(|| {
            let stem = self.file.file_stem().unwrap_or(self.file.as_os_str());
            PathBuf::from(stem)
        });
        // Windows only runs files with this ending.
        if binary.extension().is_some_and(|e| e == "exe") && output.extension().is_none_or(|e| e != "exe") {
            output.as_mut_os_string().push(".exe");
        }
        match std::fs::copy(&binary, &output) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => fail(&format!("cannot write `{}`: {e}", output.display())),
        }
    }
}

fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::FAILURE
}

/// Prints all mistakes and returns true if there are none.
fn report(sources: &SourceMap, diags: &[Diagnostic]) -> bool {
    let color = std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    const MOST: usize = 20;
    for d in diags.iter().take(MOST) {
        eprintln!("{}", diag::render(sources, d, color));
    }
    if diags.len() > MOST {
        eprintln!("... and {} more", diags.len() - MOST);
    }
    match diags.len() {
        0 => {}
        1 => eprintln!("1 error"),
        n => eprintln!("{n} errors"),
    }
    diags.is_empty()
}

/// The standard library, which is part of the compiler.
const STD: &[(&str, &str)] = &[
    ("std/lang.eer", include_str!("../std/lang.eer")),
    ("std/inspector.eer", include_str!("../std/inspector.eer")),
    ("std/input.eer", include_str!("../std/input.eer")),
    ("std/bigint.eer", include_str!("../std/bigint.eer")),
    ("std/decimal.eer", include_str!("../std/decimal.eer")),
    ("std/concurrent.eer", include_str!("../std/concurrent.eer")),
    ("std/dual.eer", include_str!("../std/dual.eer")),
    ("std/exceptions.eer", include_str!("../std/exceptions.eer")),
    ("std/search.eer", include_str!("../std/search.eer")),
    ("std/grid.eer", include_str!("../std/grid.eer")),
    ("std/memo.eer", include_str!("../std/memo.eer")),
    ("std/functions.eer", include_str!("../std/functions.eer")),
    ("std/collections.eer", include_str!("../std/collections.eer")),
    ("std/trees.eer", include_str!("../std/trees.eer")),
    ("std/arrays.eer", include_str!("../std/arrays.eer")),
    ("std/files.eer", include_str!("../std/files.eer")),
    ("std/format.eer", include_str!("../std/format.eer")),
    ("std/futures.eer", include_str!("../std/futures.eer")),
    ("std/time.eer", include_str!("../std/time.eer")),
    ("std/tools.eer", include_str!("../std/tools.eer")),
    ("std/json.eer", include_str!("../std/json.eer")),
    ("std/web.eer", include_str!("../std/web.eer")),
    ("std/web_server.eer", include_str!("../std/web_server.eer")),
    ("std/globals.eer", include_str!("../std/globals.eer")),
    ("std/hardware.eer", include_str!("../std/hardware.eer")),
    ("std/ml_data.eer", include_str!("../std/ml_data.eer")),
    ("std/ml_numeric.eer", include_str!("../std/ml_numeric.eer")),
    ("std/ml_store.eer", include_str!("../std/ml_store.eer")),
    ("std/ml_model.eer", include_str!("../std/ml_model.eer")),
    ("std/ml_trees.eer", include_str!("../std/ml_trees.eer")),
    ("std/ml_models.eer", include_str!("../std/ml_models.eer")),
    ("std/more_collections.eer", include_str!("../std/more_collections.eer")),
    ("std/optional.eer", include_str!("../std/optional.eer")),
    ("std/random.eer", include_str!("../std/random.eer")),
    ("std/regex.eer", include_str!("../std/regex.eer")),
    ("std/streams.eer", include_str!("../std/streams.eer")),
    ("std/text.eer", include_str!("../std/text.eer")),
    ("std/threads.eer", include_str!("../std/threads.eer")),
];

/// The files of a program, in the order in which they have to be checked.
#[derive(Default)]
pub struct Files {
    pub sources: SourceMap,
    pub modules: Vec<(u32, ast::Module)>,
    pub diags: Vec<Diagnostic>,
    /// The folder of the main file.
    start: PathBuf,
    /// What is not saved yet.
    changed: Changed,
    /// The files that were loaded, by their full paths.
    pub seen: HashMap<PathBuf, u32>,
    /// The files in every folder that was looked at: names without the ending, and paths.
    folders: HashMap<PathBuf, Vec<(Sym, PathBuf)>>,
}

/// Reads and checks a program and the files that it needs.
fn compile(file: &Path, typed: Option<String>) -> Result<(SourceMap, Option<Program>, Vec<Diagnostic>), String> {
    let Files { sources, modules, mut diags, .. } = read(file, typed)?;
    let mut program = None;
    if diags.is_empty() {
        (program, diags) = check::check(&sources, modules);
    }
    Ok((sources, program, diags))
}

/// What to read instead of the files, as they will be after a change.
#[derive(Default, Clone)]
pub struct Changed {
    /// By their full paths.
    pub texts: HashMap<PathBuf, String>,
    /// Files that will have other names: the full paths now and then.
    pub names: Vec<(PathBuf, PathBuf)>,
}

impl Changed {
    /// The full path that a file has now, or nothing if there is none any more.
    fn path_of(&self, path: &Path) -> Option<PathBuf> {
        let full = full_path(path);
        match self.names.iter().find(|(_, new)| *new == full) {
            Some((old, _)) => Some(old.clone()),
            None => (!self.names.iter().any(|(old, _)| *old == full)).then_some(full),
        }
    }
}

/// A path for messages and traces, which show it in the same way everywhere.
pub fn shown(path: &Path) -> String {
    let text = path.display().to_string();
    if cfg!(windows) { text.replace('\\', "/") } else { text }
}

/// The full path of a file, which does not have to be there.
pub fn full_path(path: &Path) -> PathBuf {
    let full = path.canonicalize().unwrap_or_else(|_| {
        let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let folder = folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf());
        folder.join(path.file_name().unwrap_or_default())
    });
    // Windows returns `\\?\C:\folder`, but no other program writes it like that.
    match full.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(short) if short.get(1..2) == Some(":") => PathBuf::from(short),
        _ => full,
    }
}

/// Finds out for an editor what it wants to know about a program that may be full of mistakes.
fn answer(file: &Path, typed: Option<String>, request: &Request, root: Option<&Path>) -> Result<String, String> {
    let text = match typed {
        Some(text) => text,
        None => std::fs::read_to_string(file).map_err(|e| format!("cannot read `{}`: {e}", file.display()))?,
    };
    if matches!(request.kind, Kind::Uses | Kind::Rename(_) | Kind::Names) {
        return uses::answer(file, text, request, root);
    }
    for attempt in request.attempts(&text) {
        let Files { sources, modules, .. } = read(file, Some(attempt.text))?;
        let main = modules.last().map_or(0, |m| m.0);
        let ask = Ask::new(attempt.question, main, attempt.offset);
        let (_, _, ask) = check::check_and_ask(&sources, modules, Some(ask));
        if ask.as_ref().is_some_and(|a| a.is_answered) {
            return Ok(request.answer(&text, &sources, ask));
        }
    }
    Ok(request.answer(&text, &SourceMap::default(), None))
}

/// Where a `}` is missing, judging by the spaces in front of the lines: a `}` at the start of a
/// line stands below the line with its `{`. If one does not, its `{` is probably an outer one.
fn unclosed(text: &str, tokens: &[Token]) -> Option<Span> {
    let line_start = |at: u32| text[..at as usize].rfind('\n').map_or(0, |i| i + 1);
    let indent = |at: u32| text[line_start(at)..].chars().take_while(|c| matches!(c, ' ' | '\t')).count();
    let mut open = Vec::new();
    for t in tokens {
        match t.tok {
            Tok::P(P::LBrace) => open.push(t.span),
            Tok::P(P::RBrace) => {
                let is_first = text[line_start(t.span.lo)..t.span.lo as usize].trim().is_empty();
                let inner = *open.last()?;
                if is_first && indent(inner.lo) > indent(t.span.lo) {
                    return Some(inner);
                }
                open.pop();
            }
            _ => {}
        }
    }
    open.pop()
}

/// Reads the library, a program and the files that it needs.
fn read(file: &Path, typed: Option<String>) -> Result<Files, String> {
    let mut changed = Changed::default();
    changed.texts.extend(typed.map(|text| (full_path(file), text)));
    read_changed(file, changed)
}

pub fn read_changed(file: &Path, changed: Changed) -> Result<Files, String> {
    let mut files = Files { changed, ..Files::default() };
    for (name, text) in STD {
        let (id, module) = files.parse(name.to_string(), text.to_string(), true);
        files.modules.push((id, module));
    }
    files.start = file.parent().unwrap_or(Path::new("")).to_path_buf();
    files.load(file, None)?;
    Ok(files)
}

impl Files {
    fn parse(&mut self, name: String, text: String, is_std: bool) -> (u32, ast::Module) {
        let id = self.sources.add(name, text, is_std);
        let tokens = self.lex(id);
        (id, self.parse_tokens(id, tokens, is_std))
    }

    fn lex(&mut self, id: u32) -> Vec<Token> {
        let (tokens, errors) = lexer::lex(&self.sources.file(id).text, id);
        self.diags.extend(errors);
        tokens
    }

    fn parse_tokens(&mut self, id: u32, tokens: Vec<Token>, is_std: bool) -> ast::Module {
        let (module, mut errors) = parser::parse(tokens, is_std || self.sources.file(id).is_java());
        if let Some(d) = errors.iter_mut().find(|d| d.message == "this `{` is never closed") {
            let text = &self.sources.file(id).text;
            if let Some(open) = unclosed(text, &lexer::lex(text, id).0) {
                d.span = open;
            }
        }
        self.diags.extend(errors);
        module
    }

    /// Loads a file after the ones that it needs. With `class`, only if it declares that class.
    fn load(&mut self, file: &Path, class: Option<Sym>) -> Result<Option<u32>, String> {
        let full = full_path(file);
        if let Some(id) = self.seen.get(&full) {
            return Ok(Some(*id));
        }
        let place = self.changed.path_of(file).unwrap_or_else(|| file.to_path_buf());
        let text = match self.changed.texts.get(&place) {
            Some(text) => text.clone(),
            None => {
                let bytes = std::fs::read(if place == full { file } else { &place }).map_err(|e| format!("cannot read `{}`: {e}", file.display()))?;
                String::from_utf8(bytes).map_err(|_| format!("`{}` is not UTF-8 text", file.display()))?
            }
        };
        if class.is_some_and(|c| !text.contains(c.as_str())) {
            return Ok(None);
        }
        let id = self.sources.add(shown(file), text, false);
        let before = self.diags.len();
        let tokens = self.lex(id);
        let names = Mentioned::of(&tokens);
        if class.is_some_and(|c| !names.declared.contains(&c)) {
            self.diags.truncate(before);
            return Ok(None);
        }
        let mut module = self.parse_tokens(id, tokens, false);
        self.seen.insert(full.clone(), id);
        let folder = file.parent().unwrap_or(Path::new("")).to_path_buf();
        let full_folder = full.parent().unwrap_or(Path::new("")).to_path_buf();
        let root = root_of(&folder, &full_folder, &module.package);
        for import in &module.imports {
            // `import java.util.*;` is harmless: the standard library is always there.
            if matches!(import.path[0].as_str(), "java" | "javax" | "eer") {
                continue;
            }
            let found = self.imported(import, &folder).or_else(|| self.imported(import, &root));
            let found = found.or_else(|| self.imported(import, &self.start.clone()));
            let Some(found) = found else {
                self.missing(import, &root);
                continue;
            };
            for path in found {
                module.near.extend(self.load(&path, None)?);
            }
        }
        // As in Java, the classes of the same folder are there without an import.
        for (name, path) in self.files_in(&folder) {
            if names.used.contains(&name) && !names.declared.contains(&name) {
                module.near.extend(self.load(&path, Some(name))?);
            }
        }
        module.near.retain(|n| *n != id);
        self.modules.push((id, module));
        Ok(Some(id))
    }

    /// The files that an import below this folder stands for.
    fn imported(&mut self, import: &ast::Import, folder: &Path) -> Option<Vec<PathBuf>> {
        let names: Vec<&str> = import.path.iter().map(|s| s.as_str()).collect();
        if let Some(("*", parts)) = names.split_last().map(|(last, parts)| (*last, parts)) {
            let inside = folder.join(parts.join("/"));
            if !import.is_static && inside.is_dir() {
                return Some(self.files_in(&inside).into_iter().map(|(_, path)| path).collect());
            }
        }
        // `import a.B.C;` can also mean the class or the member C in the file a/B.eer.
        (1..=names.len()).rev().filter(|n| names[n - 1] != "*").find_map(|n| {
            let path = folder.join(names[..n].join("/"));
            ENDINGS.iter().map(|e| path.with_extension(e)).find(|p| self.changed.path_of(p).is_some_and(|p| p.is_file())).map(|p| vec![p])
        })
    }

    fn missing(&mut self, import: &ast::Import, root: &Path) {
        let names: Vec<&str> = import.path.iter().map(|s| s.as_str()).collect();
        let error = if names.last() == Some(&"*") {
            let path = root.join(names[..names.len() - 1].join("/"));
            Diagnostic::error(import.span, format!("there is no folder `{}`", shown(&path)))
                .help("`import a.b.*;` loads all files in the folder `a/b`")
        } else {
            let path = root.join(names.join("/")).with_extension("eer");
            Diagnostic::error(import.span, format!("there is no file `{}`", shown(&path)))
                .help("`import a.b;` loads `a/b.eer`, seen from this file or from the main file")
        };
        self.diags.push(error);
    }

    /// The program files directly in a folder, in alphabetical order.
    fn files_in(&mut self, folder: &Path) -> Vec<(Sym, PathBuf)> {
        if let Some(files) = self.folders.get(folder) {
            return files.clone();
        }
        let place = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
        let mut files: Vec<(Sym, PathBuf)> = Vec::new();
        for entry in std::fs::read_dir(place).into_iter().flatten().flatten() {
            let mut path = folder.join(entry.file_name());
            if let Some((_, new)) = self.changed.names.iter().find(|(old, _)| *old == full_path(&path)) {
                path.set_file_name(new.file_name().unwrap_or_default());
            }
            let is_program = path.extension().is_some_and(|e| ENDINGS.iter().any(|x| e == *x));
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).filter(|_| is_program) {
                files.push((Sym::new(stem), path));
            }
        }
        files.sort_by(|a, b| a.1.cmp(&b.1));
        // `A.eer` goes before `A.java`.
        files.dedup_by_key(|f| f.0);
        self.folders.insert(folder.to_path_buf(), files.clone());
        files
    }
}

pub const ENDINGS: [&str; 2] = ["eer", "java"];

/// The names in a file.
struct Mentioned {
    used: HashSet<Sym>,
    /// Those of classes that it declares, also inside others.
    declared: HashSet<Sym>,
}

impl Mentioned {
    fn of(tokens: &[Token]) -> Mentioned {
        let mut m = Mentioned { used: HashSet::new(), declared: HashSet::new() };
        for (i, token) in tokens.iter().enumerate() {
            let Tok::Ident(name) = token.tok else { continue };
            m.used.insert(name);
            let declares = match i.checked_sub(1).map(|b| &tokens[b].tok) {
                Some(Tok::Kw(k)) => matches!(k, Kw::Class | Kw::Interface | Kw::Enum | Kw::Struct),
                Some(Tok::Ident(s)) => s.as_str() == "record",
                _ => false,
            };
            if declares {
                m.declared.insert(name);
            }
        }
        m
    }
}

/// Where the packages of a file begin: for `package a.b;`, two folders above it.
fn root_of(folder: &Path, full: &Path, package: &[Sym]) -> PathBuf {
    let names: Vec<&str> = package.iter().map(|s| s.as_str()).collect();
    if !full.ends_with(names.join("/")) {
        return folder.to_path_buf();
    }
    let mut root = folder.to_path_buf();
    for _ in package {
        if root.file_name().is_none() || !root.pop() {
            root.push("..");
        }
    }
    root
}
