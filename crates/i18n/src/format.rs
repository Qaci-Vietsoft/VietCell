//! Substituting values into a translated string.
//!
//! Values are named, not positional, which is the whole point: Vietnamese often needs them in a
//! different order than English, and a translation that could only reorder by changing code
//! could not reorder at all.
//!
//! ```text
//! English    : "Deleted {count} rows from {sheet}"
//! Vietnamese : "Đã xoá {count} dòng khỏi {sheet}"
//! Reordered  : "Khỏi {sheet} đã xoá {count} dòng"
//! ```
//!
//! All three name the same two values. Nothing in the code changes between them.
//!
//! # A bad translation is reported, and the interface still works
//!
//! A translation naming a placeholder the English source does not define cannot be filled in.
//! Two different things then happen, and keeping them apart is deliberate:
//!
//! - **The repository check fails**, naming the string and the placeholder, so the catalogue
//!   gets fixed.
//! - **The interface falls back to English** for that one string, so a person sees a correct
//!   sentence in the wrong language rather than `Đã xoá {conut} dòng` or a crash.
//!
//! Blocking the interface on a catalogue typo would make a translation mistake worse than no
//! translation at all, which is the opposite of what a translation system is for.

use std::collections::BTreeMap;
use std::fmt;

/// Why a template could not be filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormatError {
    /// The template names a value the caller did not supply. In a translation this means the
    /// translator wrote a placeholder the English source does not define — usually a typo.
    UnknownPlaceholder { name: String },
    /// A translation dropped a named value from the source sentence.
    MissingPlaceholder { name: String },
    /// A `{` with no `}` after it.
    UnterminatedPlaceholder { at: usize },
    /// A `}` with no `{` before it. Written `}}` when one is meant literally.
    UnexpectedBrace { at: usize },
    /// A `{}` with no name in it. Values are named, never positional.
    EmptyPlaceholder { at: usize },
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPlaceholder { name } => write!(f, "the translation omitted `{{{name}}}`"),
            Self::UnknownPlaceholder { name } => {
                write!(f, "`{{{name}}}` is not a value this string defines",)
            }
            Self::UnterminatedPlaceholder { at } => {
                write!(f, "the `{{` at position {at} is never closed")
            }
            Self::UnexpectedBrace { at } => write!(
                f,
                "the `}}` at position {at} closes nothing; write `}}}}` for a literal one",
            ),
            Self::EmptyPlaceholder { at } => write!(
                f,
                "the placeholder at position {at} has no name; values are named, not positional",
            ),
        }
    }
}

impl std::error::Error for FormatError {}

/// The values to substitute, by name.
///
/// Ordered by name rather than by insertion, so two sets of the same values are the same
/// arguments however they were built.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arguments {
    values: BTreeMap<String, String>,
}

impl Arguments {
    /// No values.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a value under a name, replacing any value already under it.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, value: impl fmt::Display) -> Self {
        self.values.insert(name.into(), value.to_string());
        self
    }

    /// The value under a name.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }

    /// Every name supplied, in order.
    pub fn names(&self) -> Vec<&str> {
        self.values.keys().map(String::as_str).collect()
    }

    /// How many values there are.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// The names a template uses, in the order it uses them.
///
/// A name repeated in the template appears once here.
///
/// # Errors
///
/// A [`FormatError`] describing the malformed placeholder.
pub fn placeholders(template: &str) -> Result<Vec<String>, FormatError> {
    let mut found: Vec<String> = Vec::new();
    for name in scan(template)? {
        if !found.contains(&name) {
            found.push(name);
        }
    }
    Ok(found)
}

/// Fill a template in.
///
/// `{{` and `}}` are a literal `{` and `}`.
///
/// # Errors
///
/// [`FormatError::UnknownPlaceholder`] when the template names a value that was not supplied,
/// or one of the malformed-placeholder errors.
pub fn substitute(template: &str, arguments: &Arguments) -> Result<String, FormatError> {
    let mut out = String::with_capacity(template.len());
    let chars: Vec<char> = template.chars().collect();
    let mut at = 0usize;

    while at < chars.len() {
        let c = chars.get(at).copied().unwrap_or('\0');
        let next = chars.get(at + 1).copied();

        match c {
            '{' if next == Some('{') => {
                out.push('{');
                at += 2;
            }
            '}' if next == Some('}') => {
                out.push('}');
                at += 2;
            }
            '}' => return Err(FormatError::UnexpectedBrace { at }),
            '{' => {
                let (name, after) = take_name(&chars, at)?;
                match arguments.get(&name) {
                    Some(value) => out.push_str(value),
                    None => return Err(FormatError::UnknownPlaceholder { name }),
                }
                at = after;
            }
            other => {
                out.push(other);
                at += 1;
            }
        }
    }
    Ok(out)
}

