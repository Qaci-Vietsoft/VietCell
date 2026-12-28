//! `edit.fill`: extend a seed across a block.
//!
//! Dragging the fill handle is the most-used gesture in a spreadsheet, and it does four
//! different things depending on what it finds. Getting which one wrong is not a small error:
//! the user looks at the first filled cell, sees a plausible number, and trusts the rest.
//!
//! **What the seeds are.** The cells at the leading edge of the block that have something in
//! them. Everything after the first blank is the destination. A block whose leading cell is
//! empty has nothing to fill from, and that is reported rather than treated as filling blanks
//! over the rest.
//!
//! **What they mean.** Two numbers a constant distance apart are a series, and 2 and 4 continue
//! 6, 8, 10 -- not 2, 4, 2, 4. Two dates a whole month apart continue by month, which is a
//! different thing from continuing by thirty days: the first of February after the first of
//! January is not thirty-one days later every year. Text that sits in a list walks the list and
//! wraps round its end. Anything else repeats, because inventing a pattern where there is none
//! is how a fill produces numbers nobody asked for.
//!
//! **One number is not a series.** A single 5 filled down gives five after five, not 6, 7, 8.
//! Two seeds are what state an intention; one states a value. A single *list entry* is
//! different, because the list itself is the pattern and the entry says where in it to start.
//!
//! **Formulas move.** A filled formula has its relative references shifted by how far it
//! travelled, exactly as copying it would, so `=A1*2` filled down becomes `=A2*2`.
//!
//! Everything lands in one batch, so one fill is one undo step however many cells it wrote.

use super::*;
use chrono::{Datelike, NaiveDate};
use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    ord::search_key,
    serial::{DateSystem, date_from_serial, serial_from_date},
    value::Value,
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent},
};

/// The most cells one fill may write, so a mistaken whole-sheet selection is refused before it
/// rewrites a million cells rather than part-way through.
const MAX_FILLED_CELLS: u64 = 200_000;

/// The sequences a Vietnamese sheet walks through.
///
/// These are built in, not configured: the per-user list store is task 6.x of this change and
/// does not exist yet, so a list a user invents cannot be saved. The ones here are the ones a
/// Vietnamese sheet actually wants -- weekdays, months, quarters -- and the walking and
/// wrapping behaviour is the same behaviour a configured list will use.
const WEEKDAYS: &[&str] = &[
    "Thứ Hai",
    "Thứ Ba",
    "Thứ Tư",
    "Thứ Năm",
    "Thứ Sáu",
    "Thứ Bảy",
    "Chủ Nhật",
];
const WEEKDAYS_SHORT: &[&str] = &["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
const MONTHS: &[&str] = &[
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
const MONTHS_NUMBERED: &[&str] = &[
    "Tháng 1",
    "Tháng 2",
    "Tháng 3",
    "Tháng 4",
    "Tháng 5",
    "Tháng 6",
    "Tháng 7",
    "Tháng 8",
    "Tháng 9",
    "Tháng 10",
    "Tháng 11",
    "Tháng 12",
];
const QUARTERS: &[&str] = &["Quý I", "Quý II", "Quý III", "Quý IV"];

const LISTS: &[&[&str]] = &[WEEKDAYS, WEEKDAYS_SHORT, MONTHS, MONTHS_NUMBERED, QUARTERS];

const PARAMS: &[ParamSpec] = &[
    ParamSpec::choice(
        "direction",
        t!("Which way to fill"),
        &["down", "up", "right", "left"],
        Some("down"),
    ),
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("The block to fill; empty uses the selection"),
        "",
    ),
    ParamSpec::optional(
        "formats",
        ParamKind::Logical,
        t!("Fill the seed's formatting as well as its contents"),
        "true",
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Down,
    Up,
    Right,
    Left,
}

impl Direction {
    fn read(name: &str) -> Option<Self> {
        match name {
            "down" => Some(Self::Down),
            "up" => Some(Self::Up),
            "right" => Some(Self::Right),
            "left" => Some(Self::Left),
            _ => None,
        }
    }

    /// Whether the fill runs along a column rather than along a row.
    const fn vertical(self) -> bool {
        matches!(self, Self::Down | Self::Up)
    }

    /// Whether the seeds are at the low end of the block. Filling up or left starts at the
    /// bottom or the right, so the seeds are the *last* cells and the walk runs backwards.
    const fn seeds_at_low_end(self) -> bool {
        matches!(self, Self::Down | Self::Right)
    }
}

/// How far a date series steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CalendarStep {
    Months(i32),
    Years(i32),
}

/// What the seeds were found to mean.
#[derive(Clone, Debug, PartialEq)]
enum Series {
    /// Numbers a constant distance apart.
    Arithmetic { last: f64, step: f64 },
    /// Dates a whole number of months or years apart, continued by the calendar rather than by
    /// a count of days.
    Calendar { last: NaiveDate, step: CalendarStep },
    /// Text that sits in a list: the fill walks on through it and wraps at the end.
    List {
        entries: &'static [&'static str],
        next: usize,
    },
    /// No pattern. The seeds repeat, formulas shifting as they go.
    Repeat,
}

