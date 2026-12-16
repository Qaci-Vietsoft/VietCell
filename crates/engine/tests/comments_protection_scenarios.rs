#![cfg(test)]
//! Independent QA scenario tests for `add-threaded-comments-and-sheet-protection`.

use vietcell_core::{addr::CellAddr, value::Value};
use vietcell_engine::{
    Session,
    cmd::{self, CommandOutcome, ParamKind, ParamSpec, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::{Workbook, sheet::Sheet};

fn session() -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("workbook registry must build: {e}"),
    };
    let mut s = match Session::new(registry) {
        Ok(s) => s,
        Err(e) => unreachable!("session must open: {e}"),
    };
    s.execute("file.new", ParamValues::new());
    s
}

fn vi_catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(c) => c,
        Err(e) => unreachable!("Vietnamese catalogue must load: {e}"),
    }
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(addr) => addr,
        Err(e) => unreachable!("`{text}` must parse as CellAddr: {e}"),
    }
}

fn run_ok(s: &mut Session, id: &str, params: ParamValues) {
    let o = s.execute(id, params);
    assert!(o.outcome.is_complete(), "{id} must succeed: {o:?}");
}

fn put(s: &mut Session, address: &str, text: &str) {
    run_ok(
        s,
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell(address)))
            .with("text", ParamValue::Text(text.into())),
    );
}

fn select_cell(s: &mut Session, address: &str) {
    run_ok(
        s,
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell(cell(address))),
    );
}

fn book(s: &Session) -> &Workbook {
    let doc = match s.active_document() {
        Some(doc) => doc,
        None => unreachable!("active document must exist"),
    };
    match doc.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("active document must be Workbook"),
    }
}

fn first_sheet(s: &Session) -> &Sheet {
    match book(s).sheets().first() {
        Some(sheet) => sheet,
        None => unreachable!("workbook must have at least one sheet"),
    }
}

fn value_at(s: &Session, address: &str) -> Value {
    first_sheet(s)
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

fn undo_len(s: &Session) -> usize {
    match s.active_document() {
        Some(doc) => doc.history().undo_len(),
        None => unreachable!("active document must exist"),
    }
}

fn require_command(s: &Session, id: &str) -> &'static [ParamSpec] {
    match s.registry().resolve(id) {
        Some((spec, _)) => spec.params,
        None => unreachable!("command `{id}` must be registered in workbook registry"),
    }
}

fn build_params(schema: &[ParamSpec], candidates: &[(&[&str], &str)]) -> ParamValues {
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for (keys, val) in candidates {
        if let Some(spec) = schema.iter().find(|p| keys.contains(&p.name))
            && !pairs.iter().any(|(existing, _)| *existing == spec.name)
        {
            let chosen = match spec.kind {
                ParamKind::Choice => spec
                    .choices
                    .iter()
                    .copied()
                    .find(|c| c.eq_ignore_ascii_case(val))
                    .unwrap_or(*val),
                _ => *val,
            };
            pairs.push((spec.name, chosen));
        }
    }
    match ParamValues::from_text(schema, pairs) {
        Ok(p) => p,
        Err(e) => unreachable!("failed to build params from schema: {e}"),
    }
}

fn exec_with_candidates(
    s: &mut Session,
    id: &str,
    candidates: &[(&[&str], &str)],
) -> CommandOutcome {
    let schema = require_command(s, id);
    let params = build_params(schema, candidates);
    s.execute(id, params)
}

fn new_comment(s: &mut Session, addr: &str, text: &str, author: Option<&str>) -> CommandOutcome {
    select_cell(s, addr);
    let mut cands: Vec<(&[&str], &str)> = vec![
        (&["cell", "at"], addr),
        (&["text", "comment", "content", "body"], text),
    ];
    if let Some(a) = author {
        cands.push((&["author"], a));
    }
    exec_with_candidates(s, "review.newComment", &cands)
}

fn reply_comment(s: &mut Session, addr: &str, text: &str) -> CommandOutcome {
    select_cell(s, addr);
    exec_with_candidates(
        s,
        "review.replyComment",
        &[
            (&["cell", "at"], addr),
            (&["text", "comment", "content", "reply", "body"], text),
        ],
    )
}

