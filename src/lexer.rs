//! Turns source text into tokens. The rules are Java's, plus a few extra operators and keywords
//! for hardware access.

use crate::diag::Diagnostic;
use crate::source::{Span, Sym};
use std::rc::Rc;

macro_rules! keywords {
    ($($name:ident = $text:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Kw { $($name),* }

        impl Kw {
            pub fn from_str(s: &str) -> Option<Kw> {
                match s { $($text => Some(Kw::$name),)* _ => None }
            }
            pub fn text(self) -> &'static str {
                match self { $(Kw::$name => $text),* }
            }
        }
    };
}

// `var`, `record`, `yield`, `operator`, `asm` and `sizeof` are recognised by the parser from
// their position, so programs can still use them as names.
keywords! {
    Abstract = "abstract", Assert = "assert", Break = "break", Case = "case", Catch = "catch",
    Class = "class", Const = "const", Continue = "continue", Default = "default", Do = "do",
    Else = "else", Enum = "enum", Extends = "extends", Final = "final", Finally = "finally",
    For = "for", Goto = "goto", If = "if", Implements = "implements", Import = "import",
    Instanceof = "instanceof", Interface = "interface", Native = "native", New = "new",
    Package = "package", Private = "private", Protected = "protected", Public = "public",
    Return = "return", Static = "static", Struct = "struct", Super = "super", Switch = "switch",
    Synchronized = "synchronized", This = "this", Throw = "throw", Throws = "throws",
    Transient = "transient", Try = "try", Unsafe = "unsafe", Volatile = "volatile",
    While = "while", True = "true", False = "false", Null = "null",
    Void = "void", Boolean = "boolean", Char = "char",
    Byte = "byte", Short = "short", Int = "int", Long = "long",
    Ubyte = "ubyte", Ushort = "ushort", Uint = "uint", Ulong = "ulong",
    Float = "float", Double = "double",
}

macro_rules! puncts {
    ($($name:ident = $text:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum P { $($name),* }

        impl P {
            pub fn text(self) -> &'static str {
                match self { $(P::$name => $text),* }
            }
        }

        /// All punctuation. Longer tokens come first so that the lexer can take the first match.
        const PUNCTS: &[(&str, P)] = &[$(($text, P::$name)),*];
    };
}

