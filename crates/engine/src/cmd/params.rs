//! The values a caller supplies to a command.
//!
//! Raw values are validated against the command's complete schema before execution. Validated
//! value handles have infallible typed accessors; looking up an undeclared name remains a
//! programmer error reported as an error, never a panic or an invented zero/empty value.
//!
//! Values arrive as text from the command line and from an agent, and as typed values from the
//! interface. Both routes end up here, which is what makes the two surfaces reach the same
//! behaviour rather than two parsers that drift.

use std::collections::BTreeMap;

use vietcell_core::addr::{CellAddr, RangeAddr};

use super::spec::{ParamKind, ParamSpec};
use vietcell_i18n::{Catalogue, t};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Problem {
    Message(&'static str),
    WrongType {
        expected: &'static str,
        found: &'static str,
    },
    UnknownChoice(String),
    InvalidAddress(String),
}

/// A schema or caller error, with the offending parameter named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamError {
    pub name: String,
    pub reason: String,
    problem: Problem,
}

impl ParamError {
    fn new(name: &str, reason: &'static str) -> Self {
        Self {
            name: name.to_owned(),
            reason: reason.to_owned(),
            problem: Problem::Message(reason),
        }
    }
    fn wrong_type(name: &str, expected: &'static str, found: &'static str) -> Self {
        Self {
            name: name.to_owned(),
            reason: format!("expected {expected}, found {found}"),
            problem: Problem::WrongType { expected, found },
        }
    }
    fn address(name: &str, input: &str, detail: impl std::fmt::Display) -> Self {
        Self {
            name: name.to_owned(),
            reason: detail.to_string(),
            problem: Problem::InvalidAddress(input.to_owned()),
        }
    }
    pub fn format(&self, catalogue: &Catalogue) -> String {
        match &self.problem {
            Problem::Message(reason) => {
                t!(
                    catalogue,
                    "Parameter {name}: {reason}",
                    name = &self.name,
                    reason = catalogue.translate(reason)
                )
                .text
            }
            Problem::WrongType { expected, found } => {
                t!(
                    catalogue,
                    "Parameter {name} requires {expected}; received {found}",
                    name = &self.name,
                    expected = expected,
                    found = found
                )
                .text
            }
            Problem::UnknownChoice(value) => {
                t!(
                    catalogue,
                    "Parameter {name} has an unknown choice: {value}",
                    name = &self.name,
                    value = value
                )
                .text
            }
            Problem::InvalidAddress(value) => {
                t!(
                    catalogue,
                    "Parameter {name} has an invalid address: {value}",
                    name = &self.name,
                    value = value
                )
                .text
            }
        }
    }
}

impl std::fmt::Display for ParamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "parameter `{}`: {}", self.name, self.reason)
    }
}

impl std::error::Error for ParamError {}

/// A typed value obtained from the validated schema. Reading it cannot fail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Param<T>(T);

impl<T: Copy> Param<T> {
    pub const fn value(self) -> T {
        self.0
    }
}

/// A documented default actually applied to this invocation, in schema order.
#[derive(Clone, Debug, PartialEq)]
pub struct AppliedDefault {
    pub name: String,
    pub value: ParamValue,
}

/// Only the validator constructs this; no unchecked caller map can reach a command body.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidatedParams {
    values: ParamValues,
    defaults: Vec<AppliedDefault>,
}

impl ValidatedParams {
    pub fn defaults(&self) -> &[AppliedDefault] {
        &self.defaults
    }
    pub(crate) fn values(&self) -> &ParamValues {
        &self.values
    }

    fn typed<T>(
        &self,
        name: &str,
        kind: &'static str,
        read: impl FnOnce(&ParamValue) -> Option<T>,
    ) -> Result<Param<T>, ParamError> {
        let value = self.values.get(name).ok_or_else(|| {
            ParamError::new(name, t!("not declared in this command's validated schema"))
        })?;
        read(value)
            .map(Param)
            .ok_or_else(|| ParamError::wrong_type(name, kind, value.kind_name()))
    }

