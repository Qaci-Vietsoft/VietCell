//! Data validation, the sheet view and outlines between the sheet model and the file model.
//!
//! The model keeps outline groups; the file format keeps a level per line. Saving turns each
//! group into one more level on its lines and marks the summary line of a collapsed group;
//! opening rebuilds the groups from the runs of lines at each level.
use std::collections::BTreeMap;
use vietcell_core::addr::{MAX_COLUMN, MAX_ROW};
use vietcell_i18n::t;
use vietcell_io::{
    FileErrorStyle, FileOutline, FileOutlineLine, FileSheetView, FileValidation,
    FileValidationRule, Warning, WarningKind,
};
use vietcell_model::{
    lines::Hidden,
    sheet::{Sheet, outline::OutlineAxis, panes::FreezePoint},
    validation::{ErrorStyle, Validation, ValidationKind, ValidationMessage},
};

const JOINED_GROUPS: &str =
    t!("Outline groups that touch or overlap cannot be kept apart in XLSX and were joined");
const SHALLOWER_GROUPS: &str =
    t!("Outline groups nested deeper than 7 levels were saved at level 7 in XLSX");
const SHARED_SUMMARY: &str =
    t!("Outline groups that share a summary line keep a single collapsed state in XLSX");
const OUTLINE_TOO_LARGE: &str =
    t!("Outline groups covering more than 100000 lines were not saved in XLSX");

/// The deepest level the file format stores.
const MAX_LEVEL: u8 = 7;
/// Outline entries one sheet may write, matching the reader's budget.
const MAX_LINES: usize = 100_000;

/// A custom rule's formula, typed under the session's entry conventions, in the interchange
/// form the file stores. Text that parses under neither convention is kept as it is, as
/// conditional formatting formulas are.
fn formula_to_file(formula: &str, vietnamese: bool) -> String {
    let body = formula.trim_start_matches('=');
    let canonical = crate::calculation::parse_entry(body, vietnamese)
        .or_else(|_| crate::calculation::parse_entry(body, !vietnamese))
        .unwrap_or_else(|_| body.to_owned());
    crate::xlsx_formula::text_to_file(&canonical)
}

pub(super) fn export_validation(v: &Validation, vietnamese: bool) -> FileValidation {
    let rule = match &v.kind {
        ValidationKind::List { items } => FileValidationRule::List(items.clone()),
        ValidationKind::Range { source } => FileValidationRule::Range(*source),
        ValidationKind::Integer { min, max } => FileValidationRule::Whole {
            min: *min,
            max: *max,
        },
        ValidationKind::Decimal { min, max } => FileValidationRule::Decimal {
            min: *min,
            max: *max,
        },
        ValidationKind::Date { min, max } => FileValidationRule::Date {
            min: *min,
            max: *max,
        },
        ValidationKind::Time { min, max } => FileValidationRule::Time {
            min: *min,
            max: *max,
        },
        ValidationKind::Length { min, max } => FileValidationRule::TextLength {
            min: *min,
            max: *max,
        },
        ValidationKind::Custom { formula } => {
            FileValidationRule::Custom(formula_to_file(formula, vietnamese))
        }
    };
    let (error_title, error_message) = if v.message.authored {
        (v.message.title.clone(), v.message.body.clone())
    } else {
        (String::new(), String::new())
    };
    FileValidation {
        ranges: v.ranges.clone(),
        rule,
        error_style: match v.error_style {
            ErrorStyle::Stop => FileErrorStyle::Stop,
            ErrorStyle::Warning => FileErrorStyle::Warning,
            ErrorStyle::Information => FileErrorStyle::Information,
        },
        error_title,
        error_message,
        show_input: v.show_input_message,
        input_title: v.input_title.clone(),
        input_message: v.input_body.clone(),
        show_dropdown: v.show_dropdown,
    }
}

