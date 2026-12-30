// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ArtCraft Team and the GridCraft contributors
// Adapted from GridCraft's ribbon.rs at 0f2589bfef85b5a6abb4feef6ec3ce2831215e40.
// See third_party/gridcraft/LICENSE-MIT and ATTRIBUTION.md.
//! Ribbon layout and widgets from GridCraft, with VietCell command and locale adapters.
use super::{
    icons::{self, Icon},
    theme::{self, Tokens},
    widgets,
};
use egui::{Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use vietcell_engine::{
    Session,
    cmd::{ParamValue, ParamValues, State},
};
use vietcell_i18n::{Catalogue, t};

pub const TABS: &[(&str, &str)] = &[
    ("Home", t!("Home")),
    ("Insert", t!("Insert")),
    ("Draw", t!("Draw")),
    ("PageLayout", t!("Page layout")),
    ("Formulas", t!("Formulas")),
    ("Data", t!("Data")),
    ("Review", t!("Review")),
    ("View", t!("View")),
    ("Automate", t!("Automate")),
    ("TableDesign", t!("Table design")),
];

pub struct RibbonState {
    pub tab: &'static str,
    pub collapsed: bool,
}

impl Default for RibbonState {
    fn default() -> Self {
        Self {
            tab: "Home",
            collapsed: false,
        }
    }
}

pub enum Action {
    Run(&'static str),
    RunWith(&'static str, ParamValues),
    Configure(&'static str),
    /// Fit the selected rows (`true`) or columns (`false`) to their content.
    Autofit(bool),
}

struct Control {
    group: &'static str,
    id: &'static str,
    label: &'static str,
    icon: Icon,
    big: bool,
}

macro_rules! control {
    ($group:expr,$id:literal,$label:expr,$icon:ident) => {
        Control {
            group: $group,
            id: $id,
            label: $label,
            icon: Icon::$icon,
            big: false,
        }
    };
    ($group:expr,$id:literal,$label:expr,$icon:ident,large) => {
        Control {
            group: $group,
            id: $id,
            label: $label,
            icon: Icon::$icon,
            big: true,
        }
    };
}

// The grouping and command/icon pairings follow GridCraft's ribbon modules. Missing engine
// commands remain visible but disabled; they are never registered as successful placeholders.
const HOME: &[Control] = &[
    control!(t!("Clipboard"), "edit.paste", t!("Paste"), Paste, large),
    control!(
        t!("Clipboard"),
        "edit.pasteSpecial",
        t!("Paste Special..."),
        Paste
    ),
    control!(t!("Clipboard"), "edit.cut", t!("Cut"), Cut),
    control!(t!("Clipboard"), "edit.copy", t!("Copy"), Copy),
    control!(
        t!("Clipboard"),
        "edit.formatPainter",
        t!("Copy formatting"),
        Brush
    ),
    control!(t!("Font"), "home.bold", t!("Bold"), Bold),
    control!(t!("Font"), "home.fontName", t!("Font name"), Format),
    control!(t!("Font"), "home.fontSize", t!("Font size"), Format),
    control!(t!("Font"), "home.italic", t!("Italic"), Italic),
    control!(t!("Font"), "home.underline", t!("Underline"), Underline),
    control!(t!("Font"), "home.borders", t!("Borders"), Borders),
    control!(t!("Font"), "home.fillColor", t!("Fill colour"), Fill),
    control!(t!("Font"), "home.fontColor", t!("Font colour"), FontColor),
    control!(
        t!("Alignment"),
        "home.alignLeft",
        t!("Align left"),
        AlignLeft
    ),
    control!(
        t!("Alignment"),
        "home.alignCenter",
        t!("Align centre"),
        AlignCenter
    ),
    control!(
        t!("Alignment"),
        "home.alignRight",
        t!("Align right"),
        AlignRight
    ),
    control!(t!("Alignment"), "home.wrapText", t!("Wrap text"), Wrap),
    control!(
        t!("Alignment"),
        "home.mergeCenter",
        t!("Merge cells"),
        Merge
    ),
    control!(t!("Number"), "home.currency", t!("Currency"), Currency),
    control!(t!("Number"), "home.percent", t!("Percent"), Percent),
    control!(
        t!("Number"),
        "home.numberFormat",
        t!("Custom format"),
        Format
    ),
    control!(
        t!("Number"),
        "home.decimalIncrease",
        t!("More decimals"),
        DecInc
    ),
    control!(
        t!("Number"),
        "home.decimalDecrease",
        t!("Fewer decimals"),
        DecDec
    ),
    control!(
        t!("Styles"),
        "home.conditionalFormat",
        t!("Conditional formatting"),
        CondFormat,
        large
    ),
    control!(
        t!("Styles"),
        "home.formatAsTable",
        t!("Format table"),
        FormatTable,
        large
    ),
    control!(t!("Cells"), "sheet.add", t!("Add sheet"), Insert),
    control!(t!("Cells"), "sheet.copy", t!("Duplicate sheet"), Copy),
    control!(t!("Cells"), "sheet.delete", t!("Remove sheet"), Delete),
    control!(t!("Cells"), "sheet.rename", t!("Change sheet name"), Format),
    control!(t!("Cells"), "row.format", t!("Format rows"), Format),
    control!(t!("Cells"), "column.format", t!("Format columns"), Format),
    control!(t!("Editing"), "home.autoSum", t!("Auto sum"), Sum),
    control!(t!("Editing"), "home.fillDown", t!("Fill down"), FillDown),
    control!(t!("Editing"), "home.fillRight", t!("Fill right"), FillDown),
    control!(
        t!("Editing"),
        "home.clearFormat",
        t!("Clear formatting"),
        Eraser
    ),
    control!(t!("Editing"), "home.clear", t!("Clear"), Eraser),
    control!(t!("Editing"), "data.sort", t!("Sort rows"), SortFilter),
    control!(t!("Editing"), "edit.find", t!("Find"), Find),
    control!(t!("Editing"), "edit.findAll", t!("Find all"), Find),
    control!(t!("Editing"), "edit.replace", t!("Replace"), Find),
    control!(t!("Editing"), "edit.goTo", t!("Go To..."), Find),
    control!(
        t!("Editing"),
        "edit.goToSpecial",
        t!("Go To Special..."),
        Find
    ),
    control!(t!("Editing"), "edit.fill", t!("Fill series"), FillDown),
];

const DRAW: &[Control] = &[
    control!(t!("Drawing"), "draw.pen", t!("Pen"), Pen, large),
    control!(
        t!("Drawing"),
        "object.insertShape",
        t!("Shapes"),
        Shapes,
        large
    ),
];

const DATA: &[Control] = &[
    control!(
        t!("Import"),
        "file.importCsv",
        t!("Import CSV"),
        Folder,
        large
    ),
    control!(
        t!("Sort and filter"),
        "data.sort",
        t!("Sort"),
        SortFilter,
        large
    ),
    control!(
        t!("Sort and filter"),
        "data.filter",
        t!("Filter"),
        Filter,
        large
    ),
    control!(
        t!("Sort and filter"),
        "data.clearFilter",
        t!("Clear"),
        Eraser
    ),
    control!(t!("Sort and filter"), "data.reapply", t!("Reapply"), Redo),
    control!(
        t!("Data tools"),
        "data.textToColumns",
        t!("Split text"),
        TextColumns
    ),
    control!(
        t!("Data tools"),
        "data.flashFill",
        t!("Flash Fill"),
        FillDown
    ),
    control!(
        t!("Data tools"),
        "data.removeDuplicates",
        t!("Remove duplicates"),
        Duplicates
    ),
    control!(
        t!("Data tools"),
        "data.trimWhitespace",
        t!("Trim whitespace"),
        Eraser
    ),
    control!(
        t!("Data tools"),
        "data.columnStats",
        t!("Column stats"),
        Calc
    ),
    control!(
        t!("Data tools"),
        "data.validation",
        t!("Data validation"),
        Validation
    ),
    control!(
        t!("Forecast"),
        "whatif.goalSeek",
        t!("Goal Seek"),
        Calc,
        large
    ),
    control!(
        t!("Forecast"),
        "analysis.forecastSheet",
        t!("Forecast Sheet"),
        ChartLine,
        large
    ),
    control!(t!("Outline"), "data.group", t!("Group"), Group),
    control!(t!("Outline"), "data.ungroup", t!("Ungroup"), Ungroup),
    control!(t!("Outline"), "data.subtotal", t!("Subtotal"), Subtotal),
];

const REVIEW: &[Control] = &[
    control!(
        t!("Review"),
        "review.spelling",
        t!("Spelling"),
        Spell,
        large
    ),
    control!(
        t!("Review"),
        "review.workbookStatistics",
        t!("Workbook Statistics"),
        Calc,
        large
    ),
    control!(
        t!("Review"),
        "review.checkAccessibility",
        t!("Check Accessibility"),
        Validation,
        large
    ),
    control!(
        t!("Review"),
        "review.translate",
        t!("Translate"),
        Spell,
        large
    ),
    control!(
        t!("Notes"),
        "review.newComment",
        t!("Comment"),
        Comment,
        large
    ),
    control!(t!("Notes"), "insert.note", t!("Edit note"), Note, large),
    control!(
        t!("Protection"),
        "review.protectSheet",
        t!("Protect sheet"),
        Lock,
        large
    ),
    control!(
        t!("Protection"),
        "review.protectWorkbook",
        t!("Protect workbook"),
        Book,
        large
    ),
];

const VIEW: &[Control] = &[
    control!(t!("Views"), "view.normal", t!("Normal view"), Normal, large),
    control!(
        t!("Views"),
        "view.pageBreakPreview",
        t!("Page Break Preview"),
        PageBreak,
        large
    ),
    control!(
        t!("Views"),
        "view.pageLayout",
        t!("Page layout"),
        PageLayout,
        large
    ),
    control!(t!("Show"), "view.gridlines", t!("Gridlines"), Gridlines),
    control!(t!("Show"), "view.headings", t!("Headings"), Table),
    control!(t!("Zoom"), "view.zoom", t!("Zoom"), Zoom, large),
    control!(t!("Zoom"), "view.zoom100", "100%", Search, large),
    control!(t!("Window"), "view.freezePanes", t!("Freeze panes"), Freeze),
    control!(
        t!("Window"),
        "view.freezeTopRow",
        t!("Freeze Top Row"),
        Freeze
    ),
    control!(
        t!("Window"),
        "view.freezeFirstColumn",
        t!("Freeze First Column"),
        Freeze
    ),
    control!(
        t!("Window"),
        "view.unfreezePanes",
        t!("Unfreeze Panes"),
        Freeze
    ),
    control!(t!("Sheets"), "sheet.move", t!("Reorder sheets"), Sheet),
    control!(
        t!("Sheets"),
        "sheet.visibility",
        t!("Show or hide sheets"),
        Sheet
    ),
    control!(
        t!("Sheets"),
        "sheet.tabColour",
        t!("Colour sheet tab"),
        Fill
    ),
];

const AUTOMATE: &[Control] = &[
    control!(
        t!("Automation"),
        "macro.record",
        t!("Record action"),
        Record,
        large
    ),
    control!(
        t!("Automation"),
        "macro.play",
        t!("Replay action"),
        Play,
        large
    ),
    control!(
        t!("Automation"),
        "automation.script",
        t!("Command script"),
        Script,
        large
    ),
];

fn controls(tab: &str) -> &'static [Control] {
    match tab {
        "Draw" => DRAW,
        "Data" => DATA,
        "Review" => REVIEW,
        "View" => VIEW,
        "Automate" => AUTOMATE,
        _ => HOME,
    }
}

pub fn show(
    ui: &mut Ui,
    state: &mut RibbonState,
    session: &Session,
    cat: &Catalogue,
) -> Option<Action> {
    let t = Tokens::get(ui.ctx());
    let mut action = None;
    let tabs_rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 30.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(tabs_rect), |ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
        ui.horizontal_centered(|ui| {
            let file_active = state.tab == "File";
            let file_label = t!(cat, "File");
            let file_font = theme::ui_bold(13.0);
            let fw = ui
                .painter()
                .layout_no_wrap(file_label.to_owned(), file_font.clone(), t.text)
                .size()
                .x;
            let (file_rect, file_resp) =
                ui.allocate_exact_size(vec2((fw + 20.0).max(48.0), 24.0), Sense::click());
            let file_fill = if file_active {
                t.accent
            } else if file_resp.hovered() {
                t.hover
            } else {
                t.ribbon
            };
            ui.painter().rect_filled(file_rect, 5.0, file_fill);
            ui.painter().rect_stroke(
                file_rect,
                5.0,
                Stroke::new(
                    1.0,
                    if file_active {
                        t.accent
                    } else {
                        t.ribbon_border
                    },
                ),
                StrokeKind::Inside,
            );
            ui.painter().text(
                file_rect.center(),
                egui::Align2::CENTER_CENTER,
                file_label,
                file_font,
                if file_active {
                    crate::theme::ON_TINT
                } else {
                    t.text
                },
            );
            file_resp.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Tab, true, file_active, file_label)
            });
            ui.ctx()
                .accesskit_node_builder(file_resp.id, |node| node.set_selected(file_active));
            if file_resp.clicked() {
                state.tab = "File";
                state.collapsed = false;
            }
            ui.add_space(4.0);
            for (tab, key) in TABS {
                let active = state.tab == *tab;
                let label = cat.translate(key);
                let font = theme::ui_font(13.0);
                let tw = ui
                    .painter()
                    .layout_no_wrap(label.to_owned(), font.clone(), t.text)
                    .size()
                    .x;
                let (r, response) = ui.allocate_exact_size(vec2(tw + 18.0, 28.0), Sense::click());
                if active {
                    ui.painter()
                        .rect_filled(r.shrink2(vec2(1.0, 3.0)), 5.0, t.hover);
                    let underline = Rect::from_center_size(
                        pos2(r.center().x, r.bottom() - 2.5),
                        vec2(tw.clamp(18.0, 36.0), 2.5),
                    );
                    ui.painter().rect_filled(underline, 1.5, t.accent);
                } else if response.hovered() {
                    ui.painter()
                        .rect_filled(r.shrink2(vec2(1.0, 3.0)), 5.0, t.hover);
                }
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    if active { theme::ui_bold(13.0) } else { font },
                    if active { t.text } else { t.text_dim },
                );
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::Tab, true, active, label)
                });
                ui.ctx()
                    .accesskit_node_builder(response.id, |node| node.set_selected(active));
                if response.clicked() {
                    state.tab = tab;
                    state.collapsed = false;
                }
                if response.double_clicked() {
                    state.collapsed = !state.collapsed;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if state.collapsed {
                    t!(cat, "Expand ribbon")
                } else {
                    t!(cat, "Collapse ribbon")
                };
                let (rect, response) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, 4.0, t.hover);
                }
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(rect.center(), vec2(15.0, 15.0)),
                    if state.collapsed {
                        Icon::Chevron
                    } else {
                        Icon::ChevronUp
                    },
                    t.text,
                );
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                if response.on_hover_text(label).clicked() {
                    state.collapsed = !state.collapsed;
                }
            });
        });
    });
    ui.advance_cursor_after_rect(tabs_rect);
    if state.collapsed {
        return None;
    }
    let left = ui.cursor().min.x;
    let screen = ui.ctx().content_rect();
    let fits = (screen.right() - left - (left - screen.left()).max(0.0)).max(0.0);
    let card = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width().min(fits), 98.0));
    ui.painter().rect_filled(card, 8.0, t.ribbon);
    ui.painter().rect_stroke(
        card,
        8.0,
        Stroke::new(1.0, t.ribbon_border),
        StrokeKind::Inside,
    );
    let inner = card.shrink2(vec2(8.0, 4.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.spacing_mut().item_spacing = vec2(3.0, 2.0);
        ui.spacing_mut().button_padding = vec2(5.0, 2.0);
        let mut area = egui::ScrollArea::horizontal().id_salt(("ribbon-groups", state.tab));
        if let Some((frame, x)) = ui
            .ctx()
            .data_mut(|d| d.remove_temp::<(u64, f32)>(RibbonOverflow::scroll_target_id(state.tab)))
            && ui.ctx().cumulative_frame_nr().saturating_sub(frame) <= 1
        {
            area = area.horizontal_scroll_offset(x);
        }
        let scroll = area.show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 2.0);
            ui.spacing_mut().button_padding = vec2(5.0, 2.0);
            ui.horizontal_top(|ui| match state.tab {
                "File" => draw_file_tab(ui, session, cat, &mut action),
                "Home" => draw_home_tab(ui, session, cat, &mut action),
                "Insert" => draw_insert_tab(ui, session, cat, &mut action),
                "PageLayout" => draw_page_layout_tab(ui, session, cat, &mut action),
                "Formulas" => draw_formulas_tab(ui, session, cat, &mut action),
                "Data" => draw_data_tab(ui, session, cat, &mut action),
                "Review" => draw_review_tab(ui, session, cat, &mut action),
                "View" => draw_view_tab(ui, session, cat, &mut action),
                "TableDesign" => draw_table_design_tab(ui, session, cat, &mut action),
                tab => draw_control_tabs(ui, tab, session, cat, &mut action),
            });
        });
        scroll_arrows(ui, &t, state.tab, scroll, cat);
    });
    ui.advance_cursor_after_rect(card);
    action
}

