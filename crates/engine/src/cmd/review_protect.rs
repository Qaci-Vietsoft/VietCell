//! Review tab commands: threaded comments (`review.newComment`, `review.replyComment`,
//! `review.resolveComment`, `review.deleteComment`, `review.previousComment`,
//! `review.nextComment`, `review.showComments`, `review.convertToComments`), sheet/workbook
//! protection (`review.protectSheet`, `review.unprotectSheet`, `review.protectWorkbook`,
//! `review.allowEditRanges`, `review.lockCell`), adapted from GridCraft (`4e8fe95d`) under MIT.

use super::*;
use crate::session::Selection;
use std::collections::BTreeSet;
use vietcell_core::addr::{CellAddr, RangeAddr};
use vietcell_core::value::Value;
use vietcell_i18n::t;
use vietcell_model::{
    Workbook,
    annotation::thread::{CommentEntry, CommentThread},
    sheet::{Sheet, SheetId, visibility::Visibility},
};

const MAX_COMMENT_TEXT_CHARS: usize = 32_767;
const MAX_AUTHOR_CHARS: usize = 255;
const MAX_THREADS_PER_SHEET: usize = 100_000;
const MAX_LOCK_CELLS: u64 = 100_000;

const NEW_COMMENT_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("cell", ParamKind::Text, t!("Cell address"), ""),
    ParamSpec::required("text", ParamKind::Text, t!("Comment text")),
    ParamSpec::optional("author", ParamKind::Text, t!("Comment author"), ""),
    ParamSpec::optional("sheet", ParamKind::Text, t!("Sheet name"), ""),
];

const REPLY_COMMENT_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("cell", ParamKind::Text, t!("Cell address"), ""),
    ParamSpec::required("text", ParamKind::Text, t!("Reply text")),
    ParamSpec::optional("author", ParamKind::Text, t!("Comment author"), ""),
    ParamSpec::optional("sheet", ParamKind::Text, t!("Sheet name"), ""),
];

const RESOLVE_COMMENT_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("cell", ParamKind::Text, t!("Cell address"), ""),
    ParamSpec::optional(
        "resolved",
        ParamKind::Logical,
        t!("Whether the comment thread is resolved"),
        "true",
    ),
    ParamSpec::optional("sheet", ParamKind::Text, t!("Sheet name"), ""),
];

const DELETE_COMMENT_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("cell", ParamKind::Text, t!("Cell address"), ""),
    ParamSpec::optional("sheet", ParamKind::Text, t!("Sheet name"), ""),
];

const SHOW_COMMENTS_PARAMS: &[ParamSpec] = &[ParamSpec::optional(
    "on",
    ParamKind::Text,
    t!("Whether to show comments"),
    "",
)];

const PROTECT_SHEET_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("sheet", ParamKind::Text, t!("Sheet name"), ""),
    ParamSpec::optional("password", ParamKind::Text, t!("Protection password"), ""),
    ParamSpec::optional(
        "selectLockedCells",
        ParamKind::Logical,
        t!("Allow selecting locked cells"),
        "true",
    ),
    ParamSpec::optional(
        "selectUnlockedCells",
        ParamKind::Logical,
        t!("Allow selecting unlocked cells"),
        "true",
    ),
    ParamSpec::optional(
        "formatCells",
        ParamKind::Logical,
        t!("Allow formatting cells"),
        "false",
    ),
    ParamSpec::optional(
        "formatColumns",
        ParamKind::Logical,
        t!("Allow formatting columns"),
        "false",
    ),
    ParamSpec::optional(
        "formatRows",
        ParamKind::Logical,
        t!("Allow formatting rows"),
        "false",
    ),
    ParamSpec::optional(
        "insertColumns",
        ParamKind::Logical,
        t!("Allow inserting columns"),
        "false",
    ),
    ParamSpec::optional(
        "insertRows",
        ParamKind::Logical,
        t!("Allow inserting rows"),
        "false",
    ),
    ParamSpec::optional(
        "deleteColumns",
        ParamKind::Logical,
        t!("Allow deleting columns"),
        "false",
    ),
    ParamSpec::optional(
        "deleteRows",
        ParamKind::Logical,
        t!("Allow deleting rows"),
        "false",
    ),
    ParamSpec::optional("sort", ParamKind::Logical, t!("Allow sorting"), "false"),
    ParamSpec::optional(
        "autofilter",
        ParamKind::Logical,
        t!("Allow AutoFilter"),
        "false",
    ),
];

const UNPROTECT_SHEET_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional("sheet", ParamKind::Text, t!("Sheet name"), ""),
    ParamSpec::optional("password", ParamKind::Text, t!("Protection password"), ""),
];

const PROTECT_WORKBOOK_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "on",
        ParamKind::Text,
        t!("Whether to protect workbook structure"),
        "",
    ),
    ParamSpec::optional("password", ParamKind::Text, t!("Protection password"), ""),
];

