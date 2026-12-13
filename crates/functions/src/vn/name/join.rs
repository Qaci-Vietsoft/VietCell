//! Putting a name back together.
//!
//! The parts go back in the order Vietnamese writes them: family, middle, given. The point of
//! this existing at all is the round trip -- a name must come back out of a split character for
//! character, because anything else means the split quietly changed somebody's name. Diacritics
//! and case are carried through untouched; nothing is normalised, corrected or title-cased.
//!
//! The one thing not preserved is spacing. Tokens are rejoined with one space each, so a name
//! entered with two spaces between tokens comes back with one. Spacing is not part of a name,
//! and keeping it would mean keeping a column's typing accidents forever.

use super::split::Parts;

/// Write the parts back out as a full name.
pub fn join(parts: &Parts) -> String {
    [parts.family.trim(), parts.middle.trim(), parts.given.trim()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::super::split::split;
    use super::*;

    /// The requirement's own scenario: diacritics and mixed case survive the round trip
    /// character for character.
    #[test]
    fn a_name_with_diacritics_and_mixed_case_round_trips_character_for_character() {
        for full in [
            "Nguyễn Văn An",
            "Tôn Thất Thuyết",
            "Nguyễn Thị Thu Hồng Minh",
            "Lê An",
            "An",
            "ĐẶNG tRẦN cÔN",
            "Trần Lệ Thuỷ",
        ] {
            let back = join(&split(full));
            assert_eq!(back, full, "{full} did not come back as it went in");
            assert_eq!(
                back.chars().collect::<Vec<_>>(),
                full.chars().collect::<Vec<_>>(),
                "{full} came back with different characters",
            );
        }
    }

    /// The decomposed spelling of a Vietnamese letter must survive too: `ờ` can be written as
    /// one character or as two, and a split that normalised one into the other would change
    /// the bytes of a name in a file.
    #[test]
    fn a_decomposed_spelling_is_not_quietly_recomposed() {
        let full = "Nguye\u{0303}n Va\u{0306}n An";
        let back = join(&split(full));
        assert_eq!(back, full, "the spelling of the letters was changed");
        assert!(
            back.contains('\u{0303}'),
            "the combining mark was dropped or folded away",
        );
    }

    #[test]
    fn a_name_with_a_missing_part_joins_without_a_doubled_space() {
        let parts = split("Lê An");
        let back = join(&parts);
        assert_eq!(back, "Lê An");
        assert!(
            !back.contains("  "),
            "an absent middle left a gap: {back:?}"
        );
    }

    #[test]
    fn repeated_spacing_comes_back_as_single_spacing() {
        assert_eq!(join(&split("Trần   Thị  Mai")), "Trần Thị Mai");
    }

    #[test]
    fn nothing_joins_to_nothing() {
        assert_eq!(join(&split("")), "");
    }
}
