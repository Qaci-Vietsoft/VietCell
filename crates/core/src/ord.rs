//! Comparing values, including across kinds, and ordering text under a locale's collation.
//!
//! Two separate questions, deliberately kept apart.
//!
//! **Equality** is case-insensitive: `Đà Nẵng` equals `đà nẵng`. It is *not* diacritic-
//! insensitive — `Đà Nẵng` and `Da Nang` are different places, and a lookup that conflated them
//! would be wrong in a way no user asked for.
//!
//! **Ordering** needs the locale's collation, because code-point order is wrong for Vietnamese
//! in a way that is easy to see: `Đ` is U+0110, which sits after `Z`, so sorting by code point
//! files `Đà Nẵng` after `Vũng Tàu`. Vietnamese alphabetical order puts `Đ` immediately after
//! `D`. [`Collation`] is the plug: [`VietnameseCollation`] implements vi-VN, and
//! [`CodePointCollation`] is the fallback for a locale VietCell has no table for — which it
//! reports as such rather than presenting as correct.
//!
//! # How Vietnamese ordering works here
//!
//! Three levels, compared in turn, which is how a Vietnamese dictionary orders:
//!
//! 1. **Letter.** The 29 letters of the alphabet, with `ă` and `â` as letters in their own right
//!    after `a`, and `đ` after `d`. Not accents on `a` and `d`.
//! 2. **Tone.** Within one letter: ngang, huyền, hỏi, ngã, sắc, nặng — so `a` < `à` < `ả` < `ã`
//!    < `á` < `ạ`. This is dictionary order, not code-point order, which would interleave them
//!    arbitrarily.
//! 3. **Case.** Lower before upper, so case decides nothing until the letters and tones agree.
//!
//! `f`, `j`, `w` and `z` are not in the Vietnamese alphabet but do appear in Vietnamese text.
//! They are placed where the Latin alphabet puts them relative to their neighbours — `f` between
//! `ê` and `g`, and so on. That is a choice, recorded here because the alphabet itself does not
//! make it.
//!
//! # Two characteristics worth stating
//!
//! Weighing a character scans the alphabet, so ordering a string is linear in its length times
//! the size of the table. That is fine for cell text and has not been optimised, because
//! optimising it before a sort has been measured would be guessing at which part is slow. If
//! sorting a large column ever shows up, the fix is an index built once rather than a scan per
//! character.
//!
//!
//! The table holds precomposed characters: `ồ` as U+1ED3, not `o` followed by two combining
//! marks. Decomposed text therefore sorts as unknown characters rather than as the letters it
//! represents. Normalising it needs a Unicode normalisation table, which is a dependency this
//! layer has no reason to carry; it belongs with the locale data. Until then this is a gap, not
//! a silent approximation — [`VietnameseCollation::handles`] answers whether a string is in the
//! table at all.

use core::cmp::Ordering;

use crate::value::{CellError, Value};

/// How a locale orders text.
///
/// Equality is separate from ordering because they answer different questions: two strings can
/// be equal for a lookup while a sort still has to decide which comes first.
pub trait Collation {
    /// Order two strings, with letter case **not** significant.
    ///
    /// Ignoring case here is not a simplification, it is a consistency requirement. Equality is
    /// case-insensitive because the specification says so, and if ordering disagreed then a
    /// binary search over a sorted range could step past a row that `=` would have matched. So
    /// the default ordering and equality are the same relation, and a stable sort leaves
    /// case-only differences in the order they arrived.
    fn text_order(&self, a: &str, b: &str) -> Ordering;

    /// Order two strings with letter case significant, for an operation that asks for it.
    ///
    /// Separate and named, so choosing it is deliberate. Using this to sort a range that is
    /// then searched with [`Collation::text_equal`] is the mistake the split exists to make
    /// visible.
    fn text_order_case_sensitive(&self, a: &str, b: &str) -> Ordering;

    /// Whether two strings are equal for a formula's `=` and for a lookup: the same text apart
    /// from letter case.
    fn text_equal(&self, a: &str, b: &str) -> bool;

