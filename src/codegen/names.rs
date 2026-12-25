//! How names and constants are written in C.
//!
//! Every generated name starts with a letter for its kind and a number: `f3_main` is a
//! function, `g1_count` a global variable, `v0_x` a local one, `t5` a temporary value and `s2`
//! a string constant. So names never clash, whatever the program calls things.

use crate::ir::{Local, LocalId};
use crate::types::Ty;
use std::fmt::Write;

/// Turns any name into a valid C identifier: `operator+` becomes `operator_2b`.
pub fn sanitize(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else if c == '.' {
            out.push('_');
        } else {
            let _ = write!(out, "_{:x}", c as u32);
        }
    }
    out
}

pub fn local(l: &Local, id: LocalId) -> String {
    format!("v{}_{}", id.0, sanitize(l.name.as_str()))
}

pub fn int(v: i128, ty: Ty) -> String {
    match ty {
        Ty::LONG if v == i128::from(i64::MIN) => "INT64_MIN".into(),
        Ty::LONG if v < 0 => format!("(-INT64_C({}))", -v),
        Ty::LONG => format!("INT64_C({v})"),
        Ty::ULONG => format!("UINT64_C({v})"),
        Ty::UINT | Ty::CHAR => format!("{v}u"),
        Ty::INT if v == i128::from(i32::MIN) => "INT32_MIN".into(),
        _ if v < 0 => format!("({v})"),
        _ => v.to_string(),
    }
}

pub fn float(v: f64, single: bool) -> String {
    let text = if v.is_nan() {
        "__builtin_nan(\"\")".to_string()
    } else if v.is_infinite() {
        if v > 0.0 { "__builtin_inf()" } else { "(-__builtin_inf())" }.to_string()
    } else {
        // Rust prints the shortest text that reads back as the same number.
        let digits = if single { format!("{:?}f", v as f32) } else { format!("{v:?}") };
        if v.is_sign_negative() {
            format!("({digits})")
        } else {
            digits
        }
    };
    if single && !v.is_finite() {
        format!("(f32) {text}")
    } else {
        text
    }
}

/// A C string literal holding exactly these bytes.
pub fn c_string(bytes: &[u8]) -> String {
    let mut out = String::from("\"");
    for &b in bytes {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b' '..=b'~' => out.push(b as char),
            // Three octal digits always end the escape, whatever comes next.
            _ => {
                let _ = write!(out, "\\{b:03o}");
            }
        }
    }
    out.push('"');
    out
}

/// The hash code Java gives a string.
pub fn java_hash(s: &str) -> i32 {
    s.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_like_java() {
        assert_eq!(java_hash(""), 0);
        assert_eq!(java_hash("hello"), 99162322);
        assert_eq!(java_hash("polygenelubricants"), i32::MIN);
    }

    #[test]
    fn numbers() {
        assert_eq!(int(-5, Ty::INT), "(-5)");
        assert_eq!(int(i128::from(i64::MIN), Ty::LONG), "INT64_MIN");
        assert_eq!(float(0.1, false), "0.1");
        assert_eq!(float(0.1f32 as f64, true), "0.1f");
        assert_eq!(float(-0.0, false), "(-0.0)");
        assert_eq!(float(1e300, false), "1e300");
    }

    #[test]
    fn strings() {
        assert_eq!(c_string(b"a\"\\\n"), "\"a\\\"\\\\\\n\"");
        assert_eq!(c_string("é1".as_bytes()), "\"\\303\\2511\"");
    }
}
