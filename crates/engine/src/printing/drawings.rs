//! Drawings on a printed page: sparklines, shapes, text boxes, WordArt, pictures (as framed
//! placeholders) and charts, placed at their anchor cells as the grid shows them. The PDF
//! writer draws only lines, filled rectangles and text, so curved and slanted fills are laid
//! down as thin horizontal strips.

use std::collections::BTreeMap;

use vietcell_core::{
    addr::{CellAddr, RangeAddr},
    value::Value,
};
use vietcell_model::{Workbook, sheet::Sheet};
use vietcell_pdf::{Face, Page, Rect};

use super::{PX_TO_PT, colour};

const TINT: [u8; 3] = [33, 115, 70];
const RED: [u8; 3] = [200, 60, 60];
const PALETTE: [[u8; 3]; 6] = [
    [68, 114, 196],
    [237, 125, 49],
    [112, 173, 71],
    [255, 192, 0],
    [91, 155, 213],
    [165, 165, 165],
];

/// Where the page's rows and columns sit: index to (start, size), in points.
pub(super) struct Layout<'a> {
    pub rows: &'a BTreeMap<u32, (f32, f32)>,
    pub columns: &'a BTreeMap<u32, (f32, f32)>,
    pub scale: f32,
    pub mono: bool,
}

impl Layout<'_> {
    fn cell(&self, at: CellAddr) -> Option<Rect> {
        let (x, width) = *self.columns.get(&at.column())?;
        let (y, height) = *self.rows.get(&at.row())?;
        Some(Rect {
            x,
            y,
            width,
            height,
        })
    }

    fn ink(&self, rgb: [u8; 3]) -> [u8; 3] {
        colour(rgb, self.mono)
    }
}

/// The cells each drawing covers, from its anchor across its size.
pub(super) fn extents(book: &Workbook, sheet: &Sheet) -> Vec<RangeAddr> {
    let span = |anchor: CellAddr, width: f32, height: f32| -> Option<RangeAddr> {
        let mut col = anchor.column();
        let mut left = width;
        while left > 0.0 && col < vietcell_core::addr::MAX_COLUMN {
            left -= sheet.lines.col_width(col).max(1.0);
            if left > 0.0 {
                col += 1;
            }
        }
        let mut row = anchor.row();
        let mut left = height;
        while left > 0.0 && row < vietcell_core::addr::MAX_ROW {
            left -= sheet.lines.row_height(row).max(1.0);
            if left > 0.0 {
                row += 1;
            }
        }
        Some(RangeAddr::new(anchor, CellAddr::new(row, col).ok()?))
    };
    let mut out = Vec::new();
    for chart in crate::cmd::charts::charts_for_sheet(book, sheet.name()) {
        if let Ok(anchor) = chart.anchor.parse::<CellAddr>()
            && let Some(r) = span(anchor, 300.0, 185.0)
        {
            out.push(r);
        }
    }
    for obj in crate::cmd::visual_objects::objects_for_sheet(book, sheet.name()) {
        if let Ok(anchor) = obj.anchor.parse::<CellAddr>()
            && let Some(r) = span(
                anchor,
                (obj.width as f32).max(28.0),
                (obj.height as f32).max(20.0),
            )
        {
            out.push(r);
        }
    }
    for group in crate::cmd::charts::sparklines_for_sheet(book, sheet.name()) {
        if let Ok(r) = group.destination.parse::<RangeAddr>() {
            out.push(r);
        }
    }
    out
}

/// An axis value in Vietnamese shorthand: 1,5 tỷ, 82 tr, 12 N.
fn axis_label(v: f64) -> String {
    let (div, unit) = if v.abs() >= 1e9 {
        (1e9, " tỷ")
    } else if v.abs() >= 1e6 {
        (1e6, " tr")
    } else if v.abs() >= 1e4 {
        (1e3, " N")
    } else {
        (1.0, "")
    };
    let x = v / div;
    let text = if (x - x.round()).abs() < 1e-9 {
        format!("{}", x.round() as i64)
    } else {
        format!("{x:.1}").replace('.', ",")
    };
    format!("{text}{unit}")
}

fn number(sheet: &Sheet, at: CellAddr) -> Option<f64> {
    match sheet.cells.get(at).cached_value() {
        Value::Number(n) if n.is_finite() => Some(*n),
        _ => None,
    }
}

