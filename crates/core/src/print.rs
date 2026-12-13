// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ArtCraft Team and the GridCraft contributors
// Settings adapted from GridCraft model/src/features/print.rs at
// 0f2589bfef85b5a6abb4feef6ec3ce2831215e40. Permission: third_party/gridcraft/LICENSE-MIT.
//! Shared print vocabulary lets model and byte codecs agree without a same-layer dependency.
use crate::addr::RangeAddr;
use serde::{Deserialize, Serialize};
pub const MIN_PRINT_SCALE: u16 = 10;
pub const MAX_PRINT_SCALE: u16 = 400;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageOrder {
    #[default]
    DownThenOver,
    OverThenDown,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrintComments {
    #[default]
    None,
    End,
    AsShown,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrintErrors {
    #[default]
    Displayed,
    Blank,
    Dash,
    NotAvailable,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrintSettings {
    pub paper: String,
    pub orientation: Orientation,
    /// Left, right, top, bottom, header and footer margins, in inches.
    pub margins: [f32; 6],
    pub areas: Vec<RangeAddr>,
    pub title_rows: Option<(u32, u32)>,
    pub title_columns: Option<(u32, u32)>,
    pub scale_percent: u16,
    pub fit_to: Option<(u16, u16)>,
    pub gridlines: bool,
    pub headings: bool,
    pub black_and_white: bool,
    pub draft: bool,
    pub center_h: bool,
    pub center_v: bool,
    /// Left, centre and right sections. Fields use the documented &P, &N, &D, &T, &F, &A, &Z syntax.
    pub header: [String; 3],
    pub footer: [String; 3],
    /// Break before the numbered row/column. Vectors are sorted and deduplicated by commands.
    pub row_breaks: Vec<u32>,
    pub column_breaks: Vec<u32>,
    pub page_order: PageOrder,
    pub first_page_number: u32,
    pub quality_dpi: u16,
    pub comments: PrintComments,
    pub errors: PrintErrors,
}
impl Default for PrintSettings {
    fn default() -> Self {
        Self::with_paper("A4")
    }
}
impl PrintSettings {
    /// New-workbook commands supply this value from the active locale definition.
    pub fn with_paper(paper: &str) -> Self {
        Self {
            paper: paper.to_owned(),
            orientation: Orientation::Portrait,
            margins: [0.7, 0.7, 0.75, 0.75, 0.3, 0.3],
            areas: Vec::new(),
            title_rows: None,
            title_columns: None,
            scale_percent: 100,
            fit_to: None,
            gridlines: false,
            headings: false,
            black_and_white: false,
            draft: false,
            center_h: false,
            center_v: false,
            header: Default::default(),
            footer: Default::default(),
            row_breaks: Vec::new(),
            column_breaks: Vec::new(),
            page_order: PageOrder::DownThenOver,
            first_page_number: 1,
            quality_dpi: 600,
            comments: PrintComments::None,
            errors: PrintErrors::Displayed,
        }
    }
    pub fn estimated_bytes(&self) -> usize {
        self.paper.len()
            + self
                .header
                .iter()
                .chain(&self.footer)
                .map(String::len)
                .sum::<usize>()
            + self.areas.len() * std::mem::size_of::<RangeAddr>()
            + (self.row_breaks.len() + self.column_breaks.len()) * std::mem::size_of::<u32>()
    }
}