fn state_of(session: &Session) -> State {
    session
        .active_document()
        .map_or(State::default(), |d| State {
            has_document: true,
            modified: d.is_modified(),
            can_undo: d.history().can_undo(),
            can_redo: d.history().can_redo(),
            selected_cells: d.selection().selected_cells(),
        })
}

fn is_enabled(session: &Session, id: &str) -> bool {
    let state = state_of(session);
    session
        .registry()
        .find(id)
        .is_some_and(|s| (s.enabled)(state).is_yes())
}

fn trigger_command(session: &Session, id: &'static str) -> Action {
    if session
        .registry()
        .find(id)
        .is_some_and(|s| s.params.iter().any(|p| p.is_required()))
    {
        Action::Configure(id)
    } else {
        Action::Run(id)
    }
}

/// The active cell's row number and column letters, e.g. `(3, "B")` for `B3`.
fn active_row_and_column(session: &Session) -> Option<(String, String)> {
    let doc = session.active_document()?;
    let a1 = doc.selection().active_cell.to_string();
    let letters: String = a1.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits: String = a1.chars().skip_while(|c| c.is_ascii_alphabetic()).collect();
    if letters.is_empty() || digits.is_empty() {
        None
    } else {
        Some((digits, letters))
    }
}

fn active_sheet_name(session: &Session) -> Option<String> {
    Some(session.active_document()?.selection().sheet.clone())
}

fn active_selection_range(session: &Session) -> Option<String> {
    let doc = session.active_document()?;
    let sel = doc.selection();
    Some(
        sel.areas
            .first()
            .map_or_else(|| sel.active_cell.to_string(), ToString::to_string),
    )
}

fn draw_group(
    ui: &mut Ui,
    group_label: &str,
    is_last: bool,
    cat: &Catalogue,
    body: impl FnOnce(&mut Ui),
) {
    let t = Tokens::get(ui.ctx());
    let group_resp = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(3.0, 2.0);
        ui.horizontal_top(|ui| {
            ui.set_min_height(73.0);
            body(ui);
        });
        ui.allocate_exact_size(vec2(1.0, 14.0), Sense::hover());
    });
    let grect = group_resp.response.rect;
    ui.painter().text(
        pos2(grect.center().x, grect.bottom() - 6.0),
        egui::Align2::CENTER_CENTER,
        cat.translate(group_label),
        theme::ui_font(10.5),
        t.text_dim,
    );
    if !is_last {
        let (rect, _) = ui.allocate_exact_size(vec2(8.0, 86.0), Sense::hover());
        ui.painter().line_segment(
            [
                pos2(rect.center().x, rect.top() + 4.0),
                pos2(rect.center().x, rect.bottom() - 4.0),
            ],
            Stroke::new(1.0, t.separator),
        );
    }
}

fn draw_file_tab(ui: &mut Ui, session: &Session, cat: &Catalogue, action: &mut Option<Action>) {
    for (id, label, icon) in [
        ("file.new", t!("Create workbook"), Icon::Sheet),
        ("file.fromTemplate", t!("New from template"), Icon::Sheet),
        ("file.open", t!("Open file"), Icon::Folder),
        ("file.save", t!("Save file"), Icon::Save),
        ("file.saveAs", t!("Save workbook as"), Icon::Save),
        ("data.setLocale", t!("Spreadsheet settings"), Icon::Format),
        ("file.formats", t!("Supported file formats"), Icon::Folder),
        ("print.preview", t!("Print preview"), Icon::Print),
        ("print.printers", t!("List system printers"), Icon::Print),
        ("print.submit", t!("Print"), Icon::Print),
        ("file.exportPdf", t!("Export PDF"), Icon::Paper),
        ("file.exportCsv", t!("Export CSV or TSV"), Icon::Paper),
        (
            "file.exportOds",
            t!("Export active sheet as ODS"),
            Icon::Sheet,
        ),
        (
            "file.recoveryRecord",
            t!("Record recovery copy"),
            Icon::Save,
        ),
        (
            "file.recoveryList",
            t!("Recover unsaved work"),
            Icon::Folder,
        ),
        ("workbook.settings", t!("Workbook settings"), Icon::Format),
        ("history.versionSave", t!("Save version"), Icon::Save),
        ("history.versionList", t!("Version history"), Icon::Folder),
        ("collab.share", t!("Share"), Icon::Comment),
        (
            "assist.connect",
            t!("Connect the AI assistant"),
            Icon::Assist,
        ),
    ] {
        let enabled = is_enabled(session, id);
        if ui
            .add_enabled_ui(enabled, |ui| {
                widgets::big_button(ui, icon, cat.translate(label), cat.translate(label), false)
            })
            .inner
            .clicked()
        {
            *action = Some(Action::Run(id));
        }
    }
    let lr_enabled = is_enabled(session, "collab.lockRange");
    if ui
        .add_enabled_ui(lr_enabled, |ui| {
            widgets::big_button(
                ui,
                Icon::Lock,
                cat.translate(t!("Lock range")),
                cat.translate(t!("Lock range")),
                false,
            )
        })
        .inner
        .clicked()
    {
        *action = Some(Action::Configure("collab.lockRange"));
    }
}

fn draw_control_tabs(
    ui: &mut Ui,
    tab: &str,
    session: &Session,
    cat: &Catalogue,
    action: &mut Option<Action>,
) {
    let list = controls(tab);
    let mut at = 0;
    while let Some(first) = list.get(at) {
        let group = first.group;
        let end = list
            .iter()
            .skip(at)
            .take_while(|c| c.group == group)
            .count()
            + at;
        let items = list.get(at..end).unwrap_or_default();
        let is_last = end >= list.len();
        draw_group(ui, group, is_last, cat, |ui| {
            if tab == "Home" && group == "Font" {
                draw_font_group(ui, session, cat, action);
            } else {
                ui.horizontal_top(|ui| {
                    for control in items.iter().filter(|c| c.big) {
                        if let Some(clicked) = draw_control(ui, control, session, cat) {
                            *action = Some(clicked);
                        }
                    }
                    let small: Vec<_> = items.iter().filter(|c| !c.big).collect();
                    for chunk in small.chunks(3) {
                        ui.vertical(|ui| {
                            for control in chunk {
                                if let Some(clicked) = draw_control(ui, control, session, cat) {
                                    *action = Some(clicked);
                                }
                            }
                        });
                    }
                });
            }
        });
        at = end;
    }
}

struct Ctx<'a> {
    session: &'a Session,
    cat: &'a Catalogue,
    action: &'a mut Option<Action>,
}

fn draw_cmd_big(
    ui: &mut Ui,
    ctx: &mut Ctx<'_>,
    id: &'static str,
    icon: Icon,
    label: &str,
    dropdown: bool,
) -> egui::Response {
    let enabled = is_enabled(ctx.session, id);
    let translated = ctx.cat.translate(label);
    let tip = if enabled {
        translated
    } else {
        t!(ctx.cat, "Not available in this build")
    };
    let resp = ui
        .add_enabled_ui(enabled, |ui| {
            widgets::big_button(ui, icon, translated, tip, dropdown)
        })
        .inner;
    if !dropdown && resp.clicked() {
        *ctx.action = Some(trigger_command(ctx.session, id));
    }
    resp
}

fn draw_cmd_small(
    ui: &mut Ui,
    ctx: &mut Ctx<'_>,
    id: &'static str,
    icon: Icon,
    label: &str,
    dropdown: bool,
) -> egui::Response {
    let enabled = is_enabled(ctx.session, id);
    let translated = if label.is_empty() {
        ""
    } else {
        ctx.cat.translate(label)
    };
    let tip = if enabled {
        if translated.is_empty() {
            id
        } else {
            translated
        }
    } else {
        t!(ctx.cat, "Not available in this build")
    };
    let resp = ui
        .add_enabled_ui(enabled, |ui| {
            widgets::small_button(ui, icon, translated, tip, dropdown)
        })
        .inner;
    if !dropdown && resp.clicked() {
        *ctx.action = Some(trigger_command(ctx.session, id));
    }
    resp
}

