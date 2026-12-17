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
    is_occupied: &dyn Fn(CellAddr) -> bool,
) -> Option<CellAddr> {
    if control
        && matches!(
            key,
            Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
        )
    {
        return Some(jump_to_data_edge(cell, key, used, is_occupied));
    }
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

/// Steps one cell from `from` in `key`'s direction, returning `None` at the worksheet edge.
fn step(from: CellAddr, key: Key) -> Option<CellAddr> {
    let (row, col) = (from.row(), from.column());
    let (row, col) = match key {
        Key::ArrowUp if row > 1 => (row - 1, col),
        Key::ArrowDown if row < MAX_ROW => (row + 1, col),
        Key::ArrowLeft if col > 1 => (row, col - 1),
        Key::ArrowRight if col < MAX_COLUMN => (row, col + 1),
        _ => return None,
    };
    CellAddr::new(row, col).ok()
}

/// Excel's Ctrl+Arrow: moves to the edge of the current contiguous data region.
///
/// From a non-blank cell whose neighbour is also non-blank, this lands on the last non-blank
/// cell before the next blank (or the worksheet edge). From a blank cell, or a non-blank cell
/// whose neighbour is blank, this skips the blank run and lands on the next non-blank cell (or
/// the worksheet edge if none follows).
fn jump_to_data_edge(
    cell: CellAddr,
    key: Key,
    used: Option<UsedRange>,
    is_occupied: &dyn Fn(CellAddr) -> bool,
) -> CellAddr {
    let Some(next) = step(cell, key) else {
        return cell;
    };
    // Past the used range's bound in this direction, every remaining cell is blank: there is
    // nothing left to scan, so jump straight to the worksheet edge instead of calling
    // `is_occupied` once per remaining row or column.
    let past_used_data = used.is_some_and(|bounds| match key {
        Key::ArrowUp => cell.row() <= bounds.top,
        Key::ArrowDown => cell.row() >= bounds.bottom,
        Key::ArrowLeft => cell.column() <= bounds.left,
        Key::ArrowRight => cell.column() >= bounds.right,
        _ => false,
    });

    if is_occupied(cell) && !past_used_data && is_occupied(next) {
        let mut pos = next;
        while let Some(after) = step(pos, key) {
            if !is_occupied(after) {
                break;
            }
            pos = after;
        }
        return pos;
    }

    if past_used_data {
        let mut edge = next;
        while let Some(after) = step(edge, key) {
            edge = after;
        }
        return edge;
    }

    let mut pos = next;
    loop {
        if is_occupied(pos) {
            return pos;
        }
        match step(pos, key) {
            Some(after) => pos = after,
            None => return pos,
        }
    }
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

    fn nothing_occupied(_: CellAddr) -> bool {
        false
    }

    fn moved(from: &str, key: Key) -> CellAddr {
        match movement(cell(from), key, false, 20, None, &nothing_occupied) {
            Some(cell) => cell,
            None => unreachable!("{key:?} is in the movement set"),
        }
    }

    #[test]
    fn every_movement_in_the_set_is_reachable_from_the_keyboard() {
        for key in MOVEMENTS {
            assert!(
                movement(cell("C3"), key, false, 20, None, &nothing_occupied).is_some(),
                "{key:?} is documented as a movement but the keyboard cannot reach it",
            );
        }
        // A key outside the set must not quietly move the selection somewhere.
        assert_eq!(
            movement(cell("C3"), Key::Space, false, 20, None, &nothing_occupied),
            None
        );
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
        let home = match movement(cell(from), Key::Home, true, 20, None, &nothing_occupied) {
            Some(cell) => cell,
            None => unreachable!("Home is in the movement set"),
        };
        assert_eq!(home, cell("A1"));
    }

    /// A tiny occupancy grid for the Ctrl+Arrow tests: every cell named here is non-blank,
    /// everything else is blank.
    fn occupied(cells: &'static [&'static str]) -> impl Fn(CellAddr) -> bool {
        move |addr| {
            let a1 = addr.to_a1();
            cells.iter().any(|&c| c == a1)
        }
    }

    fn jump(
        from: &str,
        key: Key,
        used: UsedRange,
        is_occupied: &dyn Fn(CellAddr) -> bool,
    ) -> CellAddr {
        match movement(cell(from), key, true, 20, Some(used), is_occupied) {
            Some(cell) => cell,
            None => unreachable!("{key:?} is in the movement set"),
        }
    }

    #[test]
    fn ctrl_arrow_from_a_filled_cell_stops_at_the_last_filled_cell_before_a_gap() {
        let is_occ = occupied(&["B2", "C2", "D2", "E2"]);
        let used = UsedRange {
            top: 2,
            bottom: 2,
            left: 2,
            right: 5,
        };
        assert_eq!(
            jump("B2", Key::ArrowRight, used, &is_occ),
            cell("E2"),
            "stops at the last filled cell of the run"
        );
    }

    #[test]
    fn ctrl_arrow_from_a_filled_cell_skips_a_blank_run_to_the_next_filled_cell() {
        let is_occ = occupied(&["B2", "E2"]);
        let used = UsedRange {
            top: 2,
            bottom: 2,
            left: 2,
            right: 5,
        };
        assert_eq!(
            jump("B2", Key::ArrowRight, used, &is_occ),
            cell("E2"),
            "skips past the blank cells to the next filled one"
        );
    }

    #[test]
    fn ctrl_arrow_from_a_blank_cell_jumps_to_the_next_filled_cell() {
        let is_occ = occupied(&["E2"]);
        let used = UsedRange {
            top: 2,
            bottom: 2,
            left: 2,
            right: 5,
        };
        assert_eq!(
            jump("B2", Key::ArrowRight, used, &is_occ),
            cell("E2"),
            "a blank start jumps straight to the next filled cell"
        );
    }

    #[test]
    fn ctrl_arrow_with_nothing_left_to_find_reaches_the_worksheet_edge() {
        let used = UsedRange {
            top: 2,
            bottom: 2,
            left: 2,
            right: 2,
        };
        assert_eq!(
            jump("B2", Key::ArrowRight, used, &nothing_occupied).column(),
            MAX_COLUMN,
            "no more data in this direction reaches the sheet's right edge"
        );
        assert_eq!(
            jump("B2", Key::ArrowDown, used, &nothing_occupied).row(),
            MAX_ROW,
            "no more data below reaches the sheet's bottom edge"
        );
    }
}