    /// A stable identifier for this collation, for reporting which one was used.
    fn id(&self) -> &'static str;
}

/// Ordering by Unicode code point.
///
/// The fallback for a locale with no table. Correct for ASCII and wrong for Vietnamese, which is
/// why it says so in its own documentation rather than being offered as a neutral default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodePointCollation;

impl Collation for CodePointCollation {
    fn text_order(&self, a: &str, b: &str) -> Ordering {
        folded(a).cmp(&folded(b))
    }

    fn text_order_case_sensitive(&self, a: &str, b: &str) -> Ordering {
        folded(a).cmp(&folded(b)).then_with(|| a.cmp(b))
    }

    fn text_equal(&self, a: &str, b: &str) -> bool {
        folded(a) == folded(b)
    }

    fn id(&self) -> &'static str {
        "code-point"
    }
}

/// Fold a string for case-insensitive comparison, using the full Unicode lowercase mapping
/// rather than the ASCII-only one, so Vietnamese letters fold too.
fn folded(text: &str) -> Vec<char> {
    text.chars().flat_map(char::to_lowercase).collect()
}

/// The Vietnamese alphabet, in order, each letter with its tone forms in dictionary order.
///
/// The index of a string is the letter's weight; the index of a character within its string is
/// the tone's weight. Borrowed letters carry no tones.
const ALPHABET: [&str; 33] = [
    "aàảãáạ",
    "ăằẳẵắặ",
    "âầẩẫấậ",
    "b",
    "c",
    "d",
    "đ",
    "eèẻẽéẹ",
    "êềểễếệ",
    "f", // borrowed
    "g",
    "h",
    "iìỉĩíị",
    "j", // borrowed
    "k",
    "l",
    "m",
    "n",
    "oòỏõóọ",
    "ôồổỗốộ",
    "ơờởỡớợ",
    "p",
    "q",
    "r",
    "s",
    "t",
    "uùủũúụ",
    "ưừửữứự",
    "v",
    "w", // borrowed
    "x",
    "yỳỷỹýỵ",
    "z", // borrowed
];

/// How many tone levels a vowel has: ngang, huyền, hỏi, ngã, sắc, nặng.
pub const TONE_LEVELS: usize = 6;

/// Case-fold text for interactive search, optionally ignoring Vietnamese accents.
/// This search key is separate from spreadsheet comparison and lookup equality.
pub fn search_key(text: &str, ignore_accents: bool) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        if !ignore_accents {
            result.push(c);
            continue;
        }
        if is_combining_mark(c) {
            continue;
        }
        let base = ALPHABET
            .iter()
            .find(|forms| forms.contains(c))
            .and_then(|forms| forms.chars().next())
            .unwrap_or(c);
        result.push(match base {
            'ă' | 'â' => 'a',
            'đ' => 'd',
            'ê' => 'e',
            'ô' | 'ơ' => 'o',
            'ư' => 'u',
            other => other,
        });
    }
    result
}

/// Where a character sorts: its class, then its letter, then its tone, then its case.
///
/// `class` separates three groups so they cannot interleave: everything that is not a letter
/// sorts before the alphabet, and a character the table does not know sorts after it. Without
/// the class, a CJK code point would land in the middle of the Vietnamese letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Weight {
    class: u8,
    letter: u32,
    tone: u8,
    upper: bool,
}

/// The weight of one character.
fn weight(c: char) -> Weight {
    let lower = c.to_lowercase().next().unwrap_or(c);
    let upper = lower != c;

    for (letter, forms) in ALPHABET.iter().enumerate() {
        if let Some(tone) = forms.chars().position(|form| form == lower) {
            return Weight {
                class: 1,
                letter: u32::try_from(letter).unwrap_or(u32::MAX),
                tone: u8::try_from(tone).unwrap_or(0),
                upper,
            };
        }
    }

    // Not a letter of the alphabet. Digits, punctuation and spaces sort before the letters;
    // anything the table cannot place sorts after. Both by code point, so the order is at least
    // deterministic.
    //
    // A combining mark has to join the second group, not the first. Left among the punctuation
    // it would sort before the letters, so `Đa` followed by a combining grave would order as
    // though the mark were a comma -- wrong, and invisibly so.
    let class = if c.is_alphabetic() || is_combining_mark(c) {
        2
    } else {
        0
    };
    Weight {
        class,
        letter: u32::from(c),
        tone: 0,
        upper: false,
    }
}