/// Scenario: Add comment and reply
#[test]
fn scenario_add_comment_and_reply() {
    let mut s = session();
    let res1 = new_comment(&mut s, "B2", "Kiểm tra lại số liệu", None);
    assert!(
        res1.outcome.is_complete(),
        "review.newComment must succeed: {res1:?}"
    );

    let res2 = reply_comment(&mut s, "B2", "Đã kiểm tra");
    assert!(
        res2.outcome.is_complete(),
        "review.replyComment must succeed: {res2:?}"
    );

    let thread = match first_sheet(&s).threads.get(&cell("B2")) {
        Some(t) => t,
        None => unreachable!("B2 must carry a comment thread"),
    };
    assert_eq!(thread.entries.len(), 2, "thread must contain 2 entries");
    let first = match thread.entries.first() {
        Some(e) => e,
        None => unreachable!("first entry must exist"),
    };
    let second = match thread.entries.get(1) {
        Some(e) => e,
        None => unreachable!("second entry must exist"),
    };
    assert_eq!(first.text, "Kiểm tra lại số liệu");
    assert_eq!(second.text, "Đã kiểm tra");
    assert!(
        !first.timestamp.trim().is_empty(),
        "entry must carry a timestamp"
    );
    assert!(
        !second.timestamp.trim().is_empty(),
        "reply must carry a timestamp"
    );
}

/// Scenario: Empty comment is rejected
#[test]
fn scenario_empty_comment_is_rejected() {
    let mut s = session();
    let before = book(&s).clone();
    let res = new_comment(&mut s, "B2", "   \t  ", None);
    assert!(
        !res.outcome.is_complete(),
        "whitespace-only comment must be rejected"
    );
    assert_eq!(book(&s), &before);

    let vi = vi_catalogue();
    let msg = res.format(&vi).text;
    assert!(
        msg.contains("Nội dung bình luận không được để trống."),
        "expected empty comment Vietnamese error, got `{msg}`"
    );
}

/// Scenario: Resolve and reopen
#[test]
fn scenario_resolve_and_reopen() {
    let mut s = session();
    assert!(
        new_comment(&mut s, "B2", "Cần đối chiếu", None)
            .outcome
            .is_complete()
    );
    select_cell(&mut s, "B2");

    let resolved = exec_with_candidates(
        &mut s,
        "review.resolveComment",
        &[(&["cell", "at"], "B2"), (&["resolved"], "true")],
    );
    assert!(
        resolved.outcome.is_complete(),
        "resolveComment must succeed: {resolved:?}"
    );

    let thread = match first_sheet(&s).threads.get(&cell("B2")) {
        Some(t) => t,
        None => unreachable!("thread must remain after resolve"),
    };
    assert!(thread.is_resolved(), "thread must be marked resolved");
    assert_eq!(thread.entries.len(), 1, "entries must be kept");

    run_ok(&mut s, "history.undo", ParamValues::new());
    let thread_after_undo = match first_sheet(&s).threads.get(&cell("B2")) {
        Some(t) => t,
        None => unreachable!("thread must exist after undo"),
    };
    assert!(
        !thread_after_undo.is_resolved(),
        "undo must restore unresolved state"
    );
}

/// Scenario: Delete comment on cell
#[test]
fn scenario_delete_comment_on_cell() {
    let mut s = session();
    assert!(
        new_comment(&mut s, "B2", "Ghi chú luồng", None)
            .outcome
            .is_complete()
    );
    assert!(
        reply_comment(&mut s, "B2", "Phản hồi")
            .outcome
            .is_complete()
    );

    select_cell(&mut s, "B2");
    let del = exec_with_candidates(&mut s, "review.deleteComment", &[(&["cell", "at"], "B2")]);
    assert!(
        del.outcome.is_complete(),
        "deleteComment must succeed: {del:?}"
    );
    assert!(!first_sheet(&s).threads.contains_key(&cell("B2")));

    run_ok(&mut s, "history.undo", ParamValues::new());
    let restored = match first_sheet(&s).threads.get(&cell("B2")) {
        Some(t) => t,
        None => unreachable!("one undo must restore thread"),
    };
    assert_eq!(restored.entries.len(), 2);
}

/// Scenario: Delete on cell without comment
#[test]
fn scenario_delete_on_cell_without_comment() {
    let mut s = session();
    put(&mut s, "C3", "123");
    let before = book(&s).clone();

    select_cell(&mut s, "C3");
    let del = exec_with_candidates(&mut s, "review.deleteComment", &[(&["cell", "at"], "C3")]);
    assert!(
        !del.outcome.is_complete(),
        "deleting missing comment must fail"
    );
    assert_eq!(book(&s), &before);

    let vi = vi_catalogue();
    let msg = del.format(&vi).text;
    assert!(
        msg.contains("Ô không có bình luận."),
        "expected missing comment Vietnamese error, got `{msg}`"
    );
}

