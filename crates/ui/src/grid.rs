mod geometry;
pub mod selection;
use crate::{
    editor::{self, Editor, Surface},
    theme,
};
use egui::{Align2, CursorIcon, FontId, Id, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use vietcell_core::addr::{CellAddr, MAX_COLUMN, MAX_ROW, RangeAddr};
use vietcell_core::{
    serial::DateSystem,
    style::{BorderStyle, HAlign, PatternType, StyleTable, Theme, Underline, VAlign},
    value::Value,
};
use vietcell_engine::session::Selection;
use vietcell_i18n::{Catalogue, t};
use vietcell_model::sheet::Sheet;

#[derive(Clone, Copy, Debug, PartialEq)]
enum DragState {
    ResizeCol {
        col: u32,
        start_x: f32,
        orig_width: f32,
        preview_width: f32,
    },
    ResizeRow {
        row: u32,
        start_y: f32,
        orig_height: f32,
        preview_height: f32,
    },
    Fill {
        source: RangeAddr,
        target: RangeAddr,
        direction: &'static str,
    },
    Select {
        start: CellAddr,
        current: CellAddr,
        formula_point: bool,
    },
}

#[derive(Default, Debug)]
pub struct GridState {
    pub cells_read: usize,
    pub visible_rows: u32,
    pub reveal: bool,
    pub anchor: Option<CellAddr>,
    pub layout_builds: usize,
    geometry: Option<geometry::Geometry>,
    dropdown_open: Option<CellAddr>,
    rendered_row_range: Option<(u32, u32)>,
    frozen_rows: u32,
    drag: Option<DragState>,
}
impl GridState {
    pub fn clear_layout(&mut self) {
        self.geometry = None;
        self.cells_read = 0;
        self.visible_rows = 0;
        self.dropdown_open = None;
        self.rendered_row_range = None;
        self.frozen_rows = 0;
        self.drag = None;
    }
    pub fn rendered_row_height(&self, row: u32) -> Option<f32> {
        let g = self.geometry.as_ref()?;
        let visible = (row >= 1 && row <= self.frozen_rows)
            || self
                .rendered_row_range
                .is_some_and(|(lo, hi)| row >= lo && row <= hi);
        (visible && (1..=MAX_ROW).contains(&row))
            .then(|| (g.rows.start(row) - g.rows.start(row - 1)) as f32)
    }
    pub fn rendered_column_width(&self, column: u32) -> Option<f32> {
        let g = self.geometry.as_ref()?;
        (1..=MAX_COLUMN)
            .contains(&column)
            .then(|| (g.columns.start(column) - g.columns.start(column - 1)) as f32)
    }
}
pub enum Action {
    Select(CellAddr),
    Extend(CellAddr),
    /// A column header was clicked: select the whole column.
    SelectColumn(u32),
    /// A column header was shift-clicked: extend the selection to include this column.
    ExtendColumn(u32),
    /// A row header was clicked: select the whole row.
    SelectRow(u32),
    /// A row header was shift-clicked: extend the selection to include this row.
    ExtendRow(u32),
    /// A table header's filter arrow chose a sort direction for one column.
    SortColumn {
        range: RangeAddr,
        column: u32,
        ascending: bool,
    },
    /// A table header's filter arrow cleared the filter on one column.
    ClearColumnFilter(u32),
    /// A table header's filter arrow applied a value-list filter (Excel's checkbox list) to one
    /// column: keep rows whose text is in `values`, plus blank rows if `blanks` is set.
    FilterByValues {
        column: u32,
        values: Vec<String>,
        blanks: bool,
    },
    /// A cell's right-click context menu chose a command that takes no parameters.
    RunSimple(&'static str),
    InsertRowAt(u32),
    DeleteRowAt(u32),
    /// A row or column header's menu hid or showed the selected rows (`rows`) or columns.
    SetVisibility {
        rows: bool,
        hidden: bool,
    },
    /// A chart was dragged to a new top-left cell.
    MoveChart {
        id: String,
        anchor: CellAddr,
    },
    /// A chart's menu changed its type.
    ChartType {
        id: String,
        kind: &'static str,
    },
    /// A chart's menu deleted it.
    DeleteChart(String),
    /// A drawing object (shape, picture, text box, chip…) was dragged to a new top-left cell.
    MoveObject {
        id: String,
        anchor: CellAddr,
    },
    /// A drawing object's corner handle resized it (the anchor moves for top/left corners).
    ResizeObject {
        id: String,
        anchor: CellAddr,
        width: f64,
        height: f64,
    },
    /// A drawing object's menu asked to edit its text.
    EditObjectText(String),
    /// A drawing object's menu deleted it.
    DeleteObject(String),
    InsertColumnAt(u32),
    DeleteColumnAt(u32),
    Edit(CellAddr),
    Commit,
    Cancel,
    ToggleCheckbox(CellAddr),
    SetCellValue {
        cell: CellAddr,
        text: String,
    },
    ResizeColumns {
        range: String,
        size: f32,
    },
    ResizeRows {
        range: String,
        size: f32,
    },
    /// Fit rows (`rows`) or columns to their content: the double-clicked line, or every
    /// selected whole line when it is one of them.
    Autofit {
        rows: bool,
        range: String,
    },
    Fill {
        range: RangeAddr,
        direction: &'static str,
    },
    PointFormula(RangeAddr),
    /// Tab was pressed in the cell editor while its draft starts with `=`: ask the assistant
    /// for a formula draft from the rest of the text. Never fired by any keystroke before Tab;
    /// see `ai-assistant` task 3.4a.
    RequestDraft,
}

pub struct View<'a> {
    pub snapshot: std::sync::Arc<dyn vietcell_engine::session::content::Content>,
    pub sheet: &'a Sheet,
    pub selection: &'a Selection,
    pub styles: &'a StyleTable,
    pub theme: &'a Theme,
    pub date_system: DateSystem,
    /// Show Formulas is on: formula cells show their formula instead of the result.
    pub show_formulas: bool,
    /// The active locale, or `None` when none could be loaded. Carried rather than reached
    /// for, so the grid shows what the session decided instead of deciding again.
    pub locale: Option<&'a vietcell_i18n::Locale>,
    pub charts: Vec<vietcell_engine::cmd::charts::ChartDef>,
    pub sparklines: Vec<vietcell_engine::cmd::charts::SparklineGroup>,
    pub objects: Vec<vietcell_engine::cmd::visual_objects::VisualObject>,
    /// Trace Precedents/Dependents arrows: from a cell or range to the cell that uses it.
    pub arrows: Vec<(RangeAddr, CellAddr)>,
    /// Printed pages (range, page number) when the sheet is in Page Break Preview or Page
    /// Layout view; empty in Normal view.
    pub pages: Vec<(RangeAddr, u32)>,
    /// Page Break Preview (blue page outlines and page numbers) rather than Page Layout
    /// (dashed page edges).
    pub page_break_preview: bool,
}
pub fn draw(
    ui: &mut egui::Ui,
    view: View<'_>,
    editor: &mut Editor,
    state: &mut GridState,
    cat: &Catalogue,
) -> Option<Action> {
    // Built once per frame: the borrows of the locale's words are cheap, and parsing a format
    // code per cell is what the cache in `numfmt` is for when that lands.
    let borrowed = view.locale.map(vietcell_model::display::Borrowed::new);
    let conventions = borrowed.as_ref().map(|b| b.conventions());
    let sheet = view.sheet;
    let active = view.selection.active_cell;
    let lone_cell = matches!(view.selection.areas.as_slice(), [only] if only.is_single_cell());
    let mut action = None;
    state.cells_read = 0;
    let zoom = f32::from(sheet.view_zoom.clamp(10, 400)) / 100.0;
    let header_w = if sheet.show_headings {
        theme::HEADER_WIDTH
    } else {
        0.0
    };
    let header_h = if sheet.show_headings {
        theme::HEADER_HEIGHT
    } else {
        0.0
    };
    let padding = 2.0 / 0.75;
    let reveal = std::mem::take(&mut state.reveal);
    if state.geometry.as_ref().is_none_or(|g| !g.matches(&view)) {
        state.geometry = Some(geometry::Geometry::new(&view));
        state.layout_builds = state.layout_builds.saturating_add(1);
    }
    let geometry = state
        .geometry
        .get_or_insert_with(|| geometry::Geometry::new(&view));
    if let Some(key) = geometry.warning {
        ui.colored_label(theme::WARNING, cat.translate(key));
    }
    let frozen_rows = sheet.freeze.map_or(0, |f| f.frozen_rows).min(MAX_ROW);
    let frozen_cols = sheet.freeze.map_or(0, |f| f.frozen_cols).min(MAX_COLUMN);
    let frozen_h = (geometry.rows.start(frozen_rows) as f32) * zoom;
    let frozen_w = (geometry.columns.start(frozen_cols) as f32) * zoom;
    egui::ScrollArea::both()
        .id_salt("workbook-grid")
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let (_, full) = ui.allocate_space(vec2(
                header_w + geometry.columns.start(MAX_COLUMN) as f32 * zoom,
                header_h + geometry.rows.start(MAX_ROW) as f32 * zoom,
            ));
            let origin = full.min;
            let first_row = (geometry
                .rows
                .at(f64::from((viewport.top().max(0.0) + frozen_h) / zoom))
                + 1)
            .max(frozen_rows + 1)
            .min(MAX_ROW);
            let last_row = (geometry.rows.at(f64::from(viewport.bottom() / zoom)) + 1).min(MAX_ROW);
            let first_col = (geometry
                .columns
                .at(f64::from((viewport.left().max(0.0) + frozen_w) / zoom))
                + 1)
            .max(frozen_cols + 1)
            .min(MAX_COLUMN);
            let last_col =
                (geometry.columns.at(f64::from(viewport.right() / zoom)) + 1).min(MAX_COLUMN);
            state.frozen_rows = frozen_rows;
            state.rendered_row_range = Some((first_row, last_row));
            state.visible_rows =
                (geometry.rows.visible(first_row - 1, last_row - 1).count() as u32).max(1);
            let cell_rect = |row: u32, col: u32| {
                let x = if col <= frozen_cols {
                    origin.x
                        + viewport.left()
                        + header_w
                        + geometry.columns.start(col - 1) as f32 * zoom
                } else {
                    origin.x + header_w + geometry.columns.start(col - 1) as f32 * zoom
                };
                let y = if row <= frozen_rows {
                    origin.y
                        + viewport.top()
                        + header_h
                        + geometry.rows.start(row - 1) as f32 * zoom
                } else {
                    origin.y + header_h + geometry.rows.start(row - 1) as f32 * zoom
                };
                Rect::from_min_size(
                    pos2(x, y),
                    vec2(
                        (geometry.columns.start(col) - geometry.columns.start(col - 1)) as f32
                            * zoom,
                        (geometry.rows.start(row) - geometry.rows.start(row - 1)) as f32 * zoom,
                    ),
                )
            };
            let clip = Rect::from_min_max(
                origin + viewport.min.to_vec2() + vec2(header_w, header_h),
                origin + viewport.max.to_vec2(),
            );
            ui.painter().rect_filled(ui.clip_rect(), 0.0, theme::CARD);
            if let Some(path) = &sheet.background_image {
                let cache_id = egui::Id::unique(("vc_bg", path.as_str()));
                let cached = ui
                    .ctx()
                    .data_mut(|d| d.get_temp::<Option<egui::TextureHandle>>(cache_id));
                let tex = match cached {
                    Some(t) => t,
                    None => {
                        let t = image::open(path).ok().map(|img| {
                            let rgba = img.to_rgba8();
                            let size = [rgba.width() as usize, rgba.height() as usize];
                            let color_img =
                                egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                            ui.ctx().load_texture(
                                format!("vc_bg_{path}"),
                                color_img,
                                egui::TextureOptions::LINEAR,
                            )
                        });
                        ui.ctx().data_mut(|d| d.insert_temp(cache_id, t.clone()));
                        t
                    }
                };
                if let Some(tex) = tex {
                    let tile_w = tex.size_vec2().x * zoom;
                    let tile_h = tex.size_vec2().y * zoom;
                    let clip = Rect::from_min_max(
                        origin + viewport.min.to_vec2() + vec2(header_w, header_h),
                        origin + viewport.max.to_vec2(),
                    );
                    if tile_w > 0.5 && tile_h > 0.5 {
                        let anchor = origin + vec2(header_w, header_h);
                        let start_col = ((clip.min.x - anchor.x) / tile_w).floor() as i64;
                        let start_row = ((clip.min.y - anchor.y) / tile_h).floor() as i64;
                        let end_col = ((clip.max.x - anchor.x) / tile_w).ceil() as i64;
                        let end_row = ((clip.max.y - anchor.y) / tile_h).ceil() as i64;
                        const MAX_BACKGROUND_TILES: usize = 400;
                        let mut painted = 0usize;
                        let bg_painter = ui.painter().with_clip_rect(clip);
                        'tile_rows: for ty in start_row..=end_row {
                            for tx in start_col..=end_col {
                                if painted >= MAX_BACKGROUND_TILES {
                                    break 'tile_rows;
                                }
                                let tile_min =
                                    anchor + vec2(tx as f32 * tile_w, ty as f32 * tile_h);
                                let tile_rect = Rect::from_min_size(tile_min, vec2(tile_w, tile_h));
                                bg_painter.image(
                                    tex.id(),
                                    tile_rect,
                                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                    theme::IMAGE_TINT,
                                );
                                painted += 1;
                            }
                        }
                    }
                }
            }
            let mut row_list: Vec<u32> = (1..=frozen_rows)
                .filter(|&r| !sheet.lines.rows.get(r).hidden.is_hidden())
                .collect();
            if first_row <= last_row {
                row_list.extend(
                    geometry
                        .rows
                        .visible(first_row - 1, last_row - 1)
                        .map(|i| i + 1),
                );
            }
            let mut col_list: Vec<u32> = (1..=frozen_cols)
                .filter(|&c| !sheet.lines.cols.get(c).hidden.is_hidden())
                .collect();
            if first_col <= last_col {
                col_list.extend(
                    geometry
                        .columns
                        .visible(first_col - 1, last_col - 1)
                        .map(|i| i + 1),
                );
            }
            let mut cf_population = std::collections::HashMap::<usize, Vec<Value>>::new();
            let mut visual_population = std::collections::HashMap::<usize, Vec<f64>>::new();
            // Formula rules need the workbook's values; build the evaluator only when the sheet
            // has one.
            let has_formula_rule = sheet.cf_rules.iter().any(|(_, rule)| {
                matches!(
                    rule.kind,
                    vietcell_model::cf::RuleKind::Condition(
                        vietcell_model::cf::kinds::Kind::Formula { .. }
                    )
                )
            });
            let cf_formulas = has_formula_rule
                .then(|| {
                    view.snapshot
                        .as_any()
                        .downcast_ref::<vietcell_model::Workbook>()
                        .and_then(|book| {
                            vietcell_engine::cmd::auditing::FormulaRuleEvaluator::new(
                                book,
                                sheet.name(),
                                view.date_system,
                            )
                        })
                })
                .flatten();
            for &row in &row_list {
                for &col in &col_list {
                    let Ok(address) = CellAddr::new(row, col) else {
                        continue;
                    };
                    // A merged area is painted once, as one cell holding its top-left value,
                    // from the first of its cells on screen; the rest of it is skipped so no
                    // grid line or stray value shows inside it.
                    let (address, rect) = match sheet.merges.containing(address) {
                        Some(area) => {
                            let first_row = row_list
                                .iter()
                                .copied()
                                .find(|r| (area.top_row()..=area.bottom_row()).contains(r));
                            let first_col = col_list
                                .iter()
                                .copied()
                                .find(|c| (area.left_column()..=area.right_column()).contains(c));
                            if first_row != Some(row) || first_col != Some(col) {
                                continue;
                            }
                            let top_left = CellAddr::new(area.top_row(), area.left_column())
                                .unwrap_or(address);
                            let whole = cell_rect(area.top_row(), area.left_column())
                                .union(cell_rect(area.bottom_row(), area.right_column()));
                            (top_left, whole)
                        }
                        None => (address, cell_rect(row, col)),
                    };
                    if !rect.intersects(clip) {
                        continue;
                    }
                    state.cells_read += 1;
                    let cell = sheet.cells.get(address);
                    let base_style = view.styles.get(cell.style);
                    let conditional = (!sheet.cf_rules.is_empty())
                        .then(|| {
                            conditional_effect(
                                sheet,
                                address,
                                cell.cached_value(),
                                view.date_system,
                                &mut cf_population,
                                cf_formulas.as_ref(),
                            )
                        })
                        .flatten();
                    let styled;
                    let style = match &conditional {
                        Some(effect) => {
                            styled = with_effect(base_style, effect);
                            &styled
                        }
                        None => base_style,
                    };
                    // Scrolled cells stay out of the frozen panes: without this a row scrolled
                    // up under the frozen header row painted its text through it.
                    let mut cell_clip = clip;
                    if row > frozen_rows {
                        cell_clip.min.y = cell_clip.min.y.max(clip.min.y + frozen_h);
                    }
                    if col > frozen_cols {
                        cell_clip.min.x = cell_clip.min.x.max(clip.min.x + frozen_w);
                    }
                    let painter = ui.painter().with_clip_rect(rect.intersect(cell_clip));
                    if style.fill.pattern != PatternType::None
                        && let Some(rgb) = style.fill.fg.resolve(view.theme)
                    {
                        painter.rect_filled(rect, 0.0, theme::tab_colour(rgb));
                    } else if let Some(table) = sheet.tables.iter().find(|t| t.contains(address)) {
                        if table.header_row && row == table.range.top_row() {
                            painter.rect_filled(rect, 0.0, theme::APP_TINT);
                        } else if table.style.show_row_stripes
                            && (row - table.range.top_row()) % 2 == 1
                        {
                            painter.rect_filled(rect, 0.0, theme::TABLE_STRIPE);
                        }
                    }
                    if !sheet.cf_rules.is_empty() {
                        draw_visual_rules(
                            &painter,
                            sheet,
                            address,
                            cell.cached_value(),
                            rect,
                            &mut visual_population,
                            view.theme,
                        );
                    }
                    // A lone selected cell is shown by its border only, however the click
                    // recorded it (no area, or a one-cell area).
                    let selected =
                        !lone_cell && view.selection.areas.iter().any(|r| r.contains(address));
                    if selected {
                        painter.rect_filled(rect, 0.0, theme::SELECTION_FILL);
                    }
                    if sheet.show_gridlines {
                        painter.vline(
                            rect.right() - 0.5,
                            rect.y_range(),
                            Stroke::new(1.0, theme::GRID_LINE),
                        );
                        painter.hline(
                            rect.x_range(),
                            rect.bottom() - 0.5,
                            Stroke::new(1.0, theme::GRID_LINE),
                        );
                    }
                    let is_checkbox = style.num_fmt.as_str() == "checkbox";
                    let formula_text = match &cell.content {
                        vietcell_model::cells::CellContent::Formula { source, .. }
                            if view.show_formulas =>
                        {
                            Some(vietcell_engine::calculation::display_formula(
                                source,
                                view.locale.is_none_or(|l| l.decimal_separator == ','),
                            ))
                        }
                        _ => None,
                    };
                    let text = match &conventions {
                        _ if formula_text.is_some() => formula_text.clone().unwrap_or_default(),
                        Some(conventions) => vietcell_model::display::value(
                            cell.cached_value(),
                            style.num_fmt.as_str(),
                            view.date_system,
                            conventions,
                        ),
                        // No locale loaded, which is a packaging defect rather than a state a
                        // person can reach. The value is shown as stored rather than under
                        // conventions nobody chose.
                        None => vietcell_model::display::plain(cell.cached_value()),
                    };
                    let numeric =
                        matches!(cell.cached_value(), vietcell_core::value::Value::Number(_));
                    let in_table_header = sheet
                        .tables
                        .iter()
                        .any(|t| t.contains(address) && t.header_row && row == t.range.top_row());
                    let is_hyperlink = sheet.hyperlinks.contains_key(&address);
                    let colour = if is_hyperlink {
                        theme::PRIMARY
                    } else if in_table_header && style.fill.pattern == PatternType::None {
                        theme::ON_TINT
                    } else {
                        style
                            .font
                            .color
                            .resolve(view.theme)
                            .map_or(theme::TEXT, theme::tab_colour)
                    };
                    let font = FontId::new(
                        style.font.size / 0.75,
                        if style.font.bold || in_table_header {
                            egui::FontFamily::Name("Semibold".into())
                        } else {
                            egui::FontFamily::Proportional
                        },
                    );
                    let mut job = egui::text::LayoutJob::single_section(
                        geometry
                            .cells
                            .get(&address)
                            .filter(|_| formula_text.is_none())
                            .map_or_else(|| text.clone(), |c| c.lines.join("\n")),
                        egui::TextFormat {
                            font_id: font,
                            color: colour,
                            italics: style.font.italic,
                            underline: if style.font.underline != Underline::None || is_hyperlink {
                                Stroke::new(1.0, colour)
                            } else {
                                Stroke::NONE
                            },
                            strikethrough: if style.font.strike {
                                Stroke::new(1.0, colour)
                            } else {
                                Stroke::NONE
                            },
                            ..Default::default()
                        },
                    );
                    if let Some(prepared) = geometry.cells.get(&address) {
                        for section in &mut job.sections {
                            section.format.line_height = Some(prepared.line_height / 0.75);
                        }
                    } else if style.align.wrap {
                        job.wrap.max_width = (rect.width() - padding * 2.0).max(1.0);
                    }
                    let mut galley = ui.fonts_mut(|f| f.layout_job(job.clone()));
                    // Use measured glyph widths: proportional fonts and font sizes make a
                    // fixed characters-per-column estimate inaccurate.
                    if numeric && let Some(conventions) = &conventions {
                        // A number may run to within a pixel of each gridline before it is
                        // shortened: with the full text padding, a six-digit amount in a
                        // default-width column turned into 4E+05 although it fits.
                        let available = (rect.width() - 2.0).max(0.0);
                        if galley.size().x > available {
                            for chars in (0..text.chars().count()).rev() {
                                job.text = vietcell_model::display::value_in_column(
                                    cell.cached_value(),
                                    style.num_fmt.as_str(),
                                    view.date_system,
                                    conventions,
                                    chars,
                                );
                                for section in &mut job.sections {
                                    section.byte_range = egui::text::ByteIndex(0)
                                        ..egui::text::ByteIndex(job.text.len());
                                }
                                galley = ui.fonts_mut(|f| f.layout_job(job.clone()));
                                if galley.size().x <= available {
                                    break;
                                }
                            }
                        }
                    }
                    let horizontal = match style.align.h {
                        HAlign::Center | HAlign::CenterAcross => 0.5,
                        HAlign::Right => 1.0,
                        HAlign::General if numeric => 1.0,
                        _ => 0.0,
                    };
                    // A number wider than the padded box (but fitting the cell) shrinks the side
                    // padding so it stays inside its gridlines.
                    let side = if numeric && galley.size().x > rect.width() - padding * 2.0 {
                        ((rect.width() - galley.size().x) / 2.0).clamp(0.0, padding)
                    } else {
                        padding
                    };
                    let x = rect.left()
                        + side
                        + (rect.width() - side * 2.0 - galley.size().x) * horizontal;
                    let y = match style.align.v {
                        VAlign::Top => rect.top() + padding,
                        VAlign::Bottom => rect.bottom() - padding - galley.size().y,
                        _ => rect.center().y - galley.size().y / 2.0,
                    };
                    if is_checkbox {
                        let checked = matches!(
                            cell.cached_value(),
                            vietcell_core::value::Value::Logical(true)
                        );
                        let box_rect = Rect::from_center_size(rect.center(), vec2(14.0, 14.0));
                        if checked {
                            painter.rect_filled(box_rect, 2.0, theme::APP_TINT);
                            painter.line_segment(
                                [
                                    box_rect.left_center() + vec2(3.0, 0.0),
                                    box_rect.center_bottom() + vec2(-1.0, -3.0),
                                ],
                                Stroke::new(1.8, theme::CARD),
                            );
                            painter.line_segment(
                                [
                                    box_rect.center_bottom() + vec2(-1.0, -3.0),
                                    box_rect.right_top() + vec2(-3.0, 3.5),
                                ],
                                Stroke::new(1.8, theme::CARD),
                            );
                        } else {
                            painter.rect_filled(box_rect, 2.0, theme::CARD);
                            painter.rect_stroke(
                                box_rect,
                                2.0,
                                Stroke::new(1.5, theme::TEXT),
                                StrokeKind::Inside,
                            );
                        }
                    } else {
                        painter.galley(pos2(x, y), galley, colour);
                    }
                    if sheet.notes.contains_key(&address) {
                        let corner = rect.right_top() + vec2(-2.0, 2.0);
                        painter.add(egui::Shape::convex_polygon(
                            vec![corner, corner + vec2(-7.0, 0.0), corner + vec2(0.0, 7.0)],
                            theme::TEXT,
                            Stroke::NONE,
                        ));
                    }
                    for (line, start, end) in [
                        (style.borders.left, rect.left_top(), rect.left_bottom()),
                        (style.borders.right, rect.right_top(), rect.right_bottom()),
                        (style.borders.top, rect.left_top(), rect.right_top()),
                        (
                            style.borders.bottom,
                            rect.left_bottom(),
                            rect.right_bottom(),
                        ),
                    ] {
                        if line.style != BorderStyle::None {
                            let color = line
                                .color
                                .resolve(view.theme)
                                .map_or(theme::TEXT, theme::tab_colour);
                            painter
                                .line_segment([start, end], Stroke::new(line.style.width(), color));
                        }
                    }
                    if address == active {
                        painter.rect_stroke(
                            rect.shrink(0.5),
                            0.0,
                            Stroke::new(2.0, theme::APP_TINT),
                            StrokeKind::Inside,
                        );
                    }
                    if sheet.threads.contains_key(&address) {
                        let pts = vec![
                            pos2(rect.right() - 7.0, rect.top()),
                            pos2(rect.right(), rect.top()),
                            pos2(rect.right(), rect.top() + 7.0),
                        ];
                        painter.add(egui::Shape::convex_polygon(
                            pts,
                            theme::PRIMARY,
                            Stroke::NONE,
                        ));
                    } else if sheet.notes.contains_key(&address) {
                        let pts = vec![
                            pos2(rect.right() - 6.0, rect.top()),
                            pos2(rect.right(), rect.top()),
                            pos2(rect.right(), rect.top() + 6.0),
                        ];
                        painter.add(egui::Shape::convex_polygon(
                            pts,
                            theme::WARNING,
                            Stroke::NONE,
                        ));
                    }
                    if address == active && editor.surface == Some(Surface::Cell) {
                        // The same function-name completion as the formula bar, so typing
                        // straight into a cell offers it too.
                        let field = rect.shrink(2.0);
                        if editor::edit_keys(
                            ui,
                            Id::unique(editor::CELL_ID),
                            &mut editor.draft,
                            view.locale,
                        ) {
                            editor.dirty = true;
                            editor.point_ref_span = None;
                        }
                        let completion = ui
                            .scope_builder(egui::UiBuilder::new().max_rect(field), |ui| {
                                egui::CompletionPopup::new(Id::unique(editor::CELL_ID))
                                    .word_boundary(|c| !crate::formula_complete::is_name_char(c))
                                    .align(egui::RectAlign::BOTTOM_START)
                                    .max_height(260.0)
                                    .show(
                                        ui,
                                        egui::TextEdit::singleline(&mut editor.draft)
                                            .desired_width(field.width())
                                            .min_size(field.size()),
                                        crate::formula_complete::suggestions,
                                    )
                            })
                            .inner;
                        let accepted_suggestion = completion.accepted.is_some();
                        let response = completion.text_edit.response.response.clone();
                        response.widget_info(|| {
                            egui::WidgetInfo::text_edit(
                                true,
                                "",
                                &editor.draft,
                                t!(cat, "Cell input"),
                            )
                        });
                        if let Some(note) = sheet.notes.get(&address) {
                            let description = t!(
                                cat,
                                "Note by {author}: {text}",
                                author = &note.author,
                                text = &note.text
                            )
                            .text;
                            ui.ctx().accesskit_node_builder(response.id, |node| {
                                node.set_description(description.clone());
                            });
                            response.clone().on_hover_text(description);
                        }
                        if editor.request_focus {
                            response.request_focus();
                            if let Some(byte_idx) = editor.caret
                                && let Some(mut state) =
                                    egui::TextEdit::load_state(ui.ctx(), response.id)
                            {
                                let char_idx = editor
                                    .draft
                                    .get(..byte_idx)
                                    .map_or(0, |s| s.chars().count());
                                state
                                    .cursor
                                    .set_char_range(Some(egui::text::CCursorRange::one(
                                        egui::text::CCursor::new(char_idx),
                                    )));
                                state.store(ui.ctx(), response.id);
                            }
                            editor.request_focus = false;
                        }
                        if response.changed() || accepted_suggestion {
                            editor.dirty = true;
                            editor.point_ref_span = None;
                        }
                        if response.has_focus()
                            && let Some(state) = egui::TextEdit::load_state(ui.ctx(), response.id)
                            && let Some(range) = state.cursor.char_range()
                        {
                            let cidx = usize::from(range.primary.index);
                            let bidx = editor
                                .draft
                                .char_indices()
                                .nth(cidx)
                                .map_or(editor.draft.len(), |(i, _)| i);
                            editor.caret = Some(bidx);
                        }
                        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            action = Some(Action::Commit);
                        }
                        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                            action = Some(Action::Cancel);
                        }
                        // Tab asks the assistant for a draft; it never commits. Gated on the
                        // leading `=` here too, so Tab on a plain value (no draft possible)
                        // does nothing rather than silently eating focus-navigation.
                        if editor.draft.trim_start().starts_with('=')
                            && ui.input(|i| i.key_pressed(egui::Key::Tab) && i.modifiers.is_none())
                        {
                            action = Some(Action::RequestDraft);
                        }
                    } else {
                        let response = ui.interact(
                            rect.intersect(clip),
                            Id::unique(("grid-cell", row, col)),
                            Sense::click_and_drag(),
                        );
                        let response = if let Some(target) = sheet.hyperlinks.get(&address) {
                            if response.clicked()
                                && ui.input(|i| i.modifiers.command)
                                && ["http://", "https://", "mailto:"]
                                    .iter()
                                    .any(|s| target.starts_with(s))
                            {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(target));
                            }
                            response.on_hover_text(
                                t!(cat, "Ctrl+click to open {target}", target = target).text,
                            )
                        } else if let Some(thread) = sheet.threads.get(&address) {
                            let summary = thread
                                .entries
                                .iter()
                                .map(|r| format!("{}: {}", r.author, r.text))
                                .collect::<Vec<_>>()
                                .join("\n");
                            response.on_hover_text(summary)
                        } else if let Some(note) = sheet.notes.get(&address) {
                            let description = t!(
                                cat,
                                "Note by {author}: {text}",
                                author = &note.author,
                                text = &note.text
                            )
                            .text;
                            response.on_hover_text(description)
                        } else {
                            response
                        };
                        if is_checkbox
                            && !matches!(
                                cell.content,
                                vietcell_model::cells::CellContent::Formula { .. }
                            )
                        {
                            response.widget_info(|| {
                                let checked = matches!(
                                    cell.cached_value(),
                                    vietcell_core::value::Value::Logical(true)
                                );
                                egui::WidgetInfo::selected(
                                    egui::accesskit::Role::CheckBox,
                                    true,
                                    checked,
                                    t!(cat, "Checkbox {address}", address = address).text,
                                )
                            });
                            if response.clicked() {
                                action = Some(Action::ToggleCheckbox(address));
                            }
                        } else {
                            response.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::accesskit::Role::Cell,
                                    true,
                                    address == active || selected,
                                    t!(cat, "Cell {address}", address = address).text,
                                )
                            });
                            let formula_point = editor.is_formula_pointing();
                            if response.double_clicked() && !formula_point {
                                action = Some(Action::Edit(address));
                            } else if response.drag_started_by(egui::PointerButton::Primary) {
                                state.drag = Some(DragState::Select {
                                    start: address,
                                    current: address,
                                    formula_point,
                                });
                                action = Some(if formula_point {
                                    Action::PointFormula(RangeAddr::new(address, address))
                                } else if ui.input(|i| i.modifiers.shift) {
                                    Action::Extend(address)
                                } else {
                                    Action::Select(address)
                                });
                            } else if response.clicked() {
                                action = Some(if formula_point {
                                    Action::PointFormula(RangeAddr::new(address, address))
                                } else if ui.input(|i| i.modifiers.shift) {
                                    Action::Extend(address)
                                } else {
                                    Action::Select(address)
                                });
                            }
                            // Right-click context menu, Excel's cell menu: it right-clicks the
                            // cell under the pointer regardless of the current selection, so a
                            // right-click first selects that cell, same as Excel.
                            if response.secondary_clicked() {
                                action = Some(Action::Select(address));
                            }
                            egui::Popup::context_menu(&response).show(|ui| {
                                if ui.button("Cắt").clicked() {
                                    action = Some(Action::RunSimple("edit.cut"));
                                    ui.close();
                                }
                                if ui.button(t!(cat, "Copy")).clicked() {
                                    action = Some(Action::RunSimple("edit.copy"));
                                    ui.close();
                                }
                                if ui.button("Dán").clicked() {
                                    action = Some(Action::RunSimple("edit.paste"));
                                    ui.close();
                                }
                                if ui.button(t!(cat, "Paste Special...")).clicked() {
                                    action = Some(Action::RunSimple("edit.pasteSpecial"));
                                    ui.close();
                                }
                                ui.separator();
                                if ui.button(t!(cat, "Delete contents")).clicked() {
                                    action = Some(Action::RunSimple("home.clear"));
                                    ui.close();
                                }
                                ui.separator();
                                if ui.button(t!(cat, "Insert rows")).clicked() {
                                    action = Some(Action::InsertRowAt(row));
                                    ui.close();
                                }
                                if ui.button(t!(cat, "Delete rows")).clicked() {
                                    action = Some(Action::DeleteRowAt(row));
                                    ui.close();
                                }
                                if ui.button(t!(cat, "Insert columns")).clicked() {
                                    action = Some(Action::InsertColumnAt(col));
                                    ui.close();
                                }
                                if ui.button(t!(cat, "Delete columns")).clicked() {
                                    action = Some(Action::DeleteColumnAt(col));
                                    ui.close();
                                }
                            });
                        }
                        if address == active && editor.surface != Some(Surface::Cell) {
                            let list_items: Vec<String> = sheet
                                .validations
                                .iter()
                                .find(|v| v.covers(address) && v.show_dropdown)
                                .map(|rule| match &rule.kind {
                                    vietcell_model::validation::ValidationKind::List { items } => {
                                        items.clone()
                                    }
                                    vietcell_model::validation::ValidationKind::Range {
                                        source,
                                    } => {
                                        let mut items = Vec::new();
                                        for r in source.top_row()..=source.bottom_row() {
                                            for c in source.left_column()..=source.right_column() {
                                                if let Ok(a) = CellAddr::new(r, c) {
                                                    let val = sheet.cells.get(a).cached_value();
                                                    if !matches!(
                                                        val,
                                                        vietcell_core::value::Value::Blank
                                                    ) {
                                                        items.push(vietcell_model::display::plain(
                                                            val,
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                        items
                                    }
                                    _ => Vec::new(),
                                })
                                .unwrap_or_default();
                            if !list_items.is_empty() {
                                let btn_rect = Rect::from_min_max(
                                    pos2((rect.right() - 18.0).max(rect.left()), rect.top()),
                                    rect.right_bottom(),
                                );
                                let btn_resp = ui.interact(
                                    btn_rect.intersect(clip),
                                    Id::unique(("cell-dropdown-btn", row, col)),
                                    Sense::click(),
                                );
                                ui.painter().with_clip_rect(clip).rect_filled(
                                    btn_rect.shrink(1.0),
                                    2.0,
                                    theme::MUTED,
                                );
                                let c = btn_rect.center();
                                ui.painter()
                                    .with_clip_rect(clip)
                                    .add(egui::Shape::convex_polygon(
                                        vec![
                                            c + vec2(-4.0, -2.0),
                                            c + vec2(4.0, -2.0),
                                            c + vec2(0.0, 3.0),
                                        ],
                                        theme::TEXT,
                                        Stroke::NONE,
                                    ));
                                if btn_resp.clicked()
                                    || ui.input(|i| {
                                        i.modifiers.alt && i.key_pressed(egui::Key::ArrowDown)
                                    })
                                {
                                    state.dropdown_open = if state.dropdown_open == Some(address) {
                                        None
                                    } else {
                                        Some(address)
                                    };
                                }
                                if state.dropdown_open == Some(address) {
                                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                        state.dropdown_open = None;
                                    } else {
                                        egui::Area::new(Id::unique("cell-validation-dropdown"))
                                            .fixed_pos(rect.left_bottom())
                                            .order(egui::Order::Foreground)
                                            .show(ui.ctx(), |ui| {
                                                egui::Frame::popup(ui.style()).show(ui, |ui| {
                                                    for item in list_items {
                                                        if ui.button(&item).clicked() {
                                                            action = Some(Action::SetCellValue {
                                                                cell: address,
                                                                text: item,
                                                            });
                                                            state.dropdown_open = None;
                                                        }
                                                    }
                                                });
                                            });
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for range in &view.selection.areas {
                let rect = Rect::from_min_max(
                    cell_rect(range.top_row(), range.left_column()).min,
                    cell_rect(range.bottom_row(), range.right_column()).max,
                );
                if rect.intersects(clip) {
                    ui.painter().with_clip_rect(clip).rect_stroke(
                        rect.shrink(0.5),
                        0.0,
                        Stroke::new(1.5, theme::APP_TINT),
                        StrokeKind::Inside,
                    );
                }
            }
            if editor.surface != Some(Surface::Cell) {
                let active_range = view
                    .selection
                    .areas
                    .last()
                    .copied()
                    .unwrap_or_else(|| RangeAddr::single(active));
                let sel_rect = Rect::from_min_max(
                    cell_rect(active_range.top_row(), active_range.left_column()).min,
                    cell_rect(active_range.bottom_row(), active_range.right_column()).max,
                );
                if clip.expand(5.0).contains(sel_rect.right_bottom()) {
                    let handle_visual =
                        Rect::from_center_size(sel_rect.right_bottom(), vec2(6.0, 6.0));
                    let handle_painter = ui.painter().with_clip_rect(clip.expand(4.0));
                    handle_painter.rect_filled(handle_visual.expand(1.0), 0.0, theme::CARD);
                    handle_painter.rect_filled(handle_visual, 0.0, theme::APP_TINT);
                    let handle_hit =
                        Rect::from_center_size(sel_rect.right_bottom(), vec2(10.0, 10.0));
                    let fill_resp = ui.interact(
                        handle_hit.intersect(clip.expand(5.0)),
                        Id::unique("grid-fill-handle"),
                        Sense::drag(),
                    );
                    if fill_resp.hovered() || fill_resp.dragged() {
                        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                    }
                    if fill_resp.drag_started_by(egui::PointerButton::Primary) {
                        state.drag = Some(DragState::Fill {
                            source: active_range,
                            target: active_range,
                            direction: "down",
                        });
                    }
                }
            }
            // Freeze divider lines when panes are frozen.
            let top = origin.y + viewport.top();
            let left = origin.x + viewport.left();
            if frozen_rows > 0 {
                let y = top + header_h + frozen_h;
                ui.painter().hline(
                    (left + header_w)..=(origin.x + viewport.right()),
                    y,
                    Stroke::new(2.0, theme::APP_TINT),
                );
            }
            if frozen_cols > 0 {
                let x = left + header_w + frozen_w;
                ui.painter().vline(
                    x,
                    (top + header_h)..=(origin.y + viewport.bottom()),
                    Stroke::new(2.0, theme::APP_TINT),
                );
            }
            // A Table's header row gets a filter arrow on every column, the same affordance
            // Excel and Google Sheets draw automatically on any table -- drawn as a small
            // vector triangle rather than a text glyph, since the interface font has no
            // guaranteed coverage for a Unicode arrow/triangle character.
            // The same arrows on an AutoFilter range of a plain sheet (Data > Filter), drawn
            // dark on a light button since its header row is not tinted.
            let filter_blocks: Vec<(RangeAddr, Option<RangeAddr>, bool)> = sheet
                .tables
                .iter()
                .filter(|t| t.header_row)
                .map(|t| (t.range, t.body_range(), true))
                .chain(sheet.autofilter.iter().map(|af| {
                    let body = (af.range.bottom_row() > af.range.top_row())
                        .then(|| {
                            CellAddr::new(af.range.top_row() + 1, af.range.left_column())
                                .ok()
                                .zip(
                                    CellAddr::new(af.range.bottom_row(), af.range.right_column())
                                        .ok(),
                                )
                                .map(|(a, b)| RangeAddr::new(a, b))
                        })
                        .flatten();
                    (af.range, body, false)
                }))
                .collect();
            for (block_range, block_body, tinted) in filter_blocks {
                let header_row_num = block_range.top_row();
                for col in block_range.left_column()..=block_range.right_column() {
                    let Ok(address) = CellAddr::new(header_row_num, col) else {
                        continue;
                    };
                    let rect = cell_rect(header_row_num, col);
                    if !rect.intersects(clip) {
                        continue;
                    }
                    let triangle = (7.0 * zoom).clamp(5.0, 10.0);
                    if rect.width() < triangle * 2.5 {
                        continue;
                    }
                    let triangle_rect = Rect::from_min_size(
                        pos2(
                            rect.right() - triangle - 4.0,
                            rect.center().y - triangle / 2.0,
                        ),
                        vec2(triangle, triangle),
                    );
                    let filter_resp = ui.interact(
                        triangle_rect.intersect(clip),
                        Id::unique(("grid-filter", address)),
                        Sense::click(),
                    );
                    let column_letter: String = address
                        .to_string()
                        .chars()
                        .take_while(|c| c.is_ascii_alphabetic())
                        .collect();
                    filter_resp.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::accesskit::Role::Button,
                            true,
                            t!(cat, "Filter column {column}", column = &column_letter).text,
                        )
                    });
                    let arrow_painter = ui.painter().with_clip_rect(rect.intersect(clip));
                    if !tinted {
                        let button = triangle_rect.expand(3.0);
                        arrow_painter.rect_filled(button, 2.0, theme::CARD);
                        arrow_painter.rect_stroke(
                            button,
                            2.0,
                            Stroke::new(1.0, theme::BORDER),
                            StrokeKind::Inside,
                        );
                    }
                    arrow_painter.add(egui::Shape::convex_polygon(
                        vec![
                            triangle_rect.left_top(),
                            triangle_rect.right_top(),
                            pos2(triangle_rect.center().x, triangle_rect.bottom()),
                        ],
                        if tinted { theme::ON_TINT } else { theme::TEXT },
                        Stroke::NONE,
                    ));
                    // Only an explicit action (button, `ui.close()`) or a click outside the menu
                    // closes it -- the default (close on any click) would dismiss the checkbox
                    // list the moment a checkbox is ticked, before the user can confirm.
                    egui::Popup::menu(&filter_resp)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .show(|ui| {
                            if ui.button(t!(cat, "Sort A -> Z")).clicked() {
                                action = Some(Action::SortColumn {
                                    range: block_range,
                                    column: col,
                                    ascending: true,
                                });
                                ui.close();
                            }
                            if ui.button(t!(cat, "Sort Z -> A")).clicked() {
                                action = Some(Action::SortColumn {
                                    range: block_range,
                                    column: col,
                                    ascending: false,
                                });
                                ui.close();
                            }
                            ui.separator();
                            if ui.button(t!(cat, "Clear this column's filter")).clicked() {
                                action = Some(Action::ClearColumnFilter(col));
                                ui.close();
                            }
                            ui.separator();

                            // Excel's checkbox value list: distinct values in this column's body,
                            // each individually includable/excludable, plus a "select all" toggle
                            // and a blank-rows entry. A value containing a comma can't round-trip
                            // through `data.filterBy`'s comma-joined `values` param, so it is left
                            // out of the list rather than silently corrupting the filter.
                            let Some(body) = block_body else {
                                return;
                            };
                            let mut distinct: Vec<String> = Vec::new();
                            let mut has_blank = false;
                            let mut seen = std::collections::HashSet::new();
                            for r in body.top_row()..=body.bottom_row() {
                                let Ok(a) = CellAddr::new(r, col) else {
                                    continue;
                                };
                                let text = vietcell_model::display::plain(
                                    view.sheet.cells.get(a).cached_value(),
                                );
                                let trimmed = text.trim();
                                if trimmed.is_empty() {
                                    has_blank = true;
                                } else if !trimmed.contains(',') && seen.insert(trimmed.to_owned())
                                {
                                    distinct.push(trimmed.to_owned());
                                    if distinct.len() >= 300 {
                                        break;
                                    }
                                }
                            }
                            distinct.sort();

                            let existing_values: Option<(&[String], bool)> = view
                                .sheet
                                .autofilter
                                .as_ref()
                                .filter(|af| {
                                    col >= af.range.left_column() && col <= af.range.right_column()
                                })
                                .and_then(|af| {
                                    let offset = col - af.range.left_column();
                                    af.filters.iter().find(|f| f.column_offset == offset)
                                })
                                .and_then(|cf| match &cf.criteria {
                                    vietcell_model::filter::FilterCriterion::Values {
                                        values,
                                        blanks,
                                    } => Some((values.as_slice(), *blanks)),
                                    _ => None,
                                });

                            let mem_id = Id::unique(("grid-filter-checked", address));
                            let mut checked: std::collections::HashSet<String> = ui
                                .ctx()
                                .data_mut(|d| {
                                    d.get_temp::<std::collections::HashSet<String>>(mem_id)
                                })
                                .unwrap_or_else(|| match existing_values {
                                    Some((values, blanks)) => {
                                        let mut set: std::collections::HashSet<String> =
                                            values.iter().cloned().collect();
                                        if blanks {
                                            set.insert(String::new());
                                        }
                                        set
                                    }
                                    None => {
                                        let mut set: std::collections::HashSet<String> =
                                            distinct.iter().cloned().collect();
                                        if has_blank {
                                            set.insert(String::new());
                                        }
                                        set
                                    }
                                });

                            let total_entries = distinct.len() + usize::from(has_blank);
                            let mut all_checked = checked.len() >= total_entries;
                            if ui
                                .checkbox(&mut all_checked, t!(cat, "(Select all)"))
                                .changed()
                            {
                                checked.clear();
                                if all_checked {
                                    checked.extend(distinct.iter().cloned());
                                    if has_blank {
                                        checked.insert(String::new());
                                    }
                                }
                            }
                            egui::ScrollArea::vertical()
                                .max_height(160.0 * zoom)
                                .show(ui, |ui| {
                                    if has_blank {
                                        let mut on = checked.contains("");
                                        if ui.checkbox(&mut on, "(Trống)").changed() {
                                            if on {
                                                checked.insert(String::new());
                                            } else {
                                                checked.remove("");
                                            }
                                        }
                                    }
                                    for v in &distinct {
                                        let mut on = checked.contains(v);
                                        if ui.checkbox(&mut on, v.as_str()).changed() {
                                            if on {
                                                checked.insert(v.clone());
                                            } else {
                                                checked.remove(v);
                                            }
                                        }
                                    }
                                });
                            ui.ctx()
                                .data_mut(|d| d.insert_temp(mem_id, checked.clone()));

                            ui.separator();
                            ui.horizontal(|ui| {
                                if ui.button("Đồng ý").clicked() {
                                    let blanks = checked.contains("");
                                    let values: Vec<String> =
                                        checked.into_iter().filter(|v| !v.is_empty()).collect();
                                    action = Some(Action::FilterByValues {
                                        column: col,
                                        values,
                                        blanks,
                                    });
                                    ui.ctx().data_mut(|d| {
                                        d.remove::<std::collections::HashSet<String>>(mem_id)
                                    });
                                    ui.close();
                                }
                                if ui.button("Huỷ").clicked() {
                                    ui.ctx().data_mut(|d| {
                                        d.remove::<std::collections::HashSet<String>>(mem_id)
                                    });
                                    ui.close();
                                }
                            });
                        });
                }
            }
            if sheet.show_headings {
                // Headers are pinned to the viewport; their text is clipped to the visible strip.
                let painter = ui.painter();
                painter.rect_filled(
                    Rect::from_min_max(
                        pos2(left, top),
                        pos2(origin.x + viewport.right(), top + header_h),
                    ),
                    0.0,
                    theme::MUTED,
                );
                painter.rect_filled(
                    Rect::from_min_max(
                        pos2(left, top),
                        pos2(left + header_w, origin.y + viewport.bottom()),
                    ),
                    0.0,
                    theme::MUTED,
                );
                // Frozen columns keep their letters in place; scrolled ones pass under them.
                let frozen_col_list: Vec<u32> = (1..=frozen_cols)
                    .filter(|&c| !sheet.lines.cols.get(c).hidden.is_hidden())
                    .collect();
                for col in frozen_col_list.into_iter().chain(
                    geometry
                        .columns
                        .visible(first_col - 1, last_col - 1)
                        .map(|i| i + 1),
                ) {
                    let rect = Rect::from_min_size(
                        pos2(cell_rect(1, col).left(), top),
                        vec2(
                            (geometry.columns.start(col) - geometry.columns.start(col - 1)) as f32
                                * zoom,
                            header_h,
                        ),
                    );
                    let selected = col == active.column()
                        || view
                            .selection
                            .areas
                            .iter()
                            .any(|r| col >= r.left_column() && col <= r.right_column());
                    let Ok(address) = CellAddr::new(1, col) else {
                        continue;
                    };
                    let label: String = address
                        .to_string()
                        .chars()
                        .take_while(|c| c.is_ascii_alphabetic())
                        .collect();
                    let header_painter = painter.with_clip_rect(Rect::from_min_max(
                        pos2(
                            left + header_w + if col > frozen_cols { frozen_w } else { 0.0 },
                            top,
                        ),
                        pos2(origin.x + viewport.right(), top + header_h),
                    ));
                    if selected {
                        header_painter.rect_filled(rect, 0.0, theme::SELECTION_FILL);
                        header_painter.line_segment(
                            [rect.left_bottom(), rect.right_bottom()],
                            Stroke::new(2.0, theme::APP_TINT),
                        );
                    }
                    header_painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        &label,
                        FontId::proportional(12.0),
                        if selected {
                            theme::APP_TINT
                        } else {
                            theme::MUTED_TEXT
                        },
                    );
                    let header_visible = Rect::from_min_max(
                        pos2(left + header_w, top),
                        pos2(origin.x + viewport.right(), top + header_h),
                    );
                    let header_resp = ui.interact(
                        rect.intersect(header_visible),
                        Id::unique(("grid-col-header", col)),
                        Sense::click(),
                    );
                    header_resp.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::accesskit::Role::ColumnHeader,
                            true,
                            selected,
                            t!(cat, "Column {label}", label = &label).text,
                        )
                    });
                    if header_resp.clicked() {
                        action = Some(if ui.input(|i| i.modifiers.shift) {
                            Action::ExtendColumn(col)
                        } else {
                            Action::SelectColumn(col)
                        });
                    }
                    // Excel's column-header menu: a right-click selects the column unless it
                    // is already part of the selection.
                    if header_resp.secondary_clicked() && !selected {
                        action = Some(Action::SelectColumn(col));
                    }
                    egui::Popup::context_menu(&header_resp).show(|ui| {
                        header_menu(ui, cat, &mut action, false, col);
                    });
                }
                // Frozen rows keep their numbers in place; scrolled ones pass under them.
                let frozen_row_list: Vec<u32> = (1..=frozen_rows)
                    .filter(|&r| !sheet.lines.rows.get(r).hidden.is_hidden())
                    .collect();
                for row in frozen_row_list.into_iter().chain(
                    geometry
                        .rows
                        .visible(first_row - 1, last_row - 1)
                        .map(|i| i + 1),
                ) {
                    let rect = cell_rect(row, 1);
                    let selected = row == active.row()
                        || view
                            .selection
                            .areas
                            .iter()
                            .any(|r| row >= r.top_row() && row <= r.bottom_row());
                    let header_painter = painter.with_clip_rect(Rect::from_min_max(
                        pos2(
                            left,
                            top + header_h + if row > frozen_rows { frozen_h } else { 0.0 },
                        ),
                        pos2(left + header_w, origin.y + viewport.bottom()),
                    ));
                    if selected {
                        let header = Rect::from_min_max(
                            pos2(left, rect.top()),
                            pos2(left + header_w, rect.bottom()),
                        );
                        header_painter.rect_filled(header, 0.0, theme::SELECTION_FILL);
                        header_painter.line_segment(
                            [header.right_top(), header.right_bottom()],
                            Stroke::new(2.0, theme::APP_TINT),
                        );
                    }
                    header_painter.text(
                        pos2(left + header_w / 2.0, rect.center().y),
                        Align2::CENTER_CENTER,
                        row.to_string(),
                        FontId::proportional(12.0),
                        if selected {
                            theme::APP_TINT
                        } else {
                            theme::MUTED_TEXT
                        },
                    );
                    let row_header_rect = Rect::from_min_max(
                        pos2(left, rect.top()),
                        pos2(left + header_w, rect.bottom()),
                    );
                    let row_header_visible = Rect::from_min_max(
                        pos2(left, top + header_h),
                        pos2(left + header_w, origin.y + viewport.bottom()),
                    );
                    let header_resp = ui.interact(
                        row_header_rect.intersect(row_header_visible),
                        Id::unique(("grid-row-header", row)),
                        Sense::click(),
                    );
                    header_resp.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::accesskit::Role::RowHeader,
                            true,
                            selected,
                            t!(cat, "Row {row}", row = row).text,
                        )
                    });
                    if header_resp.clicked() {
                        action = Some(if ui.input(|i| i.modifiers.shift) {
                            Action::ExtendRow(row)
                        } else {
                            Action::SelectRow(row)
                        });
                    }
                    if header_resp.secondary_clicked() && !selected {
                        action = Some(Action::SelectRow(row));
                    }
                    egui::Popup::context_menu(&header_resp).show(|ui| {
                        header_menu(ui, cat, &mut action, true, row);
                    });
                }
                let col_strip_left = left + header_w;
                let col_strip_right = origin.x + viewport.right();
                for &col in &col_list {
                    let edge_x = cell_rect(1, col).right();
                    if edge_x + 4.0 < col_strip_left || edge_x - 4.0 > col_strip_right {
                        continue;
                    }
                    let div_rect = Rect::from_min_max(
                        pos2((edge_x - 4.0).max(col_strip_left), top),
                        pos2((edge_x + 4.0).min(col_strip_right), top + header_h),
                    );
                    let div_resp = ui.interact(
                        div_rect,
                        Id::unique(("grid-col-resize", col)),
                        Sense::click_and_drag(),
                    );
                    if div_resp.double_clicked() {
                        action = Some(Action::Autofit {
                            rows: false,
                            range: column_resize_range(&view.selection.areas, col),
                        });
                    }
                    if div_resp.hovered() || div_resp.dragged() {
                        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                    }
                    if div_resp.drag_started_by(egui::PointerButton::Primary) {
                        let orig_width = geometry.col_width(col);
                        let start_x = ui
                            .input(|i| i.pointer.press_origin().map(|p| p.x))
                            .unwrap_or(edge_x);
                        state.drag = Some(DragState::ResizeCol {
                            col,
                            start_x,
                            orig_width,
                            preview_width: orig_width,
                        });
                    }
                }
                let row_strip_top = top + header_h;
                let row_strip_bottom = origin.y + viewport.bottom();
                for &row in &row_list {
                    let edge_y = cell_rect(row, 1).bottom();
                    if edge_y + 4.0 < row_strip_top || edge_y - 4.0 > row_strip_bottom {
                        continue;
                    }
                    let div_rect = Rect::from_min_max(
                        pos2(left, (edge_y - 4.0).max(row_strip_top)),
                        pos2(left + header_w, (edge_y + 4.0).min(row_strip_bottom)),
                    );
                    let div_resp = ui.interact(
                        div_rect,
                        Id::unique(("grid-row-resize", row)),
                        Sense::click_and_drag(),
                    );
                    if div_resp.double_clicked() {
                        action = Some(Action::Autofit {
                            rows: true,
                            range: row_resize_range(&view.selection.areas, row),
                        });
                    }
                    if div_resp.hovered() || div_resp.dragged() {
                        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
                    }
                    if div_resp.drag_started_by(egui::PointerButton::Primary) {
                        let orig_height = geometry.row_height(row);
                        let start_y = ui
                            .input(|i| i.pointer.press_origin().map(|p| p.y))
                            .unwrap_or(edge_y);
                        state.drag = Some(DragState::ResizeRow {
                            row,
                            start_y,
                            orig_height,
                            preview_height: orig_height,
                        });
                    }
                }
            }
            if let Some(drag) = state.drag {
                let cancelled = ui.input(|i| i.key_pressed(egui::Key::Escape));
                let primary_down = ui.input(|i| i.pointer.primary_down());
                let pointer_pos = ui.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()));
                if cancelled {
                    state.drag = None;
                } else if primary_down {
                    match drag {
                        DragState::ResizeCol {
                            col,
                            start_x,
                            orig_width,
                            mut preview_width,
                        } => {
                            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                            if let Some(pos) = pointer_pos {
                                let raw = orig_width + (pos.x - start_x) / zoom;
                                if raw.is_finite() {
                                    preview_width = raw.clamp(0.0, 1785.0);
                                }
                            }
                            state.drag = Some(DragState::ResizeCol {
                                col,
                                start_x,
                                orig_width,
                                preview_width,
                            });
                            let preview_x = (cell_rect(1, col).left() + preview_width * zoom)
                                .max(left + header_w);
                            ui.painter().vline(
                                preview_x,
                                top..=(origin.y + viewport.bottom()),
                                Stroke::new(2.0, theme::APP_TINT),
                            );
                        }
                        DragState::ResizeRow {
                            row,
                            start_y,
                            orig_height,
                            mut preview_height,
                        } => {
                            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
                            if let Some(pos) = pointer_pos {
                                let raw = orig_height + (pos.y - start_y) / zoom;
                                if raw.is_finite() {
                                    preview_height =
                                        raw.clamp(0.0, vietcell_model::lines::MAX_ROW_HEIGHT);
                                }
                            }
                            state.drag = Some(DragState::ResizeRow {
                                row,
                                start_y,
                                orig_height,
                                preview_height,
                            });
                            let preview_y = (cell_rect(row, 1).top() + preview_height * zoom)
                                .max(top + header_h);
                            ui.painter().hline(
                                left..=(origin.x + viewport.right()),
                                preview_y,
                                Stroke::new(2.0, theme::APP_TINT),
                            );
                        }
                        DragState::Fill {
                            source,
                            mut target,
                            mut direction,
                        } => {
                            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                            if let Some(pos) = pointer_pos {
                                let clamped = clip.clamp(pos);
                                let sheet_x =
                                    if frozen_cols > 0 && clamped.x < left + header_w + frozen_w {
                                        (clamped.x - (left + header_w)) / zoom
                                    } else {
                                        (clamped.x - (origin.x + header_w)) / zoom
                                    };
                                let sheet_y =
                                    if frozen_rows > 0 && clamped.y < top + header_h + frozen_h {
                                        (clamped.y - (top + header_h)) / zoom
                                    } else {
                                        (clamped.y - (origin.y + header_h)) / zoom
                                    };
                                if let Ok(pc) = CellAddr::new(
                                    geometry.row_at_y(sheet_y),
                                    geometry.col_at_x(sheet_x),
                                ) {
                                    (target, direction) = fill_target(source, pc);
                                }
                            }
                            state.drag = Some(DragState::Fill {
                                source,
                                target,
                                direction,
                            });
                            if target != source {
                                let preview_rect = Rect::from_min_max(
                                    cell_rect(target.top_row(), target.left_column()).min,
                                    cell_rect(target.bottom_row(), target.right_column()).max,
                                );
                                ui.painter()
                                    .with_clip_rect(clip)
                                    .extend(egui::Shape::dashed_line(
                                        &[
                                            preview_rect.left_top(),
                                            preview_rect.right_top(),
                                            preview_rect.right_bottom(),
                                            preview_rect.left_bottom(),
                                            preview_rect.left_top(),
                                        ],
                                        Stroke::new(1.5, theme::APP_TINT),
                                        4.0,
                                        3.0,
                                    ));
                            }
                        }
                        DragState::Select {
                            start,
                            mut current,
                            formula_point,
                        } => {
                            if let Some(pos) = pointer_pos {
                                let clamped = clip.clamp(pos);
                                let sheet_x =
                                    if frozen_cols > 0 && clamped.x < left + header_w + frozen_w {
                                        (clamped.x - (left + header_w)) / zoom
                                    } else {
                                        (clamped.x - (origin.x + header_w)) / zoom
                                    };
                                let sheet_y =
                                    if frozen_rows > 0 && clamped.y < top + header_h + frozen_h {
                                        (clamped.y - (top + header_h)) / zoom
                                    } else {
                                        (clamped.y - (origin.y + header_h)) / zoom
                                    };
                                if let Ok(hover_cell) = CellAddr::new(
                                    geometry.row_at_y(sheet_y),
                                    geometry.col_at_x(sheet_x),
                                ) && hover_cell != current
                                {
                                    current = hover_cell;
                                    action = Some(if formula_point {
                                        Action::PointFormula(RangeAddr::new(start, hover_cell))
                                    } else {
                                        Action::Extend(hover_cell)
                                    });
                                }
                            }
                            if formula_point {
                                let preview_range = RangeAddr::new(start, current);
                                let preview_rect = Rect::from_min_max(
                                    cell_rect(preview_range.top_row(), preview_range.left_column())
                                        .min,
                                    cell_rect(
                                        preview_range.bottom_row(),
                                        preview_range.right_column(),
                                    )
                                    .max,
                                );
                                ui.painter()
                                    .with_clip_rect(clip)
                                    .extend(egui::Shape::dashed_line(
                                        &[
                                            preview_rect.left_top(),
                                            preview_rect.right_top(),
                                            preview_rect.right_bottom(),
                                            preview_rect.left_bottom(),
                                            preview_rect.left_top(),
                                        ],
                                        Stroke::new(1.5, theme::PRIMARY),
                                        4.0,
                                        3.0,
                                    ));
                            }
                            state.drag = Some(DragState::Select {
                                start,
                                current,
                                formula_point,
                            });
                        }
                    }
                } else {
                    state.drag = None;
                    match drag {
                        DragState::Select { .. } => {}
                        DragState::ResizeCol {
                            col,
                            orig_width,
                            preview_width,
                            ..
                        } => {
                            if (preview_width - orig_width).abs() > 0.1 {
                                action = Some(Action::ResizeColumns {
                                    range: column_resize_range(&view.selection.areas, col),
                                    size: preview_width,
                                });
                            }
                        }
                        DragState::ResizeRow {
                            row,
                            orig_height,
                            preview_height,
                            ..
                        } => {
                            if (preview_height - orig_height).abs() > 0.1 {
                                action = Some(Action::ResizeRows {
                                    range: row_resize_range(&view.selection.areas, row),
                                    size: preview_height,
                                });
                            }
                        }
                        DragState::Fill {
                            source,
                            target,
                            direction,
                        } => {
                            if target != source {
                                action = Some(Action::Fill {
                                    range: target,
                                    direction,
                                });
                            }
                        }
                    }
                }
            }
            draw_sparklines(ui, &view, &cell_rect, clip, zoom);
            if let Some(chart_action) = draw_charts(ui, cat, &view, &cell_rect, clip, zoom) {
                action = Some(chart_action);
            }
            draw_trace_arrows(ui, &view, &cell_rect, clip, zoom);
            draw_page_breaks(ui, cat, &view, &cell_rect, clip, zoom);
            if let Some(object_action) = draw_visual_objects(ui, cat, &view, &cell_rect, clip, zoom)
            {
                action = Some(object_action);
            }
            if reveal {
                ui.scroll_to_rect(
                    cell_rect(active.row(), active.column())
                        .expand2(vec2(header_w + frozen_w, header_h + frozen_h)),
                    None,
                );
            }
        });
    action
}

