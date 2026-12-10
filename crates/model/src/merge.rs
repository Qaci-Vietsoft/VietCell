//! Merged areas: one record per area, never a flag per cell.
//!
//! A four-by-four merge is one rectangle, not sixteen cells each remembering that it is part of
//! something. The difference shows up the moment a row is inserted: one record moves, sixteen
//! flags have to agree, and they will not.
//!
//! ## The overlap rule
//!
//! Two merged areas may not overlap, so a merge over an existing area has to do one of two
//! things, and which one is the rule this module documents:
//!
//! - **Full containment absorbs.** Merging A1:D4 over an existing B2:C3 takes it over. The
//!   existing area is entirely inside the new one, so nothing that was merged stops being
//!   merged; the area simply becomes larger.
//! - **Partial overlap is refused.** Merging B1:C2 over an existing A1:B1 is refused, naming
//!   the area in the way. Absorbing it would leave A1 no longer merged with anything -- a cell
//!   somebody deliberately joined would come apart as a side effect of a request about other
//!   cells.
//!
//! Either way the result says which happened, because "merged" and "merged, and I took over
//! something you made" are different outcomes.

use std::collections::BTreeMap;

use vietcell_core::addr::{CellAddr, RangeAddr};

/// Why a merge could not be recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeError {
    /// One cell is already as merged as it can be.
    SingleCell,
    /// Overlapping an existing area without containing it. Names them, because the caller has
    /// to tell the user which area is in the way.
    PartlyOverlaps { existing: Vec<RangeAddr> },
}

impl std::fmt::Display for MergeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SingleCell => f.write_str("a merge needs at least two cells"),
            Self::PartlyOverlaps { existing } => {
                let names: Vec<String> = existing.iter().map(|a| a.to_a1()).collect();
                write!(
                    f,
                    "this range partly overlaps {}, which would leave part of it unmerged",
                    names.join(", ")
                )
            }
        }
    }
}

impl std::error::Error for MergeError {}

/// What recording a merge did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Added {
    /// Nothing was in the way.
    New,
    /// Existing areas were entirely inside the new one and are now part of it.
    Absorbed { areas: Vec<RangeAddr> },
}

/// The merged areas of one sheet.
///
/// Keyed by the top-left corner as a row-then-column pair, which is both the natural identity
/// of an area and the index: a cell can only be inside an area whose top-left is at or before
/// it in that order, so a lookup walks the map up to that key instead of over every area.
///
/// A pair rather than a `CellAddr` because a `CellAddr` is fallible to build, and the top-left
/// of a range that already exists cannot fail. Keeping the key infallible means there is no
/// unreachable fallback branch to invent a value for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Merges {
    areas: BTreeMap<(u32, u32), RangeAddr>,
}

impl Merges {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a merge, absorbing or refusing by the documented rule.
    ///
    /// # Errors
    ///
    /// [`MergeError::SingleCell`] for a one-cell range, [`MergeError::PartlyOverlaps`] naming
    /// the areas that overlap without being contained.
    pub fn add(&mut self, area: RangeAddr) -> Result<Added, MergeError> {
        if area.is_single_cell() {
            return Err(MergeError::SingleCell);
        }
        let mut contained = Vec::new();
        let mut partial = Vec::new();
        for existing in self.areas.values().copied() {
            if !overlaps(area, existing) {
                continue;
            }
            if contains(area, existing) {
                contained.push(existing);
            } else {
                partial.push(existing);
            }
        }
        if !partial.is_empty() {
            // Refused before anything is written: a failed merge must leave the sheet alone.
            return Err(MergeError::PartlyOverlaps { existing: partial });
        }
        for existing in &contained {
            self.areas.remove(&top_left(*existing));
        }
        self.areas.insert(top_left(area), area);
        if contained.is_empty() {
            Ok(Added::New)
        } else {
            Ok(Added::Absorbed { areas: contained })
        }
    }

