#![cfg(test)]
//! QA-FUZZ: hostile and random input. The property under test throughout is the architecture's
//! own promise: non-test code never panics -- bad input is refused or reported, the session
//! stays usable, and nothing hangs.

mod qa_common;
use qa_common::*;
use std::time::{Duration, Instant};
use vietcell_core::value::Value;
use vietcell_engine::cmd::{ParamKind, ParamValue, ParamValues};
use vietcell_io::text::{self, Encoding, TextOptions};

fn panicked(outcome: &vietcell_engine::cmd::CommandOutcome) -> bool {
    outcome
        .diagnostic
        .as_ref()
        .is_some_and(|d| format!("{d:?}").contains("Panicked"))
}

/// QA-FUZZ-001: deeply nested formulas are evaluated or refused -- never a crash or stack
/// overflow.
#[test]
fn qa_fuzz_deeply_nested_formulas_do_not_crash() {
    let mut s = session("en-US");
    for depth in [10usize, 100, 500, 2000] {
        let nested = format!("={}1{}", "(".repeat(depth), ")".repeat(depth));
        let outcome = try_put(&mut s, "A1", &nested);
        assert!(!panicked(&outcome), "parentheses depth {depth} panicked");
        let ifs = format!("={}0{}", "IF(TRUE,".repeat(depth), ",0)".repeat(depth));
        let outcome = try_put(&mut s, "A2", &ifs);
        assert!(!panicked(&outcome), "IF depth {depth} panicked");
        let sums = format!("={}1{}", "SUM(".repeat(depth), ")".repeat(depth));
        let outcome = try_put(&mut s, "A3", &sums);
        assert!(!panicked(&outcome), "SUM depth {depth} panicked");
    }
    put(&mut s, "B1", "=1+1");
    assert_eq!(value(&s, "B1"), Value::Number(2.0), "session still usable");
}

/// QA-FUZZ-002: malformed formulas are refused or produce an error value, never a crash, and
/// never corrupt the cell that was there.
#[test]
fn qa_fuzz_invalid_formulas_are_refused_cleanly() {
    let mut s = session("en-US");
    let hostile = [
        "=",
        "==",
        "=(",
        "=)",
        "=SUM(",
        "=SUM(1,,)",
        "=1++",
        "=A0",
        "=XFE1",
        "=A1048577",
        "=\"unterminated",
        "=#REF!+1",
        "={1,2",
        "=1/",
        "=SUM(A1:)",
        "=:A1",
        "=A1:B2:C3",
        "=LAMBDA(x)",
        "=LET(x)",
        "=1e999",
        "=-1e-999",
        "=Sheet9!A1",
        "='no sheet'!A1",
        "=INDIRECT(\"A\"&1/0)",
        "=\u{0}",
        "=\u{FEFF}SUM(1)",
        "=SUM(1;2)",
        "=𝔘(1)",
    ];
    for (i, text) in hostile.iter().enumerate() {
        put(&mut s, "C1", "giữ nguyên");
        let outcome = try_put(&mut s, "A1", text);
        assert!(!panicked(&outcome), "case {i} {text:?} panicked");
        assert_eq!(
            value(&s, "C1"),
            Value::Text("giữ nguyên".into()),
            "case {i}: an unrelated cell changed"
        );
    }
}

/// QA-FUZZ-003: a valid XLSX truncated at every length, and random bytes, are refused with an
/// error -- never a panic.
#[test]
fn qa_fuzz_truncated_and_random_files_are_refused() {
    let mut s = session("en-US");
    for r in 1..=20 {
        put(&mut s, &format!("A{r}"), &format!("Dòng {r}"));
        put(&mut s, &format!("B{r}"), &format!("=ROW()*{r}"));
    }
    let bytes = vietcell_io::spreadsheet::write(&vietcell_engine::cmd::file::export_book(
        book(&s),
        Default::default(),
    ))
    .expect("write");
    let step = (bytes.len() / 200).max(1);
    let mut cut = 0;
    while cut < bytes.len() {
        let slice = &bytes[..cut];
        let result = std::panic::catch_unwind(|| vietcell_io::spreadsheet::read(slice).is_ok());
        assert!(
            result.is_ok(),
            "reading {cut} of {} bytes panicked",
            bytes.len()
        );
        cut += step;
    }
    let mut rng = Rng::new(7);
    for i in 0..300 {
        let mut noise = bytes.clone();
        for _ in 0..(1 + rng.below(20)) {
            let at = rng.below(noise.len() as u64) as usize;
            noise[at] = rng.next() as u8;
        }
        let result = std::panic::catch_unwind(|| vietcell_io::spreadsheet::read(&noise).is_ok());
        assert!(result.is_ok(), "mutation {i} panicked");
    }

    // Through the command layer: a damaged file is a reported failure, never a crash.
    let dir = TempDir::new("fuzz");
    let broken = dir.file("hong.xlsx");
    std::fs::write(&broken, &bytes[..bytes.len() / 2]).expect("write broken file");
    let outcome = s.execute("file.open", path_param(&broken));
    assert!(!panicked(&outcome));
    assert!(
        !outcome.outcome.is_complete(),
        "a half file must not open as if fine"
    );
}