fn fill_target(src: RangeAddr, pc: CellAddr) -> (RangeAddr, &'static str) {
    let below = i64::from(pc.row()) - i64::from(src.bottom_row());
    let above = i64::from(src.top_row()) - i64::from(pc.row());
    let right = i64::from(pc.column()) - i64::from(src.right_column());
    let left = i64::from(src.left_column()) - i64::from(pc.column());
    let vert = below.max(above);
    let horiz = right.max(left);
    if vert <= 0 && horiz <= 0 {
        return (src, "down");
    }
    if vert >= horiz {
        if below > 0
            && let Ok(end) = CellAddr::new(pc.row(), src.right_column())
            && let Ok(start) = CellAddr::new(src.top_row(), src.left_column())
        {
            return (RangeAddr::new(start, end), "down");
        }
        if let Ok(start) = CellAddr::new(pc.row(), src.left_column())
            && let Ok(end) = CellAddr::new(src.bottom_row(), src.right_column())
        {
            return (RangeAddr::new(start, end), "up");
        }
    } else {
        if right > 0
            && let Ok(start) = CellAddr::new(src.top_row(), src.left_column())
            && let Ok(end) = CellAddr::new(src.bottom_row(), pc.column())
        {
            return (RangeAddr::new(start, end), "right");
        }
        if let Ok(start) = CellAddr::new(src.top_row(), pc.column())
            && let Ok(end) = CellAddr::new(src.bottom_row(), src.right_column())
        {
            return (RangeAddr::new(start, end), "left");
        }
    }
    (src, "down")
}

