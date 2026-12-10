//! Deciding what a person meant by what they typed into a cell.
//!
//! One function, [`resolve`], turns typed text into a value and a request for how to display it.
//! What it decides depends on the **data locale**, which arrives as an argument for the same
//! reason the numeric conventions do in [`crate::coerce`]: this crate is layer 0 and the
//! translation system is layer 0 too, so there is nothing here to consult.
//!
//! Two things it deliberately does **not** do, both because they belong to layers this one
//! cannot reach:
//!
//! - **It does not parse formulas.** Text beginning with `=` is reported as a formula, with the
//!   source handed back untouched. Parsing it is the formula engine's work.
//! - **It does not produce number-format codes.** A date needs a date format, but format codes
//!   belong to the crate that owns them. So this returns a [`FormatHint`] — "a date, in
//!   day-month-year order" — which the format layer maps to a code. A hint is small enough to
//!   be a stable contract and specific enough to be useful.
//!
//! # What the separators are, and why `.` is not one
//!
//! Dates are accepted with `/` or `-`. **Not** with `.`, even though people write `31.12.2026`,
//! because `.` is the Vietnamese group separator: accepting it would make `1.234` ambiguous
//! between a number and the start of a date, and resolving that ambiguity by guessing is how a
//! cell ends up holding something nobody typed. A person who writes dots gets text, which is
//! visible, rather than a wrong date, which is not.
//!
//! # What is not supported, stated rather than discovered
//!
//! A date with no year — `31/12` — is not resolved as a date. Completing it needs to know what
//! year it is now, and reading a clock would make this function's answer depend on when it was
//! called. A caller that wants that behaviour supplies the year itself.

use chrono::NaiveDate;

use crate::coerce::{self, NumericConventions};
use crate::serial::{self, DateSystem};
use crate::value::{FALSE_LITERAL, TRUE_LITERAL, Value};

/// Which order a locale writes the parts of a date in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DateOrder {
    /// `31/12/2026`. The Vietnamese convention.
    #[default]
    DayMonthYear,
    /// `12/31/2026`.
    MonthDayYear,
    /// `2026/12/31`.
    YearMonthDay,
}

/// How a resolved value asks to be displayed.
///
/// Not a format code. This crate does not own number formats, so it names the kind of display
/// wanted and leaves the code to the layer that owns them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormatHint {
    /// No particular format: show the number as it is.
    #[default]
    General,
    /// A date, written in this order.
    Date(DateOrder),
    /// A time of day.
    Time,
    /// A date and a time of day together.
    DateTime(DateOrder),
    /// A proportion the user wrote with a percent sign.
    Percent,
}

/// What the user typed, once understood.
#[derive(Clone, Debug, PartialEq)]
pub enum TypedEntry {
    /// The text began with `=`. `source` is everything after it, unparsed and untrimmed, because
    /// what it means is the formula engine's to decide.
    Formula { source: String },
    /// A value, and how it asks to be shown.
    Value { value: Value, hint: FormatHint },
}

impl TypedEntry {
    /// A value with no particular format.
    fn plain(value: Value) -> Self {
        Self::Value {
            value,
            hint: FormatHint::General,
        }
    }

    /// The value, when this is one.
    pub const fn value(&self) -> Option<&Value> {
        match self {
            Self::Value { value, .. } => Some(value),
            Self::Formula { .. } => None,
        }
    }

    /// The display this asks for, when this is a value.
    pub const fn hint(&self) -> Option<FormatHint> {
        match self {
            Self::Value { hint, .. } => Some(*hint),
            Self::Formula { .. } => None,
        }
    }

    /// Whether the text was a formula.
    pub const fn is_formula(&self) -> bool {
        matches!(self, Self::Formula { .. })
    }
}

