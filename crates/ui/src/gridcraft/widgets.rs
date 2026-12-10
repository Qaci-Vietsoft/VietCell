// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ArtCraft Team and the GridCraft contributors
// Adapted from storytold/gridcraft at 0f2589bfef85b5a6abb4feef6ec3ce2831215e40.
// See third_party/gridcraft/LICENSE-MIT and ATTRIBUTION.md.
//! Ribbon widgets ported from GridCraft; callers supply already translated text.
use super::{
    icons::{self, Icon},
    theme::{self, Tokens},
};
use egui::{Align2, Color32, Rect, Response, Sense, Ui, pos2, vec2};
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
    let response = ui.add(
        egui::Button::new("")
            .min_size(vec2(28.0, 26.0))
            .fill(if selected {
                crate::theme::SELECTION_FILL
            } else {
                t.ribbon
            })
            .stroke(if selected {
                egui::Stroke::new(1.0, t.accent)
            } else {
                egui::Stroke::NONE
            }),
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(response.rect.center(), vec2(17.0, 17.0)),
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
        icons::paint(
            ui.painter(),
            Rect::from_center_size(
                pos2(rect.right() - 7.0, rect.center().y + 1.0),
                vec2(10.0, 10.0),
            ),
            Icon::Chevron,
            t.text_dim,
        );
    }
    // The accessible name is the label, or the tooltip for an icon-only button.
    let name = if label.is_empty() { tr(ui, tip) } else { label };
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    resp.on_hover_text(tip_text(ui, tip))
}
