//! A small JSON writer, enough for this program's fixed output shapes.
//!
//! Hand-written rather than pulled in: the shapes here are a handful of objects of strings,
//! numbers and booleans, and a serialisation crate would be the only thing in the shipped
//! dependency closure that exists for one command's output format.

/// A JSON string, quoted and escaped.
///
/// Escapes the two characters JSON requires and every control character; everything else,
/// Vietnamese included, is valid UTF-8 inside a JSON string and passes through unchanged.
pub fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A JSON number. Non-finite values have no JSON form, so they become null.
pub fn number(value: f64) -> String {
    if value.is_finite() {
        let mut text = format!("{value}");
        if text.ends_with(".0") {
            text.truncate(text.len() - 2);
        }
        text
    } else {
        "null".to_owned()
    }
}

/// An object from already-encoded values, in the order given.
pub fn object(fields: &[(&str, String)]) -> String {
    let body: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!("{}:{value}", string(name)))
        .collect();
    format!("{{{}}}", body.join(","))
}

/// An array from already-encoded values.
pub fn array(values: &[String]) -> String {
    format!("[{}]", values.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vietnamese_passes_through_and_the_required_characters_are_escaped() {
        assert_eq!(string("Sổ tính"), "\"Sổ tính\"");
        assert_eq!(string("a\"b"), "\"a\\\"b\"");
        assert_eq!(string("a\\b"), "\"a\\\\b\"");
        assert_eq!(string("a\nb"), "\"a\\nb\"");
        assert_eq!(string("a\u{1}b"), "\"a\\u0001b\"");
    }

    #[test]
    fn a_whole_number_has_no_trailing_decimal_and_a_non_finite_one_is_null() {
        assert_eq!(number(1234.5), "1234.5");
        assert_eq!(number(7.0), "7");
        assert_eq!(number(f64::NAN), "null");
        assert_eq!(number(f64::INFINITY), "null");
    }

    #[test]
    fn an_object_keeps_the_order_it_was_given() {
        let encoded = object(&[
            ("status", string("done")),
            ("cells", number(3.0)),
            ("undoable", "true".to_owned()),
        ]);
        assert_eq!(
            encoded,
            "{\"status\":\"done\",\"cells\":3,\"undoable\":true}",
        );
        assert_eq!(array(&[string("a"), string("b")]), "[\"a\",\"b\"]");
    }
}