/// Everything about a locale that changes what typed text means.
///
/// The default is each field's own default, which exists so a test or a tool has something to
/// reach for. Anything acting for a user passes that user's conventions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct EntryConventions {
    /// How numbers are written.
    pub numeric: NumericConventions,
    /// Which order the parts of a date come in.
    pub date_order: DateOrder,
    /// Which epoch the workbook counts serials from, since a date becomes a serial.
    pub date_system: DateSystem,
}

impl EntryConventions {
    /// The Vietnamese conventions: comma decimal, dot grouping, day before month.
    pub const VIETNAMESE: Self = Self {
        numeric: NumericConventions::COMMA_DECIMAL,
        date_order: DateOrder::DayMonthYear,
        date_system: DateSystem::Y1900,
    };
}

/// The characters a date may be written with.
const DATE_SEPARATORS: [char; 2] = ['/', '-'];

/// A two-digit year at or above this is in the twentieth century; below it, the twenty-first.
///
/// A convention, not a fact. Named so a reader can see what it is rather than finding `30` in
/// the middle of an expression.
pub const TWO_DIGIT_YEAR_PIVOT: i32 = 30;

/// Work out what typed text means.
///
/// Resolution order, which matters: an empty entry is blank; `=` is a formula; `'` forces text;
/// then the logical literals, a date or time, a number, and finally text.
pub fn resolve(text: &str, conventions: EntryConventions) -> TypedEntry {
    if text.is_empty() {
        return TypedEntry::plain(Value::Blank);
    }

    // A formula. Reported, not parsed.
    if let Some(source) = text.strip_prefix('=') {
        return TypedEntry::Formula {
            source: source.to_owned(),
        };
    }

    // An apostrophe forces the rest to be text, exactly as written. This is how a phone number
    // keeps its leading zero, and the apostrophe itself is not part of the value.
    if let Some(forced) = text.strip_prefix('\'') {
        return TypedEntry::plain(Value::text(forced));
    }

    let trimmed = text.trim();

    // The logical literals, untranslated: a formula's meaning must not depend on the interface
    // language.
    if trimmed.eq_ignore_ascii_case(TRUE_LITERAL) {
        return TypedEntry::plain(Value::Logical(true));
    }
    if trimmed.eq_ignore_ascii_case(FALSE_LITERAL) {
        return TypedEntry::plain(Value::Logical(false));
    }

    if let Some(entry) = resolve_date_or_time(trimmed, conventions) {
        return entry;
    }

    if let Some(entry) = resolve_number(trimmed, conventions) {
        return entry;
    }

    // Anything else is what it looks like.
    TypedEntry::plain(Value::text(text))
}

/// Read a number, keeping whether it was written as a percentage.
fn resolve_number(trimmed: &str, conventions: EntryConventions) -> Option<TypedEntry> {
    let number = coerce::to_number(&Value::text(trimmed), conventions.numeric).ok()?;
    let hint = if trimmed.ends_with('%') {
        FormatHint::Percent
    } else {
        FormatHint::General
    };
    Some(TypedEntry::Value {
        value: Value::number(number),
        hint,
    })
}

/// Read a date, a time, or a date and time.
fn resolve_date_or_time(trimmed: &str, conventions: EntryConventions) -> Option<TypedEntry> {
    // A date and a time, separated by whitespace.
    if let Some((date_part, time_part)) = split_once_whitespace(trimmed) {
        let date = parse_date(date_part, conventions)?;
        let time = parse_time(time_part)?;
        let serial = serial::serial_from_date(date, conventions.date_system).ok()?;
        return Some(TypedEntry::Value {
            value: Value::number(serial as f64 + time),
            hint: FormatHint::DateTime(conventions.date_order),
        });
    }

    if let Some(date) = parse_date(trimmed, conventions) {
        let serial = serial::serial_from_date(date, conventions.date_system).ok()?;
        return Some(TypedEntry::Value {
            value: Value::number(serial as f64),
            hint: FormatHint::Date(conventions.date_order),
        });
    }

    if let Some(fraction) = parse_time(trimmed) {
        return Some(TypedEntry::Value {
            value: Value::number(fraction),
            hint: FormatHint::Time,
        });
    }

    None
}

