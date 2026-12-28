//! Date and time patterns, and the one letter that means two things.
//!
//! `m` is a month in `dd/mm/yyyy` and a minute in `hh:mm`. Nothing in the letter itself says
//! which, so it is decided here, while reading the pattern, from what came before it: a month
//! unless an hour pattern preceded it. Deciding later, at render time, would mean carrying the
//! ambiguity into every caller and resolving it again each time.
//!
//! Month and weekday names arrive from outside. This crate is layer 0 and cannot reach the
//! translation system, so a name written here would ship in English in a Vietnamese product.

/// A point in time, already decomposed.
///
/// Decomposed rather than a serial number because turning a serial into a date is the date
/// system's job, and the date system lives in another crate this one cannot reach. Whoever
/// knows whether the workbook counts from 1900 or 1904 does that conversion and passes the
/// parts in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub year: i32,
    /// 1-12.
    pub month: u32,
    /// 1-31.
    pub day: u32,
    /// 0-23.
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// 0 = Monday, as the vi-VN convention has the week start.
    pub weekday: u32,
}

/// The names a locale gives months and weekdays.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    pub months: &'a [&'a str; 12],
    pub months_short: &'a [&'a str; 12],
    /// Monday first.
    pub weekdays: &'a [&'a str; 7],
    pub weekdays_short: &'a [&'a str; 7],
    /// What follows a 12-hour time, morning and afternoon.
    pub meridiem: (&'a str, &'a str),
}

/// One resolved piece of a date pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    /// Year, with the written width: 2 or 4 digits.
    Year(usize),
    /// Month as a number, a short name or a full name, by the written width.
    Month(usize),
    Day(usize),
    /// Hour, and whether a meridiem marker later in the pattern makes it a 12-hour clock.
    Hour {
        width: usize,
        twelve: bool,
    },
    Minute(usize),
    Second(usize),
    Meridiem,
    Literal(String),
}

/// Read a pattern, resolving each `m` to a month or a minute as it goes.
pub fn parse(pattern: &str) -> Vec<Field> {
    let twelve = has_meridiem(pattern);
    let mut fields: Vec<Field> = Vec::new();
    // Set by an hour pattern and cleared by anything that is not a time field, because `m`
    // means minute only while it is still reading a clock.
    let mut after_hour = false;
    let chars: Vec<char> = pattern.chars().collect();
    let mut at = 0usize;
    while let Some(ch) = chars.get(at).copied() {
        if ch == '\\' {
            if let Some(escaped) = chars.get(at + 1) {
                push_literal(&mut fields, *escaped);
            }
            at += 2;
            continue;
        }
        if ch == '"' {
            at += 1;
            while let Some(inner) = chars.get(at).copied() {
                at += 1;
                if inner == '"' {
                    break;
                }
                push_literal(&mut fields, inner);
            }
            continue;
        }
        // AM/PM is a word, not a letter, so it is matched before the letter runs.
        if let Some(length) = meridiem_at(&chars, at) {
            fields.push(Field::Meridiem);
            at += length;
            continue;
        }

        let lower = ch.to_ascii_lowercase();
        if matches!(lower, 'y' | 'm' | 'd' | 'h' | 's') {
            let width = run_length(&chars, at, lower);
            match lower {
                'y' => {
                    fields.push(Field::Year(width));
                    after_hour = false;
                }
                'd' => {
                    fields.push(Field::Day(width));
                    after_hour = false;
                }
                'h' => {
                    fields.push(Field::Hour { width, twelve });
                    after_hour = true;
                }
                's' => {
                    fields.push(Field::Second(width));
                    // A second keeps the clock open, so `h:m:s` and `h:s:m` both read minutes.
                    after_hour = true;
                }
                // The ambiguous one. As in Excel it is a minute after an hour, and also right
                // before a second (`mm:ss`), which nothing before it can tell.
                _ => fields.push(if after_hour || second_follows(&chars, at + width) {
                    Field::Minute(width)
                } else {
                    Field::Month(width)
                }),
            }
            at += width;
            continue;
        }
        // A separator between two time fields does not close the clock: `hh:mm` has a colon in
        // the middle of it.
        if !matches!(ch, ':' | ' ') {
            after_hour = false;
        }
        push_literal(&mut fields, ch);
        at += 1;
    }
    fields
}

/// Whether the next letter field after `from` is a second, skipping only the separators a clock
/// uses between its fields.
fn second_follows(chars: &[char], from: usize) -> bool {
    chars
        .get(from..)
        .unwrap_or_default()
        .iter()
        .find(|c| !matches!(c, ':' | ' ' | '.'))
        .is_some_and(|c| c.eq_ignore_ascii_case(&'s'))
}

