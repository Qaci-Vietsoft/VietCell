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
use vietcell_engine::{Session, cmd::State};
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
    Configure(&'static str),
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
        "home.conditionalFormatting",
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
    control!(t!("Editing"), "edit.fill", t!("Fill series"), FillDown),
];
const INSERT: &[Control] = &[
    control!(
        t!("Tables"),
        "insert.pivotTable",
        t!("Pivot table"),
        PivotTable,
        large
    ),
    control!(t!("Tables"), "insert.table", t!("Table"), Table, large),
    control!(
        t!("Illustrations"),
        "insert.picture",
        t!("Picture"),
        Picture,
        large
    ),
    control!(
        t!("Illustrations"),
        "insert.shapes",
        t!("Shapes"),
        Shapes,
        large
    ),
    control!(t!("Charts"), "insert.chart", t!("Chart"), Chart, large),
    control!(t!("Charts"), "insert.sparkline", t!("Sparkline"), ChartLine),
    control!(t!("Links and notes"), "insert.hyperlink", t!("Link"), Link),
    control!(t!("Links and notes"), "insert.note", t!("Edit note"), Note),
    control!(
        t!("Links and notes"),
        "insert.removeNote",
        t!("Remove note"),
        Note
    ),
    control!(
        t!("Links and notes"),
        "insert.removeHyperlink",
        t!("Remove link"),
        Link
    ),
    control!(
        t!("Links and notes"),
        "review.comment",
        t!("Comment"),
        Comment
    ),
    control!(t!("Text"), "insert.textBox", t!("Text box"), TextBox),
    control!(t!("Text"), "insert.equation", t!("Equation"), Equation),
    control!(t!("Text"), "insert.symbol", t!("Insert symbol"), Symbol),
    control!(t!("Controls"), "insert.checkbox", t!("Checkbox"), Check),
];
const DRAW: &[Control] = &[
    control!(t!("Drawing"), "draw.pen", t!("Pen"), Pen, large),
    control!(t!("Drawing"), "insert.shapes", t!("Shapes"), Shapes, large),
];
const PAGE: &[Control] = &[
    control!(
        t!("Page setup"),
        "page.setup",
        t!("Page setup"),
        PageLayout,
        large
    ),
    control!(
        t!("Page setup"),
        "page.orientation",
        t!("Orientation"),
        PageLayout,
        large
    ),
    control!(t!("Page setup"), "page.margins", t!("Margins"), PageLayout),
    control!(t!("Page setup"), "page.printArea", t!("Print area"), Print),
    control!(
        t!("Page setup"),
        "page.breaks",
        t!("Page breaks"),
        PageBreak
    ),
];
const FORMULAS: &[Control] = &[
    control!(
        t!("Calculation"),
        "formula.calculationMode",
        t!("Calculation mode"),
        Calc
    ),
    control!(
        t!("Functions"),
        "formula.insertFunction",
        t!("Insert function"),
        Function,
        large
    ),
    control!(t!("Functions"), "home.autoSum", t!("Auto sum"), Sum, large),
    control!(
        t!("Names"),
        "formula.defineName",
        t!("Defined names"),
        Book,
        large
    ),
    control!(
        t!("Calculation"),
        "formula.recalculate",
        t!("Recalculate workbook"),
        Calc,
        large
    ),
    control!(
        t!("Names"),
        "formula.deleteName",
        t!("Delete defined name"),
        Book
    ),
    control!(
        t!("Auditing"),
        "formulas.tracePrecedents",
        t!("Trace references"),
        Trace,
        large
    ),
];
const DATA: &[Control] = &[
    control!(t!("Import"), "file.open", t!("Import CSV"), Folder, large),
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
        t!("Data tools"),
        "data.textToColumns",
        t!("Split text"),
        Table
    ),
    control!(
        t!("Data tools"),
        "data.removeDuplicates",
        t!("Remove duplicates"),
        Eraser
    ),
    control!(
        t!("Data tools"),
        "data.validation",
        t!("Data validation"),
        Validation
    ),
    control!(t!("Outline"), "data.group", t!("Group"), Group),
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
        "review.translate",
        t!("Translate"),
        Spell,
        large
    ),
    control!(t!("Notes"), "review.comment", t!("Comment"), Comment, large),
    control!(
        t!("Protection"),
        "review.protectSheet",
        t!("Protect sheet"),
        Lock,
        large
    ),
];
const VIEW: &[Control] = &[
    control!(t!("Views"), "view.normal", t!("Normal view"), Normal, large),
    control!(
        t!("Views"),
        "view.pageLayout",
        t!("Page layout"),
        PageLayout,
        large
    ),
    control!(
        t!("View tools"),
        "view.freezePanes",
        t!("Freeze panes"),
        Freeze
    ),
    control!(t!("View tools"), "view.zoom", t!("Zoom"), Search),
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
        "Insert" => INSERT,
        "Draw" => DRAW,
        "PageLayout" => PAGE,
        "Formulas" => FORMULAS,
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
    ui.horizontal(|ui| {
        if ui.button(t!(cat, "File")).clicked() {
            state.tab = "File";
            state.collapsed = false;
        }
        egui::ScrollArea::horizontal()
            .id_salt("ribbon-tabs")
            .max_width((ui.available_width() - 36.0).max(100.0))
            .max_height(32.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (tab, key) in TABS {
                        let active = state.tab == *tab;
                        let label = cat.translate(key);
                        let font = theme::ui_font(13.5);
                        let tw = ui
                            .painter()
                            .layout_no_wrap(label.to_owned(), font.clone(), t.text)
                            .size()
                            .x;
                        let response = ui.add(
                            egui::Button::new(
                                egui::RichText::new(label)
                                    .color(if active { t.text } else { t.text_dim })
                                    .font(if active {
                                        theme::ui_bold(13.5)
                                    } else {
                                        font.clone()
                                    }),
                            )
                            .frame(false)
                            .min_size(vec2(tw + 22.0, 30.0)),
                        );
                        let r = response.rect;
                        if response.hovered() && !active {
                            ui.painter()
                                .rect_filled(r.shrink2(vec2(2.0, 4.0)), 5.0, t.hover);
                        }
                        if active {
                            let underline = Rect::from_center_size(
                                pos2(r.center().x, r.bottom() - 3.0),
                                vec2(tw.clamp(20.0, 40.0), 3.0),
                            );
                            ui.painter().rect_filled(underline, 1.5, t.accent);
                        }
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
                });
            });
        let label = if state.collapsed {
            t!(cat, "Expand ribbon")
        } else {
            t!(cat, "Collapse ribbon")
        };
        let (rect, response) = ui.allocate_exact_size(vec2(28.0, 30.0), Sense::click());
        super::icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), vec2(16.0, 16.0)),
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
    if state.collapsed {
        return None;
    }
    let left = ui.cursor().min.x;
    let screen = ui.ctx().content_rect();
    let fits = (screen.right() - left - (left - screen.left()).max(0.0)).max(0.0);
    let card = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width().min(fits), 106.0));
    ui.painter().rect_filled(card, 10.0, t.ribbon);
    ui.painter().rect_stroke(
        card,
        10.0,
        Stroke::new(1.0, t.ribbon_border),
        StrokeKind::Inside,
    );
    let inner = card.shrink2(vec2(10.0, 6.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        let mut area = egui::ScrollArea::horizontal().id_salt(("ribbon-groups", state.tab));
        if let Some((frame, x)) = ui
            .ctx()
            .data_mut(|d| d.remove_temp::<(u64, f32)>(RibbonOverflow::scroll_target_id(state.tab)))
            && ui.ctx().cumulative_frame_nr().saturating_sub(frame) <= 1
        {
            area = area.horizontal_scroll_offset(x);
        }
        let scroll = area.show(ui, |ui| {
            ui.horizontal_top(|ui| {
                if state.tab == "File" {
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
                    ] {
                        let enabled = session
                            .registry()
                            .find(id)
                            .is_some_and(|s| (s.enabled)(state_of(session)).is_yes());
                        if ui
                            .add_enabled_ui(enabled, |ui| {
                                widgets::big_button(
                                    ui,
                                    icon,
                                    cat.translate(label),
                                    cat.translate(label),
                                    false,
                                )
                            })
                            .inner
                            .clicked()
                        {
                            action = Some(Action::Run(id));
                        }
                    }
                } else {
                    let list = controls(state.tab);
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
                        ui.vertical(|ui| {
                            ui.set_min_height(78.0);
                            if state.tab == "Home" && group == "Font" {
                                draw_font_group(ui, items, session, cat, &mut action);
                            } else {
                                ui.horizontal_top(|ui| {
                                    for control in items.iter().filter(|c| c.big) {
                                        if let Some(clicked) =
                                            draw_control(ui, control, session, cat)
                                        {
                                            action = Some(clicked);
                                        }
                                    }
                                    let small: Vec<_> = items.iter().filter(|c| !c.big).collect();
                                    for chunk in small.chunks(3) {
                                        ui.vertical(|ui| {
                                            for control in chunk {
                                                if let Some(clicked) =
                                                    draw_control(ui, control, session, cat)
                                                {
                                                    action = Some(clicked);
                                                }
                                            }
                                        });
                                    }
                                });
                            }
                            ui.label(
                                egui::RichText::new(cat.translate(group))
                                    .size(11.0)
                                    .color(t.text_dim),
                            );
                        });
                        let (rect, _) = ui.allocate_exact_size(vec2(10.0, 82.0), Sense::hover());
                        ui.painter().line_segment(
                            [
                                pos2(rect.center().x, rect.top() + 4.0),
                                pos2(rect.center().x, rect.bottom() - 4.0),
                            ],
                            Stroke::new(1.0, t.separator),
                        );
                        at = end;
                    }
                }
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
fn draw_control(
    ui: &mut Ui,
    control: &Control,
    session: &Session,
    cat: &Catalogue,
) -> Option<Action> {
    draw_control_as(ui, control, session, cat, None, false)
}
fn draw_font_group(
    ui: &mut Ui,
    items: &[Control],
    session: &Session,
    cat: &Catalogue,
    action: &mut Option<Action>,
) {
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
    ui.horizontal(|ui| {
        for id in ["home.fontName", "home.fontSize"] {
            if let Some(c) = items.iter().find(|c| c.id == id) {
                let caption = style.map(|s| {
                    if id == "home.fontName" {
                        s.font.name.clone()
                    } else {
                        s.font.size.to_string()
                    }
                });
                if let Some(clicked) =
                    draw_control_as(ui, c, session, cat, caption.as_deref(), false)
                {
                    *action = Some(clicked);
                }
            }
        }
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for c in items
            .iter()
            .filter(|c| !matches!(c.id, "home.fontName" | "home.fontSize"))
        {
            if let Some(clicked) = draw_control_as(ui, c, session, cat, None, true) {
                *action = Some(clicked);
            }
        }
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
    let doc = session.active_document();
    let state = doc.map_or(State::default(), |d| State {
        has_document: true,
        modified: d.is_modified(),
        can_undo: d.history().can_undo(),
        can_redo: d.history().can_redo(),
        selected_cells: d.selection().selected_cells(),
    });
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