fn column_resize_range(areas: &[RangeAddr], col: u32) -> String {
    let is_full_col = |r: &RangeAddr| r.top_row() == 1 && r.bottom_row() == MAX_ROW;
    if areas
        .iter()
        .any(|r| is_full_col(r) && col >= r.left_column() && col <= r.right_column())
    {
        let joined = areas
            .iter()
            .filter(|r| is_full_col(r))
            .map(|r| r.to_string())
            .collect::<Vec<_>>()
            .join(",");
        if !joined.is_empty() {
            return joined;
        }
    }
    CellAddr::new(1, col).map_or_else(|_| String::new(), |c| RangeAddr::single(c).to_string())
}

fn row_resize_range(areas: &[RangeAddr], row: u32) -> String {
    let is_full_row = |r: &RangeAddr| r.left_column() == 1 && r.right_column() == MAX_COLUMN;
    if areas
        .iter()
        .any(|r| is_full_row(r) && row >= r.top_row() && row <= r.bottom_row())
    {
        let joined = areas
            .iter()
            .filter(|r| is_full_row(r))
            .map(|r| r.to_string())
            .collect::<Vec<_>>()
            .join(",");
        if !joined.is_empty() {
            return joined;
        }
    }
    CellAddr::new(row, 1).map_or_else(|_| String::new(), |c| RangeAddr::single(c).to_string())
}

