// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ArtCraft Team and the GridCraft contributors
// Adapted from GridCraft 0f2589bfef85b5a6abb4feef6ec3ce2831215e40 model/src/sheet.rs.
// Full permission notice: third_party/gridcraft/LICENSE-MIT.
//! Sparse axis prefix sums; this utility uses zero-based line indices.
use super::LineInfo;
use std::collections::BTreeMap;
/// Prefix sums over the custom-sized lines of an axis: O(log n) position ↔ line lookups even
/// when every row has an explicit height (common in imported files).
#[derive(Clone, Debug, Default)]
pub struct LineIndex {
    default: f64,
    max: u32,
    /// (line, start position of that line, its size), sorted by line.
    lines: Vec<(u32, f64, f64)>,
}

impl LineIndex {
    pub fn new(custom: &BTreeMap<u32, LineInfo>, default: f32, max: u32) -> LineIndex {
        let default = default as f64;
        let mut lines = Vec::with_capacity(custom.len());
        let mut pos = 0.0;
        let mut prev = 0u32;
        for (&line, info) in custom.iter().filter(|(line, _)| **line < max) {
            pos += (line - prev) as f64 * default;
            // A negative size (only a malformed file has one) counts as zero, so positions only
            // grow and the searches below stay valid.
            let size = if info.hidden.is_hidden() {
                0.0
            } else {
                info.size.map_or(default, |s| s as f64).max(0.0)
            };
            lines.push((line, pos, size));
            pos += size;
            prev = line + 1;
        }
        LineIndex {
            default,
            max,
            lines,
        }
    }
    /// Start position of `line`.
    pub fn start(&self, line: u32) -> f64 {
        match self.lines.binary_search_by(|e| e.0.cmp(&line)) {
            Ok(i) => self.lines.get(i).map_or(0.0, |e| e.1),
            Err(0) => line as f64 * self.default,
            Err(i) => match self.lines.get(i - 1) {
                Some(&(l, p, s)) => p + s + (line - l - 1) as f64 * self.default,
                None => line as f64 * self.default,
            },
        }
    }
    /// The first line at or after `line` (and before the axis end) with a size above zero, or
    /// `None` when every line from there on is hidden or zero-sized. O(log n): a run of hidden
    /// lines all start where the next shown line starts, so one search steps over the whole run.
    pub fn next_visible(&self, line: u32) -> Option<u32> {
        if line >= self.max {
            return None;
        }
        let i = self.lines.partition_point(|e| e.0 < line);
        let custom = self.lines.get(i).is_some_and(|e| e.0 == line);
        if !custom && self.default > 0.0 {
            return Some(line);
        }
        // Every line from `line` up to the answer is zero-sized, so they all start at `p`; the
        // last custom line starting at `p` either has a size (the answer) or is the end of the run.
        let p = self.start(line);
        let k = self.lines.partition_point(|e| e.1 <= p);
        let &(last, _, size) = self.lines.get(k.checked_sub(1)?)?;
        if last < line {
            return None;
        }
        if size > 0.0 {
            return Some(last).filter(|l| *l < self.max);
        }
        // The line after the run has no custom line (a custom one would start at `p` too and be
        // part of the run): it is shown when the default size is.
        let next = last.checked_add(1).filter(|n| *n < self.max)?;
        (self.default > 0.0).then_some(next)
    }
    /// The lines from `first` to `last` (inclusive) with a size above zero, in order. Runs of
    /// hidden lines cost one O(log n) step each, not one per line.
    pub fn visible(&self, first: u32, last: u32) -> impl Iterator<Item = u32> + '_ {
        let mut next = self.next_visible(first);
        std::iter::from_fn(move || {
            let line = next.filter(|l| *l <= last)?;
            next = line.checked_add(1).and_then(|n| self.next_visible(n));
            Some(line)
        })
    }
    /// The line containing `pos`.
    pub fn at(&self, pos: f64) -> u32 {
        if pos <= 0.0 {
            return 0;
        }
        // Last custom line starting at or before pos.
        let i = self.lines.partition_point(|e| e.1 <= pos);
        let (base_line, base_pos) = match i.checked_sub(1).and_then(|k| self.lines.get(k)) {
            Some(&(l, p, s)) => {
                if pos < p + s {
                    return l.min(self.max.saturating_sub(1));
                }
                (l + 1, p + s)
            }
            None => (0, 0.0),
        };
        if self.default <= 0.0 {
            return base_line.min(self.max.saturating_sub(1));
        }
        let k = ((pos - base_pos) / self.default).floor();
        let r = base_line as f64 + k;
        if r >= self.max as f64 {
            self.max.saturating_sub(1)
        } else {
            r as u32
        }
    }
    /// Last positive-size line at or before the given zero-based line.
    pub fn previous_visible(&self, line: u32) -> Option<u32> {
        if self.max == 0 {
            return None;
        }
        let line = line.min(self.max - 1);
        let end = self.start(line + 1);
        if end <= 0.0 {
            return None;
        }
        let found = self.at(end.next_down());
        (found <= line && self.start(found + 1) > self.start(found)).then_some(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::Hidden;
    #[test]
    fn sparse_positions_and_inverse_agree_with_a_linear_reference() {
        let mut custom = BTreeMap::new();
        for line in 0..250u32 {
            if line % 3 == 0 {
                custom.insert(
                    line,
                    LineInfo {
                        size: Some((line % 17) as f32),
                        hidden: if line % 5 == 0 {
                            Hidden::ByHand
                        } else {
                            Hidden::No
                        },
                        default_style: None,
                    },
                );
            }
        }
        let index = LineIndex::new(&custom, 20.0, 250);
        let mut position = 0.0;
        let mut visible = Vec::new();
        for line in 0..250 {
            let size = f64::from(custom.get(&line).copied().unwrap_or_default().drawn(20.0));
            assert_eq!(index.start(line), position);
            if size > 0.0 {
                visible.push(line);
                assert_eq!(index.at(position + size / 2.0), line);
                assert_eq!(index.previous_visible(line), Some(line));
            }
            position += size;
        }
        assert_eq!(index.start(250), position);
        assert_eq!(index.visible(0, 249).collect::<Vec<_>>(), visible);
        assert!(LineIndex::default().next_visible(0).is_none());
        assert!(LineIndex::default().previous_visible(0).is_none());
    }
    #[test]
    fn hidden_runs_skip_to_visible_lines_in_both_directions() {
        let custom = (1..10000)
            .map(|line| {
                (
                    line,
                    LineInfo {
                        size: None,
                        hidden: Hidden::ByFilter,
                        default_style: None,
                    },
                )
            })
            .collect();
        let index = LineIndex::new(&custom, 20.0, 20000);
        assert_eq!(index.next_visible(1), Some(10000));
        assert_eq!(index.previous_visible(9999), Some(0));
        assert_eq!(
            index.visible(1, 10002).collect::<Vec<_>>(),
            vec![10000, 10001, 10002]
        );
    }
}
