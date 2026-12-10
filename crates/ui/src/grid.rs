pub mod selection;
use crate::{
    editor::{self, Editor, Surface},
    theme,
};
use egui::{Align2, FontId, Id, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use vietcell_core::addr::{CellAddr, MAX_COLUMN, MAX_ROW};
use vietcell_core::{
    serial::DateSystem,
    style::{BorderStyle, HAlign, PatternType, StyleTable, Theme, Underline, VAlign},
};
use vietcell_engine::session::Selection;
use vietcell_i18n::{Catalogue, t};
use vietcell_model::sheet::Sheet;

#[derive(Default, Debug)]
pub struct GridState {
    pub cells_read: usize,
    pub visible_rows: u32,
    pub reveal: bool,
    pub anchor: Option<CellAddr>,
}
pub enum Action {
    Select(CellAddr),
    Extend(CellAddr),
    Edit(CellAddr),
    Commit,
    Cancel,
}

pub struct View<'a> {
    pub sheet: &'a Sheet,
    pub selection: &'a Selection,
    pub styles: &'a StyleTable,
    pub theme: &'a Theme,
    pub date_system: DateSystem,
    /// The active locale, or `None` when none could be loaded. Carried rather than reached
    /// for, so the grid shows what the session decided instead of deciding again.
    pub locale: Option<&'a vietcell_i18n::Locale>,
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
    let mut action = None;
    state.cells_read = 0;
    let width = theme::COLUMN_WIDTH;
    let height = theme::ROW_HEIGHT;
    let header_w = theme::HEADER_WIDTH;
    let header_h = theme::HEADER_HEIGHT;
    let reveal = std::mem::take(&mut state.reveal);
    egui::ScrollArea::both()
        .id_salt("workbook-grid")
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let (_, full) = ui.allocate_space(vec2(
                header_w + width * MAX_COLUMN as f32,
                header_h + height * MAX_ROW as f32,
            ));
            let origin = full.min;
            let first_row = (viewport.top() / height).floor().max(0.0) as u32 + 1;
            let last_row = ((viewport.bottom() / height).ceil() as u32 + 1).min(MAX_ROW);
            let first_col = (viewport.left() / width).floor().max(0.0) as u32 + 1;
            let last_col = ((viewport.right() / width).ceil() as u32 + 1).min(MAX_COLUMN);
            state.visible_rows = last_row.saturating_sub(first_row).max(1);
            let cell_rect = |row: u32, col: u32| {
                Rect::from_min_size(
                    origin
                        + vec2(
                            header_w + (col - 1) as f32 * width,
                            header_h + (row - 1) as f32 * height,
                        ),
                    vec2(width, height),
                )
            };
            let clip = Rect::from_min_max(
                origin + viewport.min.to_vec2() + vec2(header_w, header_h),
                origin + viewport.max.to_vec2(),
            );
            ui.painter().rect_filled(ui.clip_rect(), 0.0, theme::CARD);
            for row in first_row..=last_row {
                for col in first_col..=last_col {
                    let Ok(address) = CellAddr::new(row, col) else {
                        continue;
                    };
                    let rect = cell_rect(row, col);
                    if !rect.intersects(clip) {
                        continue;
                    }
                    state.cells_read += 1;
                    let cell = sheet.cells.get(address);
                    let style = view.styles.get(cell.style);
                    let painter = ui.painter().with_clip_rect(rect.intersect(clip));
                    if style.fill.pattern != PatternType::None
                        && let Some(rgb) = style.fill.fg.resolve(view.theme)
                    {
                        painter.rect_filled(rect, 0.0, theme::tab_colour(rgb));
                    }
                    let selected = view.selection.areas.iter().any(|r| r.contains(address));
                    if selected {
                        painter.rect_filled(rect, 0.0, theme::SELECTION_FILL);
                    }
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
                    let text = match &conventions {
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
                    let colour = style
                        .font
                        .color
                        .resolve(view.theme)
                        .map_or(theme::TEXT, theme::tab_colour);
                    let font = FontId::new(
                        style.font.size * 14.0 / 11.0,
                        if style.font.bold {
                            egui::FontFamily::Name("Semibold".into())
                        } else {
                            egui::FontFamily::Proportional
                        },
                    );
                    let mut job = egui::text::LayoutJob::single_section(
                        text.clone(),
                        egui::TextFormat {
                            font_id: font,
                            color: colour,
                            italics: style.font.italic,
                            underline: if style.font.underline != Underline::None {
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
                    if style.align.wrap {
                        job.wrap.max_width = (rect.width() - 14.0).max(1.0);
                    }
                    let galley = ui.fonts_mut(|f| f.layout_job(job));
                    let horizontal = match style.align.h {
                        HAlign::Center | HAlign::CenterAcross => 0.5,
                        HAlign::Right => 1.0,
                        HAlign::General if numeric => 1.0,
                        _ => 0.0,
                    };
                    let x =
                        rect.left() + 7.0 + (rect.width() - 14.0 - galley.size().x) * horizontal;
                    let y = match style.align.v {
                        VAlign::Top => rect.top() + 3.0,
                        VAlign::Bottom => rect.bottom() - 3.0 - galley.size().y,
                        _ => rect.center().y - galley.size().y / 2.0,
                    };
                    painter.galley(pos2(x, y), galley, colour);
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
                    if address == active && editor.surface == Some(Surface::Cell) {
                        let response = ui.put(
                            rect.shrink(2.0),
                            egui::TextEdit::singleline(&mut editor.draft)
                                .id(Id::unique(editor::CELL_ID)),
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::text_edit(
                                true,
                                "",
                                &editor.draft,
                                t!(cat, "Cell input"),
                            )
                        });
                        if editor.request_focus {
                            response.request_focus();
                            editor.request_focus = false;
                        }
                        editor.dirty |= response.changed();
                        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            action = Some(Action::Commit);
                        }
                        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                            action = Some(Action::Cancel);
                        }
                    } else {
                        let response = ui.interact(
                            rect.intersect(clip),
                            Id::unique(("grid-cell", row, col)),
                            Sense::click(),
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
                        } else {
                            response
                        };
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::accesskit::Role::Cell,
                                true,
                                address == active || selected,
                                t!(cat, "Cell {address}", address = address).text,
                            )
                        });
                        if response.double_clicked() {
                            action = Some(Action::Edit(address));
                        } else if response.clicked() {
                            action = Some(if ui.input(|i| i.modifiers.shift) {
                                Action::Extend(address)
                            } else {
                                Action::Select(address)
                            });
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
            // Headers are pinned to the viewport; their text is clipped to the visible strip.
            let top = origin.y + viewport.top();
            let left = origin.x + viewport.left();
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
            for col in first_col..=last_col {
                let rect = cell_rect(1, col).translate(vec2(0.0, top - origin.y - header_h));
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
                    pos2(left + header_w, top),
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
                    label,
                    FontId::proportional(12.0),
                    if selected {
                        theme::APP_TINT
                    } else {
                        theme::MUTED_TEXT
                    },
                );
            }
            for row in first_row..=last_row {
                let rect = cell_rect(row, 1);
                let selected = row == active.row()
                    || view
                        .selection
                        .areas
                        .iter()
                        .any(|r| row >= r.top_row() && row <= r.bottom_row());
                let header_painter = painter.with_clip_rect(Rect::from_min_max(
                    pos2(left, top + header_h),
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
            }
            if reveal {
                ui.scroll_to_rect(
                    cell_rect(active.row(), active.column()).expand2(vec2(header_w, header_h)),
                    None,
                );
            }
        });
    action
}