/// Whether the pattern carries a meridiem marker, which makes every hour in it a 12-hour one.
fn has_meridiem(pattern: &str) -> bool {
    let chars: Vec<char> = pattern.chars().collect();
    (0..chars.len()).any(|at| meridiem_at(&chars, at).is_some())
}

/// The length of a meridiem marker at this position, if one starts here.
/// Compares only as many characters as the longest marker. Collecting the rest of the pattern
/// into a string here instead would make this quadratic, and a format code is user input: a
/// hundred thousand characters of it took three minutes before this was a slice comparison.
fn meridiem_at(chars: &[char], at: usize) -> Option<usize> {
    for marker in ["AM/PM", "A/P"] {
        let width = marker.chars().count();
        let window = chars.get(at..at.saturating_add(width))?;
        if window
            .iter()
            .zip(marker.chars())
            .all(|(have, want)| have.eq_ignore_ascii_case(&want))
        {
            return Some(width);
        }
    }
    None
}

/// How many times the same letter repeats from this position.
fn run_length(chars: &[char], at: usize, letter: char) -> usize {
    let mut width = 0usize;
    while chars
        .get(at + width)
        .is_some_and(|c| c.to_ascii_lowercase() == letter)
    {
        width += 1;
    }
    width.max(1)
}

/// Append a character to the trailing literal, or start one.
fn push_literal(fields: &mut Vec<Field>, ch: char) {
    match fields.last_mut() {
        Some(Field::Literal(text)) => text.push(ch),
        _ => fields.push(Field::Literal(ch.to_string())),
    }
}

/// Render resolved fields over a moment.
pub fn render(fields: &[Field], moment: &Moment, names: &Names<'_>) -> String {
    let mut out = String::new();
    for field in fields {
        match field {
            Field::Literal(text) => out.push_str(text),
            Field::Year(width) => {
                if *width <= 2 {
                    out.push_str(&pad(moment.year.rem_euclid(100) as u32, 2));
                } else {
                    out.push_str(&moment.year.to_string());
                }
            }
            Field::Month(width) => match width {
                1 => out.push_str(&moment.month.to_string()),
                2 => out.push_str(&pad(moment.month, 2)),
                3 => out.push_str(name(names.months_short, moment.month.saturating_sub(1))),
                _ => out.push_str(name(names.months, moment.month.saturating_sub(1))),
            },
            Field::Day(width) => match width {
                1 => out.push_str(&moment.day.to_string()),
                2 => out.push_str(&pad(moment.day, 2)),
                3 => out.push_str(name(names.weekdays_short, moment.weekday)),
                _ => out.push_str(name(names.weekdays, moment.weekday)),
            },
            Field::Hour { width, twelve } => {
                let hour = if *twelve {
                    match moment.hour % 12 {
                        0 => 12,
                        other => other,
                    }
                } else {
                    moment.hour
                };
                if *width <= 1 {
                    out.push_str(&hour.to_string());
                } else {
                    out.push_str(&pad(hour, 2));
                }
            }
            Field::Minute(width) => {
                if *width <= 1 {
                    out.push_str(&moment.minute.to_string());
                } else {
                    out.push_str(&pad(moment.minute, 2));
                }
            }
            Field::Second(width) => {
                if *width <= 1 {
                    out.push_str(&moment.second.to_string());
                } else {
                    out.push_str(&pad(moment.second, 2));
                }
            }
            Field::Meridiem => {
                let (morning, afternoon) = names.meridiem;
                out.push_str(if moment.hour < 12 { morning } else { afternoon });
            }
        }
    }
    out
}