/// Whether a character is a combining mark, for the ranges that matter to Latin and Vietnamese
/// text.
///
/// Not the whole Unicode Mark category, which would need a table this layer has no reason to
/// carry. It covers the blocks a decomposed Vietnamese string actually uses, which is what makes
/// such a string reportable as outside the table rather than silently misfiled.
const fn is_combining_mark(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036f}'   // Combining Diacritical Marks
        | '\u{1ab0}'..='\u{1aff}' // ... Extended
        | '\u{1dc0}'..='\u{1dff}' // ... Supplement
        | '\u{20d0}'..='\u{20ff}' // ... for Symbols
        | '\u{fe20}'..='\u{fe2f}' // Combining Half Marks
    )
}

/// Vietnamese alphabetical order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VietnameseCollation;

impl VietnameseCollation {
    /// Whether every character of `text` is in the table.
    ///
    /// `false` means ordering falls back to code point for the characters it does not know —
    /// decomposed Vietnamese, for instance. Exposed so a caller can say so rather than present
    /// an approximate sort as a correct one.
    pub fn handles(text: &str) -> bool {
        text.chars().all(|c| weight(c).class != 2)
    }

    /// The comparison key: letters first, then tones, then case, each level across the whole
    /// string before the next is consulted.
    fn keys(text: &str) -> (Vec<(u8, u32)>, Vec<u8>, Vec<bool>) {
        let weights: Vec<Weight> = text.chars().map(weight).collect();
        (
            weights.iter().map(|w| (w.class, w.letter)).collect(),
            weights.iter().map(|w| w.tone).collect(),
            weights.iter().map(|w| w.upper).collect(),
        )
    }
}

impl Collation for VietnameseCollation {
    fn text_order(&self, a: &str, b: &str) -> Ordering {
        let (a_letters, a_tones, _) = Self::keys(a);
        let (b_letters, b_tones, _) = Self::keys(b);

        a_letters
            .cmp(&b_letters)
            .then_with(|| a_tones.cmp(&b_tones))
    }

    fn text_order_case_sensitive(&self, a: &str, b: &str) -> Ordering {
        let (a_letters, a_tones, a_case) = Self::keys(a);
        let (b_letters, b_tones, b_case) = Self::keys(b);

        a_letters
            .cmp(&b_letters)
            .then_with(|| a_tones.cmp(&b_tones))
            .then_with(|| a_case.cmp(&b_case))
    }

    fn text_equal(&self, a: &str, b: &str) -> bool {
        let (a_letters, a_tones, _) = Self::keys(a);
        let (b_letters, b_tones, _) = Self::keys(b);
        // Case is the third level and the only one equality ignores. Tones are not ignored:
        // `Đà Nẵng` and `Da Nang` are different places.
        a_letters == b_letters && a_tones == b_tones
    }

    fn id(&self) -> &'static str {
        "vi-VN"
    }
}

/// Which group a kind sorts in, so ordering across kinds is total.
///
/// Blanks first and equivalent to one another, then numbers, then text, then logicals. Errors
/// last: they are here only so a sort cannot get stuck, and an operation that *reads* an error
/// propagates it rather than comparing it.
const fn rank(value: &Value) -> u8 {
    match value {
        Value::Blank => 0,
        Value::Number(_) => 1,
        Value::Text(_) => 2,
        Value::Logical(_) => 3,
        Value::Error(_) => 4,
    }
}

