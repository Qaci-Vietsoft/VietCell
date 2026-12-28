//! Probe hộp đen bổ sung cho RT-EDIT-21 (agent QA độc lập, 2026-12-28).
//!
//! Chỉ dùng API công khai của engine giống file kiểm thử kịch bản độc lập
//! (`Session::execute` theo id lệnh, ảnh chụp nội dung, độ sâu hoàn tác). Mục đích: kiểm các
//! bất biến sau một lệnh bị từ chối mà CLI `script` không quan sát được (vì dừng ở lệnh lỗi
//! đầu tiên): nội dung không đổi, không thêm bước hoàn tác, ngăn làm lại không bị xoá, hoàn tác
//! tiếp theo đảo đúng bước trước đó, trang khác không đổi.

use std::sync::Arc;

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamValue, ParamValues},
    session::content::Content,
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;

struct Report {
    pass: usize,
    fail: usize,
}

impl Report {
    fn check(&mut self, id: &str, ok: bool, detail: String) {
        if ok {
            self.pass += 1;
            println!("PASS {id}: {detail}");
        } else {
            self.fail += 1;
            println!("FAIL {id}: {detail}");
        }
    }
}

fn session() -> Session {
    let registry = cmd::workbook::registry().unwrap_or_else(|e| unreachable!("registry: {e}"));
    let mut s = Session::new(registry).unwrap_or_else(|e| unreachable!("session: {e}"));
    s.execute("file.new", ParamValues::new());
    s
}

fn cat() -> Catalogue {
    Catalogue::vietnamese().unwrap_or_else(|e| unreachable!("catalogue: {e}"))
}

fn addr(t: &str) -> CellAddr {
    t.parse().unwrap_or_else(|e| unreachable!("{t}: {e}"))
}

fn run(s: &mut Session, id: &str, pairs: &[(&str, &str)]) -> CommandOutcome {
    let spec = s
        .registry()
        .find(id)
        .unwrap_or_else(|| unreachable!("command {id}"))
        .clone();
    let params = ParamValues::from_text(spec.params, pairs.to_vec())
        .unwrap_or_else(|e| unreachable!("{id} params: {e}"));
    s.execute(id, params)
}

fn put(s: &mut Session, a: &str, text: &str) {
    let o = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(addr(a)))
            .with("text", ParamValue::Text(text.into())),
    );
    assert!(o.outcome.is_complete(), "cell.set {a}: {o:?}");
}

fn select(s: &mut Session, a: &str) {
    let o = s.execute(
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(addr(a))),
    );
    assert!(o.outcome.is_complete(), "selection.set {a}: {o:?}");
}

fn ok(o: &CommandOutcome) -> bool {
    o.outcome.is_complete()
}

fn book(s: &Session) -> &Workbook {
    s.active_document()
        .and_then(|d| d.content().as_any().downcast_ref())
        .unwrap_or_else(|| unreachable!("workbook"))
}

fn text_on(s: &Session, sheet: usize, a: &str) -> String {
    let sh = book(s)
        .sheets()
        .get(sheet)
        .unwrap_or_else(|| unreachable!("sheet {sheet}"));
    match sh.cells.get(addr(a)).cached_value() {
        Value::Blank => "<trống>".into(),
        Value::Text(t) => t.to_string(),
        other => format!("{other:?}"),
    }
}

fn styled_differently(s: &Session, a: &str, b: &str) -> bool {
    let sh = book(s).sheets().first().unwrap_or_else(|| unreachable!());
    sh.cells.get(addr(a)).style != sh.cells.get(addr(b)).style
}

fn undo_len(s: &Session) -> usize {
    s.active_document()
        .map(|d| d.history().undo_len())
        .unwrap_or_else(|| unreachable!())
}

fn snapshot(s: &Session) -> Arc<dyn Content> {
    s.active_document()
        .map(|d| d.content_snapshot())
        .unwrap_or_else(|| unreachable!())
}

fn same(s: &Session, snap: &Arc<dyn Content>) -> bool {
    s.active_document()
        .map(|d| d.content().same_content(snap.as_ref()))
        .unwrap_or(false)
}

fn msg(o: &CommandOutcome) -> String {
    o.format(&cat()).text
}

fn subtotal_data(s: &mut Session) {
    for (a, t) in [
        ("A1", "Vùng"),
        ("B1", "Số"),
        ("A2", "Bắc"),
        ("B2", "1"),
        ("A3", "Bắc"),
        ("B3", "2"),
        ("A4", "Nam"),
        ("B4", "3"),
        ("A5", "Nam"),
        ("B5", "4"),
    ] {
        put(s, a, t);
    }
}

