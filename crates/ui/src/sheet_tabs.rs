//! Sheet controls are built from bindings; dialog fields come from the command schema.
use crate::{
    commands::bindings::{BINDINGS, PathKind},
    theme,
};
use egui::{Id, RichText};
use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr, a1::column_letters},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::{CommandOutcome, ParamError, ParamKind, ParamSpec, ParamValues},
};
use vietcell_i18n::{Catalogue, t};
use vietcell_model::{
    Workbook,
    sheet::{Sheet, visibility::Visibility},
};

pub enum Action {
    Activate(&'static str, String),
    Configure(&'static str),
}
pub fn draw(ui: &mut egui::Ui, session: &Session, cat: &Catalogue) -> Option<Action> {
    let document = session.active_document()?;
    let book = document.content().as_any().downcast_ref::<Workbook>()?;
    let mut action = None;
    ui.horizontal(|ui| {
        ui.menu_button(t!(cat, "Sheet actions"), |ui| {
            for binding in BINDINGS.iter().filter(|b| b.kind == PathKind::SheetMenu) {
                if ui.button(cat.translate(binding.label)).clicked() {
                    action = Some(Action::Configure(binding.command));
                    ui.close();
                }
            }
        });
        egui::ScrollArea::horizontal()
            .max_height(34.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for binding in BINDINGS.iter().filter(|b| b.kind == PathKind::SheetTab) {
                        for sheet in book
                            .sheets()
                            .iter()
                            .filter(|s| s.visibility() == Visibility::Visible)
                        {
                            let selected = document.selection().sheet == sheet.name();
                            let text = RichText::new(sheet.name()).color(if selected {
                                theme::APP_TINT
                            } else {
                                theme::TEXT
                            });
                            let response = ui
                                .add(
                                    egui::Button::selectable(selected, text)
                                        .fill(if selected {
                                            theme::CARD
                                        } else {
                                            theme::BACKGROUND
                                        })
                                        .stroke(egui::Stroke::NONE)
                                        .min_size(egui::vec2(72.0, 28.0)),
                                )
                                .on_hover_text(cat.translate(binding.label));
                            if selected {
                                ui.painter().line_segment(
                                    [response.rect.left_bottom(), response.rect.right_bottom()],
                                    egui::Stroke::new(2.0, theme::APP_TINT),
                                );
                            }
                            if let Some(colour) = sheet.tab_colour {
                                let strip = egui::Rect::from_min_max(
                                    response.rect.left_bottom() - egui::vec2(0.0, 3.0),
                                    response.rect.right_bottom(),
                                );
                                ui.painter()
                                    .rect_filled(strip, 0.0, theme::tab_colour(colour));
                            }
                            if response.clicked() {
                                action = Some(Action::Activate(
                                    binding.command,
                                    sheet.name().to_owned(),
                                ));
                            }
                        }
                    }
                });
            });
    });
    action
}

pub struct Dialog {
    pub command: &'static str,
    label: &'static str,
    fields: Vec<Field>,
    function_filter: String,
    focus_pending: bool,
    report: Option<CommandOutcome>,
    /// The block the dialog was opened on: the selection, or the data region around the
    /// active cell when only one cell is selected. Column pickers read its header row.
    block: RangeAddr,
    sheet: String,
}
struct Field {
    spec: ParamSpec,
    value: String,
}
pub enum DialogAction {
    Apply(Result<ParamValues, ParamError>),
    Cancel,
}

