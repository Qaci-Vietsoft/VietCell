//! The vi-VN conventions, one test per convention.
//!
//! One test each rather than one test with eight assertions: a regression then names the
//! convention that broke in the failure line, without anyone reading the body. These are the
//! values the whole product's numbers and dates are built on, and they are the values a
//! reviewer who knows Vietnamese and not Rust can check.
//!
//! Wrapped in a `#[cfg(test)]` module so the unwrap exemption in `clippy.toml` applies, as in
//! the sibling integration tests elsewhere in the workspace.
#[cfg(test)]
mod tests {
    use vietcell_i18n::{Clock, CurrencyPosition, DateOrder, Locale, Weekday};

    fn vietnamese() -> Locale {
        Locale::vietnamese().expect("the shipped vi-VN locale loads")
    }

    #[test]
    fn the_decimal_separator_is_a_comma() {
        assert_eq!(vietnamese().decimal_separator, ',');
    }

    #[test]
    fn the_grouping_separator_is_a_dot() {
        assert_eq!(vietnamese().grouping_separator, '.');
    }

    #[test]
    fn groups_are_three_digits() {
        assert_eq!(
            vietnamese().group_sizes,
            vec![3],
            "one size repeats, so 1234567 reads 1.234.567 rather than being grouped once",
        );
    }

    #[test]
    fn the_list_separator_is_a_semicolon() {
        let locale = vietnamese();
        assert_eq!(locale.list_separator, ';');
        assert_ne!(
            locale.list_separator, locale.decimal_separator,
            "a formula cannot separate arguments with the character that is already inside its \
             numbers: SUM(1,5;2) has two arguments, and with a comma it would have three",
        );
    }

    #[test]
    fn the_dong_sign_follows_the_amount_after_a_non_breaking_space() {
        let locale = vietnamese();
        assert_eq!(locale.currency_symbol, "₫");
        assert_eq!(locale.currency_position, CurrencyPosition::Trailing);
        assert_eq!(
            locale.currency_spacing, "\u{00A0}",
            "a plain space would let a line break leave the number on one line and its \
             currency on the next",
        );
        assert_eq!(
            locale.currency_spacing.chars().count(),
            1,
            "one space, not several: {:?}",
            locale.currency_spacing,
        );
    }

    #[test]
    fn a_date_is_written_day_month_year() {
        let locale = vietnamese();
        assert_eq!(locale.date_order, DateOrder::DayMonthYear);
        assert_eq!(locale.short_date, "dd/mm/yyyy");
        // The pattern and the declared order have to agree, or one of them is decoration.
        let day = locale.short_date.find('d');
        let month = locale.short_date.find('m');
        let year = locale.short_date.find('y');
        assert!(
            day < month && month < year,
            "the short-date pattern {:?} does not put the day first",
            locale.short_date,
        );
    }

    #[test]
    fn the_clock_runs_to_twenty_four() {
        let locale = vietnamese();
        assert_eq!(locale.clock, Clock::TwentyFour);
        assert!(
            !locale.short_time.contains("AM/PM"),
            "a 24-hour locale must not carry a meridiem marker in its time pattern: {:?}",
            locale.short_time,
        );
        assert!(
            locale.short_time.contains("HH"),
            "and it must ask for a padded 24-hour field: {:?}",
            locale.short_time,
        );
    }

    #[test]
    fn the_week_starts_on_monday() {
        let locale = vietnamese();
        assert_eq!(locale.first_weekday, Weekday::Monday);
        assert_eq!(
            locale.first_weekday.from_monday(),
            0,
            "Monday is index zero, which is the index into the weekday names",
        );
        assert_eq!(
            locale.weekdays.first().map(String::as_str),
            Some("Thứ Hai"),
            "and the name list starts there too, or an index means two different things",
        );
        assert_eq!(
            locale.weekdays.last().map(String::as_str),
            Some("Chủ Nhật"),
            "Sunday is the last day of the week here, not the first",
        );
    }

    #[test]
    fn the_month_and_weekday_names_are_vietnamese_and_complete() {
        let locale = vietnamese();
        assert_eq!(locale.months.len(), 12);
        assert_eq!(locale.weekdays.len(), 7);
        assert_eq!(locale.months.first().map(String::as_str), Some("Tháng Một"),);
        assert_eq!(
            locale.months.last().map(String::as_str),
            Some("Tháng Mười Hai"),
        );
        // Not a single English month name left behind in the list.
        for english in ["January", "February", "December", "Monday", "Sunday"] {
            assert!(
                !locale.months.iter().any(|m| m == english)
                    && !locale.weekdays.iter().any(|d| d == english),
                "`{english}` is still in the vi-VN name lists",
            );
        }
    }

    #[test]
    fn dong_amounts_carry_no_decimals() {
        assert_eq!(
            vietnamese().currency_decimals,
            0,
            "the smallest circulating coin is larger than one dong, so decimals read as noise",
        );
        assert_eq!(vietnamese().currency_code, "VND");
    }

    /// The separators are the thing most likely to be hard-coded by accident, so the two shipped
    /// locales are compared rather than each being checked alone.
    #[test]
    fn the_two_shipped_locales_disagree_about_every_separator() {
        let vi = vietnamese();
        let en = Locale::english().expect("the shipped en-US locale loads");
        assert_ne!(vi.decimal_separator, en.decimal_separator);
        assert_ne!(vi.grouping_separator, en.grouping_separator);
        assert_ne!(vi.list_separator, en.list_separator);
        assert_ne!(vi.currency_position, en.currency_position);
        assert_ne!(vi.date_order, en.date_order);
        assert_ne!(vi.clock, en.clock);
        assert_ne!(
            vi.first_weekday, en.first_weekday,
            "a formatter that passed this file's tests while reading its author's own \
             conventions would have to get both of these wrong in the same direction",
        );
    }

    #[test]
    fn a_locale_tag_is_carried_rather_than_assumed() {
        assert_eq!(vietnamese().language().as_str(), "vi-VN");
        assert_eq!(
            Locale::english().expect("en-US loads").language().as_str(),
            "en-US",
        );
    }
}
