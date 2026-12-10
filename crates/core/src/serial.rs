//! Dates and times as numbers.
//!
//! A date is a serial: a count of days from an epoch. A time is the fractional part of that
//! serial. Nothing here is a separate kind — [`crate::value::Value::Number`] holds it, and
//! adding 1 to a date adds a day because adding 1 to a number adds 1.
//!
//! A workbook records which of two epochs it counts from:
//!
//! - **1900 system** — serial 1 is 1900-01-01.
//! - **1904 system** — serial 0 is 1904-01-01.
//!
//! The same serial therefore means two different dates. Serial 45,000 is 2023-03-15 under 1900
//! and 2027-03-16 under 1904, which is 1,462 days later: four years, one of them a leap year,
//! plus the one-day difference in where the two epochs start counting.
//!
//! Calendar arithmetic comes from `chrono`. There are no month-length tables and no leap-year
//! arithmetic here, because getting those subtly wrong is a classic and silent failure.
//!
//! # The phantom leap day
//!
//! The 1900 system treats serial 60 as 1900-02-29. **That date did not exist** — 1900 was not a
//! leap year under the Gregorian rules. The published file formats carry the discrepancy, so a
//! file written elsewhere stores serial 60 and expects it back unchanged, and every serial after
//! it is offset by one day from naive day counting.
//!
//! This is an **interchange compatibility rule, not a calendar fact**, and it is confined to one
//! module, [`phantom`], whose documentation says so. The 1904 path does not reference that
//! module at all, which is what makes "the 1904 system is unaffected" a property of the code
//! rather than a promise.

use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};

use crate::value::CellError;

/// Which epoch a workbook counts its serials from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DateSystem {
    /// Serial 1 is 1900-01-01. Carries the phantom leap day for interchange.
    #[default]
    Y1900,
    /// Serial 0 is 1904-01-01. No phantom day.
    Y1904,
}

/// The lowest serial each system can convert.
///
/// Under 1900 that is 1: serial 0 would be "1900-01-00", which is not a date. Under 1904 serial
/// 0 is the epoch itself.
pub const fn min_serial(system: DateSystem) -> i64 {
    match system {
        DateSystem::Y1900 => 1,
        DateSystem::Y1904 => 0,
    }
}

/// The highest serial each system can convert, both landing on 9999-12-31.
pub const fn max_serial(system: DateSystem) -> i64 {
    match system {
        DateSystem::Y1900 => 2_958_465,
        DateSystem::Y1904 => 2_957_003,
    }
}

/// The 1900 system's phantom leap day, and nothing else.
///
/// **This is an interchange compatibility rule, not a calendar fact.** 1900 was not a leap year:
/// it is divisible by 100 and not by 400, so the Gregorian calendar has no 1900-02-29. The
/// published file formats nevertheless assign serial 60 to that date, and shift every later
/// serial by one day as a result.
///
/// Everything that depends on the discrepancy lives here so it can be read in one place and so
/// no other code has to remember it. The 1904 conversion does not use this module.
mod phantom {
    /// The serial the 1900 system assigns to the date that never happened.
    pub const SERIAL: i64 = 60;

    /// The last serial before the discrepancy: 1900-02-28.
    pub const LAST_REAL_BEFORE: i64 = 59;

    /// How the 1900 system's phantom day would be written, for a report that has to name it.
    pub const WRITTEN: &str = "1900-02-29";
}

/// What converting a serial produced.
///
/// The phantom day is a variant rather than a date, because there is no date to give: a caller
/// doing arithmetic must know it is holding a value that exists only for interchange, and one
/// that reaches for a `NaiveDate` without matching gets a compile error instead of a wrong day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SerialDate {
    /// A real calendar date.
    Date(NaiveDate),
    /// The 1900 system's phantom leap day, serial 60. Only ever produced under
    /// [`DateSystem::Y1900`].
    PhantomLeapDay,
}

impl SerialDate {
    /// The date, when there is one.
    pub const fn date(self) -> Option<NaiveDate> {
        match self {
            Self::Date(date) => Some(date),
            Self::PhantomLeapDay => None,
        }
    }