/// Split on the first run of whitespace, when there is exactly one run.
fn split_once_whitespace(text: &str) -> Option<(&str, &str)> {
    let at = text.find(char::is_whitespace)?;
    let left = text.get(..at)?;
    let right = text.get(at..)?.trim_start();
    if right.is_empty() || right.contains(char::is_whitespace) {
        return None;
    }
    Some((left, right))
}

/// Read a date in this locale's order. `None` when the text is not a date or names no real day.
fn parse_date(text: &str, conventions: EntryConventions) -> Option<NaiveDate> {
    let separator = DATE_SEPARATORS.into_iter().find(|s| text.contains(*s))?;

    let parts: Vec<&str> = text.split(separator).collect();
    if parts.len() != 3 {
        // Two parts is a date with no year, which needs a clock to complete; more than three is
        // not a date at all. Both are left as text rather than guessed at.
        return None;
    }
    // A second separator kind means something like `31/12-2026`, which is not a date.
    if DATE_SEPARATORS
        .into_iter()
        .any(|other| other != separator && text.contains(other))
    {
        return None;
    }

    let numbers: Option<Vec<i64>> = parts
        .iter()
        .map(|part| {
            if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
                None
            } else {
                part.parse::<i64>().ok()
            }
        })
        .collect();
    let numbers = numbers?;

    let (day, month, year_text, year) = match conventions.date_order {
        DateOrder::DayMonthYear => (
            *numbers.first()?,
            *numbers.get(1)?,
            *parts.get(2)?,
            *numbers.get(2)?,
        ),
        DateOrder::MonthDayYear => (
            *numbers.get(1)?,
            *numbers.first()?,
            *parts.get(2)?,
            *numbers.get(2)?,
        ),
        DateOrder::YearMonthDay => (
            *numbers.get(2)?,
            *numbers.get(1)?,
            *parts.first()?,
            *numbers.first()?,
        ),
    };

    let year = expand_year(year, year_text)?;
    let month = u32::try_from(month).ok()?;
    let day = u32::try_from(day).ok()?;

    // `from_ymd_opt` is what rejects 31 February: the calendar decides, not a month-length table
    // written here.
    NaiveDate::from_ymd_opt(year, month, day)
}

/// Turn a written year into a full one, expanding a two-digit year by the documented window.
fn expand_year(year: i64, written: &str) -> Option<i32> {
    let digits = written.chars().count();
    let year = i32::try_from(year).ok()?;
    if digits <= 2 {
        return Some(if year >= TWO_DIGIT_YEAR_PIVOT {
            1900 + year
        } else {
            2000 + year
        });
    }
    if (1..=9999).contains(&year) {
        Some(year)
    } else {
        None
    }
}

