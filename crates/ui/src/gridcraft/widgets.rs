// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ArtCraft Team and the GridCraft contributors
// Adapted from storytold/gridcraft at 0f2589bfef85b5a6abb4feef6ec3ce2831215e40.
// See third_party/gridcraft/LICENSE-MIT and ATTRIBUTION.md.
//! Ribbon widgets ported from GridCraft; callers supply already translated text.
use super::{
    icons::{self, Icon},
    theme::{self, Tokens},
};
use egui::{
    Align2, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2,
};
use vietcell_i18n::{Catalogue, t};
fn tr<'a>(_: &Ui, text: &'a str) -> &'a str {
    text
}
fn tip_text(_: &Ui, tip: &str) -> String {
    tip.to_owned()
}
const BIG_ARROW: f32 = 10.0;
/// Dense ribbon/quick-access action, retaining a translated name for assistive technology.
pub fn icon_button(ui: &mut Ui, icon: Icon, name: &str, selected: bool) -> Response {
    let t = Tokens::get(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(26.0, 24.0), Sense::click());
    if response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 4.0, t.pressed);
    } else if selected {
        ui.painter().rect_filled(rect, 4.0, t.accent_soft);
        ui.painter()
            .rect_stroke(rect, 4.0, Stroke::new(1.0, t.accent), StrokeKind::Inside);
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 4.0, t.hover);
    }
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), vec2(16.0, 16.0)),
        icon,
        if selected { t.accent } else { t.text },
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, name)
    });
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_selected(selected));
    response.on_hover_text(name)
}
/// Common symbols from the Insert gallery. The editable field accepts other Unicode symbols.
pub fn symbol_choices(ui: &mut Ui, selected: &mut String) {
    ui.horizontal_wrapped(|ui| {
        for ch in [
            "₫", "€", "£", "¥", "©", "®", "™", "±", "≠", "≤", "≥", "÷", "×", "∞", "µ", "α", "β",
            "π", "Σ", "Ω", "°", "•", "…", "→", "←", "↑", "↓", "½", "¼", "²", "³",
        ] {
            if !ui.fonts_mut(|fonts| fonts.has_glyphs(&egui::FontId::proportional(14.0), ch)) {
                continue;
            }
            if ui.selectable_label(selected == ch, ch).clicked() {
                *selected = ch.to_owned();
            }
        }
    });
}
pub fn big_button(ui: &mut Ui, icon: Icon, label: &str, tip: &str, dropdown: bool) -> Response {
    let t = Tokens::get(ui.ctx());
    let label = tr(ui, label);
    let (lines, w) = big_label(ui, label, dropdown);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 72.0), Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 5.0, t.pressed);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 5.0, t.hover);
    }
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(rect.center().x, rect.top() + 21.0), vec2(30.0, 30.0)),
        icon,
        t.text,
    );
    paint_big_label(ui, rect, &lines, dropdown);
    let name = label.replace('\n', " ");
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name));
    resp.on_hover_text(tip_text(ui, tip))
}

fn big_label(ui: &Ui, label: &str, dropdown: bool) -> (Vec<std::sync::Arc<egui::Galley>>, f32) {
    let t = Tokens::get(ui.ctx());
    let font = theme::ui_font(11.5);
    let lines: Vec<_> = label
        .split('\n')
        .map(|line| {
            ui.painter()
                .layout_no_wrap(line.to_string(), font.clone(), t.text)
        })
        .collect();
    let arrow_space = if dropdown { 4.0 + BIG_ARROW } else { 0.0 };
    let text_w = lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            line.size().x
                + if i + 1 == lines.len() {
                    arrow_space
                } else {
                    0.0
                }
        })
        .fold(0.0, f32::max);
    (lines, (text_w + 12.0).max(44.0))
}