/// A name from a locale table, or an empty string rather than a panic on a bad index.
fn name<'a>(table: &'a [&'a str], index: u32) -> &'a str {
    table.get(index as usize).copied().unwrap_or("")
}

fn pad(value: u32, width: usize) -> String {
    let text = value.to_string();
    if text.len() >= width {
        return text;
    }
    let mut out = String::with_capacity(width);
    for _ in 0..width - text.len() {
        out.push('0');
    }
    out.push_str(&text);
    out
}

/// Whether a section asks for a date or a time at all.
///
/// A code that does is not applied to text: `dd/mm/yyyy` over the word `hôm nay` has no date to
/// lay out, and converting the text into one would invent a value.
pub fn is_temporal(section: &str) -> bool {
    !parse(section)
        .iter()
        .all(|field| matches!(field, Field::Literal(_)))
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

    fn names() -> Names<'static> {
        Names {
            months: &MONTHS,
            months_short: &MONTHS_SHORT,
            weekdays: &WEEKDAYS,
            weekdays_short: &WEEKDAYS_SHORT,
            meridiem: ("SA", "CH"),
        }
    }

    /// 1 September 2026, a Tuesday, at 14:05:09.
    fn moment() -> Moment {
        Moment {
            year: 2026,
            month: 9,
            day: 1,
            hour: 14,
            minute: 5,
            second: 9,
            weekday: 1,
        }
    }

    fn show(pattern: &str) -> String {
        render(&parse(pattern), &moment(), &names())
    }

    /// Task 2.4's first clause: the same letter resolves to minutes after an hour pattern.
    #[test]
    fn m_after_an_hour_is_a_minute() {
        assert_eq!(
            parse("hh:mm"),
            vec![
                Field::Hour {
                    width: 2,
                    twelve: false
                },
                Field::Literal(":".to_owned()),
                Field::Minute(2),
            ]
        );
        assert_eq!(show("hh:mm"), "14:05");
        assert_eq!(
            show("hh:mm:ss"),
            "14:05:09",
            "and the minute between two time fields stays a minute",
        );
        assert_eq!(
            show("h:m"),
            "14:5",
            "a single letter is the unpadded form of the same field",
        );
    }

    /// RT-X-03 QA D1: `mm:ss` has no hour before the `mm`; the second after it makes it a minute.
    #[test]
    fn m_before_a_second_is_a_minute() {
        assert_eq!(
            parse("mm:ss"),
            vec![
                Field::Minute(2),
                Field::Literal(":".into()),
                Field::Second(2)
            ],
        );
        assert!(
            matches!(parse("mm")[0], Field::Month(2)),
            "alone it stays a month"
        );
    }

    /// Task 2.4's second clause: the same letter resolves to a month after a day pattern.
    #[test]
    fn m_after_a_day_is_a_month() {
        assert_eq!(
            parse("dd/mm/yyyy"),
            vec![
                Field::Day(2),
                Field::Literal("/".to_owned()),
                Field::Month(2),
                Field::Literal("/".to_owned()),
                Field::Year(4),
            ]
        );
        assert_eq!(
            show("dd/mm/yyyy"),
            "01/09/2026",
            "day before month: the vi-VN order, and the reason this resolution matters",
        );
        assert_eq!(
            show("dd/mm/yyyy hh:mm"),
            "01/09/2026 14:05",
            "one pattern, the first m a month and the second a minute",
        );
    }

    /// Task 2.4's third clause: a text value under a date code is not converted.
    #[test]
    fn a_date_code_does_not_apply_to_text() {
        assert!(is_temporal("dd/mm/yyyy"), "that is a date pattern");
        assert!(is_temporal("hh:mm"));
        assert!(
            !is_temporal("\"hôm nay\""),
            "quoted words are literal text, not a pattern",
        );
        assert!(!is_temporal("@"), "the text placeholder is not temporal");

        // A three-section code says nothing about text, so text is shown unformatted rather
        // than laid out as a date it does not contain.
        let code = crate::Code::parse("dd/mm/yyyy").expect("a one-section date code parses");
        assert_eq!(
            code.choose(crate::Selector::Text),
            None,
            "a date code over the word `hôm nay` has no date to lay out, and converting the \
             text into one would invent a value",
        );
    }

    #[test]
    fn a_month_name_and_a_weekday_name_come_from_the_locale() {
        assert_eq!(show("mmm"), "Th9");
        assert_eq!(show("mmmm"), "Tháng Chín");
        assert_eq!(show("ddd"), "T3", "1 September 2026 is a Tuesday");
        assert_eq!(show("dddd"), "Thứ Ba");
        assert_eq!(
            show("dddd, d mmmm yyyy"),
            "Thứ Ba, 1 Tháng Chín 2026",
            "a long Vietnamese date, assembled from the locale's own words",
        );
    }

    #[test]
    fn a_meridiem_marker_turns_every_hour_in_the_pattern_into_a_twelve_hour_one() {
        assert_eq!(
            show("h:mm AM/PM"),
            "2:05 CH",
            "14:05 is 2:05 in the afternoon"
        );
        assert_eq!(
            show("hh:mm"),
            "14:05",
            "and without the marker the same pattern is a 24-hour clock",
        );
        let midnight = Moment {
            hour: 0,
            ..moment()
        };
        assert_eq!(
            render(&parse("h:mm AM/PM"), &midnight, &names()),
            "12:05 SA",
            "hour zero on a twelve-hour clock is 12, not 0",
        );
    }

    #[test]
    fn a_two_digit_year_keeps_the_last_two_digits() {
        assert_eq!(show("dd/mm/yy"), "01/09/26");
    }

    #[test]
    fn an_escaped_or_quoted_letter_is_text_and_not_a_field() {
        assert_eq!(
            show("\"ngày \"d\" tháng \"m"),
            "ngày 1 tháng 9",
            "the d and m inside quotes are words, the ones outside are fields",
        );
        assert_eq!(show("\\d"), "d", "an escaped letter is the letter itself");
    }
}
