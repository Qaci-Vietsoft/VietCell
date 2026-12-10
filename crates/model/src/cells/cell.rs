use super::alloc::{StorageError, clone_text};
use vietcell_core::value::Value;

pub use vietcell_core::style::StyleId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellAttributes {
    pub note: Option<u64>,
    pub comment: Option<u64>,
    pub hyperlink: Option<u64>,
    pub validation: Option<u32>,
    pub rich_text: Option<u32>,
    pub checkbox: bool,
}
impl CellAttributes {
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CellContent {
    Value(Value),
    Spill {
        anchor: vietcell_core::addr::CellAddr,
        value: Value,
    },
    Formula {
        source: String,
        cached: Value,
        dirty: bool,
    },
}
impl Default for CellContent {
    fn default() -> Self {
        Self::Value(Value::Blank)
    }
}
impl CellContent {
    pub fn value(&self) -> &Value {
        match self {
            Self::Value(value)
            | Self::Spill { value, .. }
            | Self::Formula { cached: value, .. } => value,
        }
    }
    fn dynamic_bytes(&self) -> usize {
        let value = match self.value() {
            Value::Text(text) => text.len(),
            _ => 0,
        };
        value.saturating_add(match self {
            Self::Formula { source, .. } => source.len(),
            _ => 0,
        })
    }
    fn try_clone(&self) -> Result<Self, StorageError> {
        fn value(v: &Value) -> Result<Value, StorageError> {
            Ok(match v {
                Value::Blank => Value::Blank,
                Value::Number(n) => Value::Number(*n),
                Value::Logical(b) => Value::Logical(*b),
                Value::Error(e) => Value::Error(*e),
                Value::Text(text) => Value::Text(clone_text(text)?),
            })
        }
        Ok(match self {
            Self::Value(v) => Self::Value(value(v)?),
            Self::Spill { anchor, value: v } => Self::Spill {
                anchor: *anchor,
                value: value(v)?,
            },
            Self::Formula {
                source,
                cached,
                dirty,
            } => Self::Formula {
                source: clone_text(source)?,
                cached: value(cached)?,
                dirty: *dirty,
            },
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    pub content: CellContent,
    pub style: StyleId,
    pub attributes: Option<CellAttributes>,
}

pub static BLANK_CELL: Cell = Cell {
    content: CellContent::Value(Value::Blank),
    style: StyleId(0),
    attributes: None,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearKind {
    Contents,
    Formats,
    Attributes,
    All,
}

impl Cell {
    pub fn value(value: Value) -> Self {
        Self {
            content: CellContent::Value(value),
            ..Self::default()
        }
    }
    pub fn cached_value(&self) -> &Value {
        self.content.value()
    }
    pub fn is_blank_value(&self) -> bool {
        matches!(self.cached_value(), Value::Blank)
    }
    pub fn is_empty(&self) -> bool {
        matches!(self.content, CellContent::Value(Value::Blank))
            && self.style.0 == 0
            && self.attributes.is_none_or(CellAttributes::is_empty)
    }
    pub fn estimated_bytes(&self) -> usize {
        std::mem::size_of::<Self>().saturating_add(self.content.dynamic_bytes())
    }
    pub fn validate(&self) -> Result<(), StorageError> {
        if let Value::Number(n) = self.cached_value()
            && !n.is_finite()
        {
            return Err(StorageError::InvalidNumber);
        }
        Ok(())
    }
    pub fn try_clone(&self) -> Result<Self, StorageError> {
        Ok(Self {
            content: self.content.try_clone()?,
            style: self.style,
            attributes: self.attributes,
        })
    }
    pub fn cleared(&self, kind: ClearKind) -> Result<Self, StorageError> {
        match kind {
            ClearKind::All => Ok(Self::default()),
            ClearKind::Contents => Ok(Self {
                content: CellContent::default(),
                style: self.style,
                attributes: self.attributes,
            }),
            ClearKind::Formats => Ok(Self {
                style: StyleId(0),
                ..self.try_clone()?
            }),
            ClearKind::Attributes => Ok(Self {
                attributes: None,
                ..self.try_clone()?
            }),
        }
    }
}
