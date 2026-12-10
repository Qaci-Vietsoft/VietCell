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