/// A seed cell, with what was read out of it.
struct Seed {
    cell: Cell,
    address: CellAddr,
    number: Option<f64>,
    text: Option<String>,
    /// Whether this cell's format lays out a calendar date, which is what makes a number a date
    /// rather than a quantity.
    dated: bool,
}

/// Whether a format code lays out a calendar date.
///
/// A time-only code (`hh:mm`) is temporal but not a date: stepping it by a month would be
/// nonsense. Asked of the code's positive section, through numfmt's own pattern reader, so this
/// does not become a second place that decides what a format code means.
fn shows_date(code: &str) -> bool {
    use vietcell_numfmt::{
        Code, Selector,
        parse::datetime::{Field, parse},
    };
    let Ok(parsed) = Code::parse(code) else {
        return false;
    };
    let Some(chosen) = parsed.choose(Selector::Positive) else {
        return false;
    };
    parse(chosen.section)
        .iter()
        .any(|field| matches!(field, Field::Year(_) | Field::Month(_) | Field::Day(_)))
}

/// Where a text seed sits in a list, matched without case or accents.
///
/// Accents are ignored on the way in because a column typed `Thu Hai` means `Thứ Hai`, and the
/// fill then continues in the list's own spelling -- the list is the authority on how its
/// entries are written.
fn in_list(text: &str) -> Option<(&'static [&'static str], usize)> {
    let key = search_key(text.trim(), true);
    if key.is_empty() {
        return None;
    }
    LISTS.iter().find_map(|entries| {
        entries
            .iter()
            .position(|entry| search_key(entry, true) == key)
            .map(|at| (*entries, at))
    })
}

/// Numbers close enough to be the same step. A series of 0.1 steps accumulates binary error,
/// and treating that as "not a series" would refuse the commonest decimal fill there is.
fn same_step(a: f64, b: f64) -> bool {
    let scale = a.abs().max(b.abs()).max(1.0);
    (a - b).abs() <= scale * 1e-9
}

fn calendar_series(dates: &[NaiveDate]) -> Option<(NaiveDate, CalendarStep)> {
    let (first, rest) = dates.split_first()?;
    let last = *dates.last()?;
    if rest.is_empty() {
        return None;
    }

    // A month step keeps the day of the month: the first of each month, or the fifteenth.
    if dates.iter().all(|date| date.day() == first.day()) {
        let month_index = |date: &NaiveDate| i64::from(date.year()) * 12 + i64::from(date.month0());
        let step = month_index(rest.first()?) - month_index(first);
        if step != 0
            && dates.windows(2).all(|pair| match pair {
                [a, b] => month_index(b) - month_index(a) == step,
                _ => true,
            })
            && let Ok(step) = i32::try_from(step)
        {
            // Twelve months is a year, and saying so keeps a year series reading as years.
            if step % 12 == 0 && first.month() == last.month() {
                return Some((last, CalendarStep::Years(step / 12)));
            }
            return Some((last, CalendarStep::Months(step)));
        }
    }
    None
}

fn add_calendar(date: NaiveDate, step: CalendarStep, times: i32) -> Option<NaiveDate> {
    let months = match step {
        CalendarStep::Months(months) => i64::from(months) * i64::from(times),
        CalendarStep::Years(years) => i64::from(years) * i64::from(times) * 12,
    };
    let index = i64::from(date.year()) * 12 + i64::from(date.month0()) + months;
    let year = i32::try_from(index.div_euclid(12)).ok()?;
    let month = u32::try_from(index.rem_euclid(12) + 1).ok()?;
    // The 31st of a month the next one has no 31st of lands on its last day. Clamping rather
    // than overflowing into the following month keeps a column of month-ends a column of
    // month-ends.
    let day = date.day().min(days_in_month(year, month)?);
    NaiveDate::from_ymd_opt(year, month, day)
}

fn days_in_month(year: i32, month: u32) -> Option<u32> {
    let start = NaiveDate::from_ymd_opt(year, month, 1)?;
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)?
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)?
    };
    u32::try_from((next - start).num_days()).ok()
}

