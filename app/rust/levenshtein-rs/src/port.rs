//! The Rust port of `lib/text/levenshtein.rb`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::Value;

/// Port of `distance` (`lib/text/levenshtein.rb:29`).
///
/// `max_distance` defaults to `nil` in the source.
pub fn distance(str1: Value, str2: Value, max_distance: Option<Value>) -> Result<Value, String> {
    let s = codepoints(&str1)?;
    let t = codepoints(&str2)?;
    match max_distance {
        Some(max) if truthy(&max) => with_maximum(s, t, &max),
        _ => Ok(Value::from(without_maximum(&s, &t))),
    }
}

/// `str.encode(Encoding::UTF_8).unpack("U*")`; anything but a `String` has no `encode`.
fn codepoints(v: &Value) -> Result<Vec<char>, String> {
    match v {
        Value::String(s) => Ok(s.chars().collect()),
        _ => Err("NoMethodError: undefined method `encode'".to_string()),
    }
}

/// Ruby truthiness: only `nil` and `false` are false (an omitted argument is `nil`).
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null | Value::Bool(false) => false,
        Value::Object(o) => !o.contains_key("$undefined"),
        _ => true,
    }
}

/// A Ruby number: `Integer` (big ones cross as `{"$int": "digits"}`) or `Float`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Num {
    I(i128),
    F(f64),
}

impl Num {
    fn from_value(v: &Value) -> Option<Self> {
        match v {
            Value::Number(n) => n
                .as_i64()
                .map(|i| Self::I(i128::from(i)))
                .or_else(|| n.as_f64().map(Self::F)),
            // Big integers cross as `{"$int": digits}`, and -0.0, NaN and the infinities as `$num`.
            Value::Object(o) => match (o.get("$int"), o.get("$num")) {
                (Some(Value::String(d)), _) => d.parse().ok().map(Self::I),
                (_, Some(Value::String(f))) => match f.as_str() {
                    "-0" => Some(Self::F(-0.0)),
                    "NaN" => Some(Self::F(f64::NAN)),
                    "Infinity" => Some(Self::F(f64::INFINITY)),
                    "-Infinity" => Some(Self::F(f64::NEG_INFINITY)),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        }
    }

    fn as_f64(self) -> f64 {
        match self {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Ruby compares Integer and Float as floats here"
            )]
            Self::I(i) => i as f64,
            Self::F(f) => f,
        }
    }

    /// `int - self` (Integer - Integer stays Integer, anything with a Float is a Float).
    fn sub_from(self, int: i128) -> Self {
        match self {
            Self::I(i) => Self::I(int - i),
            Self::F(f) => Self::F(Self::I(int).as_f64() - f),
        }
    }

    fn add_int(self, int: i128) -> Self {
        match self {
            Self::I(i) => Self::I(i + int),
            Self::F(f) => Self::F(f + Self::I(int).as_f64()),
        }
    }
}

/// Ruby's `int <op> num`: against a Float, IEEE rules, so every comparison with NaN is false.
fn compare(
    int: i128,
    num: Num,
    op: fn(f64, f64) -> bool,
    int_op: fn(&i128, &i128) -> bool,
) -> bool {
    match num {
        Num::I(i) => int_op(&int, &i),
        Num::F(f) => op(Num::I(int).as_f64(), f),
    }
}

fn ge(int: i128, num: Num) -> bool {
    compare(int, num, |a, b| a >= b, i128::ge)
}

fn gt(int: i128, num: Num) -> bool {
    compare(int, num, |a, b| a > b, i128::gt)
}

fn lt(int: i128, num: Num) -> bool {
    compare(int, num, |a, b| a < b, i128::lt)
}

fn le(int: i128, num: Num) -> bool {
    compare(int, num, |a, b| a <= b, i128::le)
}

/// Ruby's `num > int`.
fn num_gt(num: Num, int: i128) -> bool {
    match num {
        Num::I(i) => i > int,
        Num::F(f) => f > Num::I(int).as_f64(),
    }
}

fn len(v: &[char]) -> i128 {
    i128::try_from(v.len()).unwrap_or(i128::MAX)
}

fn idx(i: i128) -> usize {
    usize::try_from(i).unwrap_or(usize::MAX)
}

fn int_value(i: i128) -> Value {
    i64::try_from(i).map_or_else(
        |_| serde_json::json!({ "$int": i.to_string() }),
        Value::from,
    )
}

