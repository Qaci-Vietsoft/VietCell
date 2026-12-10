//! That one frame reads cells in proportion to what is on screen, not to the sheet.

use crate::support::{harness_over, shell, shell_with};
use vietcell_core::addr::{MAX_COLUMN, MAX_ROW};

#[test]
fn one_frame_reads_cells_in_proportion_to_the_viewport_not_the_sheet() {
    let empty = harness_over(shell());
    let empty_read = empty.state().grid_state().cells_read;
    assert!(
        empty_read > 0,
        "no cell was read at all, so nothing was drawn and this test would prove nothing",
    );

    // A value in the very last cell of the sheet. Nothing about the viewport changed, so nothing
    // about the work of one frame may change either.
    let far = harness_over(shell_with("XFD1048576", "1"));
    let far_read = far.state().grid_state().cells_read;

    assert_eq!(
        far_read, empty_read,
        "a value a million rows below the viewport changed how much one frame reads, so the \
         grid is walking the sheet rather than the window over it",
    );

    // And the absolute scale: whole sheet is MAX_ROW * MAX_COLUMN cells.
    let sheet = u64::from(MAX_ROW) * u64::from(MAX_COLUMN);
    assert!(
        (far_read as u64) * 1_000_000 < sheet,
        "one frame read {far_read} of the sheet's {sheet} cells, which is not a window over it",
    );
}
