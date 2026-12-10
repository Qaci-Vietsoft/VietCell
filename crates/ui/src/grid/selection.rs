use egui::Key;
use vietcell_core::addr::{CellAddr, MAX_COLUMN, MAX_ROW};
use vietcell_model::cells::UsedRange;

pub fn movement(
    cell: CellAddr,
    key: Key,
    control: bool,
    page_rows: u32,
    used: Option<UsedRange>,
) -> Option<CellAddr> {
    let (row, col) = (cell.row(), cell.column());
    let (row, col) = match key {
        Key::ArrowUp => (row.saturating_sub(1).max(1), col),
        Key::ArrowDown => (row.saturating_add(1).min(MAX_ROW), col),
        Key::ArrowLeft => (row, col.saturating_sub(1).max(1)),
        Key::ArrowRight => (row, col.saturating_add(1).min(MAX_COLUMN)),
        Key::Home => (if control { 1 } else { row }, 1),
        Key::End => {
            let bounds = used.unwrap_or(UsedRange {
                top: 1,
                bottom: 1,
                left: 1,
                right: 1,
            });
            (if control { bounds.bottom } else { row }, bounds.right)
        }
        Key::PageUp => (row.saturating_sub(page_rows).max(1), col),
        Key::PageDown => (row.saturating_add(page_rows).min(MAX_ROW), col),
        _ => return None,
    };
    CellAddr::new(row, col).ok()
}
