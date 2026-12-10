//! Hostile input: nothing here may panic, whatever the code or the value.
//!
//! Non-test code in this workspace must not panic, and a format code is user input -- someone
//! types it into a dialog. The sweep covers every reader group 2 built: sections, digits,
//! scaling, dates, elapsed durations, fractions, scientific forms, literals and brackets.
//!
//! Wrapped in a `#[cfg(test)]` module so the unwrap exemption in `clippy.toml` applies, as in
//! the sibling integration tests elsewhere in the workspace.
#[cfg(test)]
mod tests {
    use vietcell_numfmt::{
        Code, Conventions, Format, Selector, Subject,
        parse::{datetime, digits::Digits, elapsed, forms, literal, scale, select},
    };

    /// Codes chosen to break a parser rather than to format anything.
    fn hostile_codes() -> Vec<String> {
        let mut codes: Vec<String> = [
            "",
            ";",
            ";;;",
            ";;;;",
            ";;;;;;;;;;",
            "[",
            "]",
            "[[[[",
            "]]]]",
            "\"",
            "\"\"\"",
            "\\",
            "\\\\\\",
            "0.",
            ".0",
            ".",
            "#",
            "?",
            "[h",
            "h]",
            "[]",
            "[Red",
            "[>",
            "[>0]",
            "[Mauve]0",
            "[Color 0]0",
            "[Color 57]0",
            "[Color]0",
            // Nested and malformed conditions, which task 2.9 names.
            "[>0][<10]0",
            "[[>0]]0",
            "[>0]0;[<0][Red]0;[=0]\"-\"",
            "[>[>0]]0",
            "[<>]0",
            "[>abc]0",
            "[>0",
            "0%%%%%%",
            ",,,,,,",
            "0,,,,,,,,,,",
            "yyyyyyyyyyyyyyyy",
            "mmmmmmmmmmmm",
            "hhhhhhhhhhhh",
            "[hhhhhhhhhhhhhhhh]",
            "AM/PM",
            "A/P",
            "@@@@",
            "0.00\u{0}0",
            "\u{0}",
            "\u{feff}0",
            "0\u{0};\u{0}0",
            // Vietnamese text in every position, since that is the product's own input.
            "\"đồng\"0,00",
            "0\" nghìn đồng\"",
            "dd\" tháng \"mm",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();

        // Long codes: a hundred thousand characters, and a long run of one letter, because a
        // width is read as a run and a run is counted.
        codes.push("0".repeat(100_000));
        codes.push("#,##0.00".repeat(12_500));
        codes.push("m".repeat(100_000));
        codes.push("[h]".repeat(33_333));
        codes.push(";".repeat(100_000));
        codes.push("\\".repeat(100_000));
        codes.push("\"".repeat(100_000));
        codes.push("[".repeat(100_000));
        codes.push("[>0]".repeat(25_000));
        // Deeply nested brackets, which no real code has and a recursive reader would
        // overflow a stack on.
        codes.push(format!("{}0{}", "[".repeat(50_000), "]".repeat(50_000)));
        codes
    }

    const MONTHS: [&str; 12] = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
    ];
    const WEEKDAYS: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

