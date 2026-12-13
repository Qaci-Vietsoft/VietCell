//! The conventions a locale decides: separators, currency, date order, when the week starts.
//!
//! Every convention is required. A locale definition missing one is refused rather than filled
//! in from somewhere else, because a locale that is Vietnamese in nine places and American in
//! the tenth is harder to notice than one that is American throughout: the numbers look right
//! until the one column where they are not.
//!
//! Nothing here formats anything. These are the values a formatter reads, and the formatter
//! lives in `vietcell-numfmt`, which is also layer 0 and therefore unreachable from here. The
//! crate that has both passes one into the other.

use std::fmt;

use crate::LanguageTag;

/// The required-convention list, shared verbatim with `build.rs`.
///
/// Included rather than written twice: a build script cannot use the crate it builds, and two
/// copies would let a convention be required at build time and optional at run time.
mod check {
    include!("../locale_check.rs");
}

pub use check::missing_conventions;

/// Why a locale definition could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocaleError {
    /// The text is not a TOML table.
    Unreadable { reason: String },
    /// A required convention is absent. Names the convention, because that is the only useful
    /// thing to say: the reader has to know which one to add.
    MissingConvention { name: &'static str },
    /// Present but the wrong shape.
    WrongType {
        name: &'static str,
        wanted: &'static str,
    },
    /// A separator has to be exactly one character.
    NotOneCharacter { name: &'static str, found: String },
    /// A list of names with the wrong number of them: twelve months, seven weekdays.
    WrongLength {
        name: &'static str,
        wanted: usize,
        found: usize,
    },
    /// A word outside the documented set.
    UnknownValue { name: &'static str, found: String },
    /// The language tag is not one.
    BadLanguageTag { reason: String },
}

impl fmt::Display for LocaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { reason } => write!(f, "the locale is not a table: {reason}"),
            Self::MissingConvention { name } => write!(
                f,
                "the locale does not define `{name}`, and a locale missing a convention is not \
                 completed from another one"
            ),
            Self::WrongType { name, wanted } => {
                write!(f, "`{name}` must be {wanted}")
            }
            Self::NotOneCharacter { name, found } => write!(
                f,
                "`{name}` must be exactly one character, and `{found}` is not"
            ),
            Self::WrongLength {
                name,
                wanted,
                found,
            } => write!(
                f,
                "`{name}` must hold {wanted} names, and this one holds {found}"
            ),
            Self::UnknownValue { name, found } => {
                write!(f, "`{found}` is not a documented value for `{name}`")
            }
            Self::BadLanguageTag { reason } => f.write_str(reason),
        }
    }
}

impl std::error::Error for LocaleError {}

/// Which side of the amount the currency symbol goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrencyPosition {
    Leading,
    Trailing,
}

/// The order a short date puts its parts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateOrder {
    DayMonthYear,
    MonthDayYear,
    YearMonthDay,
}

/// Whether a clock runs to twelve or to twenty-four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    Twelve,
    TwentyFour,
}

/// A day of the week. Monday is zero, which is also the order the name lists use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// Days from Monday, which is the index into `weekdays`.
    pub const fn from_monday(self) -> u32 {
        match self {
            Self::Monday => 0,
            Self::Tuesday => 1,
            Self::Wednesday => 2,
            Self::Thursday => 3,
            Self::Friday => 4,
            Self::Saturday => 5,
            Self::Sunday => 6,
        }
    }
}

