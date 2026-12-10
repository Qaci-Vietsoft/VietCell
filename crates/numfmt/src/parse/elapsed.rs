//! Elapsed time: a duration that is allowed to be longer than a clock.
//!
//! `hh:mm` over a day and six hours reads `06:00`, because an ordinary hour pattern shows where
//! the clock hand points. `[h]:mm` over the same value reads `30:00`, because a duration has no
//! hand and no midnight to wrap at. A timesheet needs the second kind: thirty hours worked is
//! not six hours worked.
//!
//! The bracket is what distinguishes them, and only the first time field may carry it. Fields
//! after it are remainders within the unit above, so `[h]:mm:ss` is total hours, then minutes
//! within the hour, then seconds within the minute.
//!
//! This takes a serial number rather than a decomposed moment, because the total is the point:
//! `Moment` has an `hour` of 6 and nothing that says thirty.

/// Which unit a bracketed field totals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Hours,
    Minutes,
    Seconds,
}

impl Unit {
    const fn from_char(ch: char) -> Option<Self> {
        match ch {
            'h' | 'H' => Some(Self::Hours),
            'm' | 'M' => Some(Self::Minutes),
            's' | 'S' => Some(Self::Seconds),
            _ => None,
        }
    }

    /// How many seconds one of this unit holds.
    const fn seconds(self) -> i64 {
        match self {
            Self::Hours => 3600,
            Self::Minutes => 60,
            Self::Seconds => 1,
        }
    }
}

/// The bracketed field a section opens with, if it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bracketed {
    pub unit: Unit,
    /// The written width, which is the minimum number of digits shown.
    pub width: usize,
}

/// Find the bracketed elapsed field in a section.
///
/// A bracket holding anything else -- a colour, a condition -- is not one of these, so this
/// returns `None` rather than guessing.
pub fn bracketed(section: &str) -> Option<Bracketed> {
    let mut chars = section.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                chars.next();
            }
            '"' => {
                for inner in chars.by_ref() {
                    if inner == '"' {
                        break;
                    }
                }
            }
            '[' => {
                let mut inside = String::new();
                for inner in chars.by_ref() {
                    if inner == ']' {
                        break;
                    }
                    inside.push(inner);
                }
                let mut letters = inside.chars();
                let Some(first) = letters.next() else {
                    continue;
                };
                let Some(unit) = Unit::from_char(first) else {
                    // A colour or a condition. Keep looking: a code may carry both.
                    continue;
                };
                if letters.clone().all(|c| Unit::from_char(c) == Some(unit)) {
                    return Some(Bracketed {
                        unit,
                        width: inside.chars().count(),
                    });
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether a section asks for an elapsed duration.
pub fn is_elapsed(section: &str) -> bool {
    bracketed(section).is_some()
}

/// Render an elapsed section over a serial number of days.
///
/// `None` when the section has no bracketed field, which means it is an ordinary clock pattern
/// and belongs to the date renderer instead.
pub fn render(section: &str, serial: f64) -> Option<String> {
    let field = bracketed(section)?;
    if !serial.is_finite() {
        return None;
    }
    let negative = serial < 0.0;
    let total_seconds = (serial.abs() * 86_400.0).round() as i64;
    let total = total_seconds / field.unit.seconds();

    let mut out = String::new();
    if negative {
        out.push('-');
    }
    let mut emitted = false;
    // Units below the bracketed one are remainders, not totals.
    let mut chars = section.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
            }
            '"' => {
                for inner in chars.by_ref() {
                    if inner == '"' {
                        break;
                    }
                    out.push(inner);
                }
            }
            '[' => {
                let mut inside = String::new();
                for inner in chars.by_ref() {
                    if inner == ']' {
                        break;
                    }
                    inside.push(inner);
                }
                if Unit::from_char(inside.chars().next().unwrap_or(' ')).is_some() && !emitted {
                    out.push_str(&pad(total, field.width));
                    emitted = true;
                }
                // A colour or condition in brackets contributes no text here.
            }
            'h' | 'H' | 'm' | 'M' | 's' | 'S' => {
                let unit = Unit::from_char(ch);
                let width = run_of(&mut chars, ch) + 1;
                if let Some(unit) = unit {
                    let value = remainder(total_seconds, unit, field.unit);
                    out.push_str(&pad(value, width));
                }
            }
            _ => out.push(ch),
        }
    }
    Some(out)
}

/// How much of `unit` is left over once everything above it has been counted.
///
/// Above the bracketed unit there is nothing: it took the whole total. Below it, each unit wraps
/// as a clock does, which is what makes `[h]:mm` read `30:00` rather than `30:1800`.
fn remainder(total_seconds: i64, unit: Unit, bracketed_unit: Unit) -> i64 {
    let per = unit.seconds();
    if per >= bracketed_unit.seconds() {
        return total_seconds / per;
    }
    // Each unit below wraps within the unit immediately above it, not within the bracketed one:
    // seconds wrap at sixty whether the total is counted in hours or in minutes.
    let wrap = match unit {
        Unit::Seconds => 60,
        Unit::Minutes => 3_600,
        Unit::Hours => 86_400,
    };
    (total_seconds % wrap) / per
}