/// Scenario: Cell has both (Note coexists with threaded comment)
#[test]
fn scenario_cell_has_both_note_and_threaded_comment() {
    let mut s = session();
    select_cell(&mut s, "B2");
    run_ok(
        &mut s,
        "insert.note",
        ParamValues::new()
            .with("text", ParamValue::Text("Ghi chú cổ điển có dấu".into()))
            .with("author", ParamValue::Text("QA".into())),
    );
    assert!(
        new_comment(&mut s, "B2", "Bình luận theo luồng", None)
            .outcome
            .is_complete()
    );

    assert!(first_sheet(&s).notes.contains_key(&cell("B2")));
    assert!(first_sheet(&s).threads.contains_key(&cell("B2")));

    select_cell(&mut s, "B2");
    let del = exec_with_candidates(&mut s, "review.deleteComment", &[(&["cell", "at"], "B2")]);
    assert!(del.outcome.is_complete(), "{del:?}");

    assert!(!first_sheet(&s).threads.contains_key(&cell("B2")));
    let note = match first_sheet(&s).notes.get(&cell("B2")) {
        Some(n) => n,
        None => unreachable!("classic Note on B2 must remain intact"),
    };
    assert_eq!(note.text, "Ghi chú cổ điển có dấu");
}

/// Scenario: Round trip preserves Vietnamese text
#[test]
fn scenario_round_trip_preserves_vietnamese_comment_text() {
    let mut s = session();
    put(&mut s, "B2", "=100+20");
    assert!(
        new_comment(
            &mut s,
            "B2",
            "Cần xác nhận số liệu quý I",
            Some("Nguyễn Văn A")
        )
        .outcome
        .is_complete()
    );
    select_cell(&mut s, "B2");
    assert!(
        exec_with_candidates(
            &mut s,
            "review.resolveComment",
            &[(&["cell", "at"], "B2"), (&["resolved"], "true")],
        )
        .outcome
        .is_complete()
    );
    let expected_thread = match first_sheet(&s).threads.get(&cell("B2")) {
        Some(t) => t.clone(),
        None => unreachable!("thread must exist"),
    };

    let bytes = match vietcell_io::spreadsheet::write(&cmd::file::export_book(
        book(&s),
        Default::default(),
    )) {
        Ok(b) => b,
        Err(e) => unreachable!("xlsx write must succeed: {e}"),
    };
    let path = std::env::temp_dir().join(format!(
        "vietcell-comments-roundtrip-{}.xlsx",
        std::process::id()
    ));
    if let Err(e) = std::fs::write(&path, bytes) {
        unreachable!("temp write failed: {e}");
    }
    let mut reopened = session();
    let opened = reopened.execute(
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(path.display().to_string())),
    );
    let _ = std::fs::remove_file(&path);
    assert!(
        opened.outcome.is_complete(),
        "reopen must succeed: {opened:?}"
    );

    assert_eq!(value_at(&reopened, "B2"), Value::Number(120.0));
    let back = match first_sheet(&reopened).threads.get(&cell("B2")) {
        Some(t) => t,
        None => unreachable!("threaded comment must survive XLSX round trip"),
    };
    assert_eq!(back.is_resolved(), expected_thread.is_resolved());
    let back_first = match back.entries.first() {
        Some(e) => e,
        None => unreachable!("entry must exist after round trip"),
    };
    assert_eq!(back_first.text, "Cần xác nhận số liệu quý I");
    assert_eq!(back_first.author, "Nguyễn Văn A");
    assert!(!back_first.timestamp.trim().is_empty());
}

/// Scenario: Edit locked cell on protected sheet
#[test]
fn scenario_edit_locked_cell_on_protected_sheet() {
    let mut s = session();
    put(&mut s, "A1", "99");

    let prot = exec_with_candidates(&mut s, "review.protectSheet", &[]);
    assert!(
        prot.outcome.is_complete(),
        "review.protectSheet must succeed: {prot:?}"
    );

    let edit = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("A1")))
            .with("text", ParamValue::Text("5".into())),
    );
    assert!(
        !edit.outcome.is_complete(),
        "editing locked cell on protected sheet must fail"
    );
    assert_eq!(value_at(&s, "A1"), Value::Number(99.0));

    let vi = vi_catalogue();
    let msg = edit.format(&vi).text;
    assert!(
        msg.contains("Ô đang được bảo vệ, không thể chỉnh sửa."),
        "expected protected cell Vietnamese error, got `{msg}`"
    );
}