impl Dialog {
    pub fn new(command: &'static str, session: &Session, cat: &Catalogue) -> Option<Self> {
        let document = session.active_document()?;
        let book = document.content().as_any().downcast_ref::<Workbook>()?;
        let current = book.sheet_named(&document.selection().sheet)?;
        let spec = session.registry().find(command)?;
        let next_name = (1..=book.sheets().len().saturating_add(1))
            .map(|number| t!(cat, "Sheet {number}", number = number).text)
            .find(|name| book.sheet_named(name).is_none())
            .unwrap_or_default();
        let selection = document.selection();
        let active = selection.active_cell;
        let chosen = selection
            .areas
            .first()
            .copied()
            .filter(|r| !r.is_single_cell());
        let block = chosen.unwrap_or_else(|| {
            if REGION_COMMANDS.contains(&command) {
                region_around(current, active)
            } else {
                RangeAddr::new(active, active)
            }
        });
        let fields = spec
            .params
            .iter()
            .map(|spec| {
                let value = match spec.name {
                    key if command == "page.setup" => {
                        vietcell_engine::cmd::print::values(&current.print)
                            .remove(key)
                            .unwrap_or_default()
                    }
                    key if command == "insert.note" => current
                        .notes
                        .get(&document.selection().active_cell)
                        .map(|note| match key {
                            "text" => note.text.clone(),
                            "author" => note.author.clone(),
                            "width" => note.box_geometry.width_px.to_string(),
                            "height" => note.box_geometry.height_px.to_string(),
                            "columnOffset" => note.box_geometry.from.col.to_string(),
                            "rowOffset" => note.box_geometry.from.row.to_string(),
                            "visible" => note.visible.to_string(),
                            _ => spec.default.unwrap_or_default().to_owned(),
                        })
                        .unwrap_or_else(|| {
                            if key == "author" {
                                saved_author()
                            } else {
                                spec.default.unwrap_or_default().to_owned()
                            }
                        }),
                    "author" if matches!(command, "review.newComment" | "review.replyComment") => {
                        saved_author()
                    }
                    "mode" if command == "formula.calculationMode" => if book.manual_calculation {
                        "manual"
                    } else {
                        "automatic"
                    }
                    .into(),
                    "code" if command == "home.numberFormat" => book
                        .styles
                        .get(current.cells.get(document.selection().active_cell).style)
                        .num_fmt
                        .as_str()
                        .to_owned(),
                    "name" if matches!(command, "formula.defineName" | "formula.deleteName") => {
                        String::new()
                    }
                    "sheet" if command == "analysis.forecastSheet" => (1..)
                        .map(|n: u32| {
                            if n == 1 {
                                t!(cat, "Forecast").to_owned()
                            } else {
                                t!(cat, "Forecast {n}", n = n).text
                            }
                        })
                        .find(|name| book.sheet_named(name).is_none())
                        .unwrap_or_default(),
                    "sheet" => current.name().to_owned(),
                    "name" if command == "sheet.rename" => current.name().to_owned(),
                    "name" => next_name.clone(),
                    "position" => book
                        .sheets()
                        .iter()
                        .position(|s| s.id() == current.id())
                        .unwrap_or(0)
                        .saturating_add(1)
                        .to_string(),
                    "state" => "hidden".to_owned(),
                    "colour" => current
                        .tab_colour
                        .map_or_else(String::new, |[r, g, b]| format!("{r:02X}{g:02X}{b:02X}")),
                    _ => spec.default.unwrap_or_default().to_owned(),
                };
                let value = if value.is_empty() {
                    suggest(command, spec, current, block, active).unwrap_or(value)
                } else {
                    value
                };
                Field {
                    spec: spec.clone(),
                    value,
                }
            })
            .collect();
        Some(Self {
            command,
            label: spec.label,
            fields,
            function_filter: String::new(),
            focus_pending: true,
            report: None,
            block,
            sheet: selection.sheet.clone(),
        })
    }
    pub(crate) fn report(&mut self, outcome: CommandOutcome) {
        self.report = Some(outcome);
    }
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        session: &Session,
        cat: &Catalogue,
    ) -> Option<DialogAction> {
        let mut action = None;
        let book = session
            .active_document()
            .and_then(|d| d.content().as_any().downcast_ref::<Workbook>());
        let modal = egui::Modal::new(Id::unique("sheet-dialog")).show(ctx, |ui| {
            ui.set_min_width(360.0);
            ui.heading(cat.translate(self.label));
            if matches!(self.command, "row.format" | "column.format") {
                let limit = if self.command == "row.format" { vietcell_model::lines::MAX_ROW_HEIGHT } else { vietcell_engine::cmd::axis_format::MAX_COLUMN_SIZE };
                ui.label(t!(cat, "Use row ranges like 2:5, column ranges like B:D, or cell ranges. Separate areas with commas. Sizes use the spreadsheet locale: zero hides, 1 to {limit} pixels sets a size. Empty keeps existing sizes.", limit=limit).text);
                if self.command == "column.format" {
                    ui.label(t!(cat, "Column widths use whole pixels; fractional input is rounded and reported before saving."));
                }
            }
            match self.command {
                "edit.findAll" => { ui.label(t!(cat, "Search this sheet, or enter a range. The result lists up to 100 matching cells; searching formulas uses their stored expressions.")); }
                "edit.replace" => { ui.label(t!(cat, "Replace matching text cells in one undo step. Number and formula cells are kept and reported. Leave replacement text empty to remove matches.")); }
                "edit.fill" => { ui.label(t!(cat, "Select a block including its starting cells. Two numbers extend a series; dates and built-in Vietnamese day/month lists also continue.")); }
                "data.sort" => { ui.label(t!(cat, "Rows move together inside the chosen block. Choose the key columns and whether to preserve a header; expanding a narrow selection requires your choice.")); }
                "data.removeDuplicates" => { ui.label(t!(cat, "Keep the first matching row and move later rows up within the block. Letter case is ignored, Vietnamese accents are kept. Choose the comparison columns and header before applying.")); }
                _ => {}
            }
            if let Some(report) = &self.report { crate::shell::status::draw(ui, Some(report), false, cat); }
            if matches!(self.command, "formula.defineName" | "formula.deleteName") {
                ui.label(t!(cat, "Select a name to load its definition"));
                egui::ScrollArea::vertical()
                    .max_height(150.0)
                    .show(ui, |ui| {
                        for name in book
                            .into_iter()
                            .flat_map(|b| &b.names)
                            .filter(|n| !n.hidden)
                        {
                            let scope = name
                                .scope
                                .and_then(|id| book.and_then(|b| b.sheet(id)))
                                .map_or("", |s| s.name());
                            ui.push_id((&name.name, name.scope), |ui| {
                                ui.horizontal(|ui| {
                                    if ui.button(&name.name).clicked() {
                                        for field in &mut self.fields {
                                            field.value = match field.spec.name {
                                                "name" => name.name.clone(),
                                                "scope" => scope.into(),
                                                "definition" => {
                                                    vietcell_engine::calculation::display_formula(
                                                        &name.formula,
                                                        session
                                                            .locale()
                                                            .is_none_or(|l| l.tag() == "vi-VN"),
                                                    )
                                                }
                                                "replace" => "true".into(),
                                                _ => field.value.clone(),
                                            };
                                        }
                                    }
                                    ui.label(if scope.is_empty() {
                                        t!(cat, "Workbook scope")
                                    } else {
                                        scope
                                    });
                                });
                            });
                        }
                    });
            }
            if self.command == "formula.insertFunction" {
                ui.collapsing(t!(cat, "Function library"), |ui| {
                    let label = ui.label(t!(cat, "Search functions"));
                    ui.text_edit_singleline(&mut self.function_filter)
                        .labelled_by(label.id);
                    let filter = self.function_filter.to_ascii_uppercase();
                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .show(ui, |ui| {
                            for function in vietcell_engine::calculation::functions()
                                .iter()
                                .filter(|f| f.name.contains(&filter))
                            {
                                ui.horizontal(|ui| {
                                    if ui.button(function.name).clicked()
                                        && let Some(field) = self.fields.first_mut()
                                    {
                                        field.value = format!("{}()", function.name);
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(function.shown_signature());
                                        if vietcell_engine::function_help_vi::vietnamese()
                                            && !function.description_vi.is_empty()
                                        {
                                            ui.weak(&function.description_vi);
                                        }
                                    });
                                });
                            }
                        });
                });
            }
            // A long dialog scrolls inside the window instead of running off the bottom of it.
            let scroll_fields = self.command == "page.setup" || self.fields.len() > 7;
            let mut picked_preset = None;
            // Columns offered by the pickers come from the block the user is working on: the
            // source/range field as it now reads, else the block the dialog was opened on.
            let picker_block = self
                .fields
                .iter()
                .find(|f| matches!(f.spec.name, "source" | "range"))
                .and_then(|f| RangeAddr::parse_a1(f.value.trim()).ok())
                .unwrap_or(self.block);
            let columns = book
                .and_then(|b| b.sheet_named(&self.sheet))
                .map(|sheet| header_columns(sheet, picker_block))
                .unwrap_or_default();
            let command = self.command;
            let mut draw_fields = |ui: &mut egui::Ui| {
                for field in &mut self.fields {
                    // A tick box carries its own caption; a heading above it repeated it.
                    let label = if field.spec.kind == ParamKind::Logical {
                        ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())
                    } else {
                        ui.label(cat.translate(field.spec.label))
                    };
                    if self.command == "insert.symbol" {
                        crate::gridcraft::widgets::symbol_choices(ui, &mut field.value);
                    }
                    if self.command == "page.setup" && field.spec.name == "paper" {
                        egui::ComboBox::from_id_salt((self.command, field.spec.name))
                            .selected_text(&field.value)
                            .show_ui(ui, |ui| {
                                for (name, width, height) in vietcell_model::paper::PAPERS {
                                    let caption = t!(
                                        cat,
                                        "{paper} ({width} × {height} mm)",
                                        paper = name,
                                        width = format!("{:.1}", width / 72.0 * 25.4),
                                        height = format!("{:.1}", height / 72.0 * 25.4)
                                    )
                                    .text;
                                    ui.selectable_value(&mut field.value, name.to_owned(), caption);
                                }
                            })
                            .response
                            .labelled_by(label.id);
                    } else if field.spec.name == "scope" {
                        egui::ComboBox::from_id_salt((self.command, field.spec.name))
                            .selected_text(if field.value.is_empty() {
                                t!(cat, "Workbook scope")
                            } else {
                                &field.value
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut field.value,
                                    String::new(),
                                    t!(cat, "Workbook scope"),
                                );
                                for sheet in book.into_iter().flat_map(|b| b.sheets()) {
                                    ui.selectable_value(
                                        &mut field.value,
                                        sheet.name().to_owned(),
                                        sheet.name(),
                                    );
                                }
                            })
                            .response
                            .labelled_by(label.id);
                    } else if field.spec.name == "sheet" {
                        egui::ComboBox::from_id_salt((self.command, field.spec.name))
                            .selected_text(&field.value)
                            .show_ui(ui, |ui| {
                                for sheet in book
                                    .into_iter()
                                    .flat_map(|b| b.sheets())
                                    .filter(|s| s.visibility() != Visibility::VeryHidden)
                                {
                                    ui.selectable_value(
                                        &mut field.value,
                                        sheet.name().to_owned(),
                                        sheet.name(),
                                    );
                                }
                            })
                            .response
                            .labelled_by(label.id);
                    } else if field.spec.kind == ParamKind::Logical {
                        let mut value = field.value == "true";
                        if ui
                            .checkbox(&mut value, cat.translate(field.spec.label))
                            .changed()
                        {
                            field.value = value.to_string();
                        }
                    } else if field.spec.kind == ParamKind::Choice {
                        egui::ComboBox::from_id_salt((self.command, field.spec.name))
                            .selected_text(choice_label(
                                cat,
                                self.command,
                                field.spec.name,
                                &field.value,
                            ))
                            .show_ui(ui, |ui| {
                                for choice in
                                    field.spec.choices.iter().filter(|c| **c != "veryHidden")
                                {
                                    let response = ui.selectable_value(
                                        &mut field.value,
                                        (*choice).to_owned(),
                                        choice_label(cat, self.command, field.spec.name, choice),
                                    );
                                    if field.spec.name == "preset" && response.changed() {
                                        picked_preset = Some(field.value.clone());
                                    }
                                }
                            })
                            .response
                            .labelled_by(label.id);
                    } else if self.command == "insert.note" && field.spec.name == "text" {
                        ui.add(
                            egui::TextEdit::multiline(&mut field.value)
                                .desired_rows(5)
                                .desired_width(360.0)
                                .id(Id::unique((self.command, field.spec.name))),
                        )
                        .labelled_by(label.id);
                    } else {
                        let edit_id = Id::unique((self.command, field.spec.name));
                        let mut output = egui::TextEdit::singleline(&mut field.value)
                            .id(edit_id)
                            .password(field.spec.name == "password")
                            .show(ui);
                        // A field filled in from the selection is selected whole when it takes
                        // focus, as Excel's range boxes are, so typing replaces the suggestion
                        // instead of being appended to it. The field focused as the dialog opens
                        // is requested below, after `gained_focus` has been read for this frame,
                        // and already has focus on the next one, so it is selected here too.
                        let initial_focus = self.focus_pending;
                        if (output.response.gained_focus() || initial_focus)
                            && !field.value.is_empty()
                        {
                            let end = field.value.chars().count();
                            output.state.cursor.set_char_range(Some(
                                egui::text::CCursorRange::two(
                                    egui::text::CCursor::new(0),
                                    egui::text::CCursor::new(end),
                                ),
                            ));
                            output.state.store(ui.ctx(), edit_id);
                        }
                        let response = (*output.response).clone().labelled_by(label.id);
                        if self.focus_pending {
                            response.request_focus();
                            self.focus_pending = false;
                        }
                        if let Some(kind) = picker(command, field.spec.name)
                            && !columns.is_empty()
                        {
                            column_picker(ui, cat, command, field, kind, &columns, label.id);
                        }
                    }
                    if field.spec.name == "colour" {
                        ui.label(t!(
                            cat,
                            "Use six hexadecimal digits, or leave blank to clear"
                        ));
                    }
                    if field.spec.name == "timestamp"
                        && let Some(locale) = session.locale()
                    {
                        ui.label(crate::files::timestamp_hint(cat, &locale.locale));
                    }
                }
            };
            if scroll_fields {
                egui::ScrollArea::vertical()
                    .id_salt("command-fields")
                    .max_height((ctx.content_rect().height() - 190.0).clamp(120.0, 500.0))
                    .show(ui, draw_fields);
            } else {
                draw_fields(ui);
            }
            if let Some(preset) = picked_preset
                && let Some((headers, footers)) =
                    vietcell_engine::cmd::print::preset_fields(&preset)
            {
                let keys = [
                    "headerLeft",
                    "headerCenter",
                    "headerRight",
                    "footerLeft",
                    "footerCenter",
                    "footerRight",
                ];
                let replacements: std::collections::BTreeMap<_, _> = keys
                    .into_iter()
                    .zip(headers.into_iter().chain(footers))
                    .collect();
                for field in &mut self.fields {
                    if let Some(value) = replacements.get(field.spec.name) {
                        field.value = value.clone();
                    }
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(t!(cat, "Apply")).clicked() {
                    let schema: Vec<_> = self.fields.iter().map(|f| f.spec.clone()).collect();
                    action = Some(DialogAction::Apply(ParamValues::from_text(
                        &schema,
                        self.fields.iter().map(|f| (f.spec.name, f.value.as_str())),
                    )));
                }
                if ui.button(t!(cat, "Cancel")).clicked() {
                    action = Some(DialogAction::Cancel);
                }
            });
        });
        if action.is_none() && modal.should_close() {
            action = Some(DialogAction::Cancel);
        }
        action
    }
}
fn choice_label<'a>(cat: &'a Catalogue, command: &str, field: &str, value: &'a str) -> &'a str {
    match (command, field, value) {
        ("sheet.visibility", "state", "visible") => t!(cat, "Visible"),
        ("sheet.visibility", "state", "hidden") => t!(cat, "Hidden"),
        ("row.format" | "column.format", "visibility", "keep") => {
            t!(cat, "Keep current visibility")
        }
        ("row.format" | "column.format", "visibility", "hidden") => t!(cat, "Hidden"),
        ("row.format" | "column.format", "visibility", "visible") => t!(cat, "Visible"),
        ("formula.calculationMode", "mode", "manual") => t!(cat, "Manual calculation"),
        ("formula.calculationMode", "mode", "automatic") => t!(cat, "Automatic calculation"),
        ("edit.fill", "direction", "down") => t!(cat, "Fill down"),
        ("edit.fill", "direction", "up") => t!(cat, "Fill up"),
        ("edit.fill", "direction", "right") => t!(cat, "Fill right"),
        ("edit.fill", "direction", "left") => t!(cat, "Fill left"),
        ("data.sort", "expand", "ask") => t!(cat, "Ask before expanding"),
        ("data.sort", "expand", "yes") => t!(cat, "Expand to adjacent columns"),
        ("data.sort", "expand", "no") => t!(cat, "Keep selected columns only"),
        ("page.setup", "orientation", "portrait") => t!(cat, "Portrait"),
        ("page.setup", "orientation", "landscape") => t!(cat, "Landscape"),
        ("page.setup", "pageOrder", "down") => t!(cat, "Down then across"),
        ("page.setup", "pageOrder", "across") => t!(cat, "Across then down"),
        ("page.setup", "errors", "display") => t!(cat, "As displayed"),
        ("page.setup", "errors", "blank") => t!(cat, "Leave blank"),
        ("page.setup", "errors", "dash") => t!(cat, "Show a dash"),
        ("page.setup", "errors", "na") => t!(cat, "Show #N/A"),
        ("page.setup", "notes", "none") => t!(cat, "Do not print"),
        ("page.setup", "notes", "end") => t!(cat, "At the end of the sheet"),
        ("page.setup", "notes", "shown") => t!(cat, "Where shown on the sheet"),
        ("page.setup", "preset", "custom") => t!(cat, "Custom header/footer"),
        ("page.setup", "preset", "none") => t!(cat, "No header or footer"),
        ("page.setup", "preset", "page") => t!(cat, "Page numbers"),
        ("page.setup", "preset", "date") => t!(cat, "Sheet name and date"),
        ("page.setup", "preset", "file") => t!(cat, "File and sheet"),
        ("print.submit", "duplex", "default") => t!(cat, "Printer default"),
        ("print.submit", "duplex", "off") => t!(cat, "One-sided"),
        ("print.submit", "duplex", "long") => t!(cat, "Two-sided, long edge"),
        ("print.submit", "duplex", "short") => t!(cat, "Two-sided, short edge"),
        ("edit.goToSpecial", "kind", "blanks") => t!(cat, "Blank cells"),
        ("edit.goToSpecial", "kind", "constants") => t!(cat, "Constants"),
        ("edit.goToSpecial", "kind", "formulas") => t!(cat, "Formula cells"),
        ("edit.goToSpecial", "kind", "errors") => t!(cat, "Error cells"),
        ("edit.goToSpecial", "kind", "notes") => t!(cat, "Cells with notes"),
        ("edit.goToSpecial", "kind", "currentRegion") => t!(cat, "Current region"),
        ("edit.goToSpecial", "kind", "lastCell") => t!(cat, "Last cell"),
        ("data.validation", "kind", "list") => t!(cat, "List"),
        ("data.validation", "kind", "any") => t!(cat, "Any value"),
        ("data.validation", "kind", "clear") => t!(cat, "Clear validation"),
        ("data.validation", "kind", "integer") => t!(cat, "Whole number"),
        ("data.validation", "kind", "decimal") => t!(cat, "Decimal"),
        ("data.validation", "kind", "date") => t!(cat, "Date"),
        ("data.validation", "kind", "time") => t!(cat, "Time"),
        ("data.validation", "kind", "length") => t!(cat, "Text length"),
        ("data.validation", "kind", "custom") => t!(cat, "Custom formula"),
        ("data.validation", "mode", "stop") => t!(cat, "Stop"),
        ("data.validation", "mode", "warning") => t!(cat, "Warning"),
        ("data.validation", "mode", "info") => t!(cat, "Information"),
        _ => value,
    }
}

