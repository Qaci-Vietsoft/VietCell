// SPDX-License-Identifier: MIT
// Adapted from GridCraft crates/engine/src/cmd/format.rs at 4e8fe95d3d3bc2d2fce7e0d885d0035d6e4d200b.
//! Extended formatting, merge, alignment, font and border commands (`add-merge-alignment-and-borders`).

use super::*;
use crate::cmd::outcome::Warning;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr},
    style::{BorderLine, BorderStyle, Borders, Color, HAlign, Style, StyleId, Underline, VAlign},
};
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    cells::{Cell, CellContent, UsedRange},
    merge::{Added, MergeError},
    sheet::SheetId,
};

const MAX_FORMAT_CELLS: u64 = 100_000;
const MAX_INDENT: i32 = 250;

const ORIENTATION_PARAMS: &[ParamSpec] = &[ParamSpec::required(
    "angle",
    ParamKind::Text,
    t!("Text orientation angle or preset"),
)];

const BORDERS_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("preset", ParamKind::Text, t!("Border preset"), "all"),
    ParamSpec::optional("style", ParamKind::Text, t!("Border line style"), "thin"),
    ParamSpec::optional("colour", ParamKind::Text, t!("Border colour"), "auto"),
];

#[derive(Clone, Copy)]
enum BorderPreset {
    All,
    Outside,
    ThickOutside,
    Inside,
    InsideHorizontal,
    InsideVertical,
    Top,
    Bottom,
    Left,
    Right,
    ThickBottom,
    DoubleBottom,
    TopBottom,
    TopThickBottom,
    TopDoubleBottom,
    DiagonalDown,
    DiagonalUp,
    None,
}

