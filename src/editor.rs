//! What editors ask while somebody writes: `eer check --ask suggest:3:10 file.eer`. Lines and
//! characters begin at 0, and characters are UTF-16 units, as in the Language Server Protocol.

use crate::check::{Ask, Question, MARK};
use crate::diag::{place, quoted, units};
use crate::lexer::{self, Kw, Tok, Token, P};
use crate::source::SourceMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Suggest,
    Explain,
    Call,
    /// All places where the same thing is meant.
    Uses,
    /// The names that have a meaning, for tests.
    Names,
    /// What to change so that it is called like this.
    Rename(String),
}

/// A question, as it stands on the command line.
#[derive(Debug)]
pub struct Request {
    pub kind: Kind,
    line: usize,
    character: usize,
}

/// A text to check for an answer, which is not quite the one in the editor.
pub struct Attempt {
    pub text: String,
    pub question: Question,
    pub offset: u32,
}

impl Request {
    pub fn parse(text: &str) -> Option<Request> {
        let mut parts = text.split(':');
        let kind = match parts.next()? {
            "suggest" => Kind::Suggest,
            "explain" => Kind::Explain,
            "call" => Kind::Call,
            "names" => Kind::Names,
            "uses" => Kind::Uses,
            "rename" => Kind::Rename(String::new()),
            _ => return None,
        };
        let mut request = Request { kind, line: parts.next()?.parse().ok()?, character: parts.next()?.parse().ok()? };
        if let Kind::Rename(name) = &mut request.kind {
            *name = parts.next()?.to_string();
        }
        parts.next().is_none().then_some(request)
    }

    /// The place in the text, in bytes.
    pub fn offset(&self, text: &str) -> usize {
        let mut start = 0;
        for _ in 0..self.line {
            start += text[start..].find('\n').map_or(text.len() - start, |i| i + 1);
        }
        let mut left = self.character;
        for (i, c) in text[start..].char_indices() {
            if left == 0 || c == '\n' {
                return start + i;
            }
            left = left.saturating_sub(c.len_utf16());
        }
        text.len()
    }

    /// What to check, one after the other until there is an answer.
    pub fn attempts(&self, text: &str) -> Vec<Attempt> {
        let offset = self.offset(text);
        match self.kind {
            Kind::Uses | Kind::Rename(_) | Kind::Names => Vec::new(),
            Kind::Explain => {
                vec![Attempt { text: text.into(), question: Question::Explain, offset: offset as u32 }]
            }
            Kind::Suggest => suggest(text, offset),
            Kind::Call => match open_call(text, offset) {
                Some((paren, is_missing)) => {
                    let end = offset;
                    let make = |text| Attempt { text, question: Question::Call, offset: paren };
                    if is_missing {
                        with_mark(text, offset, end, "").into_iter().map(make).collect()
                    } else {
                        let closed = close(text, offset, "", true);
                        [text.to_string()].into_iter().chain(closed).map(make).collect()
                    }
                }
                None => Vec::new(),
            },
        }
    }

    /// The answer in JSON. `text` is the one in the editor.
    pub fn answer(&self, text: &str, sources: &SourceMap, ask: Option<Ask>) -> String {
        match self.kind {
            Kind::Uses | Kind::Rename(_) | Kind::Names => "null".into(),
            Kind::Suggest => suggestions(ask),
            Kind::Explain => match ask.and_then(|a| a.explanation) {
                Some(e) => {
                    let declared = e.declared.map_or("null".into(), |s| format!("{{{}}}", place(sources, s)));
                    format!(
                        "{{{},\"text\":{},\"doc\":{},\"declared\":{declared}}}",
                        place(sources, e.at), quoted(&e.text), quoted(&e.doc)
                    )
                }
                None => "null".into(),
            },
            Kind::Call => signatures(text, self.offset(text), ask),
        }
    }
}

fn suggestions(ask: Option<Ask>) -> String {
    let mut all = ask.map_or(Vec::new(), |a| a.suggestions);
    all.sort_by(|a, b| (a.rank, &a.name).cmp(&(b.rank, &b.name)));
    let all = all.iter().map(|s| {
        format!(
            "{{\"name\":{},\"kind\":\"{}\",\"detail\":{},\"doc\":{},\"takes\":{},\"rank\":{}}}",
            quoted(&s.name), s.kind, quoted(&s.detail), quoted(&s.doc),
            s.takes.map_or("null".into(), |t| t.to_string()), s.rank
        )
    });
    format!("[{}]", all.collect::<Vec<_>>().join(","))
}

