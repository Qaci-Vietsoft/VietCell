use std::fmt;

pub const MAX_NAME_CHARS: usize = 31;
const RESERVED: &[char] = &[':', '\\', '/', '?', '*', '[', ']'];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameError {
    Empty,
    TooLong { count: usize, limit: usize },
    Reserved { character: char },
    EdgeApostrophe,
    Duplicate { name: String },
}
impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("A sheet name cannot be empty"),
            Self::TooLong { count, limit } => {
                write!(f, "Sheet name has {count} characters; the limit is {limit}")
            }
            Self::Reserved { character } => {
                write!(f, "Sheet name contains reserved character {character}")
            }
            Self::EdgeApostrophe => {
                f.write_str("A sheet name cannot start or end with an apostrophe")
            }
            Self::Duplicate { name } => write!(f, "A sheet named {name} already exists"),
        }
    }
}
impl std::error::Error for NameError {}

pub fn validate(name: &str) -> Result<(), NameError> {
    if name.trim().is_empty() {
        return Err(NameError::Empty);
    }
    let count = name.chars().count();
    if count > MAX_NAME_CHARS {
        return Err(NameError::TooLong {
            count,
            limit: MAX_NAME_CHARS,
        });
    }
    if let Some(character) = name
        .chars()
        .find(|c| RESERVED.contains(c) || c.is_control())
    {
        return Err(NameError::Reserved { character });
    }
    if name.starts_with('\'') || name.ends_with('\'') {
        return Err(NameError::EdgeApostrophe);
    }
    Ok(())
}

pub fn equal(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}
