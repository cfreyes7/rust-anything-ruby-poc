//! The Rust port of `lib/text/soundex.rb`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::Value;

/// Port of `soundex` (`lib/text/soundex.rb:11`).
///
/// A `String` gives its code (or `nil`), an `Array` maps every element (each must be a `String`,
/// else Ruby raises `NoMethodError` on `upcase`/`gsub`), anything else gives `nil`.
pub fn soundex(str_or_arr: Value) -> Result<Value, String> {
    match &str_or_arr {
        Value::String(s) => Ok(code_value(s)),
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::String(s) => Ok(code_value(s)),
                _ => Err("NoMethodError: undefined method `upcase'".to_string()),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        _ => Ok(Value::Null),
    }
}

fn code_value(s: &str) -> Value {
    soundex_str(s).map_or(Value::Null, Value::String)
}

/// `str.upcase.gsub(/[^A-Z]/, "")`: Ruby's `upcase` is full Unicode (`ß` -> `SS`, `ﬁ` -> `FI`,
/// `ı` -> `I`), and only the ASCII capitals it produces survive.
fn letters(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_ascii() {
            let up = ch.to_ascii_uppercase();
            if up.is_ascii_uppercase() {
                out.push(up as u8);
            }
        } else {
            out.extend(
                ch.to_uppercase()
                    .filter(char::is_ascii_uppercase)
                    .map(|c| c as u8),
            );
        }
    }
    out
}

/// `get_code`: `tr "AEIOUYWHBPFVCSKGJQXZDTLMNR", "00000000111122222222334556"`.
fn code(letter: u8) -> u8 {
    match letter {
        b'B' | b'P' | b'F' | b'V' => b'1',
        b'C' | b'S' | b'K' | b'G' | b'J' | b'Q' | b'X' | b'Z' => b'2',
        b'D' | b'T' => b'3',
        b'L' => b'4',
        b'M' | b'N' => b'5',
        b'R' => b'6',
        _ => b'0',
    }
}

/// `soundex_str`: `None` is Ruby's `nil` (no letter A-Z left).
fn soundex_str(s: &str) -> Option<String> {
    let letters = letters(s);
    let (&first, rest) = letters.split_first()?;
    let mut out = String::with_capacity(4);
    out.push(first as char);
    let mut last = Some(code(first));
    for &letter in rest {
        if out.len() == 4 {
            return Some(out);
        }
        let c = code(letter);
        if c == b'0' {
            last = None;
        } else if Some(c) != last {
            out.push(c as char);
            last = Some(c);
        }
    }
    while out.len() < 4 {
        out.push('0');
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn knuth_examples() {
        for (name, want) in [
            ("Euler", "E460"),
            ("Gauss", "G200"),
            ("Hilbert", "H416"),
            ("Knuth", "K530"),
            ("Lloyd", "L300"),
            ("Lukasiewicz", "L222"),
            ("San Francisco", "S516"),
        ] {
            assert_eq!(soundex(json!(name)), Ok(json!(want)), "{name}");
        }
    }

    #[test]
    fn unicode_upcase_reaches_ascii() {
        assert_eq!(soundex(json!("ß")), Ok(json!("S000")));
        assert_eq!(soundex(json!("ﬁsh")), Ok(json!("F200")));
        assert_eq!(soundex(json!("İstanbul")), Ok(json!("S351")));
        assert_eq!(soundex(json!("日本")), Ok(Value::Null));
    }

    #[test]
    fn arrays_and_other_values() {
        assert_eq!(soundex(json!(["Reyes", ""])), Ok(json!(["R200", null])));
        assert!(soundex(json!(["Reyes", null])).is_err());
        assert_eq!(soundex(json!(42)), Ok(Value::Null));
        assert_eq!(soundex(Value::Null), Ok(Value::Null));
    }
}
