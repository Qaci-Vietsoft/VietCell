use vietcell_core::value::Value;
use vietcell_model::cells::{Cell, CellContent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Bar,
    Cell,
}
#[derive(Default)]
pub struct Editor {
    pub draft: String,
    pub surface: Option<Surface>,
    pub request_focus: bool,
    pub dirty: bool,
    pub caret: Option<usize>,
    pub point_ref_span: Option<(usize, usize)>,
}
impl Editor {
    pub fn is_formula_pointing(&self) -> bool {
        self.surface.is_some() && self.draft.trim_start().starts_with('=')
    }
    pub fn reset_pointing(&mut self) {
        self.caret = None;
        self.point_ref_span = None;
    }
    pub fn insert_or_replace_ref(&mut self, range_a1: &str) {
        if let Some((start, end)) = self.point_ref_span
            && start <= end
            && end <= self.draft.len()
            && self.draft.is_char_boundary(start)
            && self.draft.is_char_boundary(end)
        {
            self.draft.replace_range(start..end, range_a1);
            let new_end = start + range_a1.len();
            self.point_ref_span = Some((start, new_end));
            self.caret = Some(new_end);
        } else {
            let mut ins = self
                .caret
                .filter(|&i| i <= self.draft.len() && self.draft.is_char_boundary(i))
                .unwrap_or(self.draft.len());
            if ins == self.draft.len() && self.draft.ends_with("()") {
                ins = self.draft.len().saturating_sub(1);
            }
            self.draft.insert_str(ins, range_a1);
            let new_end = ins + range_a1.len();
            self.point_ref_span = Some((ins, new_end));
            self.caret = Some(new_end);
        }
        self.dirty = true;
        self.request_focus = true;
    }
}
pub const BAR_ID: &str = "formula-bar";
pub const CELL_ID: &str = "cell-editor";
fn text_needs_apostrophe(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return text != trimmed;
    }
    let first = trimmed.chars().next().unwrap_or(' ');
    if matches!(first, '=' | '+' | '-' | '\'' | '@') {
        return true;
    }
    let upper = trimmed.to_uppercase();
    if matches!(upper.as_str(), "TRUE" | "FALSE" | "ĐÚNG" | "SAI") || upper.starts_with('#') {
        return true;
    }
    // Digits with separators could be read as a number, a date or a time.
    trimmed.chars().any(|c| c.is_ascii_digit())
        && trimmed
            .chars()
            .all(|c| c.is_ascii_digit() || " .,/:%-+eE$₫()".contains(c))
}

/// The pattern the formula bar shows a number in when the cell's format makes it a date or a
/// time, or `None` for an ordinary number.
pub fn date_entry_pattern(code: &str, serial: f64) -> Option<&'static str> {
    let mut plain = String::new();
    let mut quoted = false;
    let mut bracket = false;
    for c in code.chars() {
        match c {
            '"' => quoted = !quoted,
            '[' if !quoted => bracket = true,
            ']' if !quoted => bracket = false,
            _ if !quoted && !bracket => plain.push(c.to_ascii_lowercase()),
            _ => {}
        }
    }
    if plain.trim() == "general" || !serial.is_finite() || serial < 0.0 {
        return None;
    }
    let date = plain.contains('d') || plain.contains('y');
    let time = plain.contains('h') || plain.contains('s');
    // A pattern, not words: the date part and the time part, joined by a space.
    const DATE_TIME: &str = concat!("dd/mm/yyyy", " ", "hh:mm:ss");
    match (date, time) {
        (true, true) => Some(DATE_TIME),
        (true, false) if serial.fract() != 0.0 => Some(DATE_TIME),
        (true, false) => Some("dd/mm/yyyy"),
        (false, true) => Some("hh:mm:ss"),
        _ => None,
    }
}

