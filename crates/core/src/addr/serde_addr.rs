//! Persistence uses checked interchange notation rather than deserializing private coordinates.
use super::{CellAddr, RangeAddr, Span};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

macro_rules! checked_address {
    ($address:ty) => {
        impl Serialize for $address {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.to_a1())
            }
        }
        impl<'de> Deserialize<'de> for $address {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = String::deserialize(deserializer)?;
                Self::parse_a1(&text).map_err(serde::de::Error::custom)
            }
        }
    };
}
checked_address!(CellAddr);
impl Serialize for RangeAddr {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let kind = match self.span() {
            Span::Cells => 0u8,
            Span::WholeColumns => 1,
            Span::WholeRows => 2,
        };
        (self.first(), self.second(), kind).serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for RangeAddr {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (first, second, kind) = <(CellAddr, CellAddr, u8)>::deserialize(deserializer)?;
        let range = match kind {
            0 => Ok(Self::new(first, second)),
            1 => Self::columns(
                first.column(),
                second.column(),
                first.column_anchor(),
                second.column_anchor(),
            ),
            2 => Self::rows(
                first.row(),
                second.row(),
                first.row_anchor(),
                second.row_anchor(),
            ),
            _ => return Err(serde::de::Error::custom("invalid range span")),
        }
        .map_err(serde::de::Error::custom)?;
        if range.first() != first || range.second() != second {
            return Err(serde::de::Error::custom(
                "range bounds or anchors are inconsistent",
            ));
        }
        Ok(range)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn serialized_addresses_keep_anchors_and_reject_out_of_grid_data() {
        for text in ["A1", "$XFD$1048576", "B$9"] {
            let address = CellAddr::parse_a1(text).unwrap();
            let json = serde_json::to_string(&address).unwrap();
            assert_eq!(serde_json::from_str::<CellAddr>(&json).unwrap(), address);
        }
        for text in ["A0", "XFE1", "A1048577", "../outside", "A1:B2"] {
            assert!(serde_json::from_value::<CellAddr>(serde_json::json!(text)).is_err());
        }
        for text in ["$A1:A$1", "$B:$D", "3:$9", "A1:Z9"] {
            let range = RangeAddr::parse_a1(text).unwrap();
            let json = serde_json::to_string(&range).unwrap();
            assert_eq!(serde_json::from_str::<RangeAddr>(&json).unwrap(), range);
        }
        assert!(serde_json::from_str::<RangeAddr>(r#"["B1","D9",1]"#).is_err());
    }
}
