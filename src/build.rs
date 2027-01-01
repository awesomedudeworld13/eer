//! Runs the C compiler, and keeps what it made so that nothing is compiled twice.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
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
    ("windows.c", include_str!("../runtime/windows.c")),
    ("windows.h", include_str!("../runtime/windows.h")),
    ("windows_web.c", include_str!("../runtime/windows_web.c")),
    ("windows_sockets.c", include_str!("../runtime/windows_sockets.c")),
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
    let for_windows = makes_windows_programs(&cc);
    let mut flags = flags(options, for_windows);
    if !is_clang(&cc) {
        // Otherwise gcc makes one out of equal functions or calls, and two out of one function,
        // and traces show that.
        let more = ["-fno-ipa-icf", "-fno-tree-tail-merge", "-fno-crossjumping", "-fno-partial-inlining"];
        flags.extend(more.map(String::from));
        if for_windows {
            // On Windows, gcc believes that the stack is aligned for vectors of 32 bytes, but it is not.
            flags.push("-Wa,-muse-unaligned-vector-move".into());
        }
    }
    let runtime_key = hash((RUNTIME, &cc, &flags));
    let binary = cache.join(format!("{}.{}", hash((code, &runtime_key)), if for_windows { "exe" } else { "bin" }));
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
        match for_windows {
            // Without -static, programs would need some libraries of the C compiler to run.
            true => c.args(["-static", "-lsynchronization", "-lwinmm", "-lshell32"]),
            false => c.args(["-pthread", "-lm", "-ldl"]),
        };
        compile(c.arg("-o").arg(out))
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

fn flags(options: &Options, for_windows: bool) -> Vec<String> {
    let mut flags: Vec<String> = [
        "-std=gnu11",
        "-w",
        // Stack traces need to know the line of each call, and where its caller is. They read
        // this version of the debug information.
        "-g1",
        "-gdwarf-4",
        // A call at the end of a function stays a call, so endless recursion is noticed.
        "-fno-optimize-sibling-calls",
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
    ]
    .map(String::from)
    .to_vec();
    let more: &[&str] = match for_windows {
        // Stack traces find the caller of a function in these tables.
        true => &["-fasynchronous-unwind-tables", "-fomit-frame-pointer"],
        // Large variables cannot jump over the guard at the end of the stack. On Windows, they never do.
        false => &["-fno-omit-frame-pointer", "-fstack-clash-protection", "-pthread"],
    };
    flags.extend(more.iter().map(|f| f.to_string()));
    flags.push(format!("-O{}", options.level));
    if options.debug {
        flags.push("-DEER_DEBUG".into());
    }
    if options.native {
        flags.push("-march=native".into());
    } else if for_windows || cfg!(target_arch = "x86_64") {
        // Every such processor since about 2009 has these. Programs check that before they start.
        flags.extend(["-msse4.2", "-mpopcnt"].map(String::from));
    }
    flags
}

/// The C compiler to use.
fn compiler() -> Result<String, String> {
    if let Ok(cc) = std::env::var("EER_CC") {
        return Ok(cc);
    }
    let mut names = ["clang", "gcc", "cc"].map(String::from).to_vec();
    if let Some(own) = own_compiler() {
        names.insert(0, own);
    }
    let found = names.into_iter().find(|cc| {
        // On Windows, there are also compilers that make programs for the C library of Microsoft.
        // The runtime needs the other one, MinGW.
        let question = if cfg!(windows) { "-dumpmachine" } else { "--version" };
        let fits = |answer: &[u8]| {
            let answer = String::from_utf8_lossy(answer);
            !cfg!(windows) || answer.starts_with("x86_64") && (answer.contains("mingw") || answer.contains("windows-gnu"))
        };
        Command::new(cc).arg(question).output().is_ok_and(|o| o.status.success() && fits(&o.stdout))
    });
    found.ok_or_else(|| {
        if cfg!(windows) {
            return "Eer needs a C compiler of the kind MinGW, but found none.\n\
                    Run install.ps1 again, which gets one, or set EER_CC to the path of yours."
                .into();
        }
        format!(
            "Eer needs a C compiler, but found neither clang nor gcc.\n\
             {}, or set EER_CC to the path of yours.",
            how_to_install()
        )
    })
}