fn text(sheet: &Sheet, at: CellAddr) -> Option<String> {
    match sheet.cells.get(at).cached_value() {
        Value::Text(s) if !s.trim().is_empty() => Some(s.clone()),
        _ => None,
    }
}

/// Fills a convex polygon with horizontal strips.
fn fill_polygon(
    out: &mut Page,
    points: &[[f32; 2]],
    rgb: [u8; 3],
) -> Result<(), vietcell_pdf::Error> {
    if points.len() < 3 {
        return Ok(());
    }
    let top = points.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let bottom = points
        .iter()
        .map(|p| p[1])
        .fold(f32::NEG_INFINITY, f32::max);
    let step = 0.75_f32;
    let mut y = top;
    while y < bottom {
        let mid = y + step / 2.0;
        let mut xs = Vec::new();
        for i in 0..points.len() {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            if (a[1] <= mid && b[1] > mid) || (b[1] <= mid && a[1] > mid) {
                let t = (mid - a[1]) / (b[1] - a[1]);
                xs.push(a[0] + t * (b[0] - a[0]));
            }
        }
        if xs.len() >= 2 {
            let left = xs.iter().copied().fold(f32::INFINITY, f32::min);
            let right = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            out.fill_rect(
                Rect {
                    x: left,
                    y,
                    width: (right - left).max(0.0),
                    height: step.min(bottom - y) + 0.05,
                },
                rgb,
            )?;
        }
        y += step;
    }
    Ok(())
}

fn outline(
    out: &mut Page,
    points: &[[f32; 2]],
    width: f32,
    rgb: [u8; 3],
) -> Result<(), vietcell_pdf::Error> {
    for i in 0..points.len() {
        out.line(points[i], points[(i + 1) % points.len()], width, rgb)?;
    }
    Ok(())
}

fn ellipse(r: Rect) -> Vec<[f32; 2]> {
    let (cx, cy) = (r.x + r.width / 2.0, r.y + r.height / 2.0);
    (0..40)
        .map(|i| {
            let t = i as f32 / 40.0 * std::f32::consts::TAU;
            [cx + r.width / 2.0 * t.cos(), cy + r.height / 2.0 * t.sin()]
        })
        .collect()
}

fn rect_points(r: Rect) -> Vec<[f32; 2]> {
    vec![
        [r.x, r.y],
        [r.x + r.width, r.y],
        [r.x + r.width, r.y + r.height],
        [r.x, r.y + r.height],
    ]
}

fn centred_text(
    out: &mut Page,
    r: Rect,
    size: f32,
    face: Face,
    label: &str,
    rgb: [u8; 3],
) -> Result<(), vietcell_pdf::Error> {
    let m = vietcell_pdf::measure(label, size, face)?;
    out.text(
        [
            r.x + (r.width - m.width).max(0.0) / 2.0,
            r.y + (r.height + m.ascent * 0.8) / 2.0,
        ],
        size,
        face,
        label,
        rgb,
        Some(r),
    )
}

pub(super) fn render(
    out: &mut Page,
    sheet: &Sheet,
    book: &Workbook,
    layout: &Layout<'_>,
) -> Result<(), vietcell_pdf::Error> {
    sparklines(out, sheet, book, layout)?;
    objects(out, sheet, book, layout)?;
    charts(out, sheet, book, layout)?;
    Ok(())
}

