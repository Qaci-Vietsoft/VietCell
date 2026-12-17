//! Measuring rows and columns for AutoFit with the fonts the grid draws with.
//!
//! The engine can only estimate text extents; the interface lays the text out for real, so it
//! measures and hands `column.format` / `row.format` the sizes as `line=pixels` pairs.

use egui::{FontFamily, FontId};
use std::collections::BTreeMap;
use vietcell_core::value::Value;
use vietcell_engine::Session;
use vietcell_model::Workbook;

/// The cell padding on each side, as the grid draws it.
const PADDING: f32 = 2.0 / 0.75;

/// The size each of `lines` needs, for those that hold something to show. Lines left out hold
/// nothing and go back to the standard size.
pub fn measure(ctx: &egui::Context, session: &Session, rows: bool, lines: &[u32]) -> String {
    let Some(document) = session.active_document() else {
        return String::new();
    };
    let Some(book) = document.content().as_any().downcast_ref::<Workbook>() else {
        return String::new();
    };
    let Some(sheet) = book.sheet_named(&document.selection().sheet) else {
        return String::new();
    };
    let borrowed = session
        .locale()
        .map(|selection| vietcell_model::display::Borrowed::new(&selection.locale));
    let conventions = borrowed.as_ref().map(|b| b.conventions());
    let system = document.date_system();
    let wanted: std::collections::BTreeSet<u32> = lines.iter().copied().collect();
    let mut sizes: BTreeMap<u32, f32> = BTreeMap::new();
    for (at, cell) in sheet.cells.iter() {
        let line = if rows { at.row() } else { at.column() };
        if !wanted.contains(&line) || matches!(cell.cached_value(), Value::Blank) {
            continue;
        }
        let style = book.styles.get(cell.style);
        let text = match &conventions {
            Some(c) => vietcell_model::display::value(
                cell.cached_value(),
                style.num_fmt.as_str(),
                system,
                c,
            ),
            None => vietcell_model::display::plain(cell.cached_value()),
        };
        if text.is_empty() {
            continue;
        }
        let font = FontId::new(
            style.font.size / 0.75,
            if style.font.bold {
                FontFamily::Name("Semibold".into())
            } else {
                FontFamily::Proportional
            },
        );
        let wrap = if rows && style.align.wrap {
            (sheet.lines.col_width(at.column()) - 2.0 * PADDING).max(1.0)
        } else {
            f32::INFINITY
        };
        let galley = ctx.fonts_mut(|f| f.layout(text, font, crate::theme::TEXT, wrap));
        // The ink can reach past the layout box: stacked Vietnamese diacritics above, descenders
        // below. Both must show.
        let extent = galley.rect.union(galley.mesh_bounds);
        let size = if rows {
            extent.height()
        } else {
            extent.width()
        } + 2.0 * PADDING;
        let slot = sizes.entry(line).or_insert(0.0);
        *slot = slot.max(size);
    }
    sizes
        .iter()
        .map(|(line, px)| format!("{line}={}", px.ceil()))
        .collect::<Vec<_>>()
        .join(";")
}
