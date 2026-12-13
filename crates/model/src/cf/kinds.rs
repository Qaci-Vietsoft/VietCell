//! What a conditional rule tests.
//!
//! Each kind answers one question about a cell, and some of them need to know about more than
//! that cell: a top-ten rule has to see the whole range, and a this-month rule has to know what
//! month it is. All of that arrives in a [`Context`], never from the module's own initiative --
//! **nothing here reads the clock.** Taking today's date as an argument is what makes a
//! date-period rule testable at all, and it is also what keeps the model pure: a rule that read
//! the system clock would make a workbook's appearance depend on when it was opened in a way no
//! test could pin down.
//!
//! One kind cannot be answered here. A formula rule's condition is a formula, and this crate
//! has no evaluator, so [`matches`] returns [`Outcome::NeedsFormula`] with the source and the
//! offset to apply to it. The caller evaluates and decides.

use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    ord::{Collation, search_key},
    serial::{DateSystem, date_from_serial},
    value::Value,
};

/// How a cell's value is compared against one or two operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compare {
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    Equal,
    NotEqual,
    /// Inclusive at both ends, as a spreadsheet user expects of "between".
    Between,
    NotBetween,
}

impl Compare {
    /// Whether this comparison needs a second operand.
    pub const fn needs_two_operands(self) -> bool {
        matches!(self, Self::Between | Self::NotBetween)
    }
}

/// How text is matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextMatch {
    Contains,
    NotContains,
    BeginsWith,
    EndsWith,
    Equals,
}

/// A stretch of the calendar, relative to the day the sheet is looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Period {
    Yesterday,
    Today,
    Tomorrow,
    /// The seven days ending today, today included.
    LastSevenDays,
    LastWeek,
    ThisWeek,
    NextWeek,
    LastMonth,
    ThisMonth,
    NextMonth,
}

/// What a rule tests.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// The cell's value against one or two operands.
    Comparison {
        op: Compare,
        first: Value,
        /// Required by `Between` and `NotBetween`, ignored otherwise.
        second: Option<Value>,
    },
    /// The cell's text against a needle.
    Text { mode: TextMatch, needle: String },
    /// Whether the cell is blank. `blank: false` is the "not blank" rule.
    Blank { blank: bool },
    /// Whether the cell holds an error. `error: false` is the "no error" rule.
    Error { error: bool },
    /// Whether the cell's date falls in a stretch of the calendar.
    DatePeriod(Period),
    /// Whether the cell is among the highest or lowest of its range.
    Rank {
        from_top: bool,
        /// How many, or what percentage when `percent`.
        count: u32,
        percent: bool,
    },
    /// Whether the cell is above or below its range's mean.
    Average { above: bool, inclusive: bool },
    /// Whether the cell's value appears more than once in its range. `duplicate: false` is the
    /// "unique values" rule.
    Duplicate { duplicate: bool },
    /// A formula, which this crate cannot evaluate. Written as it applies to the top-left cell
    /// of the rule's first range; every other cell shifts it.
    Formula { source: String },
}

impl Kind {
    /// What this kind costs beyond its own size, for the storage accounting.
    pub fn estimated_bytes(&self) -> usize {
        match self {
            Self::Text { needle, .. } => needle.len(),
            Self::Formula { source } => source.len(),
            Self::Comparison { first, second, .. } => {
                let text = |value: &Value| value.as_text().map_or(0, str::len);
                text(first) + second.as_ref().map_or(0, text)
            }
            _ => 0,
        }
    }

    /// Whether this kind needs to see the other values in the range.
    ///
    /// Reading a range is the expensive part of evaluating conditional formatting, so a caller
    /// can ask first and gather the values only for the rules that use them.
    pub const fn needs_population(&self) -> bool {
        matches!(
            self,
            Self::Rank { .. } | Self::Average { .. } | Self::Duplicate { .. }
        )
    }
}

