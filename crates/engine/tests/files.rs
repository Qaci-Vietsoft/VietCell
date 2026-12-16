#![cfg(test)]
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
use vietcell_core::value::Value;
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "vietcell-files-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn session() -> Session {
    let mut s = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    s.execute("file.new", ParamValues::new());
    s
}
fn path(path: &std::path::Path) -> ParamValues {
    ParamValues::new().with("path", ParamValue::Text(path.display().to_string()))
}
fn set(s: &mut Session, text: &str) {
    assert!(
        s.execute(
            "cell.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell("A1".parse().unwrap()))
                .with("text", ParamValue::Text(text.to_owned()))
        )
        .outcome
        .is_complete()
    );
}
fn value(s: &Session) -> Value {
    s.active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap()
        .sheets()
        .first()
        .unwrap()
        .cells
        .get("A1".parse().unwrap())
        .cached_value()
        .clone()
}
#[test]
fn native_vietnamese_directories_with_spaces_save_and_reopen_with_their_paths_intact() {
    let dir = Directory::new();
    let mut folder = dir.0.join("Hồ sơ lớp 12").join("Học kỳ một");
    for _ in 0..8 {
        folder = folder.join("Tài liệu bổ sung cho lớp 12");
    }
    std::fs::create_dir_all(&folder).unwrap();
    let target = folder.join("Điểm Nguyễn Thị Ánh.xlsx");
    assert!(target.to_string_lossy().chars().count() > 260);
    let mut s = session();
    set(&mut s, "Tiếng Việt đủ dấu");
    let result = s.execute("file.saveAs", path(&target));
    assert!(result.outcome.is_complete(), "{result:?}");
    assert_eq!(
        s.active_document().unwrap().file().unwrap().path.as_ref(),
        Some(&target)
    );
    let mut reopened = session();
    assert!(
        reopened
            .execute("file.open", path(&target))
            .outcome
            .is_complete()
    );
    assert_eq!(value(&reopened), Value::text("Tiếng Việt đủ dấu"));
    assert_eq!(
        reopened
            .active_document()
            .unwrap()
            .file()
            .unwrap()
            .path
            .as_ref(),
        Some(&target)
    );
}
#[test]
fn case_only_save_obeys_the_actual_filesystem_and_requires_explicit_replacement() {
    let dir = Directory::new();
    let original = dir.0.join("Report.xlsx");
    let requested = dir.0.join("report.xlsx");
    let mut s = session();
    set(&mut s, "1");
    assert!(
        s.execute("file.saveAs", path(&original))
            .outcome
            .is_complete()
    );
    let old = std::fs::read(&original).unwrap();
    set(&mut s, "42");
    let before = s.active_document().unwrap().content_snapshot();
    let undo = s.active_document().unwrap().history().undo_len();
    let insensitive = requested.exists();
    assert_eq!(
        cmd::file::case_collision(&requested).unwrap().is_some(),
        insensitive
    );
    let result = s.execute("file.saveAs", path(&requested));
    if insensitive {
        let shown = result.format(&vietcell_i18n::Catalogue::vietnamese().unwrap());
        assert!(!shown.is_success);
        assert!(shown.text.contains("chữ hoa/thường"));
        assert_eq!(std::fs::read(&original).unwrap(), old);
        assert!(std::sync::Arc::ptr_eq(
            &before,
            &s.active_document().unwrap().content_snapshot()
        ));
        assert!(s.active_document().unwrap().is_modified());
        let result = s.execute(
            "file.saveAs",
            path(&requested).with("allowCaseOverwrite", ParamValue::Logical(true)),
        );
        assert!(result.outcome.is_complete(), "{result:?}");
        assert!(
            result
                .outcome
                .warnings()
                .iter()
                .any(|w| w.message == "Replaced the file whose name differed only in letter case")
        );
        assert_ne!(std::fs::read(&original).unwrap(), old);
    } else {
        assert!(result.outcome.is_complete(), "{result:?}");
        assert_eq!(std::fs::read(&original).unwrap(), old);
        assert!(requested.is_file());
    }
    assert_eq!(s.active_document().unwrap().history().undo_len(), undo);
    assert_eq!(value(&s), Value::Number(42.0));
    assert!(!s.active_document().unwrap().is_modified());
    assert!(
        s.execute("file.save", ParamValues::new())
            .outcome
            .is_complete(),
        "a confirmed path must remain usable by normal Save"
    );
}
#[test]
fn unusable_paths_report_localized_reasons_without_mutating_or_creating_files() {
    let dir = Directory::new();
    let mut s = session();
    set(&mut s, "Giữ nguyên");
    let before = s.active_document().unwrap().content_snapshot();
    let undo = s.active_document().unwrap().history().undo_len();
    let mut cases = vec![
        (dir.0.join("bad\0.xlsx"), "NUL"),
        (dir.0.join("missing").join("report.xlsx"), "không tồn tại"),
        (dir.0.join(format!("{}.xlsx", "x".repeat(1000))), "giới hạn"),
    ];
    #[cfg(windows)]
    cases.push((dir.0.join("bad?.xlsx"), "không hợp lệ"));
    // Keep the vector mutable on both platforms without suppressing unused-mut lint.
    cases.push((dir.0.join("folder.xlsx"), "không đúng kiểu"));
    std::fs::create_dir(dir.0.join("folder.xlsx")).unwrap();
    for (target, reason) in cases {
        let result = s.execute("file.saveAs", path(&target));
        let shown = result.format(&vietcell_i18n::Catalogue::vietnamese().unwrap());
        assert!(!shown.is_success);
        assert!(shown.text.contains(reason), "{}", shown.text);
        assert!(!shown.text.contains('\0'));
        let doc = s.active_document().unwrap();
        assert!(std::sync::Arc::ptr_eq(&before, &doc.content_snapshot()));
        assert_eq!(doc.history().undo_len(), undo);
        assert!(doc.is_modified());
        assert!(doc.file().is_none());
    }
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
}
#[test]
fn reopening_a_canonical_file_activates_its_existing_unsaved_document() {
    let dir = Directory::new();
    let source = dir.0.join("Sổ đang mở.xlsx");
    let mut s = session();
    set(&mut s, "1");
    assert!(
        s.execute("file.saveAs", path(&source))
            .outcome
            .is_complete()
    );
    let id = s.active_id();
    set(&mut s, "99");
    let snapshot = s.active_document().unwrap().content_snapshot();
    let history = s.active_document().unwrap().history().undo_len();
    assert!(
        s.execute("file.new", ParamValues::new())
            .outcome
            .is_complete()
    );
    let count = s.documents().count();
    std::fs::write(&source, b"external changed bytes").unwrap();
    let alias = dir.0.join(".").join("Sổ đang mở.xlsx");
    let result = s.execute("file.open", path(&alias));
    assert!(result.outcome.is_complete(), "{result:?}");
    assert_eq!(s.active_id(), id);
    assert_eq!(s.documents().count(), count);
    assert_eq!(value(&s), Value::Number(99.0));
    let doc = s.active_document().unwrap();
    assert!(std::sync::Arc::ptr_eq(&snapshot, &doc.content_snapshot()));
    assert_eq!(doc.history().undo_len(), history);
    assert!(doc.is_modified());
    assert!(
        result
            .format(&vietcell_i18n::Catalogue::vietnamese().unwrap())
            .text
            .contains("đang mở")
    );
}
#[test]
fn reopening_an_imported_csv_keeps_its_unsaved_changes_without_a_second_document() {
    let dir = Directory::new();
    let source = dir.0.join("Nguồn.csv");
    let mut s = session();
    std::fs::write(&source, "12").unwrap();
    assert!(s.execute("file.open", path(&source)).outcome.is_complete());
    let id = s.active_id();
    set(&mut s, "42");
    s.execute("file.new", ParamValues::new());
    let count = s.documents().count();
    assert!(s.execute("file.open", path(&source)).outcome.is_complete());
    assert_eq!(s.active_id(), id);
    assert_eq!(s.documents().count(), count);
    assert_eq!(value(&s), Value::Number(42.0));
    assert!(s.active_document().unwrap().file().unwrap().path.is_none());
}
#[test]
fn locked_files_require_explicit_read_only_open_and_keep_the_source_protected() {
    let dir = Directory::new();
    let source = dir.0.join("Có khóa.xlsx");
    let copy = dir.0.join("Bản sao.xlsx");
    let mut writer = session();
    set(&mut writer, "17");
    assert!(
        writer
            .execute("file.saveAs", path(&source))
            .outcome
            .is_complete()
    );
    let original = std::fs::read(&source).unwrap();
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1);
    }
    let lock = options.open(&source).unwrap();
    #[cfg(not(windows))]
    lock.try_lock().unwrap();
    assert!(cmd::file::needs_read_only(&source).unwrap());
    let mut s = session();
    set(&mut s, "5");
    let before = s.active_document().unwrap().content_snapshot();
    let count = s.documents().count();
    let result = s.execute("file.open", path(&source));
    assert!(!result.outcome.is_complete());
    assert!(
        result
            .format(&vietcell_i18n::Catalogue::vietnamese().unwrap())
            .text
            .contains("chỉ đọc")
    );
    assert!(std::sync::Arc::ptr_eq(
        &before,
        &s.active_document().unwrap().content_snapshot()
    ));
    assert_eq!(s.documents().count(), count);
    let result = s.execute(
        "file.open",
        path(&source).with("readOnly", ParamValue::Logical(true)),
    );
    assert!(result.outcome.is_complete(), "{result:?}");
    assert_eq!(value(&s), Value::Number(17.0));
    assert!(s.active_document().unwrap().file().unwrap().read_only);
    assert!(s.active_document().unwrap().file().unwrap().path.is_none());
    drop(lock);
    set(&mut s, "23");
    assert!(
        !s.execute(
            "file.saveAs",
            path(&source).with("allowConversion", ParamValue::Logical(true))
        )
        .outcome
        .is_complete()
    );
    let alias = dir.0.join(".").join("Có khóa.xlsx");
    assert!(
        !s.execute(
            "file.saveAs",
            path(&alias).with("allowConversion", ParamValue::Logical(true))
        )
        .outcome
        .is_complete()
    );
    assert_eq!(std::fs::read(&source).unwrap(), original);
    assert!(
        s.execute(
            "file.saveAs",
            path(&copy).with("allowConversion", ParamValue::Logical(true))
        )
        .outcome
        .is_complete()
    );
    assert!(!s.active_document().unwrap().file().unwrap().read_only);
    assert_ne!(std::fs::read(&copy).unwrap(), original);
}
#[test]
fn read_only_imports_cannot_overwrite_their_source_through_export() {
    let dir = Directory::new();
    let source = dir.0.join("Nguồn chỉ đọc.csv");
    let target = dir.0.join("Bản xuất.csv");
    let mut s = session();
    std::fs::write(&source, "001;Nguyễn Thị Ánh").unwrap();
    let original = std::fs::read(&source).unwrap();
    assert!(
        s.execute(
            "file.open",
            path(&source).with("readOnly", ParamValue::Logical(true))
        )
        .outcome
        .is_complete()
    );
    assert!(
        !s.execute("file.exportCsv", path(&source))
            .outcome
            .is_complete()
    );
    assert_eq!(std::fs::read(&source).unwrap(), original);
    assert!(
        s.execute("file.exportCsv", path(&target))
            .outcome
            .is_complete()
    );
    std::fs::remove_file(&source).unwrap();
    assert!(
        !s.execute("file.exportCsv", path(&source))
            .outcome
            .is_complete()
    );
    assert!(!source.exists());
}
#[test]
fn format_listing_matches_import_only_save_refusals() {
    let dir = Directory::new();
    let mut s = session();
    set(&mut s, "Không thay đổi");
    let before = value(&s);
    let result = s.execute("file.formats", ParamValues::new());
    let shown = result.format(&vietcell_i18n::Catalogue::vietnamese().unwrap());
    assert!(shown.is_success);
    assert!(shown.text.contains("xlsx, xls, xlsb, ods, csv, tsv"));
    assert!(shown.text.contains("Lưu: xlsx"));
    assert!(shown.text.contains("ods, csv, tsv, pdf"));
    for extension in ["xls", "xlsb", "unsupported"] {
        let target = dir.0.join(format!("refused.{extension}"));
        assert!(
            !s.execute("file.saveAs", path(&target))
                .outcome
                .is_complete()
        );
        assert!(!target.exists());
        assert_eq!(value(&s), before);
    }
}
#[test]
fn renamed_and_extension_free_text_open_by_content_and_bad_content_keeps_the_session() {
    let dir = Directory::new();
    let mut s = session();
    for name in ["Bảng điểm.xlsx", "Bảng điểm"] {
        let target = dir.0.join(name);
        std::fs::write(&target, "Nguyễn Thị Ánh;8,75\r\n").unwrap();
        assert!(cmd::file::needs_text_preview(&target).unwrap());
        let result = s.execute("file.open", path(&target));
        assert!(result.outcome.is_complete(), "{:?}", result.outcome);
        assert_eq!(value(&s), Value::text("Nguyễn Thị Ánh"));
        let mismatch = result
            .outcome
            .warnings()
            .iter()
            .any(|w| w.message == "The file content differs from its extension");
        assert_eq!(mismatch, name.ends_with("xlsx"));
    }
    let before_id = s.active_id();
    let invalid = dir.0.join("bad.xlsx");
    std::fs::write(&invalid, b"\x89PNG\r\n\x1a\n\0").unwrap();
    assert!(!s.execute("file.open", path(&invalid)).outcome.is_complete());
    assert_eq!(s.active_id(), before_id);
    assert_eq!(value(&s), Value::text("Nguyễn Thị Ánh"));
}