pub(super) fn import_validation(f: &FileValidation, vietnamese: bool) -> Validation {
    let kind = match &f.rule {
        FileValidationRule::List(items) => ValidationKind::List {
            items: items.clone(),
        },
        FileValidationRule::Range(source) => ValidationKind::Range { source: *source },
        FileValidationRule::Whole { min, max } => ValidationKind::Integer {
            min: *min,
            max: *max,
        },
        FileValidationRule::Decimal { min, max } => ValidationKind::Decimal {
            min: *min,
            max: *max,
        },
        FileValidationRule::Date { min, max } => ValidationKind::Date {
            min: *min,
            max: *max,
        },
        FileValidationRule::Time { min, max } => ValidationKind::Time {
            min: *min,
            max: *max,
        },
        FileValidationRule::TextLength { min, max } => ValidationKind::Length {
            min: *min,
            max: *max,
        },
        // The model keeps a custom rule's formula as it is entered: with its `=`, under the
        // session's entry conventions.
        FileValidationRule::Custom(formula) => ValidationKind::Custom {
            formula: crate::calculation::display_formula(
                &crate::xlsx_formula::from_file(formula),
                vietnamese,
            ),
        },
    };
    Validation {
        ranges: f.ranges.clone(),
        kind,
        error_style: match f.error_style {
            FileErrorStyle::Stop => ErrorStyle::Stop,
            FileErrorStyle::Warning => ErrorStyle::Warning,
            FileErrorStyle::Information => ErrorStyle::Information,
        },
        message: ValidationMessage {
            title: f.error_title.clone(),
            body: f.error_message.clone(),
            authored: !f.error_title.is_empty() || !f.error_message.is_empty(),
        },
        show_dropdown: f.show_dropdown,
        show_input_message: f.show_input,
        input_title: f.input_title.clone(),
        input_body: f.input_message.clone(),
    }
}

pub(super) fn export_view(s: &Sheet) -> FileSheetView {
    let freeze = s.freeze.filter(FreezePoint::is_frozen).unwrap_or_default();
    FileSheetView {
        frozen_rows: freeze.frozen_rows,
        frozen_cols: freeze.frozen_cols,
        zoom: s.view_zoom.clamp(10, 400),
        gridlines: s.show_gridlines,
        headings: s.show_headings,
    }
}

pub(super) fn import_view(out: &mut Sheet, view: &FileSheetView) {
    out.freeze = (view.frozen_rows > 0 || view.frozen_cols > 0).then_some(FreezePoint {
        frozen_rows: view.frozen_rows,
        frozen_cols: view.frozen_cols,
    });
    out.view_zoom = view.zoom;
    out.show_gridlines = view.gridlines;
    out.show_headings = view.headings;
}

/// Groups as the runs of consecutive lines at level `k` or deeper, for `k` = 1..=7.
fn runs(levels: &BTreeMap<u32, u8>) -> Vec<(u32, u32)> {
    let mut groups = Vec::new();
    for k in 1..=MAX_LEVEL {
        let mut run: Option<(u32, u32)> = None;
        for (&line, &level) in levels {
            if level < k {
                continue;
            }
            run = match run {
                Some((start, end)) if end.checked_add(1) == Some(line) => Some((start, line)),
                Some(done) => {
                    groups.push(done);
                    Some((line, line))
                }
                None => Some((line, line)),
            };
        }
        groups.extend(run);
    }
    groups.sort_unstable();
    groups
}

