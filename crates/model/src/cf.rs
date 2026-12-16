//! Conditional formatting: what a rule is, which rule wins, and where the stopping is.
//!
//! Several rules can cover the same cell, and they are not alternatives: a rule that makes the
//! text red and a rule that fills the cell yellow both apply, and the cell ends up red on
//! yellow. Two rules that both set the fill are a conflict, and one of them has to win. So the
//! combination rule is per attribute, not per rule: **for each attribute, the
//! highest-priority rule that sets it wins, and a rule that says nothing about an attribute
//! leaves it to the rules below.**
//!
//! ## Priority is position
//!
//! The rules are kept in one ordered list, highest priority first, and a rule's priority *is*
//! its position. Excel stores a priority number per rule; a number can be duplicated or can
//! disagree with the order the rules are listed in, and then "which rule wins" has no answer
//! the user can see. A position cannot be duplicated, so the question always has one. Reordering
//! is moving a rule in the list, which is exactly what the user is asked to do in the interface.
//!
//! ## Stop if true
//!
//! A rule may say that if it matches, the rules below it do not apply at all. Its own effect
//! still does -- stopping is about what comes after, not about itself.

pub mod kinds;
pub mod visual;

use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    style::{Borders, Color, NumFmt, Underline},
};

/// What a conditional rule does to a cell it matches.
///
/// Every field is optional, and `None` means **this rule says nothing about that attribute**,
/// which is not the same as setting it to a default. A rule that only sets the fill must leave
/// a lower-priority rule's font colour alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effect {
    pub fill: Option<Color>,
    pub font_colour: Option<Color>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<Underline>,
    pub strike: Option<bool>,
    pub borders: Option<Borders>,
    pub num_fmt: Option<NumFmt>,
}

impl Effect {
    /// Whether this effect would change anything at all. A rule with nothing to do is allowed
    /// -- somebody is mid-way through authoring it -- but it must not count as having applied.
    pub fn is_empty(&self) -> bool {
        self.fill.is_none()
            && self.font_colour.is_none()
            && self.bold.is_none()
            && self.italic.is_none()
            && self.underline.is_none()
            && self.strike.is_none()
            && self.borders.is_none()
            && self.num_fmt.is_none()
    }

    /// Take from `lower` every attribute this effect says nothing about.
    ///
    /// Called with `lower` of lower priority than `self`, so what `self` already sets is never
    /// overwritten. This is the whole of the combination rule.
    fn take_gaps_from(&mut self, lower: &Effect) {
        if self.fill.is_none() {
            self.fill = lower.fill;
        }
        if self.font_colour.is_none() {
            self.font_colour = lower.font_colour;
        }
        if self.bold.is_none() {
            self.bold = lower.bold;
        }
        if self.italic.is_none() {
            self.italic = lower.italic;
        }
        if self.underline.is_none() {
            self.underline = lower.underline;
        }
        if self.strike.is_none() {
            self.strike = lower.strike;
        }
        if self.borders.is_none() {
            self.borders = lower.borders;
        }
        if self.num_fmt.is_none() {
            self.num_fmt = lower.num_fmt.clone();
        }
    }
}

/// One conditional formatting rule.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    /// Where the rule applies. Several ranges, because the interface lets a rule be extended
    /// to a second block without becoming a second rule.
    pub ranges: Vec<RangeAddr>,
    pub kind: RuleKind,
    pub effect: Effect,
    /// When this rule matches, the rules below it do not apply. Its own effect still does.
    pub stop_if_true: bool,
}

/// The kind of a CF rule: a condition-based rule or a visual overlay.
#[derive(Clone, Debug, PartialEq)]
pub enum RuleKind {
    /// A condition tested against each cell's value.
    Condition(crate::cf::kinds::Kind),
    /// A data bar overlay (no condition; applied to all covered cells).
    DataBar(crate::cf::visual::DataBar),
    /// A colour scale overlay.
    ColorScale(crate::cf::visual::ColorScale),
    /// An icon set overlay.
    IconSet(crate::cf::visual::IconSet),
}

impl RuleKind {
    pub fn estimated_bytes(&self) -> usize {
        match self {
            Self::Condition(k) => k.estimated_bytes(),
            Self::DataBar(_) => std::mem::size_of::<crate::cf::visual::DataBar>(),
            Self::ColorScale(cs) => {
                cs.points.len() * std::mem::size_of::<crate::cf::visual::ColorScalePoint>()
            }
            Self::IconSet(is) => {
                is.thresholds.len() * std::mem::size_of::<crate::cf::visual::IconThreshold>()
            }
        }
    }