/// Work out what the seeds mean.
fn detect(seeds: &[Seed], system: DateSystem) -> Series {
    // A formula among the seeds is copied, not extrapolated: continuing "a formula series" has
    // no meaning, while copying one and moving its references does.
    if seeds
        .iter()
        .any(|seed| !matches!(seed.cell.content, CellContent::Value(_)))
    {
        return Series::Repeat;
    }

    let numbers: Vec<f64> = seeds.iter().filter_map(|seed| seed.number).collect();
    if numbers.len() == seeds.len() && !numbers.is_empty() {
        if seeds.iter().all(|seed| seed.dated) && numbers.len() >= 2 {
            let dates: Vec<NaiveDate> = numbers
                .iter()
                .filter_map(|serial| {
                    date_from_serial(serial.floor() as i64, system)
                        .ok()
                        .and_then(|date| date.date())
                })
                .collect();
            if dates.len() == numbers.len()
                && let Some((last, step)) = calendar_series(&dates)
            {
                return Series::Calendar { last, step };
            }
        }
        if numbers.len() >= 2 {
            let mut steps = numbers.windows(2).filter_map(|pair| match pair {
                [a, b] => Some(b - a),
                _ => None,
            });
            if let Some(step) = steps.next()
                && steps.all(|other| same_step(step, other))
                && let Some(last) = numbers.last()
            {
                return Series::Arithmetic { last: *last, step };
            }
        }
        return Series::Repeat;
    }

    // Text in a list. One entry is enough, because the list is the pattern.
    let texts: Vec<&str> = seeds
        .iter()
        .filter_map(|seed| seed.text.as_deref())
        .collect();
    if texts.len() == seeds.len()
        && let Some((first, rest)) = texts.split_first()
        && let Some((entries, at)) = in_list(first)
    {
        let follows = rest.iter().enumerate().all(|(offset, text)| {
            let expected = (at + offset + 1) % entries.len();
            in_list(text).is_some_and(|(found, place)| {
                std::ptr::eq(found.as_ptr(), entries.as_ptr()) && place == expected
            })
        });
        if follows {
            return Series::List {
                entries,
                next: (at + texts.len()) % entries.len(),
            };
        }
    }

    Series::Repeat
}

/// The content for the destination cell `step` places past the seeds.
fn extend(
    series: &mut Series,
    seeds: &[Seed],
    step: usize,
    destination: CellAddr,
    system: DateSystem,
) -> Option<CellContent> {
    match series {
        Series::Arithmetic { last, step: by } => {
            let next = *last + *by;
            *last = next;
            Some(CellContent::Value(Value::number(next)))
        }
        Series::Calendar { last, step: by } => {
            let next = add_calendar(*last, *by, 1)?;
            *last = next;
            let serial = serial_from_date(next, system).ok()?;
            Some(CellContent::Value(Value::number(serial as f64)))
        }
        Series::List { entries, next } => {
            let entry = entries.get(*next)?;
            *next = (*next + 1) % entries.len();
            Some(CellContent::Value(Value::text(*entry)))
        }
        Series::Repeat => {
            let source = seeds.get(step % seeds.len())?;
            match &source.cell.content {
                CellContent::Formula { source: text, .. } => {
                    let rows = i64::from(destination.row()) - i64::from(source.address.row());
                    let columns =
                        i64::from(destination.column()) - i64::from(source.address.column());
                    let moved = crate::calculation::shift_formula(text, rows, columns)
                        .unwrap_or_else(|| text.clone());
                    Some(CellContent::Formula {
                        source: moved,
                        cached: Value::Blank,
                        dirty: true,
                    })
                }
                // A spilled cell belongs to its anchor, not to this fill: copying the spilled
                // value would make a cell that looks like part of an array and is not one.
                CellContent::Spill { .. } => None,
                other => Some(other.clone()),
            }
        }
    }
}

/// The cells of one line, in the order the fill walks them.
fn line_addresses(block: RangeAddr, direction: Direction, line: u32) -> Vec<CellAddr> {
    let (from, to) = if direction.vertical() {
        (block.top_row(), block.bottom_row())
    } else {
        (block.left_column(), block.right_column())
    };
    let mut along: Vec<u32> = (from..=to).collect();
    if !direction.seeds_at_low_end() {
        along.reverse();
    }
    along
        .into_iter()
        .filter_map(|at| {
            if direction.vertical() {
                CellAddr::new(at, line).ok()
            } else {
                CellAddr::new(line, at).ok()
            }
        })
        .collect()
}

