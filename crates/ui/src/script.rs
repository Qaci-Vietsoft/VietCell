//! Command scripts typed in the window: one command per line, `id name=value ...`, the same
//! form `vietcell-cli script` reads, so a script written for one runs in the other.

use vietcell_core::addr::{CellAddr, RangeAddr};
use vietcell_engine::{
    cmd::{ParamKind, ParamValue, ParamValues},
    session::Session,
};
use vietcell_i18n::{Catalogue, t};

/// What the window opens with: a short script a person can run as it is or edit. A key, so
/// the comment and the sample heading read in the interface language.
pub const EXAMPLE: &str = t!(r#"# Example: write a heading, figures and a total
cell.set cell=A1 text="Revenue"
cell.set cell=A2 text=120
cell.set cell=A3 text=80
cell.set cell=A4 text==SUM(A2:A3)
"#);

/// One script line as a command and its parameters, or why it cannot be run.
pub fn parse(
    session: &Session,
    cat: &Catalogue,
    line: &str,
) -> Result<(String, ParamValues), String> {
    let mut words = words(line)
        .ok_or_else(|| t!(cat, "missing closing quote").to_owned())?
        .into_iter();
    let id = words
        .next()
        .ok_or_else(|| t!(cat, "empty line").to_owned())?;
    let spec = session
        .registry()
        .find(&id)
        .ok_or_else(|| t!(cat, "no command {id}", id = &id).text)?;
    let mut params = ParamValues::new();
    for word in words {
        let (name, text) = word
            .split_once('=')
            .ok_or_else(|| t!(cat, "{word} is not in the form name=value", word = &word).text)?;
        let declared = spec.params.iter().find(|p| p.name == name).ok_or_else(|| {
            t!(
                cat,
                "command {id} has no parameter {name}",
                id = &id,
                name = name
            )
            .text
        })?;
        let value = match declared.kind {
            ParamKind::Number => ParamValue::Number(
                text.replace(',', ".")
                    .parse()
                    .map_err(|_| t!(cat, "{name} needs a number", name = name).text)?,
            ),
            ParamKind::Text => ParamValue::Text(text.to_owned()),
            ParamKind::Logical => match text.to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" => ParamValue::Logical(true),
                "false" | "0" | "no" => ParamValue::Logical(false),
                _ => return Err(t!(cat, "{name} needs true or false", name = name).text),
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
pub fn rule_label(cat: &Catalogue, rule: &vietcell_model::cf::Rule) -> String {
    use vietcell_model::cf::{
        RuleKind,
        kinds::{Compare, Kind},
    };
    let value = |v: &vietcell_core::value::Value| vietcell_model::display::plain(v);
    let what = match &rule.kind {
        RuleKind::Condition(kind) => match kind {
            Kind::Comparison { op, first, second } => {
                let op_text = cat.translate(match op {
                    Compare::Greater => t!("greater than"),
                    Compare::GreaterOrEqual => t!("greater than or equal to"),
                    Compare::Less => t!("less than"),
                    Compare::LessOrEqual => t!("less than or equal to"),
                    Compare::Equal => t!("equal to"),
                    Compare::NotEqual => t!("not equal to"),
                    Compare::Between => t!("between"),
                    Compare::NotBetween => t!("not between"),
                });
                match second {
                    Some(s) => {
                        t!(
                            cat,
                            "Value {op} {first} and {second}",
                            op = op_text,
                            first = value(first),
                            second = value(s),
                        )
                        .text
                    }
                    None => {
                        t!(
                            cat,
                            "Value {op} {first}",
                            op = op_text,
                            first = value(first)
                        )
                        .text
                    }
                }
            }
            Kind::Text { needle, .. } => t!(cat, "Text contains “{needle}”", needle = needle).text,
            Kind::Blank { blank: true } => t!(cat, "Blank cells").to_owned(),
            Kind::Blank { blank: false } => t!(cat, "Non-blank cells").to_owned(),
            Kind::Error { error: true } => t!(cat, "Error cells").to_owned(),
            Kind::Error { error: false } => t!(cat, "Cells without errors").to_owned(),
            Kind::DatePeriod(_) => t!(cat, "Dates occurring in a period").to_owned(),
            Kind::Rank {
                from_top,
                count,
                percent,
            } => {
                let percent = if *percent { "%" } else { "" };
                if *from_top {
                    t!(
                        cat,
                        "Top {count}{percent}",
                        count = count,
                        percent = percent
                    )
                    .text
                } else {
                    t!(
                        cat,
                        "Bottom {count}{percent}",
                        count = count,
                        percent = percent
                    )
                    .text
                }
            }
            Kind::Average { above: true, .. } => t!(cat, "Above average").to_owned(),
            Kind::Average { above: false, .. } => t!(cat, "Below average").to_owned(),
            Kind::Duplicate { duplicate: true } => t!(cat, "Duplicate values").to_owned(),
            Kind::Duplicate { duplicate: false } => t!(cat, "Unique values").to_owned(),
            Kind::Formula { source } => t!(cat, "Formula: ={source}", source = source).text,
        },
        RuleKind::DataBar(_) => t!(cat, "Data bar").to_owned(),
        RuleKind::ColorScale(_) => t!(cat, "Color scale").to_owned(),
        RuleKind::IconSet(_) => t!(cat, "Icon set").to_owned(),
    };
    let ranges: Vec<String> = rule.ranges.iter().map(|r| r.to_a1()).collect();
    format!("{what} — {}", ranges.join(", "))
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