/// What the sheet's conditional formatting rules do to one cell, or `None` when no condition
/// rule matches. Formula rules need an evaluator the grid does not have and are left unmatched;
/// data bars, colour scales and icon sets are overlays and are not handled here.
fn conditional_effect(
    sheet: &Sheet,
    address: CellAddr,
    value: &Value,
    date_system: DateSystem,
    population: &mut std::collections::HashMap<usize, Vec<Value>>,
    formulas: Option<&vietcell_engine::cmd::auditing::FormulaRuleEvaluator>,
) -> Option<vietcell_model::cf::Effect> {
    use vietcell_model::cf::{RuleKind, kinds};
    let today = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| (d.as_secs() / 86_400) as f64 + 25_569.0);
    let collation = vietcell_core::ord::VietnameseCollation;
    let resolution = sheet.cf_rules.resolve(address, |index, rule| {
        let RuleKind::Condition(kind) = &rule.kind else {
            return false;
        };
        let Some(origin) = rule.ranges.first().copied() else {
            return false;
        };
        let values: &[Value] = if kind.needs_population() {
            population.entry(index).or_insert_with(|| {
                let mut values = Vec::new();
                'ranges: for range in &rule.ranges {
                    for (cell, content) in sheet.cells.iter() {
                        if range.contains(cell) {
                            values.push(content.cached_value().clone());
                            if values.len() >= 200_000 {
                                break 'ranges;
                            }
                        }
                    }
                }
                values
            })
        } else {
            &[]
        };
        let context = kinds::Context {
            value,
            cell: address,
            origin,
            population: values,
            today,
            date_system,
            collation: &collation,
        };
        match kinds::matches(kind, &context) {
            kinds::Outcome::Matched => true,
            kinds::Outcome::NeedsFormula {
                source,
                rows,
                columns,
            } => formulas.is_some_and(|f| f.holds(&source, rows, columns, address)),
            _ => false,
        }
    });
    (!resolution.applied.is_empty() && !resolution.effect.is_empty()).then_some(resolution.effect)
}

