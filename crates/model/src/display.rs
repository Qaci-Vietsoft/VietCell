//! Turning a stored cell value into the text a person reads.
//!
//! This is the crate where the three halves finally meet. `vietcell-numfmt` knows format codes
//! but not what a cell is; `vietcell-core` knows values and date serials but not format codes;
//! `vietcell-i18n` knows the locale's words. All three are layer 0 and cannot see each other,
//! so the adapter lives here, at the first layer that sees all of them.
//!
//! Nothing in here decides anything. It converts, and the deciding is `numfmt`'s.

use vietcell_core::{
    serial::{self, DateSystem},
    value::Value,
};
use vietcell_i18n::{Catalogue, Locale, t};
use vietcell_numfmt::{
    Conventions, Format, Subject,
    parse::datetime::{Moment, Names},
};

/// A locale's words, borrowed as the slices `numfmt` wants.
///
/// A holder is needed because the locale stores owned `String`s and `Names` borrows `&str`s:
/// the array of borrows has to live somewhere, and that somewhere is this.
pub struct Borrowed<'a> {
    decimal: char,
    grouping: char,
    months: [&'a str; 12],
    months_short: [&'a str; 12],
    weekdays: [&'a str; 7],
    weekdays_short: [&'a str; 7],
    meridiem: (&'a str, &'a str),
}

impl<'a> Borrowed<'a> {
    pub fn new(locale: &'a Locale) -> Self {
        Self {
            decimal: locale.decimal_separator,
            grouping: locale.grouping_separator,
            months: std::array::from_fn(|at| locale.months.get(at).map_or("", String::as_str)),
            months_short: std::array::from_fn(|at| {
                locale.months_short.get(at).map_or("", String::as_str)
            }),
            weekdays: std::array::from_fn(|at| locale.weekdays.get(at).map_or("", String::as_str)),
            weekdays_short: std::array::from_fn(|at| {
                locale.weekdays_short.get(at).map_or("", String::as_str)
            }),
            meridiem: (locale.meridiem.0.as_str(), locale.meridiem.1.as_str()),
        }
    }

    /// What a formatter reads.
    pub fn conventions(&self) -> Conventions<'_> {
        Conventions {
            decimal: self.decimal,
            grouping: self.grouping,
            names: Names {
                months: &self.months,
                months_short: &self.months_short,
                weekdays: &self.weekdays,
                weekdays_short: &self.weekdays_short,
                meridiem: self.meridiem,
            },
        }
    }
}

/// Decompose a date serial, or `None` when it is not one.
///
/// The weekday is counted from Monday, because `Locale::weekdays` starts there in every locale
/// and `chrono` spells that `num_days_from_monday`. Getting this wrong is invisible: every date
/// would render with a weekday name one day out, and no test on the format code could see it.
pub fn moment(number: f64, system: DateSystem) -> Option<Moment> {
    use chrono::{Datelike, Timelike};
    // A time without a date: in the 1900 system the first real day is serial 1, so 0 <= x < 1
    // is "day zero" plus a clock time. Excel shows it as 00/01/1900, a Saturday; without this
    // the time part was lost with the date and the cell showed nothing.
    if system == DateSystem::Y1900 && (0.0..1.0).contains(&number) {
        let time = serial::time_from_serial(number).ok()?;
        return Some(Moment {
            year: 1900,
            month: 1,
            day: 0,
            hour: time.hour(),
            minute: time.minute(),
            second: time.second(),
            weekday: 5,
        });
    }
    let (date, time) = serial::split(number, system).ok()?;
    let date = date.date()?;
    Some(Moment {
        year: date.year(),
        month: date.month(),
        day: date.day(),
        hour: time.hour(),
        minute: time.minute(),
        second: time.second(),
        weekday: date.weekday().num_days_from_monday(),
    })
}

/// The text for a cell value under a format code.
///
/// An unreadable format code falls back to showing the value plainly rather than showing
/// nothing: the code is a property of the cell, and a cell whose format is wrong should still
/// show what is in it.
pub fn value(
    value: &Value,
    code: &str,
    system: DateSystem,
    conventions: &Conventions<'_>,
) -> String {
    let subject = subject(value, system);
    if is_general(code) {
        return vietcell_numfmt::general::render(subject, conventions, None);
    }
    let Ok(format) = Format::parse(code) else {
        return plain(value);
    };
    match vietcell_numfmt::format_unconstrained(subject, &format, conventions) {
        Ok(formatted) => formatted.text,
        Err(_) => plain(value),
    }
}

/// The same, fitted to a column of `width` characters.
pub fn value_in_column(
    value: &Value,
    code: &str,
    system: DateSystem,
    conventions: &Conventions<'_>,
    width: usize,
) -> String {
    let subject = subject(value, system);
    if is_general(code) {
        return vietcell_numfmt::general::render(subject, conventions, Some(width));
    }
    let Ok(format) = Format::parse(code) else {
        return plain(value);
    };
    match vietcell_numfmt::format(subject, &format, conventions, Some(width)) {
        Ok(formatted) => formatted.text,
        Err(_) => plain(value),
    }
}

/// A cell value as `numfmt` sees it.
fn subject<'a>(value: &'a Value, system: DateSystem) -> Subject<'a> {
    match value {
        Value::Blank => Subject::Blank,
        Value::Text(text) => Subject::Text(text.as_str()),
        // A boolean and an error are shown as their own words, never laid out by a numeric
        // section. Their interchange spelling is what a file carries, so it is what is shown.
        Value::Logical(flag) => Subject::Verbatim(if *flag { "TRUE" } else { "FALSE" }),
        Value::Error(error) => Subject::Verbatim(error.interchange_text()),
        Value::Number(number) => Subject::Number {
            value: *number,
            moment: moment(*number, system),
        },
    }
}

