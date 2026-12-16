//! Outline groups: collapsible row and column groupings.
//!
//! Excel supports up to 8 nesting levels.  VietCell enforces the same limit because files
//! exchange with Excel and because a UI that shows more than 8 depth indicators has never
//! shipped anywhere.
//!
//! A group spans `start..=end` on one axis.  Collapsing it hides the spanned lines (by
//! filter-equivalent, so a hand-hide inside survives a re-expand).  Collapsing a group that
//! contains an already-hidden-by-hand line leaves that line hidden after the group is later
//! expanded again.

use crate::lines::Hidden;
use std::collections::BTreeMap;

/// Maximum outline nesting depth, matching Excel's limit.
pub const MAX_DEPTH: u8 = 8;

/// One outline group on one axis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineGroup {
    /// First line index in the group (inclusive).
    pub start: u32,
    /// Last line index in the group (inclusive).
    pub end: u32,
    /// Whether the group is currently collapsed.
    pub collapsed: bool,
}

/// Why a group operation could not be carried out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutlineError {
    /// Adding the group would exceed the depth limit.
    TooDeep,
    /// The start line is after the end line.
    InvalidRange,
    /// No group starts at that line.
    NoSuchGroup { start: u32 },
}

impl std::fmt::Display for OutlineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooDeep => write!(
                f,
                "Outline groups cannot exceed {} levels of nesting",
                MAX_DEPTH
            ),
            Self::InvalidRange => f.write_str("Group start must be before or equal to group end"),
            Self::NoSuchGroup { start } => write!(f, "No outline group starts at line {start}"),
        }
    }
}

impl std::error::Error for OutlineError {}

/// All outline groups on one axis (rows or columns), plus the axis itself for hiding/showing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutlineAxis {
    /// Groups ordered by `(start, end)`.
    groups: BTreeMap<(u32, u32), OutlineGroup>,
}

impl OutlineAxis {
    /// Current maximum nesting depth.
    ///
    /// A single non-overlapping group has depth 1.  Two groups where one fully contains the
    /// other have depth 2.
    pub fn max_depth(&self) -> u8 {
        // For each start position, count how many groups contain it.
        let starts: Vec<u32> = self.groups.keys().map(|(start, _)| *start).collect();
        starts
            .iter()
            .map(|start| {
                self.groups
                    .values()
                    .filter(|g| g.start <= *start && g.end >= *start)
                    .count()
                    .min(usize::from(u8::MAX)) as u8
            })
            .max()
            .unwrap_or(0)
    }

    /// Nesting depth of the group spanning `start..=end` (how many groups contain it, including itself).
    pub fn group_depth(&self, start: u32, end: u32) -> u8 {
        self.groups
            .values()
            .filter(|g| g.start <= start && g.end >= end)
            .count()
            .min(usize::from(u8::MAX)) as u8
    }

    /// Whether `line` is contained in any currently collapsed group on this axis.
    pub fn is_hidden_by_collapsed_group(&self, line: u32) -> bool {
        self.groups
            .values()
            .any(|g| g.collapsed && g.start <= line && line <= g.end)
    }

    /// Add a group.  Adding the exact same `(start, end)` span is idempotent.
    ///
    /// # Errors
    /// [`OutlineError::InvalidRange`] when start > end.
    /// [`OutlineError::TooDeep`] when adding the group would push any line past depth 8.
    pub fn add(&mut self, start: u32, end: u32) -> Result<(), OutlineError> {
        if start > end {
            return Err(OutlineError::InvalidRange);
        }
        if self.groups.contains_key(&(start, end)) {
            return Ok(());
        }
        let new_group = OutlineGroup {
            start,
            end,
            collapsed: false,
        };
        let mut probe = self.groups.clone();
        probe.insert((start, end), new_group.clone());
        let depth = probe
            .keys()
            .map(|(s, _)| {
                probe
                    .values()
                    .filter(|g| g.start <= *s && g.end >= *s)
                    .count()
            })
            .max()
            .unwrap_or(0);
        if depth > usize::from(MAX_DEPTH) {
            return Err(OutlineError::TooDeep);
        }
        self.groups.insert((start, end), new_group);
        Ok(())
    }

    /// Remove the first group that starts at `start`.
    ///
    /// # Errors
    /// [`OutlineError::NoSuchGroup`] when no group starts at `start`.
    pub fn remove(&mut self, start: u32) -> Result<OutlineGroup, OutlineError> {
        let key = self
            .groups
            .keys()
            .copied()
            .find(|(s, _)| *s == start)
            .ok_or(OutlineError::NoSuchGroup { start })?;
        self.groups
            .remove(&key)
            .ok_or(OutlineError::NoSuchGroup { start })
    }

    /// Remove the exact group spanning `start..=end`.
    ///
    /// # Errors
    /// [`OutlineError::NoSuchGroup`] when no such group exists.
    pub fn remove_range(&mut self, start: u32, end: u32) -> Result<OutlineGroup, OutlineError> {
        self.groups
            .remove(&(start, end))
            .ok_or(OutlineError::NoSuchGroup { start })
    }

    /// Collapse the first group starting at `start`, hiding its lines via the axis.
    pub fn collapse(
        &mut self,
        start: u32,
        axis: &mut crate::lines::Axis,
    ) -> Result<(), OutlineError> {
        let key = self
            .groups
            .keys()
            .copied()
            .find(|(s, _)| *s == start)
            .ok_or(OutlineError::NoSuchGroup { start })?;
        self.collapse_range(key.0, key.1, axis)
    }

