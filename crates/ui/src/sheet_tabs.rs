//! Sheet controls are built from bindings; dialog fields come from the command schema.
use crate::{
    commands::bindings::{BINDINGS, PathKind},
    theme,
};
use egui::{Id, RichText};
use vietcell_engine::{
    Session,
    cmd::{CommandOutcome, ParamError, ParamKind, ParamSpec, ParamValues},
};
use vietcell_i18n::{Catalogue, t};
use vietcell_model::{Workbook, sheet::visibility::Visibility};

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
                        .unwrap_or_else(|| spec.default.unwrap_or_default().to_owned()),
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
                                    ui.label(function.signature);
                                });
                            }
                        });
                });
            }
            let scroll_fields = self.command == "page.setup";
            let mut picked_preset = None;
            let mut draw_fields = |ui: &mut egui::Ui| {
                for field in &mut self.fields {
                    let label = ui.label(cat.translate(field.spec.label));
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
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut field.value)
                                .id(Id::unique((self.command, field.spec.name))),
                        )
                        .labelled_by(label.id);
                        if self.focus_pending {
                            response.request_focus();
                            self.focus_pending = false;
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