#[test]
fn legacy_preview_redecodes_on_override_and_commit_reports_the_selected_encoding() {
    let dir = Directory::new();
    let target = dir.0.join("Danh sách VNI.csv");
    std::fs::write(&target, b"Nguye\xe3n Va\xean Minh;8,75\r\n").unwrap();
    let guessed = cmd::file::preview_text(&path(&target)).unwrap();
    assert_eq!(guessed.encoding, "VNI Windows");
    assert!(guessed.confidence.is_some());
    let wrong = path(&target).with("encoding", ParamValue::Choice("utf8".into()));
    let replaced = cmd::file::preview_text(&wrong).unwrap();
    assert!(!replaced.warnings.is_empty());
    assert!(
        replaced
            .rows
            .first()
            .unwrap()
            .first()
            .unwrap()
            .contains('\u{fffd}')
    );
    let chosen = path(&target).with("encoding", ParamValue::Choice("vni".into()));
    let preview = cmd::file::preview_text(&chosen).unwrap();
    assert_eq!(
        preview.rows.first().unwrap().first().unwrap(),
        "Nguyễn Văn Minh"
    );
    assert_eq!(preview.confidence, None);
    let mut s = session();
    let result = s.execute("file.open", chosen);
    assert!(result.outcome.is_complete(), "{:?}", result.outcome);
    assert_eq!(value(&s), Value::text("Nguyễn Văn Minh"));
    assert!(
        result
            .format(&vietcell_i18n::Catalogue::vietnamese().unwrap())
            .warnings
            .iter()
            .any(|w| w.contains("VNI Windows"))
    );
}
#[test]
fn open_edit_save_undo_and_conversion_keep_original_bytes_until_explicitly_converted() {
    let dir = Directory::new();
    let target = dir.0.join("Báo cáo học kỳ.xlsx");
    let mut s = session();
    set(&mut s, "Nguyễn Vũ Huy");
    assert!(
        s.execute("file.saveAs", path(&target))
            .outcome
            .is_complete()
    );
    assert!(!s.active_document().unwrap().is_modified());
    let bytes = std::fs::read(&target).unwrap();
    assert!(
        s.execute("file.save", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(bytes, std::fs::read(&target).unwrap());
    assert!(
        s.execute("document.close", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert!(s.execute("file.open", path(&target)).outcome.is_complete());
    assert_eq!(value(&s), Value::text("Nguyễn Vũ Huy"));
    set(&mut s, "8,75");
    assert!(
        !s.execute("file.save", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(bytes, std::fs::read(&target).unwrap());
    assert!(s.active_document().unwrap().is_modified());
    assert!(
        s.execute(
            "file.save",
            ParamValues::new().with("allowConversion", ParamValue::Logical(true))
        )
        .outcome
        .is_complete()
    );
    assert!(!s.active_document().unwrap().is_modified());
    assert!(
        s.execute("history.undo", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s), Value::text("Nguyễn Vũ Huy"));
    assert!(s.active_document().unwrap().is_modified());
    assert!(
        s.execute(
            "document.close",
            ParamValues::new().with("decision", ParamValue::Choice("discard".into()))
        )
        .outcome
        .is_complete()
    );
    assert!(s.execute("file.open", path(&target)).outcome.is_complete());
    assert_eq!(value(&s), Value::Number(8.75));
}
#[test]
fn failed_save_and_corrupt_open_leave_document_and_existing_file_intact() {
    let dir = Directory::new();
    let target = dir.0.join("existing.xlsx");
    std::fs::write(&target, b"PK\x03\x04broken").unwrap();
    let mut s = session();
    set(&mut s, "42");
    let missing = dir.0.join("missing").join("file.xlsx");
    assert!(
        !s.execute("file.saveAs", path(&missing))
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s), Value::Number(42.0));
    assert!(s.active_document().unwrap().is_modified());
    let count = s.documents().count();
    assert!(!s.execute("file.open", path(&target)).outcome.is_complete());
    assert_eq!(count, s.documents().count());
    assert_eq!(std::fs::read(&target).unwrap(), b"PK\x03\x04broken");
    assert!(dir.0.read_dir().unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp")
    }));
}

#[test]
fn read_only_save_target_fails_without_changing_file_path_history_or_values() {
    let dir = Directory::new();
    let target = dir.0.join("Bảng điểm chỉ đọc.xlsx");
    std::fs::write(&target, b"original workbook").unwrap();
    let mut permissions = std::fs::metadata(&target).unwrap().permissions();
    let original_permissions = permissions.clone();
    permissions.set_readonly(true);
    std::fs::set_permissions(&target, permissions).unwrap();
    struct Restore {
        path: PathBuf,
        permissions: std::fs::Permissions,
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.path, self.permissions.clone());
        }
    }
    let restore = Restore {
        path: target.clone(),
        permissions: original_permissions,
    };
    let mut s = session();
    set(&mut s, "Nguyễn Văn Minh");
    let before = s.active_document().unwrap().history().undo_len();
    let selection = s.active_document().unwrap().selection().clone();
    let result = s.execute("file.saveAs", path(&target));
    drop(restore);
    assert!(!result.outcome.is_complete());
    assert_eq!(std::fs::read(&target).unwrap(), b"original workbook");
    assert_eq!(value(&s), Value::text("Nguyễn Văn Minh"));
    assert!(s.active_document().unwrap().is_modified());
    assert!(s.active_document().unwrap().file().is_none());
    assert_eq!(s.active_document().unwrap().history().undo_len(), before);
    assert_eq!(s.active_document().unwrap().selection(), &selection);
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[test]
fn strict_form_notice_reaches_the_command_result_with_vietnamese_data_intact() {
    let dir = Directory::new();
    let target = dir.0.join("Strict.xlsx");
    std::fs::write(
        &target,
        include_bytes!("../../io/tests/corpus/namespaces/strict.xlsx"),
    )
    .unwrap();
    let mut s = session();
    let result = s.execute("file.open", path(&target));
    assert!(result.outcome.is_complete());
    assert_eq!(value(&s), Value::text("Tiếng Việt: Trường Nguyễn Du"));
    let text = result.format(&vietcell_i18n::Catalogue::vietnamese().unwrap());
    assert!(
        text.warnings
            .iter()
            .any(|w| w.contains("Kiểu sổ XLSX: Strict"))
    );
}

#[test]
fn hostile_package_refusals_preserve_the_open_document_selection_history_and_save_state() {
    let dir = Directory::new();
    let target = dir.0.join("hostile.xlsx");
    let mut s = session();
    set(&mut s, "Nguyễn Văn Minh");
    assert!(
        s.execute(
            "selection.set",
            ParamValues::new().with("cell", ParamValue::Cell("B2".parse().unwrap()))
        )
        .outcome
        .is_complete()
    );
    let document = s.active_document().unwrap();
    let before = document.content_snapshot();
    let selection = document.selection().clone();
    let undo = document.history().undo_len();
    let active = s.active_id();
    let count = s.documents().count();
    for bytes in [
        include_bytes!("../../io/fuzz/corpus/truncated-package.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/cyclic-relationships.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/mislabelled-workbook.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/enormous-real-rectangle.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/deep-xml.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/recursive-entities.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/shared-text-expansion.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/shared-formula-expansion.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/truncated-xml.xlsx").as_slice(),
    ] {
        std::fs::write(&target, bytes).unwrap();
        let result = s.execute("file.open", path(&target));
        assert!(!result.outcome.is_complete());
        let document = s.active_document().unwrap();
        assert!(std::sync::Arc::ptr_eq(
            &before,
            &document.content_snapshot()
        ));
        assert_eq!(document.selection(), &selection);
        assert_eq!(document.history().undo_len(), undo);
        assert!(document.is_modified());
        assert!(document.file().is_none());
        assert_eq!(s.active_id(), active);
        assert_eq!(s.documents().count(), count);
        assert_eq!(value(&s), Value::text("Nguyễn Văn Minh"));
    }
}

#[test]
fn truncated_package_locations_reach_translated_command_failures() {
    let dir = Directory::new();
    let target = dir.0.join("truncated.xlsx");
    let mut s = session();
    set(&mut s, "42");
    for bytes in [
        include_bytes!("../../io/fuzz/corpus/truncated-package.xlsx").as_slice(),
        include_bytes!("../../io/fuzz/corpus/truncated-xml.xlsx").as_slice(),
    ] {
        std::fs::write(&target, bytes).unwrap();
        let result = s.execute("file.open", path(&target));
        assert!(!result.outcome.is_complete());
        let text = result.format(&vietcell_i18n::Catalogue::vietnamese().unwrap());
        assert_eq!(text.exit_code, 3);
        assert!(text.text.contains("byte"), "{}", text.text);
        assert_eq!(value(&s), Value::Number(42.0));
    }
}

#[test]
fn failed_delimited_open_keeps_the_document_selection_and_history() {
    let dir = Directory::new();
    let target = dir.0.join("bad.csv");
    let mut s = session();
    set(&mut s, "42");
    s.execute(
        "selection.set",
        ParamValues::new().with("cell", ParamValue::Cell("B2".parse().unwrap())),
    );
    let before = s.active_document().unwrap().content_snapshot();
    let selection = s.active_document().unwrap().selection().clone();
    let undo = s.active_document().unwrap().history().undo_len();
    let count = s.documents().count();
    for bytes in [
        b"a;\"unfinished".as_slice(),
        b"a;\"closed\"tail",
        b"a;\0text",
    ] {
        std::fs::write(&target, bytes).unwrap();
        assert!(!s.execute("file.open", path(&target)).outcome.is_complete());
        let doc = s.active_document().unwrap();
        assert!(std::sync::Arc::ptr_eq(&before, &doc.content_snapshot()));
        assert_eq!(doc.selection(), &selection);
        assert_eq!(doc.history().undo_len(), undo);
        assert!(doc.is_modified());
        assert!(doc.file().is_none());
        assert_eq!(s.documents().count(), count);
    }
}
#[test]
fn csv_import_does_not_overwrite_source_when_saved_as_xlsx() {
    let dir = Directory::new();
    let csv = dir.0.join("Danh sách.csv");
    let xlsx = dir.0.join("Danh sách.xlsx");
    let text = "Nguyễn Vũ Huy;8,75\r\n";
    std::fs::write(&csv, text).unwrap();
    let mut s = session();
    assert!(s.execute("file.open", path(&csv)).outcome.is_complete());
    assert_eq!(value(&s), Value::text("Nguyễn Vũ Huy"));
    assert!(
        !s.execute("file.save", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert!(s.execute("file.saveAs", path(&xlsx)).outcome.is_complete());
    assert_eq!(std::fs::read_to_string(&csv).unwrap(), text);
    let export = dir.0.join("Xuất.tsv");
    assert!(
        s.execute("file.exportCsv", path(&export))
            .outcome
            .is_complete()
    );
    assert!(
        std::fs::read_to_string(export)
            .unwrap()
            .contains("\"Nguyễn Vũ Huy\"\t\"8,75\"")
    );
}
#[test]
fn renamed_ods_with_a_long_tab_name_opens_and_saves_as_a_real_xlsx() {
    let dir = Directory::new();
    let imported = dir.0.join("incoming.data");
    let target = dir.0.join("converted.xlsx");
    let mut session = session();
    set(&mut session, "001 học sinh");
    let book = session
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    let mut file = cmd::file::export_book(book, Default::default());
    let sheet = file.sheets.first_mut().unwrap();
    sheet.name = "Bảng điểm khối mười hai học kỳ một năm 2026".into();
    let bytes = vietcell_io::ods::write_values(sheet).unwrap();
    std::fs::write(&imported, &bytes).unwrap();
    let opened = session.execute("file.open", path(&imported)).outcome;
    assert!(opened.is_complete());
    assert!(
        opened
            .warnings()
            .iter()
            .any(|w| w.message == "Sheet name changed to fit XLSX naming rules")
    );
    assert!(
        opened
            .warnings()
            .iter()
            .any(|w| w.message == "The file content differs from its extension")
    );
    assert_eq!(value(&session), Value::text("001 học sinh"));
    assert!(
        session
            .execute("file.saveAs", path(&target))
            .outcome
            .is_complete()
    );
    assert_eq!(std::fs::read(imported).unwrap(), bytes);
    assert_eq!(
        vietcell_io::spreadsheet::read(&std::fs::read(target).unwrap())
            .unwrap()
            .workbook
            .sheets[0]
            .name,
        "Trang 1"
    );
}

#[test]
fn preview_and_commit_share_column_types_and_identifier_preservation() {
    let dir = Directory::new();
    let path = dir.0.join("Mã.csv");
    std::fs::write(&path, "123;8,75;0123456789;1234567890123456789").unwrap();
    let values = ParamValues::new()
        .with("path", ParamValue::Text(path.display().to_string()))
        .with("textColumns", ParamValue::Text("1".to_owned()));
    let preview = cmd::file::preview_text(&values).unwrap();
    assert_eq!(preview.encoding, "UTF-8");
    assert_eq!(preview.separator, b';');
    assert_eq!(preview.columns, 4);
    assert_eq!(preview.rows.first().unwrap().first().unwrap(), "123");
    let mut s = session();
    assert!(s.execute("file.open", values).outcome.is_complete());
    let b = s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    let cells = &b.sheets().first().unwrap().cells;
    for (a, text) in [
        ("A1", "123"),
        ("C1", "0123456789"),
        ("D1", "1234567890123456789"),
    ] {
        assert_eq!(
            cells.get(a.parse().unwrap()).cached_value(),
            &Value::text(text)
        );
    }
    assert_eq!(
        cells.get("B1".parse().unwrap()).cached_value(),
        &Value::Number(8.75)
    );
}

#[test]
fn ordered_csv_columns_override_session_locale_and_preview_matches_commit() {
    let dir = Directory::new();
    let target = dir.0.join("Ordered.csv");
    std::fs::write(
        &target,
        "0912345678;8.75;03/04/2026;bad;hidden;03/04/2026\n",
    )
    .unwrap();
    let mut s = session();
    assert!(
        s.execute(
            "data.setLocale",
            ParamValues::new().with("locale", ParamValue::Text("en-US".into()))
        )
        .outcome
        .is_complete()
    );
    let params = path(&target)
        .with("delimiter", ParamValue::Choice("semicolon".into()))
        .with(
            "columnTypes",
            ParamValue::Text("1:text,3:date-dmy,4:number,5:skip".into()),
        );
    let preview =
        cmd::file::preview_text_with_locale(&params, &s.locale().unwrap().locale).unwrap();
    assert_eq!((preview.row_count, preview.columns), (1, 6));
    assert_eq!(preview.rows.first().unwrap().get(1).unwrap(), "8.75");
    assert_eq!(preview.rows.first().unwrap().get(4).unwrap(), "");
    assert!(preview.warnings.iter().any(|w| w.location == "Trang 1!D1"));
    let result = s.execute("file.open", params);
    assert!(result.outcome.is_complete());
    assert!(
        result
            .format(&vietcell_i18n::Catalogue::vietnamese().unwrap())
            .warnings
            .iter()
            .any(|w| w.contains("Trang 1!D1") && w.contains("kiểu cột"))
    );
    let book = s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    let sheet = book.sheets().first().unwrap();
    assert_eq!(
        sheet.cells.get("A1".parse().unwrap()).cached_value(),
        &Value::text("0912345678")
    );
    assert_eq!(
        sheet.cells.get("B1".parse().unwrap()).cached_value(),
        &Value::Number(8.75)
    );
    assert_eq!(
        sheet.cells.get("E1".parse().unwrap()).cached_value(),
        &Value::Blank
    );
    for (address, expected) in [("C1", "2026-04-03"), ("F1", "2026-03-04")] {
        let Value::Number(serial) = sheet.cells.get(address.parse().unwrap()).cached_value() else {
            panic!("expected a date");
        };
        assert_eq!(
            vietcell_core::serial::split(*serial, vietcell_core::serial::DateSystem::Y1900)
                .unwrap()
                .0
                .written(),
            expected
        );
    }
}

#[test]
fn malformed_column_choices_fail_without_opening_or_modifying_a_document() {
    let dir = Directory::new();
    let target = dir.0.join("Choice.csv");
    std::fs::write(&target, "7;8").unwrap();
    let mut s = session();
    set(&mut s, "42");
    let before = s.active_document().unwrap().content_snapshot();
    let count = s.documents().count();
    let selection = s.active_document().unwrap().selection().clone();
    let undo = s.active_document().unwrap().history().undo_len();
    for invalid in [
        "0:text",
        "16385:text",
        "1:unknown",
        "1:text,1:number",
        "1:date",
        "1:text,",
    ] {
        let params = path(&target).with("columnTypes", ParamValue::Text(invalid.into()));
        assert!(cmd::file::preview_text(&params).is_err());
        assert!(!s.execute("file.open", params).outcome.is_complete());
        let doc = s.active_document().unwrap();
        assert!(std::sync::Arc::ptr_eq(&before, &doc.content_snapshot()));
        assert_eq!(doc.selection(), &selection);
        assert_eq!(doc.history().undo_len(), undo);
        assert_eq!(s.documents().count(), count);
    }
    let params = path(&target).with("columnTypes", ParamValue::Text("x".repeat(512 * 1024 + 1)));
    assert!(
        cmd::file::preview_text(&params)
            .err()
            .unwrap()
            .contains("524288")
    );
}

#[test]
fn skipping_every_column_retains_preview_controls_and_imports_a_valid_empty_sheet() {
    let dir = Directory::new();
    let target = dir.0.join("Skip.csv");
    std::fs::write(&target, "one;two\nthree;four").unwrap();
    let params = path(&target).with("columnTypes", ParamValue::Text("1:skip,2:skip".into()));
    let preview = cmd::file::preview_text(&params).unwrap();
    assert_eq!((preview.row_count, preview.columns), (2, 2));
    assert!(preview.rows.iter().flatten().all(String::is_empty));
    let mut s = session();
    assert!(s.execute("file.open", params).outcome.is_complete());
    assert_eq!(value(&s), Value::Blank);
}

#[test]
fn preview_windows_reach_late_columns_and_accept_choices_for_the_full_sheet_width() {
    let dir = Directory::new();
    let target = dir.0.join("Wide.csv");
    let source = (1..=20)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(";");
    std::fs::write(&target, source).unwrap();
    let params = path(&target).with("columnTypes", ParamValue::Text("17:text,20:skip".into()));
    let locale = vietcell_engine::locale::select(None, None).unwrap().locale;
    let preview = cmd::file::preview_text_window(&params, &locale, 17).unwrap();
    assert_eq!((preview.first_column, preview.columns), (17, 20));
    assert_eq!(preview.rows.first().unwrap(), &["17", "18", "19", ""]);
    assert_eq!(
        cmd::file::preview_text_window(&params, &locale, usize::MAX)
            .unwrap()
            .first_column,
        20
    );
    let all = (1..=16384)
        .map(|n| format!("{n}:skip"))
        .collect::<Vec<_>>()
        .join(",");
    let params = path(&target).with("columnTypes", ParamValue::Text(all));
    let preview = cmd::file::preview_text(&params).unwrap();
    assert_eq!(preview.columns, 20);
    assert!(preview.rows.iter().flatten().all(String::is_empty));
}

#[test]
fn csv_formula_interpretation_is_explicit_and_does_not_evaluate_or_resolve_links() {
    use vietcell_model::cells::CellContent;
    let dir = Directory::new();
    let target = dir.0.join("Formulas.tsv");
    let source = "=SUM(1;2)\t=RAND()\t=cmd|' /C calc'!A1\thttps://example.invalid\t=HYPERLINK(\"https://example.invalid\";\"mở\")";
    std::fs::write(&target, source).unwrap();
    let params = path(&target).with("delimiter", ParamValue::Choice("tab".into()));
    let mut s = session();
    assert!(s.execute("file.open", params.clone()).outcome.is_complete());
    assert_eq!(value(&s), Value::text("=SUM(1;2)"));
    let params = params.with("interpretFormulas", ParamValue::Logical(true));
    let preview = cmd::file::preview_text(&params).unwrap();
    assert!(
        preview
            .rows
            .first()
            .unwrap()
            .first()
            .unwrap()
            .starts_with("=SUM(")
    );
    assert!(preview.warnings.iter().any(|w| {
        w.detail_key
            .starts_with("Formula interpretation was enabled")
    }));
    assert!(
        s.execute("document.close", ParamValues::new())
            .outcome
            .is_complete()
    );
    let result = s.execute("file.open", params);
    assert!(result.outcome.is_complete());
    assert!(
        result
            .format(&vietcell_i18n::Catalogue::vietnamese().unwrap())
            .warnings
            .iter()
            .any(|w| w.contains("chưa được tính toán"))
    );
    let book = s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    let sheet = book.sheets().first().unwrap();
    for address in ["A1", "B1", "E1"] {
        let CellContent::Formula { cached, .. } =
            &sheet.cells.get(address.parse().unwrap()).content
        else {
            panic!("opt-in must parse a formula");
        };
        assert_eq!(cached, &Value::Blank, "import must not evaluate {address}");
    }
    assert_eq!(
        sheet.cells.get("C1".parse().unwrap()).cached_value(),
        &Value::text("=cmd|' /C calc'!A1")
    );
    assert_eq!(
        sheet.cells.get("D1".parse().unwrap()).cached_value(),
        &Value::text("https://example.invalid")
    );
    assert!(sheet.hyperlinks.is_empty());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), source);
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[test]
fn csv_formula_interpretation_respects_forced_column_types() {
    use vietcell_model::cells::CellContent;
    let dir = Directory::new();
    let target = dir.0.join("Forced.tsv");
    std::fs::write(&target, "=1+2").unwrap();
    for (name, extra) in [
        ("allText", ParamValue::Logical(true)),
        ("textColumns", ParamValue::Text("1".into())),
        ("columnTypes", ParamValue::Text("1:text".into())),
        ("columnTypes", ParamValue::Text("1:number".into())),
    ] {
        let params = path(&target)
            .with("interpretFormulas", ParamValue::Logical(true))
            .with(name, extra);
        let mut s = session();
        assert!(s.execute("file.open", params).outcome.is_complete());
        assert_eq!(value(&s), Value::text("=1+2"));
        let book = s
            .active_document()
            .unwrap()
            .content()
            .as_any()
            .downcast_ref::<Workbook>()
            .unwrap();
        assert!(matches!(
            book.sheets()
                .first()
                .unwrap()
                .cells
                .get("A1".parse().unwrap())
                .content,
            CellContent::Value(_)
        ));
    }
}

#[test]
fn csv_formula_syntax_failures_remain_text_without_panicking() {
    let dir = Directory::new();
    let target = dir.0.join("Syntax.tsv");
    for source in [
        "=SUM(".to_owned(),
        "=".to_owned() + &"(".repeat(300) + "1" + &")".repeat(299),
        "=".to_owned() + &"x".repeat(8193),
    ] {
        std::fs::write(&target, &source).unwrap();
        let params = path(&target).with("interpretFormulas", ParamValue::Logical(true));
        let preview = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            cmd::file::preview_text(&params)
        }));
        assert!(preview.is_ok());
        assert!(preview.unwrap().is_ok());
        let mut s = session();
        let result = s.execute("file.open", params);
        assert!(result.outcome.is_complete());
        assert_eq!(value(&s), Value::text(&source));
        assert!(
            result
                .outcome
                .warnings()
                .iter()
                .any(|w| w.message == "Imported formula could not be parsed; kept as text")
        );
    }
}