/// Order one error against another, so a column containing several of them sorts the same way
/// every time. The order is the order the set is declared in, which is the one the specification
/// lists.
fn error_rank(error: CellError) -> usize {
    CellError::ALL
        .iter()
        .position(|member| *member == error)
        .unwrap_or(usize::MAX)
}

/// Order two values, across kinds if need be.
pub fn compare(a: &Value, b: &Value, collation: &dyn Collation) -> Ordering {
    let by_kind = rank(a).cmp(&rank(b));
    if by_kind != Ordering::Equal {
        return by_kind;
    }

    match (a, b) {
        // Every blank is the same blank.
        (Value::Blank, Value::Blank) => Ordering::Equal,
        // `total_cmp` rather than `partial_cmp`: it is total, and the values are finite anyway
        // because `Value::number` refuses anything else.
        (Value::Number(x), Value::Number(y)) => x.total_cmp(y),
        (Value::Text(x), Value::Text(y)) => collation.text_order(x, y),
        (Value::Logical(x), Value::Logical(y)) => x.cmp(y),
        (Value::Error(x), Value::Error(y)) => error_rank(*x).cmp(&error_rank(*y)),
        // Unreachable: the ranks are equal, so the kinds are.
        _ => Ordering::Equal,
    }
}

/// Whether two values are equal, with text compared case-insensitively.
///
/// Note what this is *not*: it is not what a formula's `=` returns when an operand is an error,
/// because that propagates instead. This answers "are these the same value", which a sort and a
/// lookup need.
pub fn equal(a: &Value, b: &Value, collation: &dyn Collation) -> bool {
    match (a, b) {
        (Value::Text(x), Value::Text(y)) => collation.text_equal(x, y),
        _ => compare(a, b, collation) == Ordering::Equal,
    }
}

/// Sort a slice of values in place, in the order [`compare`] defines.
pub fn sort(values: &mut [Value], collation: &dyn Collation) {
    values.sort_by(|a, b| compare(a, b, collation));
}

#[cfg(test)]
mod tests {
    use super::*;

    const VI: VietnameseCollation = VietnameseCollation;
    const CP: CodePointCollation = CodePointCollation;