fn fill(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(direction) = p
        .choice("direction")
        .ok()
        .and_then(|c| Direction::read(c.value()))
    else {
        return Outcome::failed(t!("Choose a direction to fill: down, up, right or left"));
    };
    let with_formats = p.logical("formats").map_or(true, |b| b.value());
    let requested = p
        .text("range")
        .map_or(String::new(), |t| t.value().to_owned());

    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let system = w.date_system().unwrap_or_default();

    let block = if requested.trim().is_empty() {
        match selection.areas.first() {
            Some(area) => *area,
            None => return Outcome::failed(t!("Select the block to fill")),
        }
    } else {
        match requested.trim().parse::<RangeAddr>() {
            Ok(area) => area,
            Err(e) => return Outcome::failed(e.to_string()),
        }
    };

    let cells = u64::from(block.row_count()).saturating_mul(u64::from(block.column_count()));
    if cells > MAX_FILLED_CELLS {
        return Outcome::failed_with(
            t!("A fill writes at most {limit} cells; this block has {count}"),
            [
                ("limit", MAX_FILLED_CELLS.to_string()),
                ("count", cells.to_string()),
            ],
        );
    }

    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    // The whole block, seeds included, must be writable: a fill on a protected sheet is refused
    // as a whole rather than half done.
    if let Err(refused) = super::review_protect::check_range_write(book, sheet, block) {
        return refused;
    }

    let lines: Vec<u32> = if direction.vertical() {
        (block.left_column()..=block.right_column()).collect()
    } else {
        (block.top_row()..=block.bottom_row()).collect()
    };

    let mut updates: Vec<(CellAddr, Cell)> = Vec::new();
    let mut lines_without_a_seed = 0usize;
    let mut skipped_spills = 0usize;

    for line in lines {
        let addresses = line_addresses(block, direction, line);
        let mut seeds: Vec<Seed> = Vec::new();
        let mut destinations: Vec<CellAddr> = Vec::new();

        for address in addresses {
            let cell = sheet.cells.get(address);
            let blank = matches!(cell.content, CellContent::Value(Value::Blank));
            if destinations.is_empty() && !blank {
                let code = book.styles.get(cell.style).num_fmt.as_str().to_owned();
                let value = cell.cached_value();
                let cloned = match cell.try_clone() {
                    Ok(cloned) => cloned,
                    Err(e) => return Outcome::failed(e.to_string()),
                };
                seeds.push(Seed {
                    number: match value {
                        Value::Number(n) => Some(*n),
                        _ => None,
                    },
                    text: value.as_text().map(str::to_owned),
                    dated: shows_date(&code),
                    cell: cloned,
                    address,
                });
                continue;
            }
            destinations.push(address);
        }

        if seeds.is_empty() {
            lines_without_a_seed += 1;
            continue;
        }
        let mut series = detect(&seeds, system);
        for (step, destination) in destinations.into_iter().enumerate() {
            let Some(content) = extend(&mut series, &seeds, step, destination, system) else {
                skipped_spills += 1;
                continue;
            };
            let existing = sheet.cells.get(destination);
            let style = if with_formats {
                seeds
                    .get(step % seeds.len())
                    .map_or(existing.style, |seed| seed.cell.style)
            } else {
                // Fill without formatting: the contents travel and the destination keeps the
                // look it had.
                existing.style
            };
            updates.push((
                destination,
                Cell {
                    content,
                    style,
                    attributes: None,
                },
            ));
        }
    }

    if updates.is_empty() {
        return Outcome::failed(t!("There is nothing in the block to fill from"));
    }
    let written = updates.len();

    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.write_batch(updates) {
        return Outcome::failed(e.to_string());
    }

    let mut warnings = Vec::new();
    if lines_without_a_seed > 0 {
        warnings.push(outcome::Warning::about(
            t!("Some rows or columns had nothing to fill from and were left alone"),
            lines_without_a_seed.to_string(),
        ));
    }
    if skipped_spills > 0 {
        warnings.push(outcome::Warning::about(
            t!("Cells belonging to an array result were not filled"),
            skipped_spills.to_string(),
        ));
    }
    if lines_without_a_seed > 0 || skipped_spills > 0 {
        return Outcome::Partial {
            done: written.to_string(),
            not_done: lines_without_a_seed
                .saturating_add(skipped_spills)
                .to_string(),
            warnings,
        };
    }
    Outcome::done_with(warnings)
}

fn document(state: State) -> Enabled {
    if state.has_document {
        Enabled::Yes
    } else {
        Enabled::No {
            reason: t!("No workbook is open"),
        }
    }
}

/// Add `edit.fill` to a registry.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    registry.register(CommandSpec {
        id: CommandId::new("edit.fill").map_err(|e| RegistryError::InvalidAlias {
            reason: e.to_string(),
        })?,
        label: t!("Fill"),
        description: t!("Fill"),
        menu: None,
        shortcut: None,
        params: PARAMS,
        enabled: document,
        undo: Undo::Undoable,
        recording: Recording::Recordable,
        run: fill,
    })
}
