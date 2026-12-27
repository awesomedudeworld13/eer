//! `eer`, the compiler for the Eer language.

mod ast;
mod build;
mod check;
mod codegen;
mod diag;
mod driver;
mod editor;
mod ir;
mod lexer;
mod memory;
mod parser;
mod source;
mod types;
mod uses;

use std::process::ExitCode;

#[global_allocator]
static MEMORY: memory::Memory = memory::Memory;

const HELP: &str = "\
Eer compiler

Usage:
  eer run <file.eer> [arguments]     compile and run a program
  eer build <file.eer> [-o <name>]   compile a program to an executable
  eer check <file.eer>               look for mistakes without compiling
  eer emit-c <file.eer>              print the generated C code
  eer debug --socket <path> <file>   run a program that an editor watches, see docs/debugger.md
  eer <file.eer> [arguments]         same as `eer run`

Options, given before the file:
  -O0, -O1, -O2, -O3   how hard to optimise (default: -O2)
  --json               for `check`: print the mistakes as JSON, for editors
  --stdin              for `check`: the text of the file comes from the standard input
  --ask <question>     for `check`: answer an editor instead, as JSON. The question is one of
                       suggest:3:10, explain:3:10, call:3:10, uses:3:10 and
                       rename:3:10:newName; both numbers begin at 0
  --root <folder>      for `uses` and `rename`: where other files may be (default: that of the file)
  --native             use every instruction this computer has (default for `run`)
  -h, --help           show this text
  -V, --version        show the version

The environment variable EER_CC selects the C compiler; the default is clang, then gcc.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match driver::Command::parse(&args) {
        Ok(command) => command.run(),
        Err(message) if message.is_empty() => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}\n\nRun `eer --help` for the options.");
            ExitCode::from(2)
        }
    }
}
