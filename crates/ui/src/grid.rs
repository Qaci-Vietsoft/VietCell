pub mod selection;
use crate::{
    editor::{self, Editor, Surface},
    theme,
};
use egui::{Align2, FontId, Id, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use vietcell_core::addr::{CellAddr, MAX_COLUMN, MAX_ROW};
use vietcell_i18n::{Catalogue, t};
use vietcell_model::sheet::Sheet;

#[derive(Default, Debug)]
pub struct GridState {
    pub cells_read: usize,
    pub visible_rows: u32,
    pub reveal: bool,
}
pub enum Action {
    Select(CellAddr),
    Edit(CellAddr),
    Commit,
    Cancel,
}

pub fn draw(
    ui: &mut egui::Ui,
    sheet: &Sheet,
    active: CellAddr,
    editor: &mut Editor,
    state: &mut GridState,
    cat: &Catalogue,
) -> Option<Action> {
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
                    let painter = ui.painter().with_clip_rect(rect.intersect(clip));
                    painter.rect_stroke(
                        rect,
                        0.0,
                        Stroke::new(1.0, theme::BORDER),
                        StrokeKind::Inside,
                    );
                    let text = editor::value_text(cell.cached_value());
                    let numeric =
                        matches!(cell.cached_value(), vietcell_core::value::Value::Number(_));
                    painter.text(
                        if numeric {
                            rect.right_center() - vec2(7.0, 0.0)
                        } else {
                            rect.left_center() + vec2(7.0, 0.0)
                        },
                        if numeric {
                            Align2::RIGHT_CENTER
                        } else {
                            Align2::LEFT_CENTER
                        },
                        &text,
                        FontId::proportional(14.0),
                        theme::TEXT,
                    );
                    if address == active {
                        painter.rect_stroke(
                            rect.shrink(0.5),
                            0.0,
                            Stroke::new(2.0, theme::PRIMARY),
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
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::accesskit::Role::Cell,
                                true,
                                address == active,
                                t!(cat, "Cell {address}", address = address).text,
                            )
                        });
                        if response.double_clicked() {
                            action = Some(Action::Edit(address));
                        } else if response.clicked() {
                            action = Some(Action::Select(address));
                        }
                    }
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
                let Ok(address) = CellAddr::new(1, col) else {
                    continue;
                };
                let label: String = address
                    .to_string()
                    .chars()
                    .take_while(|c| c.is_ascii_alphabetic())
                    .collect();
                painter
                    .with_clip_rect(Rect::from_min_max(
                        pos2(left + header_w, top),
                        pos2(origin.x + viewport.right(), top + header_h),
                    ))
                    .text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        label,
                        FontId::proportional(12.0),
                        theme::MUTED_TEXT,
                    );
            }
            for row in first_row..=last_row {
                let rect = cell_rect(row, 1);
                painter
                    .with_clip_rect(Rect::from_min_max(
                        pos2(left, top + header_h),
                        pos2(left + header_w, origin.y + viewport.bottom()),
                    ))
                    .text(
                        pos2(left + header_w / 2.0, rect.center().y),
                        Align2::CENTER_CENTER,
                        row.to_string(),
                        FontId::proportional(12.0),
                        theme::MUTED_TEXT,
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