    fn ordered<'a>(mut names: Vec<&'a str>, collation: &dyn Collation) -> Vec<&'a str> {
        names.sort_by(|a, b| collation.text_order(a, b));
        names
    }

    #[test]
    fn the_alphabet_has_the_twenty_nine_vietnamese_letters_plus_four_borrowed() {
        assert_eq!(
            ALPHABET.len(),
            33,
            "29 Vietnamese letters and f, j, w, z placed alongside them",
        );
        let borrowed = ["f", "j", "w", "z"];
        for letter in borrowed {
            assert!(ALPHABET.contains(&letter), "`{letter}` must have a place");
        }
    }

    #[test]
    fn each_vowel_carries_exactly_six_tones() {
        for forms in ALPHABET {
            let count = forms.chars().count();
            assert!(
                count == 1 || count == TONE_LEVELS,
                "`{forms}` has {count} forms; a letter has one form or six tones",
            );
        }
    }

    #[test]
    fn no_character_appears_twice_in_the_table() {
        let mut seen: Vec<char> = ALPHABET.iter().flat_map(|f| f.chars()).collect();
        let total = seen.len();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(
            seen.len(),
            total,
            "a character in two places would make its weight depend on search order",
        );
    }

    #[test]
    fn d_with_stroke_orders_after_plain_d_and_before_e() {
        let d = weight('d');
        let d_stroke = weight('đ');
        let e = weight('e');
        assert!(d < d_stroke, "`đ` follows `d`");
        assert!(d_stroke < e, "and precedes `e`");
        assert_eq!(
            VI.text_order("da", "đa"),
            Ordering::Less,
            "which is what Vietnamese alphabetical order requires",
        );
    }

    #[test]
    fn the_place_names_from_the_specification_order_correctly() {
        let names = vec!["Đà Nẵng", "Cần Thơ", "Đắk Lắk"];
        assert_eq!(
            ordered(names, &VI),
            vec!["Cần Thơ", "Đà Nẵng", "Đắk Lắk"],
            "Cần Thơ first, then the two names beginning with `Đ`",
        );
    }

    #[test]
    fn code_point_order_gets_those_names_wrong_which_is_why_collation_is_pluggable() {
        // `Đ` is U+0110, after `Z`. Sorting by code point files it last, which is the concrete
        // reason a Vietnamese collation exists rather than being a refinement.
        let names = vec!["Đà Nẵng", "Vũng Tàu", "Cần Thơ"];
        assert_eq!(
            ordered(names.clone(), &CP),
            vec!["Cần Thơ", "Vũng Tàu", "Đà Nẵng"],
            "by code point `đ` is U+0111, past `v`, so Đà Nẵng is filed last -- wrong",
        );
        assert_eq!(
            ordered(names, &VI),
            vec!["Cần Thơ", "Đà Nẵng", "Vũng Tàu"],
            "Vietnamese order puts `Đ` straight after `D`, so it comes second",
        );

        // The two orderings genuinely disagree, which is the reason collation is a plug rather
        // than a refinement of one implementation.
        assert_eq!(
            weight('đ').letter + 1,
            weight('e').letter,
            "`đ` sits before `e`"
        );
        assert!(
            u32::from('đ') > u32::from('z'),
            "while its code point is past `z`, which is what code-point order follows",
        );
    }

    #[test]
    fn tones_order_as_a_dictionary_orders_them() {
        // ngang, huyền, hỏi, ngã, sắc, nặng.
        let forms = vec!["ạ", "á", "ã", "ả", "à", "a"];
        assert_eq!(
            ordered(forms, &VI),
            vec!["a", "à", "ả", "ã", "á", "ạ"],
            "dictionary order, which code-point order does not give",
        );
    }

    #[test]
    fn a_vowel_with_a_breve_or_circumflex_is_its_own_letter_not_an_accent() {
        assert_eq!(
            ordered(vec!["âm", "ăn", "an"], &VI),
            vec!["an", "ăn", "âm"],
            "a < ă < â as letters, so `ăn` cannot sort inside the `a` words",
        );
        assert!(
            weight('ạ') < weight('ă'),
            "every tone of `a` precedes `ă`, because the letter level is decided first",
        );
    }

    #[test]
    fn the_letter_level_is_decided_across_the_whole_string_before_tones() {
        // `Đà Nẵng` and `Đắk Lắk`: the letters agree on `đ`, then `a` against `ă` decides it at
        // the letter level, so the tones on later syllables never come into it.
        assert_eq!(VI.text_order("Đà Nẵng", "Đắk Lắk"), Ordering::Less);
        assert_eq!(
            VI.text_order("hoa", "hoà"),
            Ordering::Less,
            "same letters, so the tone level decides",
        );
    }

    #[test]
    fn vietnamese_names_differing_only_in_case_compare_equal() {
        for (a, b) in [
            ("Đà Nẵng", "đà nẵng"),
            ("Đà Nẵng", "ĐÀ NẴNG"),
            ("Cần Thơ", "cần thơ"),
            ("Thừa Thiên Huế", "THỪA THIÊN HUẾ"),
        ] {
            assert!(VI.text_equal(a, b), "`{a}` must equal `{b}`");
            assert!(CP.text_equal(a, b), "and under the fallback collation too");
            assert!(
                equal(&Value::text(a), &Value::text(b), &VI),
                "and as values",
            );
        }
    }

    #[test]
    fn equality_ignores_case_but_not_diacritics() {
        assert!(
            !VI.text_equal("Đà Nẵng", "Da Nang"),
            "they are different places; conflating them would be wrong in a lookup",
        );
        assert!(!VI.text_equal("hoa", "hoà"), "a tone changes the word");
        assert!(!VI.text_equal("an", "ăn"), "and so does a breve");
    }

    #[test]
    fn ordering_and_equality_agree() {
        // Anything a collation calls equal must not then be ordered apart, or a sort and a
        // lookup would disagree about the same pair.
        let pairs = [
            ("Đà Nẵng", "đà nẵng"),
            ("abc", "ABC"),
            ("", ""),
            ("Thơ", "THƠ"),
        ];
        for (a, b) in pairs {
            for collation in [&VI as &dyn Collation, &CP as &dyn Collation] {
                assert!(
                    collation.text_equal(a, b),
                    "{} on `{a}`/`{b}`",
                    collation.id()
                );
                assert_eq!(
                    collation.text_order(a, b),
                    Ordering::Equal,
                    "{} orders `{a}` and `{b}` apart while calling them equal",
                    collation.id(),
                );
            }
        }
    }

    #[test]
    fn the_letter_level_comes_before_case() {
        assert_eq!(
            ordered(vec!["b", "A"], &VI),
            vec!["A", "b"],
            "`A` before `b`: the letter decides, not the case",
        );
    }

    #[test]
    fn the_default_order_ignores_case_and_the_named_one_does_not() {
        assert_eq!(
            VI.text_order("a", "A"),
            Ordering::Equal,
            "the default order must agree with equality, which ignores case",
        );
        assert_eq!(
            VI.text_order_case_sensitive("a", "A"),
            Ordering::Less,
            "lower before upper, for an operation that asks for case to count",
        );
        assert_eq!(CP.text_order("a", "A"), Ordering::Equal);
        assert_eq!(
            CP.text_order_case_sensitive("a", "A"),
            Ordering::Greater,
            "this collation breaks ties by code point, where `A` (0x41) precedes `a` (0x61); \
             the two collations disagree on case direction, which is a thing a caller choosing \
             a case-sensitive order has to know",
        );
    }

    #[test]
    fn a_stable_sort_leaves_case_only_differences_as_they_arrived() {
        // The consequence of ignoring case in the default order, stated rather than discovered.
        let mut values = vec![Value::text("A"), Value::text("a")];
        sort(&mut values, &VI);
        assert_eq!(
            values,
            vec![Value::text("A"), Value::text("a")],
            "equal under this order, so a stable sort preserves the input order",
        );
    }

    #[test]
    fn a_number_sorts_before_text() {
        assert_eq!(
            compare(&Value::number(10.0), &Value::text("2"), &VI),
            Ordering::Less,
            "10 sorts before the text `2`, because kind decides before value",
        );
    }

    #[test]
    fn the_kinds_sort_blank_number_text_logical_then_errors() {
        let mut values = vec![
            Value::Error(CellError::NotAvailable),
            Value::Logical(false),
            Value::text("a"),
            Value::number(1.0),
            Value::Blank,
        ];
        sort(&mut values, &VI);
        let kinds: Vec<_> = values.iter().map(Value::kind).collect();
        assert_eq!(
            kinds,
            vec![
                crate::value::Kind::Blank,
                crate::value::Kind::Number,
                crate::value::Kind::Text,
                crate::value::Kind::Logical,
                crate::value::Kind::Error,
            ],
        );
    }

    #[test]
    fn every_blank_is_the_same_blank() {
        assert_eq!(compare(&Value::Blank, &Value::Blank, &VI), Ordering::Equal);
        assert!(equal(&Value::Blank, &Value::Blank, &VI));
        assert!(
            !equal(&Value::Blank, &Value::text(""), &VI),
            "blank is still not the empty string",
        );
    }

    #[test]
    fn numbers_order_numerically_not_as_text() {
        let mut values = vec![
            Value::number(10.0),
            Value::number(2.0),
            Value::number(-1.0),
            Value::number(0.0),
        ];
        sort(&mut values, &VI);
        let numbers: Vec<f64> = values.iter().filter_map(Value::as_number).collect();
        assert_eq!(numbers, vec![-1.0, 0.0, 2.0, 10.0]);
    }

    #[test]
    fn logicals_order_false_before_true() {
        assert_eq!(
            compare(&Value::Logical(false), &Value::Logical(true), &VI),
            Ordering::Less,
        );
    }

    #[test]
    fn errors_order_deterministically_so_a_sort_is_stable() {
        let mut values: Vec<Value> = CellError::ALL.into_iter().rev().map(Value::Error).collect();
        sort(&mut values, &VI);
        let order: Vec<CellError> = values.iter().filter_map(Value::as_error).collect();
        assert_eq!(
            order,
            CellError::ALL.to_vec(),
            "sorting errors twice must give the same answer, whatever that answer is",
        );
    }

    #[test]
    fn sorting_is_total_over_every_pair_of_kinds() {
        let values = [
            Value::Blank,
            Value::number(0.0),
            Value::text(""),
            Value::text("Đà Nẵng"),
            Value::Logical(true),
            Value::Error(CellError::WrongType),
        ];
        for a in &values {
            for b in &values {
                let forwards = compare(a, b, &VI);
                let backwards = compare(b, a, &VI);
                assert_eq!(
                    forwards,
                    backwards.reverse(),
                    "comparing {a:?} with {b:?} must be the reverse of the other way round",
                );
            }
        }
    }

    #[test]
    fn the_fallback_collation_says_which_it_is() {
        assert_eq!(CP.id(), "code-point");
        assert_eq!(VI.id(), "vi-VN");
        assert_ne!(
            CP.id(),
            VI.id(),
            "a report must be able to say which collation produced an order",
        );
    }

    #[test]
    fn decomposed_text_is_reported_as_outside_the_table_rather_than_sorted_wrongly() {
        let precomposed = "Đà";
        let decomposed = "Đa\u{300}"; // `a` followed by a combining grave accent.
        assert!(VietnameseCollation::handles(precomposed));
        assert!(
            !VietnameseCollation::handles(decomposed),
            "the gap is reported, not hidden: normalising needs a table this layer does not \
             carry",
        );
        // It still orders, deterministically, rather than panicking or comparing equal.
        assert_ne!(VI.text_order(precomposed, decomposed), Ordering::Equal);
    }

    #[test]
    fn non_letters_sort_before_letters_and_unknown_letters_after() {
        assert!(weight('1') < weight('a'), "digits before letters");
        assert!(weight(' ') < weight('a'), "a space before letters");
        assert!(
            weight('a') < weight('ñ'),
            "a letter with no place sorts after the alphabet"
        );
        assert!(
            weight('z') < weight('ñ'),
            "after all of it, so it cannot land between two Vietnamese letters",
        );
    }

    #[test]
    fn hostile_text_orders_without_panicking() {
        // Long enough to catch anything quadratic in the string, short enough that the
        // pairwise sweep below stays fast. One genuinely long case is checked separately.
        let long = "ạ".repeat(2_000);
        let cases: Vec<String> = vec![
            String::new(),
            " ".to_owned(),
            "\u{0}".to_owned(),
            "\u{0}a".to_owned(),
            "a\u{0}".to_owned(),
            "\u{200b}".to_owned(),
            "\u{fe0f}".to_owned(),
            "ﬁ".to_owned(),
            "ß".to_owned(),
            "İ".to_owned(),
            "ǅ".to_owned(),
            "🇻🇳".to_owned(),
            long.clone(),
            format!("{long}a"),
        ];
        for a in &cases {
            for b in &cases {
                // Returning at all is the verification. What is asserted is consistency.
                let forwards = VI.text_order(a, b);
                let backwards = VI.text_order(b, a);
                assert_eq!(forwards, backwards.reverse());
                if forwards == Ordering::Equal {
                    assert!(
                        VI.text_equal(a, b),
                        "ordered equal but not equal, which would split a sort from a lookup",
                    );
                }
            }
        }

        // One string far longer than anything a cell holds, to show nothing here is quadratic
        // in a way that would hang rather than merely be slow.
        let very_long = "ạ".repeat(40_000);
        assert_eq!(VI.text_order(&very_long, &very_long), Ordering::Equal);
        assert_eq!(
            VI.text_order(&very_long, &format!("{very_long}a")),
            Ordering::Less,
        );
    }
}