/// One axis as file lines: the level of each grouped line and the collapsed markers.
/// Returns `None` when the groups cover more lines than one sheet may write.
fn export_axis(
    axis: &OutlineAxis,
    summary_after: bool,
    limit: u32,
    sheet: &str,
    losses: &mut Vec<Warning>,
) -> Option<Vec<FileOutlineLine>> {
    let mut lines: BTreeMap<u32, (u8, bool)> = BTreeMap::new();
    for group in axis.iter() {
        for line in group.start..=group.end {
            let entry = lines.entry(line).or_default();
            entry.0 = entry.0.saturating_add(1);
            if lines.len() > MAX_LINES {
                return None;
            }
        }
    }
    // Each group's summary line, and the collapsed states of the groups that use it.
    let mut markers: BTreeMap<u32, (bool, bool)> = BTreeMap::new();
    for group in axis.iter() {
        let marker = if summary_after {
            group.end.checked_add(1)
        } else {
            group.start.checked_sub(1)
        };
        if let Some(marker) = marker.filter(|m| (1..=limit).contains(m)) {
            let states = markers.entry(marker).or_default();
            if group.collapsed {
                states.0 = true;
            } else {
                states.1 = true;
            }
        }
    }
    for (&marker, &(collapsed, expanded)) in &markers {
        if collapsed {
            lines.entry(marker).or_default().1 = true;
        }
        if collapsed && expanded {
            losses.push(Warning {
                location: sheet.to_owned(),
                kind: WarningKind::Loss,
                detail_key: SHARED_SUMMARY,
            });
        }
    }
    if lines.values().any(|(level, _)| *level > MAX_LEVEL) {
        losses.push(Warning {
            location: sheet.to_owned(),
            kind: WarningKind::Loss,
            detail_key: SHALLOWER_GROUPS,
        });
    }
    let levels: BTreeMap<u32, u8> = lines
        .iter()
        .map(|(line, (level, _))| (*line, (*level).min(MAX_LEVEL)))
        .collect();
    let mut groups: Vec<(u32, u32)> = axis.iter().map(|g| (g.start, g.end)).collect();
    groups.sort_unstable();
    if runs(&levels) != groups {
        losses.push(Warning {
            location: sheet.to_owned(),
            kind: WarningKind::Loss,
            detail_key: JOINED_GROUPS,
        });
    }
    Some(
        lines
            .into_iter()
            .map(|(index, (level, collapsed))| FileOutlineLine {
                index,
                level: level.min(MAX_LEVEL),
                collapsed,
            })
            .collect(),
    )
}

pub(super) fn export_outline(s: &Sheet, losses: &mut Vec<Warning>) -> FileOutline {
    let o = &s.outlines;
    let rows = export_axis(&o.rows, o.summary_below, MAX_ROW, s.name(), losses);
    let columns = export_axis(&o.cols, o.summary_right, MAX_COLUMN, s.name(), losses);
    let (rows, columns) = match (rows, columns) {
        (Some(rows), Some(columns)) if rows.len() + columns.len() <= MAX_LINES => (rows, columns),
        _ => {
            losses.push(Warning {
                location: s.name().to_owned(),
                kind: WarningKind::Loss,
                detail_key: OUTLINE_TOO_LARGE,
            });
            (Vec::new(), Vec::new())
        }
    };
    FileOutline {
        rows,
        columns,
        summary_below: o.summary_below,
        summary_right: o.summary_right,
    }
}

/// Rebuilds one axis's groups. `hidden` says whether a line was hidden in the file; it decides
/// a group's collapsed state only when its summary line would fall outside the sheet.
fn import_axis(
    axis: &mut OutlineAxis,
    lines: &[FileOutlineLine],
    summary_after: bool,
    limit: u32,
    hidden: &dyn Fn(u32) -> bool,
) {
    let levels: BTreeMap<u32, u8> = lines
        .iter()
        .filter(|l| l.level > 0)
        .map(|l| (l.index, l.level))
        .collect();
    let collapsed: std::collections::BTreeSet<u32> = lines
        .iter()
        .filter(|l| l.collapsed)
        .map(|l| l.index)
        .collect();
    for (start, end) in runs(&levels) {
        if axis.add(start, end).is_err() {
            continue;
        }
        let marker = if summary_after {
            end.checked_add(1)
        } else {
            start.checked_sub(1)
        };
        let is_collapsed = match marker.filter(|m| (1..=limit).contains(m)) {
            Some(marker) => collapsed.contains(&marker),
            None => (start..=end).all(hidden),
        };
        let _ = axis.set_collapsed(start, end, is_collapsed);
    }
}