fn paint_big_label(ui: &Ui, rect: Rect, lines: &[std::sync::Arc<egui::Galley>], dropdown: bool) {
    let t = Tokens::get(ui.ctx());
    let arrow_space = if dropdown { 4.0 + BIG_ARROW } else { 0.0 };
    for (i, line) in lines.iter().enumerate() {
        let has_arrow = dropdown && i + 1 == lines.len();
        let line_w = line.size().x + if has_arrow { arrow_space } else { 0.0 };
        let left = rect.center().x - line_w / 2.0;
        let y = rect.top() + 46.0 + i as f32 * 13.0;
        ui.painter()
            .galley(pos2(left, y - line.size().y / 2.0), line.clone(), t.text);
        if has_arrow {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(
                    pos2(left + line_w - BIG_ARROW / 2.0, y + 1.0),
                    vec2(BIG_ARROW, BIG_ARROW),
                ),
                Icon::Chevron,
                t.text_dim,
            );
        }
    }
}

/// The narrow arrow beside a large button that opens its menu, as a split button's lower half.
/// `label` names it for assistive technology and the tooltip.
pub fn split_arrow(ui: &mut Ui, label: &str) -> Response {
    let t = Tokens::get(ui.ctx());
    let label = tr(ui, label);
    let (rect, resp) = ui.allocate_exact_size(vec2(16.0, 72.0), Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 5.0, t.pressed);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 5.0, t.hover);
    }
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            pos2(rect.center().x, rect.top() + 46.0),
            vec2(BIG_ARROW, BIG_ARROW),
        ),
        Icon::Chevron,
        t.text_dim,
    );
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    resp.on_hover_text(tip_text(ui, label))
}

pub fn small_button(ui: &mut Ui, icon: Icon, label: &str, tip: &str, dropdown: bool) -> Response {
    small_button_accent(ui, icon, None, label, tip, dropdown)
}

pub fn small_button_accent(
    ui: &mut Ui,
    icon: Icon,
    accent: Option<Color32>,
    label: &str,
    tip: &str,
    dropdown: bool,
) -> Response {
    let t = Tokens::get(ui.ctx());
    let font = theme::ui_font(12.5);
    let label = tr(ui, label);
    let tw = if label.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout_no_wrap(label.to_string(), font.clone(), t.text)
            .size()
            .x
            + 6.0
    };
    let w = 24.0 + tw + if dropdown { 12.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 23.0), Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, 4.0, t.pressed);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 4.0, t.hover);
    }
    icons::paint_accent(
        ui.painter(),
        Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(16.0, 16.0)),
        icon,
        t.text,
        accent,
    );
    if !label.is_empty() {
        ui.painter().text(
            pos2(rect.left() + 24.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            font,
            t.text,
        );
    }
    if dropdown {
        paint_down_triangle(
            ui.painter(),
            pos2(rect.right() - 7.0, rect.center().y + 0.5),
            t.text_dim,
        );
    }
    // The accessible name is the label, or the tooltip for an icon-only button.
    let name = if label.is_empty() { tr(ui, tip) } else { label };
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    resp.on_hover_text(tip_text(ui, tip))
}

fn paint_down_triangle(painter: &egui::Painter, center: Pos2, color: Color32) {
    let half_w = 3.2;
    let half_h = 2.0;
    painter.add(Shape::convex_polygon(
        vec![
            pos2(center.x - half_w, center.y - half_h),
            pos2(center.x + half_w, center.y - half_h),
            pos2(center.x, center.y + half_h),
        ],
        color,
        Stroke::NONE,
    ));
}