    /// Collapse the exact group spanning `start..=end`, hiding its lines via the axis.
    pub fn collapse_range(
        &mut self,
        start: u32,
        end: u32,
        axis: &mut crate::lines::Axis,
    ) -> Result<(), OutlineError> {
        let group = self
            .groups
            .get_mut(&(start, end))
            .ok_or(OutlineError::NoSuchGroup { start })?;
        group.collapsed = true;
        let (s, e) = (group.start, group.end);
        for line in s..=e {
            // ByFilter: clearing the group hides these.  A hand-hide inside the group is
            // preserved by the ByHand/ByFilter priority rules in Axis::hide.
            axis.hide(line, Hidden::ByFilter);
        }
        Ok(())
    }

    /// Expand the first group starting at `start`, revealing its lines (unless hand-hidden or
    /// still inside a collapsed inner group).
    pub fn expand(
        &mut self,
        start: u32,
        axis: &mut crate::lines::Axis,
    ) -> Result<(), OutlineError> {
        let key = self
            .groups
            .keys()
            .copied()
            .find(|(s, _)| *s == start)
            .ok_or(OutlineError::NoSuchGroup { start })?;
        self.expand_range(key.0, key.1, axis)
    }

    /// Expand the exact group spanning `start..=end`, revealing its lines unless hand-hidden or
    /// still hidden by an independently collapsed inner group.
    pub fn expand_range(
        &mut self,
        start: u32,
        end: u32,
        axis: &mut crate::lines::Axis,
    ) -> Result<(), OutlineError> {
        let (s, e) = {
            let group = self
                .groups
                .get_mut(&(start, end))
                .ok_or(OutlineError::NoSuchGroup { start })?;
            group.collapsed = false;
            (group.start, group.end)
        };
        for line in s..=e {
            if axis.get(line).hidden == Hidden::ByFilter && !self.is_hidden_by_collapsed_group(line)
            {
                axis.show(line);
            }
        }
        Ok(())
    }

    /// Update the collapsed flag of an existing group without changing line visibility directly.
    pub fn set_collapsed(
        &mut self,
        start: u32,
        end: u32,
        collapsed: bool,
    ) -> Result<(), OutlineError> {
        let group = self
            .groups
            .get_mut(&(start, end))
            .ok_or(OutlineError::NoSuchGroup { start })?;
        group.collapsed = collapsed;
        Ok(())
    }

    /// Remove all groups on this axis.
    pub fn clear(&mut self) {
        self.groups.clear();
    }

    /// All groups, ordered by `(start, end)`.
    pub fn iter(&self) -> impl Iterator<Item = &OutlineGroup> {
        self.groups.values()
    }

    pub fn len(&self) -> usize {
        self.groups.len()
    }

    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }
}

/// Row and column outline groups stored on a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Outlines {
    pub rows: OutlineAxis,
    pub cols: OutlineAxis,
    pub summary_below: bool,
    pub summary_right: bool,
}

impl Default for Outlines {
    fn default() -> Self {
        Self {
            rows: OutlineAxis::default(),
            cols: OutlineAxis::default(),
            summary_below: true,
            summary_right: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Axis;

    #[test]
    fn add_group_and_query_depth() {
        let mut axis = OutlineAxis::default();
        axis.add(1, 5).expect("first group");
        assert_eq!(axis.max_depth(), 1);
        axis.add(2, 4).expect("nested group");
        assert_eq!(axis.max_depth(), 2);
    }

    #[test]
    fn too_deep_is_refused() {
        let mut oa = OutlineAxis::default();
        // Build 8 nesting levels by making each group one line wider.
        for i in 0..8u32 {
            oa.add(i, 10).expect("within limit");
        }
        assert_eq!(oa.max_depth(), 8);
        // Level 9 must be refused.
        assert_eq!(oa.add(0, 11), Err(OutlineError::TooDeep));
    }

    #[test]
    fn invalid_range_is_refused() {
        let mut oa = OutlineAxis::default();
        assert_eq!(oa.add(5, 3), Err(OutlineError::InvalidRange));
    }

    #[test]
    fn collapse_hides_lines_by_filter() {
        let mut oa = OutlineAxis::default();
        oa.add(2, 4).expect("group");
        let mut ax = Axis::default();
        oa.collapse(2, &mut ax).expect("collapse");
        for line in 2..=4 {
            assert!(ax.is_hidden(line), "line {line} should be hidden");
        }
    }

    /// Collapsing a group containing an already-hand-hidden row leaves that row hidden after expand.
    #[test]
    fn collapse_then_expand_respects_hand_hides() {
        let mut oa = OutlineAxis::default();
        oa.add(2, 4).expect("group");
        let mut ax = Axis::default();
        ax.hide(3, crate::lines::Hidden::ByHand);
        oa.collapse(2, &mut ax).expect("collapse");
        oa.expand(2, &mut ax).expect("expand");
        assert!(!ax.is_hidden(2), "line 2 should be visible");
        assert!(ax.is_hidden(3), "hand-hidden line must stay hidden");
        assert!(!ax.is_hidden(4), "line 4 should be visible");
    }

    #[test]
    fn remove_group() {
        let mut oa = OutlineAxis::default();
        oa.add(1, 5).expect("add");
        let removed = oa.remove(1).expect("remove");
        assert_eq!(removed.start, 1);
        assert!(oa.is_empty());
    }
}
