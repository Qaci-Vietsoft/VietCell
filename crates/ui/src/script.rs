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
    use super::{moved, words};
    use vietcell_engine::cmd::{ParamValue, ParamValues};

    #[test]
    fn recorded_addresses_follow_the_active_cell() {
        let params = ParamValues::new()
            .with("cell", ParamValue::Cell("M2".parse().unwrap()))
            .with("range", ParamValue::Text("M2:N3".to_owned()))
            .with("text", ParamValue::Text("B2".to_owned()));
        let out = moved(&params, 3, -10);
        assert_eq!(
            out.get("cell"),
            Some(&ParamValue::Cell("C5".parse().unwrap()))
        );
        assert_eq!(
            out.get("range"),
            Some(&ParamValue::Text("C5:D6".to_owned()))
        );
        // Text typed into a cell is not an address to move.
        assert_eq!(out.get("text"), Some(&ParamValue::Text("B2".to_owned())));
    }

    #[test]
    fn quoted_values_stay_together() {
        assert_eq!(
            words("cell.set cell=A1 text=\"Doanh thu\"").unwrap(),
            vec!["cell.set", "cell=A1", "text=Doanh thu"]
        );
        assert!(words("cell.set text=\"open").is_none());
    }
}

/// Parameter names whose text is a cell or range address, and so moves with a macro.
const ADDRESS_NAMES: &[&str] = &[
    "cell",
    "range",
    "target",
    "source",
    "anchor",
    "destination",
    "at",
];

/// A recorded command's parameters with every cell and range moved by `rows` and `columns`.
/// An address that would leave the grid is left where it was.
pub fn moved(params: &ParamValues, rows: i64, columns: i64) -> ParamValues {
    if rows == 0 && columns == 0 {
        return params.clone();
    }
    let move_cell = |c: CellAddr| c.offset(rows, columns).unwrap_or(c);
    let move_range = |r: RangeAddr| match (
        r.first().offset(rows, columns),
        r.second().offset(rows, columns),
    ) {
        (Ok(a), Ok(b)) => RangeAddr::new(a, b),
        _ => r,
    };
    let mut out = params.clone();
    for name in params.names() {
        let Some(value) = params.get(name) else {
            continue;
        };
        let changed = match value {
            ParamValue::Cell(c) => Some(ParamValue::Cell(move_cell(*c))),
            ParamValue::Range(r) => Some(ParamValue::Range(move_range(*r))),
            ParamValue::Text(text) if ADDRESS_NAMES.contains(&name) => {
                if let Ok(r) = text.parse::<RangeAddr>() {
                    Some(ParamValue::Text(move_range(r).to_a1()))
                } else if let Ok(c) = text.parse::<CellAddr>() {
                    Some(ParamValue::Text(move_cell(c).to_a1()))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(changed) = changed {
            out = out.with(name, changed);
        }
    }
    out
}

/// A conditional formatting rule in words, for the Manage Rules list: what it tests and where.
pub fn rule_label(rule: &vietcell_model::cf::Rule) -> String {
    use vietcell_model::cf::{
        RuleKind,
        kinds::{Compare, Kind},
    };
    let value = |v: &vietcell_core::value::Value| vietcell_model::display::plain(v);
    let what = match &rule.kind {
        RuleKind::Condition(kind) => match kind {
            Kind::Comparison { op, first, second } => {
                let op_text = match op {
                    Compare::Greater => "lớn hơn",
                    Compare::GreaterOrEqual => "lớn hơn hoặc bằng",
                    Compare::Less => "nhỏ hơn",
                    Compare::LessOrEqual => "nhỏ hơn hoặc bằng",
                    Compare::Equal => "bằng",
                    Compare::NotEqual => "khác",
                    Compare::Between => "trong khoảng",
                    Compare::NotBetween => "ngoài khoảng",
                };
                match second {
                    Some(s) => format!("Giá trị {op_text} {} và {}", value(first), value(s)),
                    None => format!("Giá trị {op_text} {}", value(first)),
                }
            }
            Kind::Text { needle, .. } => format!("Văn bản có “{needle}”"),
            Kind::Blank { blank: true } => "Ô trống".to_owned(),
            Kind::Blank { blank: false } => "Ô không trống".to_owned(),
            Kind::Error { error: true } => "Ô lỗi".to_owned(),
            Kind::Error { error: false } => "Ô không lỗi".to_owned(),
            Kind::DatePeriod(_) => "Ngày trong khoảng thời gian".to_owned(),
            Kind::Rank {
                from_top,
                count,
                percent,
            } => format!(
                "{} {count}{}",
                if *from_top {
                    "Lớn nhất"
                } else {
                    "Nhỏ nhất"
                },
                if *percent { "%" } else { "" }
            ),
            Kind::Average { above: true, .. } => "Trên trung bình".to_owned(),
            Kind::Average { above: false, .. } => "Dưới trung bình".to_owned(),
            Kind::Duplicate { duplicate: true } => "Giá trị trùng lặp".to_owned(),
            Kind::Duplicate { duplicate: false } => "Giá trị duy nhất".to_owned(),
            Kind::Formula { source } => format!("Công thức: ={source}"),
        },
        RuleKind::DataBar(_) => "Thanh dữ liệu".to_owned(),
        RuleKind::ColorScale(_) => "Thang màu".to_owned(),
        RuleKind::IconSet(_) => "Bộ biểu tượng".to_owned(),
    };
    let ranges: Vec<String> = rule.ranges.iter().map(|r| r.to_a1()).collect();
    format!("{what} — {}", ranges.join(", "))
}
