//! QA độc lập (agent): kiểm tra "không ghi gì, không thêm bước hoàn tác" cho các đường ghi
//! ngoài danh sách của scenario test, qua Session::execute với tham số dạng văn bản (như CLI).
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{Session, cmd::{self, CommandOutcome, ParamValues}};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;

fn session() -> Session {
    let registry = cmd::workbook::registry().expect("registry");
    let mut s = Session::new(registry).expect("session");
    let o = s.execute("file.new", ParamValues::new());
    assert!(o.outcome.is_complete());
    s
}
fn exec(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> CommandOutcome {
    let spec = s.registry().find(id).unwrap_or_else(|| panic!("{id}"));
    let p = ParamValues::from_text(spec.params, pairs.iter().copied()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
    s.execute(id, p)
}
fn ok(s: &mut Session, id: &str, pairs: &[(&str, &str)]) {
    let o = exec(s, id, pairs);
    assert!(o.outcome.is_complete(), "{id} {pairs:?}: {o:?}");
}
fn sel(s: &mut Session, r: &str) { let a = r.split(':').next().unwrap(); ok(s, "selection.set", &[("cell", a), ("range", r)]); }
fn book(s: &Session) -> &Workbook { s.active_document().unwrap().content().as_any().downcast_ref::<Workbook>().unwrap() }
fn undo_len(s: &Session) -> usize { s.active_document().unwrap().history().undo_len() }
fn val(s: &Session, a: &str) -> Value { let c: CellAddr = a.parse().unwrap(); book(s).sheets()[0].cells.get(c).cached_value().clone() }
fn vi(o: &CommandOutcome) -> String { o.format(&Catalogue::vietnamese().unwrap()).text }

/// Cố định: A1=10 (định dạng 0.0, căn trên, thụt lề, đậm), A2=20, A3=30, B1=khoá, C1..C3 tên,
/// D1=An, E1 ô chọn, F1=keep, G1==A1*2, D5 đậm, C5 =1 đã sao chép; trang bảo vệ mặc định.
fn fixture(extra: &[(&str, &[(&str, &str)])]) -> Session {
    let mut s = session();
    for (a, t) in [("A1","10"),("A2","20"),("A3","30"),("B1","khoá"),("C1","Nguyen An"),("C2","Tran Binh"),("C3","Le Cuong"),("D1","An"),("F1","keep"),("G1","=A1*2"),("C5","1"),("H1","  a  b  ")] {
        ok(&mut s, "cell.set", &[("cell", a), ("text", t)]);
    }
    sel(&mut s, "A1");
    for id in ["home.alignTop", "home.increaseIndent", "home.bold"] { ok(&mut s, id, &[]); }
    ok(&mut s, "home.numberFormat", &[("code", "0.0")]);
    ok(&mut s, "insert.checkbox", &[("range", "E1")]);
    sel(&mut s, "D5"); ok(&mut s, "home.bold", &[]);
    sel(&mut s, "C5"); ok(&mut s, "edit.copy", &[]);
    for (id, p) in extra { ok(&mut s, id, p); }
    ok(&mut s, "review.protectSheet", &[]);
    s
}

const CASES: &[(&str, &str, &[(&str, &str)])] = &[
    ("A1", "home.italic", &[]), ("A1", "home.underline", &[]), ("A1", "home.strikethrough", &[]),
    ("A1", "home.fontName", &[("font", "Arial")]), ("A1", "home.fontSize", &[("size", "20")]),
    ("A1", "home.fontColor", &[("colour", "#FF0000")]), ("A1", "home.fillColor", &[("colour", "#FFFF00")]),
    ("A1", "home.borders", &[("preset", "all")]), ("A1", "home.alignBottom", &[]), ("A1", "home.decreaseIndent", &[]),
    ("A1", "home.wrapText", &[]), ("A1", "home.orientation", &[("angle", "45")]), ("A1", "home.currency", &[]),
    ("A1", "home.percent", &[]), ("A1", "home.decimalIncrease", &[]), ("A1", "home.cellStyle", &[("name", "Good")]),
    ("A1", "edit.formatPainter", &[("source", "D5")]), ("A1", "edit.paste", &[("useInternal", "true")]),
    ("A1", "edit.pasteSpecial", &[("what", "values"), ("operation", "add")]),
    ("A1:B1", "home.mergeAcross", &[]), ("A4", "home.autoSum", &[]),
    ("A1", "formula.insertFunction", &[("formula", "=SUM(A2:A3)")]),
    ("D1:D3", "data.flashFill", &[("range", "D1:D3")]), ("H1", "data.trimWhitespace", &[("range", "H1")]),
    ("A1", "whatif.goalSeek", &[("targetCell", "G1"), ("targetValue", "50"), ("changingCell", "A1")]),
    ("B1", "review.changeSpelling", &[("cell", "B1"), ("from", "khoá"), ("to", "khoa"), ("all", "false")]),
    ("B1", "review.translate", &[("range", "B1"), ("destination", "F1")]),
    ("A1", "data.consolidate", &[("sources", "A1:A3"), ("destination", "F1")]),
    ("A1", "analysis.describe", &[("range", "A1:A3"), ("destination", "F1")]),
    ("E1", "cell.toggleCheckbox", &[("cell", "E1")]),
    ("A1:A3", "data.removeDuplicates", &[("range", "A1:A3")]),
    ("A1:B3", "data.subtotal", &[("range", "A1:B3")]),
    ("A1", "insert.symbol", &[("symbol", "Ω")]),
    ("A1", "insert.removeHyperlink", &[]), ("A1", "insert.removeNote", &[]),
    ("A1", "home.clearRules", &[("scope", "selection")]),
];

#[test]
fn qa_extra_write_paths_write_nothing_and_add_no_undo_step() {
    let mut report = Vec::new();
    for (range, id, pairs) in CASES {
        let mut s = fixture(&[]);
        sel(&mut s, range);
        let before = book(&s).clone();
        let u = undo_len(&s);
        let o = exec(&mut s, id, pairs);
        let failed = o.outcome.kind() == "failed";
        let same = book(&s) == &before;
        let undo_same = undo_len(&s) == u;
        report.push(format!("{}\t{id} {pairs:?}\tkind={}\tunchanged={same}\tundo_unchanged={undo_same}\t{}",
            if same && undo_same { "OK" } else { "BAD" }, o.outcome.kind(), vi(&o)));
        let _ = failed;
    }
    for r in &report { println!("{r}"); }
    assert!(report.iter().all(|r| r.starts_with("OK")), "xem bảng trên");
}

#[test]
fn qa_refused_command_then_undo_reverts_previous_step_only() {
    // A2 mở khoá; ghi A2=5 sau khi bảo vệ (một bước hoàn tác), lệnh bị từ chối, rồi hoàn tác.
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.lockCell", &[("range", "A2"), ("locked", "false")]);
    ok(&mut s, "review.protectSheet", &[]);
    ok(&mut s, "cell.set", &[("cell", "A2"), ("text", "5")]);
    let u = undo_len(&s);
    sel(&mut s, "A1");
    let o = exec(&mut s, "home.bold", &[]);
    assert_eq!(o.outcome.kind(), "failed");
    assert_eq!(undo_len(&s), u, "không thêm bước hoàn tác");
    ok(&mut s, "history.undo", &[]);
    assert_eq!(val(&s, "A2"), Value::Blank, "hoàn tác gỡ đúng lệnh ghi A2 trước đó");
    assert_eq!(val(&s, "A1"), Value::Number(10.0));
    assert!(book(&s).sheets()[0].protect_sheet, "trang vẫn bảo vệ");
    println!("undo sau lệnh bị từ chối: gỡ A2=5, A1 giữ 10, trang vẫn bảo vệ");
}

#[test]
fn qa_partial_paste_is_one_undo_step() {
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.lockCell", &[("range", "A2"), ("locked", "false")]);
    ok(&mut s, "review.protectSheet", &[]);
    sel(&mut s, "A1");
    let u = undo_len(&s);
    let o = exec(&mut s, "edit.paste", &[("text", "7\n8")]);
    println!("paste một phần: kind={} text={}", o.outcome.kind(), vi(&o));
    assert_eq!(o.outcome.kind(), "partial");
    assert_eq!(val(&s, "A1"), Value::Number(10.0));
    assert_eq!(val(&s, "A2"), Value::Number(8.0));
    assert_eq!(undo_len(&s), u + 1, "một bước hoàn tác cho phần đã dán");
    ok(&mut s, "history.undo", &[]);
    assert_eq!(val(&s, "A2"), Value::Blank);
    assert_eq!(val(&s, "A1"), Value::Number(10.0));
}

#[test]
fn qa_import_csv_into_protected_sheet() {
    let dir = std::env::temp_dir().join("qa_protect_in.csv");
    std::fs::write(&dir, "99,98\n").unwrap();
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.protectSheet", &[]);
    let u = undo_len(&s);
    let p = dir.to_string_lossy().to_string();
    let o = exec(&mut s, "file.importCsv", &[("path", p.as_str()), ("sheet", "Trang 1")]);
    println!("importCsv: kind={} text={} A1={:?} undo {}->{} sheets={} protect={}", o.outcome.kind(), vi(&o), val(&s, "A1"), u, undo_len(&s), book(&s).sheets().len(), book(&s).sheets()[0].protect_sheet);
    assert_eq!(val(&s, "A1"), Value::Number(10.0), "ô khoá A1 bị nhập CSV ghi đè");
}

#[test]
fn qa_noop_commands_on_locked_default_cell() {
    // Lệnh không làm thay đổi gì trên ô khoá định dạng mặc định: có báo thành công/thêm bước hoàn tác không?
    for (id, pairs) in [("home.clearFormat", &[][..]), ("home.alignBottom", &[][..]), ("home.decreaseIndent", &[][..]), ("data.trimWhitespace", &[("range", "A1:A3")][..])] {
        let mut s = session();
        ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
        ok(&mut s, "review.protectSheet", &[]);
        sel(&mut s, "A1");
        let before = book(&s).clone();
        let u = undo_len(&s);
        let o = exec(&mut s, id, pairs);
        println!("{id}: kind={} unchanged={} undo {}->{} text={}", o.outcome.kind(), book(&s) == &before, u, undo_len(&s), vi(&o));
    }
}

#[test]
fn qa_protection_bypass_via_history() {
    // undo / version restore sau khi bảo vệ có mật khẩu
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.protectSheet", &[("password", "abc")]);
    let o = exec(&mut s, "history.undo", &[]);
    println!("undo sau protectSheet(mật khẩu): kind={} protect_sheet={}", o.outcome.kind(), book(&s).sheets()[0].protect_sheet);
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "history.versionSave", &[("label", "v1")]);
    ok(&mut s, "review.protectSheet", &[("password", "abc")]);
    let o = exec(&mut s, "history.versionRestore", &[("id", "1")]);
    println!("versionRestore sau protectSheet(mật khẩu): kind={} protect_sheet={}", o.outcome.kind(), book(&s).sheets()[0].protect_sheet);
}

#[test]
fn qa_workbook_reprotect_keeps_password() {
    let mut s = session();
    ok(&mut s, "review.protectWorkbook", &[("on", "true"), ("password", "xyz")]);
    let o = exec(&mut s, "review.protectWorkbook", &[("on", "true"), ("password", "moi")]);
    println!("bật lại với mật khẩu khác: kind={} text={} undo={}", o.outcome.kind(), vi(&o), undo_len(&s));
    let off_new = exec(&mut s, "review.protectWorkbook", &[("on", "false"), ("password", "moi")]);
    let off_old = exec(&mut s, "review.protectWorkbook", &[("on", "false"), ("password", "xyz")]);
    println!("tắt bằng 'moi': {} ; tắt bằng 'xyz': {} ; protect_workbook={}", off_new.outcome.kind(), off_old.outcome.kind(), book(&s).protect_workbook);
    // từ chối mật khẩu sai: không thêm bước hoàn tác
    let mut s = session();
    ok(&mut s, "review.protectWorkbook", &[("on", "true"), ("password", "xyz")]);
    let u = undo_len(&s);
    let o = exec(&mut s, "review.protectWorkbook", &[("on", "false"), ("password", "sai")]);
    assert_eq!(o.outcome.kind(), "failed");
    assert_eq!(undo_len(&s), u, "mật khẩu sai không thêm bước hoàn tác");
    println!("mật khẩu sai: undo không đổi ({u}); lý do: {}", vi(&o));
    let en = o.format(&Catalogue::source()).text;
    println!("lý do (nguồn tiếng Anh): {en}");
}

fn mixed_clear_format(format_a1: bool) {
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "cell.set", &[("cell", "A2"), ("text", "20")]);
    if format_a1 { sel(&mut s, "A1"); ok(&mut s, "home.numberFormat", &[("code", "0.0")]); }
    ok(&mut s, "review.lockCell", &[("range", "A2"), ("locked", "false")]);
    ok(&mut s, "review.protectSheet", &[]);
    sel(&mut s, "A1:A2");
    let before = book(&s).clone();
    let u = undo_len(&s);
    let o = exec(&mut s, "home.clearFormat", &[]);
    let b = book(&s);
    let a2: CellAddr = "A2".parse().unwrap();
    let a2_locked = b.styles.get(b.sheets()[0].cells.get(a2).style).protection.locked;
    println!("mixed clearFormat (A1 có định dạng={format_a1}): kind={} unchanged={} undo {}->{} A2.locked={} text={}",
        o.outcome.kind(), b == &before, u, undo_len(&s), a2_locked, vi(&o));
}
#[test]
fn qa_mixed_clear_format() { mixed_clear_format(false); mixed_clear_format(true); }