fn with_maximum(s: Vec<char>, t: Vec<char>, max_value: &Value) -> Result<Value, String> {
    let (mut s, mut t) = (s, t);
    let (mut n, mut m) = (len(&s), len(&t));
    let big_int = n * m;
    if m < n {
        std::mem::swap(&mut s, &mut t);
        std::mem::swap(&mut n, &mut m);
    }
    let Some(max) = Num::from_value(max_value) else {
        return Err("ArgumentError: comparison of Integer failed".to_string());
    };
    if ge((n - m).abs(), max) {
        return Ok(max_value.clone());
    }
    if s == t {
        return Ok(Value::from(0));
    }
    if n == 0 {
        return Ok(int_value(m));
    }

    let max_plus_one = max.add_int(1);
    let mut d: Vec<i128> = (0..=m)
        .map(|i| {
            if i < m || lt(i, max_plus_one) {
                i
            } else {
                big_int
            }
        })
        .collect();
    let mut x: Option<i128> = None;
    let mut e: Option<i128> = None;

    for i in 0..n {
        e = Some(if e.is_none() { i + 1 } else { big_int });
        let diag_index = m - n + i;
        let min = match max.sub_from(i - 1) {
            low if matches!(low, Num::I(v) if v < 0) || low.as_f64() < 0.0 => 0,
            Num::I(v) => v,
            Num::F(_) => return Err("NoMethodError: undefined method `upto' for Float".to_string()),
        };
        let upper = match max.add_int(i) {
            hi if num_gt(hi, m - 1) => Num::I(m - 1),
            hi => hi,
        };
        let mut j = min;
        while le(j, upper) {
            let ju = idx(j);
            if j == diag_index && ge(d[ju], max) {
                return Ok(max_value.clone());
            }
            let cost = i128::from(s[idx(i)] != t[ju]);
            let insertion = d[ju + 1] + 1;
            let deletion = e.unwrap_or(big_int) + 1;
            let substitution = d[ju] + cost;
            let best = insertion.min(deletion).min(substitution);
            d[ju] = e.unwrap_or(big_int);
            e = Some(best);
            x = Some(best);
            j += 1;
        }
        if let Some(v) = x {
            d[idx(m)] = v;
        }
    }

    match x {
        Some(v) if gt(v, max) => Ok(max_value.clone()),
        Some(v) => Ok(int_value(v)),
        None => Err("NoMethodError: undefined method `>' for nil".to_string()),
    }
}

fn without_maximum(s: &[char], t: &[char]) -> usize {
    let (n, m) = (s.len(), t.len());
    if n == 0 {
        return m;
    }
    if m == 0 {
        return n;
    }
    let mut d: Vec<usize> = (0..=m).collect();
    let mut x = 0;
    for (i, &si) in s.iter().enumerate() {
        let mut e = i + 1;
        for (j, &tj) in t.iter().enumerate() {
            let cost = usize::from(si != tj);
            x = (d[j + 1] + 1).min(e + 1).min(d[j] + cost);
            d[j] = e;
            e = x;
        }
        d[m] = x;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dist(a: &str, b: &str, max: Option<Value>) -> Result<Value, String> {
        distance(json!(a), json!(b), max)
    }

    #[test]
    fn basic_examples() {
        assert_eq!(dist("kitten", "sitting", None), Ok(json!(3)));
        assert_eq!(dist("foo", "", None), Ok(json!(3)));
        assert_eq!(
            dist("私の名前はポールです", "ぼくの名前はポールです", None),
            Ok(json!(2))
        );
    }

    #[test]
    fn maximum_variants_keep_ruby_behavior() {
        assert_eq!(dist("kitten", "sitting", Some(json!(4))), Ok(json!(3)));
        assert_eq!(dist("kitten", "sitting", Some(json!(2))), Ok(json!(2)));
        assert_eq!(dist("test", "tent", Some(json!(-1))), Ok(json!(-1)));
        assert_eq!(dist("test", "tent", Some(json!(0.5))), Ok(json!(0.5)));
        assert_eq!(dist("test", "tent", Some(json!(2.5))), Ok(json!(1)));
        assert_eq!(dist("test", "tent", Some(json!(false))), Ok(json!(1)));
        assert!(dist("abc", "abd", Some(json!("2"))).is_err());
        // -0.0 and NaN cross as `$num`: -0.0 is `>= 0`, so the length check returns it.
        let neg_zero = json!({"$num": "-0"});
        assert_eq!(dist("ab", "cd", Some(neg_zero.clone())), Ok(neg_zero));
        assert!(dist("ab", "cd", Some(json!({"$num": "NaN"}))).is_err());
    }

    #[test]
    fn non_strings_raise() {
        assert!(distance(json!(1), json!("a"), None).is_err());
        assert!(distance(json!("a"), Value::Null, None).is_err());
    }
}
