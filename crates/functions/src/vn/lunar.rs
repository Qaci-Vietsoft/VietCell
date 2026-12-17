//! The Vietnamese lunar calendar, computed astronomically.
//!
//! This is Hồ Ngọc Đức's published algorithm ("Âm lịch Việt Nam", Đại học Leipzig, the
//! reference conversion Vietnamese software uses), which places each new moon and each solar
//! term by the Jean Meeus series and reckons both in **UTC+7**, the timezone Vietnamese lunar
//! dates are counted in. The timezone is a constant here, never the machine's: the same date
//! gives the same lunar date everywhere. That is also why Vietnam's Tết in 1985 falls a month
//! before China's (reckoned in UTC+8) -- one of the reference cases below.
//!
//! Days are Julian day numbers throughout, so this module needs no calendar library: the caller
//! converts its own date representation at the edge.
//!
//! Valid range: Gregorian years [`FIRST_YEAR`] through [`LAST_YEAR`]. The series is accurate
//! well beyond that, but that is the range the reference data checks; outside it the functions
//! refuse rather than extrapolate.

use std::f64::consts::PI;

/// The timezone Vietnamese lunar dates are reckoned in, hours east of UTC.
pub const TIMEZONE: f64 = 7.0;
/// The first Gregorian year converted.
pub const FIRST_YEAR: i64 = 1900;
/// The last Gregorian year converted.
pub const LAST_YEAR: i64 = 2199;

/// A date in the Vietnamese lunar calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LunarDate {
    pub day: i64,
    pub month: i64,
    pub year: i64,
    /// Whether the month is the leap (nhuận) month that follows the ordinary month of the same
    /// number.
    pub leap: bool,
}

/// Why a conversion was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LunarError {
    /// The date is outside [`FIRST_YEAR`]..=[`LAST_YEAR`].
    OutOfRange,
    /// The lunar date does not exist: no such day, or a leap month in a year without one.
    NoSuchDate,
}

impl std::fmt::Display for LunarError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OutOfRange => write!(
                f,
                "lunar conversion covers the years {FIRST_YEAR} to {LAST_YEAR}"
            ),
            Self::NoSuchDate => f.write_str("that lunar date does not exist"),
        }
    }
}

impl std::error::Error for LunarError {}

/// The Julian day number of a Gregorian date.
pub fn jdn_from_date(day: i64, month: i64, year: i64) -> i64 {
    let a = (14 - month).div_euclid(12);
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;
    day + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        - 32045
}

/// The Gregorian date `(day, month, year)` of a Julian day number.
pub fn date_from_jdn(jdn: i64) -> (i64, i64, i64) {
    let a = jdn + 32044;
    let b = (4 * a + 3).div_euclid(146_097);
    let c = a - (146_097 * b).div_euclid(4);
    let d = (4 * c + 3).div_euclid(1461);
    let e = c - (1461 * d).div_euclid(4);
    let m = (5 * e + 2).div_euclid(153);
    let day = e - (153 * m + 2).div_euclid(5) + 1;
    let month = m + 3 - 12 * m.div_euclid(10);
    let year = 100 * b + d - 4800 + m.div_euclid(10);
    (day, month, year)
}

/// The moment of the `k`-th new moon after 1900-01-01, as a Julian date (Meeus).
fn new_moon(k: i64) -> f64 {
    let k = k as f64;
    let t = k / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;
    let mut jd1 = 2_415_020.759_33 + 29.530_588_68 * k + 0.000_117_8 * t2 - 0.000_000_155 * t3;
    jd1 += 0.000_33 * ((166.56 + 132.87 * t - 0.009_173 * t2) * dr).sin();
    let m = 359.2242 + 29.105_356_08 * k - 0.000_033_3 * t2 - 0.000_003_47 * t3;
    let mpr = 306.0253 + 385.816_918_06 * k + 0.010_730_6 * t2 + 0.000_012_36 * t3;
    let f = 21.2964 + 390.670_506_46 * k - 0.001_652_8 * t2 - 0.000_002_39 * t3;
    let mut c1 = (0.1734 - 0.000_393 * t) * (m * dr).sin() + 0.0021 * (2.0 * dr * m).sin();
    c1 = c1 - 0.4068 * (mpr * dr).sin() + 0.0161 * (dr * 2.0 * mpr).sin();
    c1 -= 0.0004 * (dr * 3.0 * mpr).sin();
    c1 = c1 + 0.0104 * (dr * 2.0 * f).sin() - 0.0051 * (dr * (m + mpr)).sin();
    c1 = c1 - 0.0074 * (dr * (m - mpr)).sin() + 0.0004 * (dr * (2.0 * f + m)).sin();
    c1 = c1 - 0.0004 * (dr * (2.0 * f - m)).sin() - 0.0006 * (dr * (2.0 * f + mpr)).sin();
    c1 = c1 + 0.0010 * (dr * (2.0 * f - mpr)).sin() + 0.0005 * (dr * (2.0 * mpr + m)).sin();
    let deltat = if t < -11.0 {
        0.001 + 0.000_839 * t + 0.000_226_1 * t2 - 0.000_008_45 * t3 - 0.000_000_081 * t * t3
    } else {
        -0.000_278 + 0.000_265 * t + 0.000_262 * t2
    };
    jd1 + c1 - deltat
}

