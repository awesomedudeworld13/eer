//! Splits a large program into parts, which the C compiler can work on at the same time.
//!
//! All parts are made from one text: `EER_PART` says which of them to compile. Small functions
//! are in every part, so that they can still be inlined everywhere. Each of the others is in one
//! part, together with the rest of its class, and so is all data.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

/// Programs with less C code than this stay in one piece.
const PART_SIZE: usize = 250_000;
const MOST_PARTS: usize = 8;
/// Functions with at most this much code are in every part.
const SMALL: usize = 600;

pub(super) struct Function {
    pub id: u32,
    /// Functions of the same class have the same group.
    pub group: String,
    /// C code can call it by its name, so there can only be one.
    pub exported: bool,
    /// Always inlined, so every part needs it.
    pub inline: bool,
    pub code: String,
}

/// How many parts a program with this much code gets.
pub(super) fn count(size: usize) -> usize {
    (size / PART_SIZE + 1).min(MOST_PARTS)
}

pub(super) struct Parts {
    /// The part that each large function is in.
    of: HashMap<u32, usize>,
    /// Functions that other parts call.
    shared: BTreeSet<u32>,
}

impl Parts {
    /// Distributes the functions. `rest` is the code that every part has.
    pub(super) fn new(functions: &[Function], rest: &[&str], count: usize) -> Parts {
        let large = |f: &&Function| f.exported || (!f.inline && size(&f.code) > SMALL);
        let mut groups: BTreeMap<&str, (usize, Vec<u32>)> = BTreeMap::new();
        for f in functions.iter().filter(large) {
            let group = groups.entry(&f.group).or_default();
            group.0 += f.code.len();
            group.1.push(f.id);
        }
        let mut groups: Vec<_> = groups.into_values().collect();
        groups.sort_by_key(|(size, _)| std::cmp::Reverse(*size));
        let mut sizes = vec![0; count];
        let mut of = HashMap::new();
        for (size, ids) in groups {
            let part = (0..count).min_by_key(|p| sizes[*p]).unwrap();
            sizes[part] += size;
            of.extend(ids.into_iter().map(|id| (id, part)));
        }
        let mut shared = BTreeSet::new();
        for f in functions {
            let home = of.get(&f.id);
            shared.extend(mentioned(&f.code).filter(|id| home.is_none() || of.get(id) != home));
        }
        shared.extend(rest.iter().flat_map(|text| mentioned(text)));
        shared.retain(|id| of.contains_key(id));
        Parts { of, shared }
    }

    /// The declaration or the code of a function, visible for other parts if they need it.
    pub(super) fn linkage(&self, id: u32, code: &str) -> String {
        match self.shared.contains(&id) {
            true => code.replacen("static ", "EER_HIDDEN ", 1),
            false => code.into(),
        }
    }

    pub(super) fn code(&self, functions: &[Function]) -> String {
        let mut out = String::new();
        for f in functions.iter().filter(|f| !self.of.contains_key(&f.id)) {
            out.push_str(&f.code);
        }
        for part in 0..=self.of.values().copied().max().unwrap_or(0) {
            let _ = write!(out, "\n#if EER_PART == {part}\n");
            for f in functions.iter().filter(|f| self.of.get(&f.id) == Some(&part)) {
                out.push_str(&self.linkage(f.id, &f.code));
            }
            out.push_str("\n#endif\n");
        }
        out
    }
}

/// How much code this is, without the notes that say where it is from.
fn size(code: &str) -> usize {
    code.lines().filter(|l| !l.starts_with("#line")).map(|l| l.trim_start().len()).sum()
}

/// The numbers of the functions that C code mentions.
fn mentioned(code: &str) -> impl Iterator<Item = u32> + '_ {
    let words = code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_');
    words.filter_map(|w| w.strip_prefix('f')?.split_once('_')?.0.parse().ok())
}

/// Definitions of data, one per line. The first part has them, and the others only learn that
/// they exist.
pub(super) fn data(definitions: &str) -> String {
    let (mut everywhere, mut first, mut others) = (String::new(), String::new(), String::new());
    let mut is_table = false;
    for line in definitions.lines() {
        let to = match line.strip_prefix("static ") {
            // Constant numbers are in every part, because the compiler may want to look at them.
            _ if is_table || line.contains("[] = {") => {
                is_table = line != "};";
                &mut everywhere
            }
            Some(definition) => {
                let end = definition.find(" = ").or(definition.find(';')).unwrap_or(definition.len());
                let _ = writeln!(others, "extern EER_HIDDEN {};", &definition[..end]);
                let _ = write!(first, "EER_HIDDEN ");
                let _ = writeln!(first, "{definition}");
                continue;
            }
            None if line.starts_with("const ") => &mut first,
            None => &mut everywhere,
        };
        let _ = writeln!(to, "{line}");
    }
    format!("{everywhere}#if EER_PART == 0\n{first}#else\n{others}#endif\n")
}

/// Code that only the first part has.
pub(super) fn only_first(code: &str) -> String {
    format!("\n#if EER_PART == 0\n{code}\n#endif\n")
}