/// Consume a run of the same letter, returning how many extra ones followed.
fn run_of(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, letter: char) -> usize {
    let mut extra = 0usize;
    while chars
        .peek()
        .is_some_and(|c| c.eq_ignore_ascii_case(&letter))
    {
        chars.next();
        extra += 1;
    }
    extra
}

fn pad(value: i64, width: usize) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::datetime::{self, Moment, Names};

    /// Thirty hours, as a serial number of days.
    const THIRTY_HOURS: f64 = 30.0 / 24.0;

    const MONTHS: [&str; 12] = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
    ];
    const WEEKDAYS: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

    fn names() -> Names<'static> {
        Names {
            months: &MONTHS,
            months_short: &MONTHS,
            weekdays: &WEEKDAYS,
            weekdays_short: &WEEKDAYS,
            meridiem: ("SA", "CH"),
        }
    }

    /// Task 2.5's clause: a 30-hour serial shows 30 under an elapsed pattern and 6 under an
    /// ordinary one.
    #[test]
    fn thirty_hours_elapsed_shows_thirty_where_a_clock_shows_six() {
        assert_eq!(
            render("[h]:mm", THIRTY_HOURS).as_deref(),
            Some("30:00"),
            "a duration has no midnight to wrap at: thirty hours worked is not six",
        );

        // The same value through the ordinary clock renderer, which wraps.
        let ordinary = Moment {
            year: 1900,
            month: 1,
            day: 2,
            hour: 6,
            minute: 0,
            second: 0,
            weekday: 0,
        };
        assert_eq!(
            datetime::render(&datetime::parse("hh:mm"), &ordinary, &names()),
            "06:00",
            "an hour pattern shows where the hand points",
        );
        assert_eq!(
            render("hh:mm", THIRTY_HOURS),
            None,
            "an unbracketed pattern is not elapsed, and this renderer must decline it rather \
             than quietly total it",
        );
    }

    #[test]
    fn a_bracketed_unit_takes_the_whole_total_and_the_rest_are_remainders() {
        // 30:45:30 of elapsed time.
        let serial = (30.0 * 3600.0 + 45.0 * 60.0 + 30.0) / 86_400.0;
        assert_eq!(render("[h]:mm:ss", serial).as_deref(), Some("30:45:30"));
        assert_eq!(
            render("[m]:ss", serial).as_deref(),
            Some("1845:30"),
            "total minutes, then seconds within the minute",
        );
        assert_eq!(
            render("[s]", serial).as_deref(),
            Some("110730"),
            "total seconds",
        );
    }

    #[test]
    fn the_written_width_is_a_minimum_and_never_a_truncation() {
        assert_eq!(
            render("[h]", THIRTY_HOURS).as_deref(),
            Some("30"),
            "one letter still shows both digits: a width is a minimum",
        );
        assert_eq!(
            render("[hh]:mm", 5.0 / 24.0).as_deref(),
            Some("05:00"),
            "two letters pad a single-digit total",
        );
        assert_eq!(
            render("[hhh]:mm", 5.0 / 24.0).as_deref(),
            Some("005:00"),
            "and three pad it further",
        );
    }

    #[test]
    fn a_colour_or_condition_in_brackets_is_not_an_elapsed_field() {
        assert_eq!(
            bracketed("[Red]0.00"),
            None,
            "a colour is not a unit of time",
        );
        assert_eq!(bracketed("[>100]0"), None, "nor is a condition");
        assert_eq!(
            bracketed("[Red][h]:mm"),
            Some(Bracketed {
                unit: Unit::Hours,
                width: 1
            }),
            "a code may carry both, and the elapsed field must still be found",
        );
        assert!(!is_elapsed("[Red]0.00"));
        assert!(is_elapsed("[mm]:ss"));
    }

    #[test]
    fn a_bracket_inside_quotes_is_text_rather_than_a_field() {
        assert_eq!(
            bracketed("\"[h]\"0"),
            None,
            "a quoted bracket is the characters themselves",
        );
    }

    #[test]
    fn a_negative_duration_keeps_its_sign() {
        assert_eq!(
            render("[h]:mm", -THIRTY_HOURS).as_deref(),
            Some("-30:00"),
            "a timesheet short of thirty hours is not thirty hours over",
        );
    }

    #[test]
    fn literal_text_is_placed_where_the_code_put_it() {
        assert_eq!(
            render("[h]\" giờ \"mm\" phút\"", THIRTY_HOURS).as_deref(),
            Some("30 giờ 00 phút"),
        );
    }
}