    /// The area covering this cell, if any.
    ///
    /// Only areas whose top-left is at or before the cell can cover it, so the walk stops
    /// there rather than reading every area on the sheet.
    pub fn containing(&self, cell: CellAddr) -> Option<RangeAddr> {
        self.areas
            .range(..=(cell.row(), cell.column()))
            .rev()
            .map(|(_, area)| *area)
            .find(|area| area.contains(cell))
    }

    /// Remove the area covering this cell, returning it.
    pub fn remove_containing(&mut self, cell: CellAddr) -> Option<RangeAddr> {
        let area = self.containing(cell)?;
        self.areas.remove(&top_left(area));
        Some(area)
    }

    /// Record an area without applying the rule, for a file that already holds it.
    ///
    /// A reader has no user to report to and no request to refuse: the file says what it says,
    /// and an area that overlaps one already read is dropped rather than failing the whole
    /// open. The count of dropped areas is returned so the caller can warn.
    pub fn insert_from_file(&mut self, area: RangeAddr) -> bool {
        if area.is_single_cell() || self.areas.values().any(|e| overlaps(area, *e)) {
            return false;
        }
        self.areas.insert(top_left(area), area);
        true
    }

    pub fn areas(&self) -> impl Iterator<Item = RangeAddr> + '_ {
        self.areas.values().copied()
    }

    pub fn len(&self) -> usize {
        self.areas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.areas.is_empty()
    }
}

fn top_left(area: RangeAddr) -> (u32, u32) {
    (area.top_row(), area.left_column())
}

fn overlaps(a: RangeAddr, b: RangeAddr) -> bool {
    a.left_column() <= b.right_column()
        && b.left_column() <= a.right_column()
        && a.top_row() <= b.bottom_row()
        && b.top_row() <= a.bottom_row()
}

