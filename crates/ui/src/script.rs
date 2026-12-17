//! Command scripts typed in the window: one command per line, `id name=value ...`, the same
//! form `vietcell-cli script` reads, so a script written for one runs in the other.

use vietcell_core::addr::{CellAddr, RangeAddr};
use vietcell_engine::{
    cmd::{ParamKind, ParamValue, ParamValues},
    session::Session,
};

/// What the window opens with: a short script a person can run as it is or edit.
pub const EXAMPLE: &str = "# Ví dụ: ghi tiêu đề, số liệu và tính tổng\n\
cell.set cell=A1 text=\"Doanh thu\"\n\
cell.set cell=A2 text=120\n\
cell.set cell=A3 text=80\n\
cell.set cell=A4 text==SUM(A2:A3)\n";

/// One script line as a command and its parameters, or why it cannot be run.
pub fn parse(session: &Session, line: &str) -> Result<(String, ParamValues), String> {
    let mut words = words(line)
        .ok_or_else(|| "thiếu dấu nháy đóng".to_owned())?
        .into_iter();
    let id = words.next().ok_or_else(|| "dòng trống".to_owned())?;
    let spec = session
        .registry()
        .find(&id)
        .ok_or_else(|| format!("không có lệnh {id}"))?;
    let mut params = ParamValues::new();
    for word in words {
        let (name, text) = word
            .split_once('=')
            .ok_or_else(|| format!("{word} không có dạng tên=giá trị"))?;
        let declared = spec
            .params
            .iter()
            .find(|p| p.name == name)
            .ok_or_else(|| format!("lệnh {id} không có tham số {name}"))?;
        let value = match declared.kind {
            ParamKind::Number => ParamValue::Number(
                text.replace(',', ".")
                    .parse()
                    .map_err(|_| format!("{name} cần một số"))?,
            ),
            ParamKind::Text => ParamValue::Text(text.to_owned()),
            ParamKind::Logical => match text.to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" => ParamValue::Logical(true),
                "false" | "0" | "no" => ParamValue::Logical(false),
                _ => return Err(format!("{name} cần true hoặc false")),
            },
            ParamKind::Cell => ParamValue::Cell(
                text.parse::<CellAddr>()
                    .map_err(|e| format!("{name}: {e}"))?,
            ),
            ParamKind::Range => ParamValue::Range(
                text.parse::<RangeAddr>()
                    .map_err(|e| format!("{name}: {e}"))?,
            ),
            ParamKind::Choice => ParamValue::Choice(text.to_owned()),
        };
        params = params.with(name, value);
    }
    Ok((id, params))
}

/// Split a line on spaces, keeping quoted text (whole word or just a value) together.
fn words(line: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    let mut started = false;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                started = true;
            }
            None if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            None => {
                word.push(c);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return None;
    }
    if started {
        words.push(word);
    }
    Some(words)
}

#[cfg(test)]
mod tests {
    use super::words;

    #[test]
    fn quoted_values_stay_together() {
        assert_eq!(
            words("cell.set cell=A1 text=\"Doanh thu\"").unwrap(),
            vec!["cell.set", "cell=A1", "text=Doanh thu"]
        );
        assert!(words("cell.set text=\"open").is_none());
    }
}