/// Scenario: Edit unlocked cell on protected sheet
#[test]
fn scenario_edit_unlocked_cell_on_protected_sheet() {
    let mut s = session();
    select_cell(&mut s, "B1");

    // Unlock B1 through a registered protection/lock command or format command.
    let unlock_cmd = [
        "home.locked",
        "home.lockCell",
        "format.locked",
        "cell.lock",
        "review.lockCell",
    ]
    .into_iter()
    .find(|id| s.registry().resolve(id).is_some());

    let unlock_id = match unlock_cmd {
        Some(id) => id,
        None => {
            // Also require review.protectSheet to fail clearly at RED.
            require_command(&s, "review.protectSheet");
            unreachable!("expected a cell lock/unlock command in registry to unlock B1");
        }
    };
    let unlock_res = exec_with_candidates(
        &mut s,
        unlock_id,
        &[(&["locked", "lock", "enabled"], "false")],
    );
    assert!(
        unlock_res.outcome.is_complete(),
        "unlocking B1 must succeed: {unlock_res:?}"
    );

    let prot = exec_with_candidates(&mut s, "review.protectSheet", &[]);
    assert!(prot.outcome.is_complete(), "{prot:?}");

    put(&mut s, "B1", "5");
    assert_eq!(value_at(&s, "B1"), Value::Number(5.0));
}

/// Scenario: Unprotected sheet ignores lock flag
#[test]
fn scenario_unprotected_sheet_ignores_lock_flag() {
    let mut s = session();
    // Require review.protectSheet to exist so RED still reflects unimplemented feature if checked together.
    require_command(&s, "review.protectSheet");
    assert!(!first_sheet(&s).protect_sheet);
    put(&mut s, "A1", "42");
    assert_eq!(value_at(&s, "A1"), Value::Number(42.0));
}

/// Scenario: Insert rows not allowed
#[test]
fn scenario_insert_rows_not_allowed_on_protected_sheet() {
    let mut s = session();
    put(&mut s, "A1", "10");

    let prot = exec_with_candidates(
        &mut s,
        "review.protectSheet",
        &[(&["insertRows", "allowInsertRows"], "false")],
    );
    assert!(prot.outcome.is_complete(), "{prot:?}");

    let ins = s.execute(
        "row.insert",
        ParamValues::new()
            .with("at", ParamValue::Text("1".into()))
            .with("count", ParamValue::Text("1".into())),
    );
    assert!(
        !ins.outcome.is_complete(),
        "row.insert must be rejected when disallowed"
    );
    let vi = vi_catalogue();
    let msg = ins.format(&vi).text;
    assert!(
        msg.contains("Thao tác không được phép trên trang tính đã bảo vệ."),
        "expected disallowed operation Vietnamese error, got `{msg}`"
    );
}

/// Scenario: Edit inside allowed range with password
#[test]
fn scenario_edit_inside_allowed_range_with_password() {
    let mut s = session();
    let allow = exec_with_candidates(
        &mut s,
        "review.allowEditRanges",
        &[
            (&["title", "name"], "Vùng nhập"),
            (&["range", "ref"], "A1:A5"),
            (&["password"], "1234"),
        ],
    );
    assert!(
        allow.outcome.is_complete(),
        "allowEditRanges must succeed: {allow:?}"
    );

    let prot = exec_with_candidates(&mut s, "review.protectSheet", &[]);
    assert!(prot.outcome.is_complete(), "{prot:?}");

    let edit = s.execute(
        "cell.set",
        ParamValues::new()
            .with("cell", ParamValue::Cell(cell("A3")))
            .with("text", ParamValue::Text("99".into())),
    );
    assert!(
        !edit.outcome.is_complete(),
        "editing A3 in password-protected allowEditRange without unlocking must fail"
    );
    let vi = vi_catalogue();
    let msg = edit.format(&vi).text;
    assert!(
        msg.to_lowercase().contains("mật khẩu"),
        "rejection must ask for password in Vietnamese, got `{msg}`"
    );
}

/// Scenario: Delete sheet on protected workbook
#[test]
fn scenario_delete_sheet_on_protected_workbook() {
    let mut s = session();
    run_ok(
        &mut s,
        "sheet.add",
        ParamValues::new().with("name", ParamValue::Text("Sheet2".into())),
    );

    let prot = exec_with_candidates(&mut s, "review.protectWorkbook", &[]);
    assert!(
        prot.outcome.is_complete(),
        "protectWorkbook must succeed: {prot:?}"
    );

    let del = s.execute(
        "sheet.delete",
        ParamValues::new().with("sheet", ParamValue::Text("Sheet2".into())),
    );
    assert!(
        !del.outcome.is_complete(),
        "deleting sheet on protected workbook must fail"
    );
    let vi = vi_catalogue();
    let msg = del.format(&vi).text;
    assert!(
        msg.contains("Cấu trúc sổ làm việc đang được bảo vệ."),
        "expected workbook protection Vietnamese error, got `{msg}`"
    );
    assert!(book(&s).sheet_named("Sheet2").is_some());
}