/// Every name the template uses, including repeats, in order.
fn scan(template: &str) -> Result<Vec<String>, FormatError> {
    let chars: Vec<char> = template.chars().collect();
    let mut names = Vec::new();
    let mut at = 0usize;

    while at < chars.len() {
        let c = chars.get(at).copied().unwrap_or('\0');
        let next = chars.get(at + 1).copied();
        match c {
            '{' if next == Some('{') => at += 2,
            '}' if next == Some('}') => at += 2,
            '}' => return Err(FormatError::UnexpectedBrace { at }),
            '{' => {
                let (name, after) = take_name(&chars, at)?;
                names.push(name);
                at = after;
            }
            _ => at += 1,
        }
    }
    Ok(names)
}

/// Read a `{name}` starting at the `{`, returning the name and the index after the `}`.
fn take_name(chars: &[char], open: usize) -> Result<(String, usize), FormatError> {
    let mut name = String::new();
    let mut at = open + 1;

    while at < chars.len() {
        match chars.get(at).copied() {
            Some('}') => {
                return if name.is_empty() {
                    Err(FormatError::EmptyPlaceholder { at: open })
                } else {
                    Ok((name, at + 1))
                };
            }
            // A `{` inside a placeholder means the first one was never closed.
            Some('{') => return Err(FormatError::UnterminatedPlaceholder { at: open }),
            Some(c) => {
                name.push(c);
                at += 1;
            }
            None => break,
        }
    }
    Err(FormatError::UnterminatedPlaceholder { at: open })
}

/// Text to show, and whether a translation had to be rejected to get it.
///
/// The text is always usable. `rejected` is the diagnostic a report wants, and a call site that
/// only needs something to draw may ignore it — which is the point, since the interface must not
/// stop working because a catalogue has a typo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formatted {
    /// What to show.
    pub text: String,
    /// Present when the translation named a placeholder the English source does not define, in
    /// which case `text` was built from the English source instead.
    pub rejected: Option<FormatError>,
}

impl Formatted {
    /// Whether the translation was used, as opposed to the English fallback.
    pub fn used_translation(&self) -> bool {
        self.rejected.is_none()
    }
}

impl fmt::Display for Formatted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// Fill in a translation, falling back to the English source when the translation cannot be
/// filled in.
///
/// Never fails: if neither can be filled in — which means the *English* string names a value
/// that was not supplied, a mistake in the code rather than the catalogue — the template is
/// shown as written, so something readable reaches the screen either way.
pub fn validate_translation(english: &str, translation: &str) -> Result<(), FormatError> {
    let defined = placeholders(english)?;
    let used = placeholders(translation)?;
    if let Some(name) = used.iter().find(|name| !defined.contains(name)) {
        return Err(FormatError::UnknownPlaceholder { name: name.clone() });
    }
    if let Some(name) = defined.iter().find(|name| !used.contains(name)) {
        return Err(FormatError::MissingPlaceholder { name: name.clone() });
    }
    Ok(())
}