/// Everything a locale decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locale {
    language: LanguageTag,
    pub decimal_separator: char,
    pub grouping_separator: char,
    /// Digits per group, from the decimal point outwards. `[3]` repeats three forever.
    pub group_sizes: Vec<u8>,
    /// What separates a function's arguments. Not the grouping separator, and in vi-VN not a
    /// comma either, because the comma is the decimal point.
    pub list_separator: char,
    pub currency_symbol: String,
    pub currency_position: CurrencyPosition,
    /// What sits between the amount and the symbol. A non-breaking space in vi-VN, so a line
    /// break never leaves the number on one line and its currency on the next.
    pub currency_spacing: String,
    pub currency_code: String,
    pub currency_decimals: u8,
    pub date_order: DateOrder,
    pub short_date: String,
    pub long_date: String,
    pub short_time: String,
    pub long_time: String,
    pub clock: Clock,
    /// Where a calendar starts drawing the week. Separate from the order of `weekdays`, which
    /// is always Monday first so a weekday index means one thing in every locale.
    pub first_weekday: Weekday,
    pub months: [String; 12],
    pub months_short: [String; 12],
    /// Monday first, in every locale.
    pub weekdays: [String; 7],
    pub weekdays_short: [String; 7],
    /// Morning and afternoon, for a code that asks for a twelve-hour clock.
    pub meridiem: (String, String),
    pub default_paper: String,
}

impl Locale {
    /// The Vietnamese conventions shipped with VietCell.
    ///
    /// # Errors
    ///
    /// Any [`LocaleError`], which would be a packaging defect rather than a user mistake; it is
    /// returned rather than panicked on, because nothing in this workspace panics outside a
    /// test.
    pub fn vietnamese() -> Result<Self, LocaleError> {
        Self::load("vi-VN", include_str!("../locales/vi-VN.locale.toml"))
    }

    /// The en-US conventions, which are also the documented default.
    ///
    /// # Errors
    ///
    /// As [`Locale::vietnamese`].
    pub fn english() -> Result<Self, LocaleError> {
        Self::load("en-US", include_str!("../locales/en-US.locale.toml"))
    }

    /// Read a locale definition.
    ///
    /// # Errors
    ///
    /// [`LocaleError::MissingConvention`] naming the first convention that is absent, and the
    /// other variants for one that is present but unusable.
    pub fn load(language: impl Into<String>, text: &str) -> Result<Self, LocaleError> {
        let language = LanguageTag::new(language).map_err(|e| LocaleError::BadLanguageTag {
            reason: e.to_string(),
        })?;
        let table: toml::Table = toml::from_str(text).map_err(|e| LocaleError::Unreadable {
            reason: e.to_string(),
        })?;

        Ok(Self {
            language,
            default_paper: text_value(&table, "default_paper")?,
            decimal_separator: one_char(&table, "decimal_separator")?,
            grouping_separator: one_char(&table, "grouping_separator")?,
            group_sizes: group_sizes(&table)?,
            list_separator: one_char(&table, "list_separator")?,
            currency_symbol: text_value(&table, "currency_symbol")?,
            currency_position: match word(&table, "currency_position")?.as_str() {
                "leading" => CurrencyPosition::Leading,
                "trailing" => CurrencyPosition::Trailing,
                other => {
                    return Err(LocaleError::UnknownValue {
                        name: "currency_position",
                        found: other.to_owned(),
                    });
                }
            },
            currency_spacing: text_value(&table, "currency_spacing")?,
            currency_code: text_value(&table, "currency_code")?,
            currency_decimals: small_number(&table, "currency_decimals")?,
            date_order: match word(&table, "date_order")?.as_str() {
                "day-month-year" => DateOrder::DayMonthYear,
                "month-day-year" => DateOrder::MonthDayYear,
                "year-month-day" => DateOrder::YearMonthDay,
                other => {
                    return Err(LocaleError::UnknownValue {
                        name: "date_order",
                        found: other.to_owned(),
                    });
                }
            },
            short_date: text_value(&table, "short_date")?,
            long_date: text_value(&table, "long_date")?,
            short_time: text_value(&table, "short_time")?,
            long_time: text_value(&table, "long_time")?,
            clock: match word(&table, "clock")?.as_str() {
                "12-hour" => Clock::Twelve,
                "24-hour" => Clock::TwentyFour,
                other => {
                    return Err(LocaleError::UnknownValue {
                        name: "clock",
                        found: other.to_owned(),
                    });
                }
            },
            first_weekday: match word(&table, "first_weekday")?.as_str() {
                "monday" => Weekday::Monday,
                "tuesday" => Weekday::Tuesday,
                "wednesday" => Weekday::Wednesday,
                "thursday" => Weekday::Thursday,
                "friday" => Weekday::Friday,
                "saturday" => Weekday::Saturday,
                "sunday" => Weekday::Sunday,
                other => {
                    return Err(LocaleError::UnknownValue {
                        name: "first_weekday",
                        found: other.to_owned(),
                    });
                }
            },
            months: names(&table, "months")?,
            months_short: names(&table, "months_short")?,
            weekdays: names(&table, "weekdays")?,
            weekdays_short: names(&table, "weekdays_short")?,
            meridiem: {
                let pair: [String; 2] = names(&table, "meridiem")?;
                let mut parts = pair.into_iter();
                match (parts.next(), parts.next()) {
                    (Some(morning), Some(afternoon)) => (morning, afternoon),
                    _ => {
                        return Err(LocaleError::WrongLength {
                            name: "meridiem",
                            wanted: 2,
                            found: 0,
                        });
                    }
                }
            },
        })
    }

