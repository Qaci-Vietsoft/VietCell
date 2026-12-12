//! Page and object assembly uses the same pinned craft-pdf classic writer as GridCraft.
use crate::{Error, Face, font::Subset, limits::*, measure, n};
use std::fmt::Write as _;
pub type Rgb = [u8; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
#[derive(Clone, Debug)]
enum Op {
    Text {
        x: f32,
        y: f32,
        size: f32,
        face: Face,
        text: String,
        colour: Rgb,
        clip: Option<Rect>,
    },
    Fill {
        rect: Rect,
        colour: Rgb,
    },
    Line {
        x: f32,
        y: f32,
        to_x: f32,
        to_y: f32,
        width: f32,
        colour: Rgb,
    },
}
#[derive(Clone, Debug)]
pub struct Page {
    width: f32,
    height: f32,
    ops: Vec<Op>,
    bytes: usize,
}
fn coordinate(values: &[f32]) -> Result<(), Error> {
    if values
        .iter()
        .any(|v| !v.is_finite() || v.abs() > 1_000_000.0)
    {
        Err(Error::Invalid("Invalid PDF coordinates"))
    } else {
        Ok(())
    }
}
fn rectangle(rect: Rect) -> Result<(), Error> {
    coordinate(&[rect.x, rect.y, rect.width, rect.height])?;
    if rect.width < 0.0 || rect.height < 0.0 {
        Err(Error::Invalid("Negative PDF rectangle size"))
    } else {
        Ok(())
    }
}
impl Page {
    pub fn new(width: f32, height: f32) -> Result<Self, Error> {
        coordinate(&[width, height])?;
        if !(1.0..=14400.0).contains(&width) || !(1.0..=14400.0).contains(&height) {
            return Err(Error::Invalid(
                "PDF page dimensions must be 1 to 14400 points",
            ));
        }
        Ok(Self {
            width,
            height,
            ops: Vec::new(),
            bytes: 0,
        })
    }
    fn add(&mut self, op: Op, bytes: usize) -> Result<(), Error> {
        if self.ops.len() >= MAX_PAGE_OPERATIONS {
            return Err(Error::Limit("100000 operations per page"));
        }
        if self.bytes.saturating_add(bytes) > 16 * 1024 * 1024 {
            return Err(Error::Limit("16 MiB page input"));
        }
        self.bytes += bytes;
        self.ops.push(op);
        Ok(())
    }
    /// Top-left coordinates; y names the text baseline. Optional clipping uses the same origin.
    pub fn text(
        &mut self,
        position: [f32; 2],
        size: f32,
        face: Face,
        text: &str,
        colour: Rgb,
        clip: Option<Rect>,
    ) -> Result<(), Error> {
        let [x, y] = position;
        coordinate(&[x, y])?;
        measure(text, size, face)?;
        if let Some(rect) = clip {
            rectangle(rect)?;
        }
        self.add(
            Op::Text {
                x,
                y,
                size,
                face,
                text: text.to_owned(),
                colour,
                clip,
            },
            text.len() + 128,
        )
    }
    pub fn fill_rect(&mut self, rect: Rect, colour: Rgb) -> Result<(), Error> {
        rectangle(rect)?;
        self.add(Op::Fill { rect, colour }, 128)
    }
    pub fn line(
        &mut self,
        from: [f32; 2],
        to: [f32; 2],
        width: f32,
        colour: Rgb,
    ) -> Result<(), Error> {
        let [x, y] = from;
        let [to_x, to_y] = to;
        coordinate(&[x, y, to_x, to_y, width])?;
        if !(0.0..=100.0).contains(&width) {
            return Err(Error::Invalid("Invalid PDF stroke width"));
        }
        self.add(
            Op::Line {
                x,
                y,
                to_x,
                to_y,
                width,
                colour,
            },
            128,
        )
    }
}
#[derive(Clone, Debug, Default)]
pub struct Document {
    pages: Vec<Page>,
    bytes: usize,
}
impl Document {
    pub fn add_page(&mut self, page: Page) -> Result<(), Error> {
        if self.pages.len() >= MAX_PAGES {
            return Err(Error::Limit("1000 pages"));
        }
        if self.bytes.saturating_add(page.bytes) > MAX_OUTPUT_BYTES / 2 {
            return Err(Error::Limit("50 MiB document input"));
        }
        self.bytes += page.bytes;
        self.pages.push(page);
        Ok(())
    }
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }
    pub fn write(&self) -> Result<Vec<u8>, Error> {
        if self.pages.is_empty() {
            return Err(Error::Invalid("Nothing to print"));
        }
        let mut subset = Subset::default();
        let mut streams = Vec::new();
        let mut stream_bytes = 0usize;
        for page in &self.pages {
            let mut stream = String::new();
            for op in &page.ops {
                match op {
                    Op::Text {
                        x,
                        y,
                        size,
                        face,
                        text,
                        colour,
                        clip,
                    } => {
                        stream.push_str("q\n");
                        if let Some(rect) = clip {
                            let _ = writeln!(
                                stream,
                                "{} {} {} {} re W n",
                                n(rect.x),
                                n(page.height - rect.y - rect.height),
                                n(rect.width),
                                n(rect.height)
                            );
                        }
                        let _ = writeln!(
                            stream,
                            "{} rg\n1 0 0 1 {} {} cm",
                            rgb(*colour),
                            n(*x),
                            n(page.height - y)
                        );
                        stream.push_str(&subset.text(text, *size, *face)?);
                        stream.push_str("Q\n");
                    }
                    Op::Fill { rect, colour } => {
                        let _ = writeln!(
                            stream,
                            "{} rg {} {} {} {} re f",
                            rgb(*colour),
                            n(rect.x),
                            n(page.height - rect.y - rect.height),
                            n(rect.width),
                            n(rect.height)
                        );
                    }
                    Op::Line {
                        x,
                        y,
                        to_x,
                        to_y,
                        width,
                        colour,
                    } => {
                        let _ = writeln!(
                            stream,
                            "{} RG {} w {} {} m {} {} l S",
                            rgb(*colour),
                            n(*width),
                            n(*x),
                            n(page.height - y),
                            n(*to_x),
                            n(page.height - to_y)
                        );
                    }
                }
                if stream_bytes.saturating_add(stream.len()) > MAX_OUTPUT_BYTES / 2 {
                    return Err(Error::Limit("50 MiB page streams"));
                }
            }
            stream_bytes += stream.len();
            streams.push(stream);
        }
        let mut writer = craft_pdf::classic::Writer::with_capacity(stream_bytes)?;
        let mut next = 3 + self.pages.len() as u32 * 2;
        let fonts = subset.write(&mut next, &mut writer)?;
        let mut kids = String::new();
        for (index, (page, stream)) in self.pages.iter().zip(streams).enumerate() {
            let id = 3 + index as u32 * 2;
            let content = id + 1;
            let _ = write!(kids, "{id} 0 R ");
            writer.stream(content, "", stream.as_bytes())?;
            writer.object(id,&format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << {fonts} >> >> /Contents {content} 0 R >>",n(page.width),n(page.height)))?;
        }
        writer.object(
            2,
            &format!(
                "<< /Type /Pages /Count {} /Kids [{kids}] >>",
                self.pages.len()
            ),
        )?;
        writer.object(1, "<< /Type /Catalog /Pages 2 0 R >>")?;
        let bytes = writer.finish(1, None)?;
        if bytes.len() > MAX_OUTPUT_BYTES {
            return Err(Error::Limit("100 MiB output"));
        }
        Ok(bytes)
    }
}
fn rgb([r, g, b]: Rgb) -> String {
    format!(
        "{} {} {}",
        n(f32::from(r) / 255.0),
        n(f32::from(g) / 255.0),
        n(f32::from(b) / 255.0)
    )
}
