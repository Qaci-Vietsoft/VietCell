//! Function-name completion and the argument hint for formula entry.
//!
//! Everything here is local: the catalogue is VietCell's own function list
//! (`vietcell_engine::calculation::functions`), so completing a name never sends anything
//! anywhere and can run on every keystroke. That is what keeps it apart from the AI assistant,
//! which is reached only by an explicit request.
//!
//! Suggestions are offered only where a function name can actually go in a formula -- right
//! after the leading `=`, an opening parenthesis, an argument separator or an operator -- and
//! never for a word that follows a space. A Vietnamese description such as `=tổng cột A` would
//! otherwise get `ABS`, `ACOS`… offered for its last word, and Tab (which the assistant also
//! listens for) would accept one of them instead of asking for a draft.

use egui::{CompletionQuery, Suggestion};
use vietcell_engine::calculation::{FunctionInfo, functions};

/// The most suggestions shown at once; the list scrolls past this anyway, but a short list is
/// faster to read and keeps the best matches in view.
const MAX_SUGGESTIONS: usize = 12;

/// Functions people reach for most, ranked first when they match. A ranking rather than a
/// filter: every other matching function still follows, alphabetically.
const COMMON: &[&str] = &[
    "SUM",
    "IF",
    "AVERAGE",
    "COUNT",
    "COUNTA",
    "COUNTIF",
    "COUNTIFS",
    "SUMIF",
    "SUMIFS",
    "MAX",
    "MIN",
    "ROUND",
    "VLOOKUP",
    "XLOOKUP",
    "INDEX",
    "MATCH",
    "IFERROR",
    "AND",
    "OR",
    "NOT",
    "TODAY",
    "NOW",
    "DATE",
    "YEAR",
    "MONTH",
    "DAY",
    "TEXT",
    "LEFT",
    "RIGHT",
    "MID",
    "LEN",
    "TRIM",
    "UPPER",
    "LOWER",
    "CONCAT",
    "TEXTJOIN",
    "ABS",
    "AVERAGEIF",
    "AVERAGEIFS",
    "FILTER",
    "SORT",
    "UNIQUE",
    "SUMPRODUCT",
    "RANK",
    "ROUNDUP",
    "ROUNDDOWN",
    "INT",
    "MOD",
];

/// Characters after which a function name may start.
fn starts_a_term(c: char) -> bool {
    matches!(
        c,
        '=' | '(' | ',' | ';' | '+' | '-' | '*' | '/' | '^' | '&' | '<' | '>' | ':' | '%'
    )
}

/// Whether `c` belongs to a function name -- also the word boundary the popup uses.
pub fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '.' || c == '_'
}

/// A cell reference such as `A1` or `AB12` is not the start of a function name.
fn looks_like_cell_reference(word: &str) -> bool {
    let letters = word.chars().take_while(char::is_ascii_alphabetic).count();
    let rest = word.chars().skip(letters);
    (1..=3).contains(&letters) && word.len() > letters && rest.clone().all(|c| c.is_ascii_digit())
}

/// Rank: common functions first in their listed order, then everything else by name.
fn rank(info: &FunctionInfo, upper: &str) -> (usize, usize, &'static str) {
    let exact = usize::from(info.name != upper);
    let common = COMMON
        .iter()
        .position(|name| *name == info.name)
        .unwrap_or(COMMON.len());
    (exact, common, info.name)
}

/// The function names matching the word under the cursor, if the cursor is somewhere a
/// function name can go. Empty otherwise -- which also keeps the popup closed.
pub fn matching(text: &str, word: &str, word_start: usize) -> Vec<&'static FunctionInfo> {
    if !text.trim_start().starts_with('=') {
        return Vec::new();
    }
    let Some(first) = word.chars().next() else {
        return Vec::new();
    };
    if !first.is_ascii_alphabetic() || !word.chars().all(is_name_char) {
        return Vec::new();
    }
    if looks_like_cell_reference(word) {
        return Vec::new();
    }
    let before = word_start
        .checked_sub(1)
        .and_then(|index| text.chars().nth(index));
    if !before.is_some_and(starts_a_term) {
        return Vec::new();
    }
    let upper = word.to_ascii_uppercase();
    let mut found: Vec<&'static FunctionInfo> = functions()
        .iter()
        .filter(|info| info.name.starts_with(upper.as_str()))
        .collect();
    found.sort_by_key(|info| rank(info, &upper));
    found.truncate(MAX_SUGGESTIONS);
    found
}