/// Commands that work on a whole block of data. Opened on a single cell, they start from the
/// data region around it, as Excel does for PivotTable, Sort, Chart and the like.
const REGION_COMMANDS: &[&str] = &[
    "pivot.create",
    "pivot.recommend",
    "chart.insert",
    "data.sort",
    "data.subtotal",
    "data.removeDuplicates",
    "data.advancedFilter",
    "data.filter",
    "data.columnStats",
    "data.cleanupSuggestions",
    "data.consolidate",
    "analysis.describe",
    "analysis.forecastSheet",
    "home.analyzeData",
    "sparkline.insert",
    "table.create",
    "insert.table",
    "whatif.dataTable",
];

/// The contiguous block of non-blank cells around `start`: Excel's current region.
fn region_around(sheet: &Sheet, start: CellAddr) -> RangeAddr {
    let has_data = |row: u32, col: u32| -> bool {
        CellAddr::new(row, col).is_ok_and(|a| *sheet.cells.get(a).cached_value() != Value::Blank)
    };
    if !has_data(start.row(), start.column()) {
        return RangeAddr::new(start, start);
    }
    let (mut top, mut bottom, mut left, mut right) =
        (start.row(), start.row(), start.column(), start.column());
    loop {
        let mut grew = false;
        if top > 1 && (left..=right).any(|c| has_data(top - 1, c)) {
            top -= 1;
            grew = true;
        }
        if bottom < MAX_ROW && (left..=right).any(|c| has_data(bottom + 1, c)) {
            bottom += 1;
            grew = true;
        }
        if left > 1 && (top..=bottom).any(|r| has_data(r, left - 1)) {
            left -= 1;
            grew = true;
        }
        if right < MAX_COLUMN && (top..=bottom).any(|r| has_data(r, right + 1)) {
            right += 1;
            grew = true;
        }
        if !grew || bottom.saturating_sub(top) > 200_000 {
            break;
        }
    }
    match (CellAddr::new(top, left), CellAddr::new(bottom, right)) {
        (Ok(a), Ok(b)) => RangeAddr::new(a, b),
        _ => RangeAddr::new(start, start),
    }
}

