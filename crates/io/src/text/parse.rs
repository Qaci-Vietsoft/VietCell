//! Bounded GridCraft codec inference with a local coherence check for quoted delimiters.
//! The pinned scanner can count separators inside a field whose quote is bare for the wrong
//! candidate. Prefer a coherent candidate; a tie favours tab, then semicolon, matching the
//! Vietnamese decimal-comma import default. Keep evidence from an unfinished first record so
//! malformed quoting reaches preflight instead of being hidden by a delimiter-free reading.
pub(super) fn delimiter(text: &str) -> u8 {
    let inferred = craft_csv::sniff_delimiter(text, '"');
    let end = text
        .char_indices()
        .nth(65_536)
        .map_or(text.len(), |(at, _)| at);
    let sample = text.get(..end).unwrap_or_default();
    let complete = end == text.len();
    b",;\t"
        .iter()
        .copied()
        .filter_map(|candidate| {
            coherent_score(sample, candidate, complete).map(|score| (candidate, score))
        })
        .max_by_key(|(_, score)| *score)
        .map_or(inferred, |(candidate, _)| candidate)
}

fn coherent_score(sample: &str, delimiter: u8, complete: bool) -> Option<(bool, usize, usize)> {
    let (mut quoted, mut start, mut closed, mut content) = (false, true, false, false);
    let (mut count, mut total, mut minimum, mut rows) = (0, 0, usize::MAX, 0);
    let mut coherent = true;
    let mut chars = sample.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                } else {
                    quoted = false;
                    closed = true;
                }
            }
        } else if c == char::from(delimiter) {
            count += 1;
            start = true;
            closed = false;
            content = true;
        } else if matches!(c, '\r' | '\n') {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            if content {
                minimum = minimum.min(count);
                total += count;
                rows += 1;
                if rows == 20 {
                    return (minimum > 0).then_some((coherent, minimum, total));
                }
            }
            count = 0;
            start = true;
            closed = false;
            content = false;
        } else if c == '"' {
            if !start || closed {
                coherent = false;
            } else {
                quoted = true;
            }
            start = false;
            content = true;
        } else {
            if closed {
                coherent = false;
            }
            start = false;
            content = true;
        }
    }
    if complete || rows == 0 {
        coherent &= !quoted;
        if content {
            minimum = minimum.min(count);
            total += count;
            rows += 1;
        }
    }
    (rows > 0 && minimum > 0).then_some((coherent, minimum, total))
}
