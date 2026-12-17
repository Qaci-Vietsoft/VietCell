//! The status bar's selection aggregates: Trung bình, Đếm and Tổng by default, with Đếm số, Nhỏ
//! nhất and Lớn nhất available from the status bar's right-click menu. The choice is kept between
//! launches in the per-user configuration directory.

use std::path::{Path, PathBuf};
use vietcell_core::{addr::RangeAddr, value::Value};
use vietcell_engine::Session;
use vietcell_i18n::{Catalogue, t};
use vietcell_model::Workbook;

/// One aggregate the status bar can show, in the order it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Average,
    Count,
    NumericalCount,
    Minimum,
    Maximum,
    Sum,
}

pub const ALL: [Kind; 6] = [
    Kind::Average,
    Kind::Count,
    Kind::NumericalCount,
    Kind::Minimum,
    Kind::Maximum,
    Kind::Sum,
];

impl Kind {
    /// The word written to the settings file. Stable: changing it forgets people's choices.
    fn key(self) -> &'static str {
        match self {
            Self::Average => "average",
            Self::Count => "count",
            Self::NumericalCount => "numericalCount",
            Self::Minimum => "minimum",
            Self::Maximum => "maximum",
            Self::Sum => "sum",
        }
    }
    pub fn label(self, cat: &Catalogue) -> &str {
        match self {
            Self::Average => t!(cat, "Average of the selection"),
            Self::Count => t!(cat, "Count of the selection"),
            Self::NumericalCount => t!(cat, "Count of numbers in the selection"),
            Self::Minimum => t!(cat, "Minimum of the selection"),
            Self::Maximum => t!(cat, "Maximum of the selection"),
            Self::Sum => t!(cat, "Sum of the selection"),
        }
    }
    fn on_by_default(self) -> bool {
        matches!(self, Self::Average | Self::Count | Self::Sum)
    }
}

/// Which aggregates are on, and where that choice is kept.
#[derive(Debug, Clone)]
pub struct Choice {
    on: [bool; 6],
    /// `None` keeps the choice in memory only, as an interface built over a bare session does,
    /// so tests never read or write the profile of the person running them.
    path: Option<PathBuf>,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            on: ALL.map(Kind::on_by_default),
            path: None,
        }
    }
}

impl Choice {
    /// The choice saved in the per-user configuration directory, or the defaults.
    pub fn persisted() -> Self {
        let Some(path) = settings_path() else {
            return Self::default();
        };
        let mut choice = Self::default();
        if let Ok(text) = std::fs::read_to_string(&path) {
            let saved: Vec<&str> = text.split([',', '\n']).map(str::trim).collect();
            choice.on = ALL.map(|kind| saved.contains(&kind.key()));
        }
        choice.path = Some(path);
        choice
    }
    pub fn is_on(&self, kind: Kind) -> bool {
        ALL.iter()
            .position(|k| *k == kind)
            .and_then(|at| self.on.get(at))
            .copied()
            .unwrap_or(false)
    }
    fn set(&mut self, kind: Kind, on: bool) {
        if let Some(slot) = ALL
            .iter()
            .position(|k| *k == kind)
            .and_then(|at| self.on.get_mut(at))
        {
            *slot = on;
        }
        self.save();
    }
    /// Write the choice where the next launch reads it. A failure to write keeps the choice for
    /// this session; there is nothing useful to interrupt the person with.
    pub fn save(&self) {
        let Some(path) = &self.path else { return };
        let text: Vec<&str> = ALL
            .iter()
            .filter(|kind| self.is_on(**kind))
            .map(|kind| kind.key())
            .collect();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, text.join(","));
    }
}