/// Split ribbon button: main icon runs the default action, right arrow opens a menu.
/// Returns `(main_clicked, arrow_response)`.
pub fn split_button(
    ui: &mut Ui,
    cat: &Catalogue,
    icon: Icon,
    bar_color: Option<Color32>,
    tip: &str,
) -> (bool, Response) {
    let t = Tokens::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(38.0, 24.0), Sense::hover());
    let main_rect = Rect::from_min_size(rect.min, vec2(25.0, 24.0));
    let arrow_rect = Rect::from_min_max(pos2(main_rect.right(), rect.top()), rect.max);
    let main_resp = ui.interact(main_rect, ui.scope_id().with((tip, "main")), Sense::click());
    let arrow_resp = ui.interact(
        arrow_rect,
        ui.scope_id().with((tip, "arrow")),
        Sense::click(),
    );

    if main_resp.hovered() || arrow_resp.hovered() {
        ui.painter().rect_filled(rect, 4.0, t.hover);
        for (part, r) in [(&main_resp, main_rect), (&arrow_resp, arrow_rect)] {
            if part.is_pointer_button_down_on() {
                ui.painter().rect_filled(r, 4.0, t.pressed);
            }
        }
        ui.painter().line_segment(
            [
                pos2(main_rect.right(), rect.top() + 3.0),
                pos2(main_rect.right(), rect.bottom() - 3.0),
            ],
            Stroke::new(1.0, t.separator),
        );
    }

    let icon_center = if bar_color.is_some() {
        main_rect.center() - vec2(0.0, 2.0)
    } else {
        main_rect.center()
    };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(icon_center, vec2(16.0, 16.0)),
        icon,
        t.text,
    );
    if let Some(color) = bar_color {
        ui.painter().rect_filled(
            Rect::from_min_size(
                pos2(main_rect.left() + 4.0, main_rect.bottom() - 5.0),
                vec2(17.0, 3.0),
            ),
            0.0,
            color,
        );
    }
    paint_down_triangle(ui.painter(), arrow_rect.center(), t.text_dim);

    let tip_str = tip_text(ui, tip);
    let enabled = ui.is_enabled();
    main_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tip));
    arrow_resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            enabled,
            t!(cat, "{tip} options", tip = tip).text,
        )
    });
    let main_clicked = main_resp.on_hover_text(tip_str.clone()).clicked();
    let arrow_resp = arrow_resp.on_hover_text(tip_str);
    (main_clicked, arrow_resp)
}

/// Clean flat combo box button with subtle border, crisp hover fill, left-aligned text,
/// and a right vector down-arrow.
pub fn combo_button(ui: &mut Ui, text: &str, width: f32, tip: &str) -> Response {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 23.0), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        t.pressed
    } else if resp.hovered() {
        t.hover
    } else {
        t.paper
    };
    ui.painter().rect_filled(rect, 3.0, bg);
    ui.painter().rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, t.ribbon_border),
        StrokeKind::Inside,
    );

    let text_area = Rect::from_min_max(
        pos2(rect.left() + 6.0, rect.top()),
        pos2((rect.right() - 16.0).max(rect.left() + 6.0), rect.bottom()),
    );
    let font = theme::ui_font(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, t.text);
    let text_y = rect.center().y - galley.size().y / 2.0;
    ui.painter()
        .with_clip_rect(text_area)
        .galley(pos2(text_area.left(), text_y), galley, t.text);

    paint_down_triangle(
        ui.painter(),
        pos2(rect.right() - 8.0, rect.center().y + 0.5),
        t.text_dim,
    );

    let enabled = ui.is_enabled();
    // Named by what it chooses (the tooltip, e.g. "Font name"), with the shown choice as its
    // value, so a screen reader says "Font name, Be Vietnam Pro" rather than only the value.
    let name = tr(ui, tip);
    resp.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, name);
        info.current_text_value = Some(text.to_owned());
        info
    });
    resp.on_hover_text(tip_text(ui, tip))
}

const THEME_BASE_COLORS: [[u8; 3]; 10] = [
    [0xFF, 0xFF, 0xFF],
    [0x00, 0x00, 0x00],
    [0xE7, 0xE6, 0xE6],
    [0x44, 0x54, 0x6A],
    [0x44, 0x72, 0xC4],
    [0xED, 0x7D, 0x31],
    [0xA5, 0xA5, 0xA5],
    [0xFF, 0xC0, 0x00],
    [0x5B, 0x9B, 0xD5],
    [0x70, 0xAD, 0x47],
];

