//! Cached sheet geometry; GridCraft's sparse LineIndex handles positions and hidden runs.
use super::View;
use std::{collections::BTreeMap, sync::Arc};
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW},
    serial::DateSystem,
};
use vietcell_engine::{
    printing::{MAX_LAYOUT_CELLS, PrintedCell, layout_text},
    session::content::Content,
};
use vietcell_i18n::t;
use vietcell_model::{
    lines::{LineInfo, index::LineIndex},
    sheet::SheetId,
};

#[derive(Debug)]
pub(super) struct Geometry {
    snapshot: Arc<dyn Content>,
    sheet: SheetId,
    locale: String,
    system: DateSystem,
    pub rows: LineIndex,
    pub columns: LineIndex,
    pub cells: BTreeMap<CellAddr, PrintedCell>,
    pub warning: Option<&'static str>,
}
impl Geometry {
    pub fn matches(&self, view: &View<'_>) -> bool {
        Arc::ptr_eq(&self.snapshot, &view.snapshot)
            && self.sheet == view.sheet.id()
            && self.system == view.date_system
            && self.locale
                == view
                    .locale
                    .map(|l| l.language().to_string())
                    .unwrap_or_default()
    }
    pub fn new(view: &View<'_>) -> Self {
        let sheet = view.sheet;
        let mut rows: BTreeMap<_, _> = sheet
            .lines
            .rows
            .entries()
            .filter(|(i, _)| (1..=MAX_ROW).contains(i))
            .map(|(i, v)| (i - 1, v))
            .collect();
        let columns = sheet
            .lines
            .cols
            .entries()
            .filter(|(i, _)| (1..=MAX_COLUMN).contains(i))
            .map(|(i, v)| (i - 1, v))
            .collect();
        let mut cells = BTreeMap::new();
        let mut warning = None;
        let borrowed = view.locale.map(vietcell_model::display::Borrowed::new);
        let conventions = borrowed.as_ref().map(|l| l.conventions());
        for (processed, (at, cell)) in sheet.cells.iter().enumerate() {
            if processed >= MAX_LAYOUT_CELLS {
                warning = Some(t!(
                    "Automatic row sizing covers at most 100000 stored cells; remaining cells use their stored height"
                ));
                break;
            }
            if sheet.lines.row_height(at.row()) <= 0.0 || sheet.lines.col_width(at.column()) <= 0.0
            {
                continue;
            }
            let style = view.styles.get(cell.style);
            let text = conventions
                .as_ref()
                .map(|c| {
                    vietcell_model::display::value(
                        cell.cached_value(),
                        style.num_fmt.as_str(),
                        view.date_system,
                        c,
                    )
                })
                .unwrap_or_else(|| crate::editor::input_text(cell));
            match layout_text(
                &text,
                style.clone(),
                sheet.lines.col_width(at.column()) * 0.75,
            ) {
                Ok(prepared) => {
                    let info = sheet.lines.rows.get(at.row());
                    if info.size.is_none() {
                        let height =
                            (prepared.line_height * prepared.lines.len() as f32 + 4.0) / 0.75;
                        let entry = rows.entry(at.row() - 1).or_insert(LineInfo {
                            size: None,
                            hidden: info.hidden,
                            default_style: info.default_style,
                        });
                        entry.size = Some(
                            entry
                                .size
                                .unwrap_or(sheet.lines.default_row_height)
                                .max(height),
                        );
                    }
                    cells.insert(at, prepared);
                }
                Err(_) => {
                    warning = Some(t!(
                        "Some cells could not use the shared text layout; their stored row height is used"
                    ))
                }
            }
        }
        Self {
            snapshot: view.snapshot.clone(),
            sheet: sheet.id(),
            locale: view
                .locale
                .map(|l| l.language().to_string())
                .unwrap_or_default(),
            system: view.date_system,
            rows: LineIndex::new(&rows, sheet.lines.default_row_height, MAX_ROW),
            columns: LineIndex::new(&columns, sheet.lines.default_col_width, MAX_COLUMN),
            cells,
            warning,
        }
    }
    pub fn row_at_y(&self, y_sheet: f32) -> u32 {
        (self.rows.at(f64::from(y_sheet.max(0.0))) + 1).clamp(1, MAX_ROW)
    }
    pub fn col_at_x(&self, x_sheet: f32) -> u32 {
        (self.columns.at(f64::from(x_sheet.max(0.0))) + 1).clamp(1, MAX_COLUMN)
    }
    pub fn row_height(&self, row: u32) -> f32 {
        if !(1..=MAX_ROW).contains(&row) {
            return 0.0;
        }
        (self.rows.start(row) - self.rows.start(row - 1)) as f32
    }
    pub fn col_width(&self, col: u32) -> f32 {
        if !(1..=MAX_COLUMN).contains(&col) {
            return 0.0;
        }
        (self.columns.start(col) - self.columns.start(col - 1)) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imported_line_sizes_hidden_runs_and_keyboard_targets_use_the_same_geometry() {
        use vietcell_engine::session::Selection;
        use vietcell_model::{Workbook, lines::Hidden};
        let mut book = Workbook::default();
        let id = book.add_sheet("Trang Việt").unwrap();
        let sh = book.sheet_mut(id).unwrap();
        sh.lines.set_row_height(1, 65.0).unwrap();
        sh.lines.set_col_width(1, 128.0).unwrap();
        sh.lines.rows.hide(2, Hidden::ByHand);
        sh.lines.cols.hide(2, Hidden::ByHand);
        let selection = Selection::new("Trang Việt", "A1".parse().unwrap());
        let locale = vietcell_i18n::Locale::vietnamese().unwrap();
        let view = View {
            snapshot: Arc::new(book.clone()),
            sheet: book.sheet(id).unwrap(),
            selection: &selection,
            styles: &book.styles,
            theme: &book.theme,
            date_system: DateSystem::Y1900,
            show_formulas: false,
            locale: Some(&locale),
            charts: Vec::new(),
            sparklines: Vec::new(),
            objects: Vec::new(),
            arrows: Vec::new(),
            pages: Vec::new(),
            page_break_preview: false,
        };
        let geometry = Geometry::new(&view);
        assert_eq!(geometry.rows.start(1), 65.0);
        assert_eq!(geometry.rows.start(2), 65.0);
        assert_eq!(geometry.columns.start(1), 128.0);
        assert_eq!(geometry.columns.start(2), 128.0);
        assert_eq!(
            super::super::selection::visible_destination(
                view.sheet,
                "A1".parse().unwrap(),
                "A2".parse().unwrap()
            )
            .to_a1(),
            "A3"
        );
        assert_eq!(
            super::super::selection::visible_destination(
                view.sheet,
                "A3".parse().unwrap(),
                "A2".parse().unwrap()
            )
            .to_a1(),
            "A1"
        );
        assert_eq!(
            super::super::selection::visible_destination(
                view.sheet,
                "A1".parse().unwrap(),
                "B1".parse().unwrap()
            )
            .to_a1(),
            "C1"
        );
    }
}
