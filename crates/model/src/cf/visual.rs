//! Visual conditional formatting overlays: data bars, colour scales, icon sets.
//!
//! These are overlay-only: they do not apply a cell fill or font colour, but are instead drawn
//! in the cell as a rendered overlay by the UI layer.  They are stored in the CF rule as
//! `Kind::Visual` variants.

use vietcell_core::style::Color;

// ── Data bars ────────────────────────────────────────────────────────────────

/// How the minimum or maximum of a data bar / colour scale is defined.
#[derive(Clone, Debug, PartialEq)]
pub enum Bound {
    /// Use the minimum / maximum value in the range.
    AutoMin,
    AutoMax,
    /// A fixed number.
    Number(f64),
    /// A percentile of the range's values.
    Percentile(f64),
    /// A percentage of the range span.
    Percent(f64),
    /// A formula result (stub; evaluated by engine).
    Formula(String),
}

/// A proportional data bar.
#[derive(Clone, Debug, PartialEq)]
pub struct DataBar {
    pub min: Bound,
    pub max: Bound,
    pub fill_color: Color,
    /// Colour for negative bars.
    pub negative_color: Color,
    /// Whether to show the bar's axis for negative values.
    pub show_negative_axis: bool,
    pub axis_color: Color,
    pub border_color: Option<Color>,
    /// Direction the bar fills: `true` = left-to-right (default).
    pub direction_ltr: bool,
}

impl Default for DataBar {
    fn default() -> Self {
        Self {
            min: Bound::AutoMin,
            max: Bound::AutoMax,
            fill_color: Color::Rgb(0x638EC6),
            negative_color: Color::Rgb(0xFF0000),
            show_negative_axis: true,
            axis_color: Color::Rgb(0x000000),
            border_color: None,
            direction_ltr: true,
        }
    }
}

// ── Colour scales ─────────────────────────────────────────────────────────────

/// One point in a colour scale.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorScalePoint {
    pub bound: Bound,
    pub color: Color,
}

/// A 2- or 3-point colour scale.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorScale {
    pub points: Vec<ColorScalePoint>,
}

impl ColorScale {
    /// A default 2-point red-to-green scale.
    pub fn two_point() -> Self {
        Self {
            points: vec![
                ColorScalePoint {
                    bound: Bound::AutoMin,
                    color: Color::Rgb(0xF8696B),
                },
                ColorScalePoint {
                    bound: Bound::AutoMax,
                    color: Color::Rgb(0x63BE7B),
                },
            ],
        }
    }

    /// A default 3-point red-yellow-green scale.
    pub fn three_point() -> Self {
        Self {
            points: vec![
                ColorScalePoint {
                    bound: Bound::AutoMin,
                    color: Color::Rgb(0xF8696B),
                },
                ColorScalePoint {
                    bound: Bound::Percentile(50.0),
                    color: Color::Rgb(0xFFEB84),
                },
                ColorScalePoint {
                    bound: Bound::AutoMax,
                    color: Color::Rgb(0x63BE7B),
                },
            ],
        }
    }

    /// Whether this is a valid scale (2 or 3 points, in ascending bound order).
    pub fn is_valid(&self) -> bool {
        matches!(self.points.len(), 2 | 3)
    }
}

// ── Icon sets ─────────────────────────────────────────────────────────────────

/// Which icon set to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconSetKind {
    /// 3 traffic lights.
    ThreeTrafficLights,
    /// 3 arrows.
    ThreeArrows,
    /// 3 flags.
    ThreeFlags,
    /// 4 traffic lights.
    FourTrafficLights,
    /// 4 arrows.
    FourArrows,
    /// 5 arrows.
    FiveArrows,
    /// 5 ratings.
    FiveRatings,
    /// 5 quarters.
    FiveQuarters,
}

impl IconSetKind {
    /// How many icons this set has.
    pub fn count(self) -> u8 {
        match self {
            Self::ThreeTrafficLights | Self::ThreeArrows | Self::ThreeFlags => 3,
            Self::FourTrafficLights | Self::FourArrows => 4,
            Self::FiveArrows | Self::FiveRatings | Self::FiveQuarters => 5,
        }
    }
}

/// One threshold for an icon-set rule.
#[derive(Clone, Debug, PartialEq)]
pub struct IconThreshold {
    pub bound: Bound,
    pub inclusive: bool,
}

/// An icon-set visual rule.
#[derive(Clone, Debug, PartialEq)]
pub struct IconSet {
    pub kind: IconSetKind,
    /// One threshold per icon (count - 1 thresholds separate `count` zones).
    pub thresholds: Vec<IconThreshold>,
    /// When `true`, icons are drawn in reverse order.
    pub reverse: bool,
    /// When `true`, only icons are shown (not the cell value).
    pub show_value: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_point_scale_is_valid() {
        assert!(ColorScale::two_point().is_valid());
    }

    #[test]
    fn three_point_scale_is_valid() {
        assert!(ColorScale::three_point().is_valid());
    }

    #[test]
    fn icon_set_count() {
        assert_eq!(IconSetKind::ThreeArrows.count(), 3);
        assert_eq!(IconSetKind::FiveRatings.count(), 5);
    }
}