impl BorderPreset {
    fn parse(name: &str) -> Option<Self> {
        match name.trim() {
            "all" => Some(Self::All),
            "outside" => Some(Self::Outside),
            "thickOutside" => Some(Self::ThickOutside),
            "inside" => Some(Self::Inside),
            "insideHorizontal" => Some(Self::InsideHorizontal),
            "insideVertical" => Some(Self::InsideVertical),
            "top" => Some(Self::Top),
            "bottom" => Some(Self::Bottom),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "thickBottom" => Some(Self::ThickBottom),
            "doubleBottom" => Some(Self::DoubleBottom),
            "topBottom" => Some(Self::TopBottom),
            "topThickBottom" => Some(Self::TopThickBottom),
            "topDoubleBottom" => Some(Self::TopDoubleBottom),
            "diagonalDown" => Some(Self::DiagonalDown),
            "diagonalUp" => Some(Self::DiagonalUp),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

fn parse_border_style(name: &str) -> Option<BorderStyle> {
    match name.trim() {
        "thin" => Some(BorderStyle::Thin),
        "medium" => Some(BorderStyle::Medium),
        "thick" => Some(BorderStyle::Thick),
        "dashed" => Some(BorderStyle::Dashed),
        "dotted" => Some(BorderStyle::Dotted),
        "double" => Some(BorderStyle::Double),
        "hair" => Some(BorderStyle::Hair),
        "mediumDashed" => Some(BorderStyle::MediumDashed),
        "dashDot" => Some(BorderStyle::DashDot),
        "mediumDashDot" => Some(BorderStyle::MediumDashDot),
        "dashDotDot" => Some(BorderStyle::DashDotDot),
        "mediumDashDotDot" => Some(BorderStyle::MediumDashDotDot),
        "slantDashDot" => Some(BorderStyle::SlantDashDot),
        "none" => Some(BorderStyle::None),
        _ => None,
    }
}

fn parse_colour(raw: &str) -> Result<Color, Outcome> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("auto")
        || trimmed.eq_ignore_ascii_case("automatic")
        || trimmed.eq_ignore_ascii_case("none")
    {
        return Ok(Color::Auto);
    }
    Color::from_hex(trimmed)
        .ok_or_else(|| Outcome::failed(t!("Enter a six-digit hexadecimal colour")))
}

fn parse_orientation(raw: &str) -> Result<i16, Outcome> {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("vertical") {
        return Ok(255);
    }
    if trimmed.eq_ignore_ascii_case("counterclockwise")
        || trimmed.eq_ignore_ascii_case("anglecounterclockwise")
    {
        return Ok(45);
    }
    if trimmed.eq_ignore_ascii_case("clockwise") || trimmed.eq_ignore_ascii_case("angleclockwise") {
        return Ok(-45);
    }
    if trimmed.eq_ignore_ascii_case("up") || trimmed.eq_ignore_ascii_case("rotateup") {
        return Ok(90);
    }
    if trimmed.eq_ignore_ascii_case("down") || trimmed.eq_ignore_ascii_case("rotatedown") {
        return Ok(-90);
    }
    if trimmed.eq_ignore_ascii_case("horizontal") || trimmed.eq_ignore_ascii_case("none") {
        return Ok(0);
    }
    if let Ok(deg) = trimmed.parse::<i32>()
        && (-90..=90).contains(&deg)
    {
        return Ok(deg as i16);
    }
    if let Ok(deg) = trimmed.parse::<f64>()
        && deg.is_finite()
        && deg.fract() == 0.0
        && (-90.0..=90.0).contains(&deg)
    {
        return Ok(deg as i16);
    }
    Err(Outcome::failed_with(
        t!("Invalid text orientation: {value}"),
        [("value", raw.to_owned())],
    ))
}

fn target_ranges(w: &dyn Workspace) -> Result<(String, CellAddr, Vec<RangeAddr>), Outcome> {
    let Some(selection) = w.selection() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let ranges = if selection.areas.is_empty() {
        vec![RangeAddr::single(selection.active_cell)]
    } else {
        selection.areas.clone()
    };
    Ok((selection.sheet.clone(), selection.active_cell, ranges))
}

fn selected_cells(w: &dyn Workspace) -> Result<(String, CellAddr, Vec<CellAddr>), Outcome> {
    let Some(selection) = w.selection() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    if selection.selected_cells() > MAX_FORMAT_CELLS {
        return Err(Outcome::failed(t!(
            "Select at most 100000 cells for this operation"
        )));
    }
    let sheet_name = selection.sheet.clone();
    let active_cell = selection.active_cell;
    if selection.areas.is_empty() {
        return Ok((sheet_name, active_cell, vec![active_cell]));
    }
    let mut cells = BTreeSet::new();
    for area in &selection.areas {
        for row in area.top_row()..=area.bottom_row() {
            for col in area.left_column()..=area.right_column() {
                let addr = CellAddr::new(row, col).map_err(|e| Outcome::failed(e.to_string()))?;
                cells.insert(addr);
            }
        }
    }
    Ok((sheet_name, active_cell, cells.into_iter().collect()))
}

fn book_and_sheet_id<'a>(
    w: &'a mut dyn Workspace,
    sheet_name: &str,
) -> Result<(&'a mut Workbook, SheetId), Outcome> {
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    let Some(sheet) = book.sheet_named(sheet_name) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    let id = sheet.id();
    Ok((book, id))
}

fn apply_style_transform(
    w: &mut dyn Workspace,
    mut transform: impl FnMut(&Style, &mut Style),
) -> Outcome {
    let (sheet_name, active_cell, addresses) = match selected_cells(w) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    let (book, sheet_id) = match book_and_sheet_id(w, &sheet_name) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    let Some(sheet) = book.sheet(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let active_style = book.styles.get(sheet.cells.get(active_cell).style).clone();
    let mut updates = Vec::with_capacity(addresses.len());
    let mut cache: HashMap<StyleId, StyleId> = HashMap::new();
    for addr in addresses {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let mut cell = match sheet.cells.get(addr).try_clone() {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        let new_id = if let Some(&cached) = cache.get(&cell.style) {
            cached
        } else {
            let mut next = book.styles.get(cell.style).clone();
            transform(&active_style, &mut next);
            let id = book.styles.intern(next);
            cache.insert(cell.style, id);
            id
        };
        if cell.style != new_id {
            cell.style = new_id;
            updates.push((addr, cell));
        }
    }
    if updates.is_empty() {
        return Outcome::Done;
    }
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    match sheet.cells.write_batch(updates) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}

fn ranges_overlap(a: RangeAddr, b: RangeAddr) -> bool {
    a.left_column() <= b.right_column()
        && b.left_column() <= a.right_column()
        && a.top_row() <= b.bottom_row()
        && b.top_row() <= a.bottom_row()
}

fn range_contains(outer: RangeAddr, inner: RangeAddr) -> bool {
    outer.left_column() <= inner.left_column()
        && outer.right_column() >= inner.right_column()
        && outer.top_row() <= inner.top_row()
        && outer.bottom_row() >= inner.bottom_row()
}

fn format_range_list(ranges: &[RangeAddr]) -> String {
    ranges
        .iter()
        .map(|r| r.to_a1())
        .collect::<Vec<_>>()
        .join(", ")
}

fn clear_non_top_left_cells(
    book: &mut Workbook,
    sheet_id: SheetId,
    area: RangeAddr,
) -> Result<(), Outcome> {
    let top_left = area.first();
    let Some(sheet) = book.sheet(sheet_id) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    let bounds = UsedRange {
        top: area.top_row(),
        left: area.left_column(),
        bottom: area.bottom_row(),
        right: area.right_column(),
    };
    let mut updates = Vec::new();
    for (addr, cell) in sheet.cells.visible(bounds) {
        if addr == top_left
            || matches!(
                cell.content,
                CellContent::Value(vietcell_core::value::Value::Blank)
            )
        {
            continue;
        }
        let mut cleared = cell
            .try_clone()
            .map_err(|e| Outcome::failed(e.to_string()))?;
        cleared.content = CellContent::default();
        updates.push((addr, cleared));
    }
    if updates.is_empty() {
        return Ok(());
    }
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    sheet
        .cells
        .write_batch(updates)
        .map_err(|e| Outcome::failed(e.to_string()))?;
    Ok(())
}

fn record_merge(
    book: &mut Workbook,
    sheet_id: SheetId,
    area: RangeAddr,
    warnings: &mut Vec<Warning>,
) -> Result<(), Outcome> {
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    match sheet.merges.add(area) {
        Ok(Added::New) => Ok(()),
        Ok(Added::Absorbed { areas }) => {
            warnings.push(Warning::about(
                t!("Absorbed existing merged cells"),
                format_range_list(&areas),
            ));
            Ok(())
        }
        Err(MergeError::SingleCell) => {
            Err(Outcome::failed(t!("Select at least two cells to merge")))
        }
        Err(MergeError::PartlyOverlaps { existing }) => Err(Outcome::failed_with(
            t!(
                "Cannot merge cells because the range partly overlaps existing merged cells: {ranges}"
            ),
            [("ranges", format_range_list(&existing))],
        )),
    }
}

fn check_tables_for_merge(
    book: &Workbook,
    sheet_id: SheetId,
    ranges: &[RangeAddr],
) -> Result<(), Outcome> {
    let Some(sheet) = book.sheet(sheet_id) else {
        return Err(Outcome::failed(t!("No worksheet is available")));
    };
    if sheet
        .tables
        .iter()
        .any(|table| ranges.iter().any(|r| ranges_overlap(table.range, *r)))
    {
        return Err(Outcome::failed(t!("You cannot merge cells in a table")));
    }
    Ok(())
}

fn unmerge_ranges(book: &mut Workbook, sheet_id: SheetId, ranges: &[RangeAddr]) -> Outcome {
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let to_remove: Vec<CellAddr> = sheet
        .merges
        .areas()
        .filter(|area| ranges.iter().any(|r| ranges_overlap(*area, *r)))
        .map(|area| area.first())
        .collect();
    for corner in to_remove {
        sheet.merges.remove_containing(corner);
    }
    Outcome::Done
}

fn merge_cells(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let (sheet_name, _, ranges) = match target_ranges(w) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    if ranges.iter().any(|r| r.is_single_cell()) {
        return Outcome::failed(t!("Select at least two cells to merge"));
    }
    let (book, sheet_id) = match book_and_sheet_id(w, &sheet_name) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    if let Err(outcome) = check_tables_for_merge(book, sheet_id, &ranges) {
        return outcome;
    }
    let mut warnings = Vec::new();
    for area in ranges {
        if let Err(outcome) = record_merge(book, sheet_id, area, &mut warnings) {
            return outcome;
        }
        if let Err(outcome) = clear_non_top_left_cells(book, sheet_id, area) {
            return outcome;
        }
    }
    Outcome::done_with(warnings)
}

fn merge_across(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let (sheet_name, _, ranges) = match target_ranges(w) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    if ranges.iter().any(|r| r.column_count() < 2) {
        return Outcome::failed(t!("Select at least two columns to merge across"));
    }
    let (book, sheet_id) = match book_and_sheet_id(w, &sheet_name) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    if let Err(outcome) = check_tables_for_merge(book, sheet_id, &ranges) {
        return outcome;
    }
    let mut warnings = Vec::new();
    for area in ranges {
        for row in area.top_row()..=area.bottom_row() {
            let start = match CellAddr::new(row, area.left_column()) {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let end = match CellAddr::new(row, area.right_column()) {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let row_area = RangeAddr::new(start, end);
            if let Err(outcome) = record_merge(book, sheet_id, row_area, &mut warnings) {
                return outcome;
            }
            if let Err(outcome) = clear_non_top_left_cells(book, sheet_id, row_area) {
                return outcome;
            }
        }
    }
    Outcome::done_with(warnings)
}

fn merge_center(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let (sheet_name, _, ranges) = match target_ranges(w) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    let already_merged = {
        let Some(book) = w
            .content()
            .and_then(|c| c.as_any().downcast_ref::<Workbook>())
        else {
            return Outcome::failed(t!("No workbook is open"));
        };
        let Some(sheet) = book.sheet_named(&sheet_name) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        !ranges.is_empty()
            && ranges.iter().all(|r| {
                sheet
                    .merges
                    .containing(r.first())
                    .is_some_and(|existing| range_contains(existing, *r))
            })
    };
    if already_merged {
        let (book, sheet_id) = match book_and_sheet_id(w, &sheet_name) {
            Ok(found) => found,
            Err(outcome) => return outcome,
        };
        return unmerge_ranges(book, sheet_id, &ranges);
    }
    if ranges.iter().any(|r| r.is_single_cell()) {
        return Outcome::failed(t!("Select at least two cells to merge"));
    }
    let warnings = {
        let (book, sheet_id) = match book_and_sheet_id(w, &sheet_name) {
            Ok(found) => found,
            Err(outcome) => return outcome,
        };
        if let Err(outcome) = check_tables_for_merge(book, sheet_id, &ranges) {
            return outcome;
        }
        let mut warnings = Vec::new();
        for area in &ranges {
            if let Err(outcome) = record_merge(book, sheet_id, *area, &mut warnings) {
                return outcome;
            }
            if let Err(outcome) = clear_non_top_left_cells(book, sheet_id, *area) {
                return outcome;
            }
        }
        warnings
    };
    let style_outcome = apply_style_transform(w, |_, st| st.align.h = HAlign::Center);
    if !style_outcome.is_complete() {
        return style_outcome;
    }
    Outcome::done_with(warnings)
}

fn unmerge_cells(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let (sheet_name, _, ranges) = match target_ranges(w) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    let (book, sheet_id) = match book_and_sheet_id(w, &sheet_name) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    unmerge_ranges(book, sheet_id, &ranges)
}

fn align_top(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    apply_style_transform(w, |_, st| st.align.v = VAlign::Top)
}

fn align_middle(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    apply_style_transform(w, |_, st| st.align.v = VAlign::Center)
}

fn align_bottom(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    apply_style_transform(w, |_, st| st.align.v = VAlign::Bottom)
}

fn adjust_indent(w: &mut dyn Workspace, delta: i32) -> Outcome {
    apply_style_transform(w, |_, st| {
        let next = (i32::from(st.align.indent) + delta).clamp(0, MAX_INDENT) as u8;
        st.align.indent = next;
        if next > 0
            && matches!(
                st.align.h,
                HAlign::General
                    | HAlign::Center
                    | HAlign::Fill
                    | HAlign::Justify
                    | HAlign::CenterAcross
            )
        {
            st.align.h = HAlign::Left;
        }
    })
}

fn increase_indent(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    adjust_indent(w, 1)
}

fn decrease_indent(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    adjust_indent(w, -1)
}

fn shrink_to_fit(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    apply_style_transform(w, |active, st| st.align.shrink = !active.align.shrink)
}

fn orientation(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let raw = match p.text("angle") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let angle = match parse_orientation(raw) {
        Ok(a) => a,
        Err(outcome) => return outcome,
    };
    apply_style_transform(w, |_, st| st.align.rotation = angle)
}

fn double_underline(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    apply_style_transform(w, |active, st| {
        st.font.underline = if active.font.underline == Underline::Double {
            Underline::None
        } else {
            Underline::Double
        };
    })
}

fn strikethrough(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    apply_style_transform(w, |active, st| st.font.strike = !active.font.strike)
}

fn apply_border_preset(
    borders: &mut Borders,
    preset: BorderPreset,
    base: BorderStyle,
    color: Color,
    edges: (bool, bool, bool, bool),
) {
    let (top, bottom, left, right) = edges;
    let line = |style: BorderStyle| BorderLine { style, color };
    match preset {
        BorderPreset::None => *borders = Borders::default(),
        BorderPreset::All => {
            borders.top = line(base);
            borders.bottom = line(base);
            borders.left = line(base);
            borders.right = line(base);
        }
        BorderPreset::Outside | BorderPreset::ThickOutside => {
            let st = if matches!(preset, BorderPreset::ThickOutside) {
                BorderStyle::Thick
            } else {
                base
            };
            if top {
                borders.top = line(st);
            }
            if bottom {
                borders.bottom = line(st);
            }
            if left {
                borders.left = line(st);
            }
            if right {
                borders.right = line(st);
            }
        }
        BorderPreset::Inside | BorderPreset::InsideHorizontal | BorderPreset::InsideVertical => {
            if !matches!(preset, BorderPreset::InsideVertical) {
                if !top {
                    borders.top = line(base);
                }
                if !bottom {
                    borders.bottom = line(base);
                }
            }
            if !matches!(preset, BorderPreset::InsideHorizontal) {
                if !left {
                    borders.left = line(base);
                }
                if !right {
                    borders.right = line(base);
                }
            }
        }
        BorderPreset::Top if top => borders.top = line(base),
        BorderPreset::Bottom if bottom => borders.bottom = line(base),
        BorderPreset::Left if left => borders.left = line(base),
        BorderPreset::Right if right => borders.right = line(base),
        BorderPreset::ThickBottom if bottom => borders.bottom = line(BorderStyle::Thick),
        BorderPreset::DoubleBottom if bottom => borders.bottom = line(BorderStyle::Double),
        BorderPreset::TopBottom => {
            if top {
                borders.top = line(base);
            }
            if bottom {
                borders.bottom = line(base);
            }
        }
        BorderPreset::TopThickBottom => {
            if top {
                borders.top = line(base);
            }
            if bottom {
                borders.bottom = line(BorderStyle::Thick);
            }
        }
        BorderPreset::TopDoubleBottom => {
            if top {
                borders.top = line(base);
            }
            if bottom {
                borders.bottom = line(BorderStyle::Double);
            }
        }
        BorderPreset::DiagonalDown => borders.diag_down = line(base),
        BorderPreset::DiagonalUp => borders.diag_up = line(base),
        _ => {}
    }
}

fn neighbor_offset(addr: CellAddr, dr: i32, dc: i32) -> Option<CellAddr> {
    let row = addr.row().checked_add_signed(dr)?;
    let col = addr.column().checked_add_signed(dc)?;
    if !(1..=MAX_ROW).contains(&row) || !(1..=MAX_COLUMN).contains(&col) {
        return None;
    }
    CellAddr::new(row, col).ok()
}

fn clear_neighbor_facing_edge(borders: &mut Borders, dr: i32, dc: i32) {
    match (dr, dc) {
        (-1, 0) => borders.bottom = BorderLine::default(),
        (1, 0) => borders.top = BorderLine::default(),
        (0, -1) => borders.right = BorderLine::default(),
        (0, 1) => borders.left = BorderLine::default(),
        _ => {}
    }
}

fn borders(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let preset_raw = p.text("preset").map(|v| v.value()).unwrap_or("all");
    let Some(preset) = BorderPreset::parse(preset_raw) else {
        return Outcome::failed_with(
            t!("Unknown border preset: {preset}"),
            [("preset", preset_raw.to_owned())],
        );
    };
    let style_raw = p.text("style").map(|v| v.value()).unwrap_or("thin");
    let Some(base_style) = parse_border_style(style_raw) else {
        return Outcome::failed_with(
            t!("Unknown border style: {style}"),
            [("style", style_raw.to_owned())],
        );
    };
    let colour_raw = p.text("colour").map(|v| v.value()).unwrap_or("auto");
    let color = match parse_colour(colour_raw) {
        Ok(c) => c,
        Err(outcome) => return outcome,
    };

    let Some(selection) = w.selection() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    if selection.selected_cells() > MAX_FORMAT_CELLS {
        return Outcome::failed(t!("Select at most 100000 cells for this operation"));
    }
    let (sheet_name, _, ranges) = match target_ranges(w) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    let (book, sheet_id) = match book_and_sheet_id(w, &sheet_name) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };

    let mut staged: BTreeMap<CellAddr, Cell> = BTreeMap::new();
    for r in &ranges {
        for row in r.top_row()..=r.bottom_row() {
            for col in r.left_column()..=r.right_column() {
                let addr = match CellAddr::new(row, col) {
                    Ok(a) => a,
                    Err(e) => return Outcome::failed(e.to_string()),
                };
                let edges = (
                    row == r.top_row(),
                    row == r.bottom_row(),
                    col == r.left_column(),
                    col == r.right_column(),
                );
                let mut cell = if let Some(existing) = staged.get(&addr) {
                    match existing.try_clone() {
                        Ok(c) => c,
                        Err(e) => return Outcome::failed(e.to_string()),
                    }
                } else {
                    let Some(sheet) = book.sheet(sheet_id) else {
                        return Outcome::failed(t!("No worksheet is available"));
                    };
                    match sheet.cells.get(addr).try_clone() {
                        Ok(c) => c,
                        Err(e) => return Outcome::failed(e.to_string()),
                    }
                };
                let new_style = book.styles.derive(cell.style, |st| {
                    apply_border_preset(&mut st.borders, preset, base_style, color, edges);
                });
                if new_style != cell.style {
                    cell.style = new_style;
                    staged.insert(addr, cell);
                }
                if matches!(preset, BorderPreset::None) {
                    for (boundary, dr, dc) in [
                        (edges.0, -1, 0),
                        (edges.1, 1, 0),
                        (edges.2, 0, -1),
                        (edges.3, 0, 1),
                    ] {
                        if !boundary {
                            continue;
                        }
                        let Some(neighbor) = neighbor_offset(addr, dr, dc) else {
                            continue;
                        };
                        if r.contains(neighbor) {
                            continue;
                        }
                        let mut n_cell = if let Some(existing) = staged.get(&neighbor) {
                            match existing.try_clone() {
                                Ok(c) => c,
                                Err(e) => return Outcome::failed(e.to_string()),
                            }
                        } else {
                            let Some(sheet) = book.sheet(sheet_id) else {
                                return Outcome::failed(t!("No worksheet is available"));
                            };
                            match sheet.cells.get(neighbor).try_clone() {
                                Ok(c) => c,
                                Err(e) => return Outcome::failed(e.to_string()),
                            }
                        };
                        let n_new = book.styles.derive(n_cell.style, |st| {
                            clear_neighbor_facing_edge(&mut st.borders, dr, dc);
                        });
                        if n_new != n_cell.style {
                            n_cell.style = n_new;
                            staged.insert(neighbor, n_cell);
                        }
                    }
                }
            }
        }
    }

    if staged.is_empty() {
        return Outcome::Done;
    }
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    match sheet.cells.write_batch(staged) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}

pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const HOME_ALIGNMENT: MenuPath = MenuPath(&["Home", "Alignment"]);
    const HOME_FONT: MenuPath = MenuPath(&["Home", "Font"]);

    type Entry = (
        &'static str,
        &'static str,
        MenuPath,
        &'static [ParamSpec],
        spec::RunFn,
    );

    let entries: [Entry; 14] = [
        (
            "home.mergeCells",
            t!("Merge cells"),
            HOME_ALIGNMENT,
            &[],
            merge_cells,
        ),
        (
            "home.mergeAcross",
            t!("Merge across"),
            HOME_ALIGNMENT,
            &[],
            merge_across,
        ),
        (
            "home.mergeCenter",
            t!("Merge and centre"),
            HOME_ALIGNMENT,
            &[],
            merge_center,
        ),
        (
            "home.unmergeCells",
            t!("Unmerge cells"),
            HOME_ALIGNMENT,
            &[],
            unmerge_cells,
        ),
        (
            "home.alignTop",
            t!("Top align"),
            HOME_ALIGNMENT,
            &[],
            align_top,
        ),
        (
            "home.alignMiddle",
            t!("Middle align"),
            HOME_ALIGNMENT,
            &[],
            align_middle,
        ),
        (
            "home.alignBottom",
            t!("Bottom align"),
            HOME_ALIGNMENT,
            &[],
            align_bottom,
        ),
        (
            "home.increaseIndent",
            t!("Increase indent"),
            HOME_ALIGNMENT,
            &[],
            increase_indent,
        ),
        (
            "home.decreaseIndent",
            t!("Decrease indent"),
            HOME_ALIGNMENT,
            &[],
            decrease_indent,
        ),
        (
            "home.shrinkToFit",
            t!("Shrink to fit"),
            HOME_ALIGNMENT,
            &[],
            shrink_to_fit,
        ),
        (
            "home.orientation",
            t!("Text orientation"),
            HOME_ALIGNMENT,
            ORIENTATION_PARAMS,
            orientation,
        ),
        (
            "home.doubleUnderline",
            t!("Double underline"),
            HOME_FONT,
            &[],
            double_underline,
        ),
        (
            "home.strikethrough",
            t!("Strikethrough"),
            HOME_FONT,
            &[],
            strikethrough,
        ),
        (
            "home.borders",
            t!("Borders"),
            HOME_FONT,
            BORDERS_PARAMS,
            borders,
        ),
    ];

    for (id, label, menu, params, run) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: Some(menu),
            shortcut: None,
            params,
            enabled: spec::needs_selection,
            undo: Undo::Undoable,
            recording: Recording::Recordable,
            run,
        })?;
    }
    Ok(())
}