fn sparklines(
    out: &mut Page,
    sheet: &Sheet,
    book: &Workbook,
    layout: &Layout<'_>,
) -> Result<(), vietcell_pdf::Error> {
    for group in crate::cmd::charts::sparklines_for_sheet(book, sheet.name()) {
        let (Ok(src), Ok(dst)) = (
            group.source.parse::<RangeAddr>(),
            group.destination.parse::<RangeAddr>(),
        ) else {
            continue;
        };
        for i in 0..dst.row_count().min(src.row_count()) {
            let Ok(at) = CellAddr::new(dst.top_row() + i, dst.left_column()) else {
                continue;
            };
            let Some(cell) = layout.cell(at) else {
                continue;
            };
            let values: Vec<f64> = (src.left_column()..=src.right_column())
                .filter_map(|c| CellAddr::new(src.top_row() + i, c).ok())
                .filter_map(|a| number(sheet, a))
                .collect();
            if values.is_empty() {
                continue;
            }
            let pad = 2.0 * layout.scale;
            let r = Rect {
                x: cell.x + pad,
                y: cell.y + pad,
                width: (cell.width - 2.0 * pad).max(1.0),
                height: (cell.height - 2.0 * pad).max(1.0),
            };
            let low = values.iter().copied().fold(f64::INFINITY, f64::min);
            let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let span = (high - low).max(1e-9);
            if group.kind == "column" || group.kind == "winloss" {
                let w = r.width / values.len() as f32;
                for (k, v) in values.iter().enumerate() {
                    let share = if group.kind == "winloss" {
                        if *v >= 0.0 { 1.0 } else { 0.25 }
                    } else {
                        ((v - low) / span).clamp(0.08, 1.0) as f32
                    };
                    let h = r.height * share;
                    out.fill_rect(
                        Rect {
                            x: r.x + k as f32 * w + 0.3,
                            y: r.y + r.height - h,
                            width: (w - 0.6).max(0.3),
                            height: h,
                        },
                        layout.ink(if *v < 0.0 { RED } else { TINT }),
                    )?;
                }
            } else {
                let denom = values.len().saturating_sub(1).max(1) as f32;
                let points: Vec<[f32; 2]> = values
                    .iter()
                    .enumerate()
                    .map(|(k, v)| {
                        [
                            r.x + k as f32 / denom * r.width,
                            r.y + r.height - ((v - low) / span) as f32 * r.height,
                        ]
                    })
                    .collect();
                for pair in points.windows(2) {
                    out.line(pair[0], pair[1], 0.9 * layout.scale, layout.ink(TINT))?;
                }
            }
        }
    }
    Ok(())
}

fn objects(
    out: &mut Page,
    sheet: &Sheet,
    book: &Workbook,
    layout: &Layout<'_>,
) -> Result<(), vietcell_pdf::Error> {
    for obj in crate::cmd::visual_objects::objects_for_sheet(book, sheet.name()) {
        let Ok(anchor) = obj.anchor.parse::<CellAddr>() else {
            continue;
        };
        let Some(cell) = layout.cell(anchor) else {
            continue;
        };
        let r = Rect {
            x: cell.x,
            y: cell.y,
            width: (obj.width as f32).max(28.0) * PX_TO_PT * layout.scale,
            height: (obj.height as f32).max(20.0) * PX_TO_PT * layout.scale,
        };
        let stroke = 1.0 * layout.scale;
        let ink = layout.ink(TINT);
        let fill = layout.ink([223, 239, 229]);
        match obj.kind.as_str() {
            "textBox" | "textbox" => {
                out.fill_rect(r, layout.ink([255, 255, 255]))?;
                outline(out, &rect_points(r), stroke, ink)?;
                centred_text(
                    out,
                    r,
                    10.0 * layout.scale,
                    Face::Regular,
                    &obj.text,
                    layout.ink([20, 20, 20]),
                )?;
            }
            "wordArt" | "wordart" => {
                let size = (r.height * 0.5).clamp(9.0, 54.0);
                let label = if obj.text.is_empty() {
                    "WordArt"
                } else {
                    obj.text.as_str()
                };
                let shadow = Rect {
                    x: r.x + 1.2,
                    y: r.y + 1.2,
                    ..r
                };
                centred_text(
                    out,
                    shadow,
                    size,
                    Face::Bold,
                    label,
                    layout.ink([200, 200, 200]),
                )?;
                centred_text(out, r, size, Face::Bold, label, layout.ink([47, 84, 150]))?;
            }
            "image" => {
                outline(out, &rect_points(r), stroke, layout.ink([160, 160, 160]))?;
                let label = if obj.alt_text.is_empty() {
                    "Ảnh"
                } else {
                    obj.alt_text.as_str()
                };
                centred_text(
                    out,
                    r,
                    8.0 * layout.scale,
                    Face::Regular,
                    label,
                    layout.ink([110, 110, 110]),
                )?;
            }
            "shape" => {
                let points = match obj.subtype.as_str() {
                    "ellipse" | "oval" | "circle" => ellipse(r),
                    "pentagon" | "hexagon" => {
                        let n = if obj.subtype == "pentagon" { 5 } else { 6 };
                        (0..n)
                            .map(|i| {
                                let t = -std::f32::consts::FRAC_PI_2
                                    + i as f32 / n as f32 * std::f32::consts::TAU;
                                [
                                    r.x + r.width / 2.0 * (1.0 + t.cos()),
                                    r.y + r.height / 2.0 * (1.0 + t.sin()),
                                ]
                            })
                            .collect()
                    }
                    "triangle" => vec![
                        [r.x + r.width / 2.0, r.y],
                        [r.x + r.width, r.y + r.height],
                        [r.x, r.y + r.height],
                    ],
                    "diamond" => vec![
                        [r.x + r.width / 2.0, r.y],
                        [r.x + r.width, r.y + r.height / 2.0],
                        [r.x + r.width / 2.0, r.y + r.height],
                        [r.x, r.y + r.height / 2.0],
                    ],
                    "line" | "arrow" => {
                        let (a, b) = (
                            [r.x, r.y + r.height / 2.0],
                            [r.x + r.width, r.y + r.height / 2.0],
                        );
                        out.line(a, b, 1.5 * layout.scale, ink)?;
                        if obj.subtype == "arrow" {
                            fill_polygon(
                                out,
                                &[b, [b[0] - 6.0, b[1] - 4.0], [b[0] - 6.0, b[1] + 4.0]],
                                ink,
                            )?;
                        }
                        continue;
                    }
                    _ => rect_points(r),
                };
                fill_polygon(out, &points, fill)?;
                outline(out, &points, stroke, ink)?;
                if !obj.text.is_empty() {
                    centred_text(
                        out,
                        r,
                        10.0 * layout.scale,
                        Face::Regular,
                        &obj.text,
                        layout.ink([20, 20, 20]),
                    )?;
                }
            }
            _ => {
                if !obj.text.is_empty() {
                    centred_text(out, r, 9.0 * layout.scale, Face::Regular, &obj.text, ink)?;
                }
            }
        }
    }
    Ok(())
}

