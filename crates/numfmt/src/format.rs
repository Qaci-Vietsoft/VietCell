//! One function that turns a value and a format code into the text a person reads.
//!
//! Pure, and the conventions arrive as an argument. Nothing here reads a global locale, so the
//! same value and the same code produce `1.234.567,50` and `1,234,567.50` from one call site
//! with nothing changed but that argument. A formatter that reached for an ambient locale would
//! be untestable in exactly the way that matters: you could not put the two side by side.
//!
//! ## Why the signature is not the one the task wrote
//!
//! The task asks for `format(value, &Format, &Locale, width)` with `Locale` being
//! `vietcell_i18n::Locale` and the value being `vietcell_core::Value`. Neither is reachable:
//! `layers.toml` fails a same-layer edge, and `vietcell-core`, `vietcell-i18n` and this crate
//! are all layer 0. So the inputs are this crate's own, shaped for what formatting needs:
//! [`Subject`] is a deliberately lossy view of a cell value, and [`Conventions`] is the handful
//! of locale values a formatter actually reads. Converting from the real types is a few lines
//! in the first crate that can see both, which is `vietcell-engine`.

use crate::parse::{
    Code, Selector,
    datetime::{self, Moment, Names},
    digits::Digits,
    elapsed, forms, literal,
    scale::{self, Scale},
    select::{self, Colour},
};

/// What a formatter needs from a locale.
///
/// Three values, not a whole locale. The currency symbol, the date order and the rest reach a
/// formatter as part of the format code itself -- the built-in catalogue builds the code from
/// the locale -- so asking for them here would be asking twice.
#[derive(Clone, Copy, Debug)]
pub struct Conventions<'a> {
    pub decimal: char,
    pub grouping: char,
    pub names: Names<'a>,
}

/// A cell value as formatting sees it.
///
/// Lossy on purpose. A formatter does not need to know a boolean from an error: both are shown
/// as their own words and neither is laid out by a numeric section. Keeping this small is what
/// stops it drifting into a second copy of the real value type.
#[derive(Clone, Copy, Debug)]
pub enum Subject<'a> {
    /// A number, with its decomposition when the caller could make one. The caller knows
    /// whether the workbook counts days from 1900 or 1904; this crate does not.
    Number {
        value: f64,
        moment: Option<Moment>,
    },
    Text(&'a str),
    /// Shown as written: a boolean, an error, anything whose text is already decided.
    Verbatim(&'a str),
    Blank,
}

/// A parsed format code, ready to be applied many times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Format {
    code: Code,
    sections: Vec<String>,
}

/// What formatting produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formatted {
    pub text: String,
    /// The colour the code asked for, for the text and nothing else.
    pub colour: Option<Colour>,
}