/// The day (Julian day number, local to [`TIMEZONE`]) the `k`-th new moon falls on.
fn new_moon_day(k: i64) -> i64 {
    (new_moon(k) + 0.5 + TIMEZONE / 24.0).floor() as i64
}

/// The sun's ecliptic longitude at Julian date `jdn`, in radians, normalised to [0, 2π).
fn sun_longitude(jdn: f64) -> f64 {
    let t = (jdn - 2_451_545.0) / 36_525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.529_10 + 35_999.050_30 * t - 0.000_155_9 * t2 - 0.000_000_48 * t * t2;
    let l0 = 280.466_45 + 36_000.769_83 * t + 0.000_303_2 * t2;
    let mut dl = (1.914_600 - 0.004_817 * t - 0.000_014 * t2) * (dr * m).sin();
    dl += (0.019_993 - 0.000_101 * t) * (dr * 2.0 * m).sin() + 0.000_290 * (dr * 3.0 * m).sin();
    let l = (l0 + dl) * dr;
    l - PI * 2.0 * (l / (PI * 2.0)).floor()
}

/// Which of the twelve 30° sectors the sun is in at the start of local day `day`.
fn sun_sector(day: i64) -> i64 {
    (sun_longitude(day as f64 - 0.5 - TIMEZONE / 24.0) / PI * 6.0).floor() as i64
}

/// The first day of the lunar month containing the winter solstice (month 11) of year `year`.
fn month_11(year: i64) -> i64 {
    let off = jdn_from_date(31, 12, year) - 2_415_021;
    let k = (off as f64 / 29.530_588_853).floor() as i64;
    let nm = new_moon_day(k);
    if sun_sector(nm) >= 9 {
        new_moon_day(k - 1)
    } else {
        nm
    }
}