/// Colour scales, data bars and icon sets: drawn into the cell from where its number sits
/// among the numbers of the rule's range, as Excel draws them.
#[allow(clippy::too_many_arguments)]
fn draw_visual_rules(
    painter: &egui::Painter,
    sheet: &Sheet,
    address: CellAddr,
    value: &Value,
    rect: Rect,
    population: &mut std::collections::HashMap<usize, Vec<f64>>,
    theme_colours: &Theme,
) {
    use vietcell_model::cf::{RuleKind, visual::Bound};
    let Value::Number(v) = value else {
        return;
    };
    let v = *v;
    let colour = |c: &vietcell_core::style::Color| c.resolve(theme_colours).map(theme::tab_colour);
    for (index, rule) in sheet.cf_rules.iter() {
        if matches!(rule.kind, RuleKind::Condition(_))
            || !rule.ranges.iter().any(|r| r.contains(address))
        {
            continue;
        }
        let numbers = population.entry(index).or_insert_with(|| {
            let mut values: Vec<f64> = Vec::new();
            for range in &rule.ranges {
                for (cell, content) in sheet.cells.iter() {
                    if range.contains(cell)
                        && let Value::Number(n) = content.cached_value()
                        && n.is_finite()
                    {
                        values.push(*n);
                    }
                }
            }
            values.sort_by(f64::total_cmp);
            values
        });
        let (Some(&low), Some(&high)) = (numbers.first(), numbers.last()) else {
            continue;
        };
        let at = |bound: &Bound, fallback: f64| -> f64 {
            match bound {
                Bound::AutoMin => low,
                Bound::AutoMax => high,
                Bound::Number(n) => *n,
                Bound::Percent(p) => low + (high - low) * p / 100.0,
                Bound::Percentile(p) => {
                    let rank = (p / 100.0).clamp(0.0, 1.0) * (numbers.len() - 1) as f64;
                    let below = rank.floor() as usize;
                    let above = rank.ceil() as usize;
                    let frac = rank - below as f64;
                    let lo = numbers.get(below).copied().unwrap_or(fallback);
                    let hi = numbers.get(above).copied().unwrap_or(lo);
                    lo + (hi - lo) * frac
                }
                Bound::Formula(_) => fallback,
            }
        };
        match &rule.kind {
            RuleKind::ColorScale(scale) => {
                let points: Vec<(f64, egui::Color32)> = scale
                    .points
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| {
                        let fallback = if i == 0 { low } else { high };
                        Some((at(&p.bound, fallback), colour(&p.color)?))
                    })
                    .collect();
                let fill = match points.as_slice() {
                    [] => None,
                    [only] => Some(only.1),
                    [first, .., last] => {
                        let mut fill = first.1;
                        if v >= last.0 {
                            fill = last.1;
                        }
                        for pair in points.windows(2) {
                            let [(a, ca), (b, cb)] = *pair else {
                                continue;
                            };
                            if v >= a && v <= b {
                                let t = if b > a {
                                    ((v - a) / (b - a)) as f32
                                } else {
                                    0.0
                                };
                                fill = egui::Color32::from_rgb(
                                    (f32::from(ca.r())
                                        + (f32::from(cb.r()) - f32::from(ca.r())) * t)
                                        as u8,
                                    (f32::from(ca.g())
                                        + (f32::from(cb.g()) - f32::from(ca.g())) * t)
                                        as u8,
                                    (f32::from(ca.b())
                                        + (f32::from(cb.b()) - f32::from(ca.b())) * t)
                                        as u8,
                                );
                                break;
                            }
                        }
                        Some(fill)
                    }
                };
                if let Some(fill) = fill {
                    painter.rect_filled(rect, 0.0, fill);
                }
            }
            RuleKind::DataBar(bar) => {
                let min = at(&bar.min, low).min(0.0_f64.max(low));
                let max = at(&bar.max, high);
                let share = if max > min {
                    ((v - min) / (max - min)).clamp(0.0, 1.0) as f32
                } else {
                    1.0
                };
                let inner = rect.shrink2(vec2(2.0, 3.0));
                let width = inner.width() * share;
                let bar_rect = if bar.direction_ltr {
                    Rect::from_min_size(inner.min, vec2(width, inner.height()))
                } else {
                    Rect::from_min_max(pos2(inner.right() - width, inner.top()), inner.max)
                };
                let fill = colour(if v < 0.0 {
                    &bar.negative_color
                } else {
                    &bar.fill_color
                })
                .unwrap_or(theme::APP_TINT);
                painter.rect_filled(bar_rect, 1.0, fill.gamma_multiply(0.75));
            }
            RuleKind::IconSet(set) => {
                let count = usize::from(set.kind.count());
                // Thresholds split the range, one fewer than there are icons (a file may also
                // carry Excel's leading 0% entry); without them, equal shares.
                let skip = usize::from(set.thresholds.len() >= count);
                let mut level = 0;
                for (i, threshold) in set.thresholds.iter().skip(skip).enumerate() {
                    let limit = at(
                        &threshold.bound,
                        low + (high - low) * (i + 1) as f64 / count as f64,
                    );
                    let passes = if threshold.inclusive {
                        v >= limit
                    } else {
                        v > limit
                    };
                    if passes {
                        level = i + 1;
                    }
                }
                if set.thresholds.is_empty() && high > low {
                    level = (((v - low) / (high - low)) * count as f64).floor() as usize;
                }
                let level = level.min(count - 1);
                let level = if set.reverse {
                    count - 1 - level
                } else {
                    level
                };
                let good = level as f32 / (count - 1).max(1) as f32;
                let tint = if good >= 0.66 {
                    egui::Color32::from_rgb(0x63, 0xBE, 0x7B)
                } else if good >= 0.33 {
                    egui::Color32::from_rgb(0xFF, 0xC0, 0x00)
                } else {
                    egui::Color32::from_rgb(0xF8, 0x69, 0x6B)
                };
                let size = (rect.height() * 0.55).min(14.0);
                let centre = pos2(rect.left() + 3.0 + size / 2.0, rect.center().y);
                let arrows = matches!(
                    set.kind,
                    vietcell_model::cf::visual::IconSetKind::ThreeArrows
                        | vietcell_model::cf::visual::IconSetKind::FourArrows
                        | vietcell_model::cf::visual::IconSetKind::FiveArrows
                );
                if arrows {
                    let half = size / 2.0;
                    let points = if good >= 0.66 {
                        vec![
                            centre + vec2(0.0, -half),
                            centre + vec2(half, half),
                            centre + vec2(-half, half),
                        ]
                    } else if good >= 0.33 {
                        vec![
                            centre + vec2(half, 0.0),
                            centre + vec2(-half, -half),
                            centre + vec2(-half, half),
                        ]
                    } else {
                        vec![
                            centre + vec2(0.0, half),
                            centre + vec2(-half, -half),
                            centre + vec2(half, -half),
                        ]
                    };
                    painter.add(egui::Shape::convex_polygon(points, tint, Stroke::NONE));
                } else {
                    painter.circle_filled(centre, size / 2.0, tint);
                }
            }
            RuleKind::Condition(_) => {}
        }
    }
}

/// A cell's style with a conditional effect laid over it.
fn with_effect(
    base: &vietcell_core::style::Style,
    effect: &vietcell_model::cf::Effect,
) -> vietcell_core::style::Style {
    let mut style = base.clone();
    if let Some(fill) = effect.fill {
        style.fill.pattern = PatternType::Solid;
        style.fill.fg = fill;
    }
    if let Some(colour) = effect.font_colour {
        style.font.color = colour;
    }
    if let Some(bold) = effect.bold {
        style.font.bold = bold;
    }
    if let Some(italic) = effect.italic {
        style.font.italic = italic;
    }
    if let Some(underline) = effect.underline {
        style.font.underline = underline;
    }
    if let Some(strike) = effect.strike {
        style.font.strike = strike;
    }
    if let Some(borders) = &effect.borders {
        style.borders = *borders;
    }
    if let Some(num_fmt) = &effect.num_fmt {
        style.num_fmt = num_fmt.clone();
    }
    style
}

fn cell_numeric_value(sheet: &Sheet, addr: CellAddr) -> Option<f64> {
    match sheet.cells.get(addr).cached_value() {
        vietcell_core::value::Value::Number(n) if n.is_finite() => Some(*n),
        _ => None,
    }
}

fn draw_sparklines(
    ui: &egui::Ui,
    view: &View<'_>,
    cell_rect: &dyn Fn(u32, u32) -> Rect,
    clip: Rect,
    zoom: f32,
) {
    let painter = ui.painter().with_clip_rect(clip);
    for sg in &view.sparklines {
        let Ok(src) = sg.source.parse::<RangeAddr>() else {
            continue;
        };
        let Ok(dst) = sg.destination.parse::<RangeAddr>() else {
            continue;
        };
        let rows = dst.row_count().min(src.row_count());
        for i in 0..rows {
            let mut vals = Vec::new();
            let s_row = src.top_row() + i;
            for c in src.left_column()..=src.right_column() {
                if let Ok(addr) = CellAddr::new(s_row, c)
                    && let Some(v) = cell_numeric_value(view.sheet, addr)
                {
                    vals.push(v);
                }
            }
            if vals.is_empty() {
                continue;
            }
            let r = cell_rect(dst.top_row() + i, dst.left_column()).shrink(3.0 * zoom);
            if r.width() <= 2.0 || r.height() <= 2.0 {
                continue;
            }
            // A sparkline sits behind whatever the cell holds, as in Excel: over a value it is
            // drawn faintly so the figure stays readable.
            let occupied = CellAddr::new(dst.top_row() + i, dst.left_column())
                .is_ok_and(|a| !view.sheet.cells.get(a).is_blank_value());
            let tint = |c: egui::Color32| if occupied { c.gamma_multiply(0.3) } else { c };
            let min = vals.iter().copied().fold(f64::INFINITY, f64::min);
            let max = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let span = (max - min).max(1e-9);
            if sg.kind == "column" || sg.kind == "winloss" {
                let count = vals.len().max(1) as f32;
                let bw = (r.width() / count).max(2.0);
                for (idx, v) in vals.iter().enumerate() {
                    let norm = if sg.kind == "winloss" {
                        if *v >= 0.0 { 1.0 } else { 0.25 }
                    } else {
                        ((*v - min) / span).clamp(0.08, 1.0) as f32
                    };
                    let bh = r.height() * norm;
                    let bar = Rect::from_min_max(
                        pos2(r.left() + idx as f32 * bw + 0.5, r.bottom() - bh),
                        pos2(r.left() + (idx as f32 + 1.0) * bw - 0.5, r.bottom()),
                    );
                    let col = tint(if *v < 0.0 {
                        theme::ERROR
                    } else {
                        theme::APP_TINT
                    });
                    painter.rect_filled(bar, 1.0, col);
                }
            } else {
                let mut pts = Vec::with_capacity(vals.len());
                let denom = vals.len().saturating_sub(1).max(1) as f32;
                for (idx, v) in vals.iter().enumerate() {
                    let x = r.left() + (idx as f32 / denom) * r.width();
                    let norm = ((*v - min) / span) as f32;
                    let y = r.bottom() - norm * r.height();
                    pts.push(pos2(x, y));
                }
                if pts.len() >= 2 {
                    painter.add(egui::Shape::line(
                        pts,
                        Stroke::new(1.5 * zoom, tint(theme::APP_TINT)),
                    ));
                } else if let Some(p) = pts.first() {
                    painter.circle_filled(*p, 2.0 * zoom, tint(theme::APP_TINT));
                }
            }
        }
    }
}

/// One error bar: a vertical line from `top_y` to `bottom_y` through `center`, capped at each
/// end, the same shape Excel draws for a fixed-value error bar.
fn draw_error_whisker(
    painter: &egui::Painter,
    center: egui::Pos2,
    top_y: f32,
    bottom_y: f32,
    zoom: f32,
) {
    let stroke = Stroke::new(1.0, theme::TEXT);
    painter.line_segment([pos2(center.x, top_y), pos2(center.x, bottom_y)], stroke);
    let cap = 3.0 * zoom;
    painter.line_segment(
        [pos2(center.x - cap, top_y), pos2(center.x + cap, top_y)],
        stroke,
    );
    painter.line_segment(
        [
            pos2(center.x - cap, bottom_y),
            pos2(center.x + cap, bottom_y),
        ],
        stroke,
    );
}

/// The menu a right-click on a row number (`rows`) or column letter opens, as in Excel.
fn header_menu(
    ui: &mut egui::Ui,
    cat: &Catalogue,
    action: &mut Option<Action>,
    rows: bool,
    index: u32,
) {
    let mut pick = |ui: &mut egui::Ui, label: &str, chosen: Action| {
        if ui.button(label).clicked() {
            *action = Some(chosen);
            ui.close();
        }
    };
    pick(ui, "Cắt", Action::RunSimple("edit.cut"));
    pick(ui, t!(cat, "Copy"), Action::RunSimple("edit.copy"));
    pick(ui, "Dán", Action::RunSimple("edit.paste"));
    ui.separator();
    if rows {
        pick(ui, t!(cat, "Insert rows"), Action::InsertRowAt(index));
        pick(ui, t!(cat, "Delete rows"), Action::DeleteRowAt(index));
    } else {
        pick(ui, t!(cat, "Insert columns"), Action::InsertColumnAt(index));
        pick(ui, t!(cat, "Delete columns"), Action::DeleteColumnAt(index));
    }
    pick(
        ui,
        t!(cat, "Delete contents"),
        Action::RunSimple("home.clear"),
    );
    ui.separator();
    if rows {
        pick(
            ui,
            t!(cat, "Row height..."),
            Action::RunSimple("row.format"),
        );
    } else {
        pick(
            ui,
            t!(cat, "Column width..."),
            Action::RunSimple("column.format"),
        );
    }
    pick(ui, "Ẩn", Action::SetVisibility { rows, hidden: true });
    pick(
        ui,
        t!(cat, "Unhide"),
        Action::SetVisibility {
            rows,
            hidden: false,
        },
    );
}

/// Page Break Preview: each printed page outlined in blue with its number across it, as Excel
/// shows it; Page Layout: the page edges as dashed lines.
fn draw_page_breaks(
    ui: &egui::Ui,
    cat: &Catalogue,
    view: &View<'_>,
    cell_rect: &dyn Fn(u32, u32) -> Rect,
    clip: Rect,
    zoom: f32,
) {
    if view.pages.is_empty() {
        return;
    }
    let painter = ui.painter().with_clip_rect(clip);
    let blue = egui::Color32::from_rgb(0x1F, 0x4E, 0xD8);
    for (range, number) in &view.pages {
        let page = cell_rect(range.top_row(), range.left_column())
            .union(cell_rect(range.bottom_row(), range.right_column()));
        if !page.intersects(clip) {
            continue;
        }
        if view.page_break_preview {
            painter.rect_stroke(page, 0.0, Stroke::new(2.5, blue), StrokeKind::Inside);
            let size = (page.height().min(page.width()) * 0.18).clamp(14.0, 72.0 * zoom.max(0.5));
            painter.text(
                page.center(),
                Align2::CENTER_CENTER,
                t!(cat, "Page {number}", number = number).text,
                FontId::proportional(size),
                egui::Color32::from_rgba_unmultiplied(0x80, 0x80, 0x80, 70),
            );
        } else {
            let stroke = Stroke::new(1.0, egui::Color32::from_rgb(0x60, 0x60, 0x60));
            for (a, b) in [
                (page.right_top(), page.right_bottom()),
                (page.left_bottom(), page.right_bottom()),
            ] {
                painter.extend(egui::Shape::dashed_line(&[a, b], stroke, 6.0, 4.0));
            }
        }
    }
}

/// The same-sheet cells and ranges a formula refers to, read from its text.
pub fn formula_refs(source: &str) -> Vec<RangeAddr> {
    let chars: Vec<char> = source.chars().collect();
    let mut refs = Vec::new();
    let mut i = 0;
    let mut in_text = false;
    while let Some(&c) = chars.get(i) {
        if c == '"' {
            in_text = !in_text;
            i += 1;
            continue;
        }
        if in_text || !(c.is_ascii_alphanumeric() || c == '$') {
            i += 1;
            continue;
        }
        let start = i;
        while chars.get(i).is_some_and(|&ch| {
            ch.is_ascii_alphanumeric() || matches!(ch, '$' | ':' | '!' | '.' | '_')
        }) {
            i += 1;
        }
        let word: String = chars.get(start..i).unwrap_or_default().iter().collect();
        let called = chars.get(i) == Some(&'(');
        let qualified = word.contains('!') || chars.get(start.wrapping_sub(1)) == Some(&'!');
        if called || qualified {
            continue;
        }
        let plain = word.replace('$', "");
        if let Ok(range) = plain.parse::<RangeAddr>() {
            refs.push(range);
        } else if let Ok(cell) = plain.parse::<CellAddr>() {
            refs.push(RangeAddr::new(cell, cell));
        }
    }
    refs
}

/// Blue auditing arrows, as Excel draws them: a box round a precedent range, a line from it
/// to the formula cell, and an arrowhead and dot at the ends.
fn draw_trace_arrows(
    ui: &egui::Ui,
    view: &View<'_>,
    cell_rect: &dyn Fn(u32, u32) -> Rect,
    clip: Rect,
    zoom: f32,
) {
    let painter = ui.painter().with_clip_rect(clip);
    let blue = egui::Color32::from_rgb(0x1F, 0x4E, 0xD8);
    let stroke = Stroke::new(1.5 * zoom.max(0.75), blue);
    for (from, to) in &view.arrows {
        let source = cell_rect(from.top_row(), from.left_column())
            .union(cell_rect(from.bottom_row(), from.right_column()));
        if !from.is_single_cell() {
            painter.rect_stroke(source, 0.0, stroke, StrokeKind::Inside);
        }
        let start = if from.is_single_cell() {
            source.center()
        } else {
            source.left_top() + vec2(6.0 * zoom, 6.0 * zoom)
        };
        let end = cell_rect(to.row(), to.column()).center();
        if (end - start).length() < 1.0 {
            continue;
        }
        painter.line_segment([start, end], stroke);
        painter.circle_filled(start, 2.5 * zoom.max(0.75), blue);
        let dir = (end - start).normalized();
        let side = vec2(-dir.y, dir.x);
        let size = 7.0 * zoom.max(0.75);
        painter.add(egui::Shape::convex_polygon(
            vec![
                end,
                end - dir * size + side * size * 0.5,
                end - dir * size - side * size * 0.5,
            ],
            blue,
            Stroke::NONE,
        ));
    }
}

