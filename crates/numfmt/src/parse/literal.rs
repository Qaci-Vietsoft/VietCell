//! Literal text, and the two instructions that depend on how wide the column is.
//!
//! `*` repeats the character after it until the column is full, which is how an invoice draws a
//! row of dots between a label and an amount. `_` reserves the width of the character after it
//! and draws nothing, which is how a positive number lines up under a negative one wearing
//! brackets: the space where the bracket would be is held open.
//!
//! Both need to know the column width, so a section cannot be rendered to a fixed string once
//! and reused at any size. A caller with no column -- the command line, a file writer -- passes
//! no width, and then repeat contributes one character and padding one space, because there is
//! no column to fill or to line up with.

/// One piece of a section, in the order the code wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Literal text, with quotes and escapes already resolved.
    Text(String),
    /// Where the formatted number goes.
    Number,
    /// `*c` -- repeat `c` to fill the column.
    Repeat(char),
    /// `_c` -- hold open the width of `c` without drawing it.
    Pad(char),
}

/// Split a section into its pieces.
///
/// The digit placeholders collapse into a single `Number`, wherever they sit, so literal text on
/// both sides of them keeps its place. A code with two separate digit runs is not something a
/// format code can express -- the number is one thing -- so the second run joins the first.
pub fn pieces(section: &str) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut number_placed = false;
    // Whether the previous character was the exponent marker, which is the only place a sign
    // is part of the number rather than text of its own.
    let mut after_exponent = false;
    let mut chars = section.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                if let Some(escaped) = chars.next() {
                    push_text(&mut out, escaped);
                }
            }
            '"' => {
                for inner in chars.by_ref() {
                    if inner == '"' {
                        break;
                    }
                    push_text(&mut out, inner);
                }
            }
            '*' => {
                if let Some(fill) = chars.next() {
                    out.push(Piece::Repeat(fill));
                }
            }
            '_' => {
                if let Some(held) = chars.next() {
                    out.push(Piece::Pad(held));
                }
            }
            // An exponent's sign belongs to the number. A sign anywhere else is text the
            // section draws itself: `[Red]-0` writes its own minus, and absorbing it into the
            // number would lose it, because the number is rendered from its magnitude.
            '+' | '-' if after_exponent => {}
            // `%` is deliberately absent: scaling the value by a hundred is `Scale`'s
            // job, and the sign itself is text that has to be drawn. Absorbing it into
            // the number slot showed `7,6` where the code asked for `7,6%`.
            // The number and everything that belongs to it. `@` is the text placeholder, and
            // it marks the same slot: what the value renders to goes where it stands.
            '0' | '#' | '?' | '@' | '.' | ',' | 'E' | 'e' | '/' => {
                if !number_placed {
                    out.push(Piece::Number);
                    number_placed = true;
                }
                after_exponent = matches!(ch, 'E' | 'e');
                continue;
            }
            // A bracketed colour, condition or elapsed unit is read elsewhere and draws nothing.
            '[' => {
                for inner in chars.by_ref() {
                    if inner == ']' {
                        break;
                    }
                }
            }
            _ => push_text(&mut out, ch),
        }
        after_exponent = false;
    }
    // A section with no placeholder at all shows its literal text and nothing else. `"cao"`
    // means the word, not the word followed by the number it was testing.
    let _ = number_placed;
    out
}

fn push_text(out: &mut Vec<Piece>, ch: char) {
    match out.last_mut() {
        Some(Piece::Text(text)) => text.push(ch),
        _ => out.push(Piece::Text(ch.to_string())),
    }
}

