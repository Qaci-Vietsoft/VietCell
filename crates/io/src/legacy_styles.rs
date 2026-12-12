//! XLS style conversion adapted from GridCraft, MIT.
//! Copyright (c) 2026 ArtCraft Team and the GridCraft contributors.
//! See ATTRIBUTION.md and third_party/gridcraft/LICENSE-MIT.
use craft_xls as x;
use vietcell_core::style::*;

fn color(c: x::Color) -> Color {
    match c {
        x::Color::Rgb(rgb) => Color::Rgb(rgb),
        _ => Color::Auto,
    }
}

fn font_of(f: &x::Font) -> Font {
    let mut font = Font::default();
    if let Some(name) = &f.name {
        font.name = name.clone();
    }
    if let Some(size) = f.size {
        font.size = size;
    }
    font.bold = f.bold;
    font.italic = f.italic;
    font.strike = f.strike;
    font.underline = match f.underline {
        x::Underline::Single => Underline::Single,
        x::Underline::Double => Underline::Double,
        x::Underline::SingleAccounting => Underline::SingleAccounting,
        x::Underline::DoubleAccounting => Underline::DoubleAccounting,
        _ => Underline::None,
    };
    font.vert = match f.script {
        x::Script::Superscript => VertAlign::Superscript,
        x::Script::Subscript => VertAlign::Subscript,
        _ => VertAlign::Baseline,
    };
    font.color = color(f.color);
    font.family = f.family;
    font.charset = f.charset;
    font
}

fn border_style(s: x::BorderStyle) -> BorderStyle {
    use x::BorderStyle as B;
    match s {
        B::Thin => BorderStyle::Thin,
        B::Medium => BorderStyle::Medium,
        B::Dashed => BorderStyle::Dashed,
        B::Dotted => BorderStyle::Dotted,
        B::Thick => BorderStyle::Thick,
        B::Double => BorderStyle::Double,
        B::Hair => BorderStyle::Hair,
        B::MediumDashed => BorderStyle::MediumDashed,
        B::DashDot => BorderStyle::DashDot,
        B::MediumDashDot => BorderStyle::MediumDashDot,
        B::DashDotDot => BorderStyle::DashDotDot,
        B::MediumDashDotDot => BorderStyle::MediumDashDotDot,
        B::SlantDashDot => BorderStyle::SlantDashDot,
        _ => BorderStyle::None,
    }
}

fn line(l: x::BorderLine) -> BorderLine {
    let style = border_style(l.style);
    if style == BorderStyle::None {
        return BorderLine::default();
    }
    BorderLine {
        style,
        color: color(l.color),
    }
}

fn pattern(p: x::Pattern) -> PatternType {
    use x::Pattern as P;
    match p {
        P::Solid => PatternType::Solid,
        P::Gray50 => PatternType::Gray50,
        P::Gray75 => PatternType::Gray75,
        P::Gray25 => PatternType::Gray25,
        P::DarkHorizontal => PatternType::DarkHorizontal,
        P::DarkVertical => PatternType::DarkVertical,
        P::DarkDown => PatternType::DarkDown,
        P::DarkUp => PatternType::DarkUp,
        P::DarkGrid => PatternType::DarkGrid,
        P::DarkTrellis => PatternType::DarkTrellis,
        P::LightHorizontal => PatternType::LightHorizontal,
        P::LightVertical => PatternType::LightVertical,
        P::LightDown => PatternType::LightDown,
        P::LightUp => PatternType::LightUp,
        P::LightGrid => PatternType::LightGrid,
        P::LightTrellis => PatternType::LightTrellis,
        P::Gray125 => PatternType::Gray125,
        P::Gray0625 => PatternType::Gray0625,
        _ => PatternType::None,
    }
}

/// The model style of one XF.
pub(super) fn style_of(f: &x::CellFormat) -> Style {
    let a = f.align;
    let b = f.borders;
    Style {
        font: font_of(&f.font),
        num_fmt: if f.number_format.eq_ignore_ascii_case("General") {
            NumFmt::default()
        } else {
            NumFmt::new(&f.number_format)
        },
        protection: Protection {
            locked: f.locked,
            hidden: f.hidden,
        },
        align: Alignment {
            h: match a.h {
                x::HAlign::Left => HAlign::Left,
                x::HAlign::Center => HAlign::Center,
                x::HAlign::Right => HAlign::Right,
                x::HAlign::Fill => HAlign::Fill,
                x::HAlign::Justify => HAlign::Justify,
                x::HAlign::CenterAcross => HAlign::CenterAcross,
                x::HAlign::Distributed => HAlign::Distributed,
                _ => HAlign::General,
            },
            v: match a.v {
                x::VAlign::Top => VAlign::Top,
                x::VAlign::Center => VAlign::Center,
                x::VAlign::Justify => VAlign::Justify,
                x::VAlign::Distributed => VAlign::Distributed,
                _ => VAlign::Bottom,
            },
            wrap: a.wrap,
            shrink: a.shrink,
            indent: a.indent,
            rotation: a.rotation,
            reading_order: None,
            padding: [None; 4],
        },
        borders: Borders {
            left: line(b.left),
            right: line(b.right),
            top: line(b.top),
            bottom: line(b.bottom),
            diag_down: line(b.diag_down),
            diag_up: line(b.diag_up),
        },
        fill: match pattern(f.fill.pattern) {
            PatternType::None => Fill::default(),
            PatternType::Solid => Fill::solid(color(f.fill.fg)),
            p => Fill {
                pattern: p,
                fg: color(f.fill.fg),
                bg: color(f.fill.bg),
            },
        },
        ..Style::default()
    }
}
