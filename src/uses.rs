//! "Find all uses" and "rename": `eer check --ask uses:3:10 file.eer` and
//! `eer check --ask rename:3:10:better file.eer`. Other programs in the folder may use the same
//! thing, so those that contain its name are checked too. Before a new name is suggested, all of
//! them are checked with it: nothing may break, and no name may mean something else.

use crate::check::{self, Ask, Question};
use crate::diag::{place, quoted};
use crate::driver::{self, full_path, read_changed, Changed, ENDINGS};
use crate::editor::{Kind, Request};
use crate::lexer::{self, Tok};
use crate::source::{SourceMap, Span};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// So many files are searched at most.
const MOST: usize = 5000;

/// A name in a file, which is known by its full path.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Place {
    file: Arc<PathBuf>,
    lo: u32,
    hi: u32,
    is_library: bool,
}

/// What the check of one program says about its names.
struct Study {
    main: PathBuf,
    /// The names, each with a declaration.
    uses: Vec<(Place, Place)>,
    same: Vec<(Place, Place)>,
    /// What other files can use.
    shared: HashSet<Place>,
    /// Classes that are not inside others.
    classes: HashSet<Place>,
    native: Vec<Place>,
    has_main: bool,
    /// Something that it imports is not there.
    is_part: bool,
    /// Mistakes, with the places where they are.
    mistakes: Vec<String>,
    /// The files of the program, as they are called in messages, and their texts.
    files: HashMap<PathBuf, (String, String)>,
}

fn study(file: &Path, changed: &Changed) -> Option<Study> {
    let files = read_changed(file, changed.clone()).ok()?;
    let main = files.modules.last()?.0;
    let paths: HashMap<u32, Arc<PathBuf>> = files.seen.iter().map(|(p, id)| (*id, Arc::new(p.clone()))).collect();
    let library = Arc::new(PathBuf::from("library"));
    let sources = files.sources;
    let place = |s: Span| match paths.get(&s.file) {
        Some(file) => Place { file: file.clone(), lo: s.lo, hi: s.hi, is_library: false },
        // The parts of the library are read in the same order every time.
        None => Place { file: library.clone(), lo: s.file, hi: s.lo, is_library: true },
    };
    let own = files.modules.iter().filter(|m| paths.contains_key(&m.0));
    let classes = own.flat_map(|m| &m.1.classes).map(|c| place(c.name_span)).collect();
    let mut diags = files.diags;
    let ask = Ask::new(Question::Uses, main, 0);
    let (_, more, ask) = check::check_and_ask(&sources, files.modules, Some(ask));
    diags.extend(more);
    let uses = ask?.uses;
    let pairs = |list: &[(Span, Span)]| list.iter().map(|(a, b)| (place(*a), place(*b))).collect();
    let has_main = !diags.iter().any(|d| d.message == check::NO_MAIN);
    let is_part = diags.iter().any(|d| d.message.starts_with("there is no file"));
    let mistakes = diags.iter().filter(|d| d.message != check::NO_MAIN).map(|d| {
        let file = sources.file(d.span.file);
        format!("{} ({}:{})", d.message, short(&file.name), file.line_col(d.span.lo).0)
    });
    Some(Study {
        main: file.to_path_buf(),
        uses: pairs(&uses.found),
        same: pairs(&uses.same),
        shared: uses.shared.iter().map(|s| place(*s)).collect(),
        classes,
        native: uses.native.iter().map(|s| place(*s)).collect(),
        has_main,
        is_part,
        mistakes: mistakes.collect(),
        files: files
            .seen
            .into_iter()
            .map(|(path, id)| (path, (sources.file(id).name.clone(), sources.file(id).text.clone())))
            .collect(),
    })
}

fn short(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Studies several programs, as many at the same time as the computer has processors.
fn study_all(programs: &[PathBuf], changed: &Changed) -> Vec<Study> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut found = Vec::new();
        while let Some(file) = programs.get(next.fetch_add(1, Ordering::Relaxed)) {
            found.extend(study(file, changed));
        }
        found
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(programs.len());
    std::thread::scope(|s| {
        // Programs may be nested deeply, so these need as much space as the main thread has.
        let make = |_| std::thread::Builder::new().stack_size(16 << 20).spawn_scoped(s, work);
        let threads: Vec<_> = (0..threads).map(make).collect();
        threads.into_iter().flatten().flat_map(|t| t.join().unwrap_or_default()).collect()
    })
}

/// The program files below a folder that contain a name.
fn mentioning(folder: &Path, name: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    let mut count = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            let file_name = entry.file_name();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                let is_hidden = file_name.to_string_lossy().starts_with('.');
                if !is_hidden && !matches!(file_name.to_str(), Some("node_modules" | "target")) {
                    folders.push(path);
                }
            } else if path.extension().is_some_and(|e| ENDINGS.iter().any(|x| e == *x)) {
                count += 1;
                if count > MOST {
                    return found;
                }
                if std::fs::read_to_string(&path).is_ok_and(|text| text.contains(name)) {
                    found.push(path);
                }
            }
        }
    }
    found.sort();
    found
}