/// One column of a block: its letters and the caption in its header row.
struct HeaderColumn {
    letters: String,
    title: String,
    numeric: bool,
}

fn header_columns(sheet: &Sheet, block: RangeAddr) -> Vec<HeaderColumn> {
    let top = block.top_row();
    (block.left_column()
        ..=block
            .right_column()
            .min(block.left_column().saturating_add(255)))
        .filter_map(|col| {
            let letters = column_letters(col).ok()?;
            let title = CellAddr::new(top, col)
                .map(|a| vietcell_model::display::plain(sheet.cells.get(a).cached_value()))
                .unwrap_or_default()
                .trim()
                .to_owned();
            let numeric = CellAddr::new(top.saturating_add(1), col)
                .is_ok_and(|a| matches!(sheet.cells.get(a).cached_value(), Value::Number(_)));
            Some(HeaderColumn {
                letters,
                title,
                numeric,
            })
        })
        .collect()
}

fn cell_a1(row: u32, col: u32) -> Option<String> {
    CellAddr::new(row, col)
        .ok()
        .map(|a| RangeAddr::new(a, a).to_a1())
}

/// A starting value for a field, from what the user selected before opening the dialog.
fn suggest(
    command: &str,
    spec: &ParamSpec,
    sheet: &Sheet,
    block: RangeAddr,
    active: CellAddr,
) -> Option<String> {
    if matches!(
        command,
        "edit.findAll" | "edit.replace" | "edit.formatPainter" | "page.setup"
    ) {
        return None;
    }
    let block_a1 = block.to_a1();
    let below_header = || {
        CellAddr::new(block.top_row().saturating_add(1), block.left_column())
            .ok()
            .zip(CellAddr::new(block.bottom_row(), block.right_column()).ok())
            .map(|(a, b)| RangeAddr::new(a, b))
    };
    let headers = || header_columns(sheet, block);
    let active_letters = || {
        let col = if block.contains(active) {
            active.column()
        } else {
            block.left_column()
        };
        column_letters(col).ok()
    };
    match (command, spec.name) {
        ("analysis.forecastSheet", "values") => {
            let column = headers().into_iter().rev().find(|h| h.numeric)?;
            let first = format!("{}{}", column.letters, block.top_row().saturating_add(1));
            let last = format!("{}{}", column.letters, block.bottom_row());
            Some(format!("{first}:{last}"))
        }
        ("analysis.forecastSheet", _) => None,
        ("pivot.create" | "analysis.describe" | "data.consolidate", "destination") => {
            cell_a1(block.top_row(), block.right_column().saturating_add(2))
        }
        ("sparkline.insert", "source") => below_header()
            .filter(|_| block.row_count() > 1)
            .map(RangeAddr::to_a1)
            .or(Some(block_a1)),
        ("sparkline.insert", "destination") => {
            let top = if block.row_count() > 1 {
                block.top_row().saturating_add(1)
            } else {
                block.top_row()
            };
            let col = block.right_column().saturating_add(1);
            let a = CellAddr::new(top, col).ok()?;
            let b = CellAddr::new(block.bottom_row(), col).ok()?;
            Some(RangeAddr::new(a, b).to_a1())
        }
        ("pivot.create", "rows") => headers()
            .into_iter()
            .find(|h| !h.numeric && !h.title.is_empty())
            .map(|h| h.title),
        ("pivot.create", "values") => headers()
            .into_iter()
            .rev()
            .find(|h| h.numeric && !h.title.is_empty())
            .map(|h| h.title),
        ("data.sort", "keys") => active_letters().map(|l| format!("{l}:asc")),
        ("data.filterBy", "column") => active_letters(),
        (_, "range" | "source" | "sources" | "cells") => Some(block_a1),
        (_, "cell" | "targetCell" | "objective") => Some(RangeAddr::new(active, active).to_a1()),
        _ => None,
    }
}