fn draw_insert_tab(ui: &mut Ui, session: &Session, cat: &Catalogue, action: &mut Option<Action>) {
    let mut ctx = Ctx {
        session,
        cat,
        action,
    };
    // Tables
    draw_group(ui, t!("Tables"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            let pt_enabled = is_enabled(ctx.session, "pivot.create");
            let pt_resp = ui
                .add_enabled_ui(pt_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::PivotTable,
                        cat.translate(t!("Pivot table")),
                        cat.translate(t!("Pivot table")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&pt_resp).show(|ui| {
                if ui
                    .button(cat.translate(t!("Quick create from the selection")))
                    .clicked()
                {
                    if let Some(doc) = ctx.session.active_document()
                        && let Some(area) = doc.selection().areas.first()
                        && let Some(book) = doc
                            .content()
                            .as_any()
                            .downcast_ref::<vietcell_model::Workbook>()
                        && let Some(sheet) = book.sheet_named(&doc.selection().sheet)
                    {
                        let r0 = area.top_row();
                        let c0 = area.left_column();
                        let c1 = area.right_column();
                        let row_field = vietcell_core::addr::CellAddr::new(r0, c0)
                            .ok()
                            .map(|a| {
                                vietcell_model::display::plain(sheet.cells.get(a).cached_value())
                            })
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| "Cột1".to_owned());
                        let val_field = vietcell_core::addr::CellAddr::new(r0, c1)
                            .ok()
                            .map(|a| {
                                vietcell_model::display::plain(sheet.cells.get(a).cached_value())
                            })
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| row_field.clone());
                        if let Ok(dest) =
                            vietcell_core::addr::CellAddr::new(r0, c1.saturating_add(2))
                        {
                            *ctx.action = Some(Action::RunWith(
                                "pivot.create",
                                ParamValues::new()
                                    .with("source", ParamValue::Text(area.to_string()))
                                    .with("destination", ParamValue::Cell(dest))
                                    .with("rows", ParamValue::Text(row_field))
                                    .with("values", ParamValue::Text(val_field)),
                            ));
                        } else {
                            *ctx.action = Some(Action::Configure("pivot.create"));
                        }
                    } else {
                        *ctx.action = Some(Action::Configure("pivot.create"));
                    }
                    ui.close();
                }
                if ui
                    .button(cat.translate(t!("Customize options...")))
                    .clicked()
                {
                    *ctx.action = Some(Action::Configure("pivot.create"));
                    ui.close();
                }
            });
            let rec_enabled = is_enabled(ctx.session, "pivot.recommend");
            let rec_resp = ui
                .add_enabled_ui(rec_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::PivotTable,
                        cat.translate(t!("Recommended
PivotTables")),
                        cat.translate(t!("Recommended
PivotTables")),
                        false,
                    )
                })
                .inner;
            if rec_resp.clicked() {
                if let Some(range) = active_selection_range(ctx.session) {
                    *ctx.action = Some(Action::RunWith(
                        "pivot.recommend",
                        ParamValues::new().with("source", ParamValue::Text(range)),
                    ));
                } else {
                    *ctx.action = Some(Action::Configure("pivot.recommend"));
                }
            }
            draw_cmd_big(
                ui,
                &mut ctx,
                "insert.table",
                Icon::Table,
                t!("Table"),
                false,
            );
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "pivot.refresh",
                    Icon::PivotTable,
                    t!("Refresh PivotTable"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "pivot.update",
                    Icon::PivotTable,
                    t!("Update PivotTable"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "pivot.delete",
                    Icon::Delete,
                    t!("Delete PivotTable"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "pivot.insertChart",
                    Icon::PivotTable,
                    t!("PivotChart"),
                    false,
                );
            });
        });
    });

    // Illustrations
    draw_group(ui, t!("Illustrations"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "object.insertImage",
                Icon::Picture,
                t!("Picture"),
                false,
            );
            let shape_resp = draw_cmd_big(
                ui,
                &mut ctx,
                "object.insertShape",
                Icon::Shapes,
                t!("Shapes"),
                true,
            );
            egui::Popup::menu(&shape_resp).show(|ui| {
                for (label, kind) in [
                    (t!("Rectangle"), "rectangle"),
                    (t!("Rounded Rectangle"), "roundedRectangle"),
                    (t!("Oval"), "ellipse"),
                    (t!("Triangle"), "triangle"),
                    (t!("Line"), "line"),
                    (t!("Arrow"), "arrow"),
                    (t!("Diamond"), "diamond"),
                    (t!("Star"), "star"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "object.insertShape",
                            ParamValues::new().with("kind", ParamValue::Text(kind.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });
            ui.vertical(|ui| {
                let icon_enabled = is_enabled(ctx.session, "object.insertIcon");
                let icon_resp = ui
                    .add_enabled_ui(icon_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::Theme,
                            cat.translate(t!("Icons")),
                            cat.translate(t!("Icons")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&icon_resp).show(|ui| {
                    ui.set_width(210.0);
                    egui::Grid::new("insert_icon_grid").show(ui, |ui| {
                        for (idx, (name, ic)) in icons::LIBRARY.iter().enumerate() {
                            let (r, resp) =
                                ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                            if resp.hovered() {
                                ui.painter()
                                    .rect_filled(r, 4.0, Tokens::get(ui.ctx()).hover);
                            }
                            icons::paint(
                                ui.painter(),
                                r.shrink(5.0),
                                *ic,
                                Tokens::get(ui.ctx()).text,
                            );
                            if resp.on_hover_text(cat.translate(name)).clicked() {
                                *ctx.action = Some(Action::RunWith(
                                    "object.insertIcon",
                                    ParamValues::new().with(
                                        "name",
                                        ParamValue::Text(cat.translate(name).to_owned()),
                                    ),
                                ));
                                ui.close();
                            }
                            if (idx + 1) % 6 == 0 {
                                ui.end_row();
                            }
                        }
                    });
                });

                let chip_enabled = is_enabled(ctx.session, "object.insertSmartChip");
                let chip_resp = ui
                    .add_enabled_ui(chip_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::QuickAnalysis,
                            cat.translate(t!("Smart Chip")),
                            cat.translate(t!("Smart Chip")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&chip_resp).show(|ui| {
                    // Each kind opens the chip dialog (no label yet), starting from the
                    // active cell's text, instead of inserting a fixed sample.
                    for (label, kind) in [
                        (t!("Person…"), "person"),
                        (t!("File…"), "file"),
                        (t!("Date…"), "date"),
                        (t!("Place…"), "place"),
                        (t!("Stock…"), "stock"),
                        (t!("Currency…"), "currency"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "object.insertSmartChip",
                                ParamValues::new().with("kind", ParamValue::Text(kind.to_owned())),
                            ));
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui
                        .button(cat.translate(t!("Customize options...")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::Configure("object.insertSmartChip"));
                        ui.close();
                    }
                });
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "object.update",
                    Icon::Format,
                    t!("Update object"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "object.delete",
                    Icon::Delete,
                    t!("Delete object"),
                    false,
                );
            });
        });
    });

    // Charts & Sparklines
    draw_group(ui, t!("Charts"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            let chart_enabled = is_enabled(ctx.session, "chart.insert");
            let chart_big = ui
                .add_enabled_ui(chart_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Chart,
                        cat.translate(t!("Chart")),
                        cat.translate(t!("Chart")),
                        false,
                    )
                })
                .inner;
            if chart_big.clicked() {
                if let Some(range) = active_selection_range(ctx.session) {
                    *ctx.action = Some(Action::RunWith(
                        "chart.insert",
                        ParamValues::new()
                            .with("range", ParamValue::Text(range))
                            .with("type", ParamValue::Text("column".to_owned())),
                    ));
                } else {
                    *ctx.action = Some(Action::Configure("chart.insert"));
                }
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    for (icon, tip, subtypes) in [
                        (
                            Icon::ChartBar,
                            t!("Column"),
                            &[(t!("Clustered Column"), "column"), (t!("Bar"), "bar")][..],
                        ),
                        (
                            Icon::ChartLine,
                            t!("Line"),
                            &[(t!("Line"), "line"), (t!("Area"), "area")][..],
                        ),
                        (
                            Icon::ChartPie,
                            t!("Pie"),
                            &[(t!("Pie"), "pie"), (t!("Doughnut"), "doughnut")][..],
                        ),
                    ] {
                        let resp = ui
                            .add_enabled_ui(chart_enabled, |ui| {
                                widgets::small_button(ui, icon, "", cat.translate(tip), true)
                            })
                            .inner;
                        egui::Popup::menu(&resp).show(|ui| {
                            for (sub_label, chart_type) in subtypes {
                                if ui.button(cat.translate(sub_label)).clicked() {
                                    if let Some(range) = active_selection_range(ctx.session) {
                                        *ctx.action = Some(Action::RunWith(
                                            "chart.insert",
                                            ParamValues::new()
                                                .with("range", ParamValue::Text(range))
                                                .with(
                                                    "type",
                                                    ParamValue::Text((*chart_type).to_owned()),
                                                ),
                                        ));
                                    } else {
                                        *ctx.action = Some(Action::Configure("chart.insert"));
                                    }
                                    ui.close();
                                }
                            }
                        });
                    }
                });
                ui.horizontal(|ui| {
                    for (icon, tip, chart_type) in [
                        (Icon::ChartScatter, t!("Scatter"), "scatter"),
                        (Icon::ChartLine, t!("Area"), "area"),
                    ] {
                        let resp = ui
                            .add_enabled_ui(chart_enabled, |ui| {
                                widgets::small_button(ui, icon, "", cat.translate(tip), true)
                            })
                            .inner;
                        egui::Popup::menu(&resp).show(|ui| {
                            if ui.button(cat.translate(tip)).clicked() {
                                if let Some(range) = active_selection_range(ctx.session) {
                                    *ctx.action = Some(Action::RunWith(
                                        "chart.insert",
                                        ParamValues::new()
                                            .with("range", ParamValue::Text(range))
                                            .with("type", ParamValue::Text(chart_type.to_owned())),
                                    ));
                                } else {
                                    *ctx.action = Some(Action::Configure("chart.insert"));
                                }
                                ui.close();
                            }
                        });
                    }
                    let sp_enabled = is_enabled(ctx.session, "sparkline.insert");
                    let sp_resp = ui
                        .add_enabled_ui(sp_enabled, |ui| {
                            widgets::small_button(
                                ui,
                                Icon::Sparkline,
                                "",
                                cat.translate(t!("Sparklines")),
                                true,
                            )
                        })
                        .inner;
                    egui::Popup::menu(&sp_resp).show(|ui| {
                        for (label, kind) in [
                            (t!("Line sparkline"), "line"),
                            (t!("Column sparkline"), "column"),
                            (t!("Win/Loss sparkline"), "winloss"),
                        ] {
                            if ui.button(cat.translate(label)).clicked() {
                                *ctx.action = Some(Action::Configure("sparkline.insert"));
                                if let Some(doc) = ctx.session.active_document()
                                    && let Some(area) = doc.selection().areas.first()
                                    && let Ok(dest_col) = vietcell_core::addr::CellAddr::new(
                                        area.top_row(),
                                        area.right_column().saturating_add(1),
                                    )
                                    && let Ok(dest_end) = vietcell_core::addr::CellAddr::new(
                                        area.bottom_row(),
                                        area.right_column().saturating_add(1),
                                    )
                                {
                                    let dest =
                                        vietcell_core::addr::RangeAddr::new(dest_col, dest_end);
                                    *ctx.action = Some(Action::RunWith(
                                        "sparkline.insert",
                                        ParamValues::new()
                                            .with("source", ParamValue::Text(area.to_string()))
                                            .with("destination", ParamValue::Text(dest.to_string()))
                                            .with("kind", ParamValue::Text(kind.to_owned())),
                                    ));
                                }
                                ui.close();
                            }
                        }
                        ui.separator();
                        if ui
                            .button(cat.translate(t!("Customize options...")))
                            .clicked()
                        {
                            *ctx.action = Some(Action::Configure("sparkline.insert"));
                            ui.close();
                        }
                    });
                    draw_cmd_small(
                        ui,
                        &mut ctx,
                        "sparkline.clear",
                        Icon::Close,
                        t!("Clear sparkline"),
                        false,
                    );
                    draw_cmd_small(
                        ui,
                        &mut ctx,
                        "chart.update",
                        Icon::Chart,
                        t!("Update chart"),
                        false,
                    );
                    draw_cmd_small(
                        ui,
                        &mut ctx,
                        "chart.delete",
                        Icon::Delete,
                        t!("Delete chart"),
                        false,
                    );
                });
            });
        });
    });

    // Controls
    draw_group(ui, t!("Controls"), false, cat, |ui| {
        ui.vertical(|ui| {
            draw_cmd_small(
                ui,
                &mut ctx,
                "insert.checkbox",
                Icon::Checkbox,
                t!("Checkbox"),
                false,
            );
            let val_enabled = is_enabled(ctx.session, "data.validation");
            let val_resp = ui
                .add_enabled_ui(val_enabled, |ui| {
                    widgets::small_button(
                        ui,
                        Icon::Validation,
                        cat.translate(t!("List validation")),
                        cat.translate(t!("List validation")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&val_resp).show(|ui| {
                for (label, list) in [
                    (t!("Yes, No"), t!("Yes, No")),
                    (t!("Pass, Fail"), t!("Pass, Fail")),
                    (
                        t!("Good, Fair, Average, Poor"),
                        t!("Good, Fair, Average, Poor"),
                    ),
                    (t!("Priority: High, Medium, Low"), t!("High, Medium, Low")),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "data.validation",
                            ParamValues::new()
                                .with("kind", ParamValue::Choice("list".to_owned()))
                                .with("items", ParamValue::Text(cat.translate(list).to_owned())),
                        ));
                        ui.close();
                    }
                }
                ui.separator();
                if ui
                    .button(cat.translate(t!("Customize options...")))
                    .clicked()
                {
                    *ctx.action = Some(Action::Configure("data.validation"));
                    ui.close();
                }
            });
        });
    });

    // Text
    draw_group(ui, t!("Text"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                let tb_enabled = is_enabled(ctx.session, "object.insertTextBox");
                let tb_resp = ui
                    .add_enabled_ui(tb_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::TextBox,
                            cat.translate(t!("Text box")),
                            cat.translate(t!("Text box")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&tb_resp).show(|ui| {
                    for (label, text) in [
                        (t!("Standard text box"), t!("Text box")),
                        (t!("Callout note"), t!("Important note")),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "object.insertTextBox",
                                ParamValues::new()
                                    .with("text", ParamValue::Text(cat.translate(text).to_owned())),
                            ));
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui
                        .button(cat.translate(t!("Customize options...")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::Configure("object.insertTextBox"));
                        ui.close();
                    }
                });

                let wa_enabled = is_enabled(ctx.session, "object.insertWordArt");
                let wa_resp = ui
                    .add_enabled_ui(wa_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::WordArt,
                            cat.translate(t!("WordArt")),
                            cat.translate(t!("WordArt")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&wa_resp).show(|ui| {
                    for (label, style) in [
                        (t!("VietCell (Dark blue)"), "ocean"),
                        (t!("Report 2026"), "emerald"),
                        (t!("Summary"), "gold"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "object.insertWordArt",
                                ParamValues::new()
                                    .with("text", ParamValue::Text(cat.translate(label).to_owned()))
                                    .with("style", ParamValue::Text(style.to_owned())),
                            ));
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui
                        .button(cat.translate(t!("Customize options...")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::Configure("object.insertWordArt"));
                        ui.close();
                    }
                });
            });
            ui.vertical(|ui| {
                let hf_enabled = is_enabled(ctx.session, "page.setHeaderFooter");
                let hf_resp = ui
                    .add_enabled_ui(hf_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::Header,
                            cat.translate(t!("Header & Footer")),
                            cat.translate(t!("Header & Footer")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&hf_resp).show(|ui| {
                    for (label, header, footer) in [
                        (
                            t!("Page number (Page / Total)"),
                            "",
                            t!("Page &[Page] / &[Pages]"),
                        ),
                        (
                            t!("Current date + Sheet name"),
                            t!("&[Sheet]"),
                            t!("&[Date]"),
                        ),
                        (t!("File name + Path"), t!("&[File]"), t!("&[Path]")),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "page.setHeaderFooter",
                                ParamValues::new()
                                    .with(
                                        "headerCenter",
                                        ParamValue::Text(cat.translate(header).to_owned()),
                                    )
                                    .with(
                                        "footerCenter",
                                        ParamValue::Text(cat.translate(footer).to_owned()),
                                    ),
                            ));
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui
                        .button(cat.translate(t!("Customize options...")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::Configure("page.setHeaderFooter"));
                        ui.close();
                    }
                });

                let eq_enabled = is_enabled(ctx.session, "insert.equation");
                let eq_resp = ui
                    .add_enabled_ui(eq_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::Equation,
                            cat.translate(t!("Equation")),
                            cat.translate(t!("Equation")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&eq_resp).show(|ui| {
                    for eq in ["a² + b² = c²", "E = mc²", "Δ = b² - 4ac", "∑ xᵢ / n"] {
                        if !ui.fonts_mut(|fonts| {
                            fonts.has_glyphs(&egui::FontId::proportional(14.0), eq)
                        }) {
                            continue;
                        }
                        if ui.button(eq).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "insert.equation",
                                ParamValues::new().with("text", ParamValue::Text(eq.to_owned())),
                            ));
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui
                        .button(cat.translate(t!("Customize options...")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::Configure("insert.equation"));
                        ui.close();
                    }
                });
            });
        });
    });

    // Links, Notes & Symbols
    draw_group(ui, t!("Links and notes"), true, cat, |ui| {
        ui.vertical(|ui| {
            draw_cmd_small(
                ui,
                &mut ctx,
                "insert.hyperlink",
                Icon::Link,
                t!("Link"),
                false,
            );
            draw_cmd_small(
                ui,
                &mut ctx,
                "insert.note",
                Icon::Note,
                t!("Edit note"),
                false,
            );
            draw_cmd_small(
                ui,
                &mut ctx,
                "review.newComment",
                Icon::Comment,
                t!("Comment"),
                false,
            );
        });
        ui.vertical(|ui| {
            draw_cmd_small(
                ui,
                &mut ctx,
                "insert.removeHyperlink",
                Icon::Link,
                t!("Remove link"),
                false,
            );
            draw_cmd_small(
                ui,
                &mut ctx,
                "insert.removeNote",
                Icon::Note,
                t!("Remove note"),
                false,
            );
            let sym_enabled = is_enabled(ctx.session, "insert.symbol");
            let sym_resp = ui
                .add_enabled_ui(sym_enabled, |ui| {
                    widgets::small_button(
                        ui,
                        Icon::Symbol,
                        cat.translate(t!("Insert symbol")),
                        cat.translate(t!("Insert symbol")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&sym_resp).show(|ui| {
                ui.set_width(220.0);
                let mut picked = String::new();
                widgets::symbol_choices(ui, &mut picked);
                if !picked.is_empty() {
                    *ctx.action = Some(Action::RunWith(
                        "insert.symbol",
                        ParamValues::new().with("symbol", ParamValue::Text(picked)),
                    ));
                    ui.close();
                }
            });
        });
    });
}

fn draw_page_layout_tab(
    ui: &mut Ui,
    session: &Session,
    cat: &Catalogue,
    action: &mut Option<Action>,
) {
    let ctx = Ctx {
        session,
        cat,
        action,
    };
    draw_group(ui, t!("Themes"), false, cat, |ui| {
        let th_enabled = is_enabled(ctx.session, "pageLayout.theme");
        let th_resp = ui
            .add_enabled_ui(th_enabled, |ui| {
                widgets::big_button(
                    ui,
                    Icon::Theme,
                    cat.translate(t!("Themes")),
                    cat.translate(t!("Themes")),
                    true,
                )
            })
            .inner;
        egui::Popup::menu(&th_resp).show(|ui| {
            for (name, swatches) in [
                (
                    "Office",
                    [
                        [68, 114, 196],
                        [237, 125, 49],
                        [165, 165, 165],
                        [255, 192, 0],
                    ],
                ),
                (
                    "VietCell",
                    [[8, 119, 77], [67, 56, 202], [217, 119, 6], [14, 165, 233]],
                ),
                (
                    "Emerald",
                    [[5, 150, 105], [13, 148, 136], [132, 204, 22], [2, 132, 199]],
                ),
                (
                    "Slate",
                    [
                        [71, 85, 105],
                        [100, 116, 139],
                        [14, 165, 233],
                        [99, 102, 241],
                    ],
                ),
                (
                    "Warm",
                    [[217, 119, 6], [234, 88, 12], [220, 38, 38], [202, 138, 4]],
                ),
            ] {
                ui.horizontal(|ui| {
                    for [r, g, b] in swatches {
                        let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                        ui.painter()
                            .rect_filled(rect, 2.0, crate::theme::user_colour(r, g, b));
                    }
                    if ui.button(name).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "pageLayout.theme",
                            ParamValues::new().with("name", ParamValue::Text(name.to_owned())),
                        ));
                        ui.close();
                    }
                });
            }
        });
    });

    draw_group(ui, t!("Page setup"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            let setup_enabled = is_enabled(ctx.session, "page.setup");
            let margins_resp = ui
                .add_enabled_ui(setup_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Margins,
                        cat.translate(t!("Margins")),
                        cat.translate(t!("Margins")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&margins_resp).show(|ui| {
                for (label, val) in [
                    (t!("Normal"), "0.7;0.7;0.75;0.75;0.3;0.3"),
                    (t!("Wide"), "1.0;1.0;1.0;1.0;0.5;0.5"),
                    (t!("Narrow"), "0.25;0.25;0.75;0.75;0.3;0.3"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "page.setup",
                            ParamValues::new().with("margins", ParamValue::Text(val.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });

            let orient_resp = ui
                .add_enabled_ui(setup_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Orient,
                        cat.translate(t!("Orientation")),
                        cat.translate(t!("Orientation")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&orient_resp).show(|ui| {
                for (label, val) in [(t!("Portrait"), "portrait"), (t!("Landscape"), "landscape")] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "page.setup",
                            ParamValues::new()
                                .with("orientation", ParamValue::Choice(val.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });

            let size_resp = ui
                .add_enabled_ui(setup_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Paper,
                        cat.translate(t!("Size")),
                        cat.translate(t!("Paper size")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&size_resp).show(|ui| {
                for paper in ["A4", "A3", "Letter", "Legal"] {
                    if ui.button(paper).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "page.setup",
                            ParamValues::new().with("paper", ParamValue::Text(paper.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });

            let pa_enabled = is_enabled(ctx.session, "page.printArea");
            let pa_resp = ui
                .add_enabled_ui(pa_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::PrintArea,
                        cat.translate(t!("Print area")),
                        cat.translate(t!("Print area")),
                        true,
                    )
                })
                .inner;
            if pa_resp.clicked() {
                *ctx.action = Some(Action::RunWith(
                    "page.printArea",
                    ParamValues::new().with("mode", ParamValue::Choice("selection".to_owned())),
                ));
            }
            egui::Popup::menu(&pa_resp).show(|ui| {
                if ui
                    .button(cat.translate(t!("Set print area (from the selection)")))
                    .clicked()
                {
                    *ctx.action = Some(Action::RunWith(
                        "page.printArea",
                        ParamValues::new().with("mode", ParamValue::Choice("selection".to_owned())),
                    ));
                    ui.close();
                }
                if ui.button(cat.translate(t!("Clear print area"))).clicked() {
                    *ctx.action = Some(Action::RunWith(
                        "page.printArea",
                        ParamValues::new().with("mode", ParamValue::Choice("clear".to_owned())),
                    ));
                    ui.close();
                }
            });

            let breaks_enabled = is_enabled(ctx.session, "pageLayout.breaks");
            let breaks_resp = ui
                .add_enabled_ui(breaks_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::PageBreak,
                        cat.translate(t!("Page breaks")),
                        cat.translate(t!("Page breaks")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&breaks_resp).show(|ui| {
                for (label, act) in [
                    (t!("Insert Page Break"), "insert"),
                    (t!("Remove Page Break"), "remove"),
                    (t!("Reset All Page Breaks"), "reset"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "pageLayout.breaks",
                            ParamValues::new().with("action", ParamValue::Choice(act.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });

            if ui
                .add_enabled_ui(setup_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Sheet,
                        cat.translate(t!("Print titles")),
                        cat.translate(t!("Print titles")),
                        false,
                    )
                })
                .inner
                .clicked()
            {
                *ctx.action = Some(Action::Configure("page.setup"));
            }
            if ui
                .add_enabled_ui(setup_enabled, |ui| {
                    widgets::small_button(
                        ui,
                        Icon::Sheet,
                        cat.translate(t!("Page setup")),
                        cat.translate(t!("Page setup")),
                        false,
                    )
                })
                .inner
                .clicked()
            {
                *ctx.action = Some(Action::Configure("page.setup"));
            }
            let bg_enabled = is_enabled(ctx.session, "page.setBackground");
            let bg_resp = ui
                .add_enabled_ui(bg_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Sheet,
                        cat.translate(t!("Background")),
                        cat.translate(t!("Background")),
                        true,
                    )
                })
                .inner;
            if bg_resp.clicked() {
                *ctx.action = Some(Action::Configure("page.setBackground"));
            }
            egui::Popup::menu(&bg_resp).show(|ui| {
                if ui.button(cat.translate(t!("Clear Background"))).clicked() {
                    *ctx.action = Some(Action::Run("page.clearBackground"));
                    ui.close();
                }
            });
        });
    });

    draw_group(ui, t!("Sheet options"), true, cat, |ui| {
        let (mut gridlines, mut headings) = ctx
            .session
            .active_document()
            .and_then(|d| {
                let book = d
                    .content()
                    .as_any()
                    .downcast_ref::<vietcell_model::Workbook>()?;
                let sheet = book.sheet_named(&d.selection().sheet)?;
                Some((sheet.show_gridlines, sheet.show_headings))
            })
            .unwrap_or((true, true));
        ui.vertical(|ui| {
            let gl_enabled = is_enabled(ctx.session, "view.gridlines");
            if ui
                .add_enabled(
                    gl_enabled,
                    egui::Checkbox::new(&mut gridlines, cat.translate(t!("Gridlines"))),
                )
                .changed()
            {
                *ctx.action = Some(Action::RunWith(
                    "view.gridlines",
                    ParamValues::new().with(
                        "on",
                        ParamValue::Text(if gridlines { "true" } else { "false" }.to_owned()),
                    ),
                ));
            }
            let hd_enabled = is_enabled(ctx.session, "view.headings");
            if ui
                .add_enabled(
                    hd_enabled,
                    egui::Checkbox::new(&mut headings, cat.translate(t!("Headings"))),
                )
                .changed()
            {
                *ctx.action = Some(Action::RunWith(
                    "view.headings",
                    ParamValues::new().with(
                        "on",
                        ParamValue::Text(if headings { "true" } else { "false" }.to_owned()),
                    ),
                ));
            }
        });
    });
}

fn draw_formulas_tab(ui: &mut Ui, session: &Session, cat: &Catalogue, action: &mut Option<Action>) {
    let mut ctx = Ctx {
        session,
        cat,
        action,
    };
    draw_group(ui, t!("Functions"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "formula.insertFunction",
                Icon::Function,
                t!("Insert function"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "home.autoSum",
                Icon::Sum,
                t!("Auto sum"),
                false,
            );
            let vn_enabled = is_enabled(ctx.session, "formulas.vnFunction");
            let vn_resp = ui
                .add_enabled_ui(vn_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::FnBook(icons::FnGlyph::Star),
                        cat.translate(t!("Vietnam
functions")),
                        cat.translate(t!("Vietnam functions")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&vn_resp).show(|ui| {
                for (label, func) in [
                    (t!("DOCSO - Spell out a number in words"), "docso"),
                    (t!("BODAU - Remove Vietnamese tone marks"), "bodau"),
                    (t!("TACHTEN - Split a full name"), "tachten"),
                    (t!("THUETNCN - Personal income tax"), "thuetncn"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "formulas.vnFunction",
                            ParamValues::new()
                                .with("function", ParamValue::Choice(func.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });
        });
    });

    draw_group(ui, t!("Names"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "formula.defineName",
                Icon::Name,
                t!("Defined names"),
                false,
            );
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formula.defineName",
                    Icon::Book,
                    t!("Define Name"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formula.deleteName",
                    Icon::Delete,
                    t!("Delete defined name"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.listNames",
                    Icon::Name,
                    t!("List names"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.defineLambda",
                    Icon::Function,
                    t!("Define LAMBDA"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.evalLet",
                    Icon::Calc,
                    t!("Evaluate LET"),
                    false,
                );
            });
        });
    });

    draw_group(ui, t!("Auditing"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.tracePrecedents",
                    Icon::Trace,
                    t!("Trace Precedents"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.traceDependents",
                    Icon::Trace,
                    t!("Trace Dependents"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.traceError",
                    Icon::Trace,
                    t!("Trace Error"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.removeArrows",
                    Icon::Close,
                    t!("Remove Arrows"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.selectPrecedents",
                    Icon::Trace,
                    t!("Select Precedents"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.selectDependents",
                    Icon::Trace,
                    t!("Select Dependents"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.showFormulas",
                    Icon::Fx,
                    t!("Show Formulas"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.errorChecking",
                    Icon::Validation,
                    t!("Error Checking"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formulas.evaluateFormula",
                    Icon::Calc,
                    t!("Evaluate Formula"),
                    false,
                );
            });
            let ww_enabled = is_enabled(ctx.session, "formulas.watchWindow");
            let ww_resp = ui
                .add_enabled_ui(ww_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Search,
                        cat.translate(t!("Watch Window")),
                        cat.translate(t!("Watch Window")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&ww_resp).show(|ui| {
                for (label, act_name) in [
                    (t!("Add the selected cell to the Watch"), "add"),
                    (t!("Show the Watch list"), "list"),
                    (t!("Remove the cell from the Watch"), "remove"),
                    (t!("Clear the Watch"), "clear"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "formulas.watchWindow",
                            ParamValues::new()
                                .with("action", ParamValue::Choice(act_name.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });
        });
    });

    draw_group(ui, t!("Calculation"), true, cat, |ui| {
        ui.horizontal_top(|ui| {
            let calc_opt_enabled = is_enabled(ctx.session, "formulas.calculationOptions");
            let calc_resp = ui
                .add_enabled_ui(calc_opt_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Calc,
                        cat.translate(t!("Calculation Options")),
                        cat.translate(t!("Calculation Options")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&calc_resp).show(|ui| {
                for (label, mode, iter) in [
                    (t!("Automatic"), "automatic", false),
                    (t!("Manual"), "manual", false),
                    (t!("Iterative"), "automatic", true),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        let mut params =
                            ParamValues::new().with("mode", ParamValue::Choice(mode.to_owned()));
                        if iter {
                            params = params.with("iterative", ParamValue::Text("true".to_owned()));
                        }
                        *ctx.action = Some(Action::RunWith("formulas.calculationOptions", params));
                        ui.close();
                    }
                }
            });
            draw_cmd_big(
                ui,
                &mut ctx,
                "formulas.calculateSheet",
                Icon::Sheet,
                t!("Calculate Sheet"),
                false,
            );
            // Whole-workbook recalculation and the calculation-mode dialog, as Excel's
            // Calculate Now beside Calculate Sheet.
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formula.recalculate",
                    Icon::Calc,
                    t!("Recalculate workbook"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "formula.calculationMode",
                    Icon::Calc,
                    t!("Calculation mode"),
                    false,
                );
            });
        });
    });
}

fn draw_data_tab(ui: &mut Ui, session: &Session, cat: &Catalogue, action: &mut Option<Action>) {
    let mut ctx = Ctx {
        session,
        cat,
        action,
    };
    draw_group(ui, t!("Get Data"), false, cat, |ui| {
        draw_cmd_big(
            ui,
            &mut ctx,
            "file.importCsv",
            Icon::Folder,
            t!("Import CSV"),
            false,
        );
    });
    draw_group(ui, t!("Sort & Filter"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            let sort_enabled = is_enabled(ctx.session, "data.sort");
            let sort_resp = ui
                .add_enabled_ui(sort_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::SortFilter,
                        cat.translate(t!("Sort")),
                        cat.translate(t!("Sort")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&sort_resp).show(|ui| {
                if ui.button(cat.translate(t!("Sort A -> Z"))).clicked() {
                    // Excel's quick sort: the whole data region around the active cell
                    // moves together and its header row stays in place.
                    *ctx.action = Some(Action::RunWith(
                        "data.sort",
                        ParamValues::new()
                            .with(
                                "keys",
                                ParamValue::Text(format!(
                                    "{}:asc",
                                    active_row_and_column(ctx.session)
                                        .map_or_else(|| "A".to_owned(), |(_, c)| c)
                                )),
                            )
                            .with("expand", ParamValue::Choice("yes".into()))
                            .with("headerRow", ParamValue::Logical(true)),
                    ));
                    ui.close();
                }
                if ui.button(cat.translate(t!("Sort Z -> A"))).clicked() {
                    // Excel's quick sort: the whole data region around the active cell
                    // moves together and its header row stays in place.
                    *ctx.action = Some(Action::RunWith(
                        "data.sort",
                        ParamValues::new()
                            .with(
                                "keys",
                                ParamValue::Text(format!(
                                    "{}:desc",
                                    active_row_and_column(ctx.session)
                                        .map_or_else(|| "A".to_owned(), |(_, c)| c)
                                )),
                            )
                            .with("expand", ParamValue::Choice("yes".into()))
                            .with("headerRow", ParamValue::Logical(true)),
                    ));
                    ui.close();
                }
                ui.separator();
                if ui
                    .button(cat.translate(t!("Customize options...")))
                    .clicked()
                {
                    *ctx.action = Some(Action::Configure("data.sort"));
                    ui.close();
                }
            });
            draw_cmd_big(
                ui,
                &mut ctx,
                "data.filter",
                Icon::Filter,
                t!("Filter"),
                false,
            );
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.clearFilter",
                    Icon::Eraser,
                    t!("Clear"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.reapply",
                    Icon::Calc,
                    t!("Reapply"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.advancedFilter",
                    Icon::Filter,
                    t!("Advanced"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.filterBy",
                    Icon::Filter,
                    t!("Filter by"),
                    false,
                );
            });
            let fv_enabled = is_enabled(ctx.session, "data.filterView");
            let fv_resp = ui
                .add_enabled_ui(fv_enabled, |ui| {
                    widgets::small_button(
                        ui,
                        Icon::Filter,
                        cat.translate(t!("Filter views")),
                        cat.translate(t!("Filter views")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&fv_resp).show(|ui| {
                for (label, act) in [
                    (t!("List"), "list"),
                    (t!("Save filter view"), "save"),
                    (t!("Exit filter view"), "exit"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "data.filterView",
                            ParamValues::new().with("action", ParamValue::Choice(act.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });
        });
    });
    draw_group(ui, t!("Data Tools"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.textToColumns",
                    Icon::Table,
                    t!("Text to Columns"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.flashFill",
                    Icon::FillDown,
                    t!("Flash Fill"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.removeDuplicates",
                    Icon::Delete,
                    t!("Remove duplicates"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.trimWhitespace",
                    Icon::Eraser,
                    t!("Trim Whitespace"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.columnStats",
                    Icon::ChartBar,
                    t!("Column Stats"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.validation",
                    Icon::Validation,
                    t!("Data validation"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.cleanupSuggestions",
                    Icon::Check,
                    t!("Cleanup suggestions"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.consolidate",
                    Icon::Sum,
                    t!("Consolidate"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "data.relationship",
                    Icon::Link,
                    t!("Create Relationship"),
                    false,
                );
            });
        });
    });
    draw_group(ui, t!("Forecast"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "whatif.goalSeek",
                Icon::Calc,
                t!("Goal Seek"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "analysis.forecastSheet",
                Icon::ChartLine,
                t!("Forecast Sheet"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "analysis.describe",
                Icon::ChartBar,
                t!("Descriptive Statistics"),
                false,
            );
        });
    });
    draw_group(ui, t!("What-If Analysis"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_small(
                ui,
                &mut ctx,
                "whatif.dataTable",
                Icon::Table,
                t!("Data Table"),
                false,
            );
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "whatif.scenarioSave",
                    Icon::Save,
                    t!("Save Scenario"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "whatif.scenarioApply",
                    Icon::Play,
                    t!("Apply Scenario"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "whatif.scenarioDelete",
                    Icon::Delete,
                    t!("Delete Scenario"),
                    false,
                );
            });
            draw_cmd_small(ui, &mut ctx, "solver.run", Icon::Calc, t!("Solver"), false);
        });
    });
    draw_group(ui, t!("Outline"), true, cat, |ui| {
        ui.vertical(|ui| {
            draw_cmd_small(ui, &mut ctx, "data.group", Icon::Plus, t!("Group"), false);
            draw_cmd_small(
                ui,
                &mut ctx,
                "data.ungroup",
                Icon::Minus,
                t!("Ungroup"),
                false,
            );
            let sub_enabled = is_enabled(ctx.session, "data.subtotal");
            let sub_resp = ui
                .add_enabled_ui(sub_enabled, |ui| {
                    widgets::small_button(
                        ui,
                        Icon::Sum,
                        cat.translate(t!("Subtotal")),
                        cat.translate(t!("Subtotal")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&sub_resp).show(|ui| {
                for (label, func) in [
                    (t!("Sum (SUM)"), "sum"),
                    (t!("Count (COUNT)"), "count"),
                    (t!("Average (AVERAGE)"), "average"),
                    (t!("Largest (MAX)"), "max"),
                    (t!("Smallest (MIN)"), "min"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "data.subtotal",
                            ParamValues::new()
                                .with("function", ParamValue::Choice(func.to_owned())),
                        ));
                        ui.close();
                    }
                }
                ui.separator();
                if ui
                    .button(cat.translate(t!("Customize options...")))
                    .clicked()
                {
                    *ctx.action = Some(Action::Configure("data.subtotal"));
                    ui.close();
                }
            });
            draw_cmd_small(
                ui,
                &mut ctx,
                "data.hideDetail",
                Icon::Minus,
                t!("Hide Detail"),
                false,
            );
            draw_cmd_small(
                ui,
                &mut ctx,
                "data.showDetail",
                Icon::Plus,
                t!("Show Detail"),
                false,
            );
            let lvl_enabled = is_enabled(ctx.session, "data.showLevels");
            let lvl_resp = ui
                .add_enabled_ui(lvl_enabled, |ui| {
                    widgets::small_button(
                        ui,
                        Icon::Plus,
                        cat.translate(t!("Show outline levels")),
                        cat.translate(t!("Show outline levels")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&lvl_resp).show(|ui| {
                for level in 1..=4 {
                    if ui
                        .button(t!(cat, "Level {level}", level = level).text)
                        .clicked()
                    {
                        *ctx.action = Some(Action::RunWith(
                            "data.showLevels",
                            ParamValues::new()
                                .with("rows", ParamValue::Text(level.to_string()))
                                .with("cols", ParamValue::Text(level.to_string())),
                        ));
                        ui.close();
                    }
                }
            });
            let os_enabled = is_enabled(ctx.session, "data.outlineSettings");
            let os_resp = ui
                .add_enabled_ui(os_enabled, |ui| {
                    widgets::small_button(
                        ui,
                        Icon::Format,
                        cat.translate(t!("Outline settings")),
                        cat.translate(t!("Outline settings")),
                        true,
                    )
                })
                .inner;
            if os_resp.clicked() {
                *ctx.action = Some(Action::Configure("data.outlineSettings"));
            }
        });
    });
}

fn draw_review_tab(ui: &mut Ui, session: &Session, cat: &Catalogue, action: &mut Option<Action>) {
    let mut ctx = Ctx {
        session,
        cat,
        action,
    };
    draw_group(ui, t!("Proofing"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "review.spelling",
                Icon::Spell,
                t!("Spelling"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "review.workbookStatistics",
                Icon::Book,
                t!("Workbook Statistics"),
                false,
            );
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.addToDictionary",
                    Icon::Spell,
                    t!("Add to dictionary"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.changeSpelling",
                    Icon::Spell,
                    t!("Change spelling"),
                    false,
                );
            });
        });
    });
    draw_group(ui, t!("Accessibility"), false, cat, |ui| {
        draw_cmd_big(
            ui,
            &mut ctx,
            "review.checkAccessibility",
            Icon::Check,
            t!("Check Accessibility"),
            false,
        );
    });
    draw_group(ui, t!("Language"), false, cat, |ui| {
        let tr_enabled = is_enabled(ctx.session, "review.translate");
        let tr_resp = ui
            .add_enabled_ui(tr_enabled, |ui| {
                widgets::big_button(
                    ui,
                    Icon::Spell,
                    cat.translate(t!("Translate")),
                    cat.translate(t!("Translate")),
                    true,
                )
            })
            .inner;
        egui::Popup::menu(&tr_resp).show(|ui| {
            for (label, from, to) in [
                (t!("Vietnamese -> English"), "vi", "en"),
                (t!("English -> Vietnamese"), "en", "vi"),
            ] {
                if ui.button(cat.translate(label)).clicked() {
                    let mut values = ParamValues::new()
                        .with("from", ParamValue::Text(from.to_owned()))
                        .with("to", ParamValue::Text(to.to_owned()));
                    if let Some(range) = active_selection_range(ctx.session) {
                        values = values.with("range", ParamValue::Text(range));
                    }
                    *ctx.action = Some(Action::RunWith("review.translate", values));
                    ui.close();
                }
            }
            ui.separator();
            if ui
                .button(cat.translate(t!("Customize options...")))
                .clicked()
            {
                *ctx.action = Some(Action::Configure("review.translate"));
                ui.close();
            }
        });
    });
    draw_group(ui, t!("Notes"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "review.newComment",
                Icon::Comment,
                t!("Comment"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "insert.note",
                Icon::Note,
                t!("Edit note"),
                false,
            );
        });
    });
    draw_group(ui, t!("Comments"), false, cat, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.previousComment",
                    Icon::Chevron,
                    t!("Previous comment"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.nextComment",
                    Icon::ChevronUp,
                    t!("Next comment"),
                    false,
                );
            });
            ui.horizontal(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.replyComment",
                    Icon::Comment,
                    t!("Reply to comment"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.resolveComment",
                    Icon::Check,
                    t!("Resolve comment"),
                    false,
                );
            });
            ui.horizontal(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.deleteComment",
                    Icon::Delete,
                    t!("Delete comment"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.showComments",
                    Icon::Comment,
                    t!("Show comments"),
                    false,
                );
            });
            draw_cmd_small(
                ui,
                &mut ctx,
                "review.convertToComments",
                Icon::Note,
                t!("Convert to comments"),
                false,
            );
        });
    });
    draw_group(ui, t!("Protection"), true, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "review.protectSheet",
                Icon::Lock,
                t!("Protect sheet"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "review.unprotectSheet",
                Icon::Lock,
                t!("Unprotect sheet"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "review.protectWorkbook",
                Icon::Book,
                t!("Protect workbook"),
                false,
            );
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.allowEditRanges",
                    Icon::Lock,
                    t!("Allow edit ranges"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "review.lockCell",
                    Icon::Lock,
                    t!("Lock cells"),
                    false,
                );
            });
        });
    });
}

fn draw_view_tab(ui: &mut Ui, session: &Session, cat: &Catalogue, action: &mut Option<Action>) {
    let mut ctx = Ctx {
        session,
        cat,
        action,
    };
    draw_group(ui, t!("Views"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "view.normal",
                Icon::Normal,
                t!("Normal view"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "view.pageBreakPreview",
                Icon::PageBreak,
                t!("Page Break Preview"),
                false,
            );
            draw_cmd_big(
                ui,
                &mut ctx,
                "view.pageLayout",
                Icon::PageLayout,
                t!("Page layout"),
                false,
            );
        });
    });
    draw_group(ui, t!("Show"), false, cat, |ui| {
        ui.vertical(|ui| {
            draw_cmd_small(
                ui,
                &mut ctx,
                "view.gridlines",
                Icon::Gridlines,
                t!("Gridlines"),
                false,
            );
            draw_cmd_small(
                ui,
                &mut ctx,
                "view.headings",
                Icon::Table,
                t!("Headings"),
                false,
            );
        });
    });
    draw_group(ui, t!("Zoom"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            let z_enabled = is_enabled(ctx.session, "view.zoom");
            let z_resp = ui
                .add_enabled_ui(z_enabled, |ui| {
                    widgets::big_button(
                        ui,
                        Icon::Zoom,
                        cat.translate(t!("Zoom")),
                        cat.translate(t!("Zoom")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&z_resp).show(|ui| {
                for pct in [50, 75, 100, 125, 150, 200] {
                    if ui.button(format!("{pct}%")).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "view.zoom",
                            ParamValues::new().with("zoom", ParamValue::Number(f64::from(pct))),
                        ));
                        ui.close();
                    }
                }
                ui.separator();
                if ui
                    .button(cat.translate(t!("Customize options...")))
                    .clicked()
                {
                    *ctx.action = Some(Action::Configure("view.zoom"));
                    ui.close();
                }
            });
            draw_cmd_big(ui, &mut ctx, "view.zoom100", Icon::Search, "100%", false);
        });
    });
    draw_group(ui, t!("Window"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "view.freezePanes",
                    Icon::Freeze,
                    t!("Freeze panes"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "view.freezeTopRow",
                    Icon::Freeze,
                    t!("Freeze Top Row"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "view.freezeFirstColumn",
                    Icon::Freeze,
                    t!("Freeze First Column"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "view.unfreezePanes",
                    Icon::Freeze,
                    t!("Unfreeze Panes"),
                    false,
                );
                draw_cmd_small(ui, &mut ctx, "view.split", Icon::Freeze, t!("Split"), false);
            });
            ui.vertical(|ui| {
                let sv_enabled = is_enabled(ctx.session, "view.sheetView");
                let sv_resp = ui
                    .add_enabled_ui(sv_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::Normal,
                            cat.translate(t!("Sheet view")),
                            cat.translate(t!("Sheet view")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&sv_resp).show(|ui| {
                    for (label, mode) in [
                        (t!("Normal"), "normal"),
                        (t!("Page layout"), "pageLayout"),
                        (t!("Page Break Preview"), "pageBreakPreview"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "view.sheetView",
                                ParamValues::new()
                                    .with("mode", ParamValue::Choice(mode.to_owned())),
                            ));
                            ui.close();
                        }
                    }
                });
                let cv_enabled = is_enabled(ctx.session, "view.customViews");
                let cv_resp = ui
                    .add_enabled_ui(cv_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::Normal,
                            cat.translate(t!("Custom Views")),
                            cat.translate(t!("Custom Views")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&cv_resp).show(|ui| {
                    if ui.button(cat.translate(t!("List"))).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "view.customViews",
                            ParamValues::new()
                                .with("action", ParamValue::Choice("list".to_owned())),
                        ));
                        ui.close();
                    }
                    if ui
                        .button(cat.translate(t!("Customize options...")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::Configure("view.customViews"));
                        ui.close();
                    }
                });
            });
        });
    });
    draw_group(ui, t!("Sheets"), true, cat, |ui| {
        ui.vertical(|ui| {
            draw_cmd_small(
                ui,
                &mut ctx,
                "sheet.move",
                Icon::Sheet,
                t!("Reorder sheets"),
                false,
            );
            draw_cmd_small(
                ui,
                &mut ctx,
                "sheet.visibility",
                Icon::Sheet,
                t!("Show or hide sheets"),
                false,
            );
            let tc_enabled = is_enabled(ctx.session, "sheet.tabColour");
            let tc_resp = ui
                .add_enabled_ui(tc_enabled, |ui| {
                    widgets::small_button(
                        ui,
                        Icon::Fill,
                        cat.translate(t!("Colour sheet tab")),
                        cat.translate(t!("Colour sheet tab")),
                        true,
                    )
                })
                .inner;
            egui::Popup::menu(&tc_resp).show(|ui| {
                if let Some(picked) =
                    widgets::color_palette(ui, cat, cat.translate(t!("No colour")))
                {
                    let hex = picked
                        .map(|[r, g, b]| format!("#{r:02X}{g:02X}{b:02X}"))
                        .unwrap_or_default();
                    *ctx.action = Some(Action::RunWith(
                        "sheet.tabColour",
                        ParamValues::new()
                            .with(
                                "sheet",
                                ParamValue::Text(
                                    active_sheet_name(ctx.session).unwrap_or_default(),
                                ),
                            )
                            .with("colour", ParamValue::Text(hex)),
                    ));
                    ui.close();
                }
            });
        });
    });
}