/// What the completion popup shows for `query`: the name to insert (with its opening
/// parenthesis, as Excel does) and the function's signature beside it.
pub fn suggestions(query: &CompletionQuery<'_>) -> Vec<Suggestion> {
    matching(query.text, query.word, query.word_range.start.0)
        .into_iter()
        .map(|info| {
            let suggestion = Suggestion::new(format!("{}(", info.name)).content(info.name);
            if info.signature.is_empty() {
                suggestion
            } else {
                suggestion.description(info.signature)
            }
        })
        .collect()
}

/// The function whose argument list the cursor is inside, for the argument hint shown while a
/// formula is being typed. Parentheses inside a quoted string do not count.
pub fn enclosing_function(text_before_cursor: &str) -> Option<&'static FunctionInfo> {
    if !text_before_cursor.trim_start().starts_with('=') {
        return None;
    }
    let mut open: Vec<String> = Vec::new();
    let mut name = String::new();
    let mut in_string = false;
    for c in text_before_cursor.chars() {
        if c == '"' {
            in_string = !in_string;
            name.clear();
            continue;
        }
        if in_string {
            continue;
        }
        match c {
            '(' => open.push(std::mem::take(&mut name)),
            ')' => {
                open.pop();
                name.clear();
            }
            c if is_name_char(c) => name.push(c),
            _ => name.clear(),
        }
    }
    let innermost = open.into_iter().rev().find(|n| !n.is_empty())?;
    let upper = innermost.to_ascii_uppercase();
    functions().iter().find(|info| info.name == upper)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The suggestions for the word at the end of `text`, as the popup would ask for them.
    fn names(text: &str) -> Vec<&'static str> {
        let chars: Vec<char> = text.chars().collect();
        let word_len = chars.iter().rev().take_while(|c| is_name_char(**c)).count();
        let word_start = chars.len() - word_len;
        let word: String = chars.iter().skip(word_start).collect();
        matching(text, &word, word_start)
            .into_iter()
            .map(|info| info.name)
            .collect()
    }

    #[test]
    fn a_prefix_after_the_equals_sign_offers_matching_functions_most_common_first() {
        let found = names("=su");
        assert_eq!(found.first(), Some(&"SUM"), "{found:?}");
        assert!(found.contains(&"SUMIF"), "{found:?}");
        assert!(found.iter().all(|name| name.starts_with("SU")), "{found:?}");
    }

    #[test]
    fn matching_ignores_case_and_works_inside_arguments_and_after_operators() {
        assert!(names("=IF(cou").contains(&"COUNTIF"));
        assert!(names("=A1+ro").contains(&"ROUND"));
        assert!(names("=SUM(A1;ma").contains(&"MAX"));
    }

    #[test]
    fn a_plain_value_or_a_word_after_a_space_gets_nothing() {
        assert!(names("su").is_empty(), "no leading = means no formula");
        assert!(
            names("=tổng cột A").is_empty(),
            "a description's words follow spaces, so they never open the popup"
        );
        assert!(
            names("=tính").is_empty(),
            "a Vietnamese word is not a function prefix"
        );
    }

    #[test]
    fn a_cell_reference_is_not_taken_for_a_function_prefix() {
        assert!(names("=A1").is_empty());
        assert!(names("=SUM(AB12").is_empty());
    }

    #[test]
    fn the_argument_hint_follows_the_innermost_open_function() {
        assert_eq!(enclosing_function("=SUM(").map(|f| f.name), Some("SUM"));
        assert_eq!(
            enclosing_function("=IF(A1>0;ROUND(A1").map(|f| f.name),
            Some("ROUND")
        );
        assert_eq!(
            enclosing_function("=IF(A1>0;ROUND(A1;2);").map(|f| f.name),
            Some("IF"),
            "a closed inner call hands the hint back to the outer one"
        );
        assert!(
            enclosing_function("=SUM(A1)").is_none(),
            "every call is closed"
        );
        assert_eq!(
            enclosing_function("=LEN(\"a(b\"").map(|f| f.name),
            Some("LEN"),
            "a parenthesis inside a string literal is text, not syntax"
        );
    }
}