#[test]
fn csv_formula_candidate_limit_preserves_the_open_session() {
    let dir = Directory::new();
    let target = dir.0.join("Many.tsv");
    std::fs::write(
        &target,
        "=1\n".repeat(vietcell_engine::calculation::MAX_FORMULAS + 1),
    )
    .unwrap();
    let mut s = session();
    set(&mut s, "42");
    let before = s.active_document().unwrap().content_snapshot();
    let selection = s.active_document().unwrap().selection().clone();
    let undo = s.active_document().unwrap().history().undo_len();
    let count = s.documents().count();
    let params = path(&target).with("interpretFormulas", ParamValue::Logical(true));
    assert!(
        cmd::file::preview_text(&params)
            .err()
            .unwrap()
            .contains("10000")
    );
    assert!(!s.execute("file.open", params).outcome.is_complete());
    let doc = s.active_document().unwrap();
    assert!(std::sync::Arc::ptr_eq(&before, &doc.content_snapshot()));
    assert_eq!(doc.selection(), &selection);
    assert_eq!(doc.history().undo_len(), undo);
    assert_eq!(s.documents().count(), count);
    assert_eq!(value(&s), Value::Number(42.0));
}

#[test]
fn csv_formula_is_calculated_only_after_an_explicit_command() {
    let dir = Directory::new();
    let target = dir.0.join("Calculate.tsv");
    std::fs::write(&target, "=SUM(1;2)").unwrap();
    let params = path(&target)
        .with("delimiter", ParamValue::Choice("tab".into()))
        .with("interpretFormulas", ParamValue::Logical(true));
    let mut s = session();
    assert!(s.execute("file.open", params).outcome.is_complete());
    assert_eq!(value(&s), Value::Blank);
    assert!(
        s.execute("formula.recalculate", ParamValues::new())
            .outcome
            .is_complete()
    );
    assert_eq!(value(&s), Value::Number(3.0));
}