fn draw_table_design_tab(
    ui: &mut Ui,
    session: &Session,
    cat: &Catalogue,
    action: &mut Option<Action>,
) {
    let mut ctx = Ctx {
        session,
        cat,
        action,
    };
    draw_group(ui, t!("Properties"), false, cat, |ui| {
        ui.vertical(|ui| {
            draw_cmd_small(
                ui,
                &mut ctx,
                "table.rename",
                Icon::Name,
                t!("Rename table"),
                false,
            );
            draw_cmd_small(
                ui,
                &mut ctx,
                "table.resize",
                Icon::Table,
                t!("Resize table"),
                false,
            );
            draw_cmd_small(
                ui,
                &mut ctx,
                "table.convertToRange",
                Icon::Close,
                t!("Convert to range"),
                false,
            );
        });
    });
    draw_group(ui, t!("Table style options"), false, cat, |ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "table.headerRow",
                    Icon::Table,
                    t!("Header row"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "table.totalRow",
                    Icon::Sum,
                    t!("Total row"),
                    false,
                );
            });
            ui.horizontal(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "table.firstColumn",
                    Icon::Table,
                    t!("First column"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "table.lastColumn",
                    Icon::Table,
                    t!("Last column"),
                    false,
                );
            });
            ui.horizontal(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "table.bandedRows",
                    Icon::Table,
                    t!("Banded rows"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "table.bandedColumns",
                    Icon::Table,
                    t!("Banded columns"),
                    false,
                );
            });
        });
    });
    draw_group(ui, t!("Table styles"), false, cat, |ui| {
        let style_enabled = is_enabled(ctx.session, "table.style");
        let style_resp = ui
            .add_enabled_ui(style_enabled, |ui| {
                widgets::big_button(
                    ui,
                    Icon::FormatTable,
                    cat.translate(t!("Table style")),
                    cat.translate(t!("Table style")),
                    true,
                )
            })
            .inner;
        egui::Popup::menu(&style_resp).show(|ui| {
            for (label, style) in [
                (t!("Blue (Medium 2)"), "TableStyleMedium2"),
                (t!("Green (Medium 7)"), "TableStyleMedium7"),
                (t!("Orange (Medium 3)"), "TableStyleMedium3"),
                (t!("Grey (Medium 1)"), "TableStyleMedium1"),
                (t!("Light (Light 1)"), "TableStyleLight1"),
            ] {
                if ui.button(cat.translate(label)).clicked() {
                    *ctx.action = Some(Action::RunWith(
                        "table.style",
                        ParamValues::new().with("style", ParamValue::Text(style.to_owned())),
                    ));
                    ui.close();
                }
            }
        });
    });
    draw_group(ui, t!("Totals"), true, cat, |ui| {
        let fn_enabled = is_enabled(ctx.session, "table.totalFunction");
        let fn_resp = ui
            .add_enabled_ui(fn_enabled, |ui| {
                widgets::big_button(
                    ui,
                    Icon::Sum,
                    cat.translate(t!("Total function")),
                    cat.translate(t!("Total function")),
                    true,
                )
            })
            .inner;
        egui::Popup::menu(&fn_resp).show(|ui| {
            if ui
                .button(cat.translate(t!("Customize options...")))
                .clicked()
            {
                *ctx.action = Some(Action::Configure("table.totalFunction"));
                ui.close();
            }
        });
    });
}

