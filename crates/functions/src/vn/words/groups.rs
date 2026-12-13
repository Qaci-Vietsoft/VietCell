//! Walking a number three digits at a time, and the words that name each group's magnitude.
//!
//! Vietnamese reads a number in groups of three like English does, but the group words do not
//! continue past "tỷ" with new words of their own: a thousand billion is "nghìn tỷ" and a
//! million billion is "triệu tỷ", the earlier words reused. So the table below is not a list
//! of separate names, it is that pattern written out far enough to cover every number a
//! spreadsheet can hold.

use super::irregular;

/// The magnitude word for each group, least significant first.
///
/// Seven entries covers every `u64`, so a non-zero group can never be left without a word --
/// which would read a number out as a smaller number, the worst way for this to fail.
const GROUP_WORDS: [&str; 7] = [
    "",         // units
    "nghìn",    // thousand
    "triệu",    // million
    "tỷ",       // billion
    "nghìn tỷ", // thousand billion
    "triệu tỷ", // million billion
    "tỷ tỷ",    // billion billion, past which no u64 reaches
];

/// Read a whole number.
///
/// A group with nothing in it is skipped along with its magnitude word, so a million reads as
/// "một triệu" and not "một triệu không nghìn không trăm".
pub fn read(value: u64) -> String {
    if value == 0 {
        return irregular::digit(0).to_string();
    }
    let mut groups: Vec<u16> = Vec::new();
    let mut rest = value;
    while rest > 0 {
        groups.push((rest % 1000) as u16);
        rest /= 1000;
    }
    let highest = groups.len().saturating_sub(1);
    let mut words: Vec<String> = Vec::with_capacity(groups.len() * 2);
    for (index, group) in groups.iter().copied().enumerate().rev() {
        if group == 0 {
            continue;
        }
        words.push(irregular::group(group, index == highest));
        match GROUP_WORDS.get(index).copied() {
            Some(word) if !word.is_empty() => words.push(word.to_string()),
            _ => {}
        }
    }
    words.join(" ")
}

/// How many groups a number occupies, which is what the magnitude limit is expressed against.
pub fn groups(value: u64) -> usize {
    let mut count = 0;
    let mut rest = value;
    while rest > 0 {
        count += 1;
        rest /= 1000;
    }
    count.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every magnitude word in conventional order, each exactly once: the failure this guards
    /// is a walker that skips a group or repeats a word, which reads the number out as a
    /// different number.
    #[test]
    fn a_billions_number_names_every_group_once_in_order() {
        // 3 tỷ, 204 triệu, 015 nghìn, 006
        let text = read(3_204_015_006);
        for word in ["tỷ", "triệu", "nghìn"] {
            assert_eq!(
                text.matches(word).count(),
                1,
                "{word} should appear once in {text}",
            );
        }
        let (billion, million, thousand) = (
            text.find("tỷ").unwrap_or_default(),
            text.find("triệu").unwrap_or_default(),
            text.find("nghìn").unwrap_or_default(),
        );
        assert!(
            billion < million && million < thousand,
            "the groups must read from the largest down: {text}",
        );
        assert_eq!(
            text,
            "ba tỷ hai trăm lẻ bốn triệu không trăm mười lăm nghìn không trăm lẻ sáu",
        );
    }

    /// An empty group takes its magnitude word with it, or every round number would be read
    /// with words for magnitudes it does not have.
    #[test]
    fn an_empty_group_is_skipped_along_with_its_word() {
        assert_eq!(read(1_000_000), "một triệu");
        assert!(
            !read(1_000_000).contains("nghìn"),
            "a million has no thousands to read",
        );
        assert_eq!(read(1_000_000_005), "một tỷ không trăm lẻ năm");
    }

    #[test]
    fn zero_is_read_rather_than_left_blank() {
        assert_eq!(read(0), "không");
    }

    /// Past "tỷ" the words are reused rather than invented, and no number a sheet can hold
    /// runs out of them.
    #[test]
    fn the_group_words_continue_past_a_billion_by_reusing_the_earlier_ones() {
        assert!(read(1_000_000_000_000).contains("nghìn tỷ"));
        assert!(read(1_000_000_000_000_000).contains("triệu tỷ"));
        let largest = read(u64::MAX);
        assert!(
            largest.contains("tỷ tỷ"),
            "the largest number a u64 holds must still name its magnitude: {largest}",
        );
    }

    #[test]
    fn the_group_count_follows_the_magnitude() {
        assert_eq!(groups(0), 1);
        assert_eq!(groups(999), 1);
        assert_eq!(groups(1_000), 2);
        assert_eq!(groups(1_000_000_000), 4);
    }
}