/// How a field picks columns from the block's header row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Picker {
    /// Header captions, several separated by commas.
    Names,
    /// One header caption.
    Name,
    /// Column letters, several separated by commas.
    Letters,
    /// One column letter.
    Letter,
    /// Sort keys such as `B:asc`.
    SortKeys,
}

fn picker(command: &str, field: &str) -> Option<Picker> {
    Some(match (command, field) {
        ("pivot.create" | "pivot.update", "rows" | "columns" | "values" | "filters") => {
            Picker::Names
        }
        ("table.totalFunction" | "insert.slicer" | "table.insertSlicer", "column") => Picker::Name,
        ("data.removeDuplicates" | "data.subtotal", "columns") => Picker::Letters,
        ("data.subtotal", "groupBy") | ("data.filterBy", "column") => Picker::Letter,
        ("data.sort", "keys") => Picker::SortKeys,
        _ => return None,
    })
}

/// Add `token` to a comma-separated field, or replace a single-valued one.
fn put_token(value: &mut String, token: &str, many: bool, same_column: Option<&str>) {
    if !many {
        *value = token.to_owned();
        return;
    }
    let mut parts: Vec<String> = value
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .filter(|p| same_column.is_none_or(|col| p.split(':').next() != Some(col)))
        .map(ToOwned::to_owned)
        .collect();
    if !parts.iter().any(|p| p == token) {
        parts.push(token.to_owned());
    }
    *value = parts.join(", ");
}

