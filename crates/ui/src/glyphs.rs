use crate::theme;
use egui::{Painter, Rect, Stroke, pos2};

/// Interface glyphs are geometry, never text or emoji.
#[derive(Clone, Copy)]
pub enum Glyph {
    Close,
    Expand,
    Resize,
}
pub fn draw(painter: &Painter, rect: Rect, glyph: Glyph) {
    let r = rect.shrink(4.0);
    let stroke = Stroke::new(1.5, theme::TEXT);
    match glyph {
        Glyph::Close => {
            painter.line_segment([r.left_top(), r.right_bottom()], stroke);
            painter.line_segment([r.left_bottom(), r.right_top()], stroke);
        }
        Glyph::Expand => {
            painter.line_segment([r.left_top(), r.center_bottom()], stroke);
            painter.line_segment([r.center_bottom(), r.right_top()], stroke);
        }
        Glyph::Resize => {
            for offset in [0.0, 4.0, 8.0] {
                painter.line_segment(
                    [
                        pos2(r.right() - offset, r.bottom()),
                        pos2(r.right(), r.bottom() - offset),
                    ],
                    stroke,
                );
            }
        }
    }
}