    /// Which language this is.
    pub fn language(&self) -> &LanguageTag {
        &self.language
    }

    /// Every convention this crate requires, by the name the file spells it.
    ///
    /// The same list the build script checks, by construction rather than by agreement.
    pub const REQUIRED: [&'static str; check::REQUIRED.len()] = check::REQUIRED;
}

/// A value that must be present, as text. May be empty: en-US puts nothing between an amount
/// and its dollar sign, and that is a convention rather than an omission.
fn text_value(table: &toml::Table, name: &'static str) -> Result<String, LocaleError> {
    match table.get(name) {
        None => Err(LocaleError::MissingConvention { name }),
        Some(toml::Value::String(text)) => Ok(text.clone()),
        Some(_) => Err(LocaleError::WrongType {
            name,
            wanted: "text",
        }),
    }
}

/// One of a documented set of words.
fn word(table: &toml::Table, name: &'static str) -> Result<String, LocaleError> {
    text_value(table, name)
}

/// A separator, which is exactly one character.
fn one_char(table: &toml::Table, name: &'static str) -> Result<char, LocaleError> {
    let text = text_value(table, name)?;
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(only), None) => Ok(only),
        _ => Err(LocaleError::NotOneCharacter { name, found: text }),
    }
}

fn small_number(table: &toml::Table, name: &'static str) -> Result<u8, LocaleError> {
    match table.get(name) {
        None => Err(LocaleError::MissingConvention { name }),
        Some(toml::Value::Integer(value)) => {
            u8::try_from(*value).map_err(|_| LocaleError::WrongType {
                name,
                wanted: "a number from 0 to 255",
            })
        }
        Some(_) => Err(LocaleError::WrongType {
            name,
            wanted: "a whole number",
        }),
    }
}

fn group_sizes(table: &toml::Table) -> Result<Vec<u8>, LocaleError> {
    let name = "group_sizes";
    let Some(value) = table.get(name) else {
        return Err(LocaleError::MissingConvention { name });
    };
    let Some(array) = value.as_array() else {
        return Err(LocaleError::WrongType {
            name,
            wanted: "a list of whole numbers",
        });
    };
    if array.is_empty() {
        return Err(LocaleError::WrongLength {
            name,
            wanted: 1,
            found: 0,
        });
    }
    let mut sizes = Vec::with_capacity(array.len());
    for entry in array {
        let size = entry
            .as_integer()
            .and_then(|n| u8::try_from(n).ok())
            .filter(|n| *n > 0)
            .ok_or(LocaleError::WrongType {
                name,
                wanted: "a list of group sizes of at least one digit",
            })?;
        sizes.push(size);
    }
    Ok(sizes)
}