fn charts(
    out: &mut Page,
    sheet: &Sheet,
    book: &Workbook,
    layout: &Layout<'_>,
) -> Result<(), vietcell_pdf::Error> {
    for chart in crate::cmd::charts::charts_for_sheet(book, sheet.name()) {
        let (Ok(anchor), Ok(range)) = (
            chart.anchor.parse::<CellAddr>(),
            chart.range.parse::<RangeAddr>(),
        ) else {
            continue;
        };
        let Some(cell) = layout.cell(anchor) else {
            continue;
        };
        let s = layout.scale;
        let frame = Rect {
            x: cell.x,
            y: cell.y,
            width: 300.0 * PX_TO_PT * s,
            height: 185.0 * PX_TO_PT * s,
        };
        out.fill_rect(frame, layout.ink([255, 255, 255]))?;
        outline(
            out,
            &rect_points(frame),
            0.6 * s,
            layout.ink([190, 190, 190]),
        )?;
        let title = if chart.title.is_empty() {
            "Biểu đồ"
        } else {
            chart.title.as_str()
        };
        centred_text(
            out,
            Rect {
                height: 18.0 * s,
                ..frame
            },
            9.0 * s,
            Face::Bold,
            title,
            layout.ink([30, 30, 30]),
        )?;
        let range = sheet.cells.within_used(range);
        let mut rows: Vec<(String, f64)> = Vec::new();
        for r in range.top_row()..=range.bottom_row() {
            let cols = range.left_column()..=range.right_column();
            let Some(v) = cols
                .clone()
                .filter_map(|c| CellAddr::new(r, c).ok())
                .find_map(|a| number(sheet, a))
            else {
                continue;
            };
            let label = cols
                .filter_map(|c| CellAddr::new(r, c).ok())
                .find_map(|a| text(sheet, a))
                .or_else(|| {
                    range
                        .left_column()
                        .checked_sub(1)
                        .filter(|c| *c >= 1)
                        .and_then(|c| CellAddr::new(r, c).ok())
                        .and_then(|a| text(sheet, a))
                })
                .unwrap_or_default();
            rows.push((label, v));
            if rows.len() >= 60 {
                break;
            }
        }
        if rows.is_empty() {
            continue;
        }
        let plot = Rect {
            x: frame.x + 28.0 * s,
            y: frame.y + 22.0 * s,
            width: frame.width - 38.0 * s,
            height: frame.height - 44.0 * s,
        };
        let label_size = 6.5 * s;
        if matches!(chart.chart_type.as_str(), "pie" | "doughnut") {
            // A share bar with a legend: the PDF writer draws no arcs.
            let total: f64 = rows.iter().map(|(_, v)| v.abs()).sum::<f64>().max(1e-9);
            let mut x = plot.x;
            for (k, (_, v)) in rows.iter().enumerate() {
                let w = (v.abs() / total) as f32 * plot.width;
                out.fill_rect(
                    Rect {
                        x,
                        y: plot.y,
                        width: w,
                        height: 18.0 * s,
                    },
                    layout.ink(PALETTE[k % PALETTE.len()]),
                )?;
                x += w;
            }
            for (k, (label, v)) in rows.iter().enumerate().take(8) {
                let y = plot.y + 26.0 * s + k as f32 * 9.0 * s;
                out.fill_rect(
                    Rect {
                        x: plot.x,
                        y: y - 5.5 * s,
                        width: 6.0 * s,
                        height: 6.0 * s,
                    },
                    layout.ink(PALETTE[k % PALETTE.len()]),
                )?;
                let share = v.abs() / total * 100.0;
                let line = format!("{label} – {share:.0}%");
                out.text(
                    [plot.x + 9.0 * s, y],
                    label_size,
                    Face::Regular,
                    &line,
                    layout.ink([40, 40, 40]),
                    Some(frame),
                )?;
            }
            continue;
        }
        let low = rows.iter().map(|r| r.1).fold(0.0_f64, f64::min);
        let high = rows
            .iter()
            .map(|r| r.1)
            .fold(0.0_f64, f64::max)
            .max(low + 1e-9);
        let y_of = |v: f64| plot.y + plot.height - ((v - low) / (high - low)) as f32 * plot.height;
        // Axes and the top value.
        out.line(
            [plot.x, plot.y],
            [plot.x, plot.y + plot.height],
            0.5 * s,
            layout.ink([120, 120, 120]),
        )?;
        out.line(
            [plot.x, y_of(0.0)],
            [plot.x + plot.width, y_of(0.0)],
            0.5 * s,
            layout.ink([120, 120, 120]),
        )?;
        let top = axis_label(high);
        let m = vietcell_pdf::measure(&top, label_size, Face::Regular)?;
        out.text(
            [plot.x - m.width - 2.0 * s, plot.y + label_size * 0.4],
            label_size,
            Face::Regular,
            &top,
            layout.ink([90, 90, 90]),
            None,
        )?;
        let slot = plot.width / rows.len() as f32;
        let line_like = matches!(chart.chart_type.as_str(), "line" | "area" | "scatter");
        let mut previous: Option<[f32; 2]> = None;
        for (k, (label, v)) in rows.iter().enumerate() {
            let centre = plot.x + slot * (k as f32 + 0.5);
            if line_like {
                let p = [centre, y_of(*v)];
                if let Some(q) = previous {
                    out.line(q, p, 1.2 * s, layout.ink(PALETTE[0]))?;
                }
                out.fill_rect(
                    Rect {
                        x: p[0] - 1.2 * s,
                        y: p[1] - 1.2 * s,
                        width: 2.4 * s,
                        height: 2.4 * s,
                    },
                    layout.ink(PALETTE[0]),
                )?;
                previous = Some(p);
            } else {
                let (a, b) = (y_of(0.0), y_of(*v));
                let w = slot * 0.6;
                out.fill_rect(
                    Rect {
                        x: centre - w / 2.0,
                        y: a.min(b),
                        width: w,
                        height: (a - b).abs().max(0.3),
                    },
                    layout.ink(PALETTE[0]),
                )?;
            }
            if !label.is_empty() && rows.len() <= 24 {
                let max_chars = ((slot / (3.4 * s)) as usize).max(1);
                let shown: String = if label.chars().count() > max_chars {
                    let mut cut: String = label
                        .chars()
                        .take(max_chars.saturating_sub(1).max(1))
                        .collect();
                    cut.push('…');
                    cut
                } else {
                    label.clone()
                };
                let m = vietcell_pdf::measure(&shown, label_size, Face::Regular)?;
                out.text(
                    [centre - m.width / 2.0, plot.y + plot.height + 8.0 * s],
                    label_size,
                    Face::Regular,
                    &shown,
                    layout.ink([60, 60, 60]),
                    Some(frame),
                )?;
            }
        }
    }
    Ok(())
}
