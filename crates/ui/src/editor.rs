use vietcell_core::value::Value;
use vietcell_model::cells::{Cell, CellContent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Bar,
    Cell,
}
#[derive(Default)]
pub struct Editor {
    pub draft: String,
    pub surface: Option<Surface>,
    pub request_focus: bool,
    pub dirty: bool,
    pub caret: Option<usize>,
    pub point_ref_span: Option<(usize, usize)>,
}
impl Editor {
    pub fn is_formula_pointing(&self) -> bool {
        self.surface.is_some() && self.draft.trim_start().starts_with('=')
    }
    pub fn reset_pointing(&mut self) {
        self.caret = None;
        self.point_ref_span = None;
    }
    pub fn insert_or_replace_ref(&mut self, range_a1: &str) {
        if let Some((start, end)) = self.point_ref_span
            && start <= end
            && end <= self.draft.len()
            && self.draft.is_char_boundary(start)
            && self.draft.is_char_boundary(end)
        {
            self.draft.replace_range(start..end, range_a1);
            let new_end = start + range_a1.len();
            self.point_ref_span = Some((start, new_end));
            self.caret = Some(new_end);
        } else {
            let mut ins = self
                .caret
                .filter(|&i| i <= self.draft.len() && self.draft.is_char_boundary(i))
                .unwrap_or(self.draft.len());
            if ins == self.draft.len() && self.draft.ends_with("()") {
                ins = self.draft.len().saturating_sub(1);
            }
            self.draft.insert_str(ins, range_a1);
            let new_end = ins + range_a1.len();
            self.point_ref_span = Some((ins, new_end));
            self.caret = Some(new_end);
        }
        self.dirty = true;
        self.request_focus = true;
    }
}
pub const BAR_ID: &str = "formula-bar";
pub const CELL_ID: &str = "cell-editor";
pub fn value_text(value: &Value) -> String {
    match value {
        Value::Blank => String::new(),
        Value::Number(n) => n.to_string().replace('.', ","),
        Value::Text(s) => s.clone(),
        Value::Logical(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
        Value::Error(e) => e.to_string(),
    }
}
pub fn input_text(cell: &Cell) -> String {
    match &cell.content {
        CellContent::Formula { source, .. } => format!("={source}"),
        CellContent::Value(Value::Text(s)) => format!("'{s}"),
        CellContent::Value(v) => value_text(v),
        CellContent::Spill { value, .. } => value_text(value),
    }
}