#[test]
fn csv_apostrophe_prefixed_fields_stay_exact_text_even_with_formula_opt_in() {
    use vietcell_model::cells::CellContent;
    let dir = Directory::new();
    let target = dir.0.join("Literal.tsv");
    std::fs::write(&target, "'=SUM(1;2)\t'0912345678").unwrap();
    let params = path(&target)
        .with("delimiter", ParamValue::Choice("tab".into()))
        .with("interpretFormulas", ParamValue::Logical(true));
    let mut s = session();
    assert!(s.execute("file.open", params).outcome.is_complete());
    assert_eq!(value(&s), Value::text("'=SUM(1;2)"));
    let book = s
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    let sheet = book.sheets().first().unwrap();
    assert_eq!(
        sheet.cells.get("B1".parse().unwrap()).cached_value(),
        &Value::text("'0912345678")
    );
    assert!(
        sheet
            .cells
            .iter()
            .all(|(_, c)| matches!(c.content, CellContent::Value(_)))
    );
}
#[test]
fn classroom_templates_have_real_styles_and_survive_exchange() {
    for kind in ["gradebook", "classList"] {
        let mut s = session();
        assert!(
            s.execute(
                "file.fromTemplate",
                ParamValues::new().with("template", ParamValue::Choice(kind.to_owned()))
            )
            .outcome
            .is_complete()
        );
        let doc = s.active_document().unwrap();
        let b = doc.content().as_any().downcast_ref::<Workbook>().unwrap();
        assert!(
            b.styles
                .get(
                    b.sheets()
                        .first()
                        .unwrap()
                        .cells
                        .get("A1".parse().unwrap())
                        .style
                )
                .font
                .bold
        );
        let file = cmd::file::export_book(b, doc.date_system());
        let data = vietcell_io::spreadsheet::write(&file).unwrap();
        let read = vietcell_io::spreadsheet::read(&data).unwrap();
        assert_eq!(
            read.workbook.sheets.first().unwrap().name,
            b.sheets().first().unwrap().name()
        );
    }
}

