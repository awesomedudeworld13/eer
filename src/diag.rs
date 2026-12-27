//! Error messages: what went wrong, where, and how to fix it.

use crate::source::{SourceMap, Span};
use std::fmt::Write;

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub span: Span,
    pub message: String,
    /// Short text printed beside the underlined code.
    pub label: String,
    /// Suggestions, each on its own line.
    pub help: Vec<String>,
    /// Related places in the source.
    pub notes: Vec<(Span, String)>,
}

impl Diagnostic {
    pub fn error(span: Span, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            span,
            message: message.into(),
            label: String::new(),
            help: Vec::new(),
            notes: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help.push(help.into());
        self
    }

    pub fn note(mut self, span: Span, note: impl Into<String>) -> Self {
        self.notes.push((span, note.into()));
        self
    }
}

struct Style {
    color: bool,
}

impl Style {
    fn paint(&self, code: &str, text: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }
}

/// Renders a diagnostic in the style of modern compilers:
///
/// ```text
/// error: cannot use `str` where `int` is expected
///  --> main.eer:3:13
///   |
/// 3 |     int x = "hello"
///   |             ^^^^^^^ expected `int`, found `str`
///   = help: convert it with `int(...)`
/// ```
pub fn render(sources: &SourceMap, d: &Diagnostic, color: bool) -> String {
    let style = Style { color };
    let code = "1;31";
    let mut out = String::new();
    let _ = writeln!(out, "{}: {}", style.paint(code, "error"), style.paint("1", &d.message));
    render_snippet(&mut out, sources, d.span, &d.label, code, &style);
    for (span, note) in &d.notes {
        let _ = writeln!(out, "{}: {}", style.paint("1;36", "note"), note);
        render_snippet(&mut out, sources, *span, "", "1;36", &style);
    }
    let gutter = gutter_width(sources, d.span);
    for help in &d.help {
        let _ = writeln!(out, "{:gutter$} {} {}", "", style.paint("1;34", "= help:"), help);
    }
    out
}

/// All mistakes for an editor. Lines and columns begin at 0, and a column counts UTF-16 units, as
/// in the Language Server Protocol.
pub fn json(sources: &SourceMap, diags: &[Diagnostic]) -> String {
    let place = |span: Span| place(sources, span);
    let list = |items: Vec<String>| format!("[{}]", items.join(","));
    list(diags.iter().map(|d| {
        let notes = d.notes.iter().map(|(span, text)| format!("{{{},\"message\":{}}}", place(*span), quoted(text)));
        format!(
            "{{{},\"message\":{},\"label\":{},\"help\":{},\"notes\":{}}}",
            place(d.span), quoted(&d.message), quoted(&d.label),
            list(d.help.iter().map(|h| quoted(h)).collect()), list(notes.collect())
        )
    }).collect())
}

/// A text in JSON.
pub fn quoted(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}

pub fn units(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// The fields of a JSON object that say where something is.
pub fn place(sources: &SourceMap, span: Span) -> String {
    let file = sources.file(span.file);
    let at = |offset: u32| {
        let (line, col) = file.line_col(offset);
        let units: usize = file.line_text(line).chars().take(col - 1).map(char::len_utf16).sum();
        format!("{{\"line\":{},\"character\":{units}}}", line - 1)
    };
    format!(
        "\"file\":{},\"isLibrary\":{},\"start\":{},\"end\":{}",
        quoted(&file.name), file.is_std, at(span.lo), at(span.hi)
    )
}

fn gutter_width(sources: &SourceMap, span: Span) -> usize {
    sources.file(span.file).line_col(span.lo).0.to_string().len()
}

fn render_snippet(
    out: &mut String,
    sources: &SourceMap,
    span: Span,
    label: &str,
    code: &str,
    style: &Style,
) {
    let file = sources.file(span.file);
    let (line, col) = file.line_col(span.lo);
    let gutter = line.to_string().len();
    let bar = style.paint("1;34", "|");
    let arrow = style.paint("1;34", "-->");
    let _ = writeln!(out, "{:gutter$}{} {}:{}:{}", "", arrow, file.name, line, col);
    let text = file.line_text(line);
    let _ = writeln!(out, "{:gutter$} {}", "", bar);
    let _ = writeln!(
        out,
        "{} {} {}",
        style.paint("1;34", &line.to_string()),
        bar,
        text.replace('\t', "    ")
    );
    // Underline the part of the span that lies on its first line.
    let line_len = text.chars().count();
    let (end_line, end_col) = file.line_col(span.hi);
    let last = if end_line == line { end_col } else { line_len + 1 };
    let width = last.saturating_sub(col).max(1);
    let pad: usize = text.chars().take(col - 1).map(|c| if c == '\t' { 4 } else { 1 }).sum();
    let mut marks = "^".repeat(width);
    if !label.is_empty() {
        marks.push(' ');
        marks.push_str(label);
    }
    let _ = writeln!(out, "{:gutter$} {} {:pad$}{}", "", bar, "", style.paint(code, &marks));
}

/// The closest name to `name`, if one is close enough to be a likely typo.
pub fn closest<'a>(name: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let length = name.chars().count();
    // Every one-letter name is close to every other.
    let limit = if length == 1 { 0 } else { (length / 3).max(1) };
    // Of several, the one that also has the same capital letters: for `limt`, `limit` and not `List`.
    let mut best: Option<(usize, usize, &str)> = None;
    for c in candidates {
        if c == name {
            continue;
        }
        let d = edit_distance(&name.to_lowercase(), &c.to_lowercase());
        if d <= limit && best.is_none_or(|(b, ..)| d <= b) {
            let new = (d, edit_distance(name, c), c);
            best = Some(best.map_or(new, |old| old.min(new)));
        }
    }
    best.map(|(.., s)| s)
}

/// Edit distance where a swap of neighbours costs one.
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[a.len()][b.len()]
}
