// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ArtCraft Team and the GridCraft contributors
// Shaping, cluster mapping and outline subsets adapted from GridCraft pdf/src/arabic.rs
// at 0f2589bfef85b5a6abb4feef6ec3ce2831215e40. Permission: third_party/gridcraft/LICENSE-MIT.
use crate::{Error, limits::*, n, outline::Pen};
use harfrust::{Direction, ShaperData, ShaperInstance, UnicodeBuffer};
use skrifa::{FontRef, MetadataProvider, instance::Size, outline::DrawSettings};
use std::{collections::BTreeMap, fmt::Write as _, sync::OnceLock};

const REGULAR: &[u8] = include_bytes!("../../../assets/fonts/BeVietnamPro-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../../assets/fonts/BeVietnamPro-SemiBold.ttf");
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Face {
    #[default]
    Regular,
    Bold,
    Italic,
    BoldItalic,
}
impl Face {
    fn bold(self) -> bool {
        matches!(self, Self::Bold | Self::BoldItalic)
    }
    fn italic(self) -> bool {
        matches!(self, Self::Italic | Self::BoldItalic)
    }
}
struct Font {
    bytes: &'static [u8],
    data: ShaperData,
    instance: ShaperInstance,
}
impl Font {
    fn new(bytes: &'static [u8]) -> Result<Self, Error> {
        let font = FontRef::from_index(bytes, 0).map_err(|e| Error::Font(e.to_string()))?;
        Ok(Self {
            bytes,
            data: ShaperData::new(&font),
            instance: ShaperInstance::from_variations(&font, [("wght", 400.0)]),
        })
    }
    fn raw(&self) -> Result<FontRef<'_>, Error> {
        FontRef::from_index(self.bytes, 0).map_err(|e| Error::Font(e.to_string()))
    }
}
fn font(face: Face) -> Result<&'static Font, Error> {
    static REG: OnceLock<Result<Font, Error>> = OnceLock::new();
    static HEAVY: OnceLock<Result<Font, Error>> = OnceLock::new();
    let cache = if face.bold() { &HEAVY } else { &REG };
    cache
        .get_or_init(|| Font::new(if face.bold() { BOLD } else { REGULAR }))
        .as_ref()
        .map_err(Clone::clone)
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMetrics {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}
struct Glyph {
    id: u32,
    x: f32,
    y: f32,
    source: String,
}
struct Layout {
    glyphs: Vec<Glyph>,
    metrics: TextMetrics,
}
fn layout(text: &str, face: Face) -> Result<Layout, Error> {
    if text.len() > MAX_TEXT_BYTES {
        return Err(Error::Limit("128 KiB text run"));
    }
    if text.chars().any(|ch| ch.is_control() && ch != '\t') {
        return Err(Error::Invalid(
            "PDF text must be a single line without control characters",
        ));
    }
    let face_font = font(face)?;
    let raw = face_font.raw()?;
    let cleaned = text.replace('\t', " ");
    for ch in cleaned.chars() {
        if raw.charmap().map(ch).is_none() && !matches!(ch, '\u{200c}' | '\u{200d}' | '\u{feff}') {
            return Err(Error::MissingGlyph(ch));
        }
    }
    let shaper = face_font
        .data
        .shaper(&raw)
        .instance(Some(&face_font.instance))
        .build();
    if shaper.units_per_em() <= 0 {
        return Err(Error::Invalid("Invalid font units per em"));
    }
    let scale = 1000.0 / shaper.units_per_em() as f32;
    let mut buffer = UnicodeBuffer::new();
    buffer.push_str(&cleaned);
    buffer.set_direction(Direction::LeftToRight);
    buffer.set_flags(harfrust::BufferFlags::REMOVE_DEFAULT_IGNORABLES);
    buffer.guess_segment_properties();
    let shaped = shaper.shape(buffer, harfrust::ShapeOptions::new());
    let mut clusters: Vec<_> = shaped
        .glyph_infos()
        .iter()
        .map(|g| g.cluster as usize)
        .collect();
    clusters.push(cleaned.len());
    clusters.sort_unstable();
    clusters.dedup();
    let mut previous = None;
    let mut result = Layout {
        glyphs: Vec::new(),
        metrics: TextMetrics::default(),
    };
    let metrics = raw.glyph_metrics(
        Size::new(1000.0),
        skrifa::instance::LocationRef::new(face_font.instance.coords()),
    );
    for (info, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
        if info.glyph_id == 0 {
            return Err(Error::Invalid("Font shaping produced an unavailable glyph"));
        }
        let cluster = info.cluster as usize;
        let source = if previous == Some(cluster) {
            String::new()
        } else {
            let index = clusters
                .binary_search(&cluster)
                .map_err(|_| Error::Invalid("Invalid glyph cluster"))?;
            let end = clusters
                .get(index + 1)
                .copied()
                .ok_or(Error::Invalid("Invalid glyph boundary"))?;
            cleaned
                .get(cluster..end)
                .ok_or(Error::Invalid("Invalid glyph text"))?
                .to_owned()
        };
        previous = Some(cluster);
        let y = pos.y_offset as f32 * scale;
        if let Some(bounds) = metrics.bounds(info.glyph_id.into()) {
            result.metrics.ascent = result.metrics.ascent.max(y + bounds.y_max);
            result.metrics.descent = result.metrics.descent.max(-y - bounds.y_min);
        }
        result.glyphs.push(Glyph {
            id: info.glyph_id,
            x: result.metrics.width + pos.x_offset as f32 * scale,
            y,
            source,
        });
        result.metrics.width += pos.x_advance as f32 * scale;
    }
    Ok(result)
}
pub fn measure(text: &str, size: f32, face: Face) -> Result<TextMetrics, Error> {
    if !size.is_finite() || !(0.1..=1636.0).contains(&size) {
        return Err(Error::Invalid("PDF font size must be 0.1 to 1636 points"));
    }
    let m = layout(text, face)?.metrics;
    Ok(TextMetrics {
        width: m.width * size / 1000.0,
        ascent: m.ascent * size / 1000.0,
        descent: m.descent * size / 1000.0,
    })
}
struct EmbeddedGlyph {
    path: String,
    width: f32,
    source: String,
    bounds: [f32; 4],
}
#[derive(Default)]
pub(crate) struct Subset {
    keys: BTreeMap<(u32, Face, String), usize>,
    glyphs: Vec<EmbeddedGlyph>,
    bytes: usize,
}
impl Subset {
    fn insert(&mut self, face: Face, id: u32, source: String) -> Result<usize, Error> {
        let key = (id, face, source.clone());
        if let Some(index) = self.keys.get(&key) {
            return Ok(*index);
        }
        if self.glyphs.len() >= MAX_SUBSET_GLYPHS {
            return Err(Error::Limit("16384 subset glyphs"));
        }
        let face_font = font(face)?;
        let raw = face_font.raw()?;
        let location = skrifa::instance::LocationRef::new(face_font.instance.coords());
        let glyph = raw
            .outline_glyphs()
            .get(id.into())
            .ok_or(Error::Invalid("Unavailable glyph outline"))?;
        let width = raw
            .glyph_metrics(Size::new(1000.0), location)
            .advance_width(id.into())
            .ok_or(Error::Invalid("Unavailable glyph width"))?;
        let mut pen = Pen::default();
        pen.shear = if face.italic() { 0.212_556_56 } else { 0.0 };
        glyph
            .draw(
                DrawSettings::unhinted(Size::new(1000.0), location),
                &mut pen,
            )
            .map_err(|e| Error::Font(e.to_string()))?;
        let bytes = pen
            .path
            .len()
            .saturating_add(source.len().saturating_mul(4));
        if pen.full || self.bytes.saturating_add(bytes) > MAX_SUBSET_BYTES {
            return Err(Error::Limit("32 MiB embedded outlines"));
        }
        self.bytes += bytes;
        let index = self.glyphs.len();
        self.glyphs.push(EmbeddedGlyph {
            path: pen.path,
            width,
            source,
            bounds: pen.bounds,
        });
        self.keys.insert(key, index);
        Ok(index)
    }
    pub(crate) fn text(&mut self, text: &str, size: f32, face: Face) -> Result<String, Error> {
        let layout = layout(text, face)?;
        let mut out = format!(
            "/Span << /ActualText {} >> BDC\nBT\n",
            unicode_string(text, true)
        );
        for glyph in layout.glyphs {
            let index = self.insert(face, glyph.id, glyph.source)?;
            let _ = writeln!(
                out,
                "/V{} {} Tf 1 0 0 1 {} {} Tm <{:02X}> Tj",
                index / 255 + 1,
                n(size),
                n(glyph.x * size / 1000.0),
                n(glyph.y * size / 1000.0),
                index % 255 + 1
            );
        }
        out.push_str("ET\nEMC\n");
        Ok(out)
    }
    pub(crate) fn write(
        &self,
        next: &mut u32,
        out: &mut craft_pdf::classic::Writer,
    ) -> Result<String, Error> {
        let mut resources = String::new();
        for (batch, glyphs) in self.glyphs.chunks(255).enumerate() {
            let id = *next;
            let cmap_id = id + 1;
            *next += 2;
            let (mut procs, mut names, mut widths) = (String::new(), String::new(), String::new());
            let mut mappings = Vec::new();
            let mut bounds = [0.0_f32; 4];
            for (i, glyph) in glyphs.iter().enumerate() {
                let code = i + 1;
                let _ = write!(procs, "/g{code} {} 0 R ", *next);
                let _ = write!(names, "/g{code} ");
                let _ = write!(widths, "{} ", n(glyph.width));
                out.stream(
                    *next,
                    "",
                    format!("{} 0 d0\n{}f\n", n(glyph.width), glyph.path).as_bytes(),
                )?;
                *next += 1;
                for (index, (slot, value)) in bounds.iter_mut().zip(glyph.bounds).enumerate() {
                    *slot = if index < 2 {
                        slot.min(value)
                    } else {
                        slot.max(value)
                    };
                }
                if !glyph.source.is_empty() {
                    mappings.push(format!(
                        "<{code:02X}> {}\n",
                        unicode_string(&glyph.source, false)
                    ));
                }
            }
            let mut cmap="/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /VietCellUnicode def\n/CMapType 2 def\n1 begincodespacerange\n<00> <FF>\nendcodespacerange\n".to_owned();
            for group in mappings.chunks(100) {
                let _ = writeln!(cmap, "{} beginbfchar", group.len());
                for line in group {
                    cmap.push_str(line);
                }
                cmap.push_str("endbfchar\n");
            }
            cmap.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
            out.stream(cmap_id, "", cmap.as_bytes())?;
            let [x0, y0, x1, y1] = bounds;
            out.object(id,&format!("<< /Type /Font /Subtype /Type3 /Name /VietCellSubset /FontBBox [{} {} {} {}] /FontMatrix [0.001 0 0 0.001 0 0] /CharProcs << {procs} >> /Encoding << /Type /Encoding /Differences [1 {names}] >> /FirstChar 1 /LastChar {} /Widths [{widths}] /Resources << >> /ToUnicode {cmap_id} 0 R >>",n(x0),n(y0),n(x1),n(y1),glyphs.len()))?;
            let _ = write!(resources, "/V{} {id} 0 R ", batch + 1);
        }
        Ok(resources)
    }
}
pub(crate) fn unicode_string(text: &str, bom: bool) -> String {
    let mut out = if bom {
        "<FEFF".to_owned()
    } else {
        "<".to_owned()
    };
    for unit in text.encode_utf16() {
        let _ = write!(out, "{unit:04X}");
    }
    out.push('>');
    out
}
