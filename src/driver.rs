//! The steps from the command line to a running program.

use crate::build::{self, Options};
use crate::check::{self, Program};
use crate::diag::{self, Diagnostic, Severity};
use crate::source::SourceMap;
use crate::{ast, codegen, lexer, parser};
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
        let mut sources = SourceMap::default();
        let (program, diags) = match compile(&self.file, &mut sources) {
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

/// Reads and checks a program.
fn compile(
    file: &Path,
    sources: &mut SourceMap,
) -> Result<(Option<Program>, Vec<Diagnostic>), String> {
    let mut diags = Vec::new();
    let module = load(file, sources, &mut diags)?;
    if !diags.is_empty() {
        return Ok((None, diags));
    }
    Ok(check::check(sources, vec![module]))
}

fn load(
    file: &Path,
    sources: &mut SourceMap,
    diags: &mut Vec<Diagnostic>,
) -> Result<(u32, ast::Module), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("cannot read `{}`: {e}", file.display()))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| format!("`{}` is not UTF-8 text", file.display()))?;
    let id = sources.add(file.display().to_string(), text, false);
    let (tokens, errors) = lexer::lex(&sources.file(id).text, id);
    diags.extend(errors);
    let (module, errors) = parser::parse(tokens);
    diags.extend(errors);
    Ok((id, module))
}
