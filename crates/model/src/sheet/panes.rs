//! Frozen-pane state for one sheet view.
//!
//! When a freeze point is set, the rows above `frozen_rows` and the columns left of
//! `frozen_cols` scroll independently of the main pane.  Setting both to zero is the same as
//! having no freeze at all.

/// Where the freeze splits the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FreezePoint {
    /// How many rows are frozen at the top (0 = none).
    pub frozen_rows: u32,
    /// How many columns are frozen at the left (0 = none).
    pub frozen_cols: u32,
}

impl FreezePoint {
    /// Whether this freeze point actually freezes anything.
    pub fn is_frozen(&self) -> bool {
        self.frozen_rows > 0 || self.frozen_cols > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_freeze_point_is_not_frozen() {
        assert!(!FreezePoint::default().is_frozen());
    }

    #[test]
    fn nonzero_rows_is_frozen() {
        assert!(
            FreezePoint {
                frozen_rows: 1,
                frozen_cols: 0
            }
            .is_frozen()
        );
    }

    #[test]
    fn nonzero_cols_is_frozen() {
        assert!(
            FreezePoint {
                frozen_rows: 0,
                frozen_cols: 2
            }
            .is_frozen()
        );
    }
}