type Refuse = fn(&mut Session) -> CommandOutcome;

fn row_refuse(s: &mut Session) -> CommandOutcome {
    run(s, "row.insert", &[("at", "5"), ("count", "1")])
}
fn col_refuse(s: &mut Session) -> CommandOutcome {
    run(s, "column.insert", &[("at", "B"), ("count", "1")])
}
fn subtotal_run(s: &mut Session) -> CommandOutcome {
    run(
        s,
        "data.subtotal",
        &[
            ("range", "A1:B5"),
            ("groupBy", "A"),
            ("function", "sum"),
            ("columns", "B"),
        ],
    )
}

fn main() {
    let mut r = Report { pass: 0, fail: 0 };

    // H1..H3: với mỗi lệnh (hàng, cột, tổng phụ): từ chối không xoá ngăn làm lại, không thêm
    // bước hoàn tác, không đổi nội dung; hoàn tác/làm lại sau đó hoạt động bình thường.
    let cases: [(&str, &str, Refuse); 3] = [
        ("row.insert", "A1048576", row_refuse),
        ("column.insert", "XFD1", col_refuse),
        ("data.subtotal", "A1048576", subtotal_run),
    ];
    for (name, edge, refuse) in cases {
        // Redo được giữ qua lệnh bị từ chối.
        let mut s = session();
        if name == "data.subtotal" {
            subtotal_data(&mut s);
        }
        put(&mut s, edge, "biên");
        put(&mut s, "D20", "bước cuối");
        let u = run(&mut s, "history.undo", &[]);
        r.check(
            &format!("H1-{name}-setup"),
            ok(&u) && text_on(&s, 0, "D20") == "<trống>",
            format!("hoàn tác D20 trước khi thử: D20={}", text_on(&s, 0, "D20")),
        );
        let snap = snapshot(&s);
        let depth = undo_len(&s);
        let o = refuse(&mut s);
        let m = msg(&o);
        r.check(
            &format!("H1-{name}-refused"),
            o.outcome.kind() == "failed" && m.contains(edge),
            format!("kind={} msg=`{m}`", o.outcome.kind()),
        );
        r.check(
            &format!("H1-{name}-unchanged"),
            same(&s, &snap) && undo_len(&s) == depth,
            format!(
                "same_content={} undo_len {}->{}",
                same(&s, &snap),
                depth,
                undo_len(&s)
            ),
        );
        let rd = run(&mut s, "history.redo", &[]);
        r.check(
            &format!("H1-{name}-redo-preserved"),
            ok(&rd) && text_on(&s, 0, "D20") == "bước cuối",
            format!(
                "redo kind={} D20={}",
                rd.outcome.kind(),
                text_on(&s, 0, "D20")
            ),
        );

        // Hoàn tác ngay sau lệnh bị từ chối đảo đúng bước trước đó (D20), biên vẫn còn.
        let mut s = session();
        if name == "data.subtotal" {
            subtotal_data(&mut s);
        }
        put(&mut s, edge, "biên");
        put(&mut s, "D20", "bước cuối");
        let _ = refuse(&mut s);
        let u = run(&mut s, "history.undo", &[]);
        r.check(
            &format!("H2-{name}-undo-after-refusal"),
            ok(&u) && text_on(&s, 0, "D20") == "<trống>" && text_on(&s, 0, edge) == "biên",
            format!(
                "undo kind={} D20={} {edge}={}",
                u.outcome.kind(),
                text_on(&s, 0, "D20"),
                text_on(&s, 0, edge)
            ),
        );

        // Từ chối ba lần liên tiếp không tích luỹ bước hoàn tác.
        let mut s = session();
        if name == "data.subtotal" {
            subtotal_data(&mut s);
        }
        put(&mut s, edge, "biên");
        let snap = snapshot(&s);
        let depth = undo_len(&s);
        let all_failed = (0..3).all(|_| refuse(&mut s).outcome.kind() == "failed");
        r.check(
            &format!("H3-{name}-repeated-refusals"),
            all_failed && same(&s, &snap) && undo_len(&s) == depth,
            format!("all_failed={all_failed} undo_len {}->{}", depth, undo_len(&s)),
        );
    }

    // H4: trang khác không đổi khi lệnh bị từ chối, và trang khác có nội dung biên không chặn.
    {
        let mut s = session();
        let _ = run(&mut s, "sheet.add", &[("name", "Khác")]);
        let _ = run(&mut s, "sheet.activate", &[("sheet", "Khác")]);
        put(&mut s, "B5", "khác");
        put(&mut s, "A1048576", "cuối khác");
        let _ = run(&mut s, "sheet.activate", &[("sheet", "Trang 1")]);
        put(&mut s, "A1048576", "cuối");
        put(&mut s, "A5", "năm");
        let snap = snapshot(&s);
        let depth = undo_len(&s);
        let o = row_refuse(&mut s);
        r.check(
            "H4-refusal-all-sheets-unchanged",
            o.outcome.kind() == "failed"
                && same(&s, &snap)
                && undo_len(&s) == depth
                && text_on(&s, 1, "B5") == "khác"
                && text_on(&s, 1, "A1048576") == "cuối khác",
            format!(
                "kind={} same={} Khác!B5={} Khác!A1048576={}",
                o.outcome.kind(),
                same(&s, &snap),
                text_on(&s, 1, "B5"),
                text_on(&s, 1, "A1048576")
            ),
        );
    }
    {
        let mut s = session();
        let _ = run(&mut s, "sheet.add", &[("name", "Khác")]);
        let _ = run(&mut s, "sheet.activate", &[("sheet", "Khác")]);
        put(&mut s, "A1048576", "cuối khác");
        put(&mut s, "XFD1", "phải khác");
        let _ = run(&mut s, "sheet.activate", &[("sheet", "Trang 1")]);
        put(&mut s, "A5", "năm");
        let o1 = row_refuse(&mut s);
        let o2 = col_refuse(&mut s);
        r.check(
            "H4-other-sheet-edge-does-not-block",
            ok(&o1)
                && ok(&o2)
                && text_on(&s, 0, "A6") == "năm"
                && text_on(&s, 1, "A1048576") == "cuối khác"
                && text_on(&s, 1, "XFD1") == "phải khác",
            format!(
                "row={} col={} Trang1!A6={} Khác!A1048576={} Khác!XFD1={}",
                o1.outcome.kind(),
                o2.outcome.kind(),
                text_on(&s, 0, "A6"),
                text_on(&s, 1, "A1048576"),
                text_on(&s, 1, "XFD1")
            ),
        );
    }

    // H5: lệnh được phép là đúng một bước hoàn tác; hoàn tác/làm lại khôi phục chính xác.
    let allowed: [(&str, &str, Refuse); 3] = [
        ("row.insert", "A1048575", row_refuse),
        ("column.insert", "XFC1", col_refuse),
        ("data.subtotal", "A1048573", subtotal_run),
    ];
    for (name, near, cmd_fn) in allowed {
        let mut s = session();
        if name == "data.subtotal" {
            subtotal_data(&mut s);
        }
        put(&mut s, near, "sát biên");
        put(&mut s, "C30", "giữa");
        let before = snapshot(&s);
        let depth = undo_len(&s);
        let o = cmd_fn(&mut s);
        let after = snapshot(&s);
        r.check(
            &format!("H5-{name}-allowed-one-step"),
            ok(&o) && undo_len(&s) == depth + 1,
            format!(
                "kind={} undo_len {}->{}",
                o.outcome.kind(),
                depth,
                undo_len(&s)
            ),
        );
        let _ = run(&mut s, "history.undo", &[]);
        let restored = same(&s, &before);
        let _ = run(&mut s, "history.redo", &[]);
        let redone = same(&s, &after);
        r.check(
            &format!("H5-{name}-undo-redo-exact"),
            restored && redone,
            format!("undo==before {restored}, redo==after {redone}"),
        );
    }

    // H6: định dạng ở biên bị bỏ, định dạng ngay trên biên dịch xuống biên.
    {
        let mut s = session();
        select(&mut s, "A1048576");
        let _ = run(&mut s, "home.bold", &[]);
        select(&mut s, "B1048575");
        let _ = run(&mut s, "home.bold", &[]);
        put(&mut s, "C10", "x");
        let o = row_refuse(&mut s);
        r.check(
            "H6-format-edge-dropped-and-shifted",
            ok(&o)
                && !styled_differently(&s, "A1048576", "Z99")
                && styled_differently(&s, "B1048576", "Z99")
                && text_on(&s, 0, "C11") == "x",
            format!(
                "kind={} A1048576 formatted={} B1048576 formatted={} C11={}",
                o.outcome.kind(),
                styled_differently(&s, "A1048576", "Z99"),
                styled_differently(&s, "B1048576", "Z99"),
                text_on(&s, 0, "C11")
            ),
        );
    }

    println!("TỔNG: {} PASS, {} FAIL", r.pass, r.fail);
    if r.fail > 0 {
        std::process::exit(1);
    }
}