fn draw_home_tab(ui: &mut Ui, session: &Session, cat: &Catalogue, action: &mut Option<Action>) {
    let mut ctx = Ctx {
        session,
        cat,
        action,
    };
    draw_group(ui, t!("Clipboard"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(ui, &mut ctx, "edit.paste", Icon::Paste, t!("Paste"), false);
            // Paste Special sits behind the arrow beside Paste, as in a split button, so the
            // group keeps three rows and its caption stays inside the ribbon.
            let gap = ui.spacing().item_spacing.x;
            ui.spacing_mut().item_spacing.x = 0.0;
            let options = widgets::split_arrow(ui, ctx.cat.translate(t!("Paste options")));
            ui.spacing_mut().item_spacing.x = gap;
            egui::Popup::menu(&options).show(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "edit.pasteSpecial",
                    Icon::Paste,
                    t!("Paste Special..."),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(ui, &mut ctx, "edit.cut", Icon::Cut, t!("Cut"), false);
                draw_cmd_small(ui, &mut ctx, "edit.copy", Icon::Copy, t!("Copy"), false);
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "edit.formatPainter",
                    Icon::Brush,
                    t!("Copy formatting"),
                    false,
                );
            });
        });
    });

    draw_group(ui, t!("Font"), false, cat, |ui| {
        draw_font_group(ui, ctx.session, ctx.cat, ctx.action);
    });

    draw_group(ui, t!("Alignment"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    for (id, icon, label) in [
                        ("home.alignTop", Icon::AlignTop, t!("Top align")),
                        ("home.alignMiddle", Icon::AlignMiddle, t!("Middle align")),
                        ("home.alignBottom", Icon::AlignBottom, t!("Bottom align")),
                    ] {
                        let en = is_enabled(ctx.session, id);
                        if ui
                            .add_enabled_ui(en, |ui| {
                                widgets::icon_button(ui, icon, cat.translate(label), false)
                            })
                            .inner
                            .clicked()
                        {
                            *ctx.action = Some(Action::Run(id));
                        }
                    }
                });
                ui.horizontal(|ui| {
                    for (id, icon, label) in [
                        ("home.alignLeft", Icon::AlignLeft, t!("Align left")),
                        ("home.alignCenter", Icon::AlignCenter, t!("Align centre")),
                        ("home.alignRight", Icon::AlignRight, t!("Align right")),
                    ] {
                        let en = is_enabled(ctx.session, id);
                        if ui
                            .add_enabled_ui(en, |ui| {
                                widgets::icon_button(ui, icon, cat.translate(label), false)
                            })
                            .inner
                            .clicked()
                        {
                            *ctx.action = Some(Action::Run(id));
                        }
                    }
                });
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "home.wrapText",
                    Icon::Wrap,
                    t!("Wrap text"),
                    false,
                );
                let merge_enabled = is_enabled(ctx.session, "home.mergeCenter");
                let (m_clicked, m_arrow) = ui
                    .add_enabled_ui(merge_enabled, |ui| {
                        widgets::split_button(
                            ui,
                            cat,
                            Icon::Merge,
                            None,
                            cat.translate(t!("Merge cells")),
                        )
                    })
                    .inner;
                if m_clicked {
                    *ctx.action = Some(Action::Run("home.mergeCenter"));
                }
                egui::Popup::menu(&m_arrow).show(|ui| {
                    for (label, id) in [
                        (t!("Merge & centre"), "home.mergeCenter"),
                        (t!("Merge across"), "home.mergeAcross"),
                        (t!("Merge cells"), "home.mergeCells"),
                        (t!("Unmerge cells"), "home.unmergeCells"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::Run(id));
                            ui.close();
                        }
                    }
                });
                let or_enabled = is_enabled(ctx.session, "home.orientation");
                let or_resp = ui
                    .add_enabled_ui(or_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::Orientation,
                            cat.translate(t!("Text orientation")),
                            cat.translate(t!("Text orientation")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&or_resp).show(|ui| {
                    for (label, angle) in [
                        (t!("Horizontal (0°)"), "0"),
                        (t!("Angle up (45°)"), "45"),
                        (t!("Angle down (-45°)"), "-45"),
                        (t!("Rotate up (90°)"), "90"),
                        (t!("Rotate down (-90°)"), "-90"),
                        (t!("Vertical text"), "vertical"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "home.orientation",
                                ParamValues::new()
                                    .with("angle", ParamValue::Text(angle.to_owned())),
                            ));
                            ui.close();
                        }
                    }
                });
            });
        });
    });

    draw_group(ui, t!("Number"), false, cat, |ui| {
        ui.vertical(|ui| {
            let nf_enabled = is_enabled(ctx.session, "home.numberFormat");
            let nf_resp = ui
                .add_enabled_ui(nf_enabled, |ui| {
                    widgets::combo_button(
                        ui,
                        cat.translate(t!("Number format")),
                        112.0,
                        cat.translate(t!("Custom format")),
                    )
                })
                .inner;
            egui::Popup::menu(&nf_resp).show(|ui| {
                for (label, code) in [
                    (t!("General (General)"), "General"),
                    (t!("Number (#,##0.00)"), "#,##0.00"),
                    (t!("VND currency (#,##0 ₫)"), "#,##0 \"₫\""),
                    (t!("Percentage (0.00%)"), "0.00%"),
                    (t!("Date (dd/mm/yyyy)"), "dd/mm/yyyy"),
                    (t!("Time (hh:mm)"), "hh:mm"),
                    (t!("Text (@)"), "@"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(Action::RunWith(
                            "home.numberFormat",
                            ParamValues::new().with("code", ParamValue::Text(code.to_owned())),
                        ));
                        ui.close();
                    }
                }
                ui.separator();
                if ui
                    .button(cat.translate(t!("Customize options...")))
                    .clicked()
                {
                    *ctx.action = Some(Action::Configure("home.numberFormat"));
                    ui.close();
                }
            });
            ui.horizontal(|ui| {
                for (id, icon, label) in [
                    ("home.currency", Icon::Currency, t!("Currency")),
                    ("home.percent", Icon::Percent, t!("Percent")),
                    ("home.decimalIncrease", Icon::DecInc, t!("More decimals")),
                    ("home.decimalDecrease", Icon::DecDec, t!("Fewer decimals")),
                ] {
                    let en = is_enabled(ctx.session, id);
                    if ui
                        .add_enabled_ui(en, |ui| {
                            widgets::icon_button(ui, icon, cat.translate(label), false)
                        })
                        .inner
                        .clicked()
                    {
                        *ctx.action = Some(Action::Run(id));
                    }
                }
            });
        });
    });

    draw_group(ui, t!("Styles"), false, cat, |ui| {
        ui.horizontal_top(|ui| {
            // The three style menus stacked, as the spreadsheet ribbon stacks them, so the Home
            // tab fits a 1440 px window without hiding the Cells group under the overflow arrow.
            ui.vertical(|ui| {
                let cf_enabled = is_enabled(ctx.session, "home.conditionalFormat");
                let cf_resp = ui
                    .add_enabled_ui(cf_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::CondFormat,
                            cat.translate(t!("Conditional formatting")),
                            cat.translate(t!("Conditional formatting")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&cf_resp).show(|ui| {
                    if ui
                        .button(cat.translate(t!("Data bar (Data Bar)")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::RunWith(
                            "home.conditionalFormat",
                            ParamValues::new()
                                .with("kind", ParamValue::Text("dataBar".to_owned()))
                                .with("color", ParamValue::Text("#08774D".to_owned())),
                        ));
                        ui.close();
                    }
                    if ui
                        .button(cat.translate(t!("Color scale (Color Scale)")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::RunWith(
                            "home.conditionalFormat",
                            ParamValues::new()
                                .with("kind", ParamValue::Text("colorScale".to_owned()))
                                .with(
                                    "stops",
                                    ParamValue::Text("0:#F8696B,50:#FFEB84,100:#63BE7B".to_owned()),
                                ),
                        ));
                        ui.close();
                    }
                    // Excel's one-click highlight and top/bottom rules, applied to the
                    // selection with its standard light red / green fills.
                    ui.separator();
                    for (label, kind, fill, font) in [
                        (t!("Above average"), "aboveAverage", "#C6EFCE", "#006100"),
                        (t!("Below average"), "belowAverage", "#FFC7CE", "#9C0006"),
                        (t!("Top 10 values"), "top", "#C6EFCE", "#006100"),
                        (t!("Bottom 10 values"), "bottom", "#FFC7CE", "#9C0006"),
                        (t!("Duplicate values"), "duplicate", "#FFC7CE", "#9C0006"),
                        (t!("Unique values"), "unique", "#FFEB9C", "#9C5700"),
                        (t!("Blank cells"), "blanks", "#FFEB9C", "#9C5700"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "home.conditionalFormat",
                                ParamValues::new()
                                    .with("kind", ParamValue::Text(kind.to_owned()))
                                    .with("fill", ParamValue::Text(fill.to_owned()))
                                    .with("fontColor", ParamValue::Text(font.to_owned())),
                            ));
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui
                        .button(cat.translate(t!("Clear rules from the selection")))
                        .clicked()
                    {
                        *ctx.action = Some(Action::RunWith(
                            "home.clearRules",
                            ParamValues::new()
                                .with("scope", ParamValue::Choice("selection".to_owned())),
                        ));
                        ui.close();
                    }
                    if ui.button(cat.translate(t!("Manage rules"))).clicked() {
                        *ctx.action = Some(trigger_command(ctx.session, "home.manageRules"));
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(cat.translate(t!("Custom rule..."))).clicked() {
                        *ctx.action = Some(Action::Configure("home.conditionalFormat"));
                        ui.close();
                    }
                });

                let ft_enabled = is_enabled(ctx.session, "home.formatAsTable");
                let ft_resp = ui
                    .add_enabled_ui(ft_enabled, |ui| {
                        widgets::small_button(
                            ui,
                            Icon::FormatTable,
                            cat.translate(t!("Format table")),
                            cat.translate(t!("Format table")),
                            true,
                        )
                    })
                    .inner;
                egui::Popup::menu(&ft_resp).show(|ui| {
                    for (label, style) in [
                        (t!("Blue (Medium 2)"), "TableStyleMedium2"),
                        (t!("Green (Medium 7)"), "TableStyleMedium7"),
                        (t!("Orange (Medium 3)"), "TableStyleMedium3"),
                        (t!("Grey (Medium 1)"), "TableStyleMedium1"),
                        (t!("Light (Light 1)"), "TableStyleLight1"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "home.formatAsTable",
                                ParamValues::new()
                                    .with("style", ParamValue::Text(style.to_owned())),
                            ));
                            ui.close();
                        }
                    }
                });

                let cs_enabled = is_enabled(ctx.session, "home.cellStyle");
                let cs_resp = ui
                    .add_enabled_ui(cs_enabled, |ui| {
                        widgets::small_button(ui, Icon::CellStyles, "Kiểu ô", "Kiểu ô", true)
                    })
                    .inner;
                egui::Popup::menu(&cs_resp).show(|ui| {
                    for (label, name) in [
                        (t!("Normal style (Normal)"), "Normal"),
                        (t!("Good style (Good)"), "Good"),
                        (t!("Neutral style (Neutral)"), "Neutral"),
                        (t!("Bad style (Bad)"), "Bad"),
                        (t!("Heading 1 style (Heading 1)"), "Heading 1"),
                        (t!("Total style (Total)"), "Total"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::RunWith(
                                "home.cellStyle",
                                ParamValues::new().with("name", ParamValue::Text(name.to_owned())),
                            ));
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ui.button(cat.translate(t!("New cell style"))).clicked() {
                        *ctx.action = Some(Action::Configure("home.newCellStyle"));
                        ui.close();
                    }
                });
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "home.increaseIndent",
                    Icon::IndentInc,
                    t!("Increase indent"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "home.decreaseIndent",
                    Icon::IndentDec,
                    t!("Decrease indent"),
                    false,
                );
            });
            ui.vertical(|ui| {
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "home.doubleUnderline",
                    Icon::Underline,
                    t!("Double underline"),
                    false,
                );
                draw_cmd_small(
                    ui,
                    &mut ctx,
                    "home.shrinkToFit",
                    Icon::Wrap,
                    t!("Shrink to fit"),
                    false,
                );
            });
        });
    });

    draw_group(ui, t!("Cells"), false, cat, |ui| {
        ui.vertical(|ui| {
            let ins_resp = widgets::small_button(
                ui,
                Icon::Insert,
                "Chèn",
                cat.translate(t!("Insert rows, columns or sheets")),
                true,
            );
            egui::Popup::menu(&ins_resp).show(|ui| {
                for (label, id) in [
                    (t!("Insert rows"), "row.insert"),
                    (t!("Insert columns"), "column.insert"),
                    (t!("Insert sheet"), "sheet.add"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(match (id, active_row_and_column(ctx.session)) {
                            ("row.insert", Some((row, _))) => Action::RunWith(
                                id,
                                ParamValues::new().with("at", ParamValue::Text(row)),
                            ),
                            ("column.insert", Some((_, col))) => Action::RunWith(
                                id,
                                ParamValues::new().with("at", ParamValue::Text(col)),
                            ),
                            _ => trigger_command(ctx.session, id),
                        });
                        ui.close();
                    }
                }
            });
            let del_resp = widgets::small_button(
                ui,
                Icon::Delete,
                "Xoá",
                cat.translate(t!("Delete rows, columns or sheets")),
                true,
            );
            egui::Popup::menu(&del_resp).show(|ui| {
                for (label, id) in [
                    (t!("Delete rows"), "row.delete"),
                    (t!("Delete columns"), "column.delete"),
                    (t!("Delete sheet"), "sheet.delete"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(match (id, active_row_and_column(ctx.session)) {
                            ("row.delete", Some((row, _))) => Action::RunWith(
                                id,
                                ParamValues::new().with("at", ParamValue::Text(row)),
                            ),
                            ("column.delete", Some((_, col))) => Action::RunWith(
                                id,
                                ParamValues::new().with("at", ParamValue::Text(col)),
                            ),
                            _ => trigger_command(ctx.session, id),
                        });
                        ui.close();
                    }
                }
            });
            let fmt_resp = widgets::small_button(
                ui,
                Icon::Format,
                cat.translate(t!("Format")),
                cat.translate(t!("Format cells or sheets")),
                true,
            );
            egui::Popup::menu(&fmt_resp).show(|ui| {
                for (label, id) in [
                    (t!("Column width..."), "column.format"),
                    (t!("Row height..."), "row.format"),
                    (t!("Rename sheet..."), "sheet.rename"),
                    (t!("Duplicate this sheet"), "sheet.copy"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        *ctx.action = Some(trigger_command(ctx.session, id));
                        ui.close();
                    }
                }
                ui.separator();
                let fits = is_enabled(ctx.session, "column.format");
                if ui
                    .add_enabled(
                        fits,
                        egui::Button::new(ctx.cat.translate(t!("AutoFit column width"))),
                    )
                    .clicked()
                {
                    *ctx.action = Some(Action::Autofit(false));
                    ui.close();
                }
                if ui
                    .add_enabled(
                        fits,
                        egui::Button::new(ctx.cat.translate(t!("AutoFit row height"))),
                    )
                    .clicked()
                {
                    *ctx.action = Some(Action::Autofit(true));
                    ui.close();
                }
            });
        });
    });

    draw_group(ui, t!("Editing"), true, cat, |ui| {
        ui.horizontal_top(|ui| {
            draw_cmd_big(
                ui,
                &mut ctx,
                "home.autoSum",
                Icon::Sum,
                t!("Auto sum"),
                false,
            );
            ui.vertical(|ui| {
                let fill_resp = widgets::small_button(
                    ui,
                    Icon::FillDown,
                    "Điền",
                    cat.translate(t!("Fill data")),
                    true,
                );
                egui::Popup::menu(&fill_resp).show(|ui| {
                    for (label, id) in [
                        (t!("Fill down (Ctrl+D)"), "home.fillDown"),
                        (t!("Fill right (Ctrl+R)"), "home.fillRight"),
                        (t!("Fill series..."), "edit.fill"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(trigger_command(ctx.session, id));
                            ui.close();
                        }
                    }
                });
                let clr_resp = widgets::small_button(
                    ui,
                    Icon::Eraser,
                    ctx.cat.translate(t!("Clear contents")),
                    ctx.cat.translate(t!("Clear contents")),
                    true,
                );
                egui::Popup::menu(&clr_resp).show(|ui| {
                    for (label, id) in [
                        (t!("Clear all"), "home.clear"),
                        (t!("Clear formats"), "home.clearFormat"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::Run(id));
                            ui.close();
                        }
                    }
                });
                let find_resp = widgets::small_button(
                    ui,
                    Icon::Find,
                    ctx.cat.translate(t!("Find")),
                    ctx.cat.translate(t!("Find")),
                    true,
                );
                egui::Popup::menu(&find_resp).show(|ui| {
                    for (label, id) in [
                        (t!("Find text..."), "edit.find"),
                        (t!("Find all..."), "edit.findAll"),
                        (t!("Replace text..."), "edit.replace"),
                    ] {
                        if ui.button(cat.translate(label)).clicked() {
                            *ctx.action = Some(Action::Configure(id));
                            ui.close();
                        }
                    }
                    if ui.button(cat.translate(t!("Go To..."))).clicked() {
                        *ctx.action = Some(Action::Configure("edit.goTo"));
                        ui.close();
                    }
                });
                let special = cat.translate(t!("Go To Special..."));
                if widgets::small_button(ui, Icon::Find, special, special, false).clicked() {
                    *ctx.action = Some(Action::Configure("edit.goToSpecial"));
                }
            });
        });
    });
    draw_group(ui, t!("Analysis"), false, cat, |ui| {
        let analyze_enabled = is_enabled(ctx.session, "home.analyzeData");
        let analyze_resp = ui
            .add_enabled_ui(analyze_enabled, |ui| {
                widgets::big_button(
                    ui,
                    Icon::Function,
                    cat.translate(t!("Analyze data")),
                    cat.translate(t!("Analyze data")),
                    false,
                )
            })
            .inner;
        if analyze_resp.clicked() {
            if let Some(range) = active_selection_range(ctx.session) {
                *ctx.action = Some(Action::RunWith(
                    "home.analyzeData",
                    ParamValues::new().with("source", ParamValue::Text(range)),
                ));
            } else {
                *ctx.action = Some(Action::Configure("home.analyzeData"));
            }
        }
    });
}