/// Rebuilds the outline groups, then hides the lines the file hid. A line hidden inside a
/// collapsed group is hidden the way collapsing hides it, so expanding the group shows it.
pub(super) fn import_outline(
    out: &mut Sheet,
    outline: &FileOutline,
    hidden_rows: &[u32],
    hidden_cols: &[u32],
) {
    out.outlines.summary_below = outline.summary_below;
    out.outlines.summary_right = outline.summary_right;
    let rows: std::collections::BTreeSet<u32> = hidden_rows.iter().copied().collect();
    let cols: std::collections::BTreeSet<u32> = hidden_cols.iter().copied().collect();
    import_axis(
        &mut out.outlines.rows,
        &outline.rows,
        outline.summary_below,
        MAX_ROW,
        &|line| rows.contains(&line),
    );
    import_axis(
        &mut out.outlines.cols,
        &outline.columns,
        outline.summary_right,
        MAX_COLUMN,
        &|line| cols.contains(&line),
    );
    for &row in hidden_rows {
        let by = if out.outlines.rows.is_hidden_by_collapsed_group(row) {
            Hidden::ByFilter
        } else {
            Hidden::ByHand
        };
        out.lines.rows.hide(row, by);
    }
    for &col in hidden_cols {
        let by = if out.outlines.cols.is_hidden_by_collapsed_group(col) {
            Hidden::ByFilter
        } else {
            Hidden::ByHand
        };
        out.lines.cols.hide(col, by);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_groups_survive_as_levels() {
        let mut axis = OutlineAxis::default();
        axis.add(2, 9).unwrap();
        axis.add(3, 5).unwrap();
        let mut losses = Vec::new();
        let lines = export_axis(&axis, true, MAX_ROW, "S", &mut losses).unwrap();
        assert!(losses.is_empty());
        let levels = lines.iter().map(|l| (l.index, l.level)).collect();
        assert_eq!(runs(&levels), vec![(2, 9), (3, 5)]);
    }

    #[test]
    fn custom_formulas_travel_in_the_interchange_form() {
        assert_eq!(formula_to_file("=AND(A2>0;A2<10)", true), "AND(A2>0,A2<10)");
        assert_eq!(formula_to_file("=A2>0,5", true), "A2>0.5");
        assert_eq!(
            formula_to_file("=AND(A2>0,A2<10)", false),
            "AND(A2>0,A2<10)"
        );
        let file = FileValidation {
            ranges: vec!["A2:A9".parse().unwrap()],
            rule: FileValidationRule::Custom("AND(A2>0,A2<10.5)".to_owned()),
            error_style: FileErrorStyle::Stop,
            error_title: String::new(),
            error_message: String::new(),
            show_input: false,
            input_title: String::new(),
            input_message: String::new(),
            show_dropdown: true,
        };
        let shown = |vietnamese| match import_validation(&file, vietnamese).kind {
            ValidationKind::Custom { formula } => formula,
            other => panic!("{other:?}"),
        };
        assert_eq!(shown(true), "=AND(A2>0;A2<10,5)");
        assert_eq!(shown(false), "=AND(A2>0,A2<10.5)");
    }

    #[test]
    fn groups_sharing_a_summary_line_with_different_states_are_reported() {
        let mut axis = OutlineAxis::default();
        axis.add(2, 9).unwrap();
        axis.add(5, 9).unwrap();
        axis.set_collapsed(5, 9, true).unwrap();
        let mut losses = Vec::new();
        export_axis(&axis, true, MAX_ROW, "S", &mut losses).unwrap();
        assert_eq!(
            losses.iter().map(|l| l.detail_key).collect::<Vec<_>>(),
            vec![SHARED_SUMMARY]
        );
    }

    #[test]
    fn touching_groups_are_reported_as_joined() {
        let mut axis = OutlineAxis::default();
        axis.add(2, 4).unwrap();
        axis.add(5, 7).unwrap();
        let mut losses = Vec::new();
        export_axis(&axis, true, MAX_ROW, "S", &mut losses).unwrap();
        assert_eq!(losses.len(), 1);
        assert_eq!(losses[0].detail_key, JOINED_GROUPS);
        assert_eq!(losses[0].location, "S");
    }
}