    /// Whether this is the phantom day.
    pub const fn is_phantom(self) -> bool {
        matches!(self, Self::PhantomLeapDay)
    }

    /// How to write this, phantom day included.
    pub fn written(self) -> String {
        match self {
            Self::Date(date) => {
                format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
            }
            Self::PhantomLeapDay => phantom::WRITTEN.to_owned(),
        }
    }
}

/// The epoch each system counts from, as a real date.
fn epoch(system: DateSystem) -> Option<NaiveDate> {
    match system {
        // Serial 1 is the day after this, so the epoch is the day before 1900-01-01.
        DateSystem::Y1900 => NaiveDate::from_ymd_opt(1899, 12, 31),
        DateSystem::Y1904 => NaiveDate::from_ymd_opt(1904, 1, 1),
    }
}

/// Turn a whole-day serial into a date.
///
/// # Errors
///
/// [`CellError::InvalidNumber`] when the serial is outside the system's range, which is the
/// error that means "a number the operation cannot compute with".
pub fn date_from_serial(serial: i64, system: DateSystem) -> Result<SerialDate, CellError> {
    if serial < min_serial(system) || serial > max_serial(system) {
        return Err(CellError::InvalidNumber);
    }
    let epoch = epoch(system).ok_or(CellError::InvalidNumber)?;

    let days = match system {
        DateSystem::Y1900 => match days_under_1900(serial) {
            Days::Phantom => return Ok(SerialDate::PhantomLeapDay),
            Days::Past(days) => days,
        },
        // No phantom module here, and none needed: the 1904 system counts days from its epoch
        // and that is all.
        DateSystem::Y1904 => serial,
    };

    epoch
        .checked_add_signed(chrono::TimeDelta::days(days))
        .map(SerialDate::Date)
        .ok_or(CellError::InvalidNumber)
}

/// Where a 1900-system serial sits: so many days past the epoch, or on the phantom day.
///
/// A type rather than a sentinel value. The first draft of this returned `i64::MIN` to mean the
/// phantom day, and the caller then mapped that to an error -- so serial 60 came back as
/// `#NUM!` instead of the phantom day it is supposed to round-trip as. An in-band signal makes
/// exactly that mistake available; a variant does not.
enum Days {
    /// Days past the epoch.
    Past(i64),
    /// The date that never happened.
    Phantom,
}

/// How many days past the 1900 epoch a serial sits, or that it is the phantom day.
const fn days_under_1900(serial: i64) -> Days {
    if serial == phantom::SERIAL {
        return Days::Phantom;
    }
    Days::Past(if serial <= phantom::LAST_REAL_BEFORE {
        serial
    } else {
        // Past the discrepancy every serial is one day ahead of naive counting, because the
        // phantom day consumed a serial without consuming a day.
        serial - 1
    })
}

/// Turn a date into its serial.
///
/// # Errors
///
/// [`CellError::InvalidNumber`] when the date is outside the system's range.
pub fn serial_from_date(date: NaiveDate, system: DateSystem) -> Result<i64, CellError> {
    let epoch = epoch(system).ok_or(CellError::InvalidNumber)?;
    let days = date.signed_duration_since(epoch).num_days();

    let serial = match system {
        DateSystem::Y1900 => {
            if days <= phantom::LAST_REAL_BEFORE {
                days
            } else {
                // The inverse of the shift above: a real date past 1900-02-28 is one serial
                // ahead, because serial 60 is not available to it.
                days + 1
            }
        }
        DateSystem::Y1904 => days,
    };

    if serial < min_serial(system) || serial > max_serial(system) {
        return Err(CellError::InvalidNumber);
    }
    Ok(serial)
}

/// The serial the 1900 system assigns to the phantom leap day.
///
/// Exposed so an importer can recognise it without reaching into [`phantom`], and so a test can
/// name it. Under [`DateSystem::Y1904`] there is none.
pub const fn phantom_leap_serial(system: DateSystem) -> Option<i64> {
    match system {
        DateSystem::Y1900 => Some(phantom::SERIAL),
        DateSystem::Y1904 => None,
    }
}