/// Read a time of day as a fraction of a day. `None` when the text is not a time.
fn parse_time(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }

    let mut numbers = Vec::with_capacity(3);
    for part in &parts {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        numbers.push(part.parse::<u32>().ok()?);
    }

    let hour = *numbers.first()?;
    let minute = *numbers.get(1)?;
    let second = numbers.get(2).copied().unwrap_or(0);

    // A time of day, not a duration: 25:00 is not a time. Durations past 24 hours are a number
    // format's business, and reading one here would make `25:00` a different kind of thing from
    // `23:00` with no way to tell.
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let seconds = u64::from(hour) * 3_600 + u64::from(minute) * 60 + u64::from(second);
    Some(seconds as f64 / 86_400.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::serial::SerialDate;

    const VI: EntryConventions = EntryConventions::VIETNAMESE;
    const US: EntryConventions = EntryConventions {
        numeric: NumericConventions::DOT_DECIMAL,
        date_order: DateOrder::MonthDayYear,
        date_system: DateSystem::Y1900,
    };

    /// The date a resolved entry's serial names, under its conventions.
    fn date_of(entry: &TypedEntry, conventions: EntryConventions) -> Option<NaiveDate> {
        let number = entry.value()?.as_number()?;
        serial::date_from_serial(number as i64, conventions.date_system)
            .ok()
            .and_then(SerialDate::date)
    }

    fn ymd(year: i32, month: u32, day: u32) -> NaiveDate {
        match NaiveDate::from_ymd_opt(year, month, day) {
            Some(date) => date,
            None => unreachable!("{year}-{month}-{day} must be a real date"),
        }
    }

    #[test]
    fn a_vietnamese_date_becomes_the_right_serial_with_a_day_month_year_format() {
        let entry = resolve("31/12/2026", VI);
        assert_eq!(
            date_of(&entry, VI),
            Some(ymd(2026, 12, 31)),
            "the last day of 2026",
        );
        assert_eq!(
            entry.hint(),
            Some(FormatHint::Date(DateOrder::DayMonthYear)),
            "the display asked for matches the order it was typed in",
        );
        assert!(
            matches!(entry.value(), Some(Value::Number(_))),
            "a date is a number; there is no date kind",
        );
    }

    #[test]
    fn an_ambiguous_date_is_read_in_the_locales_order() {
        // Both 03 and 04 are valid as a day and as a month, so only the locale decides.
        let under_vi = resolve("03/04/2026", VI);
        assert_eq!(
            date_of(&under_vi, VI),
            Some(ymd(2026, 4, 3)),
            "vi-VN reads the first component as the day: 3 April",
        );

        let under_us = resolve("03/04/2026", US);
        assert_eq!(
            date_of(&under_us, US),
            Some(ymd(2026, 3, 4)),
            "the same text is 4 March where the month comes first",
        );
        assert_ne!(
            date_of(&under_vi, VI),
            date_of(&under_us, US),
            "which is why the conventions are an argument rather than a global",
        );
    }

    #[test]
    fn a_leading_apostrophe_forces_text_and_keeps_a_leading_zero() {
        let entry = resolve("'0912345678", VI);
        assert_eq!(
            entry.value(),
            Some(&Value::text("0912345678")),
            "a phone number keeps its leading zero",
        );
        assert_eq!(
            entry.hint(),
            Some(FormatHint::General),
            "forced text asks for no particular format",
        );

        // And the contrast that explains why the apostrophe exists at all.
        let without = resolve("0912345678", VI);
        assert_eq!(
            without.value().and_then(Value::as_number),
            Some(912_345_678.0),
            "without the apostrophe it is a number, and the leading zero is gone",
        );
    }

    #[test]
    fn the_apostrophe_is_not_part_of_the_value() {
        for text in ["'", "'abc", "'=SUM(A1)", "'31/12/2026", "'TRUE", "''"] {
            let entry = resolve(text, VI);
            let stored = entry
                .value()
                .and_then(Value::as_text)
                .unwrap_or_else(|| unreachable!("`{text}` must store text"));
            assert_eq!(
                stored,
                text.get(1..).unwrap_or(""),
                "`{text}` must store everything after the apostrophe and nothing more",
            );
        }
    }

    #[test]
    fn forcing_text_defeats_every_other_reading() {
        // Each of these would resolve to something else without the apostrophe.
        let cases = [
            ("'=1+1", "=1+1"),
            ("'TRUE", "TRUE"),
            ("'31/12/2026", "31/12/2026"),
            ("'1.234,56", "1.234,56"),
            ("'12:30", "12:30"),
        ];
        for (typed, expected) in cases {
            assert_eq!(
                resolve(typed, VI).value(),
                Some(&Value::text(expected)),
                "`{typed}`",
            );
        }
    }

    #[test]
    fn a_leading_equals_sign_is_reported_as_a_formula_rather_than_parsed() {
        let entry = resolve("=SUM(A1:A9)", VI);
        assert_eq!(
            entry,
            TypedEntry::Formula {
                source: "SUM(A1:A9)".to_owned(),
            },
            "the source comes back untouched; parsing it is the formula engine's work",
        );
        assert!(entry.is_formula());
        assert_eq!(
            entry.value(),
            None,
            "a formula has no value until it is evaluated"
        );
        assert_eq!(entry.hint(), None);
    }

    #[test]
    fn a_formulas_source_is_handed_back_exactly() {
        for (typed, source) in [
            ("=", ""),
            ("==1", "=1"),
            ("= 1 + 1 ", " 1 + 1 "),
            ("=khong_phai_ham()", "khong_phai_ham()"),
            ("=A1+'Báo cáo'!B2", "A1+'Báo cáo'!B2"),
        ] {
            assert_eq!(
                resolve(typed, VI),
                TypedEntry::Formula {
                    source: source.to_owned(),
                },
                "`{typed}` must not be trimmed, corrected or rejected here",
            );
        }
    }

    #[test]
    fn an_empty_entry_is_blank_not_empty_text() {
        let entry = resolve("", VI);
        assert_eq!(entry.value(), Some(&Value::Blank));
        assert_ne!(
            entry.value(),
            Some(&Value::text("")),
            "typing nothing leaves the cell blank, which is not the empty string",
        );
    }

    #[test]
    fn the_logical_literals_resolve_and_are_not_translated() {
        for (text, expected) in [
            ("TRUE", true),
            ("true", true),
            ("True", true),
            (" TRUE ", true),
            ("FALSE", false),
            ("false", false),
        ] {
            assert_eq!(
                resolve(text, VI).value(),
                Some(&Value::Logical(expected)),
                "`{text}`",
            );
        }
        for text in ["ĐÚNG", "SAI", "Có", "Không"] {
            assert!(
                matches!(resolve(text, VI).value(), Some(Value::Text(_))),
                "`{text}` is a Vietnamese word, not the interchange literal, so it stays text",
            );
        }
    }

    #[test]
    fn vietnamese_numbers_resolve_with_their_conventions() {
        let cases = [
            ("1.234,56", 1234.56, FormatHint::General),
            ("1.234.567", 1_234_567.0, FormatHint::General),
            ("0,5", 0.5, FormatHint::General),
            ("-1.234,56", -1234.56, FormatHint::General),
            ("50%", 0.5, FormatHint::Percent),
            ("12,5%", 0.125, FormatHint::Percent),
        ];
        for (text, number, hint) in cases {
            let entry = resolve(text, VI);
            assert_eq!(
                entry.value().and_then(Value::as_number),
                Some(number),
                "`{text}`",
            );
            assert_eq!(entry.hint(), Some(hint), "`{text}` asks for {hint:?}");
        }
    }

    #[test]
    fn a_percentage_keeps_the_fact_that_it_was_typed_as_one() {
        // The value is the proportion; the hint is what stops it displaying as 0,5.
        let entry = resolve("50%", VI);
        assert_eq!(entry.value().and_then(Value::as_number), Some(0.5));
        assert_eq!(entry.hint(), Some(FormatHint::Percent));

        let plain = resolve("0,5", VI);
        assert_eq!(
            plain.value().and_then(Value::as_number),
            Some(0.5),
            "the same number",
        );
        assert_eq!(
            plain.hint(),
            Some(FormatHint::General),
            "but it did not ask to be shown as a percentage",
        );
    }

    #[test]
    fn a_hyphen_is_a_date_separator_too() {
        assert_eq!(
            date_of(&resolve("31-12-2026", VI), VI),
            Some(ymd(2026, 12, 31)),
        );
    }

    #[test]
    fn a_dot_is_not_a_date_separator_because_it_groups_numbers() {
        // `31.12.2026` stays text rather than becoming a date, because accepting `.` would make
        // `1.234` ambiguous. Text is visible; a wrong date is not.
        let entry = resolve("31.12.2026", VI);
        assert!(
            matches!(entry.value(), Some(Value::Text(_))),
            "got {:?}",
            entry.value(),
        );
        assert_eq!(
            resolve("1.234", VI).value().and_then(Value::as_number),
            Some(1234.0),
            "and `1.234` is still unambiguously a number",
        );
    }

    #[test]
    fn a_two_digit_year_expands_by_the_documented_window() {
        assert_eq!(
            date_of(&resolve("31/12/26", VI), VI),
            Some(ymd(2026, 12, 31))
        );
        assert_eq!(date_of(&resolve("01/01/29", VI), VI), Some(ymd(2029, 1, 1)));
        assert_eq!(
            date_of(&resolve("01/01/30", VI), VI),
            Some(ymd(1930, 1, 1)),
            "the pivot year falls in the twentieth century",
        );
        assert_eq!(
            date_of(&resolve("31/12/99", VI), VI),
            Some(ymd(1999, 12, 31))
        );
    }

    #[test]
    fn a_date_that_names_no_real_day_stays_text() {
        for text in [
            "31/02/2026",
            "32/01/2026",
            "01/13/2026",
            "00/01/2026",
            "01/00/2026",
            "29/02/2025",
        ] {
            assert!(
                matches!(resolve(text, VI).value(), Some(Value::Text(_))),
                "`{text}` is not a day the calendar has, so it stays text rather than being \
                 silently corrected",
            );
        }
        assert_eq!(
            date_of(&resolve("29/02/2024", VI), VI),
            Some(ymd(2024, 2, 29)),
            "a real leap day does resolve",
        );
    }

    #[test]
    fn a_date_with_no_year_stays_text() {
        for text in ["31/12", "12/31", "1/1"] {
            assert!(
                matches!(resolve(text, VI).value(), Some(Value::Text(_))),
                "`{text}` needs to know what year it is, which this layer cannot ask",
            );
        }
    }

    #[test]
    fn a_time_resolves_to_a_fraction_of_a_day() {
        let cases = [
            ("12:00", 0.5),
            ("06:00", 0.25),
            ("18:00", 0.75),
            ("00:00", 0.0),
        ];
        for (text, fraction) in cases {
            let entry = resolve(text, VI);
            assert_eq!(
                entry.value().and_then(Value::as_number),
                Some(fraction),
                "`{text}`",
            );
            assert_eq!(entry.hint(), Some(FormatHint::Time));
        }
        assert_eq!(
            resolve("12:30:30", VI).value().and_then(Value::as_number),
            Some((12.0 * 3600.0 + 30.0 * 60.0 + 30.0) / 86_400.0),
        );
    }

    #[test]
    fn a_duration_past_a_day_is_not_a_time_of_day() {
        for text in ["25:00", "24:00", "12:60", "12:00:60"] {
            assert!(
                matches!(resolve(text, VI).value(), Some(Value::Text(_))),
                "`{text}` is not a time of day; reading it as one would make it \
                 indistinguishable from a real time",
            );
        }
    }

    #[test]
    fn a_date_and_a_time_together_resolve_to_one_serial() {
        let entry = resolve("31/12/2026 12:00", VI);
        assert_eq!(
            entry.hint(),
            Some(FormatHint::DateTime(DateOrder::DayMonthYear)),
        );
        let number = entry
            .value()
            .and_then(Value::as_number)
            .unwrap_or_else(|| unreachable!("a serial"));
        assert_eq!(
            date_of(&entry, VI),
            Some(ymd(2026, 12, 31)),
            "the whole part is the date",
        );
        assert!(
            (number.fract() - 0.5).abs() < 1e-9,
            "and the fraction is noon: {number}",
        );
    }

    #[test]
    fn the_year_month_day_order_is_supported_too() {
        let iso = EntryConventions {
            date_order: DateOrder::YearMonthDay,
            ..VI
        };
        assert_eq!(
            date_of(&resolve("2026/12/31", iso), iso),
            Some(ymd(2026, 12, 31))
        );
        assert_eq!(
            date_of(&resolve("2026-12-31", iso), iso),
            Some(ymd(2026, 12, 31))
        );
    }

    #[test]
    fn the_date_system_changes_the_serial_but_not_the_date() {
        let y1904 = EntryConventions {
            date_system: DateSystem::Y1904,
            ..VI
        };
        let under_1900 = resolve("31/12/2026", VI);
        let under_1904 = resolve("31/12/2026", y1904);

        assert_ne!(
            under_1900.value().and_then(Value::as_number),
            under_1904.value().and_then(Value::as_number),
            "the same date is a different serial under each epoch",
        );
        assert_eq!(
            date_of(&under_1900, VI),
            date_of(&under_1904, y1904),
            "and each serial names the same day under its own epoch",
        );
    }

    #[test]
    fn ordinary_vietnamese_text_stays_text_exactly_as_typed() {
        for text in [
            "Đà Nẵng",
            "Báo cáo tháng 12",
            "xin chào",
            "  spaces kept  ",
            "#REF!",
            "A1",
            "1 2 3",
        ] {
            assert_eq!(
                resolve(text, VI).value(),
                Some(&Value::text(text)),
                "`{text}` must be stored exactly as typed",
            );
        }
    }

    #[test]
    fn hostile_text_resolves_to_something_and_never_panics() {
        let cases: Vec<String> = vec![
            String::new(),
            "=".to_owned(),
            "'".to_owned(),
            "/".to_owned(),
            "//".to_owned(),
            "///".to_owned(),
            ":".to_owned(),
            "::".to_owned(),
            ":::".to_owned(),
            "-".to_owned(),
            "--".to_owned(),
            "/-/".to_owned(),
            "31/12-2026".to_owned(),
            "31//12/2026".to_owned(),
            "31/12/2026/01".to_owned(),
            "\u{0}".to_owned(),
            "31/12/\u{0}".to_owned(),
            "１２/３１/２０２６".to_owned(),
            "٣١/١٢/٢٠٢٦".to_owned(),
            "99999999999/1/1".to_owned(),
            "1/1/99999999999".to_owned(),
            format!("{}/1/2026", "9".repeat(40_000)),
            format!("={}", "(".repeat(40_000)),
            "/".repeat(10_000),
            ":".repeat(10_000),
            "'".repeat(10_000),
        ];
        let (mut formulas, mut values) = (0usize, 0usize);
        for text in cases {
            // Returning at all is the verification. What is asserted is that the result is
            // well formed: a formula keeps its source, and a value is one a cell can hold.
            match resolve(&text, VI) {
                TypedEntry::Formula { source } => {
                    formulas += 1;
                    assert_eq!(
                        source,
                        text.get(1..).unwrap_or(""),
                        "a formula's source must be the text after the equals sign",
                    );
                }
                TypedEntry::Value { value, .. } => {
                    values += 1;
                    assert!(
                        !matches!(value, Value::Number(n) if !n.is_finite()),
                        "`{}` resolved to a non-finite number",
                        text.chars().take(24).collect::<String>(),
                    );
                }
            }
        }
        // Both arms must have been reached, or the sweep is asserting nothing about one of them.
        assert!(
            formulas >= 2,
            "only {formulas} formula results; the arm is barely exercised"
        );
        assert!(values >= 20, "only {values} value results");
    }

    #[test]
    fn non_ascii_digits_are_not_read_as_numbers_or_dates() {
        // Full-width and Arabic-Indic digits look like digits and are not the ones the
        // interchange forms use. Reading them would be a guess about what the user meant.
        for text in ["１２３", "٣١/١٢/٢٠٢٦", "１２:００"] {
            assert!(
                matches!(resolve(text, VI).value(), Some(Value::Text(_))),
                "`{text}` must stay text",
            );
        }
    }
}
