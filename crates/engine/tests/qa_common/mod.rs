//! Shared helpers for the `qa_*` deep-testing suites. Every helper drives the real engine through
//! `Session::execute` -- nothing here reaches past the command layer or mocks engine logic.
#![allow(dead_code)]

use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
};
use vietcell_model::{Workbook, cells::CellContent, sheet::Sheet};

/// A session with one new workbook under the given locale (`vi-VN` or `en-US`), chosen
/// explicitly so results never depend on the machine running the tests.
pub fn session(locale: &str) -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    ok(&mut s, "file.new", ParamValues::new());
    ok(
        &mut s,
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text(locale.to_owned())),
    );
    s
}

pub fn cell(text: &str) -> CellAddr {
    text.parse()
        .unwrap_or_else(|e| panic!("`{text}` is not a cell: {e}"))
}

/// Run a command that must complete; the outcome is returned for further checks.
pub fn ok(s: &mut Session, id: &str, params: ParamValues) -> CommandOutcome {
    let outcome = s.execute(id, params);
    assert!(
        outcome.outcome.is_complete(),
        "{id} must succeed: {outcome:?}"
    );
    outcome
}

pub fn put(s: &mut Session, address: &str, text: &str) {
    ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.to_owned())),
    );
}

/// `cell.set` without requiring success, for inputs that may be rejected.
pub fn try_put(s: &mut Session, address: &str, text: &str) -> CommandOutcome {
    s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.to_owned())),
    )
}

pub fn select(s: &mut Session, active: &str, range: &str) {
    ok(
        s,
        "selection.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(active)))
            .with("range", ParamValue::Text(range.to_owned())),
    );
}

pub fn book(s: &Session) -> &Workbook {
    s.active_document()
        .expect("a document is open")
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .expect("the document is a workbook")
}

pub fn first_sheet(s: &Session) -> &Sheet {
    book(s).sheets().first().expect("a sheet")
}

pub fn value(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

pub fn value_on(s: &Session, sheet: &str, address: &str) -> Value {
    book(s)
        .sheet_named(sheet)
        .unwrap_or_else(|| panic!("no sheet {sheet}"))
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

pub fn formula(s: &Session, address: &str) -> Option<String> {
    match &first_sheet(s).cells.get(cell(address)).content {
        CellContent::Formula { source, .. } => Some(source.clone()),
        _ => None,
    }
}

/// A value as a comparable text: numbers keep full precision, errors use their code (`#N/A`).
pub fn show(v: &Value) -> String {
    match v {
        Value::Blank => "<blank>".to_owned(),
        Value::Number(n) => format!("{n}"),
        Value::Text(t) => format!("\"{t}\""),
        Value::Logical(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
        Value::Error(e) => e.to_string(),
    }
}

/// A fresh temporary directory removed when dropped.
pub struct TempDir(pub PathBuf);
static NEXT: AtomicU64 = AtomicU64::new(0);
impl TempDir {
    pub fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "vietcell-qa-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        Self(dir)
    }
    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn path_param(path: &std::path::Path) -> ParamValues {
    ParamValues::new().with("path", ParamValue::Text(path.display().to_string()))
}

/// A small, dependency-free, seeded generator (xorshift64*), so every property and fuzz run is
/// reproducible from the seed printed in its failure message.
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// A value in `0..n` (n > 0).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
    pub fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

/// Text that exercises Vietnamese and other non-ASCII handling.
pub const VIETNAMESE_TEXTS: &[&str] = &[
    "Nguyễn Văn Ánh",
    "Trần Thị Bích Ngọc",
    "Đặng Quốc Đạt",
    "Hồ Chí Minh",
    "Lê Thị Ượt",
    "Phạm Ỷ Lan",
    "Ngô Quyền",
    "ĐƯỜNG LÁNG",
    "Hà Nội, Việt Nam",
    "số 1.234,5 không phải số",
];