fn draw_control(
    ui: &mut Ui,
    control: &Control,
    session: &Session,
    cat: &Catalogue,
) -> Option<Action> {
    draw_control_as(ui, control, session, cat, None, false)
}

fn draw_font_group(ui: &mut Ui, session: &Session, cat: &Catalogue, action: &mut Option<Action>) {
    let style = session.active_document().and_then(|d| {
        let book = d
            .content()
            .as_any()
            .downcast_ref::<vietcell_model::Workbook>()?;
        let sheet = book.sheet_named(&d.selection().sheet)?;
        Some(
            book.styles
                .get(sheet.cells.get(d.selection().active_cell).style),
        )
    });
    let font_name = style.map_or(vietcell_core::DEFAULT_FONT, |s| s.font.name.as_str());
    let font_size = style.map_or_else(|| "11".to_owned(), |s| s.font.size.to_string());

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let name_enabled = is_enabled(session, "home.fontName");
            let name_resp = ui
                .add_enabled_ui(name_enabled, |ui| {
                    widgets::combo_button(ui, font_name, 114.0, cat.translate(t!("Font name")))
                })
                .inner;
            egui::Popup::menu(&name_resp).show(|ui| {
                // A family name is stored in the file as it is; only the menu entry is looked up.
                for name in [
                    vietcell_core::DEFAULT_FONT,
                    "Arial",
                    "Calibri",
                    t!("Times New Roman"),
                    "Tahoma",
                    "Verdana",
                    "Consolas",
                    t!("Courier New"),
                ] {
                    if ui
                        .selectable_label(font_name == name, cat.translate(name))
                        .clicked()
                    {
                        *action = Some(Action::RunWith(
                            "home.fontName",
                            ParamValues::new().with("font", ParamValue::Text(name.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });

            let size_enabled = is_enabled(session, "home.fontSize");
            let size_resp = ui
                .add_enabled_ui(size_enabled, |ui| {
                    widgets::combo_button(ui, &font_size, 44.0, cat.translate(t!("Font size")))
                })
                .inner;
            egui::Popup::menu(&size_resp).show(|ui| {
                for sz in [8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 36, 48, 72] {
                    let sz_str = sz.to_string();
                    if ui.selectable_label(font_size == sz_str, &sz_str).clicked() {
                        *action = Some(Action::RunWith(
                            "home.fontSize",
                            ParamValues::new().with("size", ParamValue::Number(f64::from(sz))),
                        ));
                        ui.close();
                    }
                }
            });

            for (id, icon, label) in [
                (
                    "home.increaseFontSize",
                    Icon::Plus,
                    t!("Increase font size"),
                ),
                (
                    "home.decreaseFontSize",
                    Icon::Minus,
                    t!("Decrease font size"),
                ),
            ] {
                let en = is_enabled(session, id);
                if ui
                    .add_enabled_ui(en, |ui| {
                        widgets::icon_button(ui, icon, cat.translate(label), false)
                    })
                    .inner
                    .clicked()
                {
                    *action = Some(Action::Run(id));
                }
            }
        });

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (id, icon, label, active) in [
                (
                    "home.bold",
                    Icon::Bold,
                    t!("Bold"),
                    style.is_some_and(|s| s.font.bold),
                ),
                (
                    "home.italic",
                    Icon::Italic,
                    t!("Italic"),
                    style.is_some_and(|s| s.font.italic),
                ),
                (
                    "home.underline",
                    Icon::Underline,
                    t!("Underline"),
                    style
                        .is_some_and(|s| s.font.underline != vietcell_core::style::Underline::None),
                ),
                (
                    "home.strikethrough",
                    Icon::Strike,
                    t!("Strikethrough"),
                    style.is_some_and(|s| s.font.strike),
                ),
            ] {
                let enabled = is_enabled(session, id);
                let translated = cat.translate(label);
                let tip = if enabled {
                    translated
                } else {
                    t!(cat, "Not available in this build")
                };
                if ui
                    .add_enabled_ui(enabled, |ui| {
                        widgets::icon_button(ui, icon, translated, active).on_hover_text(tip)
                    })
                    .inner
                    .clicked()
                {
                    *action = Some(trigger_command(session, id));
                }
            }

            // Borders split button + dropdown
            let border_id = egui::Id::unique("ribbon_last_border");
            let last_border: String = ui
                .ctx()
                .data(|d| d.get_temp::<String>(border_id))
                .unwrap_or_else(|| "all".to_owned());
            let border_enabled = is_enabled(session, "home.borders");
            let (border_main, border_arrow) = ui
                .add_enabled_ui(border_enabled, |ui| {
                    widgets::split_button(
                        ui,
                        cat,
                        Icon::Borders,
                        None,
                        cat.translate(t!("Borders")),
                    )
                })
                .inner;
            if border_main {
                *action = Some(Action::RunWith(
                    "home.borders",
                    ParamValues::new().with("preset", ParamValue::Text(last_border.clone())),
                ));
            }
            egui::Popup::menu(&border_arrow).show(|ui| {
                for (label, preset) in [
                    (t!("All Borders"), "all"),
                    (t!("Outside Borders"), "outside"),
                    (t!("Top Border"), "top"),
                    (t!("Bottom Border"), "bottom"),
                    (t!("Left Border"), "left"),
                    (t!("Right Border"), "right"),
                    (t!("No Border"), "none"),
                ] {
                    if ui.button(cat.translate(label)).clicked() {
                        ui.ctx()
                            .data_mut(|d| d.insert_temp(border_id, preset.to_owned()));
                        *action = Some(Action::RunWith(
                            "home.borders",
                            ParamValues::new().with("preset", ParamValue::Text(preset.to_owned())),
                        ));
                        ui.close();
                    }
                }
            });

            // Fill Color split button + palette
            let fill_id = egui::Id::unique("ribbon_last_fill_color");
            let last_fill: [u8; 3] = ui
                .ctx()
                .data(|d| d.get_temp::<[u8; 3]>(fill_id))
                .unwrap_or([255, 242, 204]);
            let fill_enabled = is_enabled(session, "home.fillColor");
            let [fr, fg, fb] = last_fill;
            let (fill_main, fill_arrow) = ui
                .add_enabled_ui(fill_enabled, |ui| {
                    widgets::split_button(
                        ui,
                        cat,
                        Icon::Fill,
                        Some(crate::theme::user_colour(fr, fg, fb)),
                        cat.translate(t!("Fill colour")),
                    )
                })
                .inner;
            if fill_main {
                *action = Some(Action::RunWith(
                    "home.fillColor",
                    ParamValues::new().with(
                        "colour",
                        ParamValue::Text(format!("#{fr:02X}{fg:02X}{fb:02X}")),
                    ),
                ));
            }
            egui::Popup::menu(&fill_arrow).show(|ui| {
                if let Some(picked) = widgets::color_palette(ui, cat, cat.translate(t!("No fill")))
                {
                    let hex = match picked {
                        Some(rgb @ [r, g, b]) => {
                            ui.ctx().data_mut(|d| d.insert_temp(fill_id, rgb));
                            format!("#{r:02X}{g:02X}{b:02X}")
                        }
                        None => String::new(),
                    };
                    *action = Some(Action::RunWith(
                        "home.fillColor",
                        ParamValues::new().with("colour", ParamValue::Text(hex)),
                    ));
                    ui.close();
                }
            });

            // Font Color split button + palette
            let font_color_id = egui::Id::unique("ribbon_last_font_color");
            let last_font_color: [u8; 3] = ui
                .ctx()
                .data(|d| d.get_temp::<[u8; 3]>(font_color_id))
                .unwrap_or([192, 0, 0]);
            let font_color_enabled = is_enabled(session, "home.fontColor");
            let [cr, cg, cb] = last_font_color;
            let (fc_main, fc_arrow) = ui
                .add_enabled_ui(font_color_enabled, |ui| {
                    widgets::split_button(
                        ui,
                        cat,
                        Icon::FontColor,
                        Some(crate::theme::user_colour(cr, cg, cb)),
                        cat.translate(t!("Font colour")),
                    )
                })
                .inner;
            if fc_main {
                *action = Some(Action::RunWith(
                    "home.fontColor",
                    ParamValues::new().with(
                        "colour",
                        ParamValue::Text(format!("#{cr:02X}{cg:02X}{cb:02X}")),
                    ),
                ));
            }
            egui::Popup::menu(&fc_arrow).show(|ui| {
                if let Some(picked) =
                    widgets::color_palette(ui, cat, cat.translate(t!("Automatic")))
                {
                    let hex = match picked {
                        Some(rgb @ [r, g, b]) => {
                            ui.ctx().data_mut(|d| d.insert_temp(font_color_id, rgb));
                            format!("#{r:02X}{g:02X}{b:02X}")
                        }
                        None => String::new(),
                    };
                    *action = Some(Action::RunWith(
                        "home.fontColor",
                        ParamValues::new().with("colour", ParamValue::Text(hex)),
                    ));
                    ui.close();
                }
            });
        });
    });
}

