#![cfg(test)]
//! QA-PROP: property-based tests. Each property runs over many seeds of a small, deterministic
//! generator (`qa_common::Rng`); a failure prints the seed, so it replays exactly.

mod qa_common;
use qa_common::*;
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{ParamValue, ParamValues},
};

const SEEDS: u64 = 40;

fn undo_len(s: &Session) -> usize {
    s.active_document().unwrap().history().undo_len()
}

fn random_entry(rng: &mut Rng) -> String {
    match rng.below(7) {
        0 => format!("{}", rng.below(2000) as i64 - 1000),
        1 => format!("{},{}", rng.below(1000), rng.below(100)),
        2 => rng.pick(VIETNAMESE_TEXTS).to_string(),
        3 => "TRUE".to_owned(),
        4 => format!("=A1+{}", rng.below(10)),
        5 => format!("=SUM(A1:A{})", 1 + rng.below(10)),
        _ => String::new(),
    }
}

fn random_cell(rng: &mut Rng) -> String {
    format!("{}{}", rng.pick(&["A", "B", "C", "D"]), 1 + rng.below(12))
}

/// QA-PROP-001: any sequence of editing operations is fully reversed by as many undos.
#[test]
fn qa_prop_undo_after_any_operation_sequence_restores_the_original() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let mut s = session("vi-VN");
        for r in 1..=8 {
            put(&mut s, &format!("A{r}"), &format!("{}", r * 10));
            put(&mut s, &format!("B{r}"), rng.pick(VIETNAMESE_TEXTS));
        }
        let original = s.active_document().unwrap().content_snapshot();
        let start = undo_len(&s);
        let mut log = Vec::new();
        for _ in 0..12 {
            let (id, params) = match rng.below(8) {
                0 | 1 => {
                    let address = random_cell(&mut rng);
                    let text = random_entry(&mut rng);
                    log.push(format!("set {address}={text}"));
                    (
                        "cell.set",
                        ParamValues::new()
                            .with("cell", ParamValue::Cell(cell(&address)))
                            .with("text", ParamValue::Text(text)),
                    )
                }
                2 => {
                    let at = 1 + rng.below(10);
                    log.push(format!("row.insert {at}"));
                    (
                        "row.insert",
                        ParamValues::new().with("at", ParamValue::Text(at.to_string())),
                    )
                }
                3 => {
                    let at = 1 + rng.below(10);
                    log.push(format!("row.delete {at}"));
                    (
                        "row.delete",
                        ParamValues::new().with("at", ParamValue::Text(at.to_string())),
                    )
                }
                4 => {
                    log.push("column.insert B".into());
                    (
                        "column.insert",
                        ParamValues::new().with("at", ParamValue::Text("B".into())),
                    )
                }
                5 => {
                    let address = random_cell(&mut rng);
                    select(&mut s, &address, &format!("{address}:{address}"));
                    log.push(format!("bold {address}"));
                    ("home.bold", ParamValues::new())
                }
                6 => {
                    log.push("sort A1:B8 desc".into());
                    (
                        "data.sort",
                        ParamValues::new()
                            .with("keys", ParamValue::Text("A:desc".into()))
                            .with("range", ParamValue::Text("A1:B8".into()))
                            .with("expand", ParamValue::Choice("no".into())),
                    )
                }
                _ => {
                    log.push("clear A1:B3".into());
                    select(&mut s, "A1", "A1:B3");
                    ("home.clear", ParamValues::new())
                }
            };
            let _ = s.execute(id, params);
        }
        let mut guard = 0;
        while undo_len(&s) > start && guard < 100 {
            s.execute("history.undo", ParamValues::new());
            guard += 1;
        }
        let now = s.active_document().unwrap().content();
        assert!(
            original.same_content(now),
            "seed {seed}: undo did not restore the original after {log:?}"
        );
    }
}

/// QA-PROP-002: XLSX save/open keeps every value of a random grid.
#[test]
fn qa_prop_save_open_never_loses_a_value() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(1000 + seed);
        let mut s = session("en-US");
        let mut written = Vec::new();
        for _ in 0..25 {
            let address = format!(
                "{}{}",
                rng.pick(&["A", "B", "C", "D", "E", "F"]),
                1 + rng.below(30)
            );
            let text = match rng.below(6) {
                0 => format!("{}", (rng.next() % 2_000_000) as i64 - 1_000_000),
                1 => format!("{}.{}", rng.below(100_000), rng.below(1000)),
                2 => rng.pick(VIETNAMESE_TEXTS).to_string(),
                3 => "FALSE".into(),
                4 => format!("-{}e-5", 1 + rng.below(9)),
                _ => format!("ghi chú {}", rng.below(100)),
            };
            put(&mut s, &address, &text);
            written.push(address);
        }
        let bytes = vietcell_io::spreadsheet::write(&vietcell_engine::cmd::file::export_book(
            book(&s),
            Default::default(),
        ))
        .expect("write");
        let read = vietcell_io::spreadsheet::read(&bytes)
            .expect("read")
            .workbook;
        let sheet = &read.sheets[0];
        for address in written {
            let want = value(&s, &address);
            let got = sheet
                .cells
                .iter()
                .find(|c| c.address == cell(&address))
                .map(|c| c.value.clone())
                .unwrap_or(Value::Blank);
            assert_eq!(
                show(&want),
                show(&got),
                "seed {seed}: {address} changed across save/open"
            );
        }
    }
}