/// Which declarations belong together.
#[derive(Default)]
struct Groups {
    next: HashMap<Place, Place>,
}

impl Groups {
    fn of(studies: &[Study]) -> Groups {
        let mut groups = Groups::default();
        let mut first: HashMap<&Place, &Place> = HashMap::new();
        for s in studies {
            for (a, b) in &s.same {
                groups.join(a, b);
            }
            for (at, declared) in &s.uses {
                // Generic code can mean several things with one name.
                let other = *first.entry(at).or_insert(declared);
                if other != declared {
                    groups.join(other, declared);
                }
            }
        }
        groups
    }

    fn root(&self, place: &Place) -> Place {
        let mut place = place;
        while let Some(next) = self.next.get(place) {
            place = next;
        }
        place.clone()
    }

    fn join(&mut self, a: &Place, b: &Place) {
        let (a, b) = (self.root(a), self.root(b));
        if a != b {
            self.next.insert(a, b);
        }
    }
}

/// The name around a place in a text, or nothing.
fn word_at(text: &str, offset: usize) -> &str {
    let is_word = |c: char| c == '_' || c == '$' || c.is_alphanumeric();
    let from = text[..offset].trim_end_matches(is_word).len();
    let rest = text[offset..].trim_start_matches(is_word).len();
    &text[from..text.len() - rest]
}

