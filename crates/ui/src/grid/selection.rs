use egui::Key;
use vietcell_core::addr::{CellAddr, MAX_COLUMN, MAX_ROW};
use vietcell_model::cells::UsedRange;
/// Arrow navigation crosses hidden runs using sparse indices, without scanning every row.
pub fn visible_destination(
    sheet: &vietcell_model::sheet::Sheet,
    from: CellAddr,
    to: CellAddr,
) -> CellAddr {
    use vietcell_model::lines::index::LineIndex;
    let find =
        |axis: &vietcell_model::lines::Axis, default: f32, max: u32, previous: u32, target: u32| {
            if axis.drawn(target, default) > 0.0 {
                return target;
            }
            let custom = axis
                .entries()
                .filter(|(i, _)| (1..=max).contains(i))
                .map(|(i, v)| (i - 1, v))
                .collect();
            let index = LineIndex::new(&custom, default, max);
            let found = if target < previous {
                index.previous_visible(target - 1)
            } else {
                index.next_visible(target - 1)
            };
            found.map_or(previous, |i| i + 1)
        };
    let row = find(
        &sheet.lines.rows,
        sheet.lines.default_row_height,
        MAX_ROW,
        from.row(),
        to.row(),
    );
    let column = find(
        &sheet.lines.cols,
        sheet.lines.default_col_width,
        MAX_COLUMN,
        from.column(),
        to.column(),
    );
    CellAddr::new(row, column).unwrap_or(from)
}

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

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key the movement set covers. A key absent from this list is not reachable from the
    /// keyboard, which is the thing the grid-view requirement forbids.
    const MOVEMENTS: [Key; 8] = [
        Key::ArrowUp,
        Key::ArrowDown,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Home,
        Key::End,
        Key::PageUp,
        Key::PageDown,
    ];

    fn cell(text: &str) -> CellAddr {
        match text.parse() {
            Ok(cell) => cell,
            Err(e) => unreachable!("`{text}` must parse: {e}"),
        }
    }

    fn moved(from: &str, key: Key) -> CellAddr {
        match movement(cell(from), key, false, 20, None) {
            Some(cell) => cell,
            None => unreachable!("{key:?} is in the movement set"),
        }
    }

    #[test]
    fn every_movement_in_the_set_is_reachable_from_the_keyboard() {
        for key in MOVEMENTS {
            assert!(
                movement(cell("C3"), key, false, 20, None).is_some(),
                "{key:?} is documented as a movement but the keyboard cannot reach it",
            );
        }
        // A key outside the set must not quietly move the selection somewhere.
        assert_eq!(movement(cell("C3"), Key::Space, false, 20, None), None);
    }

    #[test]
    fn movement_stops_at_each_of_the_four_bounds_rather_than_wrapping() {
        let top_left = "A1";
        assert_eq!(moved(top_left, Key::ArrowUp), cell(top_left), "top edge");
        assert_eq!(moved(top_left, Key::ArrowLeft), cell(top_left), "left edge");
        assert_eq!(moved(top_left, Key::PageUp), cell(top_left), "top, by page");

        let bottom_right = "XFD1048576";
        let at = moved(bottom_right, Key::ArrowDown);
        assert_eq!(at.row(), MAX_ROW, "bottom edge");
        assert_eq!(
            moved(bottom_right, Key::ArrowRight).column(),
            MAX_COLUMN,
            "right edge",
        );
        assert_eq!(
            moved(bottom_right, Key::PageDown).row(),
            MAX_ROW,
            "bottom, by page",
        );

        // Wrapping would show up as the opposite corner rather than as staying put.
        assert_ne!(moved(top_left, Key::ArrowUp).row(), MAX_ROW);
        assert_ne!(moved(bottom_right, Key::ArrowDown).row(), 1);
    }

    #[test]
    fn a_page_moves_by_the_viewport_and_a_control_home_returns_to_the_first_cell() {
        let from = "B500";
        assert_eq!(moved(from, Key::PageUp).row(), 480, "500 - 20 rows");
        assert_eq!(moved(from, Key::PageDown).row(), 520);
        let home = match movement(cell(from), Key::Home, true, 20, None) {
            Some(cell) => cell,
            None => unreachable!("Home is in the movement set"),
        };
        assert_eq!(home, cell("A1"));
    }
}
