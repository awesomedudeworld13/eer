//! Runs the C compiler, and keeps what it made so that nothing is compiled twice.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Debug, Hash)]
pub struct Options {
    /// The number in `-O2`.
    pub level: u8,
    /// Use every instruction this computer has. The program may not run on others.
    pub native: bool,
    /// The program lets a debugger look inside.
    pub debug: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { level: 2, native: false, debug: false }
    }
}

/// The runtime, which is part of the compiler. The first file includes the others.
const RUNTIME: &[(&str, &str)] = &[
    ("bigint.c", include_str!("../runtime/bigint.c")),
    ("debug.c", include_str!("../runtime/debug.c")),
    ("debug.h", include_str!("../runtime/debug.h")),
    ("eer_rt.c", include_str!("../runtime/eer_rt.c")),
    ("eer_rt.h", include_str!("../runtime/eer_rt.h")),
    ("fdlibm.c", include_str!("../runtime/fdlibm.c")),
    ("files.c", include_str!("../runtime/files.c")),
    ("format.c", include_str!("../runtime/format.c")),
    ("hardware.c", include_str!("../runtime/hardware.c")),
    ("hardware.h", include_str!("../runtime/hardware.h")),
    ("internal.h", include_str!("../runtime/internal.h")),
    ("matrix.c", include_str!("../runtime/matrix.c")),
    ("memory.c", include_str!("../runtime/memory.c")),
    ("memory.h", include_str!("../runtime/memory.h")),
    ("number.c", include_str!("../runtime/number.c")),
    ("pow10.h", include_str!("../runtime/pow10.h")),
    ("sockets.c", include_str!("../runtime/sockets.c")),
    ("stack.c", include_str!("../runtime/stack.c")),
    ("stack.h", include_str!("../runtime/stack.h")),
    ("string.c", include_str!("../runtime/string.c")),
    ("threads.c", include_str!("../runtime/threads.c")),
    ("threads.h", include_str!("../runtime/threads.h")),
    ("throw.c", include_str!("../runtime/throw.c")),
    ("trace.c", include_str!("../runtime/trace.c")),
    ("trace.h", include_str!("../runtime/trace.h")),
    ("unicode.c", include_str!("../runtime/unicode.c")),
    ("unicode_data.h", include_str!("../runtime/unicode_data.h")),
    ("web.c", include_str!("../runtime/web.c")),
];

fn hash(value: impl Hash) -> String {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// Compiles C code to an executable in the cache and returns its path.
pub fn binary(code: &str, options: &Options) -> Result<PathBuf, String> {
    let cc = compiler()?;
    let cache = cache_dir()?;
    let mut flags = flags(options);
    if !is_clang(&cc) {
        // Otherwise gcc makes one out of equal functions or calls, and two out of one function,
        // and traces show that.
        let more = ["-fno-ipa-icf", "-fno-tree-tail-merge", "-fno-crossjumping", "-fno-partial-inlining"];
        flags.extend(more.map(String::from));
    }
    let runtime_key = hash((RUNTIME, &cc, &flags));
    let binary = cache.join(format!("{}.bin", hash((code, &runtime_key))));
    if binary.exists() {
        return Ok(binary);
    }
    let dir = cache.join(format!("{runtime_key}.rt"));
    if !dir.exists() {
        // All at once: clang mixes files up if one of them is replaced while it is reading.
        into_place(&dir, |dir| {
            std::fs::create_dir_all(dir).map_err(|e| cannot_write(dir, e))?;
            for (name, text) in RUNTIME {
                write(&dir.join(name), text)?;
            }
            let (source, object) = (dir.join("eer_rt.c"), dir.join("eer_rt.o"));
            compile(Command::new(&cc).args(&flags).arg("-c").arg(source).arg("-o").arg(object))
        })?;
    }
    let source = binary.with_extension("c");
    into_place(&source, |out| write(out, code))?;
    // The code starts with the number of its parts, if there are several.
    let parts = code.lines().next().and_then(|l| l.strip_prefix("// parts: ")?.parse().ok());
    let objects: Vec<PathBuf> =
        (0..parts.unwrap_or(0)).map(|p: usize| binary.with_extension(format!("{p}.o"))).collect();
    let compile_part = |part: usize| {
        into_place(&objects[part], |out| {
            let mut c = Command::new(&cc);
            c.args(&flags).arg("-I").arg(&dir).arg(format!("-DEER_PART={part}"));
            compile(c.arg("-c").arg(&source).arg("-o").arg(out))
        })
    };
    in_parallel(objects.len(), compile_part)?;
    let linked = into_place(&binary, |out| {
        let mut c = Command::new(&cc);
        c.args(&flags).arg("-I").arg(&dir).arg(dir.join("eer_rt.o"));
        match objects.is_empty() {
            true => c.arg(&source),
            false => c.args(&objects),
        };
        // The code starts with the libraries that it needs.
        let comments = code.lines().take_while(|l| l.starts_with("// "));
        c.args(comments.filter_map(|l| l.strip_prefix("// library: ")).map(|l| format!("-l{l}")));
        compile(c.args(["-pthread", "-lm", "-ldl", "-o"]).arg(out))
    });
    for object in &objects {
        let _ = std::fs::remove_file(object);
    }
    linked.map(|()| binary)
}

/// Does `count` jobs, as many at the same time as the computer has processors.
fn in_parallel(count: usize, job: impl Fn(usize) -> Result<(), String> + Sync) -> Result<(), String> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut result = Ok(());
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= count {
                return result;
            }
            result = result.and(job(i));
        }
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(count);
    std::thread::scope(|s| {
        let threads: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
        threads.into_iter().map(|t| t.join().expect("a job does not panic")).collect()
    })
}