const ALLOW_EDIT_RANGES_PARAMS: &[ParamSpec] = &[
    ParamSpec::choice(
        "action",
        t!("Edit range action"),
        &["auto", "list", "add", "modify", "delete", "unlock"],
        Some("auto"),
    ),
    ParamSpec::optional("title", ParamKind::Text, t!("Range title"), ""),
    ParamSpec::optional("range", ParamKind::Text, t!("Editable cell range"), ""),
    ParamSpec::optional("password", ParamKind::Text, t!("Range password"), ""),
    ParamSpec::optional("newTitle", ParamKind::Text, t!("New range title"), ""),
    ParamSpec::optional("sheet", ParamKind::Text, t!("Sheet name"), ""),
];

const LOCK_CELL_PARAMS: &[ParamSpec] = &[
    ParamSpec::optional(
        "range",
        ParamKind::Text,
        t!("Cells to lock or unlock; empty uses the selection"),
        "",
    ),
    ParamSpec::optional(
        "locked",
        ParamKind::Logical,
        t!("Whether cells are locked"),
        "true",
    ),
    ParamSpec::optional("sheet", ParamKind::Text, t!("Sheet name"), ""),
];

/// Validate text for XML 1.0 compatibility (matching `annotation.rs`).
fn xml_text(text: &str) -> bool {
    text.chars().all(|c| {
        matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}')
    })
}

/// Produce an ISO 8601 UTC timestamp using `chrono`.
fn now_iso8601() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok());
    secs.and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map(|dt| dt.format("%Y-%m-%dT%H:%M:%S").to_string())
        .unwrap_or_else(|| "2026-01-01T00:00:00".to_owned())
}

/// The author used when none is given. The computer's account name is not used: it is
/// personal data the user did not choose to put in the file (and often not their name).
fn default_author() -> String {
    "Người dùng".to_owned()
}

fn resolve_author(p: &ValidatedParams) -> String {
    let raw = p
        .text("author")
        .map(|v| v.value().trim())
        .unwrap_or_default();
    if raw.is_empty() {
        default_author()
    } else {
        raw.to_owned()
    }
}

fn resolve_sheet_id(
    book: &Workbook,
    selection: &Selection,
    p: &ValidatedParams,
) -> Result<SheetId, Outcome> {
    let requested = p.text("sheet").map(|v| v.value().trim()).unwrap_or("");
    let target_name = if requested.is_empty() {
        selection.sheet.as_str()
    } else {
        requested
    };
    book.sheet_named(target_name)
        .map(Sheet::id)
        .ok_or_else(|| Outcome::failed(t!("No worksheet is available")))
}

fn resolve_cell(selection: &Selection, p: &ValidatedParams) -> Result<CellAddr, Outcome> {
    let raw = p.text("cell").map(|v| v.value().trim()).unwrap_or("");
    if raw.is_empty() {
        return Ok(selection.active_cell);
    }
    raw.parse::<CellAddr>().map_err(|e| {
        Outcome::failed_with(
            t!("Invalid cell address: {detail}"),
            [("detail", e.to_string())],
        )
    })
}

fn resolve_ranges(selection: &Selection, p: &ValidatedParams) -> Result<Vec<RangeAddr>, Outcome> {
    let raw = p.text("range").map(|v| v.value().trim()).unwrap_or("");
    if raw.is_empty() {
        return Ok(if selection.areas.is_empty() {
            vec![RangeAddr::single(selection.active_cell)]
        } else {
            selection.areas.clone()
        });
    }
    let mut areas = Vec::new();
    for piece in raw.split(',') {
        let trimmed = piece.trim();
        if trimmed.is_empty() {
            continue;
        }
        let area = trimmed.parse::<RangeAddr>().map_err(|e| {
            Outcome::failed_with(t!("Invalid range: {detail}"), [("detail", e.to_string())])
        })?;
        areas.push(area);
    }
    if areas.is_empty() {
        return Err(Outcome::failed(t!("Select at least one cell")));
    }
    Ok(areas)
}

fn parse_optional_bool(p: &ValidatedParams, name: &str) -> Result<Option<bool>, Outcome> {
    let raw = p.text(name).map(|v| v.value().trim()).unwrap_or("");
    if raw.is_empty() {
        return Ok(None);
    }
    match raw.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Ok(Some(true)),
        "false" | "0" | "no" => Ok(Some(false)),
        _ => Err(Outcome::failed(t!("Expected true or false"))),
    }
}

fn validate_comment_parts(text: &str, author: &str) -> Result<(), Outcome> {
    if text.trim().is_empty() {
        return Err(Outcome::failed(t!("Comment text cannot be empty.")));
    }
    if text.chars().count() > MAX_COMMENT_TEXT_CHARS
        || author.chars().count() > MAX_AUTHOR_CHARS
        || !xml_text(text)
        || !xml_text(author)
    {
        return Err(Outcome::failed(t!(
            "Comments allow 32767 text characters and 255 author characters, without invalid control characters"
        )));
    }
    Ok(())
}

