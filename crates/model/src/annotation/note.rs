//! Cell annotations are data, independent of cell contents and calculation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    pub author: String,
    pub text: String,
    pub visible: bool,
    pub box_geometry: NoteBox,
}

impl Note {
    pub fn estimated_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            .saturating_add(self.author.len())
            .saturating_add(self.text.len())
    }
}

/// Corners are relative to the annotated cell, so copying retains placement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteCorner {
    pub col: i32,
    pub col_px: u32,
    pub row: i32,
    pub row_px: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteBox {
    pub from: NoteCorner,
    pub to: NoteCorner,
    pub width_px: u32,
    pub height_px: u32,
}

impl Default for NoteBox {
    fn default() -> Self {
        Self {
            from: NoteCorner {
                col: 1,
                col_px: 15,
                row: 0,
                row_px: 2,
            },
            to: NoteCorner {
                col: 3,
                col_px: 15,
                row: 4,
                row_px: 2,
            },
            width_px: 128,
            height_px: 80,
        }
    }
}