/// QA-PROP-003: sorting never loses or duplicates a record, and orders the numeric key.
#[test]
fn qa_prop_sort_keeps_every_record_exactly_once() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(2000 + seed);
        let mut s = session("en-US");
        let rows = 2 + rng.below(18) as usize;
        let mut records = Vec::new();
        for r in 1..=rows {
            let key = (rng.below(50) as i64) - 25;
            let name = rng.pick(VIETNAMESE_TEXTS).to_string();
            put(&mut s, &format!("A{r}"), &key.to_string());
            put(&mut s, &format!("B{r}"), &name);
            records.push((key.to_string(), format!("\"{name}\"")));
        }
        let descending = rng.chance(50);
        ok(
            &mut s,
            "data.sort",
            ParamValues::new()
                .with(
                    "keys",
                    ParamValue::Text(if descending { "A:desc" } else { "A:asc" }.into()),
                )
                .with("range", ParamValue::Text(format!("A1:B{rows}")))
                .with("expand", ParamValue::Choice("no".into())),
        );
        let mut after = Vec::new();
        let mut keys = Vec::new();
        for r in 1..=rows {
            let key = value(&s, &format!("A{r}"));
            if let Value::Number(n) = key {
                keys.push(n);
            }
            after.push((show(&key), show(&value(&s, &format!("B{r}")))));
        }
        let mut a = records.clone();
        let mut b = after.clone();
        a.sort();
        b.sort();
        assert_eq!(a, b, "seed {seed}: records lost or duplicated");
        let ordered = keys.windows(2).all(|w| {
            if descending {
                w[0] >= w[1]
            } else {
                w[0] <= w[1]
            }
        });
        assert!(ordered, "seed {seed}: keys not ordered: {keys:?}");
    }
}

/// QA-PROP-004: inserting and deleting rows keeps every formula pointing at the same data.
/// Column B holds `=A<r>*2` beside each value and E1 holds `=SUM(A1:A20)`; after random row
/// operations every B equals twice its A and E1 equals the sum of the values that remain.
#[test]
fn qa_prop_row_insert_delete_rewrites_references() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(3000 + seed);
        let mut s = session("en-US");
        let mut model: Vec<Option<f64>> = Vec::new();
        for r in 1..=20 {
            let v = (rng.below(100) + 1) as f64;
            put(&mut s, &format!("A{r}"), &v.to_string());
            put(&mut s, &format!("B{r}"), &format!("=A{r}*2"));
            model.push(Some(v));
        }
        put(&mut s, "E1", "=SUM(A1:A20)");
        let mut log = Vec::new();
        for _ in 0..8 {
            // Rows 2..=len keep E1 (row 1) in place and stay inside the summed range.
            let at = 2 + rng.below(model.len().max(2) as u64 - 1) as usize;
            if rng.chance(50) {
                ok(
                    &mut s,
                    "row.insert",
                    ParamValues::new().with("at", ParamValue::Text(at.to_string())),
                );
                model.insert(at - 1, None);
                log.push(format!("insert {at}"));
            } else {
                ok(
                    &mut s,
                    "row.delete",
                    ParamValues::new().with("at", ParamValue::Text(at.to_string())),
                );
                model.remove(at - 1);
                log.push(format!("delete {at}"));
            }
        }
        for (i, v) in model.iter().enumerate() {
            let r = i + 1;
            if let Some(v) = v {
                assert_eq!(
                    value(&s, &format!("B{r}")),
                    Value::Number(v * 2.0),
                    "seed {seed} row {r} after {log:?}"
                );
            }
        }
        let total: f64 = model.iter().flatten().sum();
        assert_eq!(
            value(&s, "E1"),
            Value::Number(total),
            "seed {seed}: SUM after {log:?}"
        );
    }
}

/// QA-PROP-005: a random dependency chain recalculates to the model's values in automatic
/// mode, and in manual mode only after recalculation.
#[test]
fn qa_prop_recalculation_follows_the_calculation_mode() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(4000 + seed);
        let mut s = session("en-US");
        let manual = rng.chance(50);
        if manual {
            ok(
                &mut s,
                "formula.calculationMode",
                ParamValues::new().with("mode", ParamValue::Choice("manual".into())),
            );
        }
        let a = rng.below(100) as f64;
        put(&mut s, "A1", &a.to_string());
        let mut expected = vec![a];
        for r in 2..=10 {
            let k = (rng.below(5) + 1) as f64;
            put(&mut s, &format!("A{r}"), &format!("=A{}+{k}", r - 1));
            expected.push(expected[r - 2] + k);
        }
        let new_a = rng.below(100) as f64 + 1000.0;
        put(&mut s, "A1", &new_a.to_string());
        let delta = new_a - a;
        if manual {
            ok(&mut s, "formula.recalculate", ParamValues::new());
        }
        for r in 2..=10 {
            assert_eq!(
                value(&s, &format!("A{r}")),
                Value::Number(expected[r - 1] + delta),
                "seed {seed} manual={manual} A{r}"
            );
        }
    }
}