pub fn value_text(value: &Value) -> String {
    match value {
        Value::Blank => String::new(),
        // 15 significant digits, as Excel keeps: 4.4 + 7.2 reads 11,6, not 11,600000000000001.
        Value::Number(n) => format!("{n:.14e}")
            .parse::<f64>()
            .unwrap_or(*n)
            .to_string()
            .replace('.', ","),
        Value::Text(s) => s.clone(),
        Value::Logical(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
        Value::Error(e) => e.to_string(),
    }
}
pub fn input_text(cell: &Cell) -> String {
    match &cell.content {
        CellContent::Formula { source, .. } => format!("={source}"),
        // The apostrophe only where the text would otherwise be read back as something else
        // (a number, date, formula or logical); plain words show as typed, as in Excel.
        CellContent::Value(Value::Text(s)) if text_needs_apostrophe(s) => format!("'{s}"),
        CellContent::Value(Value::Text(s)) => s.clone(),
        CellContent::Value(v) => value_text(v),
        CellContent::Spill { value, .. } => value_text(value),
    }
}

/// Today's date (`time` false) or the time now (`time` true), written as `locale` writes it, so
/// the draft reads like what a person would type and is taken back as a date or a time.
pub fn stamp(locale: Option<&vietcell_i18n::Locale>, time: bool) -> String {
    use chrono::{Datelike, Timelike};
    let now = chrono::Local::now();
    if time {
        let twelve = locale.is_some_and(|l| l.clock == vietcell_i18n::Clock::Twelve);
        return if twelve {
            let (pm, hour) = now.hour12();
            let meridiem = locale.map_or(if pm { "PM" } else { "AM" }, |l| {
                if pm {
                    l.meridiem.1.as_str()
                } else {
                    l.meridiem.0.as_str()
                }
            });
            format!("{}:{:02} {}", hour, now.minute(), meridiem)
        } else {
            format!("{:02}:{:02}", now.hour(), now.minute())
        };
    }
    let (d, m, y) = (now.day(), now.month(), now.year());
    match locale.map_or(vietcell_i18n::DateOrder::DayMonthYear, |l| l.date_order) {
        vietcell_i18n::DateOrder::DayMonthYear => format!("{d:02}/{m:02}/{y}"),
        vietcell_i18n::DateOrder::MonthDayYear => format!("{m:02}/{d:02}/{y}"),
        vietcell_i18n::DateOrder::YearMonthDay => format!("{y}/{m:02}/{d:02}"),
    }
}

/// Keys that change a draft before its field sees them, while the field `id` has focus:
/// Alt+Enter breaks the line at the caret, Ctrl+; and Ctrl+Shift+; insert today's date and the
/// time now, and F4 cycles the reference at the caret through `A1`, `$A$1`, `A$1`, `$A1`.
/// Returns whether the draft changed.
pub fn edit_keys(
    ui: &egui::Ui,
    id: egui::Id,
    draft: &mut String,
    locale: Option<&vietcell_i18n::Locale>,
) -> bool {
    use egui::{Key, Modifiers};
    if !ui.memory(|m| m.has_focus(id)) {
        return false;
    }
    let (line_break, date, time, cycle) = ui.input_mut(|i| {
        let line_break = i.consume_key(Modifiers::ALT, Key::Enter);
        let time = i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Semicolon)
            || i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Colon)
            || i.consume_key(Modifiers::COMMAND, Key::Colon);
        let date = !time && i.consume_key(Modifiers::COMMAND, Key::Semicolon);
        let cycle = i.consume_key(Modifiers::NONE, Key::F4);
        (line_break, date, time, cycle)
    });
    if !(line_break || date || time || cycle) {
        return false;
    }
    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    let chars = draft.chars().count();
    let (start, end) = state.cursor.char_range().map_or((chars, chars), |r| {
        let (a, b) = (usize::from(r.primary.index), usize::from(r.secondary.index));
        (a.min(b).min(chars), a.max(b).min(chars))
    });
    let byte = |c: usize| draft.char_indices().nth(c).map_or(draft.len(), |(i, _)| i);
    let (caret, changed) = if cycle {
        match cycle_reference(draft, start) {
            Some((text, caret)) => {
                *draft = text;
                (caret, true)
            }
            None => (start, false),
        }
    } else {
        let insert = if line_break {
            "\n".to_owned()
        } else {
            stamp(locale, time)
        };
        let (from, to) = (byte(start), byte(end));
        draft.replace_range(from..to, &insert);
        (start + insert.chars().count(), true)
    };
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::one(
            egui::text::CCursor::new(caret),
        )));
    state.store(ui.ctx(), id);
    changed
}

