//! Runtime values: strings, numbers, booleans, null and insertion-ordered
//! arrays. Arrays are reference values (like awk arrays), so passing one to a
//! function observes mutations made by the callee.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    /// A string that came from input (a field, `split`, or `-v`). awk calls
    /// this a "strnum": it compares numerically when it looks like a number,
    /// unlike a quoted program-string literal.
    StrNum(String),
    Array(Rc<RefCell<ArrayMap>>),
}

#[derive(Debug, Default)]
pub(crate) struct ArrayMap {
    values: HashMap<String, Value>,
    order: Vec<String>,
    hash_order: bool,
}

impl ArrayMap {
    pub(crate) fn new(hash_order: bool) -> Self {
        Self {
            values: HashMap::new(),
            order: Vec::new(),
            hash_order,
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<Value> {
        self.values.get(key).cloned()
    }

    pub(crate) fn set(&mut self, key: String, value: Value) {
        if !self.values.contains_key(&key) {
            self.order.push(key.clone());
        }
        self.values.insert(key, value);
    }

    pub(crate) fn remove(&mut self, key: &str) -> bool {
        if self.values.remove(key).is_some() {
            self.order.retain(|k| k != key);
            true
        } else {
            false
        }
    }

    pub(crate) fn clear(&mut self) {
        self.values.clear();
        self.order.clear();
    }

    pub(crate) fn contains(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    pub(crate) fn len(&self) -> usize {
        self.values.len()
    }

    pub(crate) fn keys(&self) -> Vec<String> {
        if self.hash_order {
            self.values.keys().cloned().collect()
        } else {
            self.order.clone()
        }
    }

    pub(crate) fn values(&self) -> Vec<Value> {
        if self.hash_order {
            self.values.values().cloned().collect()
        } else {
            self.order
                .iter()
                .filter_map(|k| self.values.get(k).cloned())
                .collect()
        }
    }
}

impl Value {
    pub(crate) fn array(hash_order: bool) -> Self {
        Value::Array(Rc::new(RefCell::new(ArrayMap::new(hash_order))))
    }

    pub(crate) fn input_string(text: impl Into<String>) -> Self {
        Value::StrNum(text.into())
    }

    pub(crate) fn as_array(&self) -> Option<Rc<RefCell<ArrayMap>>> {
        match self {
            Value::Array(a) => Some(Rc::clone(a)),
            _ => None,
        }
    }

    pub(crate) fn truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Num(n) => *n != 0.0 && !n.is_nan(),
            Value::Str(s) | Value::StrNum(s) => !s.is_empty(),
            Value::Array(a) => a.borrow().len() > 0,
        }
    }

    /// Number conversion. `awk` enables numeric-prefix parsing.
    pub(crate) fn number(&self, awk: bool) -> f64 {
        match self {
            Value::Null => 0.0,
            Value::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            Value::Num(n) => *n,
            Value::Str(s) | Value::StrNum(s) => parse_number(s, awk).unwrap_or(0.0),
            Value::Array(_) => 0.0,
        }
    }

    /// String conversion used by `print`, concatenation and comparisons.
    pub(crate) fn string(&self) -> String {
        match self {
            Value::Null => String::new(),
            Value::Bool(b) => {
                if *b {
                    "1".to_string()
                } else {
                    "0".to_string()
                }
            }
            Value::Num(n) => format_number(*n),
            Value::Str(s) | Value::StrNum(s) => s.clone(),
            Value::Array(_) => "array".to_string(),
        }
    }

    /// String conversion with awk's number formatter (`CONVFMT`/`OFMT`).
    pub(crate) fn string_with(&self, number_format: &str) -> String {
        match self {
            Value::Num(n) => format_awk_number(*n, number_format),
            _ => self.string(),
        }
    }

    pub(crate) fn is_numeric(&self) -> bool {
        match self {
            Value::Num(_) | Value::Bool(_) | Value::Null => true,
            Value::Str(s) | Value::StrNum(s) => parse_number(s, false).is_some(),
            Value::Array(_) => false,
        }
    }

    /// `true` for awk numbers and input strings that look wholly numeric.
    /// Deliberately false for program string literals.
    fn awk_numeric(&self) -> bool {
        match self {
            Value::Num(_) | Value::Bool(_) | Value::Null => true,
            Value::StrNum(s) => parse_number(s, false).is_some(),
            Value::Str(_) | Value::Array(_) => false,
        }
    }

    pub(crate) fn array_key(&self) -> String {
        self.string()
    }

    /// Explicit comparison rule: both numeric values compare numerically,
    /// otherwise the string forms compare lexicographically.
    pub(crate) fn compare(&self, other: &Value, awk: bool) -> Ordering {
        // Only values that are wholly numeric take part in numeric
        // comparison. `--awk` affects arithmetic coercion, not the decision
        // to treat a non-numeric string as a number (which would make any two
        // words compare equal through their zero numeric value).
        let both_numeric = self.is_numeric() && other.is_numeric();
        if both_numeric {
            let a = self.number(awk);
            let b = other.number(awk);
            a.partial_cmp(&b).unwrap_or(Ordering::Equal)
        } else {
            self.string().cmp(&other.string())
        }
    }

    pub(crate) fn compare_awk(&self, other: &Value, convfmt: &str) -> Ordering {
        if self.awk_numeric() && other.awk_numeric() {
            let a = self.number(true);
            let b = other.number(true);
            a.partial_cmp(&b).unwrap_or(Ordering::Equal)
        } else {
            self.string_with(convfmt).cmp(&other.string_with(convfmt))
        }
    }

    pub(crate) fn equals(&self, other: &Value, awk: bool) -> bool {
        match (self, other) {
            (Value::Array(a), Value::Array(b)) => Rc::ptr_eq(a, b),
            _ => self.compare(other, awk) == Ordering::Equal,
        }
    }

    pub(crate) fn equals_awk(&self, other: &Value, convfmt: &str) -> bool {
        match (self, other) {
            (Value::Array(a), Value::Array(b)) => Rc::ptr_eq(a, b),
            _ => self.compare_awk(other, convfmt) == Ordering::Equal,
        }
    }
}

/// Format a number the way qel prints it: integral values have no `.0`, and
/// negative zero is normalized.
pub(crate) fn format_number(n: f64) -> String {
    if n == 0.0 {
        return "0".to_string();
    }
    if n.is_finite() && n.fract() == 0.0 && n.abs() < 1e16 {
        return format!("{}", n as i64);
    }
    format!("{}", n)
}

/// Format a number through awk's `CONVFMT`/`OFMT`, keeping integral values as
/// exact decimals and using the requested format for non-integral values.
pub(crate) fn format_awk_number(n: f64, number_format: &str) -> String {
    if n == 0.0 {
        return "0".to_string();
    }
    if n.is_finite() && n.fract() == 0.0 {
        return format!("{n:.0}");
    }
    let (text, errors) =
        crate::shell::commands::builtin::nprintf::format_output(number_format, &[n.to_string()]);
    if errors.is_empty() && !text.is_empty() {
        text
    } else {
        format_number(n)
    }
}

/// Parse a complete number, rejecting trailing junk unless `prefix` is set.
pub(crate) fn parse_number(s: &str, prefix: bool) -> Option<f64> {
    let text = s.trim();
    if text.is_empty() {
        return None;
    }
    if !prefix {
        return text.parse::<f64>().ok();
    }
    let bytes = text.as_bytes();
    let mut end = 0usize;
    if bytes.get(0).is_some_and(|b| *b == b'+' || *b == b'-') {
        end = 1;
    }
    let mut seen_digit = false;
    let mut seen_dot = false;
    while end < bytes.len() {
        let b = bytes[end];
        if b.is_ascii_digit() {
            seen_digit = true;
            end += 1;
        } else if b == b'.' && !seen_dot {
            seen_dot = true;
            end += 1;
        } else {
            break;
        }
    }
    if !seen_digit {
        return None;
    }
    if end < bytes.len() && (bytes[end] == b'e' || bytes[end] == b'E') {
        let mut probe = end + 1;
        if probe < bytes.len() && (bytes[probe] == b'+' || bytes[probe] == b'-') {
            probe += 1;
        }
        let digits = probe;
        while probe < bytes.len() && bytes[probe].is_ascii_digit() {
            probe += 1;
        }
        if probe > digits {
            end = probe;
        }
    }
    text[..end].parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_print_without_fake_decimals() {
        assert_eq!(format_number(3.0), "3");
        assert_eq!(format_number(2.5), "2.5");
        assert_eq!(format_number(-0.0), "0");
    }

    #[test]
    fn non_numeric_strings_stay_lexical_in_awk_mode() {
        assert_eq!(
            Value::Str("abc".into()).compare(&Value::Str("b".into()), true),
            Ordering::Less
        );
    }

    #[test]
    fn awk_number_formatting_uses_six_significant_digits() {
        assert_eq!(format_awk_number(1.0 / 3.0, "%.6g"), "0.333333");
        assert_eq!(format_awk_number(1e-7, "%.6g"), "1e-07");
        assert_eq!(format_awk_number(1000000.5, "%.6g"), "1e+06");
        assert_eq!(
            format_awk_number(1e30, "%.2f"),
            "1000000000000000019884624838656"
        );
    }

    #[test]
    fn program_string_literals_compare_lexically_in_awk_mode() {
        assert_eq!(
            Value::Str("10".into()).compare_awk(&Value::Str("9".into()), "%.6g"),
            Ordering::Less
        );
    }

    #[test]
    fn input_numeric_strings_compare_numerically_in_awk_mode() {
        assert_eq!(
            Value::input_string("10").compare_awk(&Value::input_string("9"), "%.6g"),
            Ordering::Greater
        );
        assert_eq!(
            Value::input_string("10").compare_awk(&Value::Str("9".into()), "%.6g"),
            Ordering::Less
        );
        assert_eq!(
            Value::input_string("10").compare_awk(&Value::Num(9.0), "%.6g"),
            Ordering::Greater
        );
    }

    #[test]
    fn numeric_strings_compare_numerically() {
        assert_eq!(
            Value::Str("10".into()).compare(&Value::Str("2".into()), false),
            Ordering::Greater
        );
        assert_eq!(
            Value::Str("abc".into()).compare(&Value::Str("abd".into()), false),
            Ordering::Less
        );
    }

    #[test]
    fn arrays_preserve_insertion_order() {
        let v = Value::array(false);
        let a = v.as_array().unwrap();
        a.borrow_mut().set("b".into(), Value::Num(2.0));
        a.borrow_mut().set("a".into(), Value::Num(1.0));
        assert_eq!(a.borrow().keys(), vec!["b".to_string(), "a".to_string()]);
        a.borrow_mut().remove("b");
        assert_eq!(a.borrow().keys(), vec!["a".to_string()]);
    }

    #[test]
    fn prefix_parsing_matches_awk_numbers() {
        assert_eq!(parse_number(" 12.5rest", true), Some(12.5));
        assert_eq!(parse_number("1e3", true), Some(1000.0));
        assert_eq!(parse_number("x1", true), None);
    }
}