/// A drop-down of the block's columns that fills a column field, so nobody has to type
/// header names or column letters.
fn column_picker(
    ui: &mut egui::Ui,
    cat: &Catalogue,
    command: &str,
    field: &mut Field,
    kind: Picker,
    columns: &[HeaderColumn],
    label_id: Id,
) {
    let mut chosen: Option<(String, Option<String>)> = None;
    let caption = |c: &HeaderColumn| {
        if c.title.is_empty() {
            t!(cat, "Column {letters}", letters = &c.letters).text
        } else {
            format!("{} – {}", c.letters, c.title)
        }
    };
    // Named by the field it fills, so a screen reader says which column list this is.
    let _picker = egui::ComboBox::from_id_salt((command, field.spec.name, "column-picker"))
        .selected_text(match kind {
            Picker::Names | Picker::Letters | Picker::SortKeys => {
                t!(cat, "+ Add a column from the data…")
            }
            Picker::Name | Picker::Letter => t!(cat, "Choose a column from the data…"),
        })
        .width(260.0)
        .show_ui(ui, |ui| {
            for c in columns {
                match kind {
                    Picker::SortKeys => {
                        if ui
                            .selectable_label(
                                false,
                                t!(cat, "{column} – ascending (A-Z)", column = caption(c)).text,
                            )
                            .clicked()
                        {
                            chosen = Some((format!("{}:asc", c.letters), Some(c.letters.clone())));
                        }
                        if ui
                            .selectable_label(
                                false,
                                t!(cat, "{column} – descending (Z-A)", column = caption(c)).text,
                            )
                            .clicked()
                        {
                            chosen = Some((format!("{}:desc", c.letters), Some(c.letters.clone())));
                        }
                    }
                    Picker::Names | Picker::Name => {
                        if !c.title.is_empty() && ui.selectable_label(false, caption(c)).clicked() {
                            chosen = Some((c.title.clone(), None));
                        }
                    }
                    Picker::Letters | Picker::Letter => {
                        if ui.selectable_label(false, caption(c)).clicked() {
                            chosen = Some((c.letters.clone(), None));
                        }
                    }
                }
            }
            if matches!(kind, Picker::Names | Picker::Letters | Picker::SortKeys)
                && !field.value.is_empty()
                && ui
                    .selectable_label(false, t!(cat, "Clear the choice"))
                    .clicked()
            {
                chosen = Some((String::new(), None));
            }
        })
        .response
        .labelled_by(label_id);
    if let Some((token, same_column)) = chosen {
        if token.is_empty() {
            field.value.clear();
        } else {
            let many = matches!(kind, Picker::Names | Picker::Letters | Picker::SortKeys);
            put_token(&mut field.value, &token, many, same_column.as_deref());
        }
    }
}