/// The block of data around `start`: the smallest rectangle holding `start` whose border has no
/// filled cell next to it, diagonals included. `None` when `start` is blank and nothing around
/// it is filled, so there is no data to select.
pub fn current_region(
    start: CellAddr,
    used: Option<UsedRange>,
    is_occupied: &dyn Fn(CellAddr) -> bool,
) -> Option<(CellAddr, CellAddr)> {
    let used = used?;
    // Every filled cell is inside the used range, so a ring outside it never needs a look.
    let filled = |row: u32, column: u32| {
        (used.top..=used.bottom).contains(&row)
            && (used.left..=used.right).contains(&column)
            && CellAddr::new(row, column).is_ok_and(is_occupied)
    };
    let (mut top, mut bottom, mut left, mut right) =
        (start.row(), start.row(), start.column(), start.column());
    loop {
        let wide_left = left.saturating_sub(1).max(1);
        let wide_right = (right + 1).min(MAX_COLUMN);
        let grow_up = top > 1 && (wide_left..=wide_right).any(|c| filled(top - 1, c));
        let grow_down = bottom < MAX_ROW && (wide_left..=wide_right).any(|c| filled(bottom + 1, c));
        let tall_top = top.saturating_sub(1).max(1);
        let tall_bottom = (bottom + 1).min(MAX_ROW);
        let grow_left = left > 1 && (tall_top..=tall_bottom).any(|r| filled(r, left - 1));
        let grow_right =
            right < MAX_COLUMN && (tall_top..=tall_bottom).any(|r| filled(r, right + 1));
        if !(grow_up || grow_down || grow_left || grow_right) {
            break;
        }
        top -= u32::from(grow_up);
        bottom += u32::from(grow_down);
        left -= u32::from(grow_left);
        right += u32::from(grow_right);
    }
    let single = top == bottom && left == right;
    if single && !filled(top, left) {
        return None;
    }
    Some((
        CellAddr::new(top, left).ok()?,
        CellAddr::new(bottom, right).ok()?,
    ))
}

#[cfg(test)]
mod region_tests {
    use super::*;

    fn addr(row: u32, column: u32) -> CellAddr {
        match CellAddr::new(row, column) {
            Ok(a) => a,
            Err(e) => unreachable!("{e}"),
        }
    }

    #[test]
    fn the_region_grows_to_the_whole_contiguous_block() {
        let used = UsedRange {
            top: 1,
            left: 1,
            bottom: 4,
            right: 3,
        };
        let filled = |a: CellAddr| a.row() <= 4 && a.column() <= 3;
        assert_eq!(
            current_region(addr(2, 2), Some(used), &filled),
            Some((addr(1, 1), addr(4, 3)))
        );
    }

    #[test]
    fn a_diagonal_neighbour_joins_the_region() {
        let used = UsedRange {
            top: 1,
            left: 1,
            bottom: 2,
            right: 2,
        };
        let filled = |a: CellAddr| a == addr(1, 1) || a == addr(2, 2);
        assert_eq!(
            current_region(addr(1, 1), Some(used), &filled),
            Some((addr(1, 1), addr(2, 2)))
        );
    }

    #[test]
    fn a_blank_cell_away_from_data_has_no_region() {
        let used = UsedRange {
            top: 1,
            left: 1,
            bottom: 1,
            right: 1,
        };
        let filled = |a: CellAddr| a == addr(1, 1);
        assert_eq!(current_region(addr(5, 5), Some(used), &filled), None);
        assert_eq!(current_region(addr(5, 5), None, &filled), None);
    }
}
