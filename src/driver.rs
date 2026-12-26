//! The steps from the command line to a running program.

use crate::build::{self, Options};
use crate::check::{self, Program};
use crate::diag::{self, Diagnostic, Severity};
use crate::source::SourceMap;
use crate::{ast, codegen, lexer, parser};
use std::collections::HashSet;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Run,
    Build,
    Check,
    EmitC,
}

#[derive(Debug)]
pub struct Command {
    action: Action,
    file: PathBuf,
    /// Arguments for the program itself.
    args: Vec<String>,
    output: Option<PathBuf>,
    options: Options,
}

impl Command {
    /// Reads the command line. An empty error message asks for the help text.
    pub fn parse(args: &[String]) -> Result<Command, String> {
        let mut args = args.iter().peekable();
        let action = match args.peek().map(|s| s.as_str()) {
            None | Some("-h" | "--help" | "help") => return Err(String::new()),
            Some("-V" | "--version") => {
                println!("eer {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            Some("run") => Some(Action::Run),
            Some("build") => Some(Action::Build),
            Some("check") => Some(Action::Check),
            Some("emit-c") => Some(Action::EmitC),
            _ => None,
        };
        if action.is_some() {
            args.next();
        }
        let action = action.unwrap_or(Action::Run);
        let mut options = Options { native: action == Action::Run, ..Options::default() };
        let mut file: Option<PathBuf> = None;
        let mut output = None;
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-o" => {
                    output = Some(PathBuf::from(args.next().ok_or("`-o` needs a file name")?));
                }
                "-O0" | "-O1" | "-O2" | "-O3" => options.level = arg.as_bytes()[2] - b'0',
                "--native" => options.native = true,
                "-h" | "--help" => return Err(String::new()),
                _ if arg.starts_with('-') => return Err(format!("there is no option `{arg}`")),
                _ => {
                    if file.is_some() {
                        return Err(format!("only one file can be compiled at a time, not `{arg}` too"));
                    }
                    file = Some(PathBuf::from(arg));
                    // Everything after the file belongs to the program.
                    if action == Action::Run {
                        break;
                    }
                }
            }
        }
        let Some(file) = file else { return Err("which file?".into()) };
        if !file.exists() && file.extension().is_none() {
            return Err(format!("there is no command or file `{}`", file.display()));
        }
        Ok(Command { action, file, args: args.cloned().collect(), output, options })
    }

    pub fn run(self) -> ExitCode {
        let (sources, program, diags) = match compile(&self.file) {
            Ok(result) => result,
            Err(message) => return fail(&message),
        };
        let ok = report(&sources, &diags);
        let Some(program) = program.filter(|_| ok) else { return ExitCode::FAILURE };
        if self.action == Action::Check {
            return ExitCode::SUCCESS;
        }
        let code = codegen::generate(&program, &sources);
        if self.action == Action::EmitC {
            let _ = std::io::stdout().write_all(code.as_bytes());
            return ExitCode::SUCCESS;
        }
        let binary = match build::binary(&code, &self.options) {
            Ok(path) => path,
            Err(message) => return fail(&message),
        };
        if self.action == Action::Run {
            return build::execute(&binary, &self.args);
        }
        let output = self.output.unwrap_or_else(|| {
            let stem = self.file.file_stem().unwrap_or(self.file.as_os_str());
            PathBuf::from(stem)
        });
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

/// Prints all messages and returns true if none of them is an error.
fn report(sources: &SourceMap, diags: &[Diagnostic]) -> bool {
    let color = std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let errors = diags.iter().filter(|d| d.severity == Severity::Error).count();
    const MOST: usize = 20;
    for d in diags.iter().take(MOST) {
        eprintln!("{}", diag::render(sources, d, color));
    }
    if diags.len() > MOST {
        eprintln!("... and {} more", diags.len() - MOST);
    }
    if errors > 0 {
        eprintln!("{errors} error{}", if errors == 1 { "" } else { "s" });
    }
    errors == 0
}

/// The standard library, which is part of the compiler.
const STD: &[(&str, &str)] = &[
    ("std/lang.eer", include_str!("../std/lang.eer")),
    ("std/input.eer", include_str!("../std/input.eer")),
    ("std/bigint.eer", include_str!("../std/bigint.eer")),
    ("std/decimal.eer", include_str!("../std/decimal.eer")),
    ("std/concurrent.eer", include_str!("../std/concurrent.eer")),
    ("std/dual.eer", include_str!("../std/dual.eer")),
    ("std/exceptions.eer", include_str!("../std/exceptions.eer")),
    ("std/functions.eer", include_str!("../std/functions.eer")),
    ("std/collections.eer", include_str!("../std/collections.eer")),
    ("std/trees.eer", include_str!("../std/trees.eer")),
    ("std/arrays.eer", include_str!("../std/arrays.eer")),
    ("std/files.eer", include_str!("../std/files.eer")),
    ("std/format.eer", include_str!("../std/format.eer")),
    ("std/futures.eer", include_str!("../std/futures.eer")),
    ("std/time.eer", include_str!("../std/time.eer")),
    ("std/tools.eer", include_str!("../std/tools.eer")),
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
struct Files {
    sources: SourceMap,
    modules: Vec<(u32, ast::Module)>,
    diags: Vec<Diagnostic>,
    seen: HashSet<PathBuf>,
}

/// Reads and checks a program and the files that it imports.
fn compile(file: &Path) -> Result<(SourceMap, Option<Program>, Vec<Diagnostic>), String> {
    let mut files = Files::default();
    for (name, text) in STD {
        let (id, module) = files.parse(name.to_string(), text.to_string(), true);
        files.modules.push((id, module));
    }
    files.load(file)?;
    let Files { sources, modules, mut diags, .. } = files;
    let mut program = None;
    if diags.is_empty() {
        (program, diags) = check::check(&sources, modules);
    }
    Ok((sources, program, diags))
}

impl Files {
    fn parse(&mut self, name: String, text: String, is_std: bool) -> (u32, ast::Module) {
        let id = self.sources.add(name, text, is_std);
        let (tokens, errors) = lexer::lex(&self.sources.file(id).text, id);
        self.diags.extend(errors);
        let (module, errors) = parser::parse(tokens, is_std || self.sources.file(id).is_java());
        self.diags.extend(errors);
        (id, module)
    }

    /// Loads a file after the ones that it imports.
    fn load(&mut self, file: &Path) -> Result<(), String> {
        if !self.seen.insert(file.canonicalize().unwrap_or_else(|_| file.to_path_buf())) {
            return Ok(());
        }
        let bytes = std::fs::read(file).map_err(|e| format!("cannot read `{}`: {e}", file.display()))?;
        let text = String::from_utf8(bytes)
            .map_err(|_| format!("`{}` is not UTF-8 text", file.display()))?;
        let (id, module) = self.parse(file.display().to_string(), text, false);
        let dir = file.parent().unwrap_or(Path::new(""));
        for import in &module.imports {
            let names: Vec<&str> = import.path.iter().map(|s| s.as_str()).collect();
            // `import java.util.*;` is harmless: the standard library is always there.
            if matches!(names[0], "java" | "javax" | "eer") {
                continue;
            }
            let path = dir.join(names.join("/")).with_extension("eer");
            if path.is_file() {
                self.load(&path)?;
                continue;
            }
            let msg = format!("there is no file `{}`", path.display());
            self.diags.push(
                Diagnostic::error(import.span, msg)
                    .help("`import a.b;` loads `a/b.eer` next to this file"),
            );
        }
        self.modules.push((id, module));
        Ok(())
    }
}