/// Why a value could not be formatted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Code(crate::parse::Error),
    Bracket(select::Error),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Code(e) => e.fmt(f),
            Self::Bracket(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl Format {
    /// Read a format code.
    ///
    /// # Errors
    ///
    /// [`Error::Code`] for a code with too many sections, [`Error::Bracket`] for a bracket that
    /// is not a colour, a condition or an elapsed unit. Refused here rather than at display
    /// time, so a cell keeps the format it had instead of acquiring a broken one.
    pub fn parse(code: &str) -> Result<Self, Error> {
        let parsed = Code::parse(code).map_err(Error::Code)?;
        let sections: Vec<String> = parsed.sections().map(str::to_owned).collect();
        for section in &sections {
            select::read(section).map_err(Error::Bracket)?;
        }
        Ok(Self {
            code: parsed,
            sections,
        })
    }
}

/// Format a value, with no column to fit into.
///
/// The variant for callers that have no width: the command line, a file writer, an agent. A
/// repeat still draws its character once and nothing is ever reported as too wide, because
/// there is no edge to be too wide for.
pub fn format_unconstrained(
    subject: Subject<'_>,
    format: &Format,
    conventions: &Conventions<'_>,
) -> Result<Formatted, Error> {
    self::format(subject, format, conventions, None)
}

/// Format a value into a column `width` characters wide, or any width when `width` is `None`.
///
/// # Errors
///
/// [`Error::Bracket`] when a section's brackets cannot be read.
pub fn format(
    subject: Subject<'_>,
    format: &Format,
    conventions: &Conventions<'_>,
    width: Option<usize>,
) -> Result<Formatted, Error> {
    let sections: Vec<&str> = format.sections.iter().map(String::as_str).collect();

    let (section, use_absolute) = match subject {
        Subject::Blank => return Ok(Formatted::plain(String::new())),
        Subject::Verbatim(text) => return Ok(Formatted::plain(text.to_owned())),
        Subject::Text(text) => match format.code.choose(Selector::Text) {
            // A code of three sections or fewer says nothing about text, so the text is shown
            // as it was typed rather than laid out by a numeric section.
            None => return Ok(Formatted::plain(text.to_owned())),
            Some(chosen) => (chosen.section, false),
        },
        Subject::Number { value, .. } => match pick(&sections, &format.code, value)? {
            Some(picked) => picked,
            // Every section is guarded and none matched. Showing the value under a section that
            // said no would be worse than showing it plainly.
            None => return Ok(Formatted::plain(plain_number(value, conventions))),
        },
    };

    let declared = select::read(section).map_err(Error::Bracket)?;
    let text = render_section(subject, section, conventions, use_absolute, width);
    // Text runs over into neighbouring cells in a real grid rather than being marked; a number
    // or a date laid out by a code -- the General format's own switch to scientific is a
    // separate, earlier escape -- shows the overflow marker instead of a value cut to fit.
    let text = match (subject, width) {
        (Subject::Number { .. }, Some(width)) if text.chars().count() > width => {
            crate::general::overflow(width)
        }
        _ => text,
    };
    Ok(Formatted {
        text,
        colour: declared.text_colour,
    })
}

/// The section for a number, and whether its sign is the section's job.
///
/// Conditions come first and replace the sign rule entirely: a code whose sections are guarded
/// has no "negative section", only sections that match or do not.
fn pick<'a>(
    sections: &[&'a str],
    code: &'a Code,
    value: f64,
) -> Result<Option<(&'a str, bool)>, Error> {
    let guarded = sections
        .iter()
        .map(|section| select::read(section))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Error::Bracket)?
        .iter()
        .any(|declared| declared.condition.is_some());

    if guarded {
        let at = select::choose(sections, value).map_err(Error::Bracket)?;
        return Ok(at.and_then(|at| sections.get(at)).map(|section| {
            // A guarded section draws whatever sign it writes; the magnitude is not forced.
            (*section, false)
        }));
    }
    Ok(code
        .choose(Selector::for_number(value))
        .map(|chosen| (chosen.section, chosen.use_absolute)))
}

fn render_section(
    subject: Subject<'_>,
    section: &str,
    conventions: &Conventions<'_>,
    use_absolute: bool,
    width: Option<usize>,
) -> String {
    let body = match subject {
        Subject::Text(text) => text.to_owned(),
        Subject::Verbatim(text) => text.to_owned(),
        Subject::Blank => String::new(),
        Subject::Number { value, moment } => {
            let shown = if use_absolute { value.abs() } else { value };
            // A date, a duration, a fraction and a scientific exponent each lay out their own
            // literal text as they go -- `dd/mm/yyyy` carries its slashes -- so their output is
            // the whole answer and must not be passed through the literal placer a second time.
            if let Some(complete) = whole_shape(shown, moment, section, conventions) {
                return complete;
            }
            // The digit placeholders render a magnitude, so an unsigned section's minus is the
            // formatter's to supply. A section that carries its own sign already did.
            grouped_number(shown, section, conventions, !use_absolute)
        }
    };
    literal::render(&literal::pieces(section), &body, width)
}

