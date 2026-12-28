//! QA độc lập vòng 2 (agent): hồi quy sau bản sửa QA-PSE-01/02.
use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{Session, cmd::{self, CommandOutcome, ParamValues}};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;

fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().expect("registry")).expect("session");
    assert!(s.execute("file.new", ParamValues::new()).outcome.is_complete());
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
fn csv(name: &str, body: &str) -> String {
    let p = std::env::temp_dir().join(name);
    std::fs::write(&p, body).unwrap();
    p.to_string_lossy().to_string()
}

#[test]
fn r2_undo_redo_around_refusals() {
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.lockCell", &[("range", "A2"), ("locked", "false")]);
    ok(&mut s, "review.protectSheet", &[]);
    ok(&mut s, "cell.set", &[("cell", "A2"), ("text", "5")]);
    let u = undo_len(&s);
    // Một loạt lệnh bị từ chối (đơn ô, vùng hỗn hợp, nhập CSV)
    sel(&mut s, "A1"); assert_eq!(exec(&mut s, "home.bold", &[]).outcome.kind(), "failed");
    sel(&mut s, "A1:A2"); assert_eq!(exec(&mut s, "home.clearFormat", &[]).outcome.kind(), "failed");
    let p = csv("r2_in.csv", "99,98\n");
    assert_eq!(exec(&mut s, "file.importCsv", &[("path", p.as_str()), ("sheet", "Trang 1")]).outcome.kind(), "failed");
    assert_eq!(undo_len(&s), u, "không thêm bước hoàn tác");
    ok(&mut s, "history.undo", &[]);
    assert_eq!(val(&s, "A2"), Value::Blank, "undo gỡ A2=5");
    ok(&mut s, "history.redo", &[]);
    assert_eq!(val(&s, "A2"), Value::Number(5.0), "redo khôi phục A2=5");
    assert_eq!(val(&s, "A1"), Value::Number(10.0));
    // Lệnh bị từ chối sau undo không được xoá ngăn redo
    ok(&mut s, "history.undo", &[]);
    sel(&mut s, "A1");
    assert_eq!(exec(&mut s, "home.bold", &[]).outcome.kind(), "failed");
    let r = exec(&mut s, "history.redo", &[]);
    println!("redo sau lệnh bị từ chối: kind={} A2={:?}", r.outcome.kind(), val(&s, "A2"));
    assert_eq!(val(&s, "A2"), Value::Number(5.0), "lệnh bị từ chối không được xoá ngăn redo");
    assert!(book(&s).sheets()[0].protect_sheet);
}

#[test]
fn r2_partial_paste_undo_redo() {
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.lockCell", &[("range", "A2"), ("locked", "false")]);
    ok(&mut s, "review.protectSheet", &[]);
    sel(&mut s, "A1");
    let u = undo_len(&s);
    let o = exec(&mut s, "edit.paste", &[("text", "7\n8")]);
    println!("paste một phần: kind={} text={}", o.outcome.kind(), vi(&o));
    assert_eq!(o.outcome.kind(), "partial");
    assert_eq!((val(&s, "A1"), val(&s, "A2")), (Value::Number(10.0), Value::Number(8.0)));
    assert_eq!(undo_len(&s), u + 1);
    ok(&mut s, "history.undo", &[]);
    assert_eq!(val(&s, "A2"), Value::Blank);
    ok(&mut s, "history.redo", &[]);
    assert_eq!((val(&s, "A1"), val(&s, "A2")), (Value::Number(10.0), Value::Number(8.0)));
}