/// A list of exactly `N` names.
fn names<const N: usize>(
    table: &toml::Table,
    name: &'static str,
) -> Result<[String; N], LocaleError> {
    let Some(value) = table.get(name) else {
        return Err(LocaleError::MissingConvention { name });
    };
    let Some(array) = value.as_array() else {
        return Err(LocaleError::WrongType {
            name,
            wanted: "a list of names",
        });
    };
    let mut collected = Vec::with_capacity(array.len());
    for entry in array {
        match entry.as_str() {
            Some(text) if !text.trim().is_empty() => collected.push(text.to_owned()),
            Some(_) => {
                return Err(LocaleError::WrongType {
                    name,
                    wanted: "a list of names, none of them blank",
                });
            }
            None => {
                return Err(LocaleError::WrongType {
                    name,
                    wanted: "a list of names",
                });
            }
        }
    }
    let found = collected.len();
    collected.try_into().map_err(|_| LocaleError::WrongLength {
        name,
        wanted: N,
        found,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped definition with exactly one convention taken out, which is the fixture task
    /// 1.1 asks for.
    ///
    /// Removing exactly one matters more than it looks. The first version dropped every line
    /// from the key until the next line beginning with `]`, which for a single-line list such
    /// as `group_sizes = [3]` swallowed the following fifteen conventions. Every assertion
    /// still passed, because the loader reads in file order and so reported the first one
    /// missing -- which was the one the test had asked about. It proved nothing.
    fn without(convention: &str) -> String {
        let text = include_str!("../locales/vi-VN.locale.toml");
        let mut out = String::new();
        let mut inside_list = false;
        for line in text.lines() {
            if inside_list {
                // The list this key opened ends on its own closing bracket.
                if line.starts_with(']') {
                    inside_list = false;
                }
                continue;
            }
            if line.starts_with(&format!("{convention} =")) {
                // A list that opens and closes on one line is already dealt with.
                inside_list = line.contains('[') && !line.contains(']');
                continue;
            }
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    #[test]
    fn the_fixture_helper_removes_exactly_one_convention() {
        // The helper is the instrument every test below reads through, so it is calibrated here
        // rather than trusted.
        for convention in Locale::REQUIRED {
            let fixture = without(convention);
            let gone: Vec<&str> = Locale::REQUIRED
                .into_iter()
                .filter(|name| !fixture.contains(&format!("{name} =")))
                .collect();
            assert_eq!(
                gone,
                vec![convention],
                "removing `{convention}` must leave the other twenty in place",
            );
        }
    }

    /// Task 1.1's clause: a fixture locale missing the grouping separator fails to load naming
    /// that convention.
    #[test]
    fn a_locale_missing_the_grouping_separator_is_refused_naming_that_convention() {
        let fixture = without("grouping_separator");
        assert!(
            !fixture.contains("grouping_separator"),
            "the fixture still defines it, so this test would prove nothing",
        );
        let error = Locale::load("vi-VN", &fixture).expect_err("an incomplete locale");
        assert_eq!(
            error,
            LocaleError::MissingConvention {
                name: "grouping_separator"
            },
        );
        assert!(
            error.to_string().contains("grouping_separator"),
            "the message must name the convention to add: {error}",
        );
    }

    #[test]
    fn every_required_convention_is_required_and_the_list_says_which() {
        // Each one removed in turn. This is what stops a convention becoming optional by
        // accident when the loader is edited.
        for convention in Locale::REQUIRED {
            let fixture = without(convention);
            let error = Locale::load("vi-VN", &fixture)
                .map(|_| String::new())
                .unwrap_or_else(|e| e.to_string());
            assert!(
                error.contains(convention),
                "removing `{convention}` left the locale loadable, so it is not required at \
                 all: {error:?}",
            );
        }
    }

    /// Task 1.2's clause, in the two halves this crate can hold: the check rejects a file with
    /// a key removed, and the build script is wired so that rejection fails the build.
    #[test]
    fn the_build_check_rejects_a_file_with_a_key_removed() {
        for convention in Locale::REQUIRED {
            let fixture = without(convention);
            assert_eq!(
                missing_conventions(&fixture),
                vec![convention],
                "the build check must report exactly the key that was removed",
            );
        }
        // The shipped files pass it, or the check would fail every build.
        assert!(
            missing_conventions(include_str!("../locales/vi-VN.locale.toml")).is_empty(),
            "the shipped vi-VN locale is incomplete by the build check's own reckoning",
        );
        assert!(missing_conventions(include_str!("../locales/en-US.locale.toml")).is_empty());
    }

    #[test]
    fn the_build_script_turns_that_rejection_into_a_failed_build() {
        // Reading the build script's source is how this is checked without running a second
        // cargo inside a test. A check that only warned would leave an incomplete locale
        // shipping, which is the whole point of doing this at build time.
        const BUILD: &str = include_str!("../build.rs");
        assert!(
            BUILD.contains("missing_conventions(&text)"),
            "the build script does not run the check",
        );
        assert!(
            BUILD.contains("return Err(Box::new(Incomplete {"),
            "the build script does not fail the build when the check reports something",
        );
        for path in ["locales/vi-VN.locale.toml", "locales/en-US.locale.toml"] {
            assert!(
                BUILD.contains(path),
                "the build script never looks at {path}, so a key removed from it would ship",
            );
        }
    }

    #[test]
    fn the_build_check_and_the_loader_require_the_same_conventions() {
        // Two readers of one file. If the build check looked for a key the loader ignored, a
        // locale could fail to build over a convention nothing uses; if the loader required one
        // the check did not look for, an incomplete locale would build and then refuse to load.
        for convention in Locale::REQUIRED {
            let fixture = without(convention);
            assert_eq!(missing_conventions(&fixture), vec![convention]);
            let error = Locale::load("vi-VN", &fixture)
                .map(|_| String::new())
                .unwrap_or_else(|e| e.to_string());
            assert!(
                error.contains(convention),
                "the build check refuses a locale without `{convention}` and the loader does \
                 not: {error:?}",
            );
        }
    }

    #[test]
    fn the_shipped_locales_load() {
        assert!(Locale::vietnamese().is_ok(), "{:?}", Locale::vietnamese());
        assert!(Locale::english().is_ok(), "{:?}", Locale::english());
    }

    #[test]
    fn a_separator_of_two_characters_is_refused_rather_than_truncated() {
        let text = include_str!("../locales/vi-VN.locale.toml")
            .replace("decimal_separator = \",\"", "decimal_separator = \",.\"");
        assert_eq!(
            Locale::load("vi-VN", &text),
            Err(LocaleError::NotOneCharacter {
                name: "decimal_separator",
                found: ",.".to_owned(),
            }),
        );
    }

    #[test]
    fn an_undocumented_word_is_refused_naming_what_was_written() {
        let text = include_str!("../locales/vi-VN.locale.toml")
            .replace("first_weekday = \"monday\"", "first_weekday = \"thu Hai\"");
        assert_eq!(
            Locale::load("vi-VN", &text),
            Err(LocaleError::UnknownValue {
                name: "first_weekday",
                found: "thu Hai".to_owned(),
            }),
        );
    }

    #[test]
    fn a_short_list_of_names_is_refused_with_the_count_it_wanted() {
        let text = include_str!("../locales/vi-VN.locale.toml").replace(
            "weekdays_short = [\"T2\", \"T3\", \"T4\", \"T5\", \"T6\", \"T7\", \"CN\"]",
            "weekdays_short = [\"T2\", \"T3\"]",
        );
        assert_eq!(
            Locale::load("vi-VN", &text),
            Err(LocaleError::WrongLength {
                name: "weekdays_short",
                wanted: 7,
                found: 2,
            }),
        );
    }
}