// `>>` and `>>=` are deliberately missing: the parser joins adjacent `>` tokens, so that
// `List<List<int>>` needs no space.
puncts! {
    ShlEq = "<<=", Ellipsis = "...", OrElseEq = "??=", DotEq = ".=",
    Shl = "<<", Le = "<=", Ge = ">=", EqEq = "==", Ne = "!=", AndAnd = "&&", OrOr = "||",
    PlusPlus = "++", MinusMinus = "--", PlusEq = "+=", MinusEq = "-=", StarEq = "*=",
    SlashEq = "/=", PercentEq = "%=", AmpEq = "&=", PipeEq = "|=", CaretEq = "^=",
    Arrow = "->", ColonColon = "::",
    LParen = "(", RParen = ")", LBracket = "[", RBracket = "]", LBrace = "{", RBrace = "}",
    Comma = ",", Semi = ";", Colon = ":", Dot = ".", OrElse = "??", SafeDot = "?.", Question = "?", Bang = "!", Eq = "=",
    Plus = "+", Minus = "-", Star = "*", Slash = "/", Percent = "%", Amp = "&", Pipe = "|",
    Caret = "^", Tilde = "~", Lt = "<", Gt = ">", At = "@",
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntSuffix {
    None,
    /// `10L`
    Long,
    /// `10U`
    Uint,
    /// `10UL`
    Ulong,
    /// More than 64 bits. The source text has the digits.
    Big,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Ident(Sym),
    Kw(Kw),
    P(P),
    /// `decimal` is false for hexadecimal, binary and octal numbers, which may set the sign bit.
    Int { value: u64, suffix: IntSuffix, decimal: bool },
    Float { value: f64, single: bool },
    Str(Rc<str>),
    Char(u32),
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

impl Tok {
    /// How the token is named in error messages.
    pub fn describe(&self) -> String {
        match self {
            Tok::Ident(s) => format!("`{s}`"),
            Tok::Kw(k) => format!("`{}`", k.text()),
            Tok::P(p) => format!("`{}`", p.text()),
            Tok::Int { value, .. } => format!("number `{value}`"),
            Tok::Float { value, .. } => format!("number `{value}`"),
            Tok::Str(_) => "a string".into(),
            Tok::Char(_) => "a character".into(),
            Tok::Eof => "end of file".into(),
        }
    }
}

struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    file: u32,
    diags: Vec<Diagnostic>,
}

pub fn lex(src: &str, file: u32) -> (Vec<Token>, Vec<Diagnostic>) {
    let mut lx = Lexer { src, bytes: src.as_bytes(), pos: 0, file, diags: Vec::new() };
    // A `#!` line lets a program be executable, as in Java.
    if src.starts_with("#!") {
        lx.skip_line();
    }
    let mut tokens = Vec::new();
    loop {
        let t = lx.next_token();
        let done = t.tok == Tok::Eof;
        tokens.push(t);
        if done {
            return (tokens, lx.diags);
        }
    }
}

impl<'a> Lexer<'a> {
    fn peek(&self) -> u8 {
        self.peek_at(0)
    }

    fn peek_at(&self, n: usize) -> u8 {
        self.bytes.get(self.pos + n).copied().unwrap_or(0)
    }

    fn at_end(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek_char(&self) -> char {
        self.src[self.pos..].chars().next().unwrap_or('\0')
    }

    fn span_from(&self, start: usize) -> Span {
        Span::new(self.file, start, self.pos)
    }

    fn error(&mut self, span: Span, msg: impl Into<String>) {
        self.diags.push(Diagnostic::error(span, msg));
    }

    fn skip_line(&mut self) {
        while !self.at_end() && self.peek() != b'\n' {
            self.pos += 1;
        }
    }

    fn skip_space(&mut self) {
        while !self.at_end() {
            match self.peek() {
                b' ' | b'\t' | b'\r' | b'\n' | 0x0c => self.pos += 1,
                b'/' if self.peek_at(1) == b'/' => self.skip_line(),
                b'/' if self.peek_at(1) == b'*' => {
                    let start = self.pos;
                    match self.src[start + 2..].find("*/") {
                        Some(len) => self.pos = start + 2 + len + 2,
                        None => {
                            self.pos = self.bytes.len();
                            let span = Span::new(self.file, start, start + 2);
                            self.error(span, "this comment is never closed");
                        }
                    }
                }
                // A byte order mark at the start of the file.
                0xEF if self.pos == 0 && self.src.starts_with('\u{feff}') => self.pos += 3,
                _ => return,
            }
        }
    }

    fn next_token(&mut self) -> Token {
        self.skip_space();
        let start = self.pos;
        if self.at_end() {
            return Token { tok: Tok::Eof, span: self.span_from(start) };
        }
        let c = self.peek();
        let tok = if c.is_ascii_digit() || (c == b'.' && self.peek_at(1).is_ascii_digit()) {
            self.number()
        } else if self.src[self.pos..].starts_with("\"\"\"") {
            self.text_block()
        } else if c == b'"' {
            self.string()
        } else if c == b'\'' {
            self.character()
        } else if is_name_start(self.peek_char()) {
            self.word()
        } else if let Some(p) = self.punct() {
            Tok::P(p)
        } else {
            let ch = self.peek_char();
            self.pos += ch.len_utf8();
            let mut d = Diagnostic::error(self.span_from(start), format!("unexpected character `{ch}`"));
            if ch == '#' {
                let is_include = self.src[self.pos..].trim_start().starts_with("include");
                d = d.help(match is_include {
                    true => "the standard library is always there; `import file;` takes in a file of yours",
                    false => "comments start with `//`",
                });
                self.skip_line();
            } else if ch == '`' {
                d = d.help("a text stands in double quotes: \"...\"");
                self.skip_line();
            }
            self.diags.push(d);
            return self.next_token();
        };
        Token { tok, span: self.span_from(start) }
    }

    fn word(&mut self) -> Tok {
        let start = self.pos;
        while !self.at_end() {
            let c = self.peek_char();
            if !is_name_start(c) && !c.is_numeric() {
                break;
            }
            self.pos += c.len_utf8();
        }
        let text = &self.src[start..self.pos];
        match Kw::from_str(text) {
            Some(k) => Tok::Kw(k),
            None => Tok::Ident(Sym::new(text)),
        }
    }

    fn punct(&mut self) -> Option<P> {
        let rest = &self.bytes[self.pos..];
        // `x ?.5 : 1` has a number behind the `?`, and `int?... all` has dots.
        let is_apart = rest.starts_with(b"?.") && rest.get(2).is_some_and(|c| c.is_ascii_digit() || *c == b'.');
        let &(text, p) = PUNCTS.iter().find(|(t, _)| rest.starts_with(t.as_bytes()) && !(is_apart && t.len() > 1))?;
        self.pos += text.len();
        Some(p)
    }

    fn digits(&mut self) {
        while self.peek().is_ascii_digit() || self.peek() == b'_' {
            self.pos += 1;
        }
    }

    fn number(&mut self) -> Tok {
        let start = self.pos;
        let prefix_radix = match (self.peek(), self.peek_at(1)) {
            (b'0', b'x' | b'X') => Some(16),
            (b'0', b'b' | b'B') => Some(2),
            _ => None,
        };
        if let Some(radix) = prefix_radix {
            self.pos += 2;
            let digits_start = self.pos;
            if let (16, Some(float)) = (radix, self.hex_float(start)) {
                return float;
            }
            // Take every letter that is not a suffix, so that `0b12` is reported as one number.
            while self.peek().is_ascii_alphanumeric() || self.peek() == b'_' {
                if matches!(self.peek(), b'l' | b'L' | b'u' | b'U') {
                    break;
                }
                self.pos += 1;
            }
            let digits = self.src[digits_start..self.pos].replace('_', "");
            return self.int_literal(&digits, radix, start);
        }
        self.digits();
        let mut is_float = false;
        if self.peek() == b'.' && !is_name_start(self.src[self.pos + 1..].chars().next().unwrap_or(' ')) {
            is_float = true;
            self.pos += 1;
            self.digits();
        }
        if matches!(self.peek(), b'e' | b'E') {
            let sign = usize::from(matches!(self.peek_at(1), b'+' | b'-'));
            if self.peek_at(1 + sign).is_ascii_digit() {
                is_float = true;
                self.pos += 1 + sign;
                self.digits();
            }
        }
        let text = self.src[start..self.pos].replace('_', "");
        let float_suffix = matches!(self.peek(), b'f' | b'F' | b'd' | b'D')
            && !is_name_start(self.src[self.pos + 1..].chars().next().unwrap_or(' '))
            && !self.peek_at(1).is_ascii_digit();
        if is_float || float_suffix {
            let single = float_suffix && matches!(self.peek(), b'f' | b'F');
            self.pos += usize::from(float_suffix);
            self.reject_suffix(start);
            let value = if single {
                f64::from(text.parse::<f32>().unwrap_or(0.0))
            } else {
                text.parse::<f64>().unwrap_or(0.0)
            };
            if value.is_infinite() {
                let span = self.span_from(start);
                self.error(span, "this number is too large");
            }
            return Tok::Float { value, single };
        }
        // As in Java and C, a leading zero means octal.
        if text.len() > 1 && text.starts_with('0') {
            return self.int_literal(&text[1..], 8, start);
        }
        self.int_literal(&text, 10, start)
    }

    /// `0x1.8p1` is 1.5 * 2, as in Java and C.
    fn hex_float(&mut self, start: usize) -> Option<Tok> {
        let rest = &self.src[self.pos..];
        let is_digit = |c: char| c.is_ascii_hexdigit() || c == '_';
        let whole = rest.find(|c| !is_digit(c)).unwrap_or(rest.len());
        let mut end = whole;
        if rest[end..].starts_with('.') {
            end += 1;
            end += rest[end..].find(|c| !is_digit(c)).unwrap_or(rest.len() - end);
        }
        if !rest[end..].starts_with(['p', 'P']) {
            return None;
        }
        let (mut value, mut exp) = (0u64, 0i32);
        for (i, c) in rest[..end].char_indices() {
            let Some(digit) = c.to_digit(16) else { continue };
            exp -= if i > whole { 4 } else { 0 };
            if value >> 58 == 0 {
                value = value << 4 | u64::from(digit);
            } else {
                // Further digits only matter for rounding.
                value |= u64::from(digit != 0);
                exp += 4;
            }
        }
        self.pos += end + 1;
        let negative = self.peek() == b'-';
        self.pos += usize::from(matches!(self.peek(), b'+' | b'-'));
        let digits = self.pos;
        self.digits();
        let power = self.src[digits..self.pos].replace('_', "").parse().unwrap_or(99_999i32);
        exp += if negative { -power } else { power }.clamp(-99_999, 99_999);
        let single = matches!(self.peek(), b'f' | b'F');
        self.pos += usize::from(single || matches!(self.peek(), b'd' | b'D'));
        self.reject_suffix(start);
        let value = if single { scale(value, exp, 24, -149) } else { scale(value, exp, 53, -1074) };
        Some(Tok::Float { value, single })
    }

    fn int_literal(&mut self, digits: &str, radix: u32, start: usize) -> Tok {
        let suffix = self.int_suffix();
        self.reject_suffix(start);
        let value = match u64::from_str_radix(digits, radix) {
            Ok(v) => v,
            Err(e) if suffix == IntSuffix::None && *e.kind() == std::num::IntErrorKind::PosOverflow => {
                return Tok::Int { value: u64::MAX, suffix: IntSuffix::Big, decimal: radix == 10 };
            }
            Err(e) => {
                let span = self.span_from(start);
                let mut d = match e.kind() {
                    std::num::IntErrorKind::PosOverflow => {
                        Diagnostic::error(span, "this number does not fit in 64 bits")
                    }
                    std::num::IntErrorKind::Empty => {
                        Diagnostic::error(span, "this number has no digits")
                    }
                    _ => Diagnostic::error(span, format!("this is not a valid base-{radix} number")),
                };
                if radix == 8 {
                    d = d.help("a leading zero means base 8, as in Java; remove it for base 10");
                }
                self.diags.push(d);
                0
            }
        };
        Tok::Int { value, suffix, decimal: radix == 10 }
    }

    fn int_suffix(&mut self) -> IntSuffix {
        let rest = self.src[self.pos..].to_ascii_uppercase();
        for (text, suffix) in
            [("UL", IntSuffix::Ulong), ("LU", IntSuffix::Ulong), ("L", IntSuffix::Long), ("U", IntSuffix::Uint)]
        {
            if rest.starts_with(text) {
                self.pos += text.len();
                return suffix;
            }
        }
        IntSuffix::None
    }

    /// Reports letters stuck to the end of a number, as in `12abc`.
    fn reject_suffix(&mut self, start: usize) {
        if !is_name_start(self.peek_char()) || self.at_end() {
            return;
        }
        let suffix_start = self.pos;
        self.word();
        let text = self.src[start..self.pos].to_string();
        let (number, name) = text.split_at(suffix_start - start);
        let d = Diagnostic::error(self.span_from(start), format!("`{text}` is neither a number nor a name"))
            .help(format!("a name cannot start with a digit, and times is written `{number} * {name}`"));
        self.diags.push(d);
    }

    fn string(&mut self) -> Tok {
        let start = self.pos;
        self.pos += 1;
        let mut text = String::new();
        loop {
            if self.at_end() || self.peek() == b'\n' {
                let span = Span::new(self.file, start, start + 1);
                self.diags.push(
                    Diagnostic::error(span, "this string is never closed")
                        .help("put a `\"` at its end, or use a text block for several lines: \"\"\"...\"\"\""),
                );
                break;
            }
            match self.peek() {
                b'"' => {
                    self.pos += 1;
                    break;
                }
                b'\\' => self.escape(&mut text),
                _ => {
                    let ch = self.peek_char();
                    self.pos += ch.len_utf8();
                    text.push(ch);
                }
            }
        }
        Tok::Str(Rc::from(text))
    }

    /// `"""` text blocks follow Java's rules: the shared indentation and trailing spaces go away.
    fn text_block(&mut self) -> Tok {
        let start = self.pos;
        self.pos += 3;
        while matches!(self.peek(), b' ' | b'\t' | b'\r') {
            self.pos += 1;
        }
        if self.peek() == b'\n' {
            self.pos += 1;
        } else {
            let span = Span::new(self.file, start, start + 3);
            self.error(span, "the text of a text block starts on the next line");
        }
        let body_start = self.pos;
        loop {
            if self.at_end() {
                let span = Span::new(self.file, start, start + 3);
                self.error(span, "this text block is never closed");
                return Tok::Str(Rc::from(""));
            }
            if self.src[self.pos..].starts_with("\"\"\"") {
                break;
            }
            if self.peek() == b'\\' {
                self.pos += 1;
            }
            self.pos += self.peek_char().len_utf8();
        }
        let body_end = self.pos;
        let body = &self.src[body_start..body_end];
        // The indentation to remove is that of the least indented line. The line holding the
        // closing quotes counts, even when it is otherwise blank.
        let lines: Vec<&str> = body.split('\n').collect();
        let last = lines.len() - 1;
        let indent = lines
            .iter()
            .enumerate()
            .filter(|(i, l)| *i == last || !l.trim().is_empty())
            .map(|(_, l)| l.len() - l.trim_start_matches([' ', '\t']).len())
            .min()
            .unwrap_or(0);
        let mut offsets = Vec::new();
        let mut offset = body_start;
        for line in &lines {
            offsets.push(offset);
            offset += line.len() + 1;
        }
        let mut text = String::new();
        for (i, line) in lines.iter().enumerate() {
            let kept = line.trim_end_matches([' ', '\t', '\r']);
            let from = offsets[i] + indent.min(line.len());
            let to = offsets[i] + kept.len();
            self.pos = from;
            let mut joined = false;
            while self.pos < to {
                if self.peek() == b'\\' && self.pos + 1 == to {
                    // A backslash at the end of a line joins it to the next.
                    joined = true;
                    break;
                }
                if self.peek() == b'\\' {
                    self.escape(&mut text);
                } else {
                    let ch = self.peek_char();
                    self.pos += ch.len_utf8();
                    text.push(ch);
                }
            }
            if i != last && !joined {
                text.push('\n');
            }
        }
        self.pos = body_end + 3;
        Tok::Str(Rc::from(text))
    }

    fn character(&mut self) -> Tok {
        let start = self.pos;
        self.pos += 1;
        let mut text = String::new();
        while !self.at_end() && self.peek() != b'\n' && self.peek() != b'\'' {
            if self.peek() == b'\\' {
                self.escape(&mut text);
            } else {
                let ch = self.peek_char();
                self.pos += ch.len_utf8();
                text.push(ch);
            }
        }
        if self.peek() == b'\'' {
            self.pos += 1;
        } else {
            let span = Span::new(self.file, start, start + 1);
            self.error(span, "this character is never closed");
            return Tok::Char(0);
        }
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Tok::Char(c as u32),
            _ => {
                let span = self.span_from(start);
                self.diags.push(
                    Diagnostic::error(span, "single quotes hold exactly one character")
                        .help("strings use double quotes: \"...\""),
                );
                Tok::Str(Rc::from(text))
            }
        }
    }

    fn escape(&mut self, out: &mut String) {
        let start = self.pos;
        self.pos += 1;
        let c = self.peek_char();
        self.pos += c.len_utf8();
        match c {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            'b' => out.push('\x08'),
            'f' => out.push('\x0c'),
            's' => out.push(' '),
            '\\' | '"' | '\'' => out.push(c),
            '0'..='7' => {
                let mut value = c as u32 - '0' as u32;
                let max_digits = if value <= 3 { 3 } else { 2 };
                for _ in 1..max_digits {
                    if !matches!(self.peek(), b'0'..=b'7') {
                        break;
                    }
                    value = value * 8 + u32::from(self.peek() - b'0');
                    self.pos += 1;
                }
                out.push(char::from_u32(value).unwrap_or('\0'));
            }
            'u' => {
                let mut value = self.unicode_escape(start);
                // Java writes characters above U+FFFF as a pair of escapes.
                if matches!(value, Some(0xD800..=0xDBFF)) && self.src[self.pos..].starts_with("\\u") {
                    self.pos += 2;
                    let low = self.unicode_escape(start);
                    value = match (value, low) {
                        (Some(high), Some(low @ 0xDC00..=0xDFFF)) => {
                            Some(0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00))
                        }
                        _ => None,
                    };
                }
                match value.and_then(char::from_u32) {
                    Some(c) => out.push(c),
                    None => {
                        let span = self.span_from(start);
                        self.error(span, "this escape is not a valid Unicode character");
                    }
                }
            }
            _ => {
                let span = self.span_from(start);
                self.diags.push(
                    Diagnostic::error(span, format!("unknown escape `\\{c}`"))
                        .help("write `\\\\` for a backslash"),
                );
                out.push(c);
            }
        }
    }

    /// Reads the four digits after `\u`.
    fn unicode_escape(&mut self, start: usize) -> Option<u32> {
        while self.peek() == b'u' {
            self.pos += 1;
        }
        let digits_start = self.pos;
        while self.pos < digits_start + 4 && self.peek().is_ascii_hexdigit() {
            self.pos += 1;
        }
        let digits = &self.src[digits_start..self.pos];
        if digits.len() == 4 {
            return u32::from_str_radix(digits, 16).ok();
        }
        let span = self.span_from(start);
        self.error(span, "`\\u` needs four hexadecimal digits");
        Some(0xFFFD)
    }
}