fn contains(outer: RangeAddr, inner: RangeAddr) -> bool {
    outer.left_column() <= inner.left_column()
        && outer.right_column() >= inner.right_column()
        && outer.top_row() <= inner.top_row()
        && outer.bottom_row() >= inner.bottom_row()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(text: &str) -> RangeAddr {
        RangeAddr::parse_a1(text).expect("a range")
    }

    fn cell(text: &str) -> CellAddr {
        text.parse().expect("a cell")
    }

    /// Task 1.1's first clause: one record is stored with no per-cell flag.
    #[test]
    fn a_merge_is_one_record_however_many_cells_it_covers() {
        let mut merges = Merges::new();
        assert_eq!(merges.add(range("A1:D4")), Ok(Added::New));
        assert_eq!(
            merges.len(),
            1,
            "sixteen cells, one record: a flag per cell would have sixteen things to keep in \
             agreement the first time a row is inserted",
        );
        assert_eq!(merges.areas().collect::<Vec<_>>(), vec![range("A1:D4")]);

        // Every covered cell resolves to the same single record.
        for name in ["A1", "B2", "D4", "C1"] {
            assert_eq!(
                merges.containing(cell(name)),
                Some(range("A1:D4")),
                "{name} is inside the area",
            );
        }
        assert_eq!(merges.containing(cell("E1")), None);
        assert_eq!(merges.containing(cell("A5")), None);
    }

    /// Task 1.1's second clause: an overlapping merge applies the documented rule reporting
    /// which.
    #[test]
    fn full_containment_absorbs_and_partial_overlap_is_refused() {
        let mut merges = Merges::new();
        merges.add(range("B2:C3")).expect("the first merge");

        // Contained entirely: absorbed, and the result says so.
        let mut wider = merges.clone();
        assert_eq!(
            wider.add(range("A1:D4")),
            Ok(Added::Absorbed {
                areas: vec![range("B2:C3")]
            }),
            "nothing that was merged stops being merged, so the area simply grows -- and the \
             result reports that it took something over",
        );
        assert_eq!(wider.len(), 1, "the absorbed area is gone, not kept beside");

        // Partly overlapping: refused, naming what is in the way.
        let mut clashing = merges.clone();
        let error = clashing
            .add(range("C3:D4"))
            .expect_err("a partial overlap is refused");
        assert_eq!(
            error,
            MergeError::PartlyOverlaps {
                existing: vec![range("B2:C3")]
            },
        );
        assert!(
            error.to_string().contains("B2:C3"),
            "the caller has to be able to tell the user which area is in the way: {error}",
        );
        assert_eq!(
            clashing, merges,
            "a refused merge must leave the sheet exactly as it was",
        );
    }

    /// Task 1.1's third clause: a one-cell merge is refused.
    #[test]
    fn one_cell_cannot_be_merged() {
        let mut merges = Merges::new();
        assert_eq!(merges.add(range("A1:A1")), Err(MergeError::SingleCell));
        assert_eq!(merges.add(range("B7")), Err(MergeError::SingleCell));
        assert!(merges.is_empty(), "and nothing is recorded");
        assert!(
            MergeError::SingleCell.to_string().contains("two cells"),
            "the message says what would be enough",
        );
    }

    #[test]
    fn two_areas_that_do_not_touch_both_exist() {
        let mut merges = Merges::new();
        merges.add(range("A1:B2")).expect("first");
        assert_eq!(merges.add(range("C1:D2")), Ok(Added::New));
        assert_eq!(merges.add(range("A3:B4")), Ok(Added::New));
        assert_eq!(merges.len(), 3);
        assert_eq!(merges.containing(cell("C2")), Some(range("C1:D2")));
        assert_eq!(merges.containing(cell("A4")), Some(range("A3:B4")));
    }

    #[test]
    fn a_merge_absorbing_several_areas_names_all_of_them() {
        let mut merges = Merges::new();
        merges.add(range("A1:B2")).expect("first");
        merges.add(range("C1:D2")).expect("second");
        let added = merges.add(range("A1:E5")).expect("absorbs both");
        match added {
            Added::Absorbed { mut areas } => {
                areas.sort_by_key(|a| (a.top_row(), a.left_column()));
                assert_eq!(areas, vec![range("A1:B2"), range("C1:D2")]);
            }
            other => panic!("expected an absorption, got {other:?}"),
        }
        assert_eq!(merges.len(), 1);
    }

    #[test]
    fn unmerging_takes_the_area_that_covers_a_cell_wherever_in_it_the_cell_is() {
        let mut merges = Merges::new();
        merges.add(range("B2:D4")).expect("merged");
        assert_eq!(
            merges.remove_containing(cell("C3")),
            Some(range("B2:D4")),
            "a person clicks a cell inside the area, not necessarily its corner",
        );
        assert!(merges.is_empty());
        assert_eq!(
            merges.remove_containing(cell("C3")),
            None,
            "and unmerging what is not merged reports nothing rather than failing",
        );
    }

    #[test]
    fn a_file_may_hold_what_a_request_would_be_refused() {
        // A reader has no user to ask and no request to refuse. An overlapping area is dropped
        // so the rest of the workbook still opens.
        let mut merges = Merges::new();
        assert!(merges.insert_from_file(range("B2:C3")));
        assert!(
            !merges.insert_from_file(range("C3:D4")),
            "the overlapping area is dropped, and the caller is told so it can warn",
        );
        assert!(
            !merges.insert_from_file(range("A1")),
            "a one-cell area in a file is not a merge either",
        );
        assert_eq!(merges.len(), 1);
    }

    #[test]
    fn the_index_narrows_the_search_rather_than_reading_every_area() {
        // A thousand areas down the sheet, and a lookup near the top must not depend on them.
        let mut merges = Merges::new();
        for row in 1..=1000u32 {
            let top = row * 4;
            merges
                .add(range(&format!("A{top}:B{}", top + 1)))
                .expect("stacked areas");
        }
        assert_eq!(merges.len(), 1000);
        assert_eq!(merges.containing(cell("A4")), Some(range("A4:B5")));
        assert_eq!(merges.containing(cell("A6")), None, "between two areas");
        assert_eq!(merges.containing(cell("B4001")), Some(range("A4000:B4001")));
    }
}