/// The per-user configuration directory, looked up the same way the assistant's settings are:
/// `%APPDATA%` on Windows, `$XDG_CONFIG_HOME` or `~/.config` elsewhere.
fn settings_path() -> Option<PathBuf> {
    let nonempty = |key| std::env::var_os(key).filter(|value| !value.is_empty());
    let base = nonempty("APPDATA")
        .map(PathBuf::from)
        .or_else(|| nonempty("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| nonempty("HOME").map(|home| Path::new(&home).join(".config")))?;
    Some(base.join("VietCell").join("status-bar-aggregates"))
}

/// The figures for one selection.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Figures {
    count: u64,
    numbers: u64,
    sum: f64,
    minimum: f64,
    maximum: f64,
}

impl Figures {
    fn add(&mut self, value: &Value) {
        match value {
            Value::Blank => {}
            Value::Number(n) => {
                self.count += 1;
                if self.numbers == 0 {
                    self.minimum = *n;
                    self.maximum = *n;
                } else {
                    self.minimum = self.minimum.min(*n);
                    self.maximum = self.maximum.max(*n);
                }
                self.numbers += 1;
                self.sum += n;
            }
            _ => self.count += 1,
        }
    }
}

/// The aggregates of the active selection, or `None` when it is a single cell.
///
/// Only the cells actually stored are visited: each area is first clamped to the sheet's used
/// range, and then either probed cell by cell or matched against the stored cells, whichever is
/// smaller, so a whole-column selection costs what its data costs.
pub fn figures(session: &Session) -> Option<Figures> {
    let document = session.active_document()?;
    let selection = document.selection();
    let single = match selection.areas.as_slice() {
        [] => true,
        [only] => only.cell_count() <= 1,
        _ => false,
    };
    if single {
        return None;
    }
    let book = document.content().as_any().downcast_ref::<Workbook>()?;
    let sheet = book.sheet_named(&selection.sheet)?;
    let mut figures = Figures::default();
    let Some(used) = sheet.cells.used_range() else {
        return Some(figures);
    };
    let stored = sheet.cells.len() as u64;
    for area in &selection.areas {
        let top = area.top_row().max(used.top);
        let bottom = area.bottom_row().min(used.bottom);
        let left = area.left_column().max(used.left);
        let right = area.right_column().min(used.right);
        if top > bottom || left > right {
            continue;
        }
        let rows = u64::from(bottom - top + 1);
        let columns = u64::from(right - left + 1);
        if rows.saturating_mul(columns) <= stored {
            for row in top..=bottom {
                for column in left..=right {
                    if let Ok(at) = vietcell_core::addr::CellAddr::new(row, column) {
                        figures.add(sheet.cells.get(at).cached_value());
                    }
                }
            }
        } else if let Ok(clamped) = clamped(top, left, bottom, right) {
            for (at, cell) in sheet.cells.iter() {
                if clamped.contains(at) {
                    figures.add(cell.cached_value());
                }
            }
        }
    }
    Some(figures)
}

fn clamped(top: u32, left: u32, bottom: u32, right: u32) -> Result<RangeAddr, ()> {
    let first = vietcell_core::addr::CellAddr::new(top, left).map_err(|_| ())?;
    let second = vietcell_core::addr::CellAddr::new(bottom, right).map_err(|_| ())?;
    Ok(RangeAddr::new(first, second))
}

/// A number in the locale's notation as Excel's status bar shows it: at most 10 significant
/// digits, the integer digits grouped.
pub fn format_number(n: f64, decimal: char, grouping: char) -> String {
    let n = format!("{n:.9e}").parse::<f64>().unwrap_or(n);
    let n = if n == 0.0 { 0.0 } else { n };
    let plain = format!("{n}");
    let (sign, digits) = plain
        .strip_prefix('-')
        .map_or(("", plain.as_str()), |rest| ("-", rest));
    let (integer, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let mut grouped = String::with_capacity(integer.len() + integer.len() / 3);
    for (at, digit) in integer.chars().enumerate() {
        if at > 0 && (integer.len() - at) % 3 == 0 {
            grouped.push(grouping);
        }
        grouped.push(digit);
    }
    if fraction.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}{decimal}{fraction}")
    }
}

/// The texts to show, in order, for the figures under this choice.
pub fn texts(
    figures: &Figures,
    choice: &Choice,
    cat: &Catalogue,
    decimal: char,
    grouping: char,
) -> Vec<String> {
    let number = |n: f64| format_number(n, decimal, grouping);
    ALL.iter()
        .filter(|kind| choice.is_on(**kind))
        .filter_map(|kind| {
            let value = match kind {
                Kind::Count => Some(figures.count.to_string()),
                _ if figures.numbers == 0 => None,
                Kind::NumericalCount => Some(figures.numbers.to_string()),
                Kind::Average => Some(number(figures.sum / figures.numbers as f64)),
                Kind::Minimum => Some(number(figures.minimum)),
                Kind::Maximum => Some(number(figures.maximum)),
                Kind::Sum => Some(number(figures.sum)),
            }?;
            Some(format!("{}: {value}", kind.label(cat)))
        })
        .collect()
}

/// Draw the aggregates, each with the right-click menu that turns aggregates on and off.
pub fn draw(ui: &mut egui::Ui, session: &Session, choice: &mut Choice, cat: &Catalogue) {
    let Some(figures) = figures(session) else {
        return;
    };
    let (decimal, grouping) = session.locale().map_or((',', '.'), |selection| {
        (
            selection.locale.decimal_separator,
            selection.locale.grouping_separator,
        )
    });
    let shown = texts(&figures, choice, cat, decimal, grouping);
    // Right to left, so reverse to keep the reading order Trung bình, Đếm, ... Tổng.
    for text in shown.iter().rev() {
        // Not selectable: a selectable label also exposes its text as a separate text run, and
        // one aggregate must be one node to a screen reader.
        let response = ui.add(
            egui::Label::new(text)
                .selectable(false)
                .sense(egui::Sense::click()),
        );
        response.context_menu(|ui| menu(ui, choice, cat));
    }
}

fn menu(ui: &mut egui::Ui, choice: &mut Choice, cat: &Catalogue) {
    for kind in ALL {
        let mut on = choice.is_on(kind);
        if ui.checkbox(&mut on, kind.label(cat)).changed() {
            choice.set(kind, on);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_number;

    #[test]
    fn numbers_follow_the_locale_notation_with_grouping() {
        assert_eq!(format_number(1234.5, ',', '.'), "1.234,5");
        assert_eq!(format_number(1234.5, '.', ','), "1,234.5");
        assert_eq!(format_number(617.25, ',', '.'), "617,25");
        assert_eq!(format_number(-1_234_567.0, ',', '.'), "-1.234.567");
        assert_eq!(format_number(0.1 + 0.2, ',', '.'), "0,3");
        assert_eq!(format_number(-0.0, ',', '.'), "0");
        assert_eq!(format_number(999.0, ',', '.'), "999");
        assert_eq!(format_number(6694.483333333333, ',', '.'), "6.694,483333");
    }
}