pub fn fill(english: &str, translation: &str, arguments: &Arguments) -> Formatted {
    match validate_translation(english, translation)
        .and_then(|()| substitute(translation, arguments))
    {
        Ok(text) => Formatted {
            text,
            rejected: None,
        },
        Err(rejected) => {
            let text = substitute(english, arguments).unwrap_or_else(|_| english.to_owned());
            Formatted {
                text,
                rejected: Some(rejected),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args() -> Arguments {
        Arguments::new().with("count", 3).with("sheet", "Báo cáo")
    }

    #[test]
    fn translation_cannot_drop_source_values_or_take_extra_caller_arguments() {
        let dropped = fill(
            "Deleted {count} rows from {sheet}",
            "Đã xoá các dòng",
            &args(),
        );
        assert_eq!(dropped.text, "Deleted 3 rows from Báo cáo");
        assert!(matches!(
            dropped.rejected,
            Some(FormatError::MissingPlaceholder { .. })
        ));
        let extra = fill("Deleted {count} rows", "Đã xoá khỏi {sheet}", &args());
        assert_eq!(extra.text, "Deleted 3 rows");
        assert!(
            matches!(extra.rejected, Some(FormatError::UnknownPlaceholder { name }) if name == "sheet")
        );
    }

    #[test]
    fn a_translation_may_reorder_the_values() {
        let english = "Deleted {count} rows from {sheet}";
        let natural = "Đã xoá {count} dòng khỏi {sheet}";
        let reordered = "Khỏi {sheet} đã xoá {count} dòng";

        assert_eq!(
            substitute(english, &args()).as_deref(),
            Ok("Deleted 3 rows from Báo cáo"),
        );
        assert_eq!(
            substitute(natural, &args()).as_deref(),
            Ok("Đã xoá 3 dòng khỏi Báo cáo"),
        );
        assert_eq!(
            substitute(reordered, &args()).as_deref(),
            Ok("Khỏi Báo cáo đã xoá 3 dòng"),
            "the same two values, in the order this translation wants them",
        );
    }

    #[test]
    fn reordering_needs_no_change_in_the_code() {
        // One set of arguments, three orders. If substitution were positional, each order would
        // need its own call.
        let arguments = args();
        for template in [
            "{count} {sheet}",
            "{sheet} {count}",
            "{sheet}: {count} ({sheet})",
        ] {
            assert!(
                substitute(template, &arguments).is_ok(),
                "`{template}` must fill from the same arguments",
            );
        }
    }

    #[test]
    fn a_value_may_be_used_more_than_once_or_not_at_all() {
        assert_eq!(
            substitute("{count} and {count}", &args()).as_deref(),
            Ok("3 and 3"),
        );
        assert_eq!(
            substitute("no values here", &args()).as_deref(),
            Ok("no values here"),
            "a translation that needs no values is not an error",
        );
    }

    #[test]
    fn an_undefined_placeholder_is_reported_and_english_is_shown() {
        let english = "Deleted {count} rows from {sheet}";
        // A translator's typo: `conut`.
        let broken = "Đã xoá {conut} dòng khỏi {sheet}";

        let formatted = fill(english, broken, &args());
        assert_eq!(
            formatted.text, "Deleted 3 rows from Báo cáo",
            "the interface shows a correct sentence in the wrong language, not a broken one",
        );
        assert_eq!(
            formatted.rejected,
            Some(FormatError::UnknownPlaceholder {
                name: "conut".to_owned(),
            }),
            "and the diagnostic names the placeholder so the check can fail on it",
        );
        assert!(!formatted.used_translation());
    }

    #[test]
    fn the_report_and_the_interface_are_separate_concerns() {
        // The spec asks for both, and they pull in opposite directions: the check must fail,
        // the interface must not. A call site that only needs text can ignore `rejected`.
        let formatted = fill("A {x}", "B {y}", &Arguments::new().with("x", 1));
        assert_eq!(
            formatted.text, "A 1",
            "something readable reaches the screen"
        );
        assert!(
            formatted.rejected.is_some(),
            "and the problem is still reported"
        );
        assert_eq!(formatted.to_string(), "A 1", "Display gives just the text");
    }

    #[test]
    fn a_good_translation_is_used() {
        let formatted = fill("Deleted {count} rows", "Đã xoá {count} dòng", &args());
        assert_eq!(formatted.text, "Đã xoá 3 dòng");
        assert_eq!(formatted.rejected, None);
        assert!(formatted.used_translation());
    }

    #[test]
    fn an_english_string_naming_an_unsupplied_value_still_shows_something() {
        // This is a mistake in the code, not the catalogue: the call site forgot an argument.
        // Showing the template is the least bad outcome; a blank label or a panic is worse.
        let formatted = fill(
            "Deleted {count} rows",
            "Đã xoá {count} dòng",
            &Arguments::new(),
        );
        assert_eq!(formatted.text, "Deleted {count} rows");
        assert!(formatted.rejected.is_some());
    }

    #[test]
    fn braces_are_written_doubled_when_they_are_literal() {
        let empty = Arguments::new();
        assert_eq!(substitute("{{}}", &empty).as_deref(), Ok("{}"));
        assert_eq!(substitute("{{count}}", &empty).as_deref(), Ok("{count}"));
        assert_eq!(
            substitute("a {{ b }} c", &empty).as_deref(),
            Ok("a { b } c"),
        );
        assert_eq!(
            substitute("{{{count}}}", &args()).as_deref(),
            Ok("{3}"),
            "a literal brace around a value",
        );
    }

    #[test]
    fn a_malformed_placeholder_is_reported_with_its_position() {
        let arguments = args();
        let cases: [(&str, FormatError); 5] = [
            ("{count", FormatError::UnterminatedPlaceholder { at: 0 }),
            ("a {count", FormatError::UnterminatedPlaceholder { at: 2 }),
            ("count}", FormatError::UnexpectedBrace { at: 5 }),
            ("{}", FormatError::EmptyPlaceholder { at: 0 }),
            (
                "{count{sheet}}",
                FormatError::UnterminatedPlaceholder { at: 0 },
            ),
        ];
        for (template, expected) in cases {
            assert_eq!(
                substitute(template, &arguments),
                Err(expected.clone()),
                "`{template}`",
            );
            assert!(
                !expected.to_string().is_empty(),
                "every error must say something a person can act on",
            );
        }
    }

    #[test]
    fn placeholders_are_listed_in_the_order_the_template_uses_them() {
        assert_eq!(
            placeholders("Deleted {count} rows from {sheet}").as_deref(),
            Ok(["count".to_owned(), "sheet".to_owned()].as_slice()),
        );
        assert_eq!(
            placeholders("Khỏi {sheet} đã xoá {count} dòng").as_deref(),
            Ok(["sheet".to_owned(), "count".to_owned()].as_slice()),
            "the translation's order, which is what lets a check compare the sets",
        );
        assert_eq!(
            placeholders("{count} then {count}").as_deref(),
            Ok(["count".to_owned()].as_slice()),
            "a repeat is listed once",
        );
        assert_eq!(placeholders("none").as_deref(), Ok([].as_slice()));
        assert_eq!(
            placeholders("{{count}}").as_deref(),
            Ok([].as_slice()),
            "a literal brace is not a placeholder",
        );
    }

    #[test]
    fn a_translations_names_can_be_compared_against_the_sources() {
        // What the repository check will do: the translation may use fewer names than English,
        // and may reorder them, but never a name English does not define.
        let english = placeholders("Deleted {count} rows from {sheet}").unwrap_or_default();

        for good in [
            "Đã xoá {count} dòng khỏi {sheet}",
            "Khỏi {sheet} đã xoá {count} dòng",
            "Đã xoá {count} dòng",
            "Đã xoá xong",
        ] {
            let names = placeholders(good).unwrap_or_default();
            assert!(
                names.iter().all(|n| english.contains(n)),
                "`{good}` must use only names English defines",
            );
        }

        let names = placeholders("Đã xoá {conut} dòng").unwrap_or_default();
        assert!(
            !names.iter().all(|n| english.contains(n)),
            "a typo must be detectable by comparing the name sets",
        );
    }

    #[test]
    fn arguments_are_the_same_however_they_were_built() {
        let one = Arguments::new().with("a", 1).with("b", 2);
        let other = Arguments::new().with("b", 2).with("a", 1);
        assert_eq!(one, other, "ordered by name, not by insertion");
        assert_eq!(one.names(), vec!["a", "b"]);
        assert_eq!(one.len(), 2);
        assert!(!one.is_empty());
        assert!(Arguments::new().is_empty());
    }

    #[test]
    fn a_later_value_replaces_an_earlier_one_under_the_same_name() {
        let arguments = Arguments::new().with("count", 1).with("count", 2);
        assert_eq!(arguments.get("count"), Some("2"));
        assert_eq!(arguments.len(), 1);
    }

    #[test]
    fn any_displayable_value_can_be_substituted() {
        let arguments = Arguments::new()
            .with("number", 3.5)
            .with("text", "Đà Nẵng")
            .with("logical", true)
            .with("negative", -7_i64);
        assert_eq!(
            substitute("{number} {text} {logical} {negative}", &arguments).as_deref(),
            Ok("3.5 Đà Nẵng true -7"),
        );
    }

    #[test]
    fn hostile_templates_return_an_error_or_a_string_and_never_panic() {
        let arguments = args();
        let cases: Vec<String> = vec![
            String::new(),
            "{".to_owned(),
            "}".to_owned(),
            "{}".to_owned(),
            "{{".to_owned(),
            "}}".to_owned(),
            "{{{".to_owned(),
            "}}}".to_owned(),
            "{{}".to_owned(),
            "{}}".to_owned(),
            "{ }".to_owned(),
            "{\u{0}}".to_owned(),
            "{count}{".to_owned(),
            "{sheet".to_owned(),
            "{count}}}".to_owned(),
            format!("{{{}}}", "a".repeat(40_000)),
            "{".repeat(10_000),
            "}".repeat(10_000),
            "{count}".repeat(10_000),
            "{{}}".repeat(10_000),
        ];
        let mut filled = 0usize;
        for template in cases {
            match substitute(&template, &arguments) {
                Ok(text) => {
                    filled += 1;
                    // The postcondition worth checking is that every value the template named
                    // actually reached the output. Re-parsing the output as a template would be
                    // a category error -- `{{` fills in to a literal `{`, which is correct text
                    // and not a template at all. The first draft of this test did that and
                    // failed on it.
                    for name in placeholders(&template).unwrap_or_default() {
                        if let Some(value) = arguments.get(&name) {
                            assert!(
                                text.contains(value),
                                "`{}` named {{{name}}} but its value is missing from the output",
                                template.chars().take(24).collect::<String>(),
                            );
                        }
                    }
                }
                Err(error) => assert!(
                    !error.to_string().is_empty(),
                    "every error must say something",
                ),
            }
            // And `fill` never fails, whatever either template is.
            let _ = fill("English {count}", &template, &arguments);
        }
        assert!(
            filled >= 3,
            "only {filled} templates filled in; the Ok arm barely ran"
        );
    }
}