    /// Whether this kind needs to see the other values in the range.
    pub fn needs_population(&self) -> bool {
        match self {
            Self::Condition(k) => k.needs_population(),
            _ => false,
        }
    }
}

impl Rule {
    /// Whether this rule covers a cell at all, which is asked before the rule is evaluated --
    /// evaluating a rule for a cell outside its ranges would be work for an answer nobody uses.
    pub fn covers(&self, cell: CellAddr) -> bool {
        self.ranges.iter().any(|range| {
            cell.row() >= range.top_row()
                && cell.row() <= range.bottom_row()
                && cell.column() >= range.left_column()
                && cell.column() <= range.right_column()
        })
    }

    /// Whether this rule is a visual overlay (data bar, colour scale, icon set).
    pub fn is_visual(&self) -> bool {
        !matches!(self.kind, RuleKind::Condition(_))
    }
}

/// Why a rule could not be placed where it was asked to go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderError {
    /// No rule is at that position.
    NoSuchRule { index: usize },
    /// The destination is past the end of the list.
    NoSuchPosition { index: usize },
}

impl std::fmt::Display for OrderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSuchRule { index } => write!(f, "there is no rule at position {index}"),
            Self::NoSuchPosition { index } => write!(f, "{index} is past the last rule"),
        }
    }
}

impl std::error::Error for OrderError {}

/// What the rules decided about one cell.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resolution {
    /// The attributes to draw the cell with, combined across every rule that matched.
    pub effect: Effect,
    /// The rules that matched, by position, highest priority first. This is what a headless
    /// listing reports, so somebody can see *why* a cell looks the way it does.
    pub applied: Vec<usize>,
    /// The position of the stop-if-true rule that halted the walk, if one did.
    pub stopped_at: Option<usize>,
}

/// The conditional formatting rules of a sheet, highest priority first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rules {
    ordered: Vec<Rule>,
}

impl Rules {
    /// Add a rule at the lowest priority, which is where a newly authored rule goes: it must
    /// not silently take precedence over rules that are already working.
    pub fn add(&mut self, rule: Rule) -> usize {
        self.ordered.push(rule);
        self.ordered.len().saturating_sub(1)
    }

    /// Add a rule at the highest priority.
    pub fn add_first(&mut self, rule: Rule) {
        self.ordered.insert(0, rule);
    }

    /// Move the rule at `from` to position `to`, shifting the rest.
    ///
    /// # Errors
    ///
    /// [`OrderError`] when either position names no rule.
    pub fn move_rule(&mut self, from: usize, to: usize) -> Result<(), OrderError> {
        if from >= self.ordered.len() {
            return Err(OrderError::NoSuchRule { index: from });
        }
        if to >= self.ordered.len() {
            return Err(OrderError::NoSuchPosition { index: to });
        }
        let rule = self.ordered.remove(from);
        self.ordered.insert(to, rule);
        Ok(())
    }

    /// Remove a rule, returning it so the caller can undo.
    pub fn remove(&mut self, index: usize) -> Option<Rule> {
        if index >= self.ordered.len() {
            return None;
        }
        Some(self.ordered.remove(index))
    }

    pub fn get(&self, index: usize) -> Option<&Rule> {
        self.ordered.get(index)
    }

    pub fn len(&self) -> usize {
        self.ordered.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ordered.is_empty()
    }