/// A template opens with filled example rows, not just empty headers, so it shows what it is
/// for at a glance rather than leaving the user to guess the intended content.
#[test]
fn classroom_templates_open_with_filled_sample_rows() {
    for kind in ["gradebook", "classList"] {
        let mut s = session();
        assert!(
            s.execute(
                "file.fromTemplate",
                ParamValues::new().with("template", ParamValue::Choice(kind.to_owned()))
            )
            .outcome
            .is_complete()
        );
        let doc = s.active_document().unwrap();
        let b = doc.content().as_any().downcast_ref::<Workbook>().unwrap();
        let sheet = b.sheets().first().unwrap();
        assert_eq!(
            sheet.cells.get("B2".parse().unwrap()).cached_value(),
            &Value::text("HS001"),
            "{kind}: first sample row's ID must be filled in, not left blank"
        );
        assert_eq!(
            sheet.cells.get("C2".parse().unwrap()).cached_value(),
            &Value::text("Nguyễn Văn An"),
            "{kind}: first sample row's name must be filled in"
        );
        // Beyond the sample rows, the template still leaves room for the user's own data.
        assert_eq!(
            sheet.cells.get("B10".parse().unwrap()).cached_value(),
            &Value::Blank,
            "{kind}: rows past the sample must stay blank for the user to fill in"
        );
    }
}