/// Scenario: Wrong password on unprotect
#[test]
fn scenario_wrong_password_on_unprotect() {
    let mut s = session();
    let prot = exec_with_candidates(&mut s, "review.protectSheet", &[(&["password"], "abc")]);
    assert!(prot.outcome.is_complete(), "{prot:?}");
    assert!(first_sheet(&s).protect_sheet);

    let unprot = exec_with_candidates(&mut s, "review.unprotectSheet", &[(&["password"], "sai")]);
    assert!(
        !unprot.outcome.is_complete(),
        "wrong password must be rejected"
    );
    assert!(first_sheet(&s).protect_sheet, "sheet must remain protected");

    let vi = vi_catalogue();
    let msg = unprot.format(&vi).text;
    assert!(
        msg.contains("Mật khẩu không đúng."),
        "expected wrong password Vietnamese error, got `{msg}`"
    );
}

/// Scenario: Unprotect without password is undoable
#[test]
fn scenario_unprotect_without_password_is_undoable() {
    let mut s = session();
    let prot = exec_with_candidates(&mut s, "review.protectSheet", &[]);
    assert!(prot.outcome.is_complete(), "{prot:?}");
    assert!(first_sheet(&s).protect_sheet);

    let undo_before = undo_len(&s);
    let unprot = exec_with_candidates(&mut s, "review.unprotectSheet", &[]);
    assert!(unprot.outcome.is_complete(), "{unprot:?}");
    assert!(!first_sheet(&s).protect_sheet);
    assert_eq!(undo_len(&s), undo_before + 1);

    run_ok(&mut s, "history.undo", ParamValues::new());
    assert!(
        first_sheet(&s).protect_sheet,
        "undo must restore protection"
    );
}

/// Scenario: Protection XLSX round trip keeps flags and edit ranges
#[test]
fn scenario_protection_round_trip_keeps_flags_and_edit_ranges() {
    let mut s = session();
    assert!(
        exec_with_candidates(
            &mut s,
            "review.allowEditRanges",
            &[
                (&["title", "name"], "NhapLieu"),
                (&["range", "ref"], "A1:A5")
            ],
        )
        .outcome
        .is_complete()
    );
    assert!(
        exec_with_candidates(
            &mut s,
            "review.protectSheet",
            &[(&["insertRows", "allowInsertRows"], "false")],
        )
        .outcome
        .is_complete()
    );

    let bytes = match vietcell_io::spreadsheet::write(&cmd::file::export_book(
        book(&s),
        Default::default(),
    )) {
        Ok(b) => b,
        Err(e) => unreachable!("xlsx write must succeed: {e}"),
    };
    let path = std::env::temp_dir().join(format!(
        "vietcell-protect-roundtrip-{}.xlsx",
        std::process::id()
    ));
    if let Err(e) = std::fs::write(&path, bytes) {
        unreachable!("temp write failed: {e}");
    }
    let mut reopened = session();
    let opened = reopened.execute(
        "file.open",
        ParamValues::new().with("path", ParamValue::Text(path.display().to_string())),
    );
    let _ = std::fs::remove_file(&path);
    assert!(opened.outcome.is_complete(), "{opened:?}");

    assert!(first_sheet(&reopened).protect_sheet);
    // Editing inside A1:A5 (unpassworded allowEditRange) succeeds, while inserting rows remains blocked.
    put(&mut reopened, "A2", "77");
    assert_eq!(value_at(&reopened, "A2"), Value::Number(77.0));
    let ins = reopened.execute(
        "row.insert",
        ParamValues::new()
            .with("at", ParamValue::Text("1".into()))
            .with("count", ParamValue::Text("1".into())),
    );
    assert!(
        !ins.outcome.is_complete(),
        "insertRows=false flag must survive round trip"
    );
}

/// Verify navigation, visibility, and conversion commands are registered
#[test]
fn scenario_comment_navigation_and_note_conversion_commands_registered() {
    let s = session();
    for cmd_id in [
        "review.newComment",
        "review.replyComment",
        "review.resolveComment",
        "review.deleteComment",
        "review.previousComment",
        "review.nextComment",
        "review.showComments",
        "review.convertToComments",
        "review.protectSheet",
        "review.unprotectSheet",
        "review.protectWorkbook",
        "review.allowEditRanges",
    ] {
        require_command(&s, cmd_id);
    }
}