/// Shared guard for cell value/formula writes on a protected sheet.
pub fn check_cell_write(book: &Workbook, sheet: &Sheet, addr: CellAddr) -> Result<(), Outcome> {
    if !sheet.protect_sheet {
        return Ok(());
    }
    let style_id = sheet.cells.get(addr).style;
    if !book.styles.get(style_id).protection.locked {
        return Ok(());
    }
    // An "allow edit range" opens its cells: at once without a password, or after it has
    // been unlocked with its password.
    let mut needs_password = false;
    let ranges: Vec<EditRange> = super::charts::load_json_name(book, EDIT_RANGES);
    for range in ranges.iter().filter(|r| r.sheet == sheet.name()) {
        if range.areas().any(|area| area.contains(addr)) {
            if range.hash.is_empty() || range.unlocked {
                return Ok(());
            }
            needs_password = true;
        }
    }
    if needs_password {
        return Err(Outcome::failed(t!(
            "This range needs its password before it can be edited. Unlock it in Allow Edit Ranges."
        )));
    }
    Err(Outcome::failed(t!(
        "This cell is protected and cannot be edited."
    )))
}

/// Cells a range check reads one by one; past this, only the stored cells and one empty cell
/// stand for the rest, since every empty cell shares the default style.
const MAX_CHECKED_CELLS: u64 = 1_000_000;

/// Guard for a command about to write a whole block: fails when any cell of `area` is a
/// locked cell of a protected sheet (outside an open "allow edit range").
pub fn check_range_write(book: &Workbook, sheet: &Sheet, area: RangeAddr) -> Result<(), Outcome> {
    if !sheet.protect_sheet {
        return Ok(());
    }
    let count = u64::from(area.row_count()).saturating_mul(u64::from(area.column_count()));
    if count <= MAX_CHECKED_CELLS {
        for row in area.top_row()..=area.bottom_row() {
            for column in area.left_column()..=area.right_column() {
                if let Ok(addr) = CellAddr::new(row, column) {
                    check_cell_write(book, sheet, addr)?;
                }
            }
        }
        return Ok(());
    }
    let mut stored = 0_u64;
    for (addr, _) in sheet.cells.iter().filter(|(a, _)| area.contains(*a)) {
        stored += 1;
        check_cell_write(book, sheet, addr)?;
    }
    if stored < count {
        // Some cell of the block is empty and carries the default style.
        let empty = (area.top_row()..=area.bottom_row())
            .flat_map(|r| (area.left_column()..=area.right_column()).map(move |c| (r, c)))
            .filter_map(|(r, c)| CellAddr::new(r, c).ok())
            .find(|a| sheet.cells.iter().all(|(b, _)| b != *a));
        if let Some(addr) = empty {
            check_cell_write(book, sheet, addr)?;
        }
    }
    Ok(())
}

/// What a cell holds for protection: a formula's text, not its cached result, and nothing for
/// a cell an array result spills into, since recalculation rewrites both.
fn written_content(cell: &vietcell_model::cells::Cell) -> Option<Result<&Value, &str>> {
    match &cell.content {
        vietcell_model::cells::CellContent::Value(Value::Blank)
        | vietcell_model::cells::CellContent::Spill { .. } => None,
        vietcell_model::cells::CellContent::Value(value) => Some(Ok(value)),
        vietcell_model::cells::CellContent::Formula { source, .. } => Some(Err(source.as_str())),
    }
}