/// Whether a cell has no explicit format code.
///
/// `General` is the absence of a format, not a format: it is a word, and reading it as a
/// pattern of placeholders turns it into one. It very nearly shipped doing exactly that --
/// the `e` in the middle was read as an exponent marker and 1234,5 displayed as `G1235nral`.
/// `@` asks for text, which for a number means the same thing here.
fn is_general(code: &str) -> bool {
    code.is_empty() || code.eq_ignore_ascii_case("General") || code == "@"
}

/// The built-in format catalogue, each entry's name translated for the interface language.
///
/// The data locale decides separators and calendar words; the interface language decides what
/// a menu entry is called, and the two can differ -- someone can read the interface in English
/// while entering data the Vietnamese way. That is why a name passes through a [`Catalogue`]
/// rather than a [`Locale`], and why this lives beside `value`, not inside `numfmt::builtin`:
/// that crate is layer 0 and cannot reach the translation system a name's lookup needs.
pub fn builtin_catalogue(catalogue: &Catalogue) -> Vec<(&str, &'static str)> {
    vietcell_numfmt::builtin::ALL
        .iter()
        .map(|entry| (catalogue.translate(entry.name), entry.code))
        .collect()
}

/// The catalogue entry names, declared for the translation check.
///
/// `builtin_catalogue` looks each name up by value, from a table in a layer-0 crate that cannot
/// use `t!` at all. A dynamic lookup is invisible to the scanner that collects translatable
/// strings, so without this the shipped translations would read as entries nothing declares --
/// and a later tidy-up would delete them. Declaring them here is the same device
/// `crates/engine/src/cmd/file.rs` uses for its warning keys.
const _: &[&str] = &[
    t!("Currency"),
    t!("Accounting"),
    t!("Short Date"),
    t!("Long Date"),
    t!("Time"),
];