fn draw_control_as(
    ui: &mut Ui,
    control: &Control,
    session: &Session,
    cat: &Catalogue,
    caption: Option<&str>,
    icon_only: bool,
) -> Option<Action> {
    let state = state_of(session);
    let spec = session.registry().find(control.id);
    let enabled = spec.is_some_and(|s| (s.enabled)(state).is_yes());
    let label = cat.translate(control.label);
    let tip = if enabled {
        label
    } else {
        t!(cat, "Not available in this build")
    };
    let response = ui
        .add_enabled_ui(enabled, |ui| {
            if icon_only {
                let selected = session
                    .active_document()
                    .and_then(|d| {
                        let book = d
                            .content()
                            .as_any()
                            .downcast_ref::<vietcell_model::Workbook>()?;
                        let sheet = book.sheet_named(&d.selection().sheet)?;
                        let style = book
                            .styles
                            .get(sheet.cells.get(d.selection().active_cell).style);
                        Some(match control.id {
                            "home.bold" => style.font.bold,
                            "home.italic" => style.font.italic,
                            "home.underline" => {
                                style.font.underline != vietcell_core::style::Underline::None
                            }
                            _ => false,
                        })
                    })
                    .unwrap_or(false);
                widgets::icon_button(ui, control.icon, label, selected).on_hover_text(tip)
            } else if control.big {
                widgets::big_button(ui, control.icon, label, tip, false)
            } else {
                let response = widgets::small_button(
                    ui,
                    control.icon,
                    caption.unwrap_or(label),
                    tip,
                    caption.is_some(),
                );
                response
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
                response
            }
        })
        .inner;
    if response.clicked() {
        Some(
            if spec.is_some_and(|s| s.params.iter().any(|p| p.is_required())) {
                Action::Configure(control.id)
            } else {
                Action::Run(control.id)
            },
        )
    } else {
        None
    }
}