/// The one check every cell write passes through, whatever command made it: compares each sheet
/// that was protected before the command with the same sheet after it, and fails on the first
/// locked cell whose content, format, merge, link, note, rule or table changed. Format-only
/// changes pass when the sheet allows `formatCells`.
///
/// `target` is the command's selection before it ran (sheet name, areas, active cell). A
/// command acting on a target that includes a locked cell fails as a whole: writing only its
/// unlocked cells would be a partial result the command never reports. Pass `None` for a
/// command that reports partial results itself (paste).
pub fn check_protected_writes(
    before: &Workbook,
    after: &Workbook,
    target: Option<(&str, &[RangeAddr], CellAddr)>,
) -> Result<(), Outcome> {
    for old in before.sheets().iter().filter(|s| s.protect_sheet) {
        let Some(new) = after.sheet(old.id()) else {
            continue;
        };
        let formats_allowed = check_structure_op(before, old, "formatCells").is_ok();
        let locked = |addr: CellAddr| check_cell_write(before, old, addr);
        let target_areas: Vec<RangeAddr> = match target {
            Some((sheet, areas, active)) if sheet == old.name() => {
                if areas.is_empty() {
                    vec![RangeAddr::new(active, active)]
                } else {
                    areas.to_vec()
                }
            }
            _ => Vec::new(),
        };
        let mut written_in_target = false;
        let mut addresses: BTreeSet<CellAddr> = old.cells.iter().map(|(a, _)| a).collect();
        addresses.extend(new.cells.iter().map(|(a, _)| a));
        for addr in addresses {
            let (was, is) = (old.cells.get(addr), new.cells.get(addr));
            let content = written_content(was) != written_content(is);
            let style = before.styles.get(was.style) != after.styles.get(is.style);
            if content || (style && !formats_allowed) {
                locked(addr)?;
                if target_areas.iter().any(|a| a.contains(addr)) {
                    written_in_target = true;
                }
            }
        }
        if written_in_target {
            for area in &target_areas {
                check_range_write(before, old, *area)?;
            }
        }
        let mut keyed: BTreeSet<CellAddr> = BTreeSet::new();
        for addr in old.hyperlinks.keys().chain(new.hyperlinks.keys()) {
            if old.hyperlinks.get(addr) != new.hyperlinks.get(addr) {
                keyed.insert(*addr);
            }
        }
        for addr in old.notes.keys().chain(new.notes.keys()) {
            if old.notes.get(addr) != new.notes.get(addr) {
                keyed.insert(*addr);
            }
        }
        for addr in keyed {
            locked(addr)?;
        }
        let mut areas: Vec<RangeAddr> = Vec::new();
        let old_merges: Vec<RangeAddr> = old.merges.areas().collect();
        let new_merges: Vec<RangeAddr> = new.merges.areas().collect();
        areas.extend(new_merges.iter().filter(|a| !old_merges.contains(a)));
        areas.extend(old_merges.iter().filter(|a| !new_merges.contains(a)));
        for v in &new.validations {
            if !old.validations.contains(v) {
                areas.extend(v.ranges.iter().copied());
            }
        }
        for v in &old.validations {
            if !new.validations.contains(v) {
                areas.extend(v.ranges.iter().copied());
            }
        }
        for t in &new.tables {
            if !old.tables.contains(t) {
                areas.push(t.range);
            }
        }
        for t in &old.tables {
            if !new.tables.contains(t) {
                areas.push(t.range);
            }
        }
        if !formats_allowed {
            // Compared as multisets: appending a rule identical to one already there is a write.
            let old_rules: Vec<_> = old.cf_rules.iter().map(|(_, r)| r).collect();
            let new_rules: Vec<_> = new.cf_rules.iter().map(|(_, r)| r).collect();
            fn count<T: PartialEq>(rules: &[&T], r: &T) -> usize {
                rules.iter().filter(|x| **x == r).count()
            }
            for r in &new_rules {
                if count(&new_rules, r) > count(&old_rules, r) {
                    areas.extend(r.ranges.iter().copied());
                }
            }
            for r in &old_rules {
                if count(&old_rules, r) > count(&new_rules, r) {
                    areas.extend(r.ranges.iter().copied());
                }
            }
        }
        for area in areas {
            check_range_write(before, old, area)?;
        }
    }
    Ok(())
}

/// The hidden name that keeps each sheet's "allow edit ranges".
const EDIT_RANGES: &str = "_vc_editranges";

/// The hidden name that keeps what a protected sheet still allows (inserting rows, …).
const SHEET_OPTIONS: &str = "_vc_sheetprot";

/// The protection options `review.protectSheet` takes that allow an operation.
const ALLOW_OPTIONS: [&str; 9] = [
    "formatCells",
    "formatColumns",
    "formatRows",
    "insertColumns",
    "insertRows",
    "deleteColumns",
    "deleteRows",
    "sort",
    "autofilter",
];

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct EditRange {
    sheet: String,
    title: String,
    ranges: String,
    #[serde(default)]
    hash: String,
    #[serde(default)]
    unlocked: bool,
}

