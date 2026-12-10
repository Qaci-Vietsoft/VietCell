//! The values a caller supplies to a command.
//!
//! This module carries values. **Validating them against a command's declared schema is the next
//! task's work** — until then, a `ParamValues` is what a caller supplied and nothing more, and
//! nothing here claims a value matches the kind the command asked for.
//!
//! Values arrive as text from the command line and from an agent, and as typed values from the
//! interface. Both routes end up here, which is what makes the two surfaces reach the same
//! behaviour rather than two parsers that drift.

use std::collections::BTreeMap;

use vietcell_core::addr::{CellAddr, RangeAddr};

/// One value a caller supplied.
#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    Number(f64),
    Text(String),
    Logical(bool),
    Cell(CellAddr),
    Range(RangeAddr),
    /// One of a command's declared choices, as the name the caller gave.
    Choice(String),
}

impl ParamValue {
    /// A stable name for the kind of value this is, for a diagnostic. Not translated.
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::Number(_) => "number",
            Self::Text(_) => "text",
            Self::Logical(_) => "logical",
            Self::Cell(_) => "cell",
            Self::Range(_) => "range",
            Self::Choice(_) => "choice",
        }
    }

    /// The number, if this is one. No coercion: turning text into a number depends on the
    /// locale, and deciding that silently is how a command ends up acting on a different value
    /// than the caller meant.
    pub const fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// The text, if this is text.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) | Self::Choice(text) => Some(text),
            _ => None,
        }
    }

    /// The logical, if this is one.
    pub const fn as_logical(&self) -> Option<bool> {
        match self {
            Self::Logical(b) => Some(*b),
            _ => None,
        }
    }

    /// The cell, if this is one.
    pub const fn as_cell(&self) -> Option<CellAddr> {
        match self {
            Self::Cell(cell) => Some(*cell),
            _ => None,
        }
    }

    /// The range, if this is one. A single cell supplied where a range is wanted is **not**
    /// widened here; that is a schema decision and belongs with validation.
    pub const fn as_range(&self) -> Option<RangeAddr> {
        match self {
            Self::Range(range) => Some(*range),
            _ => None,
        }
    }
}

/// What a caller supplied, by parameter name.
///
/// Ordered by name, so two sets of the same values are equal however they were built and a
/// listing reads the same way twice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParamValues {
    values: BTreeMap<String, ParamValue>,
}

impl ParamValues {
    /// Nothing supplied.
    pub fn new() -> Self {
        Self::default()
    }

    /// Supply a value under a name, replacing any value already under it.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, value: ParamValue) -> Self {
        self.values.insert(name.into(), value);
        self
    }

    /// The value supplied under a name.
    pub fn get(&self, name: &str) -> Option<&ParamValue> {
        self.values.get(name)
    }

    /// Whether anything was supplied under a name.
    pub fn has(&self, name: &str) -> bool {
        self.values.contains_key(name)
    }

    /// Every name supplied, in order.
    pub fn names(&self) -> Vec<&str> {
        self.values.keys().map(String::as_str).collect()
    }

    /// How many values were supplied.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether nothing was supplied, which is how a command invoked with no parameters arrives.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(text: &str) -> CellAddr {
        match text.parse() {
            Ok(cell) => cell,
            Err(e) => unreachable!("`{text}` must parse: {e}"),
        }
    }

    #[test]
    fn a_value_reports_its_kind_without_translation() {
        let values = [
            (ParamValue::Number(1.0), "number"),
            (ParamValue::Text("a".to_owned()), "text"),
            (ParamValue::Logical(true), "logical"),
            (ParamValue::Cell(cell("A1")), "cell"),
            (ParamValue::Range(RangeAddr::single(cell("A1"))), "range"),
            (ParamValue::Choice("down".to_owned()), "choice"),
        ];
        for (value, name) in &values {
            assert_eq!(value.kind_name(), *name);
            assert!(name.is_ascii());
        }
        assert_eq!(values.len(), 6, "every kind is named");
    }

    #[test]
    fn an_accessor_does_not_coerce() {
        let text = ParamValue::Text("5".to_owned());
        assert_eq!(
            text.as_number(),
            None,
            "turning text into a number depends on the locale, and guessing is how a command \
             acts on a value the caller did not mean",
        );
        assert_eq!(text.as_text(), Some("5"));

        let number = ParamValue::Number(5.0);
        assert_eq!(number.as_number(), Some(5.0));
        assert_eq!(number.as_text(), None);
    }

    #[test]
    fn a_cell_is_not_silently_widened_into_a_range() {
        let supplied = ParamValue::Cell(cell("A1"));
        assert_eq!(
            supplied.as_range(),
            None,
            "widening is a schema decision and belongs with validation, not with the carrier",
        );
        assert_eq!(supplied.as_cell(), Some(cell("A1")));
    }

    #[test]
    fn a_choice_reads_as_text_too() {
        let choice = ParamValue::Choice("down".to_owned());
        assert_eq!(choice.as_text(), Some("down"));
        assert_eq!(choice.kind_name(), "choice");
    }

    #[test]
    fn values_are_the_same_however_they_were_built() {
        let one = ParamValues::new()
            .with("range", ParamValue::Range(RangeAddr::single(cell("A1"))))
            .with("bold", ParamValue::Logical(true));
        let other = ParamValues::new()
            .with("bold", ParamValue::Logical(true))
            .with("range", ParamValue::Range(RangeAddr::single(cell("A1"))));

        assert_eq!(one, other, "ordered by name, not by insertion");
        assert_eq!(one.names(), vec!["bold", "range"]);
        assert_eq!(one.len(), 2);
    }

    #[test]
    fn a_later_value_replaces_an_earlier_one_under_the_same_name() {
        let values = ParamValues::new()
            .with("bold", ParamValue::Logical(true))
            .with("bold", ParamValue::Logical(false));
        assert_eq!(values.get("bold"), Some(&ParamValue::Logical(false)));
        assert_eq!(values.len(), 1);
    }

    #[test]
    fn nothing_supplied_is_how_a_parameterless_invocation_arrives() {
        let empty = ParamValues::new();
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.get("anything"), None);
        assert!(!empty.has("anything"));
        assert_eq!(empty.names(), Vec::<&str>::new());
    }
}