/// The draft with the cell reference at `caret` (a char index, inside the reference or just
/// after it) moved to its next absolute form, and the caret just after that reference. `None`
/// when the draft is not a formula or no reference is at the caret.
pub fn cycle_reference(draft: &str, caret: usize) -> Option<(String, usize)> {
    if !draft.trim_start().starts_with('=') {
        return None;
    }
    let chars: Vec<char> = draft.chars().collect();
    let name_char = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    let tail = |k: usize| chars.get(k..).unwrap_or_default();
    let span =
        |a: usize, b: usize| -> String { chars.get(a..b).unwrap_or_default().iter().collect() };
    let mut in_text = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars.get(i).copied().unwrap_or_default();
        if c == '"' {
            in_text = !in_text;
            i += 1;
            continue;
        }
        let boundary = i == 0 || chars.get(i - 1).is_none_or(|&p| !name_char(p) && p != '$');
        if in_text || !boundary {
            i += 1;
            continue;
        }
        // `$`? letters{1,3} `$`? digits+
        let mut j = i;
        let column_dollar = chars.get(j) == Some(&'$');
        j += usize::from(column_dollar);
        let letters = tail(j)
            .iter()
            .take_while(|c| c.is_ascii_alphabetic())
            .count();
        if !(1..=3).contains(&letters) {
            i += 1;
            continue;
        }
        let column: String = span(j, j + letters);
        j += letters;
        let row_dollar = chars.get(j) == Some(&'$');
        j += usize::from(row_dollar);
        let digits = tail(j).iter().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            i += 1;
            continue;
        }
        let row: String = span(j, j + digits);
        j += digits;
        // A name such as `LOG10(` or `A1B` is not a reference.
        if chars.get(j).is_some_and(|&n| name_char(n) || n == '(') {
            i = j;
            continue;
        }
        if (i..=j).contains(&caret) {
            let (col_abs, row_abs) = match (column_dollar, row_dollar) {
                (false, false) => (true, true),
                (true, true) => (false, true),
                (false, true) => (true, false),
                (true, false) => (false, false),
            };
            let reference = format!(
                "{}{column}{}{row}",
                if col_abs { "$" } else { "" },
                if row_abs { "$" } else { "" }
            );
            let before = span(0, i);
            let after: String = tail(j).iter().collect();
            let caret = i + reference.chars().count();
            return Some((format!("{before}{reference}{after}"), caret));
        }
        i = j;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::cycle_reference;

    #[test]
    fn f4_cycles_through_the_four_forms() {
        let mut text = "=SUM(B2:B5)".to_owned();
        let mut seen = Vec::new();
        for _ in 0..4 {
            let (next, _) = cycle_reference(&text, 6).unwrap_or_default();
            text = next;
            seen.push(text.clone());
        }
        assert_eq!(
            seen,
            [
                "=SUM($B$2:B5)",
                "=SUM(B$2:B5)",
                "=SUM($B2:B5)",
                "=SUM(B2:B5)"
            ]
        );
    }

    #[test]
    fn f4_needs_a_reference_at_the_caret() {
        assert_eq!(cycle_reference("abc", 1), None);
        assert_eq!(cycle_reference("=LOG10(4)", 4), None);
        assert_eq!(cycle_reference("=\"A1\"", 3), None);
        assert_eq!(cycle_reference("=B2", 3), Some(("=$B$2".to_owned(), 5)));
        assert_eq!(
            cycle_reference("=Sheet1!C3+1", 10),
            Some(("=Sheet1!$C$3+1".to_owned(), 12))
        );
    }
}