/// How much of the active tab's groups the ribbon card shows, recorded each frame for the scroll
/// arrows and for tests.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RibbonOverflow {
    /// Width of all the tab's groups.
    pub content: f32,
    /// Width of the card's content area.
    pub visible: f32,
    /// How far the groups are scrolled.
    pub offset: f32,
    /// Height of the tallest group (a column of small buttons) and of the content area.
    pub content_height: f32,
    pub visible_height: f32,
}

impl RibbonOverflow {
    /// Returns the stable id for the ribbon overflow state.
    fn id() -> egui::Id {
        egui::Id::unique("ribbon_overflow")
    }

    /// Where an arrow click asks the next frame's `ScrollArea` to scroll to.
    fn scroll_target_id(tab: &str) -> egui::Id {
        egui::Id::unique(("ribbon_scroll_target", tab))
    }

    /// Last frame's overflow.
    pub fn get(ctx: &egui::Context) -> RibbonOverflow {
        ctx.data(|d| d.get_temp(Self::id())).unwrap_or_default()
    }

    /// Whether the groups are wider than the card.
    pub fn overflows(&self) -> bool {
        self.content > self.visible + 0.5
    }
}

/// When the tab's groups are wider than the card, arrows at its edges scroll them (horizontal wheel or
/// trackpad input over the card still does too).
fn scroll_arrows(
    ui: &mut Ui,
    t: &Tokens,
    tab: &str,
    scroll: egui::scroll_area::ScrollAreaOutput<()>,
    cat: &Catalogue,
) {
    let inner = scroll.inner_rect;
    let max = (scroll.content_size.x - inner.width()).max(0.0);
    let overflow = RibbonOverflow {
        content: scroll.content_size.x,
        visible: inner.width(),
        offset: scroll.state.clamped_offset().x,
        content_height: scroll.content_size.y,
        visible_height: inner.height(),
    };
    ui.ctx()
        .data_mut(|d| d.insert_temp(RibbonOverflow::id(), overflow));
    if !overflow.overflows() {
        return;
    }
    let step = (inner.width() * 0.6).max(60.0);
    let mut target = None;
    for (left, show) in [
        (true, overflow.offset > 0.5),
        (false, overflow.offset < max - 0.5),
    ] {
        if !show {
            continue;
        }
        let r = if left {
            Rect::from_min_size(inner.left_top(), vec2(18.0, inner.height()))
        } else {
            Rect::from_min_size(
                pos2(inner.right() - 18.0, inner.top()),
                vec2(18.0, inner.height()),
            )
        };
        let resp = ui.interact(
            r,
            ui.scope_id().with(("ribbon_scroll_arrow", left)),
            Sense::click(),
        );
        ui.painter()
            .rect_filled(r, 4.0, if resp.hovered() { t.hover } else { t.ribbon });
        ui.painter().rect_stroke(
            r,
            4.0,
            Stroke::new(1.0, t.ribbon_border),
            StrokeKind::Inside,
        );
        icons::paint(
            ui.painter(),
            Rect::from_center_size(r.center(), vec2(14.0, 14.0)),
            if left { Icon::Left } else { Icon::Right },
            t.text,
        );
        let name = if left {
            t!(cat, "Scroll ribbon left")
        } else {
            t!(cat, "Scroll ribbon right")
        };
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        if resp.on_hover_text(name).clicked() {
            target = Some(if left {
                overflow.offset - step
            } else {
                overflow.offset + step
            });
        }
    }
    if let Some(x) = target {
        let frame = ui.ctx().cumulative_frame_nr();
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                RibbonOverflow::scroll_target_id(tab),
                (frame, x.clamp(0.0, max)),
            )
        });
        ui.ctx().request_repaint();
    }
}
