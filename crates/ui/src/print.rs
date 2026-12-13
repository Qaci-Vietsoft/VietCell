//! Preview reads the engine's page geometry. Document mutations still use registered commands.
use crate::theme;
use egui::{Align2, FontId, Pos2, Rect, Sense, Stroke, StrokeKind};
use std::collections::BTreeMap;
use vietcell_core::{
    style::{HAlign, PatternType, VAlign},
    value::Value,
};
use vietcell_engine::{
    Session,
    printing::{LayoutPage, Pagination},
};
use vietcell_i18n::{Catalogue, Locale, t};
use vietcell_model::Workbook;
pub enum Action {
    Close,
    Export(String),
}
pub struct Preview {
    layout: Pagination,
    book: Workbook,
    sheet_name: String,
    zoom: f32,
    locale: Locale,
    fields: vietcell_engine::printing::Fields,
    timestamp: String,
}
impl Preview {
    pub fn new(session: &Session) -> Option<Self> {
        let document = session.active_document()?;
        let book = document.content().as_any().downcast_ref::<Workbook>()?;
        let sheet = book.sheet_named(&document.selection().sheet)?;
        let layout = vietcell_engine::printing::paginate(
            book,
            sheet,
            &session.locale()?.locale,
            document.date_system(),
        )
        .ok()?;
        Some(Self {
            layout,
            book: book.clone(),
            sheet_name: sheet.name().to_owned(),
            zoom: 0.65,
            locale: session.locale()?.locale.clone(),
            fields: vietcell_engine::printing::Fields {
                timestamp: None,
                file_name: document
                    .file()
                    .and_then(|f| f.path.as_deref())
                    .and_then(std::path::Path::file_name)
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                path: document
                    .file()
                    .and_then(|f| f.path.as_deref())
                    .and_then(std::path::Path::parent)
                    .map(|p| p.display().to_string())
                    .unwrap_or_default(),
            },
            timestamp: String::new(),
        })
    }
    pub fn show(&mut self, ctx: &egui::Context, cat: &Catalogue) -> Option<Action> {
        let mut action = None;
        let modal = egui::Modal::new(egui::Id::unique("print-preview")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 100.0).clamp(300.0, 700.0));
            ui.heading(t!(cat, "Print preview"));
            let requires_date = self
                .book
                .sheet_named(&self.sheet_name)
                .is_some_and(|s| vietcell_engine::printing::needs_timestamp(&s.print));
            let mut valid_date = true;
            if requires_date {
                let label = ui.label(t!(cat, "Print date/time"));
                ui.text_edit_singleline(&mut self.timestamp)
                    .labelled_by(label.id);
                ui.label(crate::files::timestamp_hint(cat, &self.locale));
                match vietcell_engine::printing::parse_timestamp(&self.timestamp, &self.locale) {
                    Ok(date) => {
                        self.fields.timestamp = date;
                        valid_date = date.is_some();
                    }
                    Err(key) => {
                        self.fields.timestamp = None;
                        valid_date = false;
                        ui.colored_label(theme::ERROR, cat.translate(key));
                    }
                }
            }
            ui.label(
                t!(
                    cat,
                    "{count} pages; effective scale {scale}%",
                    count = self.layout.pages.len(),
                    scale = format!("{:.2}", self.layout.effective_scale)
                )
                .text,
            );
            ui.add(egui::Slider::new(&mut self.zoom, 0.25..=1.0).text(t!(cat, "Preview zoom")));
            let row_height = self
                .layout
                .pages
                .first()
                .map_or(550.0, |p| p.height * self.zoom + 48.0);
            egui::ScrollArea::both()
                .id_salt("printed-pages")
                .max_height((ctx.content_rect().height() - 220.0).max(120.0))
                .show_rows(ui, row_height, self.layout.pages.len(), |ui, range| {
                    for index in range {
                        if let Some(page) = self.layout.pages.get(index) {
                            let caption = t!(
                                cat,
                                "Page {number}: {range}",
                                number = page.number,
                                range = page.range
                            )
                            .text;
                            ui.label(&caption);
                            self.draw_page(ui, page, &caption);
                            ui.add_space(12.0);
                        }
                    }
                });
            for key in &self.layout.warnings {
                ui.label(cat.translate(key));
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        valid_date,
                        egui::Button::new(t!(cat, "Export this preview as PDF")),
                    )
                    .clicked()
                {
                    action = Some(Action::Export(self.timestamp.clone()));
                }
                if ui.button(t!(cat, "Close preview")).clicked() {
                    action = Some(Action::Close);
                }
            });
        });
        if action.is_none() && modal.should_close() {
            action = Some(Action::Close);
        }
        action
    }
    fn draw_page(&self, ui: &mut egui::Ui, page: &LayoutPage, caption: &str) {
        let Some(sheet) = self.book.sheet_named(&self.sheet_name) else {
            return;
        };
        let (bounds, response) = ui.allocate_exact_size(
            egui::vec2(page.width * self.zoom, page.height * self.zoom),
            Sense::hover(),
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, caption));
        let painter = ui
            .painter()
            .with_clip_rect(bounds.intersect(ui.clip_rect()));
        painter.rect_filled(bounds, 0.0, theme::CARD);
        painter.rect_stroke(
            bounds,
            0.0,
            Stroke::new(1.0, theme::BORDER),
            StrokeKind::Inside,
        );
        let scale = page.scale * self.zoom;
        let point = |x: f32, y: f32| bounds.min + egui::vec2(x * self.zoom, y * self.zoom);
        if let Ok(headers) = vietcell_engine::printing::header_sections(
            page,
            self.layout.pages.len(),
            sheet,
            &self.locale,
            &self.fields,
        ) {
            for header in headers {
                painter.text(
                    point(header.x, header.y - header.ascent),
                    Align2::LEFT_TOP,
                    &header.text,
                    FontId::proportional(9.0 * self.zoom),
                    theme::TEXT,
                );
            }
        }
        if page.notes_only {
            self.draw_notes(&painter, page, bounds);
            return;
        }
        let (hw, hh) = if sheet.print.headings {
            (24.0, 15.0)
        } else {
            (0.0, 0.0)
        };
        let mut y = page.y + hh * page.scale;
        let mut rows = BTreeMap::new();
        for line in &page.rows {
            rows.insert(line.index, (y, line.size * page.scale));
            y += line.size * page.scale;
        }
        let mut x = page.x + hw * page.scale;
        let mut columns = BTreeMap::new();
        for line in &page.columns {
            columns.insert(line.index, (x, line.size * page.scale));
            x += line.size * page.scale;
        }
        if sheet.print.headings {
            for (row, (py, height)) in &rows {
                painter.text(
                    point(page.x + 2.0, *py + height * 0.7 - 6.0 * page.scale),
                    Align2::LEFT_TOP,
                    row.to_string(),
                    FontId::proportional(8.0 * scale),
                    theme::MUTED_TEXT,
                );
            }
            for (column, (px, _)) in &columns {
                if let Ok(label) = vietcell_core::addr::a1::column_letters(*column) {
                    painter.text(
                        point(*px + 2.0, page.y + 4.0 * page.scale),
                        Align2::LEFT_TOP,
                        label,
                        FontId::proportional(8.0 * scale),
                        theme::MUTED_TEXT,
                    );
                }
            }
        }
        if sheet.print.gridlines {
            for (py, _) in rows.values() {
                painter.line_segment(
                    [point(page.x, *py), point(x, *py)],
                    Stroke::new(0.5, theme::GRID_LINE),
                );
            }
            for (px, _) in columns.values() {
                painter.line_segment(
                    [point(*px, page.y), point(*px, y)],
                    Stroke::new(0.5, theme::GRID_LINE),
                );
            }
            painter.line_segment(
                [point(page.x, y), point(x, y)],
                Stroke::new(0.5, theme::GRID_LINE),
            );
            painter.line_segment(
                [point(x, page.y), point(x, y)],
                Stroke::new(0.5, theme::GRID_LINE),
            );
        }
        for (at, cell) in &self.layout.cells {
            let (Some(&(x, width)), Some(&(y, height))) =
                (columns.get(&at.column()), rows.get(&at.row()))
            else {
                continue;
            };
            let rect = Rect::from_min_max(point(x, y), point(x + width, y + height));
            let style = &cell.style;
            if style.fill.pattern == PatternType::Solid
                && let Some(rgb) = style.fill.fg.resolve(&self.book.theme)
            {
                painter.rect_filled(rect, 0.0, theme::tab_colour(rgb));
            }
            let font = FontId::new(
                style.font.size * scale,
                if style.font.bold {
                    egui::FontFamily::Name("Semibold".into())
                } else {
                    egui::FontFamily::Proportional
                },
            );
            let color = style
                .font
                .color
                .resolve(&self.book.theme)
                .map_or(theme::TEXT, theme::tab_colour);
            let right = style.align.h == HAlign::Right
                || (style.align.h == HAlign::General
                    && matches!(sheet.cells.get(*at).content.value(), Value::Number(_)));
            let block_height = cell.line_height * cell.lines.len() as f32 * page.scale;
            let top = match style.align.v {
                VAlign::Top => y + 2.0 * page.scale,
                VAlign::Center => y + (height - block_height).max(0.0) / 2.0,
                _ => y + (height - block_height - 2.0 * page.scale).max(0.0),
            };
            let cp = painter.with_clip_rect(rect.intersect(ui.clip_rect()));
            for (index, text) in cell.lines.iter().enumerate() {
                let (tx, align) = if right {
                    (x + width - 2.0 * page.scale, Align2::RIGHT_TOP)
                } else if style.align.h == HAlign::Center {
                    (x + width / 2.0, Align2::CENTER_TOP)
                } else {
                    (x + 2.0 * page.scale, Align2::LEFT_TOP)
                };
                cp.text(
                    point(tx, top + index as f32 * cell.line_height * page.scale),
                    align,
                    text,
                    font.clone(),
                    color,
                );
            }
            for (border, from, to) in [
                (
                    &style.borders.top,
                    Pos2::new(rect.left(), rect.top()),
                    rect.right_top(),
                ),
                (
                    &style.borders.bottom,
                    rect.left_bottom(),
                    rect.right_bottom(),
                ),
                (&style.borders.left, rect.left_top(), rect.left_bottom()),
                (&style.borders.right, rect.right_top(), rect.right_bottom()),
            ] {
                if !border.is_none() {
                    painter.line_segment(
                        [from, to],
                        Stroke::new(
                            (border.style.width() * 0.75 * scale).max(0.3),
                            border
                                .color
                                .resolve(&self.book.theme)
                                .map_or(theme::TEXT, theme::tab_colour),
                        ),
                    );
                }
            }
        }
        self.draw_notes(&painter, page, bounds);
    }
    fn draw_notes(&self, painter: &egui::Painter, page: &LayoutPage, bounds: Rect) {
        let point = |x: f32, y: f32| bounds.min + egui::vec2(x * self.zoom, y * self.zoom);
        for note in &page.notes {
            let rect = Rect::from_min_size(
                point(note.x, note.y),
                egui::vec2(note.width * self.zoom, note.height * self.zoom),
            );
            if note.frame {
                painter.rect_filled(rect, 0.0, theme::NOTE_BACKGROUND);
                painter.rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(0.5, theme::BORDER),
                    StrokeKind::Inside,
                );
            }
            let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
            let pad = if note.frame { 3.0 * page.scale } else { 0.0 };
            for (index, line) in note.lines.iter().enumerate() {
                clipped.text(
                    point(note.x + pad, note.y + pad + index as f32 * note.line_height),
                    Align2::LEFT_TOP,
                    line,
                    FontId::proportional(note.size * self.zoom),
                    theme::TEXT,
                );
            }
        }
    }
}