fn draw_charts(
    ui: &egui::Ui,
    cat: &Catalogue,
    view: &View<'_>,
    cell_rect: &dyn Fn(u32, u32) -> Rect,
    clip: Rect,
    zoom: f32,
) -> Option<Action> {
    let mut action = None;
    let selected_id = Id::unique("grid-selected-chart");
    let selected: Option<String> = ui.ctx().data(|d| d.get_temp(selected_id));
    // A click anywhere else on the grid drops the chart selection.
    if ui.input(|i| i.pointer.primary_pressed())
        && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
        && clip.contains(pos)
    {
        let on_chart = view.charts.iter().any(|c| {
            c.anchor.parse::<CellAddr>().is_ok_and(|a| {
                Rect::from_min_size(
                    cell_rect(a.row(), a.column()).min,
                    vec2(300.0 * zoom, 185.0 * zoom),
                )
                .contains(pos)
            })
        });
        if !on_chart {
            ui.ctx().data_mut(|d| d.remove::<String>(selected_id));
        }
    }
    let painter = ui.painter().with_clip_rect(clip);
    let palette = [
        theme::APP_TINT,
        theme::PRIMARY,
        theme::WARNING,
        theme::ERROR,
        theme::CHART_TEAL,
        theme::CHART_VIOLET,
    ];
    for chart in &view.charts {
        let Ok(anchor) = chart.anchor.parse::<CellAddr>() else {
            continue;
        };
        let Ok(range) = chart.range.parse::<RangeAddr>() else {
            continue;
        };
        let tl = cell_rect(anchor.row(), anchor.column()).min;
        let rect = Rect::from_min_size(tl, vec2(300.0 * zoom, 185.0 * zoom));
        if !rect.intersects(clip) {
            continue;
        }
        // The chart is an object over the grid: click selects it, drag moves it to the cell
        // under its new top-left corner, right-click offers type changes and delete.
        let response = ui.interact(
            rect.intersect(clip),
            Id::unique(("grid-chart", chart.id.as_str())),
            Sense::click_and_drag(),
        );
        if response.clicked() || response.drag_started() || response.secondary_clicked() {
            ui.ctx()
                .data_mut(|d| d.insert_temp(selected_id, chart.id.clone()));
        }
        // The press origin is gone once the button is released, so the offset is kept from
        // the last frame of the drag.
        let offset_id = Id::unique(("grid-chart-offset", chart.id.as_str()));
        let offset = if response.dragged() {
            let offset = ui.input(
                |i| match (i.pointer.press_origin(), i.pointer.interact_pos()) {
                    (Some(a), Some(b)) => b - a,
                    _ => vec2(0.0, 0.0),
                },
            );
            ui.ctx().data_mut(|d| d.insert_temp(offset_id, offset));
            offset
        } else if response.drag_stopped() {
            ui.ctx()
                .data_mut(|d| d.remove_temp::<egui::Vec2>(offset_id))
                .unwrap_or(vec2(0.0, 0.0))
        } else {
            vec2(0.0, 0.0)
        };
        if response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            painter.rect_stroke(
                rect.translate(offset),
                6.0,
                Stroke::new(1.5, theme::APP_TINT),
                StrokeKind::Inside,
            );
        } else if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
        }
        if response.drag_stopped() && offset.length() > 4.0 {
            let target = rect.min + offset;
            let (mut row, mut col) = (anchor.row(), anchor.column());
            while row < vietcell_core::addr::MAX_ROW && cell_rect(row + 1, col).min.y <= target.y {
                row += 1;
            }
            while row > 1 && cell_rect(row, col).min.y > target.y {
                row -= 1;
            }
            while col < vietcell_core::addr::MAX_COLUMN && cell_rect(row, col + 1).min.x <= target.x
            {
                col += 1;
            }
            while col > 1 && cell_rect(row, col).min.x > target.x {
                col -= 1;
            }
            if let Ok(to) = CellAddr::new(row, col)
                && to != anchor
            {
                action = Some(Action::MoveChart {
                    id: chart.id.clone(),
                    anchor: to,
                });
            }
        }
        egui::Popup::context_menu(&response).show(|ui| {
            for (label, kind) in [
                (t!("Column chart"), "column"),
                (t!("Bar chart"), "bar"),
                (t!("Line chart"), "line"),
                (t!("Area chart"), "area"),
                (t!("Pie chart"), "pie"),
                (t!("Doughnut chart"), "doughnut"),
                (t!("Radar chart"), "radar"),
                (t!("Waterfall chart"), "waterfall"),
            ] {
                if ui.button(cat.translate(label)).clicked() {
                    action = Some(Action::ChartType {
                        id: chart.id.clone(),
                        kind,
                    });
                    ui.close();
                }
            }
            ui.separator();
            if ui.button(t!(cat, "Delete chart")).clicked() {
                action = Some(Action::DeleteChart(chart.id.clone()));
                ui.close();
            }
        });
        let is_selected = selected.as_deref() == Some(chart.id.as_str());
        painter.rect_filled(rect, 6.0, theme::CARD);
        painter.rect_stroke(
            rect,
            6.0,
            Stroke::new(1.0, theme::BORDER),
            StrokeKind::Inside,
        );
        if is_selected {
            painter.rect_stroke(
                rect,
                6.0,
                Stroke::new(2.0, theme::APP_TINT),
                StrokeKind::Inside,
            );
            for corner in [
                rect.left_top(),
                rect.right_top(),
                rect.left_bottom(),
                rect.right_bottom(),
            ] {
                painter.rect_filled(
                    Rect::from_center_size(corner, vec2(7.0, 7.0)),
                    1.0,
                    theme::APP_TINT,
                );
            }
        }
        let title = if chart.title.is_empty() {
            t!(cat, "Chart")
        } else {
            chart.title.as_str()
        };
        painter.text(
            pos2(rect.center().x, rect.top() + 12.0 * zoom),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional((12.0 * zoom).clamp(9.0, 20.0)),
            theme::TEXT,
        );
        // Every frame: a chart over a whole column or the whole sheet must read only the cells
        // that hold anything, or drawing it never finishes.
        let range = view.sheet.cells.within_used(range);
        let mut vals = Vec::new();
        for r in range.top_row()..=range.bottom_row() {
            for c in range.left_column()..=range.right_column() {
                if let Ok(addr) = CellAddr::new(r, c)
                    && let Some(v) = cell_numeric_value(view.sheet, addr)
                {
                    vals.push(v);
                }
            }
        }
        if vals.is_empty() {
            continue;
        }
        // Category names: the text on each row of the range, or in the column just left of it,
        // as Excel takes them. Only used when there is one value per row.
        let text_at = |r: u32, c: u32| -> Option<String> {
            let addr = CellAddr::new(r, c).ok()?;
            match view.sheet.cells.get(addr).cached_value() {
                Value::Text(s) if !s.trim().is_empty() => Some(s.clone()),
                _ => None,
            }
        };
        let categories: Vec<String> = (range.top_row()..=range.bottom_row())
            .filter(|&r| {
                (range.left_column()..=range.right_column()).any(|c| {
                    CellAddr::new(r, c)
                        .ok()
                        .and_then(|a| cell_numeric_value(view.sheet, a))
                        .is_some()
                })
            })
            .map(|r| {
                (range.left_column()..=range.right_column())
                    .find_map(|c| text_at(r, c))
                    .or_else(|| {
                        range
                            .left_column()
                            .checked_sub(1)
                            .filter(|c| *c >= 1)
                            .and_then(|c| text_at(r, c))
                    })
                    .unwrap_or_default()
            })
            .collect();
        let categories = (categories.len() == vals.len()
            && categories.iter().any(|c| !c.is_empty()))
        .then_some(categories);
        let short = |text: &str, room: f32| -> String {
            let max = ((room / (5.0 * zoom)).floor() as usize).max(1);
            if text.chars().count() <= max {
                text.to_owned()
            } else {
                let mut cut: String = text.chars().take(max.saturating_sub(1).max(1)).collect();
                cut.push('…');
                cut
            }
        };
        let label_font = FontId::proportional((7.5 * zoom).clamp(6.0, 10.0));
        let has_value_axis = !matches!(
            chart.chart_type.as_str(),
            "pie" | "doughnut" | "radar" | "waterfall" | "bar"
        );
        // The horizontal inset makes room for axis value labels; pie and doughnut charts draw no
        // such labels, so giving them the same inset would just leave an empty left gutter.
        let x_inset = if has_value_axis { 10.0 * zoom } else { 0.0 };
        let plot = rect
            .shrink2(vec2(18.0 * zoom, 26.0 * zoom))
            .translate(vec2(x_inset, 6.0 * zoom));
        let auto_min = vals.iter().copied().fold(0.0_f64, f64::min);
        let auto_max = vals.iter().copied().fold(0.0_f64, f64::max);
        let min_v = chart
            .axis_min
            .as_deref()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(auto_min);
        let max_v = chart
            .axis_max
            .as_deref()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(auto_max)
            .max(min_v + 1e-9);
        let span = (max_v - min_v).max(1e-9);
        let error_bar = chart
            .error_bar
            .as_deref()
            .and_then(|s| s.parse::<f64>().ok());
        let y_of = |v: f64| -> f32 {
            plot.bottom() - (((v - min_v) / span).clamp(0.0, 1.0) as f32) * plot.height()
        };
        if has_value_axis {
            // Three reference lines (min, mid, max) are enough to read the scale at this size
            // without crowding a chart that is, at most, 300x185 points.
            for frac in [0.0, 0.5, 1.0] {
                let y = plot.bottom() - frac as f32 * plot.height();
                painter.hline(
                    plot.left()..=plot.right(),
                    y,
                    Stroke::new(0.5, theme::GRID_LINE),
                );
                let label_v = min_v + frac * span;
                // Vietnamese short scales: tỷ (10^9), tr (triệu, 10^6), k (nghìn).
                let label = if label_v.abs() >= 1e9 {
                    format!("{} tỷ", ((label_v / 1e9) * 10.0).round() / 10.0).replace('.', ",")
                } else if label_v.abs() >= 1e6 {
                    format!("{} tr", ((label_v / 1e6) * 10.0).round() / 10.0).replace('.', ",")
                } else if label_v.abs() >= 1000.0 {
                    format!("{:.0}k", label_v / 1000.0)
                } else if label_v.fract().abs() < 1e-6 {
                    format!("{label_v:.0}")
                } else {
                    format!("{label_v:.1}")
                };
                painter.text(
                    pos2(plot.left() - 3.0 * zoom, y),
                    Align2::RIGHT_CENTER,
                    label,
                    FontId::proportional((8.0 * zoom).clamp(6.5, 11.0)),
                    theme::MUTED_TEXT,
                );
            }
        }
        // Several numeric columns make several series: grouped columns or one line each, a
        // colour per series and a legend from the header row, as Excel draws them.
        let series = chart_series(view.sheet, range);
        let multi = series.as_ref().filter(|s| {
            s.values.len() > 1
                && matches!(chart.chart_type.as_str(), "column" | "line" | "area" | "")
        });
        if let Some(series) = multi {
            let colour = |k: usize| {
                palette
                    .get(k % palette.len())
                    .copied()
                    .unwrap_or(theme::APP_TINT)
            };
            // Legend: a swatch and name per series, right-aligned under the title.
            let legend_font = FontId::proportional((7.5 * zoom).clamp(6.0, 10.0));
            let mut x = rect.right() - 8.0 * zoom;
            let y = rect.top() + 24.0 * zoom;
            for (k, name) in series.names.iter().enumerate().rev() {
                let shown = short(name, 70.0 * zoom);
                let galley = painter.layout_no_wrap(shown, legend_font.clone(), theme::MUTED_TEXT);
                x -= galley.size().x;
                painter.galley(
                    pos2(x, y - galley.size().y / 2.0),
                    galley,
                    theme::MUTED_TEXT,
                );
                x -= 9.0 * zoom;
                painter.rect_filled(
                    Rect::from_center_size(pos2(x + 3.0 * zoom, y), vec2(6.0, 6.0) * zoom),
                    1.0,
                    colour(k),
                );
                x -= 8.0 * zoom;
            }
            painter.line_segment(
                [plot.left_bottom(), plot.right_bottom()],
                Stroke::new(1.0, theme::BORDER),
            );
            let count = series.categories.len().max(1);
            let slot = plot.width() / count as f32;
            let line_like = chart.chart_type == "line" || chart.chart_type == "area";
            let x_at = |idx: usize| {
                if line_like {
                    plot.left() + idx as f32 / count.saturating_sub(1).max(1) as f32 * plot.width()
                } else {
                    plot.left() + slot * (idx as f32 + 0.5)
                }
            };
            let baseline_y = y_of(0.0_f64.clamp(min_v, max_v));
            let n = series.values.len() as f32;
            for (k, values) in series.values.iter().enumerate() {
                if line_like {
                    let pts: Vec<_> = values
                        .iter()
                        .enumerate()
                        .filter_map(|(idx, v)| v.map(|v| pos2(x_at(idx), y_of(v))))
                        .collect();
                    if pts.len() >= 2 {
                        painter.add(egui::Shape::line(
                            pts.clone(),
                            Stroke::new(2.0 * zoom, colour(k)),
                        ));
                    }
                    for p in pts {
                        painter.circle_filled(p, 2.5 * zoom, colour(k));
                    }
                } else {
                    let group = (slot - 6.0 * zoom).max(2.0);
                    let width = group / n;
                    for (idx, v) in values.iter().enumerate() {
                        let Some(v) = v else { continue };
                        let left = x_at(idx) - group / 2.0 + width * k as f32;
                        let value_y = y_of(*v);
                        painter.rect_filled(
                            Rect::from_min_max(
                                pos2(left, value_y.min(baseline_y)),
                                pos2(left + (width - 1.0).max(1.0), value_y.max(baseline_y)),
                            ),
                            1.0,
                            colour(k),
                        );
                    }
                }
            }
            let step = ((22.0 * zoom / slot).ceil() as usize).max(1);
            for (idx, name) in series.categories.iter().enumerate() {
                if idx % step == 0 && !name.is_empty() {
                    painter.text(
                        pos2(x_at(idx), plot.bottom() + 2.0 * zoom),
                        Align2::CENTER_TOP,
                        short(name, slot * step as f32),
                        label_font.clone(),
                        theme::MUTED_TEXT,
                    );
                }
            }
        } else if chart.chart_type == "pie" || chart.chart_type == "doughnut" {
            let total: f64 = vals.iter().map(|v| v.abs()).sum::<f64>().max(1e-9);
            let center = plot.center();
            let radius = (plot.width().min(plot.height()) * 0.45).max(8.0);
            let mut angle = -std::f32::consts::FRAC_PI_2;
            for (idx, v) in vals.iter().enumerate() {
                let sweep = ((*v).abs() / total) as f32 * std::f32::consts::TAU;
                let steps = ((sweep * 20.0).ceil() as usize).max(2);
                let mut poly = vec![center];
                for s in 0..=steps {
                    let a = angle + sweep * (s as f32 / steps as f32);
                    poly.push(pos2(
                        center.x + a.cos() * radius,
                        center.y + a.sin() * radius,
                    ));
                }
                let col = palette
                    .get(idx % palette.len())
                    .copied()
                    .unwrap_or(theme::APP_TINT);
                painter.add(egui::Shape::convex_polygon(
                    poly,
                    col,
                    Stroke::new(1.0, theme::CARD),
                ));
                angle += sweep;
            }
            if chart.chart_type == "doughnut" {
                painter.circle_filled(center, radius * 0.48, theme::CARD);
            }
            // Legend: a swatch and name per slice down the right-hand side.
            if let Some(names) = &categories {
                let room = (plot.right() - (center.x + radius + 8.0 * zoom)).max(0.0);
                if room > 24.0 * zoom {
                    let line = 11.0 * zoom;
                    let shown = ((plot.height() / line).floor() as usize).max(1);
                    for (idx, name) in names.iter().take(shown).enumerate() {
                        let y = plot.top() + idx as f32 * line + line / 2.0;
                        let x = center.x + radius + 8.0 * zoom;
                        let col = palette
                            .get(idx % palette.len())
                            .copied()
                            .unwrap_or(theme::APP_TINT);
                        painter.rect_filled(
                            Rect::from_center_size(
                                pos2(x + 3.0 * zoom, y),
                                vec2(6.0 * zoom, 6.0 * zoom),
                            ),
                            1.0,
                            col,
                        );
                        painter.text(
                            pos2(x + 9.0 * zoom, y),
                            Align2::LEFT_CENTER,
                            short(name, room - 10.0 * zoom),
                            label_font.clone(),
                            theme::TEXT,
                        );
                    }
                }
            }
        } else if chart.chart_type == "line"
            || chart.chart_type == "area"
            || chart.chart_type == "scatter"
        {
            painter.line_segment(
                [plot.left_bottom(), plot.right_bottom()],
                Stroke::new(1.0, theme::BORDER),
            );
            let denom = vals.len().saturating_sub(1).max(1) as f32;
            let mut pts = Vec::with_capacity(vals.len());
            for (idx, v) in vals.iter().enumerate() {
                let x = plot.left() + (idx as f32 / denom) * plot.width();
                pts.push(pos2(x, y_of(*v)));
            }
            if chart.chart_type != "scatter" && pts.len() >= 2 {
                painter.add(egui::Shape::line(
                    pts.clone(),
                    Stroke::new(2.0 * zoom, theme::APP_TINT),
                ));
            }
            if let Some(err) = error_bar {
                for (p, v) in pts.iter().zip(vals.iter()) {
                    draw_error_whisker(&painter, *p, y_of(*v + err), y_of(*v - err), zoom);
                }
            }
            if let Some(names) = &categories {
                let room = plot.width() / vals.len().max(1) as f32;
                let step = ((22.0 * zoom / room).ceil() as usize).max(1);
                for (idx, (p, name)) in pts.iter().zip(names).enumerate() {
                    if idx % step == 0 {
                        painter.text(
                            pos2(p.x, plot.bottom() + 2.0 * zoom),
                            Align2::CENTER_TOP,
                            short(name, (room * step as f32).max(20.0 * zoom)),
                            label_font.clone(),
                            theme::MUTED_TEXT,
                        );
                    }
                }
            }
            for p in pts {
                painter.circle_filled(p, 3.0 * zoom, theme::PRIMARY);
            }
        } else if chart.chart_type == "bar" {
            // Horizontal bars, one per category, from the left edge.
            painter.line_segment(
                [plot.left_top(), plot.left_bottom()],
                Stroke::new(1.0, theme::BORDER),
            );
            let count = vals.len().max(1) as f32;
            let slot = plot.height() / count;
            let x_of = |v: f64| plot.left() + (((v - min_v) / span) as f32) * plot.width();
            let base_x = x_of(0.0_f64.clamp(min_v, max_v));
            for (idx, v) in vals.iter().enumerate() {
                let bar = Rect::from_min_max(
                    pos2(
                        x_of(*v).min(base_x),
                        plot.top() + idx as f32 * slot + 2.0 * zoom,
                    ),
                    pos2(
                        x_of(*v).max(base_x),
                        plot.top() + (idx as f32 + 1.0) * slot - 2.0 * zoom,
                    ),
                );
                let col = palette
                    .get(idx % palette.len())
                    .copied()
                    .unwrap_or(theme::APP_TINT);
                painter.rect_filled(bar, 2.0, col);
                if let Some(name) = categories.as_ref().and_then(|names| names.get(idx)) {
                    painter.text(
                        pos2(bar.right() + 3.0 * zoom, bar.center().y),
                        Align2::LEFT_CENTER,
                        short(name, 60.0 * zoom),
                        label_font.clone(),
                        theme::MUTED_TEXT,
                    );
                }
            }
        } else if chart.chart_type == "radar" {
            let centre = plot.center();
            let radius = plot.width().min(plot.height()) / 2.0;
            let n = vals.len().max(3);
            let top = vals.iter().copied().fold(f64::MIN, f64::max).max(1e-9);
            let point = |i: usize, share: f32| {
                let t = -std::f32::consts::FRAC_PI_2 + i as f32 / n as f32 * std::f32::consts::TAU;
                centre + vec2(t.cos(), t.sin()) * radius * share
            };
            for ring in [0.5_f32, 1.0] {
                let pts: Vec<_> = (0..n).map(|i| point(i, ring)).collect();
                painter.add(egui::Shape::closed_line(
                    pts,
                    Stroke::new(0.8, theme::BORDER),
                ));
            }
            for i in 0..n {
                painter.line_segment([centre, point(i, 1.0)], Stroke::new(0.6, theme::BORDER));
            }
            let pts: Vec<_> = vals
                .iter()
                .enumerate()
                .map(|(i, v)| point(i, (v.max(0.0) / top) as f32))
                .collect();
            painter.add(egui::Shape::closed_line(
                pts.clone(),
                Stroke::new(2.0, theme::APP_TINT),
            ));
            for p in pts {
                painter.circle_filled(p, 2.5 * zoom, theme::APP_TINT);
            }
            if let Some(names) = categories.as_ref() {
                for (i, name) in names.iter().enumerate() {
                    painter.text(
                        point(i, 1.12),
                        Align2::CENTER_CENTER,
                        short(name, 50.0 * zoom),
                        label_font.clone(),
                        theme::MUTED_TEXT,
                    );
                }
            }
        } else if chart.chart_type == "waterfall" {
            // Each bar floats from the running total before it: rises green, falls red.
            let mut running = 0.0_f64;
            let mut steps = Vec::with_capacity(vals.len());
            for v in &vals {
                steps.push((running, running + v));
                running += v;
            }
            let low = steps.iter().map(|s| s.0.min(s.1)).fold(0.0_f64, f64::min);
            let high = steps
                .iter()
                .map(|s| s.0.max(s.1))
                .fold(0.0_f64, f64::max)
                .max(low + 1e-9);
            let wy = |v: f64| plot.bottom() - (((v - low) / (high - low)) as f32) * plot.height();
            painter.line_segment(
                [pos2(plot.left(), wy(0.0)), pos2(plot.right(), wy(0.0))],
                Stroke::new(1.0, theme::BORDER),
            );
            let slot = plot.width() / vals.len().max(1) as f32;
            for (idx, (from, to)) in steps.iter().enumerate() {
                let bar = Rect::from_min_max(
                    pos2(
                        plot.left() + idx as f32 * slot + 3.0 * zoom,
                        wy(*from).min(wy(*to)),
                    ),
                    pos2(
                        plot.left() + (idx as f32 + 1.0) * slot - 3.0 * zoom,
                        wy(*from).max(wy(*to)),
                    ),
                );
                let col = if to >= from {
                    theme::SUCCESS
                } else {
                    theme::ERROR
                };
                painter.rect_filled(bar, 1.0, col);
                if idx + 1 < steps.len() {
                    painter.line_segment(
                        [
                            pos2(bar.right(), wy(*to)),
                            pos2(bar.right() + 6.0 * zoom, wy(*to)),
                        ],
                        Stroke::new(0.8, theme::MUTED_TEXT),
                    );
                }
                if let Some(name) = categories.as_ref().and_then(|names| names.get(idx)) {
                    painter.text(
                        pos2(bar.center().x, plot.bottom() + 2.0 * zoom),
                        Align2::CENTER_TOP,
                        short(name, slot),
                        label_font.clone(),
                        theme::MUTED_TEXT,
                    );
                }
            }
        } else {
            painter.line_segment(
                [plot.left_bottom(), plot.right_bottom()],
                Stroke::new(1.0, theme::BORDER),
            );
            let count = vals.len().max(1) as f32;
            let slot = plot.width() / count;
            let baseline_y = y_of(0.0_f64.clamp(min_v, max_v));
            for (idx, v) in vals.iter().enumerate() {
                let value_y = y_of(*v);
                let bar = Rect::from_min_max(
                    pos2(
                        plot.left() + idx as f32 * slot + 3.0 * zoom,
                        value_y.min(baseline_y),
                    ),
                    pos2(
                        plot.left() + (idx as f32 + 1.0) * slot - 3.0 * zoom,
                        value_y.max(baseline_y),
                    ),
                );
                let col = palette
                    .get(idx % palette.len())
                    .copied()
                    .unwrap_or(theme::APP_TINT);
                painter.rect_filled(bar, 2.0, col);
                if let Some(name) = categories.as_ref().and_then(|names| names.get(idx)) {
                    let step = ((22.0 * zoom / slot).ceil() as usize).max(1);
                    if idx % step == 0 {
                        painter.text(
                            pos2(bar.center().x, plot.bottom() + 2.0 * zoom),
                            Align2::CENTER_TOP,
                            short(name, slot * step as f32),
                            label_font.clone(),
                            theme::MUTED_TEXT,
                        );
                    }
                }
                if let Some(err) = error_bar {
                    draw_error_whisker(
                        &painter,
                        pos2(bar.center().x, y_of(*v)),
                        y_of(*v + err),
                        y_of(*v - err),
                        zoom,
                    );
                }
            }
        }
    }
    action
}