fn flags(options: &Options) -> Vec<String> {
    let mut flags: Vec<String> = [
        "-std=gnu11",
        "-w",
        // Stack traces need to know the line of each call, and where its caller is. They read
        // this version of the debug information.
        "-g1",
        "-gdwarf-4",
        "-fno-omit-frame-pointer",
        // A call at the end of a function stays a call, so endless recursion is noticed.
        "-fno-optimize-sibling-calls",
        // Large variables cannot jump over the guard at the end of the stack.
        "-fstack-clash-protection",
        // Whole numbers wrap around, and floating point follows the source exactly.
        "-fwrapv",
        "-ffp-contract=off",
        // Otherwise the speed of a small function depends on where the code before it happens to end.
        "-falign-functions=64",
        // A loop that never ends is allowed. C may assume that there are none, and then runs on into
        // whatever code comes next.
        "-fno-finite-loops",
        "-fno-math-errno",
        "-fno-trapping-math",
        "-pthread",
    ]
    .map(String::from)
    .to_vec();
    flags.push(format!("-O{}", options.level));
    if options.debug {
        flags.push("-DEER_DEBUG".into());
    }
    if options.native {
        flags.push("-march=native".into());
    }
    flags
}

/// The C compiler to use.
fn compiler() -> Result<String, String> {
    if let Ok(cc) = std::env::var("EER_CC") {
        return Ok(cc);
    }
    let found = ["clang", "gcc", "cc"].into_iter().find(|cc| {
        Command::new(cc).arg("--version").output().is_ok_and(|o| o.status.success())
    });
    found.map(String::from).ok_or_else(|| {
        format!(
            "Eer needs a C compiler, but found neither clang nor gcc.\n\
             {}, or set EER_CC to the path of yours.",
            how_to_install()
        )
    })
}

/// How to get a complete C compiler on this computer.
fn how_to_install() -> &'static str {
    let ways = [
        ("/usr/bin/apt-get", "Install one with `sudo apt install clang`"),
        ("/usr/bin/dnf", "Install one with `sudo dnf install clang`"),
        ("/usr/bin/pacman", "Install one with `sudo pacman -S clang`"),
        ("/usr/bin/zypper", "Install one with `sudo zypper install clang`"),
        ("/sbin/apk", "Install one with `sudo apk add clang gcc musl-dev linux-headers`"),
    ];
    ways.iter().find(|w| std::path::Path::new(w.0).exists()).map_or("Install one", |w| w.1)
}

fn is_clang(cc: &str) -> bool {
    let macros = Command::new(cc).args(["-dM", "-E", "-xc", "/dev/null"]).output();
    macros.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("__clang__"))
}

fn cache_dir() -> Result<PathBuf, String> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = var("EER_CACHE")
        .or_else(|| var("XDG_CACHE_HOME").map(|d| d.join("eer")))
        .or_else(|| var("HOME").map(|d| d.join(".cache/eer")))
        .unwrap_or_else(|| std::env::temp_dir().join("eer-cache"));
    std::fs::create_dir_all(&dir).map_err(|e| cannot_write(&dir, e))?;
    Ok(dir)
}

fn cannot_write(path: &Path, e: std::io::Error) -> String {
    format!("cannot write `{}`: {e}", path.display())
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| cannot_write(path, e))
}

/// Lets `make` create a file or directory under a temporary name, and then moves it to `path`.
/// So a compiler that runs at the same time never sees half of it.
fn into_place(path: &Path, make: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let mut name = path.file_name().unwrap().to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let temp = path.with_file_name(name);
    let mut result = make(&temp);
    if result.is_ok() {
        match std::fs::rename(&temp, path) {
            Ok(()) => return Ok(()),
            // Another compiler was faster, and made the same.
            Err(_) if path.is_dir() => {}
            Err(e) => result = Err(cannot_write(path, e)),
        }
    }
    let _ = if temp.is_dir() { std::fs::remove_dir_all(&temp) } else { std::fs::remove_file(&temp) };
    result
}

fn compile(command: &mut Command) -> Result<(), String> {
    let output = command.output().map_err(|e| {
        format!("cannot start the C compiler `{}`: {e}", command.get_program().to_string_lossy())
    })?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stderr);
    // With some systems, the C compiler comes without the headers of the C library.
    if let Some(line) = text.lines().find(|l| l.contains(".h: No such file") || l.contains(".h' file not found")) {
        return Err(format!("the C compiler is not complete. {}.\n{line}", how_to_install()));
    }
    let text: Vec<&str> = text.lines().take(30).collect();
    Err(format!(
        "the C compiler rejected the generated code. This is a bug in Eer.\n{}",
        text.join("\n")
    ))
}

/// Lets the program that runs next talk to the debugger.
pub fn pass_on(connection: std::os::unix::net::UnixStream) {
    use std::os::fd::IntoRawFd;
    extern "C" {
        fn dup(fd: i32) -> i32;
    }
    // Unlike the first number, a copy stays open.
    let copy = unsafe { dup(connection.into_raw_fd()) };
    std::env::set_var("EER_DEBUGGER", copy.to_string());
}

/// Runs a program and passes on its exit code.
pub fn execute(binary: &Path, args: &[String]) -> ExitCode {
    let mut command = Command::new(binary);
    command.args(args);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Becomes the program, so signals and exit codes need no translation.
        let e = command.exec();
        eprintln!("error: cannot run `{}`: {e}", binary.display());
        ExitCode::FAILURE
    }
    #[cfg(not(unix))]
    match command.status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(e) => {
            eprintln!("error: cannot run `{}`: {e}", binary.display());
            ExitCode::FAILURE
        }
    }
}
