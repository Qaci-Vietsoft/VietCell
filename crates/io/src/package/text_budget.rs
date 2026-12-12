//! Preflight text fan-out before a dense reader clones shared strings or formulas.
use crate::{Error, MAX_CELLS};
use quick_xml::events::{BytesStart, Event};
use std::collections::BTreeMap;
use vietcell_core::addr::{CellAddr, MAX_ROW, RangeAddr};

pub const MAX_IMPORTED_TEXT_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_CELL_CHARACTERS: usize = 32767;
pub const MAX_ATTRIBUTE_CHARACTERS: usize = 32767;
pub const MAX_FORMULA_CHARACTERS: usize = 8192;
pub const MAX_XML_ATTRIBUTES: usize = 128;
fn limit() -> Error {
    Error::Limit("64 MiB expanded imported text")
}
fn bad(error: impl std::fmt::Display) -> Error {
    Error::Corrupt(error.to_string())
}
fn add(total: &mut u64, bytes: u64) -> Result<(), Error> {
    *total = total.checked_add(bytes).ok_or_else(limit)?;
    if *total > MAX_IMPORTED_TEXT_BYTES {
        return Err(limit());
    }
    Ok(())
}
#[derive(Default)]
struct Tally {
    bytes: u64,
    characters: usize,
}
impl Tally {
    fn push(&mut self, text: &str, max: usize) -> Result<(), Error> {
        let count = text.chars().take(max + 1).count();
        self.characters = self.characters.saturating_add(count);
        if self.characters > max {
            return Err(Error::Limit(if max == MAX_FORMULA_CHARACTERS {
                "8192 formula characters"
            } else {
                "32767 cell text characters"
            }));
        }
        self.bytes = self
            .bytes
            .checked_add(text.len() as u64)
            .ok_or_else(limit)?;
        Ok(())
    }
}
#[derive(Default)]
pub(super) struct TextBudget {
    strings: Vec<u64>,
    uses: BTreeMap<usize, u64>,
    direct: u64,
    total_cells: usize,
}
impl TextBudget {
    pub fn validate(&self) -> Result<(), Error> {
        let mut total = self.direct;
        for (index, count) in &self.uses {
            let bytes = self
                .strings
                .get(*index)
                .ok_or_else(|| bad("invalid shared string index"))?;
            add(&mut total, bytes.checked_mul(*count).ok_or_else(limit)?)?;
        }
        Ok(())
    }
}
struct Formula {
    tally: Tally,
    shared: Option<usize>,
    copies: u64,
}
#[derive(Default)]
struct Group {
    bytes: u64,
    copies: u64,
    uses: u64,
}
#[derive(Default)]
pub(super) struct PartBudget {
    root: String,
    item: Option<Tally>,
    inline: Option<Tally>,
    value: Option<(bool, String, Tally)>,
    formula: Option<Formula>,
    shared_cell: bool,
    in_cell: bool,
    in_text: bool,
    groups: BTreeMap<usize, Group>,
    row: u32,
    column: u32,
    in_row: bool,
    in_sheet_data: bool,
    bounds: Option<(u32, u32, u32, u32)>,
}
impl PartBudget {
    pub fn event(&mut self, event: &Event<'_>, all: &mut TextBudget) -> Result<(), Error> {
        match event {
            Event::Start(tag) => self.start(tag, all)?,
            Event::Empty(tag) => {
                self.start(tag, all)?;
                self.end(tag.local_name().as_ref(), all)?;
            }
            Event::End(tag) => self.end(tag.local_name().as_ref(), all)?,
            Event::Text(text) => {
                self.text(&quick_xml::escape::unescape(text.as_ref()).map_err(bad)?)?
            }
            Event::CData(text) => self.text(text.as_ref())?,
            Event::GeneralRef(reference) => {
                let escaped = format!("&{};", reference.as_ref());
                self.text(&quick_xml::escape::unescape(&escaped).map_err(bad)?)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn start(&mut self, tag: &BytesStart<'_>, all: &mut TextBudget) -> Result<(), Error> {
        let local = tag.local_name();
        let name = local.as_ref();
        if self.in_text || self.value.is_some() || self.formula.is_some() {
            return Err(bad("nested element inside cell text or formula"));
        }
        if self.root.is_empty() {
            self.root = name.to_owned();
        }
        let mut attributes = BTreeMap::new();
        for (index, attribute) in tag.attributes().with_checks(true).enumerate() {
            if index >= MAX_XML_ATTRIBUTES {
                return Err(Error::Limit("128 XML attributes per element"));
            }
            let attribute = attribute.map_err(bad)?;
            let value = quick_xml::escape::unescape(attribute.value.as_ref()).map_err(bad)?;
            if value.chars().take(MAX_ATTRIBUTE_CHARACTERS + 1).count() > MAX_ATTRIBUTE_CHARACTERS {
                return Err(Error::Limit("32767 XML attribute characters"));
            }
            if self.root == "workbook"
                && name == "sheet"
                && attribute.key.local_name().as_ref() == "name"
                && value.chars().take(256).count() > 255
            {
                return Err(Error::Limit("255 imported sheet name characters"));
            }
            if self.root == "styleSheet"
                && name == "name"
                && attribute.key.local_name().as_ref() == "val"
                && value.chars().take(256).count() > 255
            {
                return Err(Error::Limit("255 font name characters"));
            }
            if self.root == "styleSheet"
                && name == "numFmt"
                && attribute.key.local_name().as_ref() == "formatCode"
                && value.chars().take(MAX_FORMULA_CHARACTERS + 1).count() > MAX_FORMULA_CHARACTERS
            {
                return Err(Error::Limit("8192 number-format characters"));
            }
            // Match the raw unqualified attributes the dense reader consumes. A foreign
            // prefix such as x:t must not shadow t and bypass shared-text accounting.
            attributes.insert(attribute.key.as_ref().to_owned(), value.into_owned());
        }
        if self.root == "sst" && name == "si" {
            if self.item.is_some() {
                return Err(bad("nested shared string"));
            }
            self.item = Some(Tally::default());
        }
        if self.root == "worksheet" {
            if name == "sheetData" {
                self.in_sheet_data = true;
            }
            match name {
                "row" if self.in_sheet_data => {
                    if self.in_row {
                        return Err(bad("nested worksheet row"));
                    }
                    self.in_row = true;
                    self.row = attributes
                        .get("r")
                        .map(|r| r.parse::<u32>())
                        .transpose()
                        .map_err(bad)?
                        .unwrap_or(self.row.max(1));
                    if !(1..=MAX_ROW).contains(&self.row) {
                        return Err(bad("worksheet row outside supported bounds"));
                    }
                    self.column = 1;
                }
                "c" if self.in_sheet_data => {
                    if self.in_cell {
                        return Err(bad("nested worksheet cell"));
                    }
                    self.in_cell = true;
                    all.total_cells = all
                        .total_cells
                        .checked_add(1)
                        .ok_or(Error::Limit("stored cell count"))?;
                    if all.total_cells > MAX_CELLS {
                        return Err(Error::Limit("2000000 stored cells per workbook"));
                    }
                    self.shared_cell = attributes.get("t").is_some_and(|t| t == "s");
                    let address = attributes
                        .get("r")
                        .map(|r| r.parse::<CellAddr>())
                        .transpose()
                        .map_err(bad)?
                        .map(Ok)
                        .unwrap_or_else(|| CellAddr::new(self.row.max(1), self.column.max(1)))
                        .map_err(bad)?;
                    self.column = address
                        .column()
                        .checked_add(1)
                        .ok_or_else(|| bad("worksheet column overflow"))?;
                    let (row, col) = (address.row(), address.column());
                    let (top, left, bottom, right) = self.bounds.unwrap_or((row, col, row, col));
                    let bound = (top.min(row), left.min(col), bottom.max(row), right.max(col));
                    if u64::from(bound.2 - bound.0 + 1) * u64::from(bound.3 - bound.1 + 1)
                        > MAX_CELLS as u64
                    {
                        return Err(Error::Limit("2000000 cells in dense import rectangle"));
                    }
                    self.bounds = Some(bound);
                }
                "is" if self.in_cell => self.inline = Some(Tally::default()),
                "v" if self.in_cell => {
                    self.value = Some((self.shared_cell, String::new(), Tally::default()))
                }
                "f" if self.in_cell => {
                    let kind = attributes.get("t").map(String::as_str).unwrap_or_default();
                    let shared = if kind == "shared" {
                        Some(
                            attributes
                                .get("si")
                                .ok_or_else(|| bad("shared formula has no index"))?
                                .parse::<usize>()
                                .map_err(bad)?,
                        )
                    } else {
                        None
                    };
                    let copies = if matches!(kind, "shared" | "array") {
                        attributes
                            .get("ref")
                            .map(|s| {
                                s.parse::<RangeAddr>()
                                    .map(|r| u64::from(r.row_count()) * u64::from(r.column_count()))
                            })
                            .transpose()
                            .map_err(bad)?
                            .unwrap_or(1)
                    } else {
                        1
                    };
                    if copies > MAX_CELLS as u64 {
                        return Err(Error::Limit("2000000 cells in a formula range"));
                    }
                    self.formula = Some(Formula {
                        tally: Tally::default(),
                        shared,
                        copies,
                    });
                }
                _ => {}
            }
        }
        if name == "t" && (self.item.is_some() || self.inline.is_some()) {
            self.in_text = true;
        }
        Ok(())
    }
    fn text(&mut self, text: &str) -> Result<(), Error> {
        if let Some(formula) = self.formula.as_mut() {
            formula.tally.push(text, MAX_FORMULA_CHARACTERS)?;
        } else if let Some((shared, index, tally)) = self.value.as_mut() {
            if *shared {
                if index.len().saturating_add(text.len()) > 32 {
                    return Err(bad("invalid shared string index"));
                }
                index.push_str(text);
            } else {
                tally.push(text, MAX_CELL_CHARACTERS)?;
            }
        } else if self.in_text {
            if let Some(item) = self.item.as_mut() {
                item.push(text, MAX_CELL_CHARACTERS)?;
            }
            if let Some(inline) = self.inline.as_mut() {
                inline.push(text, MAX_CELL_CHARACTERS)?;
            }
        }
        Ok(())
    }
    fn end(&mut self, name: &str, all: &mut TextBudget) -> Result<(), Error> {
        match name {
            "t" => self.in_text = false,
            "si" => {
                if let Some(item) = self.item.take() {
                    if all.strings.len() >= MAX_CELLS {
                        return Err(Error::Limit("2000000 shared strings"));
                    }
                    all.strings.push(item.bytes);
                }
            }
            "is" => {
                if let Some(inline) = self.inline.take() {
                    add(&mut all.direct, inline.bytes)?;
                }
            }
            "v" => {
                if let Some((shared, index, tally)) = self.value.take() {
                    if shared && !index.trim().is_empty() {
                        let index = index.trim().parse::<usize>().map_err(bad)?;
                        let count = all.uses.entry(index).or_default();
                        *count = count.checked_add(1).ok_or_else(limit)?;
                    } else {
                        add(&mut all.direct, tally.bytes)?;
                    }
                }
            }
            "f" => {
                if let Some(formula) = self.formula.take() {
                    if let Some(shared) = formula.shared {
                        let group = self.groups.entry(shared).or_default();
                        group.bytes = group.bytes.max(formula.tally.bytes);
                        group.copies = group.copies.max(formula.copies);
                        group.uses = group.uses.checked_add(1).ok_or_else(limit)?;
                        let projected = group
                            .bytes
                            .checked_mul(group.copies.max(group.uses))
                            .and_then(|n| n.checked_mul(6))
                            .ok_or_else(limit)?;
                        if projected > MAX_IMPORTED_TEXT_BYTES {
                            return Err(limit());
                        }
                    } else {
                        add(
                            &mut all.direct,
                            formula
                                .tally
                                .bytes
                                .checked_mul(formula.copies)
                                .ok_or_else(limit)?,
                        )?;
                    }
                }
            }
            "c" => {
                self.shared_cell = false;
                self.in_cell = false;
            }
            "row" if self.root == "worksheet" => {
                self.in_row = false;
                self.row = self.row.saturating_add(1);
                self.column = 1;
            }
            "sheetData" => self.in_sheet_data = false,
            _ => {}
        }
        Ok(())
    }
    pub fn finish(self, all: &mut TextBudget) -> Result<(), Error> {
        for group in self.groups.values() {
            // Address translation can lengthen a shared formula. Reserve six source bytes
            // per byte per destination, covering A1 -> XFD1048576 expansion conservatively.
            let bytes = group
                .bytes
                .checked_mul(group.copies.max(group.uses))
                .and_then(|n| n.checked_mul(6))
                .ok_or_else(limit)?;
            add(&mut all.direct, bytes)?;
        }
        Ok(())
    }
}