fn signatures(text: &str, offset: usize, ask: Option<Ask>) -> String {
    let all = ask.map_or(Vec::new(), |a| a.signatures);
    let (position, name) = argument(text, offset);
    let mut active = Vec::new();
    for s in &all {
        let last = s.names.len().checked_sub(1);
        active.push(match &name {
            Some(name) => s.names.iter().position(|n| n == name),
            None if s.is_variadic => last.map(|l| position.min(l)),
            None => Some(position).filter(|p| last.is_some_and(|l| *p <= l)),
        });
    }
    // The first one with a parameter at this place.
    let best = active.iter().position(|a| a.is_some()).unwrap_or(0);
    if name.is_some() && active.iter().all(|a| a.is_none()) || all.is_empty() {
        return "null".into();
    }
    let shown = all.iter().zip(&active).map(|(s, active)| {
        let params = s.params.iter().map(|p| format!("[{},{}]", units(&s.text[..p.start]), units(&s.text[..p.end])));
        format!(
            "{{\"text\":{},\"doc\":{},\"params\":[{}],\"active\":{}}}",
            quoted(&s.text), quoted(&s.doc), params.collect::<Vec<_>>().join(","),
            active.map_or("null".into(), |a| a.to_string())
        )
    });
    format!("{{\"active\":{best},\"signatures\":[{}]}}", shown.collect::<Vec<_>>().join(","))
}

fn is_word(c: char) -> bool {
    c == '_' || c == '$' || c.is_alphanumeric()
}

fn suggest(text: &str, offset: usize) -> Vec<Attempt> {
    let start = text[..offset].trim_end_matches(is_word).len();
    let end = text.len() - text[offset..].trim_start_matches(is_word).len();
    if text[start..].starts_with(|c: char| c.is_ascii_digit()) {
        return Vec::new();
    }
    // Not in a comment or a text, nor where a new name is needed.
    let marked = format!("{}{MARK}{}", &text[..start], &text[end..]);
    let (tokens, _) = lexer::lex(&marked, 0);
    let Some(at) = tokens.iter().position(|t| matches!(t.tok, Tok::Ident(n) if n.as_str() == MARK)) else {
        return Vec::new();
    };
    let before = at.checked_sub(1).map(|i| &tokens[i].tok);
    let names_something = match before {
        Some(Tok::Ident(n)) => !matches!(n.as_str(), "yield" | "when" | "permits" | "each" | "within"),
        Some(Tok::Kw(k)) => matches!(
            k,
            Kw::Boolean | Kw::Byte | Kw::Char | Kw::Double | Kw::Float | Kw::Int | Kw::Long | Kw::Short | Kw::Ubyte
                | Kw::Uint | Kw::Ulong | Kw::Ushort | Kw::Void | Kw::Class | Kw::Interface | Kw::Enum | Kw::Struct
                | Kw::Package | Kw::Import
        ),
        // `@Override`, `int[] numbers`
        Some(Tok::P(P::RBracket | P::At)) => true,
        Some(Tok::P(P::Gt)) => closes_type(&tokens[..at]),
        _ => false,
    };
    // `3.` is a number, and what comes after an import is a file.
    let is_number = text[..start].strip_suffix('.').is_some_and(|number| {
        number.trim_end_matches(is_word).len() < number.len()
            && number[number.trim_end_matches(is_word).len()..].starts_with(|c: char| c.is_ascii_digit())
    });
    let statement = tokens[..at].iter().rposition(|t| matches!(t.tok, Tok::P(P::Semi | P::LBrace | P::RBrace)));
    let first = &tokens[statement.map_or(0, |i| i + 1)].tok;
    if names_something || is_number || matches!(first, Tok::Kw(Kw::Import | Kw::Package)) {
        return Vec::new();
    }
    let is_new = matches!(before, Some(Tok::Kw(Kw::New)));
    let is_member = matches!(before, Some(Tok::P(P::Dot | P::ColonColon)));
    let has_parens = text[end..].trim_start().starts_with(['(', '<', '[']);
    let texts = with_mark(text, start, end, if is_new && !has_parens { "()" } else { "" });
    let last = texts.len() - 1;
    let attempt = |(i, text)| {
        let is_last = i == last && !is_member;
        Attempt { text, question: Question::Suggest { is_new, is_last }, offset: start as u32 }
    };
    texts.into_iter().enumerate().map(attempt).collect()
}

/// Whether the `>` at the end closes something like `List<int>`, and does not compare.
fn closes_type(tokens: &[Token]) -> bool {
    let mut depth = 0;
    for (i, t) in tokens.iter().enumerate().rev() {
        match t.tok {
            Tok::P(P::Gt) => depth += 1,
            Tok::P(P::Lt) => depth -= 1,
            Tok::P(P::Comma | P::Question | P::LBracket | P::RBracket | P::Dot) | Tok::Ident(_) | Tok::Kw(_) => {}
            _ => return false,
        }
        if depth == 0 {
            let name = i.checked_sub(1).map(|b| &tokens[b].tok);
            return matches!(name, Some(Tok::Ident(n)) if n.as_str().starts_with(char::is_uppercase));
        }
    }
    false
}