    /// Every rule with its position, highest priority first.
    pub fn iter(&self) -> impl Iterator<Item = (usize, &Rule)> + '_ {
        self.ordered.iter().enumerate()
    }

    /// Every rule, mutably -- for a structural edit (row/column insert or delete) to adjust each
    /// rule's `ranges` in place, the same way a table's or a chart's range is adjusted.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Rule> + '_ {
        self.ordered.iter_mut()
    }

    /// The rules covering a cell, in priority order.
    pub fn covering(&self, cell: CellAddr) -> impl Iterator<Item = (usize, &Rule)> + '_ {
        self.iter().filter(move |(_, rule)| rule.covers(cell))
    }

    /// Work out how a cell should look.
    ///
    /// `matched` answers whether a rule's condition holds; it is a closure because deciding
    /// that needs the cell's value, the values around it, and sometimes a formula evaluator,
    /// none of which belong in this module. It is called only for condition rules that cover
    /// the cell, and in priority order, so a stop-if-true rule saves the work below it.
    /// Visual overlay rules (data bars, colour scales, icon sets) are skipped by this resolver
    /// and handled separately by the rendering layer.
    pub fn resolve(
        &self,
        cell: CellAddr,
        mut matched: impl FnMut(usize, &Rule) -> bool,
    ) -> Resolution {
        let mut resolution = Resolution::default();
        for (index, rule) in self.covering(cell) {
            // Visual overlays are not condition rules; skip them here.
            if rule.is_visual() {
                continue;
            }
            if !matched(index, rule) {
                continue;
            }
            resolution.effect.take_gaps_from(&rule.effect);
            resolution.applied.push(index);
            if rule.stop_if_true {
                resolution.stopped_at = Some(index);
                break;
            }
        }
        resolution
    }

    /// What the rules cost, for the workbook's storage accounting.
    pub fn estimated_bytes(&self) -> usize {
        self.ordered
            .iter()
            .map(|rule| {
                std::mem::size_of::<Rule>()
                    + rule.ranges.len() * std::mem::size_of::<RangeAddr>()
                    + rule.kind.estimated_bytes()
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::kinds::Kind;
    use super::*;

    fn cell(row: u32, column: u32) -> CellAddr {
        CellAddr::new(row, column).expect("a cell inside the sheet")
    }

    fn range(text: &str) -> RangeAddr {
        text.parse().expect("a range")
    }

    fn rule(effect: Effect, stop_if_true: bool) -> Rule {
        Rule {
            ranges: vec![range("A1:C10")],
            kind: RuleKind::Condition(Kind::Blank { blank: true }),
            effect,
            stop_if_true,
        }
    }

    fn fill(colour: u32) -> Effect {
        Effect {
            fill: Some(Color::Rgb(colour)),
            ..Effect::default()
        }
    }

    fn bold() -> Effect {
        Effect {
            bold: Some(true),
            ..Effect::default()
        }
    }

    /// Two rules setting different attributes are not alternatives: both apply.
    #[test]
    fn two_rules_setting_different_attributes_combine() {
        let mut rules = Rules::default();
        rules.add(rule(fill(0xFFFF00), false));
        rules.add(rule(bold(), false));

        let resolved = rules.resolve(cell(1, 1), |_, _| true);
        assert_eq!(resolved.effect.fill, Some(Color::Rgb(0xFFFF00)));
        assert_eq!(resolved.effect.bold, Some(true));
        assert_eq!(resolved.applied, [0, 1], "both rules contributed");
    }

    /// Two rules setting the *same* attribute are a conflict, and the higher priority wins.
    #[test]
    fn two_rules_setting_the_same_attribute_resolve_by_priority() {
        let mut rules = Rules::default();
        rules.add(rule(fill(0xFF0000), false)); // position 0, higher priority
        rules.add(rule(fill(0x00FF00), false));

        let resolved = rules.resolve(cell(1, 1), |_, _| true);
        assert_eq!(
            resolved.effect.fill,
            Some(Color::Rgb(0xFF0000)),
            "the rule listed first wins the attribute both set",
        );

        // Moving the second rule to the front changes the answer, which is what reordering is
        // for: the user can see which rule wins and change it.
        rules.move_rule(1, 0).expect("both positions exist");
        let reordered = rules.resolve(cell(1, 1), |_, _| true);
        assert_eq!(reordered.effect.fill, Some(Color::Rgb(0x00FF00)));
    }

    /// A stop-if-true match applies its own effect and prevents every rule below it.
    #[test]
    fn a_stop_if_true_match_applies_itself_and_prevents_the_rules_below() {
        let mut rules = Rules::default();
        rules.add(rule(fill(0xFF0000), true));
        rules.add(rule(bold(), false));

        let resolved = rules.resolve(cell(1, 1), |_, _| true);
        assert_eq!(
            resolved.effect.fill,
            Some(Color::Rgb(0xFF0000)),
            "stopping is about what comes after, not about itself",
        );
        assert_eq!(
            resolved.effect.bold, None,
            "the rule below a stop-if-true match must not apply",
        );
        assert_eq!(resolved.applied, [0]);
        assert_eq!(resolved.stopped_at, Some(0));
    }

    /// Stopping only happens on a match. A stop-if-true rule that does not match stops nothing.
    #[test]
    fn a_stop_if_true_rule_that_does_not_match_stops_nothing() {
        let mut rules = Rules::default();
        rules.add(rule(fill(0xFF0000), true));
        rules.add(rule(bold(), false));

        let resolved = rules.resolve(cell(1, 1), |index, _| index != 0);
        assert_eq!(resolved.effect.fill, None);
        assert_eq!(resolved.effect.bold, Some(true));
        assert_eq!(resolved.stopped_at, None);
    }

    /// A rule is only asked about the cells it covers, and a cell outside every range comes
    /// back with nothing rather than with a default appearance.
    #[test]
    fn a_cell_outside_every_range_is_not_evaluated_and_resolves_to_nothing() {
        let mut rules = Rules::default();
        rules.add(rule(fill(0xFF0000), false));

        let mut asked = Vec::new();
        let resolved = rules.resolve(cell(50, 50), |index, _| {
            asked.push(index);
            true
        });
        assert!(asked.is_empty(), "a rule outside the cell was evaluated");
        assert!(resolved.effect.is_empty());
        assert!(resolved.applied.is_empty());
    }

    /// Work below a stop is not done at all, not merely discarded: evaluating a rank or average
    /// rule means reading a whole range, and a stop is how the user avoids paying for it.
    #[test]
    fn the_rules_below_a_stop_are_never_evaluated() {
        let mut rules = Rules::default();
        rules.add(rule(fill(0xFF0000), true));
        rules.add(rule(bold(), false));
        rules.add(rule(bold(), false));

        let mut asked = Vec::new();
        rules.resolve(cell(1, 1), |index, _| {
            asked.push(index);
            true
        });
        assert_eq!(asked, [0], "a rule below the stop was still evaluated");
    }

    /// A rule may cover two separate blocks, and a caller gathering the values a rank or
    /// average rule needs has to know which blocks to read. It reads them from the rule, and
    /// the shift a formula rule needs is measured from the first of them -- so both questions
    /// are answerable from the rule alone, without the resolver handing anything down.
    #[test]
    fn a_rule_over_two_blocks_says_which_blocks_and_which_one_the_shift_is_from() {
        let mut rules = Rules::default();
        rules.add(Rule {
            ranges: vec![range("A1:A5"), range("C1:C5")],
            kind: RuleKind::Condition(Kind::Rank {
                from_top: true,
                count: 2,
                percent: false,
            }),
            effect: fill(0xFF0000),
            stop_if_true: false,
        });
        let rule = rules.get(0).expect("the rule was added");

        assert_eq!(
            rule.ranges.len(),
            2,
            "both blocks are readable from the rule"
        );
        assert!(rule.kind.needs_population(), "and it says it needs them");
        assert!(
            rule.covers(cell(3, 3)) && rule.covers(cell(3, 1)),
            "a cell in either block is covered",
        );
        assert!(
            !rule.covers(cell(3, 2)),
            "a cell between the blocks is not covered",
        );

        let origin = rule.ranges.first().copied().expect("a first range");
        assert_eq!(
            super::kinds::shift(cell(3, 3), origin),
            (2, 2),
            "the shift is measured from the first block, wherever the cell is",
        );
    }

    /// A newly added rule must not silently outrank rules that are already working.
    #[test]
    fn a_new_rule_arrives_at_the_lowest_priority() {
        let mut rules = Rules::default();
        rules.add(rule(fill(0xFF0000), false));
        let added = rules.add(rule(fill(0x00FF00), false));
        assert_eq!(added, 1);

        let resolved = rules.resolve(cell(1, 1), |_, _| true);
        assert_eq!(resolved.effect.fill, Some(Color::Rgb(0xFF0000)));
    }

    #[test]
    fn moving_a_rule_to_a_position_that_does_not_exist_changes_nothing() {
        let mut rules = Rules::default();
        rules.add(rule(fill(0xFF0000), false));
        let before = rules.clone();

        assert_eq!(
            rules.move_rule(0, 9),
            Err(OrderError::NoSuchPosition { index: 9 }),
        );
        assert_eq!(
            rules.move_rule(9, 0),
            Err(OrderError::NoSuchRule { index: 9 }),
        );
        assert_eq!(rules, before, "a refused move left the list changed");
    }

    #[test]
    fn a_removed_rule_comes_back_so_the_removal_can_be_undone() {
        let mut rules = Rules::default();
        let effect = fill(0xFF0000);
        rules.add(rule(effect.clone(), false));
        let removed = rules.remove(0).expect("the rule was there");
        assert_eq!(removed.effect, effect);
        assert!(rules.is_empty());
        assert_eq!(rules.remove(0), None);
    }

    /// An effect that sets nothing is allowed -- a rule half-authored -- but it must not look
    /// like an appearance.
    #[test]
    fn an_effect_that_sets_nothing_is_empty() {
        assert!(Effect::default().is_empty());
        assert!(!fill(0).is_empty());
        assert!(
            !Effect {
                num_fmt: Some(NumFmt::new("0.00")),
                ..Effect::default()
            }
            .is_empty()
        );
    }
}