/// The C compiler that install.ps1 has put next to the folder of `eer.exe`.
fn own_compiler() -> Option<String> {
    let folder = std::env::current_exe().ok()?.parent()?.parent()?.join("llvm");
    let path = folder.join("bin").join("clang.exe");
    (cfg!(windows) && path.exists()).then(|| path.to_string_lossy().into_owned())
}

/// How to get a complete C compiler on this computer.
fn how_to_install() -> &'static str {
    if cfg!(windows) {
        return "Run install.ps1 again to get a complete one";
    }
    let ways = [
        ("/usr/bin/apt-get", "Install one with `sudo apt install clang`"),
        ("/usr/bin/dnf", "Install one with `sudo dnf install clang`"),
        ("/usr/bin/pacman", "Install one with `sudo pacman -S clang`"),
        ("/usr/bin/zypper", "Install one with `sudo zypper install clang`"),
        ("/sbin/apk", "Install one with `sudo apk add clang gcc musl-dev linux-headers`"),
    ];
    ways.iter().find(|w| std::path::Path::new(w.0).exists()).map_or("Install one", |w| w.1)
}

/// Whether the programs of this C compiler are for Windows. It may run on another system.
fn makes_windows_programs(cc: &str) -> bool {
    let name = Path::new(cc).file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    cfg!(windows) || name.contains("mingw") || name.contains("windows")
}

fn is_clang(cc: &str) -> bool {
    if Path::new(cc).file_stem().is_some_and(|n| n == "clang") {
        return true;
    }
    let macros = Command::new(cc).args(["-dM", "-E", "-xc", "-"]).stdin(Stdio::null()).output();
    macros.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("__clang__"))
}

fn cache_dir() -> Result<PathBuf, String> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = var("EER_CACHE")
        .or_else(|| var("XDG_CACHE_HOME").map(|d| d.join("eer")))
        .or_else(|| var("LOCALAPPDATA").filter(|_| cfg!(windows)).map(|d| d.join("eer").join("cache")))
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
            Err(_) if path.is_dir() || cfg!(windows) && path.exists() => {}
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

/// The connection to the editor that watches a program.
#[cfg(unix)]
pub type Connection = std::os::unix::net::UnixStream;
#[cfg(windows)]
pub type Connection = std::fs::File;

/// On Windows, the path is that of a pipe: `\\.\pipe\name`.
pub fn connect(path: &Path) -> std::io::Result<Connection> {
    #[cfg(unix)]
    return Connection::connect(path);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000; // see `transfer` in runtime/debug.c
        Connection::options().read(true).write(true).custom_flags(FILE_FLAG_OVERLAPPED).open(path)
    }
}

/// Lets the program that runs next talk to the debugger.
#[cfg(unix)]
pub fn pass_on(connection: Connection) {
    use std::os::fd::IntoRawFd;
    extern "C" {
        fn dup(fd: i32) -> i32;
    }
    // Unlike the first number, a copy stays open.
    let copy = unsafe { dup(connection.into_raw_fd()) };
    std::env::set_var("EER_DEBUGGER", copy.to_string());
}

/// The same for Windows. This program goes on, so it has to close the connection as soon as the other one
/// has it; otherwise the editor would not notice the end.
#[cfg(windows)]
pub fn pass_on(connection: Connection) {
    use std::os::windows::io::AsRawHandle;
    extern "system" {
        fn SetHandleInformation(handle: *mut std::ffi::c_void, mask: u32, flags: u32) -> i32;
    }
    const HANDLE_FLAG_INHERIT: u32 = 1;
    let handle = connection.as_raw_handle();
    unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
    std::env::set_var("EER_DEBUGGER", (handle as usize).to_string());
    *PASSED_ON.lock().unwrap() = Some(connection);
}

#[cfg(windows)]
static PASSED_ON: std::sync::Mutex<Option<Connection>> = std::sync::Mutex::new(None);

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
    #[cfg(windows)]
    match command.spawn().and_then(|mut program| {
        PASSED_ON.lock().unwrap().take();
        program.wait()
    }) {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("error: cannot run `{}`: {e}", binary.display());
            ExitCode::FAILURE
        }
    }
}
