//! Conditional formatting written as Excel's own `<conditionalFormatting>` rules, so Excel and
//! other spreadsheet programs show the same highlights, scales, bars and icons.

use rust_xlsxwriter::{
    Color, ConditionalFormat2ColorScale, ConditionalFormat3ColorScale, ConditionalFormatAverage,
    ConditionalFormatAverageRule, ConditionalFormatBlank, ConditionalFormatCell,
    ConditionalFormatCellRule, ConditionalFormatDataBar, ConditionalFormatDuplicate,
    ConditionalFormatError, ConditionalFormatFormula, ConditionalFormatIconSet,
    ConditionalFormatIconType, ConditionalFormatText, ConditionalFormatTextRule,
    ConditionalFormatTop, ConditionalFormatTopRule, Format, Worksheet,
};

use crate::{Error, FileCfOp, FileCfTest, FileConditional};

fn rgb([r, g, b]: [u8; 3]) -> Color {
    Color::RGB((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
}

fn format(rule: &FileConditional) -> Format {
    let mut f = Format::new();
    if let Some(fill) = rule.fill {
        f = f.set_background_color(rgb(fill));
    }
    if let Some(font) = rule.font {
        f = f.set_font_color(rgb(font));
    }
    if rule.bold {
        f = f.set_bold();
    }
    if rule.italic {
        f = f.set_italic();
    }
    f
}

fn corrupt(e: impl std::fmt::Display) -> Error {
    Error::Corrupt(e.to_string())
}

pub(crate) fn write(out: &mut Worksheet, rules: &[FileConditional]) -> Result<(), Error> {
    for rule in rules {
        let Some(first) = rule.ranges.first() else {
            continue;
        };
        let (r0, c0, r1, c1) = (
            first.top_row() - 1,
            (first.left_column() - 1) as u16,
            first.bottom_row() - 1,
            (first.right_column() - 1) as u16,
        );
        let multi = rule
            .ranges
            .iter()
            .map(|r| r.to_a1())
            .collect::<Vec<_>>()
            .join(" ");
        let fmt = format(rule);
        macro_rules! add {
            ($cf:expr) => {{
                let cf = $cf
                    .set_multi_range(multi.clone())
                    .set_stop_if_true(rule.stop);
                out.add_conditional_format(r0, c0, r1, c1, &cf)
                    .map_err(corrupt)?;
            }};
        }
        match &rule.test {
            FileCfTest::Cell { op, first, second } => {
                let second = second.as_deref().unwrap_or(first);
                macro_rules! cell_rule {
                    ($a:expr, $b:expr) => {{
                        let (a, b) = ($a, $b);
                        let cell_rule = match op {
                            FileCfOp::Greater => ConditionalFormatCellRule::GreaterThan(a),
                            FileCfOp::GreaterOrEqual => {
                                ConditionalFormatCellRule::GreaterThanOrEqualTo(a)
                            }
                            FileCfOp::Less => ConditionalFormatCellRule::LessThan(a),
                            FileCfOp::LessOrEqual => {
                                ConditionalFormatCellRule::LessThanOrEqualTo(a)
                            }
                            FileCfOp::Equal => ConditionalFormatCellRule::EqualTo(a),
                            FileCfOp::NotEqual => ConditionalFormatCellRule::NotEqualTo(a),
                            FileCfOp::Between => ConditionalFormatCellRule::Between(a, b),
                            FileCfOp::NotBetween => ConditionalFormatCellRule::NotBetween(a, b),
                        };
                        add!(
                            ConditionalFormatCell::new()
                                .set_rule(cell_rule)
                                .set_format(fmt)
                        );
                    }};
                }
                // Numbers go in as numbers; anything else as text, which the writer quotes.
                match (first.trim().parse::<f64>(), second.trim().parse::<f64>()) {
                    (Ok(a), Ok(b)) => cell_rule!(a, b),
                    _ => cell_rule!(first.trim().to_owned(), second.trim().to_owned()),
                }
            }
            FileCfTest::Text { mode, needle } => {
                let text_rule = match mode {
                    1 => ConditionalFormatTextRule::DoesNotContain(needle.clone()),
                    2 => ConditionalFormatTextRule::BeginsWith(needle.clone()),
                    3 => ConditionalFormatTextRule::EndsWith(needle.clone()),
                    _ => ConditionalFormatTextRule::Contains(needle.clone()),
                };
                add!(
                    ConditionalFormatText::new()
                        .set_rule(text_rule)
                        .set_format(fmt)
                );
            }
            FileCfTest::Blank(blank) => {
                let cf = ConditionalFormatBlank::new().set_format(fmt);
                add!(if *blank { cf } else { cf.invert() });
            }
            FileCfTest::Error(error) => {
                let cf = ConditionalFormatError::new().set_format(fmt);
                add!(if *error { cf } else { cf.invert() });
            }
            FileCfTest::Top {
                top,
                count,
                percent,
            } => {
                let n = u16::try_from(*count).unwrap_or(u16::MAX).max(1);
                let top_rule = match (top, percent) {
                    (true, false) => ConditionalFormatTopRule::Top(n),
                    (false, false) => ConditionalFormatTopRule::Bottom(n),
                    (true, true) => ConditionalFormatTopRule::TopPercent(n),
                    (false, true) => ConditionalFormatTopRule::BottomPercent(n),
                };
                add!(
                    ConditionalFormatTop::new()
                        .set_rule(top_rule)
                        .set_format(fmt)
                );
            }
            FileCfTest::Average { above, inclusive } => {
                let avg = match (above, inclusive) {
                    (true, false) => ConditionalFormatAverageRule::AboveAverage,
                    (false, false) => ConditionalFormatAverageRule::BelowAverage,
                    (true, true) => ConditionalFormatAverageRule::EqualOrAboveAverage,
                    (false, true) => ConditionalFormatAverageRule::EqualOrBelowAverage,
                };
                add!(
                    ConditionalFormatAverage::new()
                        .set_rule(avg)
                        .set_format(fmt)
                );
            }
            FileCfTest::Duplicate(duplicate) => {
                let cf = ConditionalFormatDuplicate::new().set_format(fmt);
                add!(if *duplicate { cf } else { cf.invert() });
            }
            FileCfTest::Formula(source) => {
                let source = if source.starts_with('=') {
                    source.clone()
                } else {
                    format!("={source}")
                };
                add!(
                    ConditionalFormatFormula::new()
                        .set_rule(source.as_str())
                        .set_format(fmt)
                );
            }
            FileCfTest::ColorScale(colours) => match colours.as_slice() {
                [low, high] => add!(
                    ConditionalFormat2ColorScale::new()
                        .set_minimum_color(rgb(*low))
                        .set_maximum_color(rgb(*high))
                ),
                [low, mid, high, ..] => add!(
                    ConditionalFormat3ColorScale::new()
                        .set_minimum_color(rgb(*low))
                        .set_midpoint_color(rgb(*mid))
                        .set_maximum_color(rgb(*high))
                ),
                _ => add!(ConditionalFormat3ColorScale::new()),
            },
            FileCfTest::DataBar(colour) => {
                add!(ConditionalFormatDataBar::new().set_fill_color(rgb(*colour)));
            }
            FileCfTest::IconSet {
                count,
                arrows,
                reverse,
            } => {
                let icons = match (count, arrows) {
                    (4, true) => ConditionalFormatIconType::FourArrows,
                    (4, false) => ConditionalFormatIconType::FourTrafficLights,
                    (5, true) => ConditionalFormatIconType::FiveArrows,
                    (5, false) => ConditionalFormatIconType::FiveQuadrants,
                    (_, true) => ConditionalFormatIconType::ThreeArrows,
                    _ => ConditionalFormatIconType::ThreeTrafficLights,
                };
                add!(
                    ConditionalFormatIconSet::new()
                        .set_icon_type(icons)
                        .reverse_icons(*reverse)
                );
            }
        }
    }
    Ok(())
}
