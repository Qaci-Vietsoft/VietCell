//! Fallible data reservations and an explicit workbook-content quota. This does not cap process
//! memory or promise survival if the operating system kills the process under memory pressure.
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocationBudget {
    pub cells: usize,
    pub content_bytes: usize,
}
impl Default for AllocationBudget {
    fn default() -> Self {
        Self {
            cells: 5_000_000,
            content_bytes: 1024 * 1024 * 1024,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageError {
    OutOfMemory { operation: &'static str },
    InvalidNumber,
}
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfMemory { operation } => {
                write!(f, "insufficient storage budget or memory for {operation}")
            }
            Self::InvalidNumber => f.write_str("cell numbers must be finite"),
        }
    }
}
impl std::error::Error for StorageError {}

pub(crate) fn reserve<T>(
    items: &mut Vec<T>,
    additional: usize,
    operation: &'static str,
) -> Result<(), StorageError> {
    items
        .try_reserve(additional)
        .map_err(|_| StorageError::OutOfMemory { operation })
}
pub(crate) fn clone_text(text: &str) -> Result<String, StorageError> {
    let mut copy = String::new();
    copy.try_reserve(text.len())
        .map_err(|_| StorageError::OutOfMemory {
            operation: "copy cell text",
        })?;
    copy.push_str(text);
    Ok(copy)
}