/// Puts the mark, and what has to follow it, in place of a part of the text, and closes in several
/// ways what is still open.
fn with_mark(text: &str, start: usize, end: usize, after: &str) -> Vec<String> {
    let mark = format!("{MARK}{after}");
    let plain = format!("{}{mark}{}", &text[..start], &text[end..]);
    let rest = text[end..].lines().next().unwrap_or("");
    let cut = format!("{}{}", &text[..start], &text[end..]);
    let [short, all] = close(&cut, start, &mark, false);
    // At the end of a line, the next one is most likely another statement.
    if rest.trim().is_empty() { vec![short, plain, all] } else { vec![plain, short, all] }
}

/// Adds the missing brackets and a `;` after `offset`: only those since the last `{`, or all of
/// them, without what comes after them.
fn close(text: &str, offset: usize, extra: &str, keeps_line: bool) -> [String; 2] {
    let (tokens, _) = lexer::lex(&text[..offset], 0);
    let mut open = Vec::new();
    for t in &tokens {
        match t.tok {
            Tok::P(p @ (P::LParen | P::LBracket | P::LBrace)) => open.push(p),
            Tok::P(P::RParen | P::RBracket | P::RBrace) => _ = open.pop(),
            _ => {}
        }
    }
    let (before, after) = text.split_at(offset);
    let mut short = format!("{before}{extra}");
    for p in open.iter().rev().take_while(|p| **p != P::LBrace) {
        short.push(if *p == P::LParen { ')' } else { ']' });
    }
    let mut all = format!("{before}{extra}");
    for (i, p) in open.iter().enumerate().rev() {
        all += match p {
            P::LParen => ")",
            P::LBracket => "]",
            _ if i + 1 == open.len() => ";}",
            _ => "}",
        };
        if *p != P::LBrace && i > 0 && open[i - 1] == P::LBrace {
            all.push(';');
        }
    }
    let line = after.find('\n').unwrap_or(after.len());
    let rest = if keeps_line { after } else { &after[line..] };
    [format!("{short};{rest}"), all]
}

/// The `(` of the call around this place, and whether an argument is missing there.
fn open_call(text: &str, offset: usize) -> Option<(u32, bool)> {
    let (tokens, _) = lexer::lex(text, 0);
    let count = tokens.iter().take_while(|t| t.tok != Tok::Eof && t.span.hi as usize <= offset).count();
    let mut depth = 0;
    let mut paren = None;
    for i in (0..count).rev() {
        match tokens[i].tok {
            Tok::P(P::RParen | P::RBracket | P::RBrace) => depth += 1,
            Tok::P(P::LParen | P::LBracket | P::LBrace) if depth > 0 => depth -= 1,
            Tok::P(P::LBrace) => break,
            Tok::P(P::LParen) => {
                let is_call = i > 0
                    && matches!(tokens[i - 1].tok, Tok::Ident(_) | Tok::P(P::Gt) | Tok::Kw(Kw::This | Kw::Super));
                if is_call {
                    paren = Some(tokens[i].span.lo);
                    break;
                }
                // `if (` and the like have no parameters.
                if i > 0 && matches!(tokens[i - 1].tok, Tok::Kw(k) if k != Kw::Return) {
                    break;
                }
            }
            _ => {}
        }
    }
    let ends = |t: &Tok| matches!(t, Tok::Eof | Tok::P(P::RParen | P::RBracket | P::RBrace | P::Comma | P::Semi));
    let next = &tokens[count];
    let is_later = next.span.lo as usize >= offset && text[offset..next.span.lo as usize].contains('\n');
    let waits = matches!(&tokens[count.checked_sub(1)?].tok, Tok::P(p) if !matches!(p, P::RParen | P::RBracket | P::RBrace));
    let is_inside = (next.span.lo as usize) < offset;
    Some((paren?, waits && !is_inside && (ends(&next.tok) || is_later)))
}

/// Which argument is written at this place, and its name if it has one.
fn argument(text: &str, offset: usize) -> (usize, Option<String>) {
    let Some((paren, _)) = open_call(text, offset) else { return (0, None) };
    let (tokens, _) = lexer::lex(text, 0);
    let inside: Vec<_> = tokens
        .iter()
        .skip_while(|t| t.span.lo <= paren)
        .take_while(|t| t.tok != Tok::Eof && (t.span.lo as usize) < offset)
        .collect();
    let (mut depth, mut count, mut start) = (0i32, 0, 0);
    for (i, t) in inside.iter().enumerate() {
        match t.tok {
            Tok::P(P::LParen | P::LBracket | P::LBrace) => depth += 1,
            Tok::P(P::RParen | P::RBracket | P::RBrace) => depth -= 1,
            Tok::P(P::Comma) if depth == 0 => (count, start) = (count + 1, i + 1),
            _ => {}
        }
    }
    let name = match inside.get(start..start + 2) {
        Some([name, eq]) => match (&name.tok, &eq.tok) {
            (Tok::Ident(n), Tok::P(P::Eq)) => Some(n.to_string()),
            _ => None,
        },
        _ => None,
    };
    (count, name)
}
