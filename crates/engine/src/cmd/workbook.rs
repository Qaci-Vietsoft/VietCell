//! Production commands used by the first native and headless clients.
use super::*;
use crate::session::{Selection, content::RetainedSize};
use std::sync::Arc;
use vietcell_core::{
    addr::CellAddr,
    serial::DateSystem,
    typed_input::{self, EntryConventions, TypedEntry},
};
use vietcell_i18n::t;
use vietcell_model::{Workbook, cells::CellContent};

impl RetainedSize for Workbook {
    fn retained_bytes(&self) -> usize {
        self.estimated_bytes()
    }
}

fn ready(_: State) -> Enabled {
    Enabled::Yes
}
fn document(state: State) -> Enabled {
    if state.has_document {
        Enabled::Yes
    } else {
        Enabled::No {
            reason: t!("No workbook is open"),
        }
    }
}
fn new(w: &mut dyn Workspace, _: &ValidatedParams) -> Outcome {
    let mut book = Workbook::default();
    let paper = w
        .locale()
        .map(|l| l.locale.default_paper.as_str())
        .unwrap_or("A4");
    if let Some(id) = book.sheets().first().map(|s| s.id())
        && let Some(sheet) = book.sheet_mut(id)
    {
        sheet.print = vietcell_model::print::PrintSettings::with_paper(paper);
    }
    let Some(sheet) = book.sheets().first() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let cell = match CellAddr::new(1, 1) {
        Ok(a) => a,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let selection = Selection::new(sheet.name(), cell);
    match w.command_open_document(Arc::new(book), selection, DateSystem::Y1900) {
        Ok(_) => Outcome::Done,
        Err(reason) => Outcome::failed(reason),
    }
}
pub(crate) fn set(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let (cell, text) = match (p.cell("cell"), p.text("text")) {
        (Ok(cell), Ok(text)) => (cell.value(), text.value()),
        _ => return Outcome::failed(t!("The cell edit parameters are invalid")),
    };
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let vietnamese = w.locale().is_none_or(|l| l.tag() == "vi-VN");
    let conventions = EntryConventions {
        date_system: w.date_system().unwrap_or_default(),
        ..EntryConventions::VIETNAMESE
    };
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(sheet_id) = book.sheet_named(&selection.sheet).map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    use vietcell_core::{style::NumFmt, typed_input::FormatHint};
    let original_style = book
        .sheet(sheet_id)
        .map(|s| s.cells.get(cell).style)
        .unwrap_or_default();
    let entry = if book.styles.get(original_style).num_fmt.as_str() == "@" && !text.is_empty() {
        TypedEntry::Value {
            value: vietcell_core::value::Value::text(text.strip_prefix('\'').unwrap_or(text)),
            hint: FormatHint::General,
        }
    } else {
        typed_input::resolve(text, conventions)
    };
    let (content, hint) = match entry {
        TypedEntry::Value { value, hint } => (CellContent::Value(value), hint),
        TypedEntry::Formula { source } => {
            let source = match crate::calculation::parse_entry(&source, vietnamese) {
                Ok(source) => source,
                Err(e) => return Outcome::failed(e),
            };
            (
                CellContent::Formula {
                    source,
                    cached: vietcell_core::value::Value::Blank,
                    dirty: true,
                },
                FormatHint::General,
            )
        }
    };
    let format = match hint {
        FormatHint::Date(_) => Some("dd/mm/yyyy"),
        FormatHint::DateTime(_) => Some("dd/mm/yyyy hh:mm:ss"),
        FormatHint::Time => Some("hh:mm:ss"),
        FormatHint::Percent => Some("0.00%"),
        _ => None,
    };
    let resolved_style = format.map_or(original_style, |format| {
        book.styles
            .derive(original_style, |style| style.num_fmt = NumFmt::new(format))
    });
    let Some(sheet) = book.sheet(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    // A locked cell on a protected sheet refuses every write, value or formula alike.
    if let Err(outcome) = super::review_protect::check_cell_write(book, sheet, cell) {
        return outcome;
    }
    let mut validation_warnings = Vec::new();
    if let CellContent::Value(ref value) = content {
        match super::controls::check_cell_write(sheet, cell, value) {
            Ok(warnings) => validation_warnings = warnings,
            Err(outcome) => return outcome,
        }
    }
    let Some(sheet) = book.sheet_mut(sheet_id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut updated = match sheet.cells.get(cell).try_clone() {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    updated.content = content;
    updated.style = resolved_style;
    match sheet.cells.set(cell, updated) {
        Ok(_) if validation_warnings.is_empty() => Outcome::Done,
        Ok(_) => Outcome::DoneWithWarnings {
            warnings: validation_warnings,
        },
        Err(e) => Outcome::failed(e.to_string()),
    }
}
fn select(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let cell = match p.cell("cell") {
        Ok(c) => c.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let mut selection = match w.selection() {
        Some(s) => s.clone(),
        None => return Outcome::failed(t!("No workbook is open")),
    };
    selection.active_cell = cell;
    selection.areas.clear();
    if let Ok(range) = p.text("range")
        && !range.value().is_empty()
    {
        let area = match range.value().parse::<vietcell_core::addr::RangeAddr>() {
            Ok(area) => area,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        if cell.row() < area.top_row()
            || cell.row() > area.bottom_row()
            || cell.column() < area.left_column()
            || cell.column() > area.right_column()
        {
            return Outcome::failed(t!("The active cell must be inside the selected range"));
        }
        selection.areas.push(area);
    }
    match w.command_set_selection(selection) {
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}
pub(crate) const EDIT_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("cell", ParamKind::Cell, t!("Cell address")),
    ParamSpec::required("text", ParamKind::Text, t!("Cell input")),
];
const SELECT_PARAMS: &[ParamSpec] = &[
    ParamSpec::required("cell", ParamKind::Cell, t!("Cell address")),
    ParamSpec::optional("range", ParamKind::Text, t!("Selected range"), ""),
];

/// The production registry is shared by every client; session controls are installed by Session.
fn find(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let query = p.text("query").map(|v| v.value()).unwrap_or_default();
    if query.trim().is_empty() || query.chars().count() > 32767 {
        return Outcome::failed(t!("Enter search text of up to 32767 characters"));
    }
    let ignore = p.logical("ignoreAccents").is_ok_and(|v| v.value());
    let query = vietcell_core::ord::search_key(query, ignore);
    if query.is_empty() {
        return Outcome::failed(t!("Enter search text of up to 32767 characters"));
    }
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let Some(book) = w
        .content()
        .and_then(|c| c.as_any().downcast_ref::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let mut first = None;
    let mut next = None;
    let active = (selection.active_cell.row(), selection.active_cell.column());
    // Scan stored cells only. Row/column tuples enforce row-major order independently
    // of the sparse store's band iteration order.
    for (address, cell) in sheet.cells.iter() {
        let text = vietcell_model::display::plain(cell.cached_value());
        if !vietcell_core::ord::search_key(&text, ignore).contains(&query) {
            continue;
        }
        let position = (address.row(), address.column());
        if first.is_none_or(|(p, _)| position < p) {
            first = Some((position, address));
        }
        if position > active && next.is_none_or(|(p, _)| position < p) {
            next = Some((position, address));
        }
    }
    let Some((_, address)) = next.or(first) else {
        return Outcome::failed(t!("No matching cell was found"));
    };
    match w.command_set_selection(Selection::new(selection.sheet, address)) {
        Ok(()) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}
pub fn registry() -> Result<Registry, RegistryError> {
    let mut registry = Registry::new();
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
        spec::EnablementFn,
        Undo,
    );
    const FIND: &[ParamSpec] = &[
        ParamSpec::required("query", ParamKind::Text, t!("Search text")),
        ParamSpec::optional(
            "ignoreAccents",
            ParamKind::Logical,
            t!("Ignore Vietnamese accents"),
            "false",
        ),
    ];
    let entries: [Entry; 4] = [
        (
            "edit.find",
            t!("Find next"),
            FIND,
            find,
            document,
            Undo::ViewOnly,
        ),
        (
            "file.new",
            t!("New workbook"),
            &[],
            new,
            ready,
            Undo::ViewOnly,
        ),
        (
            "cell.set",
            t!("Edit cell"),
            EDIT_PARAMS,
            set,
            document,
            Undo::Undoable,
        ),
        (
            "selection.set",
            t!("Select cell"),
            SELECT_PARAMS,
            select,
            document,
            Undo::ViewOnly,
        ),
    ];
    for (id, label, params, run, enabled, undo) in entries {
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
            recording: Recording::Recordable,
            run,
        })?;
    }
    super::sheet::register(&mut registry)?;
    super::data_locale::register(&mut registry)?;
    super::file::register(&mut registry)?;
    super::recovery::register(&mut registry)?;
    super::print::register(&mut registry)?;
    super::home::register(&mut registry)?;
    super::axis_format::register(&mut registry)?;
    super::templates::register(&mut registry)?;
    super::insert::register(&mut registry)?;
    super::annotation::register(&mut registry)?;
    super::clipboard::register(&mut registry)?;
    super::formula::register(&mut registry)?;
    super::names::register(&mut registry)?;
    super::assist_formula::register(&mut registry)?;
    super::assist_connect::register(&mut registry)?;
    super::sort::register(&mut registry)?;
    super::find::register(&mut registry)?;
    super::goto::register(&mut registry)?;
    super::fill::register(&mut registry)?;
    super::remove_duplicates::register(&mut registry)?;
    super::row_col_ops::register(&mut registry)?;
    super::controls::register(&mut registry)?;
    super::view::register(&mut registry)?;
    super::format_extra::register(&mut registry)?;
    super::cf_styles::register(&mut registry)?;
    super::review_protect::register(&mut registry)?;
    super::spelling_a11y::register(&mut registry)?;
    super::whatif_solver::register(&mut registry)?;
    super::auditing::register(&mut registry)?;
    super::data_cleanup::register(&mut registry)?;
    super::tables::register(&mut registry)?;
    super::filter_outline::register(&mut registry)?;
    super::charts::register(&mut registry)?;
    super::visual_objects::register(&mut registry)?;
    super::pivot::register(&mut registry)?;
    super::collab_extra::register(&mut registry)?;
    Ok(registry)
}