/// The shapes that render a section end to end, or `None` when the section is an ordinary run
/// of digit placeholders with literal text around it.
fn whole_shape(
    value: f64,
    moment: Option<Moment>,
    section: &str,
    conventions: &Conventions<'_>,
) -> Option<String> {
    // A duration is checked before a clock: `[h]:mm` is both temporal and elapsed, and only the
    // elapsed reading is right for it.
    if let Some(elapsed) = elapsed::render(section, value) {
        return Some(elapsed);
    }
    if datetime::is_temporal(section) {
        return Some(match moment {
            Some(moment) => {
                datetime::render(&datetime::parse(section), &moment, &conventions.names)
            }
            // A date pattern with nothing to lay out. Showing the serial number would be a
            // different value wearing a date's clothes.
            None => String::new(),
        });
    }
    if let Some(form) = forms::fraction(section) {
        return Some(forms::render_fraction(&form, value).unwrap_or_default());
    }
    if let Some(form) = forms::scientific(section) {
        return Some(
            forms::render_scientific(&form, value, conventions.decimal).unwrap_or_default(),
        );
    }
    None
}

fn grouped_number(
    value: f64,
    section: &str,
    conventions: &Conventions<'_>,
    signed: bool,
) -> String {
    let scale = Scale::parse(section);
    let digits = Digits::parse(section);
    let shown = scale.apply(value);
    let number = digits.render(shown, conventions.decimal);
    // The digits are a magnitude. A section with its own sign text already drew it; one
    // without has nothing to draw it, so it is supplied here.
    let sign = if signed && shown < 0.0 && !number.is_empty() {
        "-"
    } else {
        ""
    };
    if !scale.grouped {
        return format!("{sign}{number}");
    }
    match number.split_once(conventions.decimal) {
        Some((integer, fraction)) => {
            let mut grouped = format!("{sign}{}", scale::group(integer, conventions.grouping));
            grouped.push(conventions.decimal);
            grouped.push_str(fraction);
            grouped
        }
        None => format!("{sign}{}", scale::group(&number, conventions.grouping)),
    }
}

/// A number with no code to lay it out by: the digits as they are, in the locale's separators.
fn plain_number(value: f64, conventions: &Conventions<'_>) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let text = format!("{value}");
    match text.split_once('.') {
        Some((integer, fraction)) => format!("{integer}{}{fraction}", conventions.decimal),
        None => text,
    }
}

impl Formatted {
    fn plain(text: String) -> Self {
        Self { text, colour: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONTHS: [&str; 12] = [
        "Tháng Một",
        "Tháng Hai",
        "Tháng Ba",
        "Tháng Tư",
        "Tháng Năm",
        "Tháng Sáu",
        "Tháng Bảy",
        "Tháng Tám",
        "Tháng Chín",
        "Tháng Mười",
        "Tháng Mười Một",
        "Tháng Mười Hai",
    ];
    const MONTHS_SHORT: [&str; 12] = [
        "Th1", "Th2", "Th3", "Th4", "Th5", "Th6", "Th7", "Th8", "Th9", "Th10", "Th11", "Th12",
    ];
    const WEEKDAYS: [&str; 7] = [
        "Thứ Hai",
        "Thứ Ba",
        "Thứ Tư",
        "Thứ Năm",
        "Thứ Sáu",
        "Thứ Bảy",
        "Chủ Nhật",
    ];
    const WEEKDAYS_SHORT: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

    const EN_MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const EN_MONTHS_SHORT: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const EN_WEEKDAYS: [&str; 7] = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    const EN_WEEKDAYS_SHORT: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

    fn vietnamese() -> Conventions<'static> {
        Conventions {
            decimal: ',',
            grouping: '.',
            names: Names {
                months: &MONTHS,
                months_short: &MONTHS_SHORT,
                weekdays: &WEEKDAYS,
                weekdays_short: &WEEKDAYS_SHORT,
                meridiem: ("SA", "CH"),
            },
        }
    }

    fn american() -> Conventions<'static> {
        Conventions {
            decimal: '.',
            grouping: ',',
            names: Names {
                months: &EN_MONTHS,
                months_short: &EN_MONTHS_SHORT,
                weekdays: &EN_WEEKDAYS,
                weekdays_short: &EN_WEEKDAYS_SHORT,
                meridiem: ("AM", "PM"),
            },
        }
    }