/// A chart range read as Excel reads it: each numeric column is a series named by its header
/// cell, each row a category named by the text in its first text column.
struct ChartSeries {
    names: Vec<String>,
    categories: Vec<String>,
    values: Vec<Vec<Option<f64>>>,
}

fn chart_series(sheet: &Sheet, range: RangeAddr) -> Option<ChartSeries> {
    let number = |r: u32, c: u32| {
        CellAddr::new(r, c)
            .ok()
            .and_then(|a| cell_numeric_value(sheet, a))
    };
    let text = |r: u32, c: u32| -> Option<String> {
        let addr = CellAddr::new(r, c).ok()?;
        match sheet.cells.get(addr).cached_value() {
            Value::Text(s) if !s.trim().is_empty() => Some(s.clone()),
            _ => None,
        }
    };
    let (top, bottom) = (range.top_row(), range.bottom_row());
    let columns: Vec<u32> = (range.left_column()..=range.right_column()).collect();
    // A header row holds no numbers in the range.
    let header = columns.iter().all(|&c| number(top, c).is_none()) && bottom > top;
    let first = if header { top + 1 } else { top };
    let numeric: Vec<u32> = columns
        .iter()
        .copied()
        .filter(|&c| (first..=bottom).any(|r| number(r, c).is_some()))
        .collect();
    if numeric.is_empty() || columns.len() > 64 {
        return None;
    }
    let rows: Vec<u32> = (first..=bottom)
        .filter(|&r| numeric.iter().any(|&c| number(r, c).is_some()))
        .take(500)
        .collect();
    let label_column = columns
        .iter()
        .copied()
        .find(|c| !numeric.contains(c))
        .or_else(|| range.left_column().checked_sub(1).filter(|c| *c >= 1));
    let categories = rows
        .iter()
        .map(|&r| label_column.and_then(|c| text(r, c)).unwrap_or_default())
        .collect();
    let names = numeric
        .iter()
        .enumerate()
        .map(|(k, &c)| {
            header
                .then(|| text(top, c))
                .flatten()
                .unwrap_or_else(|| format!("Chuỗi {}", k + 1))
        })
        .collect();
    let values = numeric
        .iter()
        .map(|&c| rows.iter().map(|&r| number(r, c)).collect())
        .collect();
    Some(ChartSeries {
        names,
        categories,
        values,
    })
}

/// The egui id under which the selected drawing object (shape, picture, text box, chip…)
/// is kept, so the shell can route Delete and Escape to it instead of the cells.
const SELECTED_OBJECT: &str = "grid-selected-object";

/// The drawing object selected on the grid, if any.
pub fn selected_object(ctx: &egui::Context) -> Option<String> {
    ctx.data(|d| d.get_temp::<String>(Id::unique(SELECTED_OBJECT)))
}

/// Drop the drawing-object selection (after deleting it, or on Escape).
pub fn clear_selected_object(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<String>(Id::unique(SELECTED_OBJECT)));
}

/// Where a drawing object sits on screen: its anchor cell's top-left plus its stored size.
/// A smart chip is as wide as its label, like a chip in a document.
fn object_rect(
    ui: &egui::Ui,
    cat: &Catalogue,
    obj: &vietcell_engine::cmd::visual_objects::VisualObject,
    cell_rect: &dyn Fn(u32, u32) -> Rect,
    zoom: f32,
) -> Option<Rect> {
    let anchor = obj.anchor.parse::<CellAddr>().ok()?;
    let cell = cell_rect(anchor.row(), anchor.column());
    if obj.kind == "smartChip" {
        let label = chip_label(cat, obj);
        let galley = ui.painter().layout_no_wrap(
            label.to_owned(),
            FontId::proportional((12.0 * zoom).clamp(9.0, 18.0)),
            theme::TEXT,
        );
        let height = (cell.height() - 2.0).clamp(14.0 * zoom, 24.0 * zoom);
        let width = galley.size().x + 34.0 * zoom;
        return Some(Rect::from_min_size(
            pos2(cell.min.x + 2.0, cell.center().y - height / 2.0),
            vec2(width, height),
        ));
    }
    let w = (obj.width as f32 * zoom).max(12.0 * zoom);
    let h = (obj.height as f32 * zoom).max(12.0 * zoom);
    Some(Rect::from_min_size(cell.min, vec2(w, h)))
}

fn chip_label<'a>(
    cat: &'a Catalogue,
    obj: &'a vietcell_engine::cmd::visual_objects::VisualObject,
) -> &'a str {
    if obj.text.trim().is_empty() {
        chip_kind_key(&obj.subtype).map_or(obj.subtype.as_str(), |key| cat.translate(key))
    } else {
        obj.text.as_str()
    }
}

/// The name of a smart chip kind, as a catalogue key, or `None` for a kind not listed.
pub(crate) fn chip_kind_key(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "person" => t!("Person"),
        "file" => t!("File"),
        "date" => t!("Date"),
        "place" => t!("Place"),
        "stock" => t!("Stock"),
        "currency" => t!("Currency"),
        _ => return None,
    })
}

/// The cell whose top-left corner is nearest above-left of `point`, walking from `start`.
fn cell_at(cell_rect: &dyn Fn(u32, u32) -> Rect, start: CellAddr, point: egui::Pos2) -> CellAddr {
    let (mut row, mut col) = (start.row(), start.column());
    while row < vietcell_core::addr::MAX_ROW && cell_rect(row + 1, col).min.y <= point.y {
        row += 1;
    }
    while row > 1 && cell_rect(row, col).min.y > point.y {
        row -= 1;
    }
    while col < vietcell_core::addr::MAX_COLUMN && cell_rect(row, col + 1).min.x <= point.x {
        col += 1;
    }
    while col > 1 && cell_rect(row, col).min.x > point.x {
        col -= 1;
    }
    CellAddr::new(row, col).unwrap_or(start)
}

/// Drawing objects over the grid. Like charts they are objects, not cells: a click selects
/// one, dragging it moves it to the cell under its new top-left corner, the square handles
/// on a selected object resize it (pictures keep their proportions), and right-click offers
/// editing its text and deleting it. Every change goes through `object.update` /
/// `object.delete`, so it is undoable like any other edit.
fn draw_visual_objects(
    ui: &egui::Ui,
    cat: &Catalogue,
    view: &View<'_>,
    cell_rect: &dyn Fn(u32, u32) -> Rect,
    clip: Rect,
    zoom: f32,
) -> Option<Action> {
    let mut action = None;
    let selected_key = Id::unique(SELECTED_OBJECT);
    let selected: Option<String> = ui.ctx().data(|d| d.get_temp(selected_key));
    let placed: Vec<_> = view
        .objects
        .iter()
        .filter_map(|obj| object_rect(ui, cat, obj, cell_rect, zoom).map(|rect| (obj, rect)))
        .collect();
    // A press anywhere else on the grid drops the selection (handles stick out a little).
    if ui.input(|i| i.pointer.primary_pressed())
        && let Some(pos) = ui.input(|i| i.pointer.interact_pos())
        && clip.contains(pos)
        && !placed.iter().any(|(_, r)| r.expand(8.0).contains(pos))
    {
        ui.ctx().data_mut(|d| d.remove::<String>(selected_key));
    }
    let painter = ui.painter().with_clip_rect(clip);
    for (obj, rect) in placed {
        let rect: Rect = rect;
        if !rect.expand(8.0).intersects(clip) {
            continue;
        }
        let Ok(anchor) = obj.anchor.parse::<CellAddr>() else {
            continue;
        };
        let is_line = matches!(obj.subtype.as_str(), "line" | "arrow");
        let hit = if is_line {
            rect.expand2(vec2(0.0, 6.0))
        } else {
            rect
        };
        let body = ui.interact(
            hit.intersect(clip),
            Id::unique(("grid-object", obj.id.as_str())),
            Sense::click_and_drag(),
        );
        let is_selected = selected.as_deref() == Some(obj.id.as_str());
        if body.clicked() || body.drag_started() || body.secondary_clicked() {
            ui.ctx()
                .data_mut(|d| d.insert_temp(selected_key, obj.id.clone()));
        }
        let chip_target = (obj.kind == "smartChip")
            .then(|| chip_link(&obj.subtype, &obj.extra))
            .flatten();
        let hover = match obj.kind.as_str() {
            "smartChip" => match &chip_target {
                Some(_) => t!(
                    cat,
                    "{kind}: {label} (click to open {target})",
                    kind = chip_kind_name(cat, &obj.subtype),
                    label = chip_label(cat, obj),
                    target = &obj.extra,
                )
                .text,
                None => format!(
                    "{}: {}",
                    chip_kind_name(cat, &obj.subtype),
                    chip_label(cat, obj)
                ),
            },
            _ => t!(
                cat,
                "Drag to move; select, then drag the corner square to resize; right-click to edit or delete"
            )
            .to_owned(),
        };
        let body = body.on_hover_text(hover);
        // A plain click on a chip that points somewhere opens it, like a link.
        if body.clicked()
            && is_selected
            && let Some(url) = &chip_target
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        // Moving: the press origin is gone on release, so the offset of the last frame is kept.
        let offset_key = Id::unique(("grid-object-offset", obj.id.as_str()));
        let offset = if body.dragged() {
            let offset = ui.input(
                |i| match (i.pointer.press_origin(), i.pointer.interact_pos()) {
                    (Some(a), Some(b)) => b - a,
                    _ => vec2(0.0, 0.0),
                },
            );
            ui.ctx().data_mut(|d| d.insert_temp(offset_key, offset));
            offset
        } else if body.drag_stopped() {
            ui.ctx()
                .data_mut(|d| d.remove_temp::<egui::Vec2>(offset_key))
                .unwrap_or(vec2(0.0, 0.0))
        } else {
            vec2(0.0, 0.0)
        };
        if body.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if body.hovered() {
            ui.ctx()
                .set_cursor_icon(if chip_target.is_some() && is_selected {
                    egui::CursorIcon::PointingHand
                } else {
                    egui::CursorIcon::Move
                });
        }
        if body.drag_stopped() && offset.length() > 4.0 {
            let to = cell_at(cell_rect, anchor, rect.min + offset);
            if to != anchor {
                action = Some(Action::MoveObject {
                    id: obj.id.clone(),
                    anchor: to,
                });
            }
        }
        // Resizing from the four corners of a selected object (not chips: they fit their text).
        let mut shown = rect.translate(offset);
        if (is_selected || body.drag_started()) && obj.kind != "smartChip" {
            let corners = [
                (rect.left_top(), -1.0, -1.0, egui::CursorIcon::ResizeNwSe),
                (rect.right_top(), 1.0, -1.0, egui::CursorIcon::ResizeNeSw),
                (rect.left_bottom(), -1.0, 1.0, egui::CursorIcon::ResizeNeSw),
                (rect.right_bottom(), 1.0, 1.0, egui::CursorIcon::ResizeNwSe),
            ];
            for (index, (corner, sx, sy, cursor)) in corners.into_iter().enumerate() {
                let handle = ui.interact(
                    Rect::from_center_size(corner, vec2(12.0, 12.0)),
                    Id::unique(("grid-object-handle", obj.id.as_str(), index)),
                    Sense::drag(),
                );
                if handle.hovered() || handle.dragged() {
                    ui.ctx().set_cursor_icon(cursor);
                }
                let delta_key = Id::unique(("grid-object-resize", obj.id.as_str(), index));
                let delta = if handle.dragged() {
                    let delta =
                        ui.input(
                            |i| match (i.pointer.press_origin(), i.pointer.interact_pos()) {
                                (Some(a), Some(b)) => b - a,
                                _ => vec2(0.0, 0.0),
                            },
                        );
                    ui.ctx().data_mut(|d| d.insert_temp(delta_key, delta));
                    Some(delta)
                } else if handle.drag_stopped() {
                    ui.ctx()
                        .data_mut(|d| d.remove_temp::<egui::Vec2>(delta_key))
                } else {
                    None
                };
                let Some(delta) = delta else {
                    continue;
                };
                let resized = resize_rect(rect, delta, sx, sy, obj.kind == "image", 12.0 * zoom);
                shown = resized;
                if handle.drag_stopped() && delta.length() > 2.0 {
                    let to = if resized.min == rect.min {
                        anchor
                    } else {
                        cell_at(cell_rect, anchor, resized.min)
                    };
                    action = Some(Action::ResizeObject {
                        id: obj.id.clone(),
                        anchor: to,
                        width: f64::from((resized.width() / zoom).round()),
                        height: f64::from((resized.height() / zoom).round()),
                    });
                }
            }
        }
        egui::Popup::context_menu(&body).show(|ui| {
            if !matches!(obj.kind.as_str(), "image" | "icon")
                && ui.button(t!(cat, "Edit text…")).clicked()
            {
                action = Some(Action::EditObjectText(obj.id.clone()));
                ui.close();
            }
            if obj.kind == "smartChip"
                && let Some(url) = &chip_target
                && ui.button(t!(cat, "Open link")).clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                ui.close();
            }
            if obj.kind != "smartChip" && ui.button(t!(cat, "Original size")).clicked() {
                let (width, height) = default_object_size(obj);
                action = Some(Action::ResizeObject {
                    id: obj.id.clone(),
                    anchor,
                    width,
                    height,
                });
                ui.close();
            }
            ui.separator();
            if ui.button(t!(cat, "Delete object  (Delete)")).clicked() {
                action = Some(Action::DeleteObject(obj.id.clone()));
                ui.close();
            }
        });
        let moving = shown != rect;
        paint_object(ui, cat, &painter, obj, shown, zoom);
        if moving {
            // The original position stays faint while moving, so the move reads as one.
            painter.rect_stroke(
                rect,
                2.0,
                Stroke::new(1.0, theme::BORDER),
                StrokeKind::Inside,
            );
        }
        let is_selected = ui
            .ctx()
            .data(|d| d.get_temp::<String>(selected_key))
            .as_deref()
            == Some(obj.id.as_str());
        if is_selected || body.dragged() {
            painter.rect_stroke(
                shown.expand(1.0),
                2.0,
                Stroke::new(1.5, theme::PRIMARY),
                StrokeKind::Outside,
            );
            if obj.kind != "smartChip" {
                for corner in [
                    shown.left_top(),
                    shown.right_top(),
                    shown.left_bottom(),
                    shown.right_bottom(),
                ] {
                    let handle = Rect::from_center_size(corner, vec2(9.0, 9.0));
                    painter.rect_filled(handle, 1.5, theme::CARD);
                    painter.rect_stroke(
                        handle,
                        1.5,
                        Stroke::new(1.5, theme::PRIMARY),
                        StrokeKind::Inside,
                    );
                }
            }
        }
    }
    action
}

