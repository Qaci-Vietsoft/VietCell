//! Sheet controls are built from bindings; dialog fields come from the command schema.
use crate::{
    commands::bindings::{BINDINGS, PathKind},
    theme,
};
use egui::{Id, RichText};
use vietcell_engine::{
    Session,
    cmd::{ParamError, ParamKind, ParamSpec, ParamValues},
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
        })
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
            for field in &mut self.fields {
                let label = ui.label(cat.translate(field.spec.label));
                if self.command == "insert.symbol" {
                    crate::gridcraft::widgets::symbol_choices(ui, &mut field.value);
                }
                if field.spec.name == "scope" {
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
                        .selected_text(choice_label(cat, &field.value))
                        .show_ui(ui, |ui| {
                            for choice in field.spec.choices.iter().filter(|c| **c != "veryHidden")
                            {
                                ui.selectable_value(
                                    &mut field.value,
                                    (*choice).to_owned(),
                                    choice_label(cat, choice),
                                );
                            }
                        })
                        .response
                        .labelled_by(label.id);
                } else {
                    ui.add(
                        egui::TextEdit::singleline(&mut field.value)
                            .id(Id::unique((self.command, field.spec.name))),
                    )
                    .labelled_by(label.id);
                }
                if field.spec.name == "colour" {
                    ui.label(t!(
                        cat,
                        "Use six hexadecimal digits, or leave blank to clear"
                    ));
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
fn choice_label<'a>(cat: &'a Catalogue, value: &'a str) -> &'a str {
    match value {
        "visible" => t!(cat, "Visible"),
        "hidden" => t!(cat, "Hidden"),
        "manual" => t!(cat, "Manual calculation"),
        "automatic" => t!(cat, "Automatic calculation"),
        _ => value,
    }
}
