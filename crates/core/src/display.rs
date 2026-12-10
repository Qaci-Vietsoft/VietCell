//! Vietnamese display for the number formats offered by the initial Home controls.
//! Other imported format codes remain stored verbatim for XLSX exchange.
use crate::{
    serial::{self, DateSystem},
    value::Value,
};
pub fn value(value: &Value, code: &str, system: DateSystem) -> String {
    match value {
        Value::Blank => String::new(),
        Value::Text(s) => s.clone(),
        Value::Logical(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
        Value::Error(e) => e.interchange_text().to_owned(),
        Value::Number(n) => number(*n, code, system),
    }
}
pub fn number(n: f64, code: &str, system: DateSystem) -> String {
    if code == "General" || code == "@" {
        return n.to_string().replace('.', ",");
    }
    if code.starts_with("dd/mm/yyyy")
        && let Ok(date) = serial::date_from_serial(n.floor() as i64, system)
    {
        let written = date.written();
        let mut parts = written.split('-');
        let year = parts.next().unwrap_or_default();
        let month = parts.next().unwrap_or_default();
        let day = parts.next().unwrap_or_default();
        let mut text = format!("{day}/{month}/{year}");
        if code.contains("hh:mm:ss")
            && let Ok(time) = serial::time_from_serial(n)
        {
            text.push(' ');
            text.push_str(&time.to_string());
        }
        return text;
    }
    if code == "hh:mm:ss"
        && let Ok(time) = serial::time_from_serial(n)
    {
        return time.to_string();
    }
    let numeric = code.starts_with('0') || code.starts_with("#,##0");
    if !numeric {
        return n.to_string().replace('.', ",");
    }
    let decimals = code
        .split_once('.')
        .map_or(0, |(_, tail)| {
            tail.chars().take_while(|c| matches!(c, '0' | '#')).count()
        })
        .min(8);
    let scaled = if code.contains('%') { n * 100.0 } else { n };
    let text = format!("{scaled:.decimals$}");
    let (whole, fraction) = text
        .split_once('.')
        .map_or((text.as_str(), None), |(a, b)| (a, Some(b)));
    let mut output = String::new();
    if code.contains("#,##") {
        let digits = whole.trim_start_matches('-');
        if whole.starts_with('-') {
            output.push('-');
        }
        for (at, c) in digits.chars().enumerate() {
            if at > 0 && (digits.len() - at).is_multiple_of(3) {
                output.push('.');
            }
            output.push(c);
        }
    } else {
        output.push_str(whole);
    }
    if let Some(f) = fraction {
        output.push(',');
        output.push_str(f);
    }
    if code.contains('%') {
        output.push('%');
    }
    if code.contains('₫') {
        output.push_str(" ₫");
    }
    output
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vietnamese_home_formats_and_date_epochs_are_consistent() {
        assert_eq!(
            number(12500.5, "#,##0.00\" ₫\"", DateSystem::Y1900),
            "12.500,50 ₫"
        );
        assert_eq!(number(0.125, "0.00%", DateSystem::Y1900), "12,50%");
        assert_eq!(number(-1234.5, "#,##0.00", DateSystem::Y1900), "-1.234,50");
        assert_eq!(number(60.0, "dd/mm/yyyy", DateSystem::Y1900), "29/02/1900");
        assert_eq!(number(0.0, "dd/mm/yyyy", DateSystem::Y1904), "01/01/1904");
    }
}
