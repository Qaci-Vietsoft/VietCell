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

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, RawInput, Shape, vec2};

    /// Text shapes need a font for the character asked for. An interface glyph drawn as text or
    /// as an emoji renders as a box on a host whose fonts lack it, so none of ours may be text.
    fn is_text(shape: &Shape) -> bool {
        match shape {
            Shape::Text(_) => true,
            Shape::Vec(shapes) => shapes.iter().any(is_text),
            _ => false,
        }
    }

    #[test]
    fn every_interface_glyph_is_geometry_rather_than_text() {
        let mut drawn = 0usize;
        for glyph in [Glyph::Close, Glyph::Expand, Glyph::Resize] {
            let mut output = Context::default().run_ui(RawInput::default(), |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background());
                draw(
                    &painter,
                    Rect::from_min_size(pos2(0.0, 0.0), vec2(24.0, 24.0)),
                    glyph,
                );
            });
            // egui refuses to drop an unhandled texture delta; this test never uploads one.
            output.textures_delta.clear();
            let shapes: Vec<&Shape> = output.shapes.iter().map(|c| &c.shape).collect();
            assert!(
                !shapes.is_empty(),
                "the glyph drew nothing, so this test would pass without checking anything",
            );
            assert!(
                !shapes.iter().any(|s| is_text(s)),
                "an interface glyph was drawn as text: {shapes:?}",
            );
            drawn += shapes.len();
        }
        assert!(
            drawn >= 3,
            "each of the three glyphs draws at least one shape"
        );
    }
}