/// Lay the pieces out around an already-formatted number.
///
/// `width` is the column width in characters. `None` means there is no column: nothing can be
/// filled to an edge that does not exist, so a repeat contributes one character.
pub fn render(pieces: &[Piece], number: &str, width: Option<usize>) -> String {
    // Everything except the repeats, so what is left for them to fill can be measured.
    let fixed: usize = pieces
        .iter()
        .map(|piece| match piece {
            Piece::Text(text) => text.chars().count(),
            Piece::Number => number.chars().count(),
            // A held width is one character wide here. Proportional fonts make this a
            // measurement rather than a count, and that belongs to the renderer that has the
            // font; a character cell is the honest approximation at this layer.
            Piece::Pad(_) => 1,
            Piece::Repeat(_) => 0,
        })
        .sum();
    let repeats = pieces
        .iter()
        .filter(|piece| matches!(piece, Piece::Repeat(_)))
        .count();

    let each = match (width, repeats) {
        (Some(width), count) if count > 0 => width.saturating_sub(fixed) / count,
        // No column, or nothing to repeat: a repeat still draws its character once, so the code
        // is not silently ignored.
        (None, count) if count > 0 => 1,
        _ => 0,
    };

    let mut out = String::new();
    for piece in pieces {
        match piece {
            Piece::Text(text) => out.push_str(text),
            Piece::Number => out.push_str(number),
            Piece::Pad(_) => out.push(' '),
            Piece::Repeat(fill) => {
                for _ in 0..each {
                    out.push(*fill);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Task 2.7's first clause: repeat fills a widened column with its character.
    #[test]
    fn a_repeat_fills_the_column_and_fills_more_of_a_wider_one() {
        let code = pieces("*.#,##0");
        assert_eq!(code.first(), Some(&Piece::Repeat('.')));

        let narrow = render(&code, "1.234", Some(10));
        let wide = render(&code, "1.234", Some(20));
        assert!(
            narrow.ends_with("1.234") && wide.ends_with("1.234"),
            "the number stays where the code put it: {narrow:?} {wide:?}",
        );
        assert_eq!(
            narrow.chars().count(),
            10,
            "the column is filled: {narrow:?}"
        );
        assert_eq!(
            wide.chars().count(),
            20,
            "and so is the wider one: {wide:?}"
        );
        let dots = |s: &str| s.chars().filter(|c| *c == '.').count();
        assert!(
            dots(&wide) > dots(&narrow),
            "widening the column must draw more of the fill character, not stretch the \
             number: {narrow:?} then {wide:?}",
        );
    }

    /// Task 2.7's second clause: padding reserves width without drawing the character.
    #[test]
    fn padding_reserves_the_width_of_a_character_without_drawing_it() {
        // The accounting shape: a positive number holds open the space where the closing
        // bracket of a negative one would be, so the digits line up down the column.
        let positive = pieces("#,##0_)");
        let shown = render(&positive, "1.234", Some(10));
        assert!(
            !shown.contains(')'),
            "the held character must not be drawn: {shown:?}",
        );
        assert_eq!(
            shown, "1.234 ",
            "and its width must still be held, or the positive row sits one character left of \
             the negative one",
        );

        let negative = pieces("(#,##0)");
        assert_eq!(
            render(&negative, "1.234", Some(10)).chars().count(),
            shown.chars().count() + 1,
            "the bracketed form is one character wider than the padded one: the opening \
             bracket has no counterpart held open",
        );
    }

    #[test]
    fn literal_text_on_both_sides_of_the_number_keeps_its_place() {
        // The limitation recorded against scale::render: a digit block between two literals.
        let code = pieces("\"US$ \"#,##0\" chẵn\"");
        assert_eq!(
            code,
            vec![
                Piece::Text("US$ ".to_owned()),
                Piece::Number,
                Piece::Text(" chẵn".to_owned()),
            ]
        );
        assert_eq!(render(&code, "1.234", None), "US$ 1.234 chẵn");
    }

    #[test]
    fn a_quoted_or_escaped_instruction_is_text_rather_than_an_instruction() {
        assert_eq!(
            render(&pieces("0\"*\""), "7", Some(10)),
            "7*",
            "a quoted asterisk is an asterisk",
        );
        assert_eq!(
            render(&pieces("0\\_"), "7", Some(10)),
            "7_",
            "and an escaped underscore is an underscore, not a held width",
        );
    }

    #[test]
    fn without_a_column_a_repeat_still_draws_its_character_once() {
        assert_eq!(
            render(&pieces("*-0"), "7", None),
            "-7",
            "the command line has no column to fill, and dropping the character silently \
             would make the code look unsupported",
        );
    }

    #[test]
    fn a_number_wider_than_the_column_is_not_cut_to_fit() {
        let code = pieces("*.0");
        let shown = render(&code, "1.234.567.890", Some(5));
        assert!(
            shown.contains("1.234.567.890"),
            "there is nothing left to fill, and truncating the number would show a different \
             one: {shown:?}",
        );
    }

    #[test]
    fn two_repeats_share_what_is_left_of_the_column() {
        let shown = render(&pieces("*-0*-"), "7", Some(11));
        assert_eq!(shown.chars().count(), 11, "{shown:?}");
        assert!(
            shown.starts_with('-') && shown.ends_with('-'),
            "both repeats draw: {shown:?}",
        );
    }

    #[test]
    fn a_bracketed_colour_draws_nothing_here() {
        assert_eq!(
            render(&pieces("[Red]-0"), "7", None),
            "-7",
            "the colour is read elsewhere and contributes no text",
        );
    }
}