/// How many months after month 11 (starting at `a11`) the leap month comes.
fn leap_month_offset(a11: i64) -> i64 {
    let k = ((a11 as f64 - 2_415_021.076_998_695) / 29.530_588_853 + 0.5).floor() as i64;
    let mut i = 1;
    let mut arc = sun_sector(new_moon_day(k + i));
    loop {
        let last = arc;
        i += 1;
        arc = sun_sector(new_moon_day(k + i));
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

fn in_range(year: i64) -> Result<(), LunarError> {
    if (FIRST_YEAR..=LAST_YEAR).contains(&year) {
        Ok(())
    } else {
        Err(LunarError::OutOfRange)
    }
}

/// The lunar date of a Gregorian date.
///
/// # Errors
/// [`LunarError::OutOfRange`] outside the documented years.
pub fn solar_to_lunar(day: i64, month: i64, year: i64) -> Result<LunarDate, LunarError> {
    in_range(year)?;
    let day_number = jdn_from_date(day, month, year);
    let k = ((day_number as f64 - 2_415_021.076_998_695) / 29.530_588_853).floor() as i64;
    let mut month_start = new_moon_day(k + 1);
    if month_start > day_number {
        month_start = new_moon_day(k);
    }
    let mut a11 = month_11(year);
    let mut b11 = a11;
    let mut lunar_year;
    if a11 >= month_start {
        lunar_year = year;
        a11 = month_11(year - 1);
    } else {
        lunar_year = year + 1;
        b11 = month_11(year + 1);
    }
    let lunar_day = day_number - month_start + 1;
    let diff = (month_start - a11).div_euclid(29);
    let mut leap = false;
    let mut lunar_month = diff + 11;
    if b11 - a11 > 365 {
        let leap_diff = leap_month_offset(a11);
        if diff >= leap_diff {
            lunar_month = diff + 10;
            if diff == leap_diff {
                leap = true;
            }
        }
    }
    if lunar_month > 12 {
        lunar_month -= 12;
    }
    if lunar_month >= 11 && diff < 4 {
        lunar_year -= 1;
    }
    Ok(LunarDate {
        day: lunar_day,
        month: lunar_month,
        year: lunar_year,
        leap,
    })
}

/// The Gregorian date `(day, month, year)` of a lunar date.
///
/// # Errors
/// [`LunarError::OutOfRange`] outside the documented years; [`LunarError::NoSuchDate`] for a
/// day or month that does not exist, including a leap month in a year that has none.
pub fn lunar_to_solar(date: LunarDate) -> Result<(i64, i64, i64), LunarError> {
    in_range(date.year)?;
    if !(1..=12).contains(&date.month) || !(1..=30).contains(&date.day) {
        return Err(LunarError::NoSuchDate);
    }
    let (a11, b11) = if date.month < 11 {
        (month_11(date.year - 1), month_11(date.year))
    } else {
        (month_11(date.year), month_11(date.year + 1))
    };
    let k = (0.5 + (a11 as f64 - 2_415_021.076_998_695) / 29.530_588_853).floor() as i64;
    let mut off = date.month - 11;
    if off < 0 {
        off += 12;
    }
    if b11 - a11 > 365 {
        let leap_off = leap_month_offset(a11);
        let mut leap_month = leap_off - 2;
        if leap_month < 0 {
            leap_month += 12;
        }
        if date.leap && date.month != leap_month {
            return Err(LunarError::NoSuchDate);
        }
        if date.leap || off >= leap_off {
            off += 1;
        }
    } else if date.leap {
        return Err(LunarError::NoSuchDate);
    }
    let month_start = new_moon_day(k + off);
    // A month has 29 or 30 days: day 30 of a 29-day month does not exist.
    let next_start = new_moon_day(k + off + 1);
    if month_start + date.day > next_start {
        return Err(LunarError::NoSuchDate);
    }
    let (d, m, y) = date_from_jdn(month_start + date.day - 1);
    in_range(y)?;
    Ok((d, m, y))
}

/// The lunar date written the way a Vietnamese calendar writes it: `d/m/yyyy`, with the month
/// marked "nhuận" when it is the leap month.
pub fn written(date: LunarDate) -> String {
    if date.leap {
        format!("{}/{} nhuận/{}", date.day, date.month, date.year)
    } else {
        format!("{}/{}/{}", date.day, date.month, date.year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lunar(d: i64, m: i64, y: i64) -> LunarDate {
        solar_to_lunar(d, m, y).expect("in range")
    }

    /// Tết (lunar 1/1) by year, as published in Hồ Ngọc Đức's Vietnamese lunar calendar and in
    /// the Vietnamese government's official holiday notices. 1985 is the year Vietnam's Tết
    /// fell a month before China's, because of the UTC+7 reckoning.
    const TET: &[(i64, i64, i64)] = &[
        (31, 1, 1900),
        (5, 2, 1943),
        (21, 1, 1985),
        (5, 2, 2000),
        (26, 1, 2009),
        (31, 1, 2014),
        (16, 2, 2018),
        (5, 2, 2019),
        (25, 1, 2020),
        (12, 2, 2021),
        (1, 2, 2022),
        (22, 1, 2023),
        (10, 2, 2024),
        (29, 1, 2025),
        (17, 2, 2026),
    ];

    #[test]
    fn tet_falls_on_the_published_dates() {
        for &(d, m, y) in TET {
            let l = lunar(d, m, y);
            assert_eq!(
                (l.day, l.month, l.year, l.leap),
                (1, 1, y, false),
                "{d}/{m}/{y}"
            );
            let before = lunar_to_solar(LunarDate {
                day: 1,
                month: 1,
                year: y,
                leap: false,
            });
            assert_eq!(before, Ok((d, m, y)), "round trip of Tết {y}");
        }
    }

    /// Leap months as published: 2020 had a leap 4th month starting 23/5/2020, 2023 a leap
    /// 2nd month starting 22/3/2023, 2025 a leap 6th month starting 25/7/2025.
    #[test]
    fn leap_months_are_marked_and_distinct_from_the_ordinary_month() {
        for &((d, m, y), month) in &[((23, 5, 2020), 4), ((22, 3, 2023), 2), ((25, 7, 2025), 6)] {
            let l = lunar(d, m, y);
            assert_eq!((l.day, l.month, l.leap), (1, month, true), "{d}/{m}/{y}");
            let ordinary = lunar_to_solar(LunarDate {
                day: 1,
                month,
                year: y,
                leap: false,
            })
            .expect("ordinary month exists");
            assert_ne!(
                ordinary,
                (d, m, y),
                "the leap month is not the ordinary one"
            );
            assert_eq!(
                lunar_to_solar(LunarDate {
                    day: 1,
                    month,
                    year: y,
                    leap: true
                }),
                Ok((d, m, y))
            );
        }
        assert_eq!(
            lunar_to_solar(LunarDate {
                day: 1,
                month: 3,
                year: 2024,
                leap: true
            }),
            Err(LunarError::NoSuchDate),
            "2024 has no leap month"
        );
    }

    #[test]
    fn every_day_round_trips_across_several_decades() {
        let start = jdn_from_date(1, 1, 1960);
        let end = jdn_from_date(31, 12, 2040);
        for jdn in start..=end {
            let (d, m, y) = date_from_jdn(jdn);
            let l = lunar(d, m, y);
            assert_eq!(lunar_to_solar(l), Ok((d, m, y)), "{d}/{m}/{y} -> {l:?}");
        }
    }

    #[test]
    fn out_of_range_dates_are_refused() {
        assert_eq!(solar_to_lunar(31, 12, 1899), Err(LunarError::OutOfRange));
        assert_eq!(solar_to_lunar(1, 1, 2200), Err(LunarError::OutOfRange));
        assert_eq!(
            lunar_to_solar(LunarDate {
                day: 31,
                month: 1,
                year: 2024,
                leap: false
            }),
            Err(LunarError::NoSuchDate)
        );
    }

    #[test]
    fn written_form_marks_the_leap_month() {
        assert_eq!(written(lunar(10, 2, 2024)), "1/1/2024");
        assert_eq!(written(lunar(23, 5, 2020)), "1/4 nhuận/2020");
    }
}
