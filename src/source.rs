//! Source files, byte spans into them, and interned names.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;

/// A byte range in one source file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Span {
    pub file: u32,
    pub lo: u32,
    pub hi: u32,
}

impl Span {
    pub fn new(file: u32, lo: usize, hi: usize) -> Span {
        Span { file, lo: lo as u32, hi: hi as u32 }
    }

    /// The smallest span that covers both `self` and `other`.
    pub fn to(self, other: Span) -> Span {
        if self.file != other.file {
            return self;
        }
        Span { file: self.file, lo: self.lo.min(other.lo), hi: self.hi.max(other.hi) }
    }
}

pub struct SourceFile {
    /// The path as shown in messages.
    pub name: String,
    pub text: String,
    /// True for the standard library that ships inside the compiler.
    pub is_std: bool,
    line_starts: Vec<u32>,
}

impl SourceFile {
    /// One-based line and column (in characters) of a byte offset.
    pub fn line_col(&self, offset: u32) -> (usize, usize) {
        let line = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let start = self.line_starts[line] as usize;
        let end = (offset as usize).min(self.text.len());
        let col = self.text.get(start..end).map_or(end - start, |s| s.chars().count());
        (line + 1, col + 1)
    }

    /// The text of a one-based line, without its line break.
    pub fn line_text(&self, line: usize) -> &str {
        let start = self.line_starts[line - 1] as usize;
        let end = self.line_starts.get(line).map_or(self.text.len(), |&e| e as usize);
        self.text[start..end].trim_end_matches(['\n', '\r'])
    }
}

#[derive(Default)]
pub struct SourceMap {
    pub files: Vec<SourceFile>,
}

impl SourceFile {
    /// Files in Java's own language, where all of its types are allowed.
    pub fn is_java(&self) -> bool {
        self.name.ends_with(".java")
    }
}

impl SourceMap {
    pub fn add(&mut self, name: String, text: String, is_std: bool) -> u32 {
        let mut line_starts = vec![0u32];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i as u32 + 1);
            }
        }
        self.files.push(SourceFile { name, text, is_std, line_starts });
        self.files.len() as u32 - 1
    }

    pub fn file(&self, id: u32) -> &SourceFile {
        &self.files[id as usize]
    }

    pub fn line_of(&self, span: Span) -> usize {
        self.file(span.file).line_col(span.lo).0
    }

    /// The text of a number as it was written, without `_`, and the base of its digits.
    pub fn number_of(&self, span: Span) -> (String, u32) {
        let text = self.text_of(span).replace('_', "").to_lowercase();
        match text.as_bytes() {
            [b'0', b'x', ..] => (text[2..].to_string(), 16),
            [b'0', b'b', ..] => (text[2..].to_string(), 2),
            [b'0', b'0'..=b'9', ..] if text.bytes().all(|b| b.is_ascii_digit()) => (text[1..].to_string(), 8),
            _ => (text, 10),
        }
    }

    pub fn text_of(&self, span: Span) -> &str {
        &self.file(span.file).text[span.lo as usize..span.hi as usize]
    }

    pub fn is_std(&self, span: Span) -> bool {
        self.file(span.file).is_std
    }
}

/// An interned name. Comparing and copying one is as cheap as an integer.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Sym(u32);

#[derive(Default)]
struct Interner {
    map: HashMap<&'static str, u32>,
    names: Vec<&'static str>,
}

thread_local! {
    static INTERNER: RefCell<Interner> = RefCell::new(Interner::default());
}

impl Sym {
    pub fn new(s: &str) -> Sym {
        INTERNER.with(|i| {
            let mut i = i.borrow_mut();
            if let Some(&id) = i.map.get(s) {
                return Sym(id);
            }
            // The compiler is a short-lived process, so names live until it exits.
            let leaked: &'static str = Box::leak(s.to_string().into_boxed_str());
            let id = i.names.len() as u32;
            i.names.push(leaked);
            i.map.insert(leaked, id);
            Sym(id)
        })
    }

    pub fn as_str(self) -> &'static str {
        INTERNER.with(|i| i.borrow().names[self.0 as usize])
    }
}

impl fmt::Display for Sym {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Debug for Sym {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "`{}`", self.as_str())
    }
}
