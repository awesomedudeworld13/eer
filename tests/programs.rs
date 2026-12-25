//! Runs every program in the test folders and compares what it prints with what is expected.
//!
//! - `tests/run/*.eer`: the output of the program is in `*.expected`.
//! - `tests/errors/*.eer`: programs with mistakes; the compiler's messages are in `*.expected`.
//! - `tests/java/**/*.java`: valid Java programs; `*.out` holds what the real Java printed.
//!
//! `EER_BLESS=1 cargo test` writes the expected files anew. `EER_TEST=text` runs only the
//! programs whose path contains that text. `EER_CC=gcc` tests with another C compiler.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// All files below `dir` with the given extension, sorted.
fn files(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else { return found };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path, extension));
        } else if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
    found.sort();
    let filter = std::env::var("EER_TEST").unwrap_or_default();
    found.retain(|p| p.to_string_lossy().contains(&filter));
    found
}

struct Output {
    stdout: String,
    stderr: String,
    code: Option<i32>,
}

fn eer(args: &[&str], file: &Path) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_eer"))
        .args(args)
        // Relative paths keep the messages the same on every computer.
        .arg(file.strip_prefix(root()).unwrap())
        .current_dir(root())
        .env("EER_CACHE", root().join("target/eer-test-cache"))
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    Output {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        code: output.status.code(),
    }
}

/// The first lines that differ, for a message that shows the problem at a glance.
fn difference(expected: &str, actual: &str) -> String {
    let (e, a): (Vec<&str>, Vec<&str>) = (expected.lines().collect(), actual.lines().collect());
    let line = (0..e.len().max(a.len())).find(|&i| e.get(i) != a.get(i)).unwrap_or(0);
    let show = |l: &[&str]| l.get(line).map_or("(nothing)".to_string(), |s| s.to_string());
    format!("line {}:\n    expected: {}\n    actual:   {}", line + 1, show(&e), show(&a))
}

/// Runs `test` on each file, several at a time, and fails with a list of what went wrong.
fn check_all(files: Vec<PathBuf>, expected: &str, test: impl Fn(&Path) -> String + Sync) {
    let bless = std::env::var_os("EER_BLESS").is_some();
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let actual = test(file);
                    let expected = file.with_extension(expected);
                    let want = std::fs::read_to_string(&expected).unwrap_or_default();
                    if want == actual {
                        continue;
                    }
                    if bless && !file.to_string_lossy().ends_with(".java") {
                        std::fs::write(&expected, &actual).unwrap();
                        continue;
                    }
                    let name = file.strip_prefix(root()).unwrap().display();
                    let text = format!("{name}: {}", difference(&want, &actual));
                    failures.lock().unwrap().push(text);
                }
            });
        }
    });
    let mut failures = failures.into_inner().unwrap();
    failures.sort();
    assert!(
        failures.is_empty(),
        "{} of {} programs failed\n\n{}\n",
        failures.len(),
        files.len(),
        failures.join("\n")
    );
}

/// What a program printed, with messages and the exit code if it failed.
fn transcript(file: &Path) -> String {
    let o = eer(&["run"], file);
    let mut text = o.stdout;
    if !o.stderr.is_empty() {
        text += &format!("--- stderr\n{}", o.stderr);
    }
    if o.code != Some(0) {
        text += &format!("--- exit code {}\n", o.code.map_or("none".into(), |c| c.to_string()));
    }
    text
}

#[test]
fn programs() {
    check_all(files(&root().join("tests/run"), "eer"), "expected", transcript);
}

#[test]
fn mistakes() {
    check_all(files(&root().join("tests/errors"), "eer"), "expected", |file| {
        eer(&["check"], file).stderr
    });
}