    fn conventions() -> Conventions<'static> {
        Conventions {
            decimal: ',',
            grouping: '.',
            names: datetime::Names {
                months: &MONTHS,
                months_short: &MONTHS,
                weekdays: &WEEKDAYS,
                weekdays_short: &WEEKDAYS,
                meridiem: ("SA", "CH"),
            },
        }
    }

    /// Values chosen for the same reason.
    fn hostile_values() -> Vec<f64> {
        vec![
            0.0,
            -0.0,
            1.0,
            -1.0,
            0.075,
            1.005,
            f64::MIN_POSITIVE,
            // Subnormal: its decimal expansion is hundreds of digits long.
            5e-324,
            1e300,
            -1e300,
            f64::MAX,
            f64::MIN,
            f64::EPSILON,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            9_007_199_254_740_993.0,
            -2_958_465.0,
        ]
    }

    #[test]
    fn no_code_makes_the_section_parser_panic_and_a_fifth_section_is_an_error() {
        let mut rejected = 0usize;
        for code in hostile_codes() {
            match Code::parse(&code) {
                Ok(parsed) => {
                    assert!(
                        (1..=4).contains(&parsed.section_count()),
                        "a parsed code must hold between one and four sections, not {}",
                        parsed.section_count(),
                    );
                    // Every selector must answer without panicking.
                    for selector in [
                        Selector::Positive,
                        Selector::Negative,
                        Selector::Zero,
                        Selector::Text,
                    ] {
                        let _ = parsed.choose(selector);
                    }
                }
                Err(_) => rejected += 1,
            }
        }
        assert!(
            rejected > 0,
            "nothing in a list of deliberately broken codes was refused, so the parser accepts \
             anything and the error type is decoration",
        );
    }

    #[test]
    fn no_pairing_of_code_and_value_makes_a_renderer_panic() {
        // Every renderer over every value. The assertion is that this returns at all: a panic
        // in non-test code is forbidden, and a format code is something a person types.
        for code in hostile_codes() {
            let section = Code::parse(&code)
                .ok()
                .and_then(|c| c.choose(Selector::Positive).map(|s| s.section.to_owned()))
                .unwrap_or_else(|| code.clone());

            let _ = Digits::parse(&section);
            let _ = scale::Scale::parse(&section);
            let _ = datetime::parse(&section);
            let _ = datetime::is_temporal(&section);
            let _ = elapsed::bracketed(&section);
            let _ = elapsed::is_elapsed(&section);
            let fraction = forms::fraction(&section);
            let scientific = forms::scientific(&section);
            let _ = select::read(&section);
            let _ = select::choose(&[section.as_str()], 1.0);
            // The whole formatter over the whole code, which is the path a cell takes.
            if let Ok(format) = Format::parse(&code) {
                for subject in [
                    Subject::Blank,
                    Subject::Text("Hà Nội"),
                    Subject::Verbatim("#DIV/0!"),
                    Subject::Number {
                        value: 1234.5,
                        moment: None,
                    },
                    Subject::Number {
                        value: -0.0,
                        moment: Some(datetime::Moment {
                            year: 2026,
                            month: 9,
                            day: 1,
                            hour: 14,
                            minute: 5,
                            second: 9,
                            weekday: 1,
                        }),
                    },
                ] {
                    for column in [None, Some(0), Some(1), Some(80)] {
                        let _ = vietcell_numfmt::format(subject, &format, &conventions(), column);
                    }
                }
            }
            let pieces = literal::pieces(&section);
            for column in [None, Some(0), Some(1), Some(12), Some(255)] {
                let _ = literal::render(&pieces, "1.234", column);
            }

            // A very long code is paired with two values rather than all of them. The point of
            // the long codes is the parser; the full cross product spends minutes re-proving
            // the same thing, and a sweep nobody will wait for is a sweep nobody runs.
            let values: Vec<f64> = if section.len() > 1_000 {
                vec![0.0, 1.005]
            } else {
                hostile_values()
            };
            let digits = Digits::parse(&section);
            for value in values {
                let _ = digits.render(value, ',');
                let _ = scale::render(&section, value, ',', '.');
                let _ = elapsed::render(&section, value);
                if let Some(form) = fraction.as_ref() {
                    let _ = forms::render_fraction(form, value);
                }
                if let Some(form) = scientific.as_ref() {
                    let _ = forms::render_scientific(form, value, ',');
                }
            }
        }
    }

    #[test]
    fn an_unreadable_bracket_is_refused_rather_than_skipped() {
        // Without this, the sweep above would pass on a reader that returned Ok for every
        // bracket it did not understand, which is the failure that matters: the number would
        // show in the default colour and the code would be reported as applied.
        for code in ["[Mauve]0", "[Color 0]0", "[Color 57]0", "[>abc]0", "[<>]0"] {
            assert!(
                select::read(code).is_err(),
                "{code} must be refused, not quietly accepted",
            );
        }
        // And the readable ones must still be readable, or the check above is vacuous.
        for code in ["[Red]0", "[>0]0", "[h]:mm", "[Color 1]0", "[Đỏ]0", "0.00"] {
            assert!(select::read(code).is_ok(), "{code} must be readable");
        }
    }

    #[test]
    fn deeply_nested_brackets_do_not_exhaust_the_stack() {
        // Fifty thousand opening brackets. A reader written with recursion would overflow
        // here, and an overflow is not a panic this workspace can catch.
        let nested = format!("{}0{}", "[".repeat(50_000), "]".repeat(50_000));
        let _ = select::read(&nested);
        let _ = elapsed::bracketed(&nested);
        let _ = literal::pieces(&nested);
        let _ = datetime::parse(&nested);
    }

    #[test]
    fn a_value_that_is_not_a_number_renders_without_inventing_digits() {
        // The sweep found this: NaN under a code of zero placeholders rendered as 0,00, which
        // is a number, and a wrong one. The zeros came from the placeholders, not from the
        // value, and nothing distinguished them from a real zero.
        for code in ["0.00", "#,##0.00", "#,##0 \"đ\"", "0%"] {
            for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let shown = scale::render(code, value, ',', '.');
                assert!(
                    !shown.chars().any(|c| c.is_ascii_digit()),
                    "a non-finite value must not be dressed up as a number: {value} under \
                     {code:?} rendered as {shown:?}",
                );
            }
            // A finite value through the same code still shows digits, or the assertion above
            // would pass on a renderer that had simply stopped working.
            assert!(
                scale::render(code, 12.5, ',', '.')
                    .chars()
                    .any(|c| c.is_ascii_digit()),
                "{code:?} shows no digits even for 12.5, so the check above proves nothing",
            );
        }
        assert_eq!(
            elapsed::render("[h]:mm", f64::NAN),
            None,
            "a duration that is not a number has no total, and reporting one would invent it",
        );
    }

    #[test]
    fn the_longest_code_still_answers_about_its_sections() {
        // A hundred thousand semicolons is far more than four sections, and the refusal has to
        // name the count rather than take the first four.
        let many = ";".repeat(100_000);
        let error = Code::parse(&many).expect_err("a hundred thousand sections are too many");
        assert!(
            error.to_string().contains("100001"),
            "the error must name how many were found: {error}",
        );
    }
}