/// QA-FUZZ-004: CSV bytes decoded with the wrong encoding, or invalid in every encoding, never
/// panic.
#[test]
fn qa_fuzz_csv_with_wrong_or_invalid_encodings() {
    let samples: Vec<Vec<u8>> = vec![
        "Họ tên;Điểm\nNguyễn Văn Ánh;8,5\n".as_bytes().to_vec(),
        vec![0xFF, 0xFE, 0x41],
        vec![0xFE, 0xFF, 0x00],
        vec![0xEF, 0xBB],
        vec![0x80, 0x81, 0x82, 0xC0, 0xC1, 0xF5, 0xFF, b';', b'\n'],
        (0..=255u8).collect(),
        b"\"unterminated;quote\n".to_vec(),
        b";;;;;\n;;;\n\n\n".to_vec(),
        vec![b'a'; 100_000],
    ];
    for (i, bytes) in samples.iter().enumerate() {
        for encoding in [
            Encoding::Auto,
            Encoding::Utf8,
            Encoding::Utf16Le,
            Encoding::Utf16Be,
            Encoding::Windows1258,
            Encoding::Tcvn3,
            Encoding::Vni,
        ] {
            let options = TextOptions {
                encoding,
                ..TextOptions::default()
            };
            let result =
                std::panic::catch_unwind(|| text::read_with_details(bytes, &options).is_ok());
            assert!(result.is_ok(), "sample {i} as {encoding:?} panicked");
        }
    }
}

/// QA-FUZZ-005: unusual Unicode is stored and read back exactly, through a cell and an XLSX
/// round trip.
#[test]
fn qa_fuzz_unusual_unicode_survives_storage() {
    let mut s = session("en-US");
    let texts = [
        "e\u{0301}",                // decomposed é
        "\u{1EC7}",                 // precomposed ệ
        "\u{200B}\u{200C}\u{200D}", // zero-width characters
        "\u{202E}abc",              // right-to-left override
        "👨‍👩‍👧‍👦",                       // a ZWJ emoji sequence
        "𠜎𠜱𠝹",                   // CJK outside the BMP
        "\u{FFFD}",
        "a\tb",
        "&lt;&amp;]]>",
    ];
    for (i, text) in texts.iter().enumerate() {
        put(&mut s, &format!("A{}", i + 1), text);
    }
    let bytes = vietcell_io::spreadsheet::write(&vietcell_engine::cmd::file::export_book(
        book(&s),
        Default::default(),
    ))
    .expect("write");
    let read = vietcell_io::spreadsheet::read(&bytes)
        .expect("read")
        .workbook;
    for (i, text) in texts.iter().enumerate() {
        let address = cell(&format!("A{}", i + 1));
        let stored = read.sheets[0]
            .cells
            .iter()
            .find(|c| c.address == address)
            .map(|c| c.value.clone());
        assert_eq!(
            stored,
            Some(Value::Text((*text).into())),
            "text {i} {text:?} changed across save/open"
        );
    }
}

/// QA-FUZZ-006: a large sheet is entered, recalculated and saved within a bounded time.
#[test]
fn qa_fuzz_large_data_stays_within_time_bounds() {
    let mut s = session("en-US");
    let start = Instant::now();
    for r in 1..=5_000 {
        put(&mut s, &format!("A{r}"), &r.to_string());
    }
    put(&mut s, "B1", "=SUM(A1:A5000)");
    put(&mut s, "B2", "=AVERAGE(A1:A5000)");
    let entered = start.elapsed();
    assert_eq!(value(&s, "B1"), Value::Number(12_502_500.0));
    let save = Instant::now();
    let bytes = vietcell_io::spreadsheet::write(&vietcell_engine::cmd::file::export_book(
        book(&s),
        Default::default(),
    ))
    .expect("write");
    let read = vietcell_io::spreadsheet::read(&bytes).expect("read");
    let saved = save.elapsed();
    println!(
        "QA-FUZZ-006: 5000 entries in {entered:?}, save+read {} bytes in {saved:?}",
        bytes.len()
    );
    assert!(read.workbook.sheets[0].cells.len() >= 5_000);
    assert!(
        entered < Duration::from_secs(120),
        "5000 single-cell entries took {entered:?}"
    );
    assert!(saved < Duration::from_secs(30), "save+read took {saved:?}");
}

fn sample_text(rng: &mut Rng, name: &str) -> String {
    if name == "path" {
        // Never let a fuzzed path write outside a throwaway directory.
        return std::env::temp_dir()
            .join(format!("vietcell-qa-fuzz-{}.xlsx", rng.below(4)))
            .display()
            .to_string();
    }
    rng.pick(&[
        "",
        "A1",
        "A1:C3",
        "B",
        "2",
        "-1",
        "0",
        "999999999",
        "Nguyễn Văn Ánh",
        "=1/0",
        "A:asc",
        "Sheet1",
        "\u{0}",
        "x".repeat(5000).as_str(),
        "XFD1048576",
        "1:1",
    ])
    .to_string()
}