impl EditRange {
    fn areas(&self) -> impl Iterator<Item = RangeAddr> + '_ {
        self.ranges
            .split(',')
            .filter_map(|a| a.trim().parse::<RangeAddr>().ok())
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct SheetOptions {
    sheet: String,
    #[serde(default)]
    allowed: Vec<String>,
}

/// Guard for an operation a protected sheet may still allow (`insertRows`, `deleteColumns`…).
pub fn check_structure_op(book: &Workbook, sheet: &Sheet, op: &str) -> Result<(), Outcome> {
    if !sheet.protect_sheet {
        return Ok(());
    }
    let options: Vec<SheetOptions> = super::charts::load_json_name(book, SHEET_OPTIONS);
    let allowed = options
        .iter()
        .find(|o| o.sheet == sheet.name())
        .is_some_and(|o| o.allowed.iter().any(|a| a == op));
    if allowed {
        Ok(())
    } else {
        Err(Outcome::failed(t!(
            "Operation is not allowed on a protected sheet."
        )))
    }
}

/// Shared guard for structural or annotation operations on a protected sheet.
pub fn check_sheet_operation(sheet: &Sheet) -> Result<(), Outcome> {
    if sheet.protect_sheet {
        return Err(Outcome::failed(t!(
            "Operation is not allowed on a protected sheet."
        )));
    }
    Ok(())
}

/// Shared guard for workbook structural edits (add/rename/move/copy/delete/hide sheets).
pub fn check_workbook_structure(book: &Workbook) -> Result<(), Outcome> {
    if book.protect_workbook {
        return Err(Outcome::failed(t!("Workbook structure is protected.")));
    }
    Ok(())
}

fn new_comment(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let text = match p.text("text") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let author = resolve_author(p);
    if let Err(outcome) = validate_comment_parts(text, &author) {
        return outcome;
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let addr = match resolve_cell(&selection, p) {
        Ok(addr) => addr,
        Err(outcome) => return outcome,
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_id = match resolve_sheet_id(book, &selection, p) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(outcome) = check_sheet_operation(sheet) {
        return outcome;
    }
    if !sheet.threads.contains_key(&addr) && sheet.threads.len() >= MAX_THREADS_PER_SHEET {
        return Outcome::failed(t!("A worksheet supports at most 100000 comment threads"));
    }
    let entry = CommentEntry::new(author, now_iso8601(), text);
    sheet.threads.insert(
        addr,
        CommentThread {
            entries: vec![entry],
        },
    );
    Outcome::Done
}

fn reply_comment(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let text = match p.text("text") {
        Ok(v) => v.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let author = resolve_author(p);
    if let Err(outcome) = validate_comment_parts(text, &author) {
        return outcome;
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let addr = match resolve_cell(&selection, p) {
        Ok(addr) => addr,
        Err(outcome) => return outcome,
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_id = match resolve_sheet_id(book, &selection, p) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(outcome) = check_sheet_operation(sheet) {
        return outcome;
    }
    let Some(thread) = sheet.threads.get_mut(&addr) else {
        return Outcome::failed(t!("This cell has no comment."));
    };
    thread.add(CommentEntry::new(author, now_iso8601(), text));
    Outcome::Done
}

fn resolve_comment(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let resolved = p.logical("resolved").map(|v| v.value()).unwrap_or(true);
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let addr = match resolve_cell(&selection, p) {
        Ok(addr) => addr,
        Err(outcome) => return outcome,
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_id = match resolve_sheet_id(book, &selection, p) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(outcome) = check_sheet_operation(sheet) {
        return outcome;
    }
    let Some(thread) = sheet.threads.get_mut(&addr) else {
        return Outcome::failed(t!("This cell has no comment."));
    };
    if thread.entries.is_empty() {
        return Outcome::failed(t!("This cell has no comment."));
    }
    for entry in &mut thread.entries {
        entry.resolved = resolved;
    }
    Outcome::Done
}

fn delete_comment(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let addr = match resolve_cell(&selection, p) {
        Ok(addr) => addr,
        Err(outcome) => return outcome,
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_id = match resolve_sheet_id(book, &selection, p) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(outcome) = check_sheet_operation(sheet) {
        return outcome;
    }
    if sheet.threads.remove(&addr).is_none() {
        return Outcome::failed(t!("This cell has no comment."));
    }
    Outcome::Done
}

fn step_comment(w: &mut dyn Workspace, forward: bool) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let list: Vec<(usize, String, CellAddr)> = book
        .sheets()
        .iter()
        .enumerate()
        .filter(|(_, sh)| sh.visibility() == Visibility::Visible)
        .flat_map(|(idx, sh)| {
            sh.threads
                .keys()
                .map(move |addr| (idx, sh.name().to_owned(), *addr))
        })
        .collect();
    let current_idx = book
        .sheets()
        .iter()
        .position(|sh| vietcell_model::sheet::name::equal(sh.name(), &selection.sheet))
        .unwrap_or(0);
    let here = (current_idx, selection.active_cell);
    let target = if forward {
        list.iter()
            .find(|(idx, _, addr)| (*idx, *addr) > here)
            .or_else(|| list.first())
    } else {
        list.iter()
            .rev()
            .find(|(idx, _, addr)| (*idx, *addr) < here)
            .or_else(|| list.last())
    };
    let Some((_, sheet_name, addr)) = target else {
        return Outcome::failed(t!("There are no comments in this workbook."));
    };
    let target_name = sheet_name.clone();
    let target_addr = *addr;
    match w.command_set_selection(Selection::new(target_name.clone(), target_addr)) {
        Ok(()) => Outcome::done_with_text(format!("{target_name}!{target_addr}"), Vec::new()),
        Err(reason) => Outcome::failed(reason),
    }
}

fn show_comments(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    if w.content().is_none() {
        return Outcome::failed(t!("No workbook is open"));
    }
    match parse_optional_bool(p, "on") {
        Ok(_) => Outcome::Done,
        Err(outcome) => outcome,
    }
}

fn convert_to_comments(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_ids: Vec<SheetId> = book
        .sheets()
        .iter()
        .filter(|sh| !sh.notes.is_empty())
        .map(Sheet::id)
        .collect();
    if sheet_ids.is_empty() {
        return Outcome::DoneWithContext {
            message: t!("Converted {count} notes to comments"),
            arguments: vec![("count", "0".to_owned())],
            warnings: Vec::new(),
        };
    }
    for &id in &sheet_ids {
        if let Some(sheet) = book.sheet(id)
            && let Err(outcome) = check_sheet_operation(sheet)
        {
            return outcome;
        }
    }
    let timestamp = now_iso8601();
    let fallback_author = default_author();
    let mut converted = 0usize;
    for id in sheet_ids {
        let Some(sheet) = book.sheet_mut(id) else {
            continue;
        };
        let notes = std::mem::take(&mut sheet.notes);
        for (addr, note) in notes {
            let author = if note.author.trim().is_empty() {
                fallback_author.clone()
            } else {
                note.author
            };
            let entry = CommentEntry::new(author, timestamp.clone(), note.text);
            sheet
                .threads
                .entry(addr)
                .or_insert_with(CommentThread::default)
                .add(entry);
            converted = converted.saturating_add(1);
        }
    }
    Outcome::DoneWithContext {
        message: t!("Converted {count} notes to comments"),
        arguments: vec![("count", converted.to_string())],
        warnings: Vec::new(),
    }
}

/// The hidden name that keeps each protected sheet's password hash, so the password still
/// applies after the file is saved and opened again.
const SHEET_PASSWORDS: &str = "_vc_sheetpw";

#[derive(serde::Serialize, serde::Deserialize)]
struct SheetPassword {
    sheet: String,
    hash: String,
}

/// Excel's legacy 16-bit sheet password hash, as four hex digits.
fn password_hash(password: &str) -> String {
    let bytes: Vec<u8> = password.chars().map(|c| (c as u32 & 0xFF) as u8).collect();
    let mut hash: u16 = 0;
    for &b in bytes.iter().rev() {
        hash = ((hash >> 14) & 1) | ((hash << 1) & 0x7FFF);
        hash ^= u16::from(b);
    }
    hash = ((hash >> 14) & 1) | ((hash << 1) & 0x7FFF);
    hash ^= bytes.len() as u16;
    hash ^= 0xCE4B;
    format!("{hash:04X}")
}

fn protect_sheet(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_id = match resolve_sheet_id(book, &selection, p) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if sheet.protect_sheet {
        return Outcome::failed(t!("The sheet is already protected. Unprotect it first."));
    }
    sheet.protect_sheet = true;
    let name = sheet.name().to_owned();
    let password = p
        .text("password")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let mut all: Vec<SheetPassword> = super::charts::load_json_name(book, SHEET_PASSWORDS);
    all.retain(|e| e.sheet != name);
    if !password.is_empty() {
        all.push(SheetPassword {
            sheet: name,
            hash: password_hash(&password),
        });
    }
    if let Err(o) = super::charts::store_json_name(book, SHEET_PASSWORDS, &all) {
        return o;
    }
    let Some(sheet_name) = book.sheet(sheet_id).map(|s| s.name().to_owned()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let allowed: Vec<String> = ALLOW_OPTIONS
        .iter()
        .filter(|name| p.logical(name).map(|v| v.value()).unwrap_or(false))
        .map(|name| (*name).to_owned())
        .collect();
    let mut options: Vec<SheetOptions> = super::charts::load_json_name(book, SHEET_OPTIONS);
    options.retain(|o| o.sheet != sheet_name);
    options.push(SheetOptions {
        sheet: sheet_name.clone(),
        allowed,
    });
    if let Err(o) = super::charts::store_json_name(book, SHEET_OPTIONS, &options) {
        return o;
    }
    // Protecting again locks every password range on the sheet again.
    let mut ranges: Vec<EditRange> = super::charts::load_json_name(book, EDIT_RANGES);
    if ranges.iter().any(|r| r.sheet == sheet_name && r.unlocked) {
        for r in ranges.iter_mut().filter(|r| r.sheet == sheet_name) {
            r.unlocked = false;
        }
        if let Err(o) = super::charts::store_json_name(book, EDIT_RANGES, &ranges) {
            return o;
        }
    }
    Outcome::Done
}

fn unprotect_sheet(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_id = match resolve_sheet_id(book, &selection, p) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let Some(name) = book.sheet(sheet_id).map(|s| s.name().to_owned()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut all: Vec<SheetPassword> = super::charts::load_json_name(book, SHEET_PASSWORDS);
    if let Some(entry) = all.iter().find(|e| e.sheet == name) {
        let given = p.text("password").map(|v| v.value()).unwrap_or("");
        if password_hash(given) != entry.hash {
            return Outcome::failed("Mật khẩu không đúng. Trang vẫn được bảo vệ.");
        }
    }
    all.retain(|e| e.sheet != name);
    if let Err(o) = super::charts::store_json_name(book, SHEET_PASSWORDS, &all) {
        return o;
    }
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    sheet.protect_sheet = false;
    Outcome::Done
}

fn protect_workbook(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let explicit = match parse_optional_bool(p, "on") {
        Ok(v) => v,
        Err(outcome) => return outcome,
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let on = explicit.unwrap_or(!book.protect_workbook);
    let password = p.text("password").map(|v| v.value()).unwrap_or("");
    let stored: Vec<WorkbookPassword> = super::charts::load_json_name(book, WORKBOOK_PASSWORD);
    if !on
        && book.protect_workbook
        && let Some(entry) = stored.first()
        && password_hash(password) != entry.hash
    {
        return Outcome::failed(t!(
            "The password is incorrect. The workbook is still protected."
        ));
    }
    let stored_is_empty = stored.is_empty();
    let keep: Vec<WorkbookPassword> = if on && !book.protect_workbook && !password.is_empty() {
        vec![WorkbookPassword {
            hash: password_hash(password),
        }]
    } else if on {
        stored
    } else {
        Vec::new()
    };
    let had_password = !stored_is_empty;
    if (had_password || !keep.is_empty())
        && let Err(o) = super::charts::store_json_name(book, WORKBOOK_PASSWORD, &keep)
    {
        return o;
    }
    book.protect_workbook = on;
    Outcome::Done
}

/// The hidden name that keeps the workbook protection password hash, never the password.
const WORKBOOK_PASSWORD: &str = "_vc_bookpw";

#[derive(serde::Serialize, serde::Deserialize)]
struct WorkbookPassword {
    hash: String,
}

fn allow_edit_ranges(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let requested_action = p.choice("action").map(|c| c.value()).unwrap_or("auto");
    let title = p
        .text("title")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let raw_range = p
        .text("range")
        .map(|v| v.value().trim().to_owned())
        .unwrap_or_default();
    let password = p
        .text("password")
        .map(|v| v.value().to_owned())
        .unwrap_or_default();
    let action = if requested_action == "auto" {
        if !raw_range.is_empty() || !title.is_empty() {
            "add"
        } else {
            "list"
        }
    } else {
        requested_action
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_id = match resolve_sheet_id(book, &selection, p) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let Some(sheet) = book.sheet(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let sheet_name = sheet.name().to_owned();
    if matches!(action, "add" | "modify" | "delete") && sheet.protect_sheet {
        return Outcome::failed(t!("Unprotect the sheet to change its edit ranges."));
    }
    let mut ranges: Vec<EditRange> = super::charts::load_json_name(book, EDIT_RANGES);
    let position = |ranges: &[EditRange]| {
        ranges
            .iter()
            .position(|r| r.sheet == sheet_name && r.title.eq_ignore_ascii_case(&title))
    };
    match action {
        "list" => {
            let listed: Vec<String> = ranges
                .iter()
                .filter(|r| r.sheet == sheet_name)
                .map(|r| format!("{} ({})", r.title, r.ranges))
                .collect();
            return Outcome::DoneWithContext {
                message: t!("Edit ranges: {list}"),
                arguments: vec![(
                    "list",
                    if listed.is_empty() {
                        "-".to_owned()
                    } else {
                        listed.join("; ")
                    },
                )],
                warnings: Vec::new(),
            };
        }
        "unlock" => {
            let Some(at) = position(&ranges) else {
                return Outcome::failed(t!("Specify the range title to unlock"));
            };
            if let Some(range) = ranges.get_mut(at) {
                if !range.hash.is_empty() && password_hash(&password) != range.hash {
                    return Outcome::failed(t!("The password is incorrect."));
                }
                range.unlocked = true;
            }
        }
        "add" => {
            let areas = match resolve_ranges(&selection, p) {
                Ok(a) => a,
                Err(outcome) => return outcome,
            };
            let title = if title.is_empty() {
                format!(
                    "Vùng {}",
                    ranges.iter().filter(|r| r.sheet == sheet_name).count() + 1
                )
            } else {
                title.clone()
            };
            if ranges
                .iter()
                .any(|r| r.sheet == sheet_name && r.title.eq_ignore_ascii_case(&title))
            {
                return Outcome::failed(t!("An edit range with this title already exists"));
            }
            ranges.push(EditRange {
                sheet: sheet_name.clone(),
                title,
                ranges: areas
                    .iter()
                    .map(|a| a.to_a1())
                    .collect::<Vec<_>>()
                    .join(","),
                hash: if password.is_empty() {
                    String::new()
                } else {
                    password_hash(&password)
                },
                unlocked: false,
            });
        }
        "modify" => {
            if title.is_empty() {
                return Outcome::failed(t!("Specify the range title to modify"));
            }
            let Some(at) = position(&ranges) else {
                return Outcome::failed(t!("Specify the range title to modify"));
            };
            let areas = if raw_range.is_empty() {
                None
            } else {
                match resolve_ranges(&selection, p) {
                    Ok(a) => Some(a),
                    Err(outcome) => return outcome,
                }
            };
            let new_title = p
                .text("newTitle")
                .map(|v| v.value().trim().to_owned())
                .unwrap_or_default();
            if let Some(range) = ranges.get_mut(at) {
                if let Some(areas) = areas {
                    range.ranges = areas
                        .iter()
                        .map(|a| a.to_a1())
                        .collect::<Vec<_>>()
                        .join(",");
                }
                if !password.is_empty() {
                    range.hash = password_hash(&password);
                }
                if !new_title.is_empty() {
                    range.title = new_title;
                }
            }
        }
        "delete" => {
            if title.is_empty() {
                return Outcome::failed(t!("Specify the range title to delete"));
            }
            let Some(at) = position(&ranges) else {
                return Outcome::failed(t!("Specify the range title to delete"));
            };
            ranges.remove(at);
        }
        _ => return Outcome::failed(t!("Unknown edit range action")),
    }
    match super::charts::store_json_name(book, EDIT_RANGES, &ranges) {
        Ok(()) => Outcome::Done,
        Err(o) => o,
    }
}

fn lock_cell(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let locked = p.logical("locked").map(|v| v.value()).unwrap_or(true);
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let areas = match resolve_ranges(&selection, p) {
        Ok(a) => a,
        Err(outcome) => return outcome,
    };
    let mut total: u64 = 0;
    let mut cells = BTreeSet::new();
    for area in &areas {
        let rows = u64::from(area.row_count());
        let cols = u64::from(area.column_count());
        total = total.saturating_add(rows.saturating_mul(cols));
        if total > MAX_LOCK_CELLS {
            return Outcome::failed(t!("Select at most 100000 cells for this operation"));
        }
        for row in area.top_row()..=area.bottom_row() {
            for col in area.left_column()..=area.right_column() {
                if let Ok(addr) = CellAddr::new(row, col) {
                    cells.insert(addr);
                }
            }
        }
    }
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let sheet_id = match resolve_sheet_id(book, &selection, p) {
        Ok(id) => id,
        Err(outcome) => return outcome,
    };
    let mut updates = Vec::with_capacity(cells.len());
    {
        let Some(sheet) = book.sheet(sheet_id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        if let Err(outcome) = check_sheet_operation(sheet) {
            return outcome;
        }
        for addr in cells {
            let cell = match sheet.cells.get(addr).try_clone() {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            updates.push((addr, cell));
        }
    }
    for (_, cell) in &mut updates {
        cell.style = book
            .styles
            .derive(cell.style, |style| style.protection.locked = locked);
    }
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    match sheet.cells.write_batch(updates) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}

/// Register all Review comments and protection commands.
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::EnablementFn,
        Undo,
        Recording,
        spec::RunFn,
    );
    let entries: [Entry; 13] = [
        (
            "review.newComment",
            t!("New comment"),
            NEW_COMMENT_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            Recording::Recordable,
            new_comment,
        ),
        (
            "review.replyComment",
            t!("Reply to comment"),
            REPLY_COMMENT_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            Recording::Recordable,
            reply_comment,
        ),
        (
            "review.resolveComment",
            t!("Resolve comment"),
            RESOLVE_COMMENT_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            Recording::Recordable,
            resolve_comment,
        ),
        (
            "review.deleteComment",
            t!("Delete comment"),
            DELETE_COMMENT_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            Recording::Recordable,
            delete_comment,
        ),
        (
            "review.previousComment",
            t!("Previous comment"),
            &[],
            spec::needs_document,
            Undo::ViewOnly,
            Recording::Recordable,
            |w, _| step_comment(w, false),
        ),
        (
            "review.nextComment",
            t!("Next comment"),
            &[],
            spec::needs_document,
            Undo::ViewOnly,
            Recording::Recordable,
            |w, _| step_comment(w, true),
        ),
        (
            "review.showComments",
            t!("Show comments"),
            SHOW_COMMENTS_PARAMS,
            spec::needs_document,
            Undo::ViewOnly,
            Recording::Recordable,
            show_comments,
        ),
        (
            "review.convertToComments",
            t!("Convert to comments"),
            &[],
            spec::needs_document,
            Undo::Undoable,
            Recording::Recordable,
            convert_to_comments,
        ),
        (
            "review.protectSheet",
            t!("Protect sheet"),
            PROTECT_SHEET_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            Recording::Excluded,
            protect_sheet,
        ),
        (
            "review.unprotectSheet",
            t!("Unprotect sheet"),
            UNPROTECT_SHEET_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            Recording::Excluded,
            unprotect_sheet,
        ),
        (
            "review.protectWorkbook",
            t!("Protect workbook"),
            PROTECT_WORKBOOK_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            Recording::Excluded,
            protect_workbook,
        ),
        (
            "review.allowEditRanges",
            t!("Allow edit ranges"),
            ALLOW_EDIT_RANGES_PARAMS,
            spec::needs_document,
            Undo::Undoable,
            Recording::Excluded,
            allow_edit_ranges,
        ),
        (
            "review.lockCell",
            t!("Lock cells"),
            LOCK_CELL_PARAMS,
            spec::needs_selection,
            Undo::Undoable,
            Recording::Recordable,
            lock_cell,
        ),
    ];
    for (id, label, params, enabled, undo, recording, run) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
            shortcut: None,
            params,
            enabled,
            undo,
            recording,
            run,
        })?;
    }
    Ok(())
}
