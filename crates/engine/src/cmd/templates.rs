//! Original Vietnamese classroom templates, built from model data rather than bundled files.
use super::*;
use crate::session::Selection;
use std::sync::Arc;
use vietcell_core::{addr::CellAddr, style::*, value::Value};
use vietcell_i18n::{Catalogue, t};
use vietcell_model::{Workbook, cells::Cell};
fn create(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
    let kind = match p.choice("template") {
        Ok(k) => k.value(),
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let catalogue = match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    let gradebook = kind == "gradebook";
    let name = catalogue.translate(if gradebook {
        t!("Gradebook")
    } else {
        t!("Class list")
    });
    let headers = if gradebook {
        [
            t!("Sequence number"),
            t!("Student ID"),
            t!("Full name"),
            t!("Mathematics"),
            t!("Literature"),
            t!("Notes"),
        ]
    } else {
        [
            t!("Sequence number"),
            t!("Student ID"),
            t!("Full name"),
            t!("Date of birth"),
            t!("Class"),
            t!("Phone number"),
        ]
    };
    let mut book = Workbook::default();
    let Some(id) = book.sheets().first().map(|s| s.id()) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = book.rename_sheet(id, name) {
        return Outcome::failed(e.to_string());
    }
    let mut header = Style::default();
    header.font.bold = true;
    header.font.color = Color::Rgb(0xffffff);
    header.fill = Fill::solid(Color::Rgb(0x08774d));
    header.align.wrap = true;
    let header = book.styles.intern(header);
    let text = Style {
        num_fmt: NumFmt::new("@"),
        ..Default::default()
    };
    let text = book.styles.intern(text);
    let date = Style {
        num_fmt: NumFmt::new("dd/mm/yyyy"),
        ..Default::default()
    };
    let date = book.styles.intern(date);
    let mut cells = Vec::new();
    for (col, label) in headers.iter().enumerate() {
        let address = match CellAddr::new(1, col as u32 + 1) {
            Ok(a) => a,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        let mut cell = Cell::value(Value::text(catalogue.translate(label)));
        cell.style = header;
        cells.push((address, cell));
    }
    for row in 2..=11 {
        for col in 1..=6 {
            let address = match CellAddr::new(row, col) {
                Ok(a) => a,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let mut cell = Cell::value(if col == 1 {
                Value::Number(f64::from(row - 1))
            } else {
                Value::Blank
            });
            if col == 2 || (!gradebook && col == 6) {
                cell.style = text;
            } else if !gradebook && col == 4 {
                cell.style = date;
            }
            cells.push((address, cell));
        }
    }
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    if let Err(e) = sheet.cells.write_batch(cells) {
        return Outcome::failed(e.to_string());
    }
    let address = match CellAddr::new(2, 3) {
        Ok(a) => a,
        Err(e) => return Outcome::failed(e.to_string()),
    };
    match w.command_open_document(
        Arc::new(book),
        Selection::new(name, address),
        Default::default(),
    ) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e),
    }
}
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    const PARAMS: &[ParamSpec] = &[ParamSpec::choice(
        "template",
        t!("Template"),
        &["gradebook", "classList"],
        None,
    )];
    let label = t!("New from template");
    registry.register(CommandSpec {
        id: CommandId::new("file.fromTemplate").map_err(|e| RegistryError::InvalidAlias {
            reason: e.to_string(),
        })?,
        label,
        description: label,
        menu: None,
        shortcut: None,
        params: PARAMS,
        enabled: spec::always,
        undo: Undo::ViewOnly,
        recording: Recording::Recordable,
        run: create,
    })
}