#[test]
fn qa_import_csv_default_sheet() {
    let dir = std::env::temp_dir().join("qa_protect_in2.csv");
    std::fs::write(&dir, "99,98\n").unwrap();
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.protectSheet", &[]);
    let u = undo_len(&s);
    let p = dir.to_string_lossy().to_string();
    let o = exec(&mut s, "file.importCsv", &[("path", p.as_str())]);
    let names: Vec<_> = book(&s).sheets().iter().map(|x| x.name().to_string()).collect();
    println!("importCsv không có sheet: kind={} text={} sheets={names:?} Trang1.A1={:?} undo {}->{}", o.outcome.kind(), vi(&o), val(&s, "A1"), u, undo_len(&s));
}

#[test]
fn qa_workbook_undo_after_protect() {
    let mut s = session();
    ok(&mut s, "review.protectWorkbook", &[("on", "true"), ("password", "xyz")]);
    let o = exec(&mut s, "history.undo", &[]);
    let add = exec(&mut s, "sheet.add", &[("name", "Moi")]);
    println!("undo sau protectWorkbook(mật khẩu): undo={} protect_workbook={} sheet.add={}", o.outcome.kind(), book(&s).protect_workbook, add.outcome.kind());
}

#[test]
fn qa_listed_paths_in_noop_form() {
    // Dạng "không đổi gì" của các lệnh trong danh sách scenario, trên ô khoá của trang bảo vệ mặc định.
    let cases: &[(&str, &[(&str, &[(&str, &str)])], &str, &str, &[(&str, &str)])] = &[
        ("clearFormat_default", &[], "A1", "home.clearFormat", &[]),
        ("numberFormat_same", &[("home.numberFormat", &[("code", "0.0")])], "A1", "home.numberFormat", &[("code", "0.0")]),
        ("sort_already_sorted", &[], "A1:A3", "data.sort", &[("keys", "A"), ("range", "A1:A3"), ("expand", "no")]),
        ("checkbox_already", &[("insert.checkbox", &[("range", "A1")])], "A1", "insert.checkbox", &[("range", "A1")]),
        ("note_same", &[("insert.note", &[("text", "ghi")])], "A1", "insert.note", &[("text", "ghi")]),
        ("hyperlink_same", &[("insert.hyperlink", &[("url", "https://example.com")])], "A1", "insert.hyperlink", &[("url", "https://example.com")]),
        ("validation_same", &[("data.validation", &[("range", "A1"), ("kind", "integer"), ("min", "0"), ("max", "100"), ("mode", "stop")])], "A1", "data.validation", &[("range", "A1"), ("kind", "integer"), ("min", "0"), ("max", "100"), ("mode", "stop")]),
        ("cf_same", &[("home.conditionalFormat", &[("kind", "greaterThan"), ("value", "5"), ("fill", "FF0000"), ("range", "A1")])], "A1", "home.conditionalFormat", &[("kind", "greaterThan"), ("value", "5"), ("fill", "FF0000"), ("range", "A1")]),
        ("clear_empty", &[], "D1", "home.clear", &[]),
        ("cut_empty", &[], "D1", "edit.cut", &[]),
        ("merge_already", &[("home.mergeCells", &[])], "A1:B1", "home.mergeCells", &[]),
        ("textToColumns_no_delim", &[], "A1", "data.textToColumns", &[("range", "A1"), ("mode", "delimited"), ("delimiter", ","), ("overwrite", "true")]),
    ];
    for (name, pre, range, id, pairs) in cases {
        let mut s = session();
        for (a, t) in [("A1", "10"), ("A2", "20"), ("A3", "30")] { ok(&mut s, "cell.set", &[("cell", a), ("text", t)]); }
        sel(&mut s, range);
        for (pid, pp) in pre.iter() { ok(&mut s, pid, pp); }
        ok(&mut s, "review.protectSheet", &[]);
        sel(&mut s, range);
        let before = book(&s).clone();
        let u = undo_len(&s);
        let o = exec(&mut s, id, pairs);
        println!("NOOP\t{name}\tkind={}\tunchanged={}\tundo {}->{}\t{}", o.outcome.kind(), book(&s) == &before, u, undo_len(&s), vi(&o));
    }
}
