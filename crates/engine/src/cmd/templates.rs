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
    // A handful of filled example rows -- real Vietnamese student names and plausible values --
    // so the template opens showing what it is for, not an empty grid of headers the user has
    // to guess how to fill. The remaining rows of the ten stay blank for the user's own data.
    const GRADEBOOK_SAMPLE: [(&str, &str, f64, f64); 5] = [
        ("HS001", "Nguyễn Văn An", 8.5, 7.0),
        ("HS002", "Trần Thị Bình", 9.0, 8.5),
        ("HS003", "Lê Hoàng Cường", 6.5, 7.5),
        ("HS004", "Phạm Thị Dung", 7.5, 9.0),
        ("HS005", "Hoàng Văn Em", 8.0, 6.5),
    ];
    const CLASS_LIST_SAMPLE: [(&str, &str, &str, &str, &str); 5] = [
        ("HS001", "Nguyễn Văn An", "15/03/2014", "6A1", "0901234501"),
        ("HS002", "Trần Thị Bình", "22/07/2014", "6A1", "0901234502"),
        ("HS003", "Lê Hoàng Cường", "08/11/2013", "6A1", "0901234503"),
        ("HS004", "Phạm Thị Dung", "30/01/2014", "6A1", "0901234504"),
        ("HS005", "Hoàng Văn Em", "19/05/2014", "6A1", "0901234505"),
    ];
    for row in 2..=11 {
        for col in 1..=6 {
            let address = match CellAddr::new(row, col) {
                Ok(a) => a,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            let sample_idx = (row - 2) as usize;
            let value = match (gradebook, col) {
                (_, 1) => Value::Number(f64::from(row - 1)),
                (true, 2) => GRADEBOOK_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::text(s.0)),
                (true, 3) => GRADEBOOK_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::text(s.1)),
                (true, 4) => GRADEBOOK_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::Number(s.2)),
                (true, 5) => GRADEBOOK_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::Number(s.3)),
                (false, 2) => CLASS_LIST_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::text(s.0)),
                (false, 3) => CLASS_LIST_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::text(s.1)),
                (false, 4) => CLASS_LIST_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::text(s.2)),
                (false, 5) => CLASS_LIST_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::text(s.3)),
                (false, 6) => CLASS_LIST_SAMPLE
                    .get(sample_idx)
                    .map_or(Value::Blank, |s| Value::text(s.4)),
                _ => Value::Blank,
            };
            let mut cell = Cell::value(value);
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
