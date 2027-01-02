//! Runs every program in the test folders and compares what it prints with what is expected.
//!
//! - `tests/run/*.eer`: the output of the program is in `*.expected`, and what is typed in `*.in`.
//! - `tests/errors/*.eer`: programs with mistakes; the compiler's messages are in `*.expected`.
//! - `tests/tables/*.eer`: where the garbage collector finds references is in `*.expected`.
//! - `tests/java/**/*.java`: valid Java programs; `*.out` holds what the real Java printed.
//!   `tests/java/pending.txt` lists the ones that Eer cannot run yet.
//! - `NAMES`: programs in which an editor finds all uses of a name, and changes it.
//! - `docs/*.md`, `examples/**/*.eer`: these programs only have to run without an error. If there
//!   is an `*.expected`, they have to print that.
//!
//! `EER_BLESS=1 cargo test` writes the expected files anew. `EER_TEST=text` runs only the
//! programs whose path contains that text. `EER_CC=gcc` tests with another C compiler.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[path = "support/server.rs"]
mod server;
#[path = "support/raw.rs"]
mod raw;
#[path = "support/editor.rs"]
mod editor;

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
    let input = std::fs::File::open(file.with_extension("in")).map_or(Stdio::null(), Stdio::from);
    // Programs in a guide write files; those must not end up between the sources.
    let guides = root().join("target/guides");
    let folder = if file.starts_with(&guides) { guides } else { root().to_path_buf() };
    let output = Command::new(env!("CARGO_BIN_EXE_eer"))
        .args(args)
        // Relative paths keep the messages the same on every computer.
        .arg(file.strip_prefix(&folder).unwrap())
        .current_dir(&folder)
        .env("EER_CACHE", root().join("target/eer-test-cache"))
        .env("NO_COLOR", "1")
        .env("EER_TEST_SERVER", server::address())
        .env("no_proxy", "127.0.0.1")
        .stdin(input)
        .output()
        .unwrap();
    Output {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        code: output.status.code(),
    }
}

/// Runs `test` on each file, several at a time, and collects what it reports.
fn for_all<T: Sync>(files: &[T], test: impl Fn(&T) -> Option<String> + Sync) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let reports = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if let Some(report) = test(file) {
                        reports.lock().unwrap().push(report);
                    }
                }
            });
        }
    });
    let mut reports = reports.into_inner().unwrap();
    reports.sort();
    reports
}

fn relative(file: &Path) -> String {
    file.strip_prefix(root()).unwrap().display().to_string().replace('\\', "/")
}

/// The first lines that differ, for a message that shows the problem at a glance.
fn difference(expected: &str, actual: &str) -> String {
    let (e, a): (Vec<&str>, Vec<&str>) = (expected.lines().collect(), actual.lines().collect());
    let line = (0..e.len().max(a.len())).find(|&i| e.get(i) != a.get(i)).unwrap_or(0);
    let show = |l: &[&str]| l.get(line).map_or("(nothing)".to_string(), |s| s.to_string());
    // What an error says is in the lines after this one.
    let rest: String = a.iter().skip(line + 1).take(3).map(|l| format!("\n              {l}")).collect();
    let rest = if show(&a) == "--- stderr" { rest } else { String::new() };
    format!("line {}:\n    expected: {}\n    actual:   {}{rest}", line + 1, show(&e), show(&a))
}

/// Compares what `test` returns for each file with the file next to it.
fn check_all(files: Vec<PathBuf>, test: impl Fn(&Path) -> String + Sync) {
    let bless = std::env::var_os("EER_BLESS").is_some();
    let failures = for_all(&files, |file| {
        let actual = test(file);
        let expected = file.with_extension("expected");
        let want = std::fs::read_to_string(&expected).unwrap_or_default();
        if want == actual {
            return None;
        }
        if bless {
            std::fs::write(&expected, &actual).unwrap();
            return None;
        }
        Some(format!("{}: {}", relative(file), difference(&want, &actual)))
    });
    fail_with(&failures, files.len());
}