    fn number(value: f64) -> Subject<'static> {
        Subject::Number {
            value,
            moment: None,
        }
    }

    fn shown(code: &str, subject: Subject<'_>, conventions: &Conventions<'_>) -> String {
        let format = Format::parse(code).expect("the code parses");
        format_unconstrained(subject, &format, conventions)
            .expect("formatting succeeds")
            .text
    }

    /// Task 3.1's clause: the same value and code produce different grouping under en-US and
    /// vi-VN from one call site.
    #[test]
    fn one_call_site_groups_differently_under_the_two_locales() {
        let format = Format::parse("#,##0.00").expect("parses");
        let value = number(1_234_567.5);

        // One call site. The only thing that differs between these two lines is the argument.
        let vi = format_unconstrained(value, &format, &vietnamese()).expect("formats");
        let en = format_unconstrained(value, &format, &american()).expect("formats");

        assert_eq!(vi.text, "1.234.567,50");
        assert_eq!(en.text, "1,234,567.50");
        assert_ne!(
            vi.text, en.text,
            "a formatter reaching for an ambient locale could not be put side by side like \
             this, which is the point of taking the conventions as an argument",
        );
    }

    #[test]
    fn a_negative_section_carries_its_own_sign_and_a_single_section_does_not() {
        assert_eq!(
            shown("#,##0;(#,##0)", number(-1234.0), &vietnamese()),
            "(1.234)"
        );
        assert_eq!(
            shown("#,##0", number(-1234.0), &vietnamese()),
            "-1.234",
            "with no negative section there is no text to carry the sign, so the formatter \
             supplies the minus",
        );
    }

    #[test]
    fn a_zero_section_and_a_text_section_are_used_for_what_they_are_for() {
        let code = "#,##0;(#,##0);\"-\";@\" (ghi chú)\"";
        assert_eq!(shown(code, number(0.0), &vietnamese()), "-");
        assert_eq!(
            shown(code, Subject::Text("Hà Nội"), &vietnamese()),
            "Hà Nội (ghi chú)",
        );
    }

    #[test]
    fn text_under_a_code_that_says_nothing_about_text_is_shown_as_typed() {
        assert_eq!(
            shown("#,##0.00", Subject::Text("Hà Nội"), &vietnamese()),
            "Hà Nội",
            "a numeric code has no opinion about text, and laying text out by one would be \
             inventing an opinion",
        );
    }

    #[test]
    fn a_condition_replaces_the_sign_rule_entirely() {
        // Code syntax: the decimal point is a dot even in a Vietnamese workbook, the same way
        // the grouping separator is a comma. `0,0` would be two integer placeholders with a
        // grouping comma between them, and 7 would render as `07`.
        let code = "[>=100]\"cao\";[<0]\"âm\";0.0";
        assert_eq!(shown(code, number(250.0), &vietnamese()), "cao");
        assert_eq!(shown(code, number(-3.0), &vietnamese()), "âm");
        assert_eq!(
            shown(code, number(7.0), &vietnamese()),
            "7,0",
            "neither guard holds, so the unguarded section takes it",
        );
    }

    #[test]
    fn a_value_matching_no_guard_is_shown_plainly_rather_than_through_a_guard_that_said_no() {
        assert_eq!(
            shown("[>100]0;[<0]0", number(7.0), &vietnamese()),
            "7",
            "no section applies; showing it under one that refused it would be worse than \
             showing it plainly",
        );
        assert_eq!(shown("[>100]0;[<0]0", number(7.5), &vietnamese()), "7,5");
    }

    #[test]
    fn a_date_is_laid_out_in_the_locales_own_words() {
        let moment = Moment {
            year: 2026,
            month: 9,
            day: 1,
            hour: 14,
            minute: 5,
            second: 9,
            weekday: 1,
        };
        let subject = Subject::Number {
            value: 46_266.586_8,
            moment: Some(moment),
        };
        assert_eq!(shown("dd/mm/yyyy", subject, &vietnamese()), "01/09/2026");
        assert_eq!(
            shown("dddd, d mmmm yyyy", subject, &vietnamese()),
            "Thứ Ba, 1 Tháng Chín 2026",
        );
        assert_eq!(
            shown("dddd, d mmmm yyyy", subject, &american()),
            "Tuesday, 1 September 2026",
            "same code, same value, the locale's own words",
        );
    }

    #[test]
    fn a_date_code_with_nothing_to_lay_out_shows_nothing_rather_than_a_serial_number() {
        assert_eq!(
            shown("dd/mm/yyyy", number(46_266.0), &vietnamese()),
            "",
            "the caller did not decompose this value, and 46266 wearing a date's clothes is a \
             different value",
        );
    }

    #[test]
    fn a_duration_is_read_as_elapsed_rather_than_as_a_clock() {
        assert_eq!(
            shown("[h]:mm", number(30.0 / 24.0), &vietnamese()),
            "30:00",
            "`[h]:mm` is both temporal and elapsed, and only the elapsed reading is right",
        );
    }

    #[test]
    fn a_colour_is_reported_with_the_text_rather_than_drawn_into_it() {
        let format = Format::parse("#,##0;[Red]-#,##0").expect("parses");
        let negative = format_unconstrained(number(-5.0), &format, &vietnamese()).expect("formats");
        assert_eq!(negative.colour, Some(Colour::Red));
        assert!(
            !negative.text.contains("Red"),
            "the colour is a property of the text, not part of it: {:?}",
            negative.text,
        );
        let positive = format_unconstrained(number(5.0), &format, &vietnamese()).expect("formats");
        assert_eq!(positive.colour, None);
    }

    #[test]
    fn a_blank_cell_formats_to_nothing_whatever_the_code_says() {
        assert_eq!(shown("#,##0.00", Subject::Blank, &vietnamese()), "");
        assert_eq!(
            shown("\"luôn luôn\"", Subject::Blank, &vietnamese()),
            "",
            "an empty cell has no value, so a code's literal text has nothing to decorate",
        );
    }

    #[test]
    fn an_error_or_boolean_is_shown_as_written() {
        assert_eq!(
            shown("#,##0.00", Subject::Verbatim("#DIV/0!"), &vietnamese()),
            "#DIV/0!"
        );
        assert_eq!(shown("0", Subject::Verbatim("ĐÚNG"), &vietnamese()), "ĐÚNG");
    }

    #[test]
    fn a_code_with_an_unreadable_bracket_is_refused_at_parse_rather_than_at_display() {
        let error = Format::parse("[Mauve]0,00").expect_err("mauve is not a colour");
        assert!(
            matches!(error, Error::Bracket(_)),
            "a cell must keep the format it had rather than acquire a broken one: {error:?}",
        );
        assert!(Format::parse("0;0;0;@;0").is_err(), "five sections");
    }

    #[test]
    fn a_column_width_fills_a_repeat_and_an_absent_width_does_not() {
        let format = Format::parse("*.#,##0").expect("parses");
        let wide = self::format(number(1234.0), &format, &vietnamese(), Some(12))
            .expect("formats")
            .text;
        assert_eq!(wide.chars().count(), 12, "{wide:?}");
        assert!(wide.ends_with("1.234"));

        let unconstrained = format_unconstrained(number(1234.0), &format, &vietnamese())
            .expect("formats")
            .text;
        assert_eq!(
            unconstrained, ".1.234",
            "no column to fill, so the repeat draws its character once rather than vanishing",
        );
    }

    /// Task 3.2's second scenario: a date laid out by a code too wide for the column shows the
    /// overflow marker instead of a cut value, and widening the column restores it. This is the
    /// width-overflow mechanism `general` also uses, exercised here through an ordinary date
    /// code rather than through the General format itself.
    #[test]
    fn a_date_too_wide_for_its_column_shows_the_marker_and_recovers_on_widening() {
        let moment = Moment {
            year: 2026,
            month: 9,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            weekday: 1,
        };
        let subject = Subject::Number {
            value: 46_266.0,
            moment: Some(moment),
        };
        let format = Format::parse("dddd, d mmmm yyyy").expect("parses");

        let narrow = self::format(subject, &format, &vietnamese(), Some(6))
            .expect("formats")
            .text;
        assert_eq!(
            narrow, "######",
            "too narrow for the written-out weekday and month: {narrow:?}",
        );

        let wide = self::format(subject, &format, &vietnamese(), Some(40))
            .expect("formats")
            .text;
        assert_eq!(
            wide, "Thứ Ba, 1 Tháng Chín 2026",
            "widening the column recovers the value rather than leaving it stuck as a marker",
        );
    }
}
