//! Bounded, undoable formatting over the current selection.
use super::*;
use std::collections::{BTreeSet, HashMap};
use vietcell_core::{addr::CellAddr, style::*};
use vietcell_i18n::t;
use vietcell_model::{Workbook, cells::CellContent};
enum Edit {
    Bold,
    Italic,
    Underline,
    Align(HAlign),
    Wrap,
    Fill,
    FontColour,
    FontName,
    FontSize,
    FontDelta(f32),
    Currency,
    Percent,
    NumberFormat,
    Decimals(i8),
    Clear,
    FillDown,
    FillRight,
    CopyFormat,
    ClearFormat,
}
fn selected(w: &dyn Workspace) -> Result<Vec<CellAddr>, Outcome> {
    let Some(selection) = w.selection() else {
        return Err(Outcome::failed(t!("No workbook is open")));
    };
    if selection.selected_cells() > 100_000 {
        return Err(Outcome::failed(t!(
            "Select at most 100000 cells for this operation"
        )));
    }
    if selection.areas.is_empty() {
        return Ok(vec![selection.active_cell]);
    }
    let mut cells = BTreeSet::new();
    for area in &selection.areas {
        for row in area.top_row()..=area.bottom_row() {
            for col in area.left_column()..=area.right_column() {
                let cell = CellAddr::new(row, col).map_err(|e| Outcome::failed(e.to_string()))?;
                cells.insert(cell);
            }
        }
    }
    Ok(cells.into_iter().collect())
}
fn apply(w: &mut dyn Workspace, p: &ValidatedParams, edit: Edit) -> Outcome {
    let addresses = match selected(w) {
        Ok(c) => c,
        Err(e) => return e,
    };
    let Some(selection) = w.selection().cloned() else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let colour = if matches!(edit, Edit::Fill | Edit::FontColour) {
        let code = p.text("colour").map(|v| v.value()).unwrap_or_default();
        if code.is_empty() {
            Color::Auto
        } else {
            match Color::from_hex(code) {
                Some(c) => c,
                None => return Outcome::failed(t!("Enter a six-digit hexadecimal colour")),
            }
        }
    } else {
        Color::Auto
    };
    let size = if matches!(edit, Edit::FontSize) {
        let n = p.number("size").map(|n| n.value()).unwrap_or(0.0);
        if !n.is_finite() || !(1.0..=409.0).contains(&n) {
            return Outcome::failed(t!("Font size must be between 1 and 409 points"));
        }
        n as f32
    } else {
        11.0
    };
    let font = p.text("font").map(|v| v.value()).unwrap_or_default();
    if matches!(edit, Edit::FontName) && (font.trim().is_empty() || font.chars().count() > 128) {
        return Outcome::failed(t!("Enter a font name with at most 128 characters"));
    }
    let code = p.text("code").map(|p| p.value()).unwrap_or_default();
    let source = p.cell("source").map(|p| p.value()).ok();
    if matches!(edit, Edit::NumberFormat)
        && (code.chars().count() > 255
            || code.chars().any(char::is_control)
            || vietcell_numfmt::Format::parse(code).is_err())
    {
        return Outcome::failed(t!(
            "Enter a valid number format code of up to 255 characters"
        ));
    }
    let Some(book) = w
        .command_content_mut()
        .and_then(|c| c.as_any_mut().downcast_mut::<Workbook>())
    else {
        return Outcome::failed(t!("No workbook is open"));
    };
    let Some(sheet) = book.sheet_named(&selection.sheet) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    let id = sheet.id();
    if matches!(edit, Edit::FillDown | Edit::FillRight) {
        for area in &selection.areas {
            if let Err(refused) = super::review_protect::check_range_write(book, sheet, *area) {
                return refused;
            }
        }
    }
    let active = book
        .styles
        .get(sheet.cells.get(selection.active_cell).style)
        .clone();
    let copied_style = source.map(|address| sheet.cells.get(address).style);
    let mut updates = Vec::new();
    let mut mapped = HashMap::new();
    for address in addresses {
        let Some(sheet) = book.sheet(id) else {
            return Outcome::failed(t!("No worksheet is available"));
        };
        let mut cell = match sheet.cells.get(address).try_clone() {
            Ok(c) => c,
            Err(e) => return Outcome::failed(e.to_string()),
        };
        if matches!(edit, Edit::Clear) {
            cell.content = CellContent::default();
        } else if matches!(edit, Edit::CopyFormat) {
            cell.style = copied_style.unwrap_or_default();
        } else if matches!(edit, Edit::ClearFormat) {
            cell.style = StyleId::DEFAULT;
        } else if matches!(edit, Edit::FillDown | Edit::FillRight) {
            let top = selection
                .areas
                .iter()
                .find(|r| {
                    address.row() >= r.top_row()
                        && address.row() <= r.bottom_row()
                        && address.column() >= r.left_column()
                        && address.column() <= r.right_column()
                })
                .map_or(selection.active_cell.row(), |r| r.top_row());
            let left = selection
                .areas
                .iter()
                .find(|r| {
                    address.row() >= r.top_row()
                        && address.row() <= r.bottom_row()
                        && address.column() >= r.left_column()
                        && address.column() <= r.right_column()
                })
                .map_or(selection.active_cell.column(), |r| r.left_column());
            let Ok(source) = (if matches!(edit, Edit::FillRight) {
                CellAddr::new(address.row(), left)
            } else {
                CellAddr::new(top, address.column())
            }) else {
                return Outcome::failed(t!("The cell edit parameters are invalid"));
            };
            let source_address = source;
            let source = sheet.cells.get(source);
            let formula = match &source.content {
                CellContent::Formula { source: text, .. } => {
                    let expr = match gridcraft_formula::parse(text) {
                        Ok(e) => e,
                        Err(e) => return Outcome::failed(e.to_string()),
                    };
                    Some(gridcraft_formula::print(
                        &gridcraft_formula::adjust::shift_relative(
                            expr,
                            i64::from(address.row()) - i64::from(source_address.row()),
                            i64::from(address.column()) - i64::from(source_address.column()),
                        ),
                    ))
                }
                _ => None,
            };
            let copied = match source.try_clone() {
                Ok(c) => c,
                Err(e) => return Outcome::failed(e.to_string()),
            };
            cell.content = copied.content;
            if let Some(source) = formula {
                cell.content = CellContent::Formula {
                    source,
                    cached: vietcell_core::value::Value::Blank,
                    dirty: true,
                };
            }
            cell.style = copied.style;
        } else {
            let style = if let Some(id) = mapped.get(&cell.style) {
                *id
            } else {
                let mut style = book.styles.get(cell.style).clone();
                match edit {
                    Edit::Bold => style.font.bold = !active.font.bold,
                    Edit::Italic => style.font.italic = !active.font.italic,
                    Edit::Underline => {
                        style.font.underline = if active.font.underline == Underline::None {
                            Underline::Single
                        } else {
                            Underline::None
                        }
                    }
                    Edit::Align(h) => style.align.h = h,
                    Edit::Wrap => style.align.wrap = !active.align.wrap,
                    Edit::Fill => {
                        style.fill = if colour == Color::Auto {
                            Fill::default()
                        } else {
                            Fill::solid(colour)
                        }
                    }
                    Edit::FontColour => style.font.color = colour,
                    Edit::FontName => style.font.name = font.trim().to_owned(),
                    Edit::FontSize => style.font.size = size,
                    Edit::FontDelta(delta) => {
                        style.font.size = (style.font.size + delta).clamp(8.0, 72.0);
                    }
                    Edit::Currency => style.num_fmt = NumFmt::new("#,##0\" ₫\""),
                    Edit::Percent => style.num_fmt = NumFmt::new("0.00%"),
                    Edit::NumberFormat => style.num_fmt = NumFmt::new(code),
                    Edit::Decimals(delta) => {
                        let code = style.num_fmt.as_str();
                        let decimals = code.split_once('.').map_or(0, |(_, tail)| {
                            tail.chars().take_while(|c| matches!(c, '0' | '#')).count()
                        });
                        let next = (decimals as i32 + i32::from(delta)).clamp(0, 8) as usize;
                        let mut code = if code.contains("#,##") {
                            "#,##0".to_owned()
                        } else {
                            "0".to_owned()
                        };
                        if next > 0 {
                            code.push('.');
                            code.push_str(&"0".repeat(next));
                        }
                        if style.num_fmt.as_str().contains('%') {
                            code.push('%');
                        }
                        if style.num_fmt.as_str().contains('₫') {
                            code.push_str("\" ₫\"");
                        }
                        style.num_fmt = NumFmt::new(&code);
                    }
                    Edit::Clear
                    | Edit::FillDown
                    | Edit::FillRight
                    | Edit::CopyFormat
                    | Edit::ClearFormat => {}
                }
                let id = book.styles.intern(style);
                mapped.insert(cell.style, id);
                id
            };
            cell.style = style;
        }
        updates.push((address, cell));
    }
    let Some(sheet) = book.sheet_mut(id) else {
        return Outcome::failed(t!("No worksheet is available"));
    };
    match sheet.cells.write_batch(updates) {
        Ok(_) => Outcome::Done,
        Err(e) => Outcome::failed(e.to_string()),
    }
}
macro_rules! edit_fn {
    ($name:ident,$edit:expr) => {
        fn $name(w: &mut dyn Workspace, p: &ValidatedParams) -> Outcome {
            apply(w, p, $edit)
        }
    };
}
edit_fn!(bold, Edit::Bold);
edit_fn!(italic, Edit::Italic);
edit_fn!(underline, Edit::Underline);
edit_fn!(left, Edit::Align(HAlign::Left));
edit_fn!(centre, Edit::Align(HAlign::Center));
edit_fn!(right, Edit::Align(HAlign::Right));
edit_fn!(wrap, Edit::Wrap);
edit_fn!(fill, Edit::Fill);
edit_fn!(font_colour, Edit::FontColour);
edit_fn!(font_name, Edit::FontName);
edit_fn!(font_size, Edit::FontSize);
edit_fn!(increase_font_size, Edit::FontDelta(1.0));
edit_fn!(decrease_font_size, Edit::FontDelta(-1.0));
edit_fn!(currency, Edit::Currency);
edit_fn!(percent, Edit::Percent);
edit_fn!(number_format, Edit::NumberFormat);
edit_fn!(more, Edit::Decimals(1));
edit_fn!(fewer, Edit::Decimals(-1));
edit_fn!(clear, Edit::Clear);
edit_fn!(fill_down, Edit::FillDown);
edit_fn!(fill_right, Edit::FillRight);
edit_fn!(copy_format, Edit::CopyFormat);
edit_fn!(clear_format, Edit::ClearFormat);
const COLOUR: &[ParamSpec] = &[ParamSpec::required(
    "colour",
    ParamKind::Text,
    t!("Colour in hexadecimal"),
)];
const FONT: &[ParamSpec] = &[ParamSpec::required(
    "font",
    ParamKind::Text,
    t!("Font name"),
)];
const SIZE: &[ParamSpec] = &[ParamSpec::required(
    "size",
    ParamKind::Number,
    t!("Font size in points"),
)];
const FORMAT_CODE: &[ParamSpec] = &[ParamSpec::required(
    "code",
    ParamKind::Text,
    t!("Number format code"),
)];
pub fn register(registry: &mut Registry) -> Result<(), RegistryError> {
    type Entry = (
        &'static str,
        &'static str,
        &'static [ParamSpec],
        spec::RunFn,
    );
    const SOURCE: &[ParamSpec] = &[ParamSpec::required(
        "source",
        ParamKind::Cell,
        t!("Source cell"),
    )];
    let entries: [Entry; 23] = [
        (
            "edit.formatPainter",
            t!("Copy formatting"),
            SOURCE,
            copy_format,
        ),
        (
            "home.clearFormat",
            t!("Clear formatting"),
            &[],
            clear_format,
        ),
        ("home.fillRight", t!("Fill right"), &[], fill_right),
        ("home.bold", t!("Bold"), &[], bold),
        ("home.italic", t!("Italic"), &[], italic),
        ("home.underline", t!("Underline"), &[], underline),
        ("home.alignLeft", t!("Align left"), &[], left),
        ("home.alignCenter", t!("Align centre"), &[], centre),
        ("home.alignRight", t!("Align right"), &[], right),
        ("home.wrapText", t!("Wrap text"), &[], wrap),
        ("home.fillColor", t!("Fill colour"), COLOUR, fill),
        ("home.fontColor", t!("Font colour"), COLOUR, font_colour),
        ("home.fontName", t!("Font name"), FONT, font_name),
        ("home.fontSize", t!("Font size"), SIZE, font_size),
        (
            "home.increaseFontSize",
            t!("Increase font size"),
            &[],
            increase_font_size,
        ),
        (
            "home.decreaseFontSize",
            t!("Decrease font size"),
            &[],
            decrease_font_size,
        ),
        ("home.currency", t!("Currency"), &[], currency),
        ("home.percent", t!("Percent"), &[], percent),
        (
            "home.numberFormat",
            t!("Custom number format"),
            FORMAT_CODE,
            number_format,
        ),
        ("home.decimalIncrease", t!("More decimals"), &[], more),
        ("home.decimalDecrease", t!("Fewer decimals"), &[], fewer),
        ("home.clear", t!("Clear"), &[], clear),
        ("home.fillDown", t!("Fill down"), &[], fill_down),
    ];
    for (id, label, params, run) in entries {
        registry.register(CommandSpec {
            id: CommandId::new(id).map_err(|e| RegistryError::InvalidAlias {
                reason: e.to_string(),
            })?,
            label,
            description: label,
            menu: None,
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