fn is_name_start(c: char) -> bool {
    c == '_' || c == '$' || c.is_alphabetic()
}

/// `value * 2^exp`, rounded to a floating-point type with so many digits, whose last one is
/// never worth less than `2^min`.
fn scale(value: u64, mut exp: i32, digits: i32, min: i32) -> f64 {
    let mut value = u128::from(value);
    let size = 128 - value.leading_zeros() as i32;
    let extra = (size - digits).max(min - exp).clamp(0, 100);
    if extra > 0 {
        let rest = value & ((1 << extra) - 1);
        let half = 1 << (extra - 1);
        value >>= extra;
        value += u128::from(rest > half || (rest == half && value & 1 == 1));
        exp += extra;
    }
    let first = (exp / 2).clamp(-1000, 1000);
    value as f64 * 2f64.powi(first) * 2f64.powi((exp - first).clamp(-1000, 1000))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Tok> {
        let (tokens, diags) = lex(src, 0);
        assert!(diags.is_empty(), "{diags:?}");
        tokens.into_iter().map(|t| t.tok).filter(|t| *t != Tok::Eof).collect()
    }

    fn string(src: &str) -> String {
        match toks(src).as_slice() {
            [Tok::Str(s)] => s.to_string(),
            other => panic!("{other:?}"),
        }
    }

    fn int(src: &str) -> u64 {
        match toks(src).as_slice() {
            [Tok::Int { value, .. }] => *value,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(int("1_000"), 1000);
        assert_eq!(int("0xFF"), 255);
        assert_eq!(int("0b101"), 5);
        assert_eq!(int("017"), 15);
        assert_eq!(int("0"), 0);
        assert_eq!(toks("1.5f"), [Tok::Float { value: 1.5, single: true }]);
        assert_eq!(toks("2d"), [Tok::Float { value: 2.0, single: false }]);
        assert_eq!(toks("1e3"), [Tok::Float { value: 1000.0, single: false }]);
        assert_eq!(toks("1."), [Tok::Float { value: 1.0, single: false }]);
        let float = |s| match toks(s)[..] {
            [Tok::Float { value, .. }] => value,
            ref other => panic!("{s}: {other:?}"),
        };
        assert_eq!(float("0x1p3"), 8.0);
        assert_eq!(float("0x1.8p1"), 3.0);
        assert_eq!(float("0x.8P-1f"), 0.25);
        assert_eq!(float("0x1.fffffffffffffP+1023"), f64::MAX);
        assert_eq!(float("0x0.0000000000001p-1022"), 5e-324);
        assert_eq!(float("0x1.00000000000008p0"), 1.0);
        assert_eq!(float("0x1.000000000000080001p0"), 1.0 + f64::EPSILON);
        assert_eq!(toks("7L"), [Tok::Int { value: 7, suffix: IntSuffix::Long, decimal: true }]);
    }

    #[test]
    fn strings_and_escapes() {
        assert_eq!(string(r#""a\tb\\\"\101""#), "a\tb\\\"A");
        assert_eq!(string(r#""\uD83D\uDE00""#), "\u{1F600}");
        assert_eq!(toks(r"'\n'"), [Tok::Char(10)]);
        assert_eq!(toks("'é'"), [Tok::Char(0xE9)]);
    }

    #[test]
    fn text_blocks_lose_their_indentation() {
        assert_eq!(string("\"\"\"\n    a\n      b\n    \"\"\""), "a\n  b\n");
        assert_eq!(string("\"\"\"\n    a\n    b\"\"\""), "a\nb");
        assert_eq!(string("\"\"\"\n    a \\\n    b\"\"\""), "a b");
    }

    #[test]
    fn nested_generics_close_with_two_tokens() {
        let gt = toks("a>>b").iter().filter(|t| **t == Tok::P(P::Gt)).count();
        assert_eq!(gt, 2);
    }

    #[test]
    fn bad_input_is_reported() {
        for src in ["\"abc", "'ab'", "0b12", "09", "12abc", "#", "/* open", "\"\\q\""] {
            assert!(!lex(src, 0).1.is_empty(), "{src} should be an error");
        }
    }
}