/// `rect` resized by dragging the corner on side (`sx`, `sy`) by `delta`. The opposite corner
/// stays put; a picture keeps its proportions.
fn resize_rect(
    rect: Rect,
    delta: egui::Vec2,
    sx: f32,
    sy: f32,
    keep_ratio: bool,
    min: f32,
) -> Rect {
    let mut width = (rect.width() + sx * delta.x).max(min);
    let mut height = (rect.height() + sy * delta.y).max(min);
    if keep_ratio && rect.width() > 0.0 && rect.height() > 0.0 {
        let scale = (width / rect.width()).max(height / rect.height());
        width = (rect.width() * scale).max(min);
        height = (rect.height() * scale).max(min);
    }
    let x = if sx < 0.0 {
        rect.max.x - width
    } else {
        rect.min.x
    };
    let y = if sy < 0.0 {
        rect.max.y - height
    } else {
        rect.min.y
    };
    Rect::from_min_size(pos2(x, y), vec2(width, height))
}

/// The size an object is inserted at, for "Kích thước ban đầu".
fn default_object_size(obj: &vietcell_engine::cmd::visual_objects::VisualObject) -> (f64, f64) {
    match obj.kind.as_str() {
        "image" => (200.0, 150.0),
        "textBox" | "textbox" => (180.0, 80.0),
        "wordArt" | "wordart" => (240.0, 80.0),
        "icon" => (48.0, 48.0),
        _ => (100.0, 50.0),
    }
}

fn chip_kind_name<'a>(cat: &'a Catalogue, kind: &str) -> &'a str {
    chip_kind_key(kind).map_or("Chip", |key| cat.translate(key))
}

/// Where clicking a chip goes: a web address as is, an e-mail address as `mailto:`, a place
/// as a map search. Anything else (a plain name, a date) is not a link.
fn chip_link(kind: &str, target: &str) -> Option<String> {
    let target = target.trim();
    if target.is_empty() {
        return None;
    }
    if target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
    {
        return Some(target.to_owned());
    }
    if target.contains('@') && !target.contains(' ') {
        return Some(format!("mailto:{target}"));
    }
    if kind == "place" {
        let query: String = target
            .chars()
            .map(|c| if c == ' ' { '+' } else { c })
            .collect();
        return Some(format!("https://www.google.com/maps/search/{query}"));
    }
    None
}

/// Paint one drawing object into `rect`.
fn paint_object(
    ui: &egui::Ui,
    cat: &Catalogue,
    painter: &egui::Painter,
    obj: &vietcell_engine::cmd::visual_objects::VisualObject,
    rect: Rect,
    zoom: f32,
) {
    match obj.kind.as_str() {
        "textBox" | "textbox" => {
            painter.rect_filled(rect, 4.0, theme::CARD);
            painter.rect_stroke(
                rect,
                4.0,
                Stroke::new(1.2, theme::APP_TINT),
                StrokeKind::Inside,
            );
            let label = if obj.text.is_empty() {
                t!(cat, "Text box")
            } else {
                obj.text.as_str()
            };
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional((12.0 * zoom).clamp(9.0, 20.0)),
                theme::TEXT,
            );
        }
        "wordArt" | "wordart" => {
            let label = if obj.text.is_empty() {
                "WordArt"
            } else {
                obj.text.as_str()
            };
            // WordArt is display text: it fills the height of its box.
            let font = FontId::new(
                (rect.height() * 0.5).clamp(12.0, 72.0),
                egui::FontFamily::Name("Semibold".into()),
            );
            painter.text(
                rect.center() + vec2(1.5, 1.5),
                Align2::CENTER_CENTER,
                label,
                font.clone(),
                theme::BORDER,
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                font,
                theme::PRIMARY,
            );
        }
        "smartChip" => {
            let (bg, fg) = match obj.subtype.as_str() {
                "person" => (theme::CHIP_INDIGO, theme::PRIMARY),
                "file" => (theme::CHIP_GREEN, theme::APP_TINT),
                "date" => (theme::CHIP_ORANGE, theme::WARNING),
                "stock" | "currency" => (theme::CHIP_TEAL, theme::SUCCESS),
                _ => (theme::SELECTION_FILL, theme::APP_TINT),
            };
            let radius = rect.height() / 2.0;
            painter.rect_filled(rect, radius, bg);
            painter.rect_stroke(rect, radius, Stroke::new(1.0, fg), StrokeKind::Inside);
            let glyph = Rect::from_center_size(
                pos2(rect.left() + 12.0 * zoom, rect.center().y),
                vec2(12.0 * zoom, 12.0 * zoom),
            );
            paint_chip_glyph(painter, glyph, &obj.subtype, fg);
            painter.text(
                pos2(rect.left() + 22.0 * zoom, rect.center().y),
                Align2::LEFT_CENTER,
                chip_label(cat, obj),
                FontId::proportional((12.0 * zoom).clamp(9.0, 18.0)),
                fg,
            );
        }
        "icon" => {
            let icon = crate::gridcraft::icons::LIBRARY
                .iter()
                .find(|(name, _)| {
                    name.eq_ignore_ascii_case(&obj.subtype)
                        || cat.translate(name).eq_ignore_ascii_case(&obj.subtype)
                })
                .map_or(crate::gridcraft::icons::Icon::Theme, |(_, ic)| *ic);
            crate::gridcraft::icons::paint(painter, rect.shrink(4.0 * zoom), icon, theme::APP_TINT);
        }
        "image" => {
            let loaded_tex = if !obj.text.is_empty() {
                let cache_id = egui::Id::unique(("vc_img", &obj.id, obj.revision));
                let cached = ui
                    .ctx()
                    .data_mut(|d| d.get_temp::<Option<egui::TextureHandle>>(cache_id));
                match cached {
                    Some(tex) => tex,
                    None => {
                        let tex = image::open(&obj.text).ok().map(|img| {
                            let rgba = img.to_rgba8();
                            let size = [rgba.width() as usize, rgba.height() as usize];
                            let color_img =
                                egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                            ui.ctx().load_texture(
                                format!("vc_img_{}_{}", obj.id, obj.revision),
                                color_img,
                                egui::TextureOptions::LINEAR,
                            )
                        });
                        ui.ctx().data_mut(|d| d.insert_temp(cache_id, tex.clone()));
                        tex
                    }
                }
            } else {
                None
            };
            if let Some(tex) = loaded_tex {
                painter.image(
                    tex.id(),
                    rect,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    theme::IMAGE_TINT,
                );
                painter.rect_stroke(
                    rect,
                    2.0,
                    Stroke::new(1.0, theme::BORDER),
                    StrokeKind::Inside,
                );
            } else {
                painter.rect_filled(rect, 4.0, theme::BACKGROUND);
                painter.rect_stroke(
                    rect,
                    4.0,
                    Stroke::new(1.0, theme::BORDER),
                    StrokeKind::Inside,
                );
                crate::gridcraft::icons::paint(
                    painter,
                    Rect::from_center_size(
                        rect.center() - vec2(0.0, 8.0 * zoom),
                        vec2(26.0 * zoom, 26.0 * zoom),
                    ),
                    crate::gridcraft::icons::Icon::Picture,
                    theme::APP_TINT,
                );
                let label = if obj.alt_text.is_empty() {
                    "Ảnh"
                } else {
                    obj.alt_text.as_str()
                };
                painter.text(
                    pos2(rect.center().x, rect.bottom() - 12.0 * zoom),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional((10.5 * zoom).clamp(8.0, 15.0)),
                    theme::MUTED_TEXT,
                );
            }
        }
        _ => {
            let fill = theme::SHAPE_FILL;
            let stroke = Stroke::new(1.5, theme::APP_TINT);
            match obj.subtype.as_str() {
                "pentagon" | "hexagon" => {
                    let n = if obj.subtype == "pentagon" { 5 } else { 6 };
                    let pts: Vec<_> = (0..n)
                        .map(|i| {
                            let t = -std::f32::consts::FRAC_PI_2
                                + i as f32 / n as f32 * std::f32::consts::TAU;
                            rect.center()
                                + vec2(rect.width() / 2.0 * t.cos(), rect.height() / 2.0 * t.sin())
                        })
                        .collect();
                    painter.add(egui::Shape::convex_polygon(pts, fill, stroke));
                }
                "ellipse" | "oval" | "circle" => {
                    painter.add(egui::Shape::ellipse_filled(
                        rect.center(),
                        rect.size() * 0.5,
                        fill,
                    ));
                    painter.add(egui::Shape::ellipse_stroke(
                        rect.center(),
                        rect.size() * 0.5,
                        stroke,
                    ));
                }
                "triangle" => {
                    let pts = vec![
                        pos2(rect.center().x, rect.top()),
                        rect.right_bottom(),
                        rect.left_bottom(),
                    ];
                    painter.add(egui::Shape::convex_polygon(pts, fill, stroke));
                }
                "diamond" => {
                    let pts = vec![
                        pos2(rect.center().x, rect.top()),
                        pos2(rect.right(), rect.center().y),
                        pos2(rect.center().x, rect.bottom()),
                        pos2(rect.left(), rect.center().y),
                    ];
                    painter.add(egui::Shape::convex_polygon(pts, fill, stroke));
                }
                "line" | "arrow" => {
                    let a = pos2(rect.left(), rect.center().y);
                    let b = pos2(rect.right(), rect.center().y);
                    painter.line_segment([a, b], Stroke::new(2.0, theme::APP_TINT));
                    if obj.subtype == "arrow" {
                        let (len, half) = (9.0 * zoom, 5.5 * zoom);
                        painter.add(egui::Shape::convex_polygon(
                            vec![b, pos2(b.x - len, b.y - half), pos2(b.x - len, b.y + half)],
                            theme::APP_TINT,
                            Stroke::NONE,
                        ));
                    }
                }
                "star" => {
                    // Five points: a star is not convex, so fill it as a fan of triangles
                    // from the centre and stroke its outline as one closed path.
                    let c = rect.center();
                    let outer = rect.size() * 0.5;
                    let pts: Vec<_> = (0..10)
                        .map(|i| {
                            let t = -std::f32::consts::FRAC_PI_2
                                + i as f32 * std::f32::consts::PI / 5.0;
                            let k = if i % 2 == 0 { 1.0 } else { 0.4 };
                            c + vec2(outer.x * k * t.cos(), outer.y * k * t.sin())
                        })
                        .collect();
                    let mut mesh = egui::Mesh::default();
                    mesh.colored_vertex(c, fill);
                    for p in &pts {
                        mesh.colored_vertex(*p, fill);
                    }
                    for i in 0..10u32 {
                        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 10);
                    }
                    painter.add(egui::Shape::mesh(mesh));
                    painter.add(egui::Shape::closed_line(pts, stroke));
                }
                "roundedRectangle" => {
                    painter.rect_filled(rect, 10.0, fill);
                    painter.rect_stroke(rect, 10.0, stroke, StrokeKind::Inside);
                }
                _ => {
                    painter.rect_filled(rect, 2.0, fill);
                    painter.rect_stroke(rect, 2.0, stroke, StrokeKind::Inside);
                }
            }
            if !obj.text.is_empty() && !matches!(obj.subtype.as_str(), "line" | "arrow") {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    &obj.text,
                    FontId::proportional((12.0 * zoom).clamp(9.0, 20.0)),
                    theme::TEXT,
                );
            }
        }
    }
}

/// A small drawing for a chip's kind, so a person, a place and a date read apart at a glance.
fn paint_chip_glyph(painter: &egui::Painter, rect: Rect, kind: &str, colour: egui::Color32) {
    let c = rect.center();
    let s = rect.width();
    match kind {
        "person" => {
            painter.circle_filled(c - vec2(0.0, s * 0.2), s * 0.22, colour);
            let shoulders =
                Rect::from_center_size(c + vec2(0.0, s * 0.33), vec2(s * 0.8, s * 0.42));
            painter.rect_filled(shoulders, egui::CornerRadius::same((s * 0.2) as u8), colour);
        }
        "place" => {
            let head = c - vec2(0.0, s * 0.12);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    head + vec2(-s * 0.27, s * 0.08),
                    head + vec2(s * 0.27, s * 0.08),
                    c + vec2(0.0, s * 0.5),
                ],
                colour,
                Stroke::NONE,
            ));
            painter.circle_filled(head, s * 0.3, colour);
            painter.circle_filled(head, s * 0.11, egui::Color32::WHITE);
        }
        "file" => crate::gridcraft::icons::paint(
            painter,
            rect,
            crate::gridcraft::icons::Icon::NewFile,
            colour,
        ),
        "date" => crate::gridcraft::icons::paint(
            painter,
            rect,
            crate::gridcraft::icons::Icon::Calendar,
            colour,
        ),
        "stock" => crate::gridcraft::icons::paint(
            painter,
            rect,
            crate::gridcraft::icons::Icon::ChartLine,
            colour,
        ),
        "currency" => crate::gridcraft::icons::paint(
            painter,
            rect,
            crate::gridcraft::icons::Icon::Currency,
            colour,
        ),
        _ => crate::gridcraft::icons::paint(
            painter,
            rect,
            crate::gridcraft::icons::Icon::Link,
            colour,
        ),
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_target_extends_in_all_four_directions() {
        let Ok(src) = "B3:C4".parse::<RangeAddr>() else {
            return;
        };
        assert_eq!(
            "C7".parse::<CellAddr>().ok().map(|c| fill_target(src, c)),
            "B3:C7".parse::<RangeAddr>().ok().map(|r| (r, "down"))
        );
        assert_eq!(
            "B1".parse::<CellAddr>().ok().map(|c| fill_target(src, c)),
            "B1:C4".parse::<RangeAddr>().ok().map(|r| (r, "up"))
        );
        assert_eq!(
            "F4".parse::<CellAddr>().ok().map(|c| fill_target(src, c)),
            "B3:F4".parse::<RangeAddr>().ok().map(|r| (r, "right"))
        );
        assert_eq!(
            "A3".parse::<CellAddr>().ok().map(|c| fill_target(src, c)),
            "A3:C4".parse::<RangeAddr>().ok().map(|r| (r, "left"))
        );
        assert_eq!(
            "B3".parse::<CellAddr>().ok().map(|c| fill_target(src, c)),
            Some((src, "down"))
        );
    }

    #[test]
    fn resize_range_uses_full_line_selection_when_hovered_line_is_selected() {
        let Ok(full_cols) = "B1:C1048576".parse::<RangeAddr>() else {
            return;
        };
        assert_eq!(column_resize_range(&[full_cols], 2), "B1:C1048576");
        assert_eq!(column_resize_range(&[full_cols], 5), "E1");
        let Ok(full_rows) = "A2:XFD4".parse::<RangeAddr>() else {
            return;
        };
        assert_eq!(row_resize_range(&[full_rows], 3), "A2:XFD4");
        assert_eq!(row_resize_range(&[full_rows], 6), "A6");
    }
}