/// What a rule's condition is evaluated against.
pub struct Context<'a> {
    pub value: &'a Value,
    /// The address being tested, which is what a formula rule's shift is measured from.
    pub cell: CellAddr,
    /// The rule's first range, the origin a formula rule is written against.
    pub origin: RangeAddr,
    /// Every value in the rule's ranges. Only read by the kinds that
    /// [`need it`](Kind::needs_population); pass an empty slice for the others.
    pub population: &'a [Value],
    /// Today, as a date serial, supplied by the caller. Nothing here reads the clock.
    pub today: f64,
    pub date_system: DateSystem,
    pub collation: &'a dyn Collation,
}

/// Whether a rule's condition holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Matched,
    NotMatched,
    /// A formula rule. The caller evaluates `source` with every relative reference shifted by
    /// `rows` and `columns`, and treats a truthy result as a match.
    NeedsFormula {
        source: String,
        rows: i64,
        columns: i64,
    },
    /// The rule cannot be answered as written -- a `Between` with one operand, a rank of none.
    /// Not a match, and distinct from one, so a caller can report the rule as broken instead of
    /// quietly doing nothing.
    Malformed {
        reason: &'static str,
    },
}

impl Outcome {
    pub fn is_match(&self) -> bool {
        matches!(self, Self::Matched)
    }
}