const STANDARD_COLORS: [[u8; 3]; 10] = [
    [0xC0, 0x00, 0x00],
    [0xFF, 0x00, 0x00],
    [0xFF, 0xC0, 0x00],
    [0xFF, 0xFF, 0x00],
    [0x92, 0xD0, 0x50],
    [0x00, 0xB0, 0x50],
    [0x00, 0xB0, 0xF0],
    [0x00, 0x70, 0xC0],
    [0x00, 0x20, 0x60],
    [0x70, 0x30, 0xA0],
];

fn apply_tint(rgb: [u8; 3], tint: f64) -> [u8; 3] {
    let adjust = |channel: u8| -> u8 {
        let c = f64::from(channel);
        let adjusted = if tint < 0.0 {
            c * (1.0 + tint)
        } else {
            c + (255.0 - c) * tint
        };
        adjusted.round().clamp(0.0, 255.0) as u8
    };
    let [r, g, b] = rgb;
    [adjust(r), adjust(g), adjust(b)]
}

fn paint_swatch(ui: &mut Ui, rgb: [u8; 3], t: &Tokens) -> bool {
    let [r, g, b] = rgb;
    let color = crate::theme::user_colour(r, g, b);
    let (rect, resp) = ui.allocate_exact_size(vec2(16.0, 14.0), Sense::click());
    // Named by its hex code so a screen reader (and a test) can tell the swatches apart.
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("#{r:02X}{g:02X}{b:02X}"))
    });
    ui.painter().rect_filled(rect, 1.0, color);
    ui.painter()
        .rect_stroke(rect, 1.0, Stroke::new(1.0, t.separator), StrokeKind::Inside);
    if resp.hovered() {
        ui.painter().rect_stroke(
            rect.expand(1.0),
            1.0,
            Stroke::new(1.5, t.accent),
            StrokeKind::Outside,
        );
    }
    resp.clicked()
}

/// Clean 10-column GridCraft theme colour palette + 10 standard colours + `none_label` button.
/// Returns `Some(None)` on none/auto click, `Some(Some([r, g, b]))` on swatch click, `None` otherwise.
pub fn color_palette(ui: &mut Ui, cat: &Catalogue, none_label: &str) -> Option<Option<[u8; 3]>> {
    let t = Tokens::get(ui.ctx());
    let mut picked: Option<Option<[u8; 3]>> = None;

    let (none_rect, none_resp) = ui.allocate_exact_size(vec2(178.0, 22.0), Sense::click());
    none_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, none_label));
    if none_resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(none_rect, 3.0, t.pressed);
    } else if none_resp.hovered() {
        ui.painter().rect_filled(none_rect, 3.0, t.hover);
        ui.painter().rect_stroke(
            none_rect,
            3.0,
            Stroke::new(1.0, t.accent),
            StrokeKind::Inside,
        );
    }
    ui.painter().text(
        pos2(none_rect.left() + 8.0, none_rect.center().y),
        Align2::LEFT_CENTER,
        none_label,
        theme::ui_font(12.0),
        t.text,
    );
    if none_resp.clicked() {
        picked = Some(None);
    }

    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(t!(cat, "Theme Colors"))
            .size(11.0)
            .color(t.text_dim),
    );
    let tints = [0.0f64, 0.8, 0.6, 0.4, -0.25, -0.5];
    egui::Grid::new(ui.scope_id().with("theme_colors_grid"))
        .spacing(vec2(2.0, 2.0))
        .show(ui, |ui| {
            for tint in tints {
                for base in THEME_BASE_COLORS {
                    let rgb = apply_tint(base, tint);
                    if paint_swatch(ui, rgb, &t) {
                        picked = Some(Some(rgb));
                    }
                }
                ui.end_row();
            }
        });

    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(t!(cat, "Standard Colors"))
            .size(11.0)
            .color(t.text_dim),
    );
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for rgb in STANDARD_COLORS {
            if paint_swatch(ui, rgb, &t) {
                picked = Some(Some(rgb));
            }
        }
    });

    picked
}