fn fail_with(failures: &[String], total: usize) {
    let count = failures.len();
    assert!(count == 0, "{count} of {total} programs failed\n\n{}\n", failures.join("\n"));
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
    check_all(files(&root().join("tests/run"), "eer"), transcript);
}

/// A web server has to put up with everything.
#[test]
fn raw_requests() {
    raw::check(&root());
}

/// Programs of several files. Those with something expected are the main files.
#[test]
fn projects() {
    let dir = root().join("tests/projects");
    let mut found = files(&dir, "eer");
    found.extend(files(&dir, "java"));
    found.retain(|f| f.file_stem().is_some_and(|s| s.eq_ignore_ascii_case("main")));
    check_all(found, transcript);
}

#[test]
fn mistakes() {
    check_all(files(&root().join("tests/errors"), "eer"), |file| eer(&["check"], file).stderr);
}

/// What editors get: `eer check --json --stdin`, with text that is not in any file.
#[test]
fn mistakes_for_editors() {
    let check = |text: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_eer"))
            .args(["check", "--json", "--stdin", "no/such/file.eer"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), text.as_bytes()).unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
    };
    let place = |line, from, to| {
        format!(
            r#""file":"no/such/file.eer","isLibrary":false,"start":{{"line":{line},"character":{from}}},"end":{{"line":{line},"character":{to}}}"#
        )
    };
    assert_eq!(check("void main() { print(1); }"), "[]\n");
    assert_eq!(check("class Part { int size; }"), "[]\n", "it can belong to a program");
    // An emoji has two UTF-16 units.
    let expected = format!(
        r#"[{{{},"message":"there is no variable called `limt`","label":"","help":["did you mean `limit`?"],"notes":[]}}]"#,
        place(2, 17, 21)
    );
    assert_eq!(check("void main() {\n    int limit = 1;\n    print(\"é😀\", limt);\n}\n").trim_end(), expected);
    let twice = check("void f() {}\nvoid f() {}\nvoid main() { print(\"\\q\"); }");
    assert!(twice.contains(r#"\\q"#), "{twice}");
}

/// What `eer check --ask` answers for the place of `|` in a text.
fn ask(question: &str, text: &str) -> String {
    ask_with(question, text, "")
}

fn ask_with(question: &str, text: &str, more: &str) -> String {
    let (before, after) = text.split_once('|').unwrap();
    let line = before.matches('\n').count();
    let character = before.rsplit('\n').next().unwrap().encode_utf16().count();
    let mut child = Command::new(env!("CARGO_BIN_EXE_eer"))
        .args(["check", "--ask", &format!("{question}:{line}:{character}{more}"), "--stdin", "no/such/file.eer"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), format!("{before}{after}").as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{question} {text}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn suggestions_for_editors() {
    let program = |code: &str| {
        format!(
            "record Player(String name, int score) {{}}\nenum Level {{ EASY, HARD }}\n\
             class Dog {{\n    /// On the collar.\n    String name;\n    private int age;\n    \
             void bark(int times, boolean loud = false) {{}}\n    static int count;\n}}\n\
             void main() {{\n    var players = new ArrayList<Player>();\n    var dog = new Dog();\n    \
             Level level = Level.EASY;\n    int[] numbers = {{1}};\n    {code}\n}}\n"
        )
    };
    // The code, what has to be suggested, and what must not be.
    let cases = [
        ("players.|", "add stream sort sorted reverse join", "print dog score"),
        ("numbers.|", "sort swap sum length map", "print add"),
        ("players.|\n    dog = null;", "add stream", "print"),
        ("players.stream()\n        .fil|\n        .toList();", "filter map", "add"),
        ("players.sort((a, b) -> a.|)", "score name", "sort"),
        ("players.sort((a, b) -> a.|", "score name", "sort"),
        ("players.map(p -> p.name()).filter(n -> n.|)", "length substring", "score"),
        ("players.map(Player::|)", "score name", "sort"),
        ("multithread(players, p -> { p.| });", "score", "print"),
        ("for (auto p : players) p.|", "score", "print"),
        ("for (int i = 0; i|", "i numbers", ""),
        ("for (int i = 0; i < numbers.|", "length", "score"),
        ("if (dog.|) {", "name bark", "age count"),
        ("dog.| = \"Rex\";", "name", "print"),
        ("Dog.|", "count", "name bark"),
        ("switch (level) { case | }", "EASY HARD", "dog"),
        ("|", "dog players level Dog Player ArrayList print max if", "$here"),
        ("dog.bark(1, |)", "loud dog", "times"),
        ("new XGBoost(|)", "rounds maxDepth loss", ""),
        ("new |", "Dog ArrayList<> XGBoost", "print dog List"),
        ("new Thread(new Runnable() { void run() { | } });", "dog run print", ""),
        ("List<|> x;", "Player Dog", "print"),
        ("int |", "", "dog print"),
        ("List<Player> |", "", "dog print"),
        ("print(\"dog.|\");", "", "name"),
        ("// dog.|", "", "name"),
        ("double x = 3.|", "", "intValue"),
        ("int best = int.|;", "max min parse", "bitCount MAX_VALUE infinity print"),
        ("double best = double.|;", "max infinity nan", "POSITIVE_INFINITY"),
        ("char c = 'x'; if (c.|)", "isDigit toUpperCase", "print"),
        ("print(numbers[0].|);", "toHexString bitCount", "isDigit"),
    ];
    for (code, wanted, unwanted) in cases {
        let answer = ask("suggest", &program(code));
        let has = |name: &str| ["", " = "].iter().any(|end| answer.contains(&format!("{{\"name\":\"{name}{end}\"")));
        for name in wanted.split_whitespace() {
            assert!(has(name), "`{code}` does not suggest `{name}`: {answer}");
        }
        for name in unwanted.split_whitespace() {
            assert!(!has(name), "`{code}` suggests `{name}`");
        }
    }
    // Generic code that nothing uses yet, and code outside of functions.
    assert!(ask("suggest", "<T> void f(List<T> all) { all.| }").contains("\"name\":\"add\""));
    assert!(ask("suggest", "class A { class B {} void f() { try {} catch (|").contains("\"name\":\"B\""));

    let explained = |code: &str| ask("explain", &program(code));
    let cases = [
        ("play|ers.clear();", "\"text\":\"ArrayList<Player> players\""),
        ("print(dog.na|me);", "\"text\":\"String Dog.name\",\"doc\":\"On the collar.\",\"declared\":{\"file\""),
        ("players.map(p -> p.sc|ore());", "\"text\":\"int score()\""),
        ("players.forEach(p|q -> print(pq));", "\"text\":\"Player pq\""),
        ("var o|ther = players.map(p -> p.score());", "\"text\":\"List<int> other\""),
        ("Dog.cou|nt = 3;", "\"text\":\"int Dog.count\""),
        ("print(| 1);", "null"),
    ];
    for (code, wanted) in cases {
        let answer = explained(code);
        assert!(answer.contains(wanted), "`{code}`: {answer}");
    }

    let cases = [
        ("dog.bark(|)", "\"params\":[[10,19],[21,41]],\"active\":0"),
        ("dog.bark(1, |", "\"active\":1}"),
        ("dog.bark(loud = |)", "\"active\":1}"),
        ("print(dog.name.substring(1, 2|));", "{\"active\":1,"),
        ("if (|) {}", "null"),
    ];
    for (code, wanted) in cases {
        let answer = ask("call", &program(code));
        assert!(answer.contains(wanted), "`{code}`: {answer}");
    }
}

/// Programs in which one thing is marked as `[name]`, wherever it is meant.
const NAMES: &[&str] = &[
    "class Tree<T> { class [Node] { T v; } [Node] root; } void main() { Tree<Integer>.[Node] n = new Tree<Integer>().new [Node](); print(n.v); }",
    "class [Tree]<T> { class Node { T v; } } void main() { [Tree]<[Tree]<Integer>.Node>.Node n = null; print(n); }",
    // Variables, also in lambdas, references and loops. Others can have the same name.
    "void main() { int [n] = 1; Runnable r = () -> print([n]); { int m = [n]; } r.run(); } void f(int n) { print(n); }",
    "void main() { int n = 1; { print(n); } } void f(int [n]) { Fn: for (;;) { print([n]); break Fn; } }",
    "void main() { [out]: for (;;) { for (;;) { break [out]; } } int out = 1; }",
    "void main() { var l = List.of(1); l.map([x] -> l.map(y -> [x] + y)); l.map(x -> x); }",
    "void main() { int[] a = {1}; auto& [first] = a[0]; [first] = 2; Runnable r = () -> print([first]); }",
    "class P { int n; } void main() { var p = new P(); auto& [n] = p.n; [n]++; print(p.n); }",
    "void main() { Object o = 1; if (o instanceof Integer [i] && [i] > 0) print([i]); }",
    // Methods with the ones that they override, but not other versions.
    "interface A { int [size](); } class B implements A { public int [size]() { return 1; } int size(int x) { return x; } }
     class C extends B { public int [size]() { return super.[size]() + size(2); } }
     class D { int size() { return 1; } } void main() { A a = new C(); print(a.[size](), new D().size()); }",
    "interface Shape<T> { T [grow](T by); } class S implements Shape<Integer> { public Integer [grow](Integer b) { return b; } }
     void main() { Shape<Integer> s = new S(); s.[grow](1); new S().[grow](2); Shape<String> t = new Shape<>() {
     public String [grow](String x) { return x; } }; }",
    // A lambda has no name of its own.
    "interface F { int [go](int x); } void main() { F f = x -> x; print(f.[go](1)); F g = f::[go]; }",
    "record P(int [age], int x) { P { [age] = 1; } int twice() { return [age] * 2 + this.[age]; } }
     void main() { var p = new P(1, 2); print(p.[age]()); List.of(p).map(P::[age]).sum(); if (p instanceof P(int age, int x)) print(age); }",
    "record P(int [age]) { public int [age]() { return this.[age]; } } void main() { new P([age] = 1).[age](); }",
    // A field and what the compiler makes of it.
    "class Dog { String [name]; int age; } void main() { var d = new Dog([name] = \"x\", age = 1); d.[name] = \"a\"; }",
    "class Dog { String [name]; Dog(String name) { this.[name] = name; } } void main() { new Dog(name = \"a\").[name] = \"\"; }",
    "class Dog { String name; Dog(String [name]) { this.name = [name]; } } void main() { new Dog([name] = \"a\").name = \"\"; }",
    "void f(int a, int [b] = 2) { print([b]); } void main() { f(1, [b] = 3); f(1); int b = 1; }",
    // Classes.
    "class [Dog] { [Dog]() {} [Dog](int x) { this(); } static int n; } void main() { [Dog] d = new [Dog](1); Object o = d;
     List<[Dog]> l = new ArrayList<[Dog]>(); print(o instanceof [Dog], [Dog].n, [Dog].class); Supplier<[Dog]> s = [Dog]::new; var a = new [Dog][3]; }",
    "class [Box]<T> { T v; [Box](T v) { this.v = v; } <R> [Box]<R> with(R r) { return new [Box]<>(r); } }
     void main() { print(new [Box]<Integer>(1).with(\"a\").v); }",
    "class Tree<T> { class [Node] { T v; } [Node] root; } void main() { var t = new Tree<Integer>(); var m = t.new [Node](); }",
    "sealed interface S permits [A], B {} record [A](int x) implements S {} record B() implements S {}
     void main() { S s = new [A](1); print(switch (s) { case [A](int x) -> x; case B b -> 0; }); }",
    "class [Wrong] extends Exception {} void f() throws [Wrong] { throw new [Wrong](); } void main() { try { f(); } catch ([Wrong] e) {} }",
    "class Box<[T]> { [T] v; [T] get() { List<[T]> l; return v; } <T> T id(T x) { return x; } } void main() {}",
    "<[T] extends Comparable<[T]>> [T] best(List<[T]> l) { [T] b = l.get(0); return b; } void main() { best(List.of(1)); }",
    // Constants.
    "enum C { [RED], BLUE; C next() { return this == [RED] ? BLUE : [RED]; } } void main() { C c = C.[RED];
     switch (c) { case [RED] -> print(1); default -> print(2); } }",
    "static final int [MAX] = 3; void main() { int[] a = new int[[MAX]]; switch (3) { case [MAX]: print([MAX]); } }",
    "@Symbol(\"abs\") native int [positive](int x); void main() { print([positive](-1)); }",
    // Functions that nothing calls are read too.
    "<T> void f(T x) { [g](x); } void [g](Object o) {} void main() { [g](1); Runnable r = () -> [g](2); }",
];

struct Name {
    file: String,
    line: usize,
    character: usize,
}

/// The files without the marks, and where the marks are.
fn without_marks(texts: &[(&str, &str)]) -> (Vec<(String, String)>, Vec<Name>) {
    let mut names = Vec::new();
    let mut files = Vec::new();
    for (file, marked) in texts {
        let mut text = String::new();
        let mut rest = *marked;
        while let Some(at) = rest.find('[') {
            text.push_str(&rest[..at]);
            rest = &rest[at + 1..];
            let word = rest.split(']').next().unwrap();
            // Arrays use the same brackets.
            if word.is_empty() || !word.chars().all(char::is_alphabetic) {
                text.push('[');
                continue;
            }
            let line = text.matches('\n').count();
            let character = text.rsplit('\n').next().unwrap().encode_utf16().count();
            names.push(Name { file: file.to_string(), line, character });
            text.push_str(word);
            rest = &rest[word.len() + 1..];
        }
        files.push((file.to_string(), text + rest));
    }
    (files, names)
}

/// Asks about a name in real files.
fn ask_in(folder: &Path, question: &str, name: &Name, more: &str) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_eer"))
        .args(["check", "--ask", &format!("{question}:{}:{}{more}", name.line, name.character), "--root", ".", &name.file])
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

/// The places in an answer.
fn places(answer: &str) -> Vec<String> {
    let mut found: Vec<String> = answer
        .split("{\"file\":\"")
        .skip(1)
        .map(|part| {
            let (file, rest) = part.split_once('"').unwrap();
            let start = rest.split_once("\"start\":{").unwrap().1.split_once('}').unwrap().0;
            format!("{}:{start}", file.trim_start_matches("./"))
        })
        .collect();
    found.sort();
    found
}

/// All marked names mean the same thing, and nothing else does.
fn check_names(texts: &[(&str, &str)]) -> Result<String, String> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("eer-names-{}-{number}", std::process::id()));
    let (files, names) = without_marks(texts);
    for (file, text) in &files {
        let path = folder.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let show = |n: &Name| format!("{}:\"line\":{},\"character\":{}", n.file, n.line, n.character);
    let mut wanted: Vec<String> = names.iter().map(show).collect();
    wanted.sort();
    let mut result = Ok(String::new());
    for name in &names {
        let uses = places(&ask_in(&folder, "uses", name, ""));
        let answer = ask_in(&folder, "rename", name, ":zebra");
        if uses != wanted {
            result = Err(format!("from {}: {uses:?} instead of {wanted:?}", show(name)));
        } else if places(&answer) != wanted {
            result = Err(format!("from {}: {answer}", show(name)));
        } else {
            result = result.map(|_| answer);
        }
        if result.is_err() {
            break;
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
    result
}

/// "Find all uses" and "rename".
#[test]
fn uses_of_names() {
    let failures = for_all(NAMES, |text| check_names(&[("a.eer", text)]).err().map(|e| format!("{text}\n{e}")));
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));

    // Files that only belong together through a third one, and folders.
    let main = "import shapes.*;\nimport static tools.Maths.[twice];\nvoid main() { print(new Circle([twice](2)).area()); }";
    let maths = "class Maths { static int [twice](int x) { return 2 * x; } }";
    let circle = "import tools.Maths;\nrecord Circle(int r) { int area() { return Maths.[twice](r); } }";
    let other = "void main() { int twice = 1; print(twice); }";
    check_names(&[("main.eer", main), ("tools/Maths.eer", maths), ("shapes/Circle.eer", circle), ("other.eer", other)]).unwrap();
    // The file is called like the class.
    let main = "import tools.[Maths];\nvoid main() { print([Maths].two()); }";
    let second = "import tools.*;\nvoid main() { print([Maths].two()); }";
    let answer = check_names(&[("main.eer", main), ("tools/Maths.eer", "class [Maths] { static int two() { return 2; } }"), ("b.eer", second)]);
    let answer = answer.unwrap();
    assert!(answer.contains("tools/Maths.eer\",\"to\":") && answer.contains("tools/zebra.eer\"}]"), "{answer}");

    // What cannot be changed, and why.
    let cases = [
        ("void main() { int a|b = 1; int c = 2; print(ab, c); }", "c", "`c` is already declared"),
        ("void main() { int a|b = 1; }", "class", "`class` cannot be a name"),
        ("void main() { int a|b = 1; }", "a+b", "cannot be a name"),
        ("void main() { print(\"a\".len|gth()); }", "size", "belongs to the standard library"),
        ("class A { public String to|String() { return \"\"; } } void main() {}", "text", "belongs to the standard library"),
        ("void ma|in() {}", "start", "programs begin with `main`"),
        ("unsafe native int a|bs(int x); void main() {}", "positive", "`abs` is the name of a function in C"),
        // It would still compile.
        ("int size = 1; void main() { int n|ew1 = 2; print(size); }", "size", "`size` would mean something else"),
        ("class A { int f(Object o) { return 1; } int g|2(int o) { return 2; } } void main() { new A().f(1); }", "f", "`f` would mean something else"),
        ("class A { int f() { return 1; } } class B extends A { int g|2() { return 2; } } void main() { new B().f(); }", "f", "would mean something else"),
    ];
    for (text, name, wanted) in cases {
        let answer = ask_with("rename", text, &format!(":{name}"));
        assert!(answer.contains("\"error\"") && answer.contains(wanted), "{text}: {answer}");
    }
    assert_eq!(ask("uses", "void main() { print(| 1); }").trim(), "null");
}

/// Steps through programs like an editor does, and looks at all variables on the way. They still
/// have to print the same.
#[test]
fn debugger() {
    let names = ["classes", "generics", "structs", "exceptions", "multithread", "references", "string", "matrix"];
    let mut files = files(&root().join("tests/run"), "eer");
    files.retain(|f| names.iter().any(|n| f.file_stem().unwrap() == *n));
    let failures = for_all(&files, |file| {
        debug(file).err().map(|e| format!("{}: {e}", file.display()))
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn debug(file: &Path) -> Result<(), String> {
    use std::io::{BufRead, BufReader, Write};
    let name = file.file_stem().unwrap().to_str().unwrap();
    let listener = editor::Listener::new(&format!("eer-debug-{}-{name}", std::process::id()));
    let mut child = Command::new(env!("CARGO_BIN_EXE_eer"))
        .args(["debug", "--socket"])
        .arg(&listener.place)
        .arg(file)
        .env("EER_CACHE", root().join("target/eer-test-cache"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let output = std::thread::spawn(move || {
        let mut text = String::new();
        stdout.read_to_string(&mut text).map(|_| text)
    });
    let mut socket = listener.accept();
    let mut lines = BufReader::new(socket.try_clone().unwrap()).lines();
    let mut next = || lines.next().unwrap_or(Ok(String::new())).map_err(|e| e.to_string());
    if !next()?.contains("\"ready\"") {
        return Err("it does not start".into());
    }
    // Events that come before an answer.
    let mut events = std::collections::VecDeque::new();
    let mut id = 0;
    let mut ask = |command: &str, events: &mut std::collections::VecDeque<String>| -> Result<String, String> {
        id += 1;
        // Even if the program has just ended, there may be something left to read.
        let _ = socket.write_all(format!("{id}\t{command}\n").as_bytes());
        loop {
            match next()? {
                line if line.is_empty() => return Err(format!("it ended after `{command}`")),
                line if line.starts_with(&format!("{{\"id\":{id}")) => return Ok(line),
                line => events.push_back(line),
            }
        }
    };
    let numbers = |line: &str, key: &str| -> Vec<u32> {
        let key = format!("\"{key}\":");
        let parts = line.split(&key).skip(1);
        parts.filter_map(|p| p.split([',', '}']).next()?.parse().ok()).collect()
    };
    // The first line stands for the next one that has code.
    let text = std::fs::read_to_string(file).unwrap();
    let main = text.lines().position(|l| l.contains("void main(")).unwrap() + 1;
    let answer = ask(&format!("break\t{}\t{main}\t99999", file.display()), &mut events)?;
    if numbers(&answer, "lines") != [] || !answer.contains(",0]") {
        return Err(format!("breakpoints: {answer}"));
    }
    ask("run", &mut events)?;
    let mut stops = 0;
    loop {
        let event = match events.pop_front() {
            Some(event) => event,
            None => {
                // The answer to any question comes after what happened before.
                std::thread::sleep(std::time::Duration::from_millis(2));
                let answer = ask("threads", &mut events);
                if events.is_empty() {
                    answer?;
                }
                continue;
            }
        };
        if !event.contains("\"stopped\"") {
            break;
        }
        stops += 1;
        let thread = numbers(&event, "thread")[0];
        let mut open = numbers(&ask(&format!("stack\t{thread}\t0\t3"), &mut events)?, "ref");
        let is_inside = open.len() > 1;
        for _ in 0..2 {
            let mut inside = Vec::new();
            for view in open.iter().take(20) {
                let answer = ask(&format!("values\t{view}\t0\t10"), &mut events)?;
                if !answer.contains("\"values\":[") {
                    return Err(format!("values: {answer}"));
                }
                inside.extend(numbers(&answer, "ref"));
            }
            open = inside;
        }
        let how = match stops % 4 {
            _ if stops >= 60 => "go",
            0 | 2 => "into",
            3 if is_inside => "out",
            _ => "over",
        };
        ask(&format!("{how}\t{thread}"), &mut events)?;
        if stops > 1000 {
            return Err("it stops too often".into());
        }
    }
    let _ = child.wait();
    let printed = output.join().unwrap().unwrap();
    let expected = std::fs::read_to_string(file.with_extension("expected")).unwrap();
    if stops < 20 || !expected.starts_with(&printed) {
        return Err(format!("stopped {stops} times and printed {printed}"));
    }
    Ok(())
}

/// Java programs print the same as with the real Java, unless they are on the list of those that
/// do not work yet. One that works has to leave the list, so that it stays that way.
#[test]
fn java() {
    let folder = root().join("tests/java");
    let list = folder.join("pending.txt");
    let pending = std::fs::read_to_string(&list).unwrap_or_default();
    let is_pending = |name: &str| pending.lines().any(|line| line == name);
    let files = files(&folder, "java");
    let name_of = |file: &Path| file.strip_prefix(&folder).unwrap().display().to_string().replace('\\', "/");
    let run = |file: &Path| {
        let want = std::fs::read_to_string(file.with_extension("out")).unwrap_or_default();
        let got = eer(&["run"], file);
        let works = got.stdout == want && got.code == Some(0);
        (works, want, got)
    };
    if std::env::var_os("EER_BLESS").is_some() {
        let names = for_all(&files, |file| (!run(file).0).then(|| name_of(file) + "\n"));
        assert!(std::env::var_os("EER_TEST").is_none(), "without all programs, the list would lose some");
        std::fs::write(&list, names.concat()).unwrap();
        return;
    }
    let failures = for_all(&files, |file| {
        let name = name_of(file);
        let (works, want, got) = run(file);
        match (works, is_pending(&name)) {
            (true, false) | (false, true) => None,
            (true, true) => Some(format!("{name} works now: take it off tests/java/pending.txt")),
            (false, false) => {
                let errors: String = got.stderr.lines().take(5).map(|l| format!("\n    {l}")).collect();
                Some(format!("{name}: {}{errors}", difference(&want, &got.stdout)))
            }
        }
    });
    fail_with(&failures, files.len());
}

/// Where the garbage collector finds references in each type of a program, from the C code.
fn reference_table(file: &Path) -> String {
    let code = eer(&["emit-c"], file).stdout;
    let source = std::fs::read_to_string(file).unwrap();
    let mut table = String::new();
    for line in code.lines().filter(|l| l.starts_with("static const EerType") && !l.contains("\"java.lang.\"")) {
        let after = |start: &str| line.split(start).nth(1).unwrap_or_default();
        let name = after(".name = \"").split('"').next().unwrap();
        if !source.contains(name.split(['<', '[', '(']).next().unwrap()) {
            continue; // from the standard library
        }
        let kind = after("EER_KIND_").split([',', '}']).next().unwrap();
        table += &format!("{name}: {kind}\n");
        for place in line.split("offsetof(").skip(1) {
            let path = place.split(", ").nth(1).unwrap().split(')').next().unwrap();
            // `m74_text` is the field `text`; the number depends on what else is compiled.
            let parts: Vec<&str> = path.split('.').map(|p| p.split_once('_').map_or(p, |(_, name)| name)).collect();
            table += &format!("    {}\n", parts.join("."));
        }
    }
    table
}

#[test]
fn reference_tables() {
    check_all(files(&root().join("tests/tables"), "eer"), reference_table);
}

/// The code between ```java and ``` in a guide. Code without `main` becomes the body of one, in
/// a program with some `data`. What is at `https://api.example.com` comes from our own server.
/// A block ```text right after the code is what the program prints.
fn code_blocks(text: &str) -> Vec<(String, Option<String>)> {
    let program = |b: &str| match b.contains("void main(") {
        true => b.to_string(),
        false => format!(
            "Dataset data = Dataset.load(\"tests/data/ml/small.csv\", target = \"value\");\nvoid main() {{\n{b}}}\n"
        ),
    };
    text.split("```java\n")
        .skip(1)
        .map(|block| {
            let (code, rest) = block.split_once("```").unwrap();
            let output = rest.trim_start().strip_prefix("```text\n").map(|t| t.split("```").next().unwrap());
            (program(code), output.map(str::to_string))
        })
        .collect()
}

#[test]
fn guides_and_examples() {
    let mut programs = files(&root().join("examples"), "eer");
    // The other files of a larger program have no `main`.
    programs.retain(|p| std::fs::read_to_string(p).unwrap().contains(" main("));
    let dir = root().join("target/guides");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(root().join("tests"), dir.join("tests")).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(root().join("tests"), dir.join("tests")).unwrap();
    for guide in files(&root().join("docs"), "md") {
        let name = guide.file_stem().unwrap().to_string_lossy();
        for (i, (code, output)) in code_blocks(&std::fs::read_to_string(&guide).unwrap()).iter().enumerate() {
            let path = dir.join(format!("{name}-{}.eer", i + 1));
            std::fs::write(&path, code.replace("https://api.example.com", server::address())).unwrap();
            // What someone would type.
            let typed = root().join("tests/data/guides").join(format!("{name}-{}.in", i + 1));
            let _ = std::fs::copy(typed, path.with_extension("in"));
            if let Some(output) = output {
                std::fs::write(path.with_extension("expected"), output).unwrap();
            }
            programs.push(path);
        }
    }
    let reports = for_all(&programs, |file| {
        let code = std::fs::read_to_string(file).unwrap();
        // Such a server would run forever. The judge that some programs talk to is not here.
        let is_endless = code.contains(" serve(") || code.contains("WebServer(") && !code.contains(".stop()");
        let only_check = is_endless || code.contains("(asks the judge while it runs)");
        let output = eer(&[if only_check { "check" } else { "run" }], file);
        if output.code != Some(0) {
            return Some(format!("{}\n{}{}", file.display(), output.stdout, output.stderr));
        }
        let want = std::fs::read_to_string(file.with_extension("expected")).unwrap_or(output.stdout.clone());
        (want != output.stdout).then(|| format!("{}: {}", relative(file), difference(&want, &output.stdout)))
    });
    assert!(reports.is_empty(), "\n{}", reports.join("\n"));
}