/// Excel's Sort dialog: levels of (column, direction) over the data block around the
/// selection, columns named by their header captions.
pub struct SortDialog {
    pub range: RangeAddr,
    pub header: bool,
    /// Column letters and captions of the block.
    pub columns: Vec<(String, String)>,
    /// Sort levels: index into `columns`, ascending.
    pub levels: Vec<(usize, bool)>,
}

impl SortDialog {
    /// The block the selection names (or the region around the active cell), its header
    /// captions, and one level on the active cell's column.
    pub fn new(sheet: &Sheet, selection: &vietcell_engine::session::Selection) -> Self {
        let active = selection.active_cell;
        let range = selection
            .areas
            .first()
            .copied()
            .filter(|r| r.cell_count() > 1)
            .unwrap_or_else(|| region_around(sheet, active));
        let columns: Vec<(String, String)> = header_columns(sheet, range)
            .into_iter()
            .map(|c| (c.letters, c.title))
            .collect();
        let first = (active.column().saturating_sub(range.left_column()) as usize)
            .min(columns.len().saturating_sub(1));
        Self {
            range,
            header: true,
            columns,
            levels: vec![(first, true)],
        }
    }

    /// The `keys` parameter of `data.sort`: "B:asc,C:desc".
    pub fn keys(&self) -> String {
        self.levels
            .iter()
            .filter_map(|(index, ascending)| {
                let (letters, _) = self.columns.get(*index)?;
                Some(format!(
                    "{letters}:{}",
                    if *ascending { "asc" } else { "desc" }
                ))
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    fn caption(&self, cat: &Catalogue, index: usize) -> String {
        self.columns
            .get(index)
            .map_or_else(String::new, |(letters, title)| {
                if self.header && !title.is_empty() {
                    format!("{} – {}", letters, title)
                } else {
                    t!(cat, "Column {letters}", letters = letters).text
                }
            })
    }

    /// Draw the dialog; `Some(true)` when the user chose Sort, `Some(false)` on Cancel.
    pub fn show(&mut self, ctx: &egui::Context, cat: &Catalogue) -> Option<bool> {
        let mut result = None;
        egui::Window::new(t!(cat, "Sort"))
            .collapsible(false)
            .resizable(false)
            .default_width(460.0)
            .show(ctx, |ui| {
                ui.label(t!(cat, "Data range: {range}", range = self.range.to_a1()).text);
                ui.checkbox(&mut self.header, t!(cat, "My data has headers"));
                ui.add_space(4.0);
                let mut remove = None;
                egui::Grid::new("sort-levels")
                    .num_columns(4)
                    .show(ui, |ui| {
                        for (at, level) in self.levels.clone().iter().enumerate() {
                            // Both drop-downs on the row are named by its caption.
                            let row = ui.label(if at == 0 {
                                t!(cat, "Sort by")
                            } else {
                                t!(cat, "Then by")
                            });
                            let mut chosen = level.0;
                            let _column = egui::ComboBox::from_id_salt(("sort-column", at))
                                .width(200.0)
                                .height(320.0)
                                .selected_text(self.caption(cat, chosen))
                                .show_ui(ui, |ui| {
                                    for index in 0..self.columns.len() {
                                        ui.selectable_value(
                                            &mut chosen,
                                            index,
                                            self.caption(cat, index),
                                        );
                                    }
                                })
                                .response
                                .labelled_by(row.id);
                            let mut ascending = level.1;
                            let _order = egui::ComboBox::from_id_salt(("sort-order", at))
                                .width(130.0)
                                .selected_text(if ascending {
                                    t!(cat, "Ascending")
                                } else {
                                    t!(cat, "Descending")
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut ascending,
                                        true,
                                        t!(cat, "Ascending (A-Z, smallest to largest)"),
                                    );
                                    ui.selectable_value(
                                        &mut ascending,
                                        false,
                                        t!(cat, "Descending (Z-A, largest to smallest)"),
                                    );
                                })
                                .response
                                .labelled_by(row.id);
                            if let Some(slot) = self.levels.get_mut(at) {
                                *slot = (chosen, ascending);
                            }
                            if self.levels.len() > 1 && ui.button("Xoá").clicked() {
                                remove = Some(at);
                            }
                            ui.end_row();
                        }
                    });
                if let Some(at) = remove {
                    self.levels.remove(at);
                }
                if self.levels.len() < 8 && ui.button(t!(cat, "Add level")).clicked() {
                    let next = self
                        .levels
                        .last()
                        .map_or(0, |l| (l.0 + 1) % self.columns.len().max(1));
                    self.levels.push((next, true));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(t!(cat, "Sort")).clicked() {
                        result = Some(true);
                    }
                    if ui.button("Huỷ").clicked() {
                        result = Some(false);
                    }
                });
            });
        result
    }
}

/// Where the comment author name is remembered: the per-user VietCell settings folder.
fn author_path() -> Option<std::path::PathBuf> {
    let nonempty = |key| std::env::var_os(key).filter(|value| !value.is_empty());
    let base = nonempty("APPDATA")
        .map(std::path::PathBuf::from)
        .or_else(|| nonempty("XDG_CONFIG_HOME").map(std::path::PathBuf::from))
        .or_else(|| nonempty("HOME").map(|home| std::path::Path::new(&home).join(".config")))?;
    Some(base.join("VietCell").join("comment-author"))
}

/// The author name last typed for a comment or note, or empty when none was.
pub fn saved_author() -> String {
    author_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|name| name.trim().chars().take(255).collect())
        .unwrap_or_default()
}

/// Keep the author name typed for a comment or note for the next one.
pub fn remember_author(name: &str) {
    let name = name.trim();
    if name.is_empty() || name == saved_author() {
        return;
    }
    if let Some(path) = author_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, name);
    }
}