    pub fn number(&self, name: &str) -> Result<Param<f64>, ParamError> {
        self.typed(name, "number", ParamValue::as_number)
    }
    pub fn logical(&self, name: &str) -> Result<Param<bool>, ParamError> {
        self.typed(name, "logical", ParamValue::as_logical)
    }
    pub fn cell(&self, name: &str) -> Result<Param<CellAddr>, ParamError> {
        self.typed(name, "cell", ParamValue::as_cell)
    }
    pub fn range(&self, name: &str) -> Result<Param<RangeAddr>, ParamError> {
        self.typed(name, "range", ParamValue::as_range)
    }
    pub fn text(&self, name: &str) -> Result<Param<&str>, ParamError> {
        let value = self.values.get(name).ok_or_else(|| {
            ParamError::new(name, t!("not declared in this command's validated schema"))
        })?;
        match value {
            ParamValue::Text(text) => Ok(Param(text.as_str())),
            _ => Err(ParamError::new(name, t!("not a text parameter"))),
        }
    }
    pub fn choice(&self, name: &str) -> Result<Param<&str>, ParamError> {
        let value = self.values.get(name).ok_or_else(|| {
            ParamError::new(name, t!("not declared in this command's validated schema"))
        })?;
        match value {
            ParamValue::Choice(text) => Ok(Param(text.as_str())),
            _ => Err(ParamError::new(name, t!("not a choice parameter"))),
        }
    }
}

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
    /// Stable transport text: independent of UI language and workbook data locale.
    pub fn interchange_text(&self) -> String {
        match self {
            Self::Number(value) => value.to_string(),
            Self::Text(value) | Self::Choice(value) => value.clone(),
            Self::Logical(value) => value.to_string(),
            Self::Cell(value) => value.to_string(),
            Self::Range(value) => value.to_string(),
        }
    }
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
    /// Validate the entire schema and every value before constructing an execution argument.
    pub fn validate(&self, schema: &[ParamSpec]) -> Result<ValidatedParams, ParamError> {
        let mut seen = std::collections::BTreeSet::new();
        for spec in schema {
            if spec.name.is_empty() || !seen.insert(spec.name) {
                return Err(ParamError::new(
                    spec.name,
                    t!("empty or duplicate schema name"),
                ));
            }
            if spec.kind == ParamKind::Choice
                && (spec.choices.is_empty() || spec.choices.iter().any(|c| c.is_empty()))
            {
                return Err(ParamError::new(
                    spec.name,
                    t!("choice schema must declare non-empty choices"),
                ));
            }
            // A malformed default is a broken command declaration even when the caller supplied
            // this parameter. Catch it here rather than making validity depend on invocation.
            if let Some(default) = spec.default {
                parse(spec, default)?;
            }
        }
        for name in self.values.keys() {
            if !seen.contains(name.as_str()) {
                return Err(ParamError::new(name, t!("not declared by this command")));
            }
        }
        let mut values = Self::new();
        let mut defaults = Vec::new();
        for spec in schema {
            let value = if let Some(value) = self.get(spec.name) {
                check_kind(spec, value)?;
                value.clone()
            } else if let Some(default) = spec.default {
                let value = parse(spec, default)?;
                defaults.push(AppliedDefault {
                    name: spec.name.to_owned(),
                    value: value.clone(),
                });
                value
            } else {
                return Err(ParamError::new(
                    spec.name,
                    t!("required parameter is missing"),
                ));
            };
            values = values.with(spec.name, value);
        }
        Ok(ValidatedParams { values, defaults })
    }

    /// Parse transport text using the declared type, with locale-independent interchange syntax.
    pub fn from_text<'a>(
        schema: &[ParamSpec],
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, ParamError> {
        let mut values = Self::new();
        for (name, text) in pairs {
            if values.has(name) {
                return Err(ParamError::new(name, t!("supplied more than once")));
            }
            let spec = schema
                .iter()
                .find(|p| p.name == name)
                .ok_or_else(|| ParamError::new(name, t!("not declared by this command")))?;
            values = values.with(name, parse(spec, text)?);
        }
        Ok(values)
    }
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

fn check_kind(spec: &ParamSpec, value: &ParamValue) -> Result<(), ParamError> {
    let matches = matches!(
        (spec.kind, value),
        (ParamKind::Number, ParamValue::Number(_))
            | (ParamKind::Text, ParamValue::Text(_))
            | (ParamKind::Logical, ParamValue::Logical(_))
            | (ParamKind::Cell, ParamValue::Cell(_))
            | (ParamKind::Range, ParamValue::Range(_))
            | (ParamKind::Choice, ParamValue::Choice(_))
    );
    if !matches {
        return Err(ParamError::wrong_type(
            spec.name,
            spec.kind.as_str(),
            value.kind_name(),
        ));
    }
    if let ParamValue::Number(n) = value
        && !n.is_finite()
    {
        return Err(ParamError::new(spec.name, t!("number must be finite")));
    }
    if let ParamValue::Choice(choice) = value
        && !spec.choices.contains(&choice.as_str())
    {
        return Err(ParamError {
            name: spec.name.to_owned(),
            reason: format!("unknown choice `{choice}`"),
            problem: Problem::UnknownChoice(choice.clone()),
        });
    }
    Ok(())
}

fn parse(spec: &ParamSpec, text: &str) -> Result<ParamValue, ParamError> {
    let value = match spec.kind {
        ParamKind::Number => ParamValue::Number(
            text.parse()
                .map_err(|_| ParamError::new(spec.name, t!("expected an interchange number")))?,
        ),
        ParamKind::Text => ParamValue::Text(text.to_owned()),
        ParamKind::Logical => ParamValue::Logical(
            text.parse()
                .map_err(|_| ParamError::new(spec.name, t!("expected true or false")))?,
        ),
        ParamKind::Cell => {
            ParamValue::Cell(text.parse().map_err(|e: vietcell_core::addr::AddrError| {
                ParamError::address(spec.name, text, e)
            })?)
        }
        ParamKind::Range => {
            ParamValue::Range(text.parse().map_err(|e: vietcell_core::addr::AddrError| {
                ParamError::address(spec.name, text, e)
            })?)
        }
        ParamKind::Choice => ParamValue::Choice(text.to_owned()),
    };
    check_kind(spec, &value)?;
    Ok(value)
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