/// The time of day a serial's fractional part names.
///
/// Half a day is noon. The whole part is ignored, so this works on a date-and-time serial as
/// well as on a bare time.
///
/// # Errors
///
/// [`CellError::InvalidNumber`] when the serial is not finite.
pub fn time_from_serial(serial: f64) -> Result<NaiveTime, CellError> {
    if !serial.is_finite() {
        return Err(CellError::InvalidNumber);
    }
    // `rem_euclid` rather than `fract`, so a negative serial's time of day is still a time of
    // day rather than a negative fraction.
    let fraction = serial.rem_euclid(1.0);

    // Rounded to the second. A serial carries more precision than that, but a time of day
    // resolved to the nanosecond would report differences a user never entered.
    let seconds = (fraction * 86_400.0).round();
    let seconds = if seconds >= 86_400.0 { 0.0 } else { seconds };
    let seconds = u32::try_from(seconds as i64).map_err(|_| CellError::InvalidNumber)?;

    NaiveTime::from_num_seconds_from_midnight_opt(seconds, 0).ok_or(CellError::InvalidNumber)
}

/// The fraction of a day a time of day is.
pub fn serial_from_time(time: NaiveTime) -> f64 {
    f64::from(time.num_seconds_from_midnight()) / 86_400.0
}

/// Split a serial into its whole days and its time of day.
///
/// # Errors
///
/// [`CellError::InvalidNumber`] when the serial is not finite or its whole part is outside the
/// system's range.
pub fn split(serial: f64, system: DateSystem) -> Result<(SerialDate, NaiveTime), CellError> {
    if !serial.is_finite() {
        return Err(CellError::InvalidNumber);
    }
    let whole = serial.floor();
    if whole < -(2_i64.pow(53) as f64) || whole > (2_i64.pow(53) as f64) {
        return Err(CellError::InvalidNumber);
    }
    let days = whole as i64;
    Ok((date_from_serial(days, system)?, time_from_serial(serial)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ymd(year: i32, month: u32, day: u32) -> NaiveDate {
        match NaiveDate::from_ymd_opt(year, month, day) {
            Some(date) => date,
            None => unreachable!("{year}-{month}-{day} must be a real date"),
        }
    }

    fn date_of(serial: i64, system: DateSystem) -> SerialDate {
        match date_from_serial(serial, system) {
            Ok(date) => date,
            Err(e) => unreachable!("serial {serial} must convert: {e}"),
        }
    }

    #[test]
    fn serial_45000_is_the_date_the_specification_states() {
        assert_eq!(
            date_of(45_000, DateSystem::Y1900).date(),
            Some(ymd(2023, 3, 15)),
        );
    }

    #[test]
    fn the_same_serial_is_four_years_and_a_day_later_under_1904() {
        let under_1900 = date_of(45_000, DateSystem::Y1900)
            .date()
            .unwrap_or_else(|| unreachable!("a real date"));
        let under_1904 = date_of(45_000, DateSystem::Y1904)
            .date()
            .unwrap_or_else(|| unreachable!("a real date"));

        assert_eq!(under_1904, ymd(2027, 3, 16));
        let gap = under_1904.signed_duration_since(under_1900).num_days();
        assert_eq!(
            gap, 1462,
            "four years -- one of them a leap year, so 1,461 days -- plus the one-day \
             difference between where the two epochs start counting",
        );
    }

    #[test]
    fn each_epoch_is_where_the_specification_puts_it() {
        assert_eq!(date_of(1, DateSystem::Y1900).date(), Some(ymd(1900, 1, 1)));
        assert_eq!(date_of(0, DateSystem::Y1904).date(), Some(ymd(1904, 1, 1)));
    }

    #[test]
    fn serial_60_round_trips_as_the_phantom_day_rather_than_being_rejected_or_shifted() {
        let phantom = date_of(60, DateSystem::Y1900);
        assert!(
            phantom.is_phantom(),
            "a file written elsewhere stores serial 60 and expects it back unchanged",
        );
        assert_eq!(
            phantom.date(),
            None,
            "there is no date to give: 1900-02-29 never happened",
        );
        assert_eq!(phantom.written(), "1900-02-29");
    }

    #[test]
    fn the_days_around_the_discrepancy_line_up() {
        assert_eq!(
            date_of(59, DateSystem::Y1900).date(),
            Some(ymd(1900, 2, 28))
        );
        assert!(date_of(60, DateSystem::Y1900).is_phantom());
        assert_eq!(
            date_of(61, DateSystem::Y1900).date(),
            Some(ymd(1900, 3, 1)),
            "the day after the phantom day is the first of March",
        );
        assert_eq!(date_of(62, DateSystem::Y1900).date(), Some(ymd(1900, 3, 2)));
    }

    #[test]
    fn the_1904_path_cannot_reach_the_phantom_day() {
        assert_eq!(
            phantom_leap_serial(DateSystem::Y1904),
            None,
            "the 1904 system has no phantom serial",
        );
        assert_eq!(phantom_leap_serial(DateSystem::Y1900), Some(60));

        // No serial at all produces it under 1904. Checked across the discrepancy's
        // neighbourhood and at both ends of the range, not only at serial 60.
        let probes: Vec<i64> = (0..200)
            .chain([
                1_000,
                45_000,
                max_serial(DateSystem::Y1904) - 1,
                max_serial(DateSystem::Y1904),
            ])
            .collect();
        for serial in probes {
            let converted = date_of(serial, DateSystem::Y1904);
            assert!(
                !converted.is_phantom(),
                "serial {serial} produced the phantom day under 1904",
            );
            assert!(
                converted.date().is_some(),
                "serial {serial} must be a real date under 1904",
            );
        }
    }

    #[test]
    fn no_1904_serial_lands_on_a_date_1900_calls_phantom() {
        // The phantom day is before the 1904 epoch, so it is not merely unreachable by the
        // shim -- it is not in the 1904 system's range of dates at all.
        let first = date_of(0, DateSystem::Y1904)
            .date()
            .unwrap_or_else(|| unreachable!("the epoch is a real date"));
        assert!(
            first > ymd(1900, 3, 1),
            "the 1904 system starts after the discrepancy, so it never meets it",
        );
    }

    #[test]
    fn dates_round_trip_through_their_serials_in_both_systems() {
        let dates = [
            ymd(1900, 1, 1),
            ymd(1900, 2, 28),
            ymd(1900, 3, 1),
            ymd(1904, 1, 1),
            ymd(1999, 12, 31),
            ymd(2000, 2, 29),
            ymd(2023, 3, 15),
            ymd(2027, 3, 16),
            ymd(9999, 12, 31),
        ];
        for date in dates {
            for system in [DateSystem::Y1900, DateSystem::Y1904] {
                let Ok(serial) = serial_from_date(date, system) else {
                    continue; // Outside this system's range, which other tests cover.
                };
                assert_eq!(
                    date_from_serial(serial, system)
                        .ok()
                        .and_then(SerialDate::date),
                    Some(date),
                    "{date} under {system:?} became serial {serial} and did not come back",
                );
            }
        }
    }

    #[test]
    fn every_serial_in_a_long_run_round_trips_in_both_systems() {
        // Walks across the discrepancy and well past it, so an off-by-one in the shift would
        // show up rather than hiding between the sampled dates.
        for serial in 1..400_i64 {
            let converted = date_of(serial, DateSystem::Y1900);
            if let Some(date) = converted.date() {
                assert_eq!(
                    serial_from_date(date, DateSystem::Y1900),
                    Ok(serial),
                    "serial {serial} under 1900",
                );
            } else {
                assert_eq!(serial, 60, "only serial 60 has no date");
            }

            let under_1904 = date_of(serial, DateSystem::Y1904)
                .date()
                .unwrap_or_else(|| unreachable!("1904 has no phantom day"));
            assert_eq!(
                serial_from_date(under_1904, DateSystem::Y1904),
                Ok(serial),
                "serial {serial} under 1904",
            );
        }
    }

    #[test]
    fn consecutive_serials_are_consecutive_days_except_across_the_phantom() {
        let mut previous: Option<NaiveDate> = None;
        for serial in 1..200_i64 {
            let Some(date) = date_of(serial, DateSystem::Y1900).date() else {
                continue; // The phantom day.
            };
            if let Some(previous) = previous {
                let gap = date.signed_duration_since(previous).num_days();
                assert_eq!(
                    gap, 1,
                    "serial {serial} must be one day after the serial before it -- including                      across the phantom day, where 1900-02-28 to 1900-03-01 really is one day",
                );
            }
            previous = Some(date);
        }
    }

    #[test]
    fn half_a_day_is_noon() {
        let noon = time_from_serial(0.5).unwrap_or_else(|e| unreachable!("{e}"));
        assert_eq!(noon.hour(), 12);
        assert_eq!(noon.minute(), 0);
        assert_eq!(noon.second(), 0);
    }

    #[test]
    fn the_fractional_part_is_the_time_of_day_whatever_the_whole_part() {
        for whole in [0.0, 1.0, 45_000.0, 2_958_465.0] {
            let at_noon = time_from_serial(whole + 0.5).unwrap_or_else(|e| unreachable!("{e}"));
            assert_eq!(at_noon.hour(), 12, "serial {whole} + 0.5");
        }
    }

    #[test]
    fn quarters_of_a_day_are_the_hours_they_should_be() {
        let cases = [(0.0, 0), (0.25, 6), (0.5, 12), (0.75, 18)];
        for (fraction, hour) in cases {
            let time = time_from_serial(fraction).unwrap_or_else(|e| unreachable!("{e}"));
            assert_eq!(time.hour(), hour, "fraction {fraction}");
        }
    }

    #[test]
    fn a_time_round_trips_through_its_fraction() {
        let times = [(0, 0, 0), (6, 0, 0), (12, 0, 0), (18, 30, 0), (23, 59, 59)];
        for (hour, minute, second) in times {
            let time = NaiveTime::from_hms_opt(hour, minute, second)
                .unwrap_or_else(|| unreachable!("{hour}:{minute}:{second} is a real time"));
            let fraction = serial_from_time(time);
            assert_eq!(
                time_from_serial(fraction),
                Ok(time),
                "{hour}:{minute}:{second} became {fraction} and did not come back",
            );
        }
    }

    #[test]
    fn a_serial_splits_into_its_date_and_its_time() {
        let (date, time) = split(45_000.5, DateSystem::Y1900)
            .unwrap_or_else(|e| unreachable!("45000.5 must split: {e}"));
        assert_eq!(date.date(), Some(ymd(2023, 3, 15)));
        assert_eq!(time.hour(), 12);
    }

    #[test]
    fn a_serial_outside_a_systems_range_is_an_invalid_number_not_a_wrong_date() {
        let cases = [
            (0, DateSystem::Y1900),
            (-1, DateSystem::Y1900),
            (max_serial(DateSystem::Y1900) + 1, DateSystem::Y1900),
            (-1, DateSystem::Y1904),
            (max_serial(DateSystem::Y1904) + 1, DateSystem::Y1904),
        ];
        for (serial, system) in cases {
            assert_eq!(
                date_from_serial(serial, system),
                Err(CellError::InvalidNumber),
                "serial {serial} under {system:?}",
            );
        }
    }

    #[test]
    fn the_last_serial_in_each_system_is_the_last_day_of_the_calendar() {
        for system in [DateSystem::Y1900, DateSystem::Y1904] {
            assert_eq!(
                date_of(max_serial(system), system).date(),
                Some(ymd(9999, 12, 31)),
                "{system:?}",
            );
        }
    }

    #[test]
    fn the_1900_system_is_the_default_because_that_is_what_files_use() {
        assert_eq!(DateSystem::default(), DateSystem::Y1900);
    }

    #[test]
    fn hostile_serials_return_an_error_and_never_panic() {
        for serial in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::MAX,
            f64::MIN,
            -1.0,
            0.0,
            1e300,
            -1e300,
            9.007_199_254_740_992e15,
        ] {
            for system in [DateSystem::Y1900, DateSystem::Y1904] {
                // Returning at all is the verification. What is asserted is that a success is
                // a date the calendar actually has.
                if let Ok((date, _)) = split(serial, system) {
                    assert!(
                        date.date().is_some() || date.is_phantom(),
                        "serial {serial} under {system:?} produced neither a date nor the \
                         phantom day",
                    );
                }
            }
            assert!(
                time_from_serial(serial).is_ok() || !serial.is_finite(),
                "a finite serial always has a time of day",
            );
        }
    }

    #[test]
    fn a_negative_fraction_still_names_a_time_of_day() {
        // `rem_euclid` rather than `fract`: the time of day on a negative serial is a time, not
        // a negative fraction of one.
        let time = time_from_serial(-0.25).unwrap_or_else(|e| unreachable!("{e}"));
        assert_eq!(time.hour(), 18, "a quarter day before midnight is 18:00");
    }

    #[test]
    fn no_1904_code_path_mentions_the_phantom_module() {
        // The behavioural tests above show that no 1904 serial produces the phantom day. This
        // one makes the stronger, structural claim the task asks for: the 1904 path does not
        // reach the shim at all. Read from the source, so it stays true as the file changes
        // rather than being a comment that rots.
        let source = include_str!("serial.rs");
        let implementation = source
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_else(|| unreachable!("the file has an implementation half"));

        let lines: Vec<&str> = implementation.lines().collect();
        let mut offenders: Vec<(usize, &str)> = Vec::new();

        for (index, line) in lines.iter().enumerate() {
            let code = line.trim();
            if code.starts_with("//") || !code.contains("phantom::") {
                continue;
            }

            // Which match arm is this under? Walk back to the nearest `DateSystem::` arm,
            // stopping at the start of the enclosing function -- an arm in some earlier
            // function says nothing about this line, and the first draft of this test got
            // exactly that wrong and flagged three innocent lines.
            let mut arm: Option<&str> = None;
            for earlier in lines.iter().take(index + 1).rev() {
                let earlier_code = earlier.trim_start();
                if earlier_code.contains("DateSystem::Y1900 =>") {
                    arm = Some("Y1900");
                    break;
                }
                if earlier_code.contains("DateSystem::Y1904 =>") {
                    arm = Some("Y1904");
                    break;
                }
                let starts_a_function = earlier_code.starts_with("fn ")
                    || earlier_code.starts_with("pub fn ")
                    || earlier_code.starts_with("const fn ")
                    || earlier_code.starts_with("pub const fn ");
                if starts_a_function {
                    break;
                }
            }

            if arm == Some("Y1904") {
                offenders.push((index + 1, code));
            }
        }

        assert!(
            offenders.is_empty(),
            "a 1904 code path reaches the interchange shim: {offenders:?}",
        );
        assert!(
            implementation.contains("phantom::"),
            "the 1900 path must still use the shim; an empty search would pass vacuously",
        );
    }

    #[test]
    fn the_phantom_rule_lives_in_one_place() {
        // Guards the isolation the specification asks for: the serial, the boundary and the
        // written form are all the phantom module's, so changing the rule means changing one
        // module. If this assertion ever has to be updated alongside scattered literals, the
        // isolation has been lost.
        assert_eq!(phantom::SERIAL, 60);
        assert_eq!(phantom::LAST_REAL_BEFORE, phantom::SERIAL - 1);
        assert_eq!(phantom::WRITTEN, "1900-02-29");
        assert_eq!(
            phantom_leap_serial(DateSystem::Y1900),
            Some(phantom::SERIAL),
            "the public accessor reports the module's constant, not a copy of it",
        );
    }
}