/// How far a cell sits from the origin a formula rule was written against.
///
/// Can be negative: a rule's range may be extended upwards or to the left after the formula was
/// written, and the cells added then sit before the origin.
pub fn shift(cell: CellAddr, origin: RangeAddr) -> (i64, i64) {
    (
        i64::from(cell.row()) - i64::from(origin.top_row()),
        i64::from(cell.column()) - i64::from(origin.left_column()),
    )
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => Some(*n),
        Value::Logical(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

/// Case-insensitive, accent-sensitive: the default a Vietnamese user expects.
///
/// Case is not meaningful in a spreadsheet comparison, and an accent is: `má` and `ma` are
/// different words, and a rule highlighting one must not highlight the other. A rule that wants
/// accents ignored is a different rule, not this one with a flag.
fn text_key(text: &str) -> String {
    search_key(text, false)
}

fn compare(context: &Context<'_>, op: Compare, first: &Value, second: Option<&Value>) -> Outcome {
    use std::cmp::Ordering;

    if op.needs_two_operands() && second.is_none() {
        return Outcome::Malformed {
            reason: "a between rule needs two operands",
        };
    }
    let order = |operand: &Value| match (context.value, operand) {
        (Value::Text(left), Value::Text(right)) => Some(context.collation.text_order(left, right)),
        _ => match (number(context.value), number(operand)) {
            (Some(left), Some(right)) => left.partial_cmp(&right),
            _ => None,
        },
    };
    let Some(against_first) = order(first) else {
        // A cell whose value cannot be compared with the operand does not match. It is not an
        // error: a text cell in a numeric range is ordinary, and highlighting it would be wrong.
        return Outcome::NotMatched;
    };
    let matched = match op {
        Compare::Greater => against_first == Ordering::Greater,
        Compare::GreaterOrEqual => against_first != Ordering::Less,
        Compare::Less => against_first == Ordering::Less,
        Compare::LessOrEqual => against_first != Ordering::Greater,
        Compare::Equal => against_first == Ordering::Equal,
        Compare::NotEqual => against_first != Ordering::Equal,
        Compare::Between | Compare::NotBetween => {
            let Some(against_second) = second.and_then(order) else {
                return Outcome::NotMatched;
            };
            let inside = against_first != Ordering::Less && against_second != Ordering::Greater;
            if op == Compare::Between {
                inside
            } else {
                !inside
            }
        }
    };
    if matched {
        Outcome::Matched
    } else {
        Outcome::NotMatched
    }
}

fn matches_text(context: &Context<'_>, mode: TextMatch, needle: &str) -> Outcome {
    // Asked before the cell is looked at: a rule with nothing to look for is broken whatever
    // the cell holds, and reporting that only for text cells would hide it on most sheets.
    let needle = text_key(needle);
    if needle.is_empty() {
        return Outcome::Malformed {
            reason: "a text rule needs text to look for",
        };
    }
    let haystack = match context.value {
        Value::Text(text) => text_key(text),
        Value::Blank => String::new(),
        // A number's text form is what the user sees, but formatting it needs the format code,
        // which this module does not have. Only text cells are tested.
        _ => return Outcome::NotMatched,
    };
    let found = match mode {
        TextMatch::Contains | TextMatch::NotContains => haystack.contains(&needle),
        TextMatch::BeginsWith => haystack.starts_with(&needle),
        TextMatch::EndsWith => haystack.ends_with(&needle),
        TextMatch::Equals => haystack == needle,
    };
    let matched = if mode == TextMatch::NotContains {
        !found
    } else {
        found
    };
    if matched {
        Outcome::Matched
    } else {
        Outcome::NotMatched
    }
}

fn matches_period(context: &Context<'_>, period: Period) -> Outcome {
    use chrono::Datelike;

    let Some(serial) = number(context.value) else {
        return Outcome::NotMatched;
    };
    let as_date = |serial: f64| {
        date_from_serial(serial.floor() as i64, context.date_system)
            .ok()
            .and_then(|date| date.date())
    };
    let (Some(cell_date), Some(today)) = (as_date(serial), as_date(context.today)) else {
        return Outcome::NotMatched;
    };
    let days = (cell_date - today).num_days();
    // A week runs Monday to Sunday, which is the Vietnamese and ISO week.
    let week_offset = |date: chrono::NaiveDate| {
        date - chrono::Duration::days(i64::from(date.weekday().num_days_from_monday()))
    };
    let same_month =
        |a: chrono::NaiveDate, b: chrono::NaiveDate| a.year() == b.year() && a.month() == b.month();
    let months_from = |count: i64| {
        let month0 = i64::from(today.year()) * 12 + i64::from(today.month0()) + count;
        (month0.div_euclid(12), month0.rem_euclid(12) + 1)
    };
    let in_month = |count: i64| {
        let (year, month) = months_from(count);
        i64::from(cell_date.year()) == year && i64::from(cell_date.month()) == month
    };

    let matched = match period {
        Period::Yesterday => days == -1,
        Period::Today => days == 0,
        Period::Tomorrow => days == 1,
        Period::LastSevenDays => (-6..=0).contains(&days),
        Period::ThisWeek => week_offset(cell_date) == week_offset(today),
        Period::LastWeek => {
            week_offset(cell_date) == week_offset(today) - chrono::Duration::days(7)
        }
        Period::NextWeek => {
            week_offset(cell_date) == week_offset(today) + chrono::Duration::days(7)
        }
        Period::ThisMonth => same_month(cell_date, today),
        Period::LastMonth => in_month(-1),
        Period::NextMonth => in_month(1),
    };
    if matched {
        Outcome::Matched
    } else {
        Outcome::NotMatched
    }
}

fn numbers(population: &[Value]) -> Vec<f64> {
    population.iter().filter_map(number).collect()
}

fn matches_rank(context: &Context<'_>, from_top: bool, count: u32, percent: bool) -> Outcome {
    if count == 0 {
        return Outcome::Malformed {
            reason: "a top or bottom rule needs a count above zero",
        };
    }
    if percent && count > 100 {
        return Outcome::Malformed {
            reason: "a percentage rule needs a percentage of 100 or less",
        };
    }
    let Some(value) = number(context.value) else {
        return Outcome::NotMatched;
    };
    let mut values = numbers(context.population);
    if values.is_empty() {
        return Outcome::NotMatched;
    }
    values.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    if !from_top {
        values.reverse();
    }
    let wanted = if percent {
        // At least one: a percentage of a small range must not select nothing, which would
        // make the rule look broken.
        ((values.len() as f64) * f64::from(count) / 100.0)
            .floor()
            .max(1.0) as usize
    } else {
        count as usize
    }
    .min(values.len());
    // Ties are included: with three cells holding 10 and a top-one rule, all three are in the
    // top one. Excluding two of them would be arbitrary about which.
    let Some(threshold) = values.get(wanted.saturating_sub(1)).copied() else {
        return Outcome::NotMatched;
    };
    let matched = if from_top {
        value >= threshold
    } else {
        value <= threshold
    };
    if matched {
        Outcome::Matched
    } else {
        Outcome::NotMatched
    }
}

fn matches_average(context: &Context<'_>, above: bool, inclusive: bool) -> Outcome {
    let Some(value) = number(context.value) else {
        return Outcome::NotMatched;
    };
    let values = numbers(context.population);
    if values.is_empty() {
        return Outcome::NotMatched;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let matched = match (above, inclusive) {
        (true, false) => value > mean,
        (true, true) => value >= mean,
        (false, false) => value < mean,
        (false, true) => value <= mean,
    };
    if matched {
        Outcome::Matched
    } else {
        Outcome::NotMatched
    }
}

fn matches_duplicate(context: &Context<'_>, duplicate: bool) -> Outcome {
    if matches!(context.value, Value::Blank) {
        // Blank cells are not duplicates of each other. A range with ten empty cells is not a
        // range with ten repeated values.
        return Outcome::NotMatched;
    }
    let mut seen = 0usize;
    for other in context.population {
        let same = match (context.value, other) {
            (Value::Text(left), Value::Text(right)) => context.collation.text_equal(left, right),
            _ => match (number(context.value), number(other)) {
                (Some(left), Some(right)) => left == right,
                _ => context.value == other,
            },
        };
        if same {
            seen += 1;
        }
    }
    let repeated = seen > 1;
    if repeated == duplicate {
        Outcome::Matched
    } else {
        Outcome::NotMatched
    }
}

/// Whether a rule's condition holds for one cell.
pub fn matches(kind: &Kind, context: &Context<'_>) -> Outcome {
    match kind {
        Kind::Comparison { op, first, second } => compare(context, *op, first, second.as_ref()),
        Kind::Text { mode, needle } => matches_text(context, *mode, needle),
        Kind::Blank { blank } => {
            if matches!(context.value, Value::Blank) == *blank {
                Outcome::Matched
            } else {
                Outcome::NotMatched
            }
        }
        Kind::Error { error } => {
            if matches!(context.value, Value::Error(_)) == *error {
                Outcome::Matched
            } else {
                Outcome::NotMatched
            }
        }
        Kind::DatePeriod(period) => matches_period(context, *period),
        Kind::Rank {
            from_top,
            count,
            percent,
        } => matches_rank(context, *from_top, *count, *percent),
        Kind::Average { above, inclusive } => matches_average(context, *above, *inclusive),
        Kind::Duplicate { duplicate } => matches_duplicate(context, *duplicate),
        Kind::Formula { source } => {
            let (rows, columns) = shift(context.cell, context.origin);
            Outcome::NeedsFormula {
                source: source.clone(),
                rows,
                columns,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vietcell_core::{
        ord::VietnameseCollation,
        serial::{DateSystem, serial_from_date},
    };

    fn serial(year: i32, month: u32, day: u32) -> f64 {
        let date = chrono::NaiveDate::from_ymd_opt(year, month, day).expect("a real date");
        serial_from_date(date, DateSystem::Y1900).expect("a date in range") as f64
    }

    struct Fixture {
        value: Value,
        population: Vec<Value>,
        today: f64,
        cell: CellAddr,
        origin: RangeAddr,
    }

    impl Default for Fixture {
        fn default() -> Self {
            Self {
                value: Value::Blank,
                population: Vec::new(),
                today: serial(2026, 3, 15),
                cell: CellAddr::new(1, 1).expect("a cell"),
                origin: "A1:A10".parse().expect("a range"),
            }
        }
    }

    impl Fixture {
        fn context(&self) -> Context<'_> {
            Context {
                value: &self.value,
                cell: self.cell,
                origin: self.origin,
                population: &self.population,
                today: self.today,
                date_system: DateSystem::Y1900,
                collation: &VietnameseCollation,
            }
        }

        fn matches(&self, kind: &Kind) -> Outcome {
            matches(kind, &self.context())
        }
    }

    /// The requirement's scenario: text containment is case-insensitive and
    /// diacritic-sensitive by default. Both halves matter -- `má` and `ma` are different words.
    #[test]
    fn text_containment_ignores_case_and_respects_accents() {
        let fixture = Fixture {
            value: Value::text("Hà Nội"),
            ..Fixture::default()
        };
        let contains = |needle: &str| Kind::Text {
            mode: TextMatch::Contains,
            needle: needle.to_string(),
        };

        assert!(
            fixture.matches(&contains("hà nội")).is_match(),
            "case must not matter",
        );
        assert!(fixture.matches(&contains("HÀ NỘI")).is_match());
        assert!(
            !fixture.matches(&contains("ha noi")).is_match(),
            "accents must matter: an unaccented needle is different text",
        );
    }

    /// The other scenario: a this-month rule's matches change when the date moves. The date is
    /// an argument, so this is testable without touching the system clock.
    #[test]
    fn a_this_month_rule_matches_differently_when_the_day_moves() {
        let kind = Kind::DatePeriod(Period::ThisMonth);
        let in_march = Fixture {
            value: Value::Number(serial(2026, 3, 2)),
            today: serial(2026, 3, 15),
            ..Fixture::default()
        };
        assert!(in_march.matches(&kind).is_match());

        let same_cell_in_april = Fixture {
            today: serial(2026, 4, 1),
            ..in_march
        };
        assert!(
            !same_cell_in_april.matches(&kind).is_match(),
            "the same cell must stop matching once the month has passed",
        );
    }

    /// A month boundary is a month boundary, not thirty days: the last month of a year is
    /// December of the year before.
    #[test]
    fn last_and_next_month_cross_the_turn_of_the_year() {
        let january = serial(2026, 1, 10);
        let december = Fixture {
            value: Value::Number(serial(2025, 12, 20)),
            today: january,
            ..Fixture::default()
        };
        assert!(
            december
                .matches(&Kind::DatePeriod(Period::LastMonth))
                .is_match(),
            "December is the month before January",
        );
        assert!(
            !december
                .matches(&Kind::DatePeriod(Period::ThisMonth))
                .is_match(),
        );

        let next = Fixture {
            value: Value::Number(serial(2026, 1, 5)),
            today: serial(2025, 12, 20),
            ..Fixture::default()
        };
        assert!(
            next.matches(&Kind::DatePeriod(Period::NextMonth))
                .is_match()
        );
    }

    #[test]
    fn the_day_periods_are_counted_from_the_day_supplied() {
        let today = serial(2026, 3, 15);
        let for_day = |day: u32| Fixture {
            value: Value::Number(serial(2026, 3, day)),
            today,
            ..Fixture::default()
        };
        assert!(
            for_day(15)
                .matches(&Kind::DatePeriod(Period::Today))
                .is_match()
        );
        assert!(
            for_day(14)
                .matches(&Kind::DatePeriod(Period::Yesterday))
                .is_match()
        );
        assert!(
            for_day(16)
                .matches(&Kind::DatePeriod(Period::Tomorrow))
                .is_match()
        );
        // The seven days ending today, today included: the 9th is the seventh.
        assert!(
            for_day(9)
                .matches(&Kind::DatePeriod(Period::LastSevenDays))
                .is_match()
        );
        assert!(
            !for_day(8)
                .matches(&Kind::DatePeriod(Period::LastSevenDays))
                .is_match()
        );
        assert!(
            !for_day(16)
                .matches(&Kind::DatePeriod(Period::LastSevenDays))
                .is_match(),
            "tomorrow is not one of the last seven days",
        );
    }

    /// A formula rule comes back with the shift to apply, because this crate has no evaluator.
    /// The shift is what makes one written formula work for a whole range.
    #[test]
    fn a_formula_rule_reports_the_shift_from_the_origin_it_was_written_against() {
        let fixture = Fixture {
            cell: CellAddr::new(4, 3).expect("a cell"),
            origin: "B2:D10".parse().expect("a range"),
            ..Fixture::default()
        };
        let outcome = fixture.matches(&Kind::Formula {
            source: "=A1>0".to_string(),
        });
        assert_eq!(
            outcome,
            Outcome::NeedsFormula {
                source: "=A1>0".to_string(),
                rows: 2,
                columns: 1,
            },
        );
        assert!(!outcome.is_match(), "an unevaluated formula is not a match");
    }

    /// A range extended upwards puts cells before the origin, and the shift must be able to
    /// say so rather than saturating at zero.
    #[test]
    fn a_cell_before_the_origin_shifts_backwards() {
        let origin: RangeAddr = "C3:E9".parse().expect("a range");
        let cell = CellAddr::new(1, 1).expect("a cell");
        assert_eq!(shift(cell, origin), (-2, -2));
    }

    #[test]
    fn a_between_rule_is_inclusive_at_both_ends() {
        let between = Kind::Comparison {
            op: Compare::Between,
            first: Value::Number(10.0),
            second: Some(Value::Number(20.0)),
        };
        for (value, expected) in [
            (9.0, false),
            (10.0, true),
            (15.0, true),
            (20.0, true),
            (21.0, false),
        ] {
            let fixture = Fixture {
                value: Value::Number(value),
                ..Fixture::default()
            };
            assert_eq!(
                fixture.matches(&between).is_match(),
                expected,
                "{value} between 10 and 20",
            );
        }
    }

    /// A rule that cannot be answered says so, rather than quietly never matching: a user
    /// looking at a rule that does nothing needs to know it is broken.
    #[test]
    fn a_rule_that_cannot_be_answered_reports_itself_as_malformed() {
        let fixture = Fixture {
            value: Value::Number(5.0),
            ..Fixture::default()
        };
        let one_operand = Kind::Comparison {
            op: Compare::Between,
            first: Value::Number(1.0),
            second: None,
        };
        assert!(matches!(
            fixture.matches(&one_operand),
            Outcome::Malformed { .. }
        ));

        let no_count = Kind::Rank {
            from_top: true,
            count: 0,
            percent: false,
        };
        assert!(matches!(
            fixture.matches(&no_count),
            Outcome::Malformed { .. }
        ));

        let empty_needle = Kind::Text {
            mode: TextMatch::Contains,
            needle: String::new(),
        };
        assert!(matches!(
            fixture.matches(&empty_needle),
            Outcome::Malformed { .. }
        ));
    }

    #[test]
    fn a_top_rule_selects_the_highest_and_a_bottom_rule_the_lowest() {
        let population: Vec<Value> = [1.0, 5.0, 9.0, 3.0, 7.0]
            .into_iter()
            .map(Value::Number)
            .collect();
        let top_two = Kind::Rank {
            from_top: true,
            count: 2,
            percent: false,
        };
        let bottom_two = Kind::Rank {
            from_top: false,
            count: 2,
            percent: false,
        };
        for (value, in_top, in_bottom) in [
            (9.0, true, false),
            (7.0, true, false),
            (5.0, false, false),
            (1.0, false, true),
        ] {
            let fixture = Fixture {
                value: Value::Number(value),
                population: population.clone(),
                ..Fixture::default()
            };
            assert_eq!(
                fixture.matches(&top_two).is_match(),
                in_top,
                "{value} in top two"
            );
            assert_eq!(
                fixture.matches(&bottom_two).is_match(),
                in_bottom,
                "{value} in bottom two",
            );
        }
    }

    /// Tied values are all in the band. Picking two of three equal cells would be arbitrary
    /// about which, and the user would see a highlight move for no reason.
    #[test]
    fn tied_values_are_all_inside_the_band() {
        let population: Vec<Value> = [10.0, 10.0, 10.0, 1.0]
            .into_iter()
            .map(Value::Number)
            .collect();
        let top_one = Kind::Rank {
            from_top: true,
            count: 1,
            percent: false,
        };
        let fixture = Fixture {
            value: Value::Number(10.0),
            population,
            ..Fixture::default()
        };
        assert!(fixture.matches(&top_one).is_match());
    }

    /// A percentage of a short range must still select something, or the rule looks broken.
    #[test]
    fn a_percentage_rule_selects_at_least_one_cell() {
        let population: Vec<Value> = [1.0, 2.0, 3.0].into_iter().map(Value::Number).collect();
        let top_ten_percent = Kind::Rank {
            from_top: true,
            count: 10,
            percent: true,
        };
        let highest = Fixture {
            value: Value::Number(3.0),
            population: population.clone(),
            ..Fixture::default()
        };
        assert!(highest.matches(&top_ten_percent).is_match());
        let lowest = Fixture {
            value: Value::Number(1.0),
            population,
            ..Fixture::default()
        };
        assert!(!lowest.matches(&top_ten_percent).is_match());
    }

    #[test]
    fn above_average_excludes_the_mean_unless_it_is_asked_to_include_it() {
        let population: Vec<Value> = [1.0, 2.0, 3.0].into_iter().map(Value::Number).collect();
        let at_the_mean = Fixture {
            value: Value::Number(2.0),
            population,
            ..Fixture::default()
        };
        assert!(
            !at_the_mean
                .matches(&Kind::Average {
                    above: true,
                    inclusive: false
                })
                .is_match(),
        );
        assert!(
            at_the_mean
                .matches(&Kind::Average {
                    above: true,
                    inclusive: true
                })
                .is_match(),
        );
    }

    /// Duplicates by Vietnamese equality, and blanks are not duplicates of each other.
    #[test]
    fn duplicates_follow_the_collation_and_blanks_are_not_duplicates() {
        let population = vec![
            Value::text("Hà Nội"),
            Value::text("hà nội"),
            Value::text("Huế"),
            Value::Blank,
            Value::Blank,
        ];
        let duplicate = Kind::Duplicate { duplicate: true };
        let unique = Kind::Duplicate { duplicate: false };

        let repeated = Fixture {
            value: Value::text("Hà Nội"),
            population: population.clone(),
            ..Fixture::default()
        };
        assert!(
            repeated.matches(&duplicate).is_match(),
            "the same name in another case is the same name",
        );

        let alone = Fixture {
            value: Value::text("Huế"),
            population: population.clone(),
            ..Fixture::default()
        };
        assert!(alone.matches(&unique).is_match());
        assert!(!alone.matches(&duplicate).is_match());

        let blank = Fixture {
            value: Value::Blank,
            population,
            ..Fixture::default()
        };
        assert!(
            !blank.matches(&duplicate).is_match(),
            "two empty cells are not a repeated value",
        );
    }

    #[test]
    fn blankness_and_errors_are_each_tested_both_ways() {
        let blank = Fixture::default();
        assert!(blank.matches(&Kind::Blank { blank: true }).is_match());
        assert!(!blank.matches(&Kind::Blank { blank: false }).is_match());

        let error = Fixture {
            value: Value::Error(vietcell_core::value::CellError::DivisionByZero),
            ..Fixture::default()
        };
        assert!(error.matches(&Kind::Error { error: true }).is_match());
        assert!(!error.matches(&Kind::Error { error: false }).is_match());
        assert!(
            !error.matches(&Kind::Blank { blank: true }).is_match(),
            "an error is not a blank",
        );
    }

    /// Only the kinds that read the range say they need it, so a caller does not gather a
    /// million values for a rule that looks at one cell.
    #[test]
    fn only_the_kinds_that_read_the_range_ask_for_it() {
        assert!(
            Kind::Rank {
                from_top: true,
                count: 1,
                percent: false
            }
            .needs_population()
        );
        assert!(
            Kind::Average {
                above: true,
                inclusive: false
            }
            .needs_population()
        );
        assert!(Kind::Duplicate { duplicate: true }.needs_population());
        assert!(!Kind::Blank { blank: true }.needs_population());
        assert!(
            !Kind::Text {
                mode: TextMatch::Contains,
                needle: "x".into()
            }
            .needs_population()
        );
    }
}