/// What to show when the format code cannot be read, or when no locale is active.
///
/// Not a fallback locale: there is no such thing here. The value is shown as it is
/// stored, which is the one honest answer when nothing has said how to present it.
pub fn plain(value: &Value) -> String {
    match value {
        Value::Blank => String::new(),
        Value::Text(text) => text.clone(),
        Value::Logical(flag) => if *flag { "TRUE" } else { "FALSE" }.to_owned(),
        Value::Error(error) => error.interchange_text().to_owned(),
        Value::Number(number) => number.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vietnamese() -> Locale {
        Locale::vietnamese().expect("the shipped locale loads")
    }

    fn shown(value: &Value, code: &str) -> String {
        let locale = vietnamese();
        let borrowed = Borrowed::new(&locale);
        self::value(value, code, DateSystem::Y1900, &borrowed.conventions())
    }

    fn american(value: &Value, code: &str) -> String {
        let locale = Locale::english().expect("en-US loads");
        let borrowed = Borrowed::new(&locale);
        self::value(value, code, DateSystem::Y1900, &borrowed.conventions())
    }

    /// Task 3.4's third clause: the catalogue listing is Vietnamese when the interface
    /// language is, and English -- the source text, not a blank -- when it is not.
    #[test]
    fn the_catalogue_listing_is_vietnamese_when_the_interface_language_is() {
        let vi = Catalogue::vietnamese().expect("the shipped catalogue loads");
        let listed = builtin_catalogue(&vi);
        assert_eq!(
            listed
                .iter()
                .find(|(_, code)| *code == vietcell_numfmt::builtin::CURRENCY.code)
                .map(|(name, _)| *name),
            Some("Tiền tệ"),
            "the đồng entry's name is Vietnamese under the Vietnamese catalogue: {listed:?}",
        );

        let en = Catalogue::source();
        let listed_en = builtin_catalogue(&en);
        assert_eq!(
            listed_en
                .iter()
                .find(|(_, code)| *code == vietcell_numfmt::builtin::CURRENCY.code)
                .map(|(name, _)| *name),
            Some("Currency"),
            "and the English source text under the source catalogue: {listed_en:?}",
        );
        assert_eq!(
            listed.len(),
            vietcell_numfmt::builtin::ALL.len(),
            "every built-in entry is listed, not only the ones with a translation",
        );
    }

    /// The regression this very nearly shipped with. `General` is a word, and reading it as a
    /// pattern made its `e` an exponent marker: 1234,5 displayed as `G1235nral`.
    #[test]
    fn general_is_the_absence_of_a_format_and_not_a_pattern_of_placeholders() {
        for code in ["General", "general", "@", ""] {
            let shown_text = shown(&Value::Number(1234.5), code);
            assert_eq!(
                shown_text, "1234,5",
                "`{code}` must show the number, with the locale's decimal comma",
            );
            assert!(
                !shown_text.contains('G') && !shown_text.contains('n'),
                "the letters of the word leaked into the number: {shown_text:?}",
            );
        }
        assert_eq!(
            american(&Value::Number(1234.5), "General"),
            "1234.5",
            "and the separator still comes from the locale",
        );
        assert_eq!(
            shown(&Value::Number(1_234_567.0), "General"),
            "1234567",
            "General does not group: a code has to ask for that",
        );
    }

    #[test]
    fn a_dong_amount_reads_the_vietnamese_way() {
        assert_eq!(
            shown(&Value::Number(1_234_567.5), "#,##0.00\" ₫\""),
            "1.234.567,50 ₫",
        );
        assert_eq!(
            american(&Value::Number(1_234_567.5), "#,##0.00\" ₫\""),
            "1,234,567.50 ₫",
            "the same code under en-US, which is what makes the locale the only variable",
        );
    }

    /// The cross-check the locale work recorded as owed: the weekday convention was declared
    /// and not verified, because every test passed the weekday in as its own input. Here it is
    /// derived from a serial through the real adapter, so a Sunday-first mistake would show.
    #[test]
    fn a_weekday_name_is_derived_rather_than_supplied() {
        // 1 September 2026 is a Tuesday.
        let serial = 46_266.0;
        let decomposed = moment(serial, DateSystem::Y1900).expect("a date serial");
        assert_eq!(
            (decomposed.year, decomposed.month, decomposed.day),
            (2026, 9, 1)
        );
        assert_eq!(
            decomposed.weekday, 1,
            "Monday is zero, so Tuesday is one; a Sunday-first count would make this two and \
             every weekday name in the product one day out",
        );
        assert_eq!(shown(&Value::Number(serial), "dddd"), "Thứ Ba");
        assert_eq!(shown(&Value::Number(serial), "ddd"), "T3");
        assert_eq!(
            shown(&Value::Number(serial), "dddd, d mmmm yyyy"),
            "Thứ Ba, 1 Tháng Chín 2026",
        );
    }

    #[test]
    fn the_whole_week_lines_up_with_the_calendar() {
        // Seven consecutive days, so an off-by-one in either direction fails rather than
        // happening to agree on one day.
        let monday = 46_265.0;
        let expected = [
            "Thứ Hai",
            "Thứ Ba",
            "Thứ Tư",
            "Thứ Năm",
            "Thứ Sáu",
            "Thứ Bảy",
            "Chủ Nhật",
        ];
        for (offset, name) in expected.into_iter().enumerate() {
            assert_eq!(
                shown(&Value::Number(monday + offset as f64), "dddd"),
                name,
                "day {offset} after 31 August 2026",
            );
        }
    }

    #[test]
    fn a_date_and_a_time_come_out_of_one_serial() {
        // 1 September 2026 at 14:05.
        let serial = 46_266.0 + (14.0 * 3600.0 + 5.0 * 60.0) / 86_400.0;
        assert_eq!(shown(&Value::Number(serial), "dd/mm/yyyy"), "01/09/2026");
        assert_eq!(shown(&Value::Number(serial), "HH:mm"), "14:05");
        assert_eq!(
            shown(&Value::Number(serial), "dd/mm/yyyy HH:mm"),
            "01/09/2026 14:05",
        );
    }

    #[test]
    fn a_time_without_a_date_keeps_its_clock() {
        // RT-X-03: 0 <= serial < 1 in the 1900 system is day zero plus a time.
        assert_eq!(shown(&Value::Number(0.5), "hh:mm"), "12:00");
        assert_eq!(shown(&Value::Number(0.521), "hh:mm:ss"), "12:30:14");
        assert_eq!(shown(&Value::Number(0.0), "hh:mm"), "00:00");
        assert_eq!(shown(&Value::Number(0.5), "dd/mm/yyyy"), "00/01/1900");
        let m = moment(0.75, DateSystem::Y1900).expect("a time is a moment");
        assert_eq!((m.day, m.hour, m.minute, m.weekday), (0, 18, 0, 5));
        assert!(
            moment(-0.5, DateSystem::Y1900).is_none(),
            "negatives stay unformatted"
        );
    }

    #[test]
    fn the_1904_system_has_a_real_day_at_serial_zero() {
        let m = moment(0.25, DateSystem::Y1904).expect("1 January 1904");
        assert_eq!((m.year, m.month, m.day, m.hour), (1904, 1, 1, 6));
    }

    #[test]
    fn a_custom_code_works_and_not_only_the_ones_the_toolbar_offers() {
        // This is what CEL-02.3 asks for: an interpreter, not a fixed menu.
        assert_eq!(
            shown(&Value::Number(1_500_000.0), "#,##0,\" nghìn\""),
            "1.500 nghìn",
        );
        assert_eq!(shown(&Value::Number(0.0755), "0.0%"), "7,6%");
        assert_eq!(
            shown(&Value::Number(-1234.0), "#,##0;(#,##0)"),
            "(1.234)",
            "a negative section carries its own sign",
        );
        assert_eq!(
            shown(&Value::Number(0.0), "#,##0;(#,##0);\"-\""),
            "-",
            "and a zero section its own text",
        );
        assert_eq!(
            shown(&Value::Number(30.0 / 24.0), "[h]:mm"),
            "30:00",
            "an elapsed duration, which no toolbar button produces",
        );
    }

    #[test]
    fn text_a_boolean_and_an_error_are_not_laid_out_as_numbers() {
        assert_eq!(
            shown(&Value::Text("Hà Nội".to_owned()), "#,##0.00"),
            "Hà Nội"
        );
        assert_eq!(shown(&Value::Logical(true), "#,##0.00"), "TRUE");
        assert_eq!(shown(&Value::Blank, "#,##0.00"), "");
    }

    #[test]
    fn an_unreadable_code_still_shows_what_is_in_the_cell() {
        assert_eq!(
            shown(&Value::Number(7.5), "[Mauve]0.00"),
            "7.5",
            "the format is wrong, and a cell whose format is wrong should still show its value \
             rather than go blank",
        );
        assert_eq!(
            shown(&Value::Text("Hà Nội".to_owned()), "[Mauve]0.00"),
            "Hà Nội",
        );
    }

    #[test]
    fn a_number_that_is_not_a_date_is_not_given_one() {
        // A negative serial has no date under either epoch.
        assert_eq!(moment(-5.0, DateSystem::Y1900), None);
        assert_eq!(
            shown(&Value::Number(-5.0), "#,##0.00"),
            "-5,00",
            "and it still formats as the number it is",
        );
    }

    #[test]
    fn the_two_date_systems_disagree_by_the_documented_amount() {
        // The 1904 system counts from four years and a day later, so the same serial is a
        // different date. Getting this from the caller rather than assuming it is the point.
        let serial = 46_266.0;
        let locale = vietnamese();
        let borrowed = Borrowed::new(&locale);
        let y1900 = self::value(
            &Value::Number(serial),
            "dd/mm/yyyy",
            DateSystem::Y1900,
            &borrowed.conventions(),
        );
        let y1904 = self::value(
            &Value::Number(serial),
            "dd/mm/yyyy",
            DateSystem::Y1904,
            &borrowed.conventions(),
        );
        assert_eq!(y1900, "01/09/2026");
        assert_ne!(
            y1900, y1904,
            "a workbook authored on a Mac counts days from 1904, and showing its dates as \
             though it did not would shift every one of them",
        );
    }
}