pub fn answer(file: &Path, text: String, request: &Request, root: Option<&Path>) -> Result<String, String> {
    let offset = request.offset(&text) as u32;
    let main = full_path(file);
    let mut changed = Changed::default();
    changed.texts.insert(main.clone(), text.clone());
    let Some(first) = study(file, &changed) else { return Ok("null".into()) };
    if request.kind == Kind::Names {
        let own = first.uses.iter().filter(|u| *u.0.file == main).map(|u| format!("[{},{}]", u.0.lo, u.0.hi));
        return Ok(format!("[{}]", own.collect::<Vec<_>>().join(",")));
    }
    let covers = |p: &&(Place, Place)| *p.0.file == main && p.0.lo <= offset && offset <= p.0.hi;
    let folder = file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let others = |name: &str| {
        let mut found = mentioning(root.unwrap_or(folder), name);
        found.retain(|p| full_path(p) != main);
        found
    };
    let mut studies = vec![first];
    if !studies[0].uses.iter().any(|u| covers(&u)) {
        // Part of a program that begins in another folder cannot be read on its own.
        let word = word_at(&text, offset as usize);
        if word.is_empty() || !studies[0].is_part {
            return Ok("null".into());
        }
        studies.extend(study_all(&others(word), &changed));
        let Some(whole) = studies.iter().position(|s| s.uses.iter().any(|u| covers(&u))) else { return Ok("null".into()) };
        studies.swap(0, whole);
    }
    let (here, _) = studies[0].uses.iter().find(covers).cloned().unwrap();
    let name = text[here.lo as usize..here.hi as usize].to_string();

    let is_mine = |studies: &[Study]| {
        let groups = Groups::of(studies);
        let declared = studies[0].uses.iter().find(|u| u.0 == here).map(|u| groups.root(&u.1)).unwrap();
        move |p: &Place| groups.root(p) == declared
    };
    let is_shared = {
        let is_mine = is_mine(&studies);
        let declared = studies[0].uses.iter().map(|u| &u.1).filter(|d| is_mine(d));
        declared.into_iter().any(|d| d.is_library || studies[0].shared.contains(d))
    };
    if is_shared && studies.len() == 1 {
        let mut others = others(&name);
        others.retain(|p| !studies[0].files.contains_key(&full_path(p)));
        studies.extend(study_all(&others, &changed));
    }
    let is_mine = is_mine(&studies);

    let mut all: BTreeSet<Place> = BTreeSet::new();
    let mut declarations: HashSet<Place> = HashSet::new();
    let mut is_library = false;
    let mut files: HashMap<PathBuf, (String, String)> = HashMap::new();
    for s in &studies {
        for (at, declared) in &s.uses {
            if is_mine(declared) {
                all.insert(at.clone());
                is_library |= declared.is_library;
                declarations.insert(declared.clone());
            }
        }
        // It can override something of the library.
        is_library |= s.same.iter().any(|(a, b)| (a.is_library || b.is_library) && is_mine(a));
        for (path, file) in &s.files {
            files.entry(path.clone()).or_insert_with(|| file.clone());
        }
    }

    // To show where things are.
    let mut sources = SourceMap::default();
    let mut ids: HashMap<&PathBuf, u32> = HashMap::new();
    for (path, (shown, text)) in &files {
        ids.insert(path, sources.add(shown.clone(), text.clone(), false));
    }
    let show = |p: &Place| place(&sources, Span { file: ids[&*p.file], lo: p.lo, hi: p.hi });
    let list = |more: &dyn Fn(&Place) -> String| {
        let all: Vec<String> = all.iter().map(|p| format!("{{{}{}}}", show(p), more(p))).collect();
        format!("[{}]", all.join(","))
    };
    let Kind::Rename(new) = &request.kind else {
        let uses = list(&|p| format!(",\"isDeclaration\":{}", declarations.contains(p)));
        return Ok(format!(
            "{{\"name\":{},{},\"isOwn\":{},\"uses\":{uses}}}",
            quoted(&name), show(&here), !is_library
        ));
    };

    let refuse = |why: String| Ok(format!("{{\"error\":{}}}", quoted(&why)));
    if is_library {
        return refuse(format!("`{name}` belongs to the standard library, so it has to keep its name"));
    }
    if studies.iter().flat_map(|s| &s.native).any(|n| declarations.contains(n)) {
        return refuse(format!("`{name}` is the name of a function in C"));
    }
    let (tokens, errors) = lexer::lex(new, 0);
    let is_name = errors.is_empty() && matches!(&tokens[..], [t, end] if matches!(t.tok, Tok::Ident(_)) && end.tok == Tok::Eof);
    if !is_name {
        return refuse(format!("`{new}` cannot be a name"));
    }

    // As in Java, a file is often called like the class in it.
    let mut after = changed.clone();
    let mut moves = Vec::new();
    for d in declarations.iter().filter(|d| studies.iter().any(|s| s.classes.contains(d))) {
        if d.file.file_stem().is_some_and(|s| s == name.as_str()) {
            let ending = d.file.extension().unwrap_or_default();
            let to = d.file.with_file_name(new).with_extension(ending);
            if to.exists() && *new != name {
                return refuse(format!("there is already a file `{}`", short(&driver::shown(&to))));
            }
            let shown = PathBuf::from(&files[&*d.file].0);
            let new_shown = shown.with_file_name(new).with_extension(ending);
            moves.push(format!(
                "{{\"from\":{},\"to\":{}}}",
                quoted(&driver::shown(&shown)), quoted(&driver::shown(&new_shown))
            ));
            after.names.push(((*d.file).clone(), to));
        }
    }
    let mut starts: HashMap<PathBuf, Vec<u32>> = HashMap::new();
    for p in &all {
        starts.entry((*p.file).clone()).or_default().push(p.lo);
    }
    for (path, starts) in &starts {
        let mut text = files[path].1.clone();
        for &at in starts.iter().rev() {
            text.replace_range(at as usize..at as usize + name.len(), new);
        }
        after.texts.insert(path.clone(), text);
    }

    // Where a place is afterwards.
    let moved = |p: &Place| {
        if p.is_library {
            return p.clone();
        }
        let before = starts.get(&*p.file).map_or(0, |s| s.partition_point(|at| *at < p.lo)) as u32;
        let lo = p.lo + before * new.len() as u32 - before * name.len() as u32;
        let size = if all.contains(p) { new.len() as u32 } else { p.hi - p.lo };
        let file = after.names.iter().find(|(old, _)| *old == *p.file).map_or(p.file.clone(), |n| Arc::new(n.1.clone()));
        Place { file, lo, hi: lo + size, is_library: false }
    };
    for old in studies.iter().filter(|s| s.files.keys().any(|f| starts.contains_key(f))) {
        let main = full_path(&old.main);
        let place = after.names.iter().find(|(o, _)| *o == main);
        let main = place.map_or(old.main.clone(), |(_, n)| old.main.with_file_name(n.file_name().unwrap_or_default()));
        let Some(result) = study(&main, &after) else {
            return refuse(format!("the program could not be read with the name `{new}`"));
        };
        if old.has_main && !result.has_main {
            return refuse("programs begin with `main`, so it has to keep its name".into());
        }
        if result.mistakes.len() > old.mistakes.len() {
            let problem = result.mistakes.iter().find(|m| m.contains(&format!("`{new}`"))).unwrap_or(&result.mistakes[0]);
            return refuse(format!("the name `{new}` does not work here: {problem}"));
        }
        let wanted: HashSet<(Place, Place)> = old.uses.iter().map(|(a, b)| (moved(a), moved(b))).collect();
        let got: HashSet<(Place, Place)> = result.uses.iter().cloned().collect();
        if let Some((at, _)) = wanted.symmetric_difference(&got).min() {
            let (shown, text) = &result.files[&*at.file];
            let line = text[..at.lo as usize].matches('\n').count() + 1;
            let what = &text[at.lo as usize..at.hi as usize];
            return refuse(format!("with the name `{new}`, `{what}` would mean something else ({}:{line})", short(shown)));
        }
    }
    let changes = list(&|_| format!(",\"text\":{}", quoted(new)));
    Ok(format!("{{\"changes\":{changes},\"files\":[{}]}}", moves.join(",")))
}