/// A parameter's name, kind and closed choices.
type Param = (&'static str, ParamKind, Vec<&'static str>);

/// QA-FUZZ-007: every registered command, called with random and empty parameters in random
/// order, never panics and never hangs.
#[test]
fn qa_fuzz_every_command_with_random_parameters_never_panics() {
    let mut rng = Rng::new(99);
    let mut s = session("vi-VN");
    for r in 1..=6 {
        put(&mut s, &format!("A{r}"), &(r * 3).to_string());
        put(&mut s, &format!("B{r}"), rng.pick(VIETNAMESE_TEXTS));
    }
    let specs: Vec<(String, Vec<Param>)> = s
        .registry()
        .specs()
        .map(|spec| {
            (
                spec.id.to_string(),
                spec.params
                    .iter()
                    .map(|p| (p.name, p.kind, p.choices.to_vec()))
                    .collect(),
            )
        })
        .collect();
    let mut panics = Vec::new();
    let mut slow = Vec::new();
    let mut calls = 0usize;
    for round in 0..3 {
        for (id, params) in &specs {
            // These start an external program or block on the real printer/clipboard of the
            // machine; they are covered by their own tests with fakes.
            if id.starts_with("app.") || id == "print.print" || id == "file.print" {
                continue;
            }
            let mut values = ParamValues::new();
            if round > 0 {
                for (name, kind, choices) in params {
                    if rng.chance(25) {
                        continue;
                    }
                    let v = match kind {
                        ParamKind::Number => ParamValue::Number(*rng.pick(&[
                            0.0,
                            1.0,
                            -1.0,
                            2.5,
                            1e300,
                            f64::NAN,
                            -0.0,
                            1_048_577.0,
                        ])),
                        ParamKind::Logical => ParamValue::Logical(rng.chance(50)),
                        ParamKind::Cell => {
                            ParamValue::Cell(cell(rng.pick(&["A1", "C3", "XFD1048576"])))
                        }
                        ParamKind::Choice => {
                            ParamValue::Choice(if choices.is_empty() || rng.chance(20) {
                                "khong-hop-le".into()
                            } else {
                                rng.pick(choices).to_string()
                            })
                        }
                        ParamKind::Range | ParamKind::Text => {
                            ParamValue::Text(sample_text(&mut rng, name))
                        }
                    };
                    values = values.with(*name, v);
                }
            }
            let start = Instant::now();
            let outcome = s.execute(id, values);
            calls += 1;
            if panicked(&outcome) {
                panics.push(format!("round {round}: {id} -> {:?}", outcome.diagnostic));
            }
            let took = start.elapsed();
            if took > Duration::from_secs(10) {
                slow.push(format!("{id} took {took:?}"));
            }
            // Keep a document open, so later commands have something to act on.
            if s.active_document().is_none() {
                s.execute("file.new", ParamValues::new());
            }
        }
    }
    for i in 0..4 {
        let _ =
            std::fs::remove_file(std::env::temp_dir().join(format!("vietcell-qa-fuzz-{i}.xlsx")));
    }
    println!("QA-FUZZ-007: {calls} calls over {} commands", specs.len());
    assert!(
        panics.is_empty(),
        "{} panic(s):\n{}",
        panics.len(),
        panics.join("\n")
    );
    assert!(slow.is_empty(), "slow commands:\n{}", slow.join("\n"));
}

/// QA-FUZZ-008: commands that scan a range finish promptly when given the whole sheet, and give
/// the same answer as for the data's own range (regression for the whole-sheet scans that took
/// 200-430 s: home.analyzeData, analysis.forecastSheet, review.translate, chart.insert).
#[test]
fn qa_fuzz_whole_sheet_ranges_are_scanned_only_where_there_is_data() {
    let cases: [(&str, &str); 4] = [
        ("home.analyzeData", "source"),
        ("analysis.forecastSheet", "values"),
        ("review.translate", "range"),
        ("chart.insert", "range"),
    ];
    let mut slow = Vec::new();
    for (id, param) in cases {
        let answer = |range: &str| {
            let mut s = session("vi-VN");
            put(&mut s, "A1", "Tháng");
            put(&mut s, "B1", "Doanh thu");
            for r in 2..=6 {
                put(&mut s, &format!("A{r}"), &format!("Tháng {r}"));
                put(&mut s, &format!("B{r}"), &(r * 10).to_string());
            }
            let start = Instant::now();
            let outcome = s.execute(
                id,
                ParamValues::new().with(param, ParamValue::Text(range.into())),
            );
            (start.elapsed(), format!("{:?}", outcome.outcome))
        };
        let (_, small) = answer("A1:B6");
        let (took, whole) = answer("A1:XFD1048576");
        if took > Duration::from_secs(5) {
            slow.push(format!("{id}: {took:?}"));
        }
        if id != "chart.insert" {
            assert_eq!(small, whole, "{id}: the whole sheet answers differently");
        }
    }
    assert!(slow.is_empty(), "{}", slow.join("\n"));
}
