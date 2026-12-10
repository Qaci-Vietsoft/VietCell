//! The built-in format catalogue: the formats a person picks from a menu rather than typing.
//!
//! Each entry's code is this crate's own interchange form -- unlocalized, the same text a file
//! stores -- and each entry's name is English source text, never translated here. This crate
//! sits at layer 0 and cannot reach the translation system (see the crate doc), so a name is a
//! key for the first layer that can look one up, the same way every other translatable string
//! in the workspace is declared by its English source rather than by an identifier.

/// One entry in the built-in catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// English source text naming the entry -- the key a translation catalogue looks it up by,
    /// and what a missing translation shows instead.
    pub name: &'static str,
    /// The format code, in its stored interchange form.
    pub code: &'static str,
}

/// The vi-VN đồng convention: the symbol trails the amount with a space, grouped by dots, no
/// decimals -- VietSoft's own design records this as `1.248 ₫`, not `₫1.248,00`.
pub const CURRENCY: Entry = Entry {
    name: "Currency",
    code: "#,##0\" ₫\"",
};

/// The accounting form: a zero shows as a dash and a negative amount is parenthesised rather
/// than signed.
pub const ACCOUNTING: Entry = Entry {
    name: "Accounting",
    code: "#,##0\" ₫\";(#,##0\" ₫\");\"-\"\" ₫\";@",
};

/// Day, month, year -- the order the spec records as the vi-VN short date, and not the order
/// en-US uses from the same calendar.
pub const SHORT_DATE: Entry = Entry {
    name: "Short Date",
    code: "dd/mm/yyyy",
};

/// The weekday and the month written out in words.
pub const LONG_DATE: Entry = Entry {
    name: "Long Date",
    code: "dddd, d mmmm yyyy",
};

/// A 24-hour clock. Vietnamese does not use a 12-hour clock with AM/PM the way en-US does, so
/// this is the only built-in time entry rather than one of a pair.
pub const TIME: Entry = Entry {
    name: "Time",
    code: "hh:mm:ss",
};

/// Every built-in entry, in the order a format picker lists them.
pub const ALL: [Entry; 5] = [CURRENCY, ACCOUNTING, SHORT_DATE, LONG_DATE, TIME];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Conventions, Subject};
    use crate::parse::datetime::{Moment, Names};
    use crate::{Format, format_unconstrained};

    const NAMES: Names<'static> = Names {
        months: &[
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
        ],
        months_short: &[""; 12],
        weekdays: &[
            "Thứ Hai",
            "Thứ Ba",
            "Thứ Tư",
            "Thứ Năm",
            "Thứ Sáu",
            "Thứ Bảy",
            "Chủ Nhật",
        ],
        weekdays_short: &[""; 7],
        meridiem: ("SA", "CH"),
    };

    fn vietnamese() -> Conventions<'static> {
        Conventions {
            decimal: ',',
            grouping: '.',
            names: NAMES,
        }
    }

    fn render(entry: Entry, subject: Subject<'_>) -> String {
        let format = Format::parse(entry.code).expect("a built-in code parses");
        format_unconstrained(subject, &format, &vietnamese())
            .expect("a built-in code formats")
            .text
    }

    fn number(value: f64) -> Subject<'static> {
        Subject::Number {
            value,
            moment: None,
        }
    }

    /// Task 3.4's first clause: the đồng entry trails the amount, groups by dots, and drops
    /// decimals.
    #[test]
    fn the_dong_entry_places_the_symbol_after_the_amount_with_dot_grouping_and_no_decimals() {
        assert_eq!(render(CURRENCY, number(1_234_567.0)), "1.234.567 ₫");
        assert_eq!(
            render(CURRENCY, number(1_234_567.89)),
            "1.234.568 ₫",
            "no decimal places: the code asks for none, so the amount rounds to the nearest \
             đồng rather than keeping cents a đồng amount does not have",
        );
    }

    #[test]
    fn the_accounting_entry_parenthesises_a_negative_amount_and_dashes_a_zero() {
        assert_eq!(render(ACCOUNTING, number(1_234.0)), "1.234 ₫");
        assert_eq!(render(ACCOUNTING, number(-1_234.0)), "(1.234 ₫)");
        assert_eq!(render(ACCOUNTING, number(0.0)), "- ₫");
    }

    /// Task 3.4's second clause: the short date is day-month-year.
    #[test]
    fn the_short_date_is_day_month_year() {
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
        assert_eq!(render(SHORT_DATE, subject), "01/09/2026");
        assert_eq!(render(LONG_DATE, subject), "Thứ Ba, 1 Tháng Chín 2026");
    }

    #[test]
    fn the_time_entry_is_a_twenty_four_hour_clock() {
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
            value: 46_266.0 + (14.0 * 3600.0 + 5.0 * 60.0 + 9.0) / 86_400.0,
            moment: Some(moment),
        };
        assert_eq!(render(TIME, subject), "14:05:09");
    }

    /// Every entry's code must itself be a valid format code: a catalogue offering a broken
    /// code would fail only when someone picked it.
    #[test]
    fn every_built_in_code_parses() {
        for entry in ALL {
            Format::parse(entry.code).unwrap_or_else(|e| {
                panic!("{:?} ({}) does not parse: {e}", entry.name, entry.code)
            });
        }
    }
}