#[test]
fn r2_import_csv_cases() {
    let p = csv("r2_in2.csv", "99,98\n");
    let p1 = csv("r2_in1.csv", "77\n");
    // khoá -> từ chối, không thêm bước hoàn tác, không ghi gì
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.protectSheet", &[]);
    let before = book(&s).clone(); let u = undo_len(&s);
    let o = exec(&mut s, "file.importCsv", &[("path", p.as_str()), ("sheet", "Trang 1")]);
    println!("csv vào ô khoá: kind={} unchanged={} undo {}->{} {}", o.outcome.kind(), book(&s) == &before, u, undo_len(&s), vi(&o));
    assert_eq!(o.outcome.kind(), "failed"); assert!(book(&s) == &before); assert_eq!(undo_len(&s), u);
    let o = exec(&mut s, "file.importCsv", &[("path", p.as_str())]);
    println!("csv không có sheet: kind={} unchanged={} {}", o.outcome.kind(), book(&s) == &before, vi(&o));
    assert_eq!(o.outcome.kind(), "failed"); assert!(book(&s) == &before);
    // trang mới trong sổ có trang bảo vệ -> được
    let o = exec(&mut s, "file.importCsv", &[("path", p.as_str()), ("sheet", "Nhap")]);
    let names: Vec<String> = book(&s).sheets().iter().map(|x| x.name().to_string()).collect();
    println!("csv vào trang mới: kind={} sheets={names:?}", o.outcome.kind());
    assert!(o.outcome.is_complete());
    // vào ô mở khoá duy nhất -> được
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "review.lockCell", &[("range", "A1"), ("locked", "false")]);
    ok(&mut s, "review.protectSheet", &[]);
    let o = exec(&mut s, "file.importCsv", &[("path", p1.as_str()), ("sheet", "Trang 1")]);
    println!("csv vào ô mở khoá: kind={} A1={:?}", o.outcome.kind(), val(&s, "A1"));
    assert!(o.outcome.is_complete()); assert_eq!(val(&s, "A1"), Value::Number(77.0));
    // undo nhập CSV trên trang không bảo vệ
    let mut s = session();
    ok(&mut s, "cell.set", &[("cell", "A1"), ("text", "10")]);
    ok(&mut s, "file.importCsv", &[("path", p.as_str()), ("sheet", "Trang 1")]);
    assert_eq!(val(&s, "A1"), Value::Number(99.0));
    ok(&mut s, "history.undo", &[]);
    assert_eq!(val(&s, "A1"), Value::Number(10.0));
}

#[test]
fn r2_import_csv_new_sheet_under_workbook_protection() {
    let p = csv("r2_in3.csv", "99,98\n");
    let mut s = session();
    ok(&mut s, "review.protectWorkbook", &[("on", "true"), ("password", "x")]);
    let n = book(&s).sheets().len();
    let add = exec(&mut s, "sheet.add", &[("name", "Moi")]);
    let o = exec(&mut s, "file.importCsv", &[("path", p.as_str()), ("sheet", "Nhap")]);
    let names: Vec<String> = book(&s).sheets().iter().map(|x| x.name().to_string()).collect();
    println!("sổ bảo vệ: sheet.add={} ; importCsv sheet=Nhap: kind={} sheets {n}->{} {names:?} text={}", add.outcome.kind(), o.outcome.kind(), names.len(), vi(&o));
}

#[test]
fn r2_noop_on_locked_cells() {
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
        ("alignBottom_default", &[], "A1", "home.alignBottom", &[]),
        ("decreaseIndent_default", &[], "A1", "home.decreaseIndent", &[]),
        ("trimWhitespace_none", &[], "A1:A3", "data.trimWhitespace", &[("range", "A1:A3")]),
        ("removeDuplicates_none", &[], "A1:A3", "data.removeDuplicates", &[("range", "A1:A3")]),
        ("removeHyperlink_none", &[], "A1", "insert.removeHyperlink", &[]),
        ("removeNote_none", &[], "A1", "insert.removeNote", &[]),
        ("clearRules_none", &[], "A1", "home.clearRules", &[("scope", "selection")]),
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
        assert!(book(&s) == &before, "{name}: không được ghi gì");
        assert_eq!(undo_len(&s), u, "{name}: không thêm bước hoàn tác");
    }
}

#[test]
fn r2_unlocked_format_relock() {
    for (id, pairs, pre) in [
        ("home.clearFormat", &[][..], &[][..]),
        ("home.cellStyle", &[("name", "Good")][..], &[][..]),
        ("edit.formatPainter", &[("source", "D5")][..], &["D5"][..]),
    ] {
        let mut s = session();
        ok(&mut s, "cell.set", &[("cell", "A2"), ("text", "20")]);
        for c in pre { sel(&mut s, c); ok(&mut s, "home.bold", &[]); }
        ok(&mut s, "review.lockCell", &[("range", "A2"), ("locked", "false")]);
        ok(&mut s, "review.protectSheet", &[]);
        sel(&mut s, "A2");
        let o = exec(&mut s, id, pairs);
        let b = book(&s);
        let a2: CellAddr = "A2".parse().unwrap();
        let locked = b.styles.get(b.sheets()[0].cells.get(a2).style).protection.locked;
        println!("RELOCK\t{id}\tkind={}\tA2.locked_after={locked}", o.outcome.kind());
    }
}
