//! The forms Vietnamese does not read digit by digit.
//!
//! Reading a three-digit group as "hundreds, tens, units" with one word per digit gets four
//! places wrong, and each of them is common enough that getting it wrong makes the result
//! useless on an invoice. The four rules are named here, each with the reading it produces, so
//! the documentation and the tests can both point at the same list.

/// A digit's own name, which is what every place uses when no rule below applies.
const DIGITS: [&str; 10] = [
    "không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín",
];

pub(crate) fn digit(value: u8) -> &'static str {
    DIGITS.get(usize::from(value)).copied().unwrap_or_default()
}

/// One irregular form: the rule it encodes, and the word that rule produces.
///
/// The name is not decoration. `docs/vietnamese-functions.md` documents these rules and a test
/// checks the documentation against this table, so a rule cannot be changed in one place only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub name: &'static str,
    pub word: &'static str,
}

/// A ten is "mười", not "một mươi": the tens digit one contracts with the tens word.
pub const TENS_CONTRACTION: Rule = Rule {
    name: "tens contraction",
    word: "mười",
};

/// One in the units place of a ten is "mốt", not "một": 21 is "hai mươi mốt".
pub const UNIT_AFTER_TEN: Rule = Rule {
    name: "unit after a ten",
    word: "mốt",
};

/// Five after any ten is "lăm", not "năm": 15 is "mười lăm" and 25 "hai mươi lăm".
pub const FIVE_AFTER_TEN: Rule = Rule {
    name: "five after a ten",
    word: "lăm",
};

/// A lone unit with no tens takes a filler so the hundreds and the unit are not read together:
/// 105 is "một trăm lẻ năm", never "một trăm năm". Vietnamese uses "lẻ" or "linh"; VietCell
/// reads "lẻ", and the documentation says so.
pub const ZERO_TENS_FILLER: Rule = Rule {
    name: "zero-tens filler",
    word: "lẻ",
};

/// Every irregular rule, which is the list the documentation must match.
pub const RULES: [Rule; 4] = [
    TENS_CONTRACTION,
    UNIT_AFTER_TEN,
    FIVE_AFTER_TEN,
    ZERO_TENS_FILLER,
];

const HUNDRED: &str = "trăm";
const TEN: &str = "mươi";

/// Read one three-digit group.
///
/// `leading` is true for the most significant group that has anything in it. Only that group
/// may omit its hundreds: every later group reads a zero hundreds as "không trăm", because
/// dropping it would make "một nghìn lẻ năm" and "một nghìn năm" sound alike.
pub fn group(value: u16, leading: bool) -> String {
    let hundreds = (value / 100) as u8;
    let tens = ((value / 10) % 10) as u8;
    let units = (value % 10) as u8;
    let mut words: Vec<&str> = Vec::with_capacity(4);

    let read_hundreds = hundreds > 0 || !leading;
    if read_hundreds {
        words.push(digit(hundreds));
        words.push(HUNDRED);
    }

    match tens {
        0 => {
            // The filler only separates something from the unit; a group that starts at the
            // unit has nothing to separate it from.
            if units > 0 && read_hundreds {
                words.push(ZERO_TENS_FILLER.word);
            }
        }
        1 => words.push(TENS_CONTRACTION.word),
        _ => {
            words.push(digit(tens));
            words.push(TEN);
        }
    }

    match (tens, units) {
        (_, 0) => {}
        (t, 1) if t >= 2 => words.push(UNIT_AFTER_TEN.word),
        (t, 5) if t >= 1 => words.push(FIVE_AFTER_TEN.word),
        (_, u) => words.push(digit(u)),
    }

    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three readings the requirement names, one for each unit rule.
    #[test]
    fn the_numbers_the_requirement_names_read_conventionally() {
        assert_eq!(group(21, true), "hai mươi mốt", "one after a ten is mốt");
        assert_eq!(group(15, true), "mười lăm", "ten contracts and five is lăm");
        assert_eq!(group(105, true), "một trăm lẻ năm", "a lone unit takes lẻ");
    }

    /// Five is "lăm" after a plain ten as well as after a larger ten, and one is "một" in the
    /// teens -- "mười một", never "mười mốt".
    #[test]
    fn the_unit_rules_apply_to_the_tens_they_belong_to_and_not_beyond() {
        assert_eq!(group(25, true), "hai mươi lăm");
        assert_eq!(
            group(11, true),
            "mười một",
            "mốt belongs to twenty and above"
        );
        assert_eq!(group(5, true), "năm", "a bare five is not lăm");
        assert_eq!(group(1, true), "một", "a bare one is not mốt");
    }

    #[test]
    fn a_ten_is_read_as_one_word_and_a_round_ten_has_no_unit() {
        assert_eq!(group(10, true), "mười");
        assert_eq!(group(20, true), "hai mươi");
        assert_eq!(group(100, true), "một trăm");
    }

    /// The reason the hundreds of a later group is read even when it is zero: without it the
    /// two readings below would be the same words.
    #[test]
    fn a_later_group_reads_its_zero_hundreds_so_two_different_numbers_do_not_sound_alike() {
        let five = group(5, false);
        let fifty = group(50, false);
        assert_eq!(five, "không trăm lẻ năm");
        assert_eq!(fifty, "không trăm năm mươi");
        assert_ne!(five, fifty);
        assert_eq!(group(5, true), "năm", "the leading group omits it");
    }

    #[test]
    fn every_digit_has_a_name_and_nothing_outside_the_digits_does() {
        for value in 0..=9u8 {
            assert!(!digit(value).is_empty(), "{value} has no name");
        }
        assert!(digit(10).is_empty(), "there is no tenth digit to name");
    }
}
