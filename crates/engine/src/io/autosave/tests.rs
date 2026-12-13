use super::*;
use vietcell_core::{
    addr::{Anchor, RangeAddr},
    serial::DateSystem,
    style::{Color, StyleId, Underline},
    value::Value,
};
use vietcell_model::{
    Workbook,
    annotation::note::Note,
    cells::{Cell, CellAttributes, CellContent},
    lines::Hidden,
    sheet::visibility::Visibility,
};

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-recovery-test-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            INSTANCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let resolved = fs::canonicalize(&self.0).unwrap();
        let parent = fs::canonicalize(std::env::temp_dir()).unwrap();
        assert_eq!(resolved.parent(), Some(parent.as_path()));
        assert!(
            resolved
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("vietcell-recovery-test-")
        );
        fs::remove_dir_all(resolved).unwrap();
    }
}
#[derive(Debug)]
struct Time(AtomicU64);
impl Clock for Time {
    fn now(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}
fn selection() -> crate::session::Selection {
    crate::session::Selection::new("Bảng điểm", CellAddr::new(1, 1).unwrap())
}

#[test]
fn documented_recovery_interval_and_retention_match_the_store() {
    let docs = include_str!("../../../../../docs/file-io.md");
    for (name, value) in [
        ("INTERVAL_SECONDS", INTERVAL_SECONDS),
        ("RETENTION_SECONDS", RETENTION_SECONDS),
    ] {
        assert!(docs.contains(&format!("{name} = {value}")), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn new_recovery_directories_and_records_are_private() {
    use std::os::unix::fs::PermissionsExt;
    let root = Directory::new();
    let directory = root.0.join("private");
    let store = Store::at(directory.clone()).unwrap();
    let info = store.info(
        store.key(1),
        "private".into(),
        String::new(),
        &selection(),
        "vi-VN".into(),
    );
    store.write(&info, b"snapshot").unwrap();
    assert_eq!(
        fs::metadata(&directory).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        fs::metadata(directory.join(format!("{}.vcr", info.id)))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
}

#[test]
fn live_instances_are_excluded_and_a_terminated_instance_is_recoverable() {
    let root = Directory::new();
    let time = Arc::new(Time(AtomicU64::new(1_800_000_000)));
    let store = Store::with_clock(root.0.join("records"), time.clone()).unwrap();
    let info = store.info(
        store.key(1),
        "Bảng điểm chưa lưu".into(),
        "D:/Lớp 10/gốc.xlsx".into(),
        &selection(),
        "vi-VN".into(),
    );
    store.write(&info, b"snapshot bytes").unwrap();
    let next = Store::with_clock(root.0.join("records"), time).unwrap();
    assert!(next.list().unwrap().records.is_empty());
    assert_eq!(
        next.read(&info.id).unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    drop(store);
    assert_eq!(next.list().unwrap().records, std::slice::from_ref(&info));
    assert_eq!(
        next.read(&info.id).unwrap(),
        (info, b"snapshot bytes".to_vec())
    );
}

#[test]
fn declining_keeps_data_for_seven_more_days_and_cleanup_never_touches_the_source() {
    let root = Directory::new();
    let source_dir = root.0.join("user-work");
    fs::create_dir(&source_dir).unwrap();
    let source = source_dir.join("Dữ liệu.xlsx");
    fs::write(&source, b"original file").unwrap();
    let now = 1_800_000_000;
    let time = Arc::new(Time(AtomicU64::new(now)));
    let store = Store::with_clock(root.0.join("recovery"), time.clone()).unwrap();
    let info = store.info(
        store.key(1),
        "Dữ liệu.xlsx".into(),
        source.display().to_string(),
        &selection(),
        "vi-VN".into(),
    );
    store.write(&info, b"unsaved changes").unwrap();
    drop(store);
    let next = Store::with_clock(root.0.join("recovery"), time.clone()).unwrap();
    time.0.store(now + RETENTION_SECONDS - 1, Ordering::Relaxed);
    next.defer(&info.id).unwrap();
    time.0.store(now + RETENTION_SECONDS + 2, Ordering::Relaxed);
    assert_eq!(next.prune().unwrap(), 0);
    assert_eq!(next.read(&info.id).unwrap().1, b"unsaved changes");
    time.0.store(now + 2 * RETENTION_SECONDS, Ordering::Relaxed);
    assert_eq!(next.prune().unwrap(), 1);
    assert_eq!(fs::read(source).unwrap(), b"original file");
    assert_eq!(fs::read_dir(source_dir).unwrap().count(), 1);
}

#[test]
fn bad_ids_truncated_records_and_bad_metadata_do_not_hide_other_records() {
    let root = Directory::new();
    let store = Store::at(root.0.clone()).unwrap();
    let info = store.info(
        store.key(1),
        "Bản lưu tốt".into(),
        "../must-not-be-used".into(),
        &selection(),
        "vi-VN".into(),
    );
    let bytes = record::encode(&info, b"payload").unwrap();
    store.write(&info, b"payload").unwrap();
    drop(store);
    let next = Store::at(root.0.clone()).unwrap();
    for id in ["../outside", "/outside", "a-../b", "", "a-b/c", "a-b\\c"] {
        assert_eq!(
            next.read(id).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(next.remove(id).is_err());
    }
    for length in 0..bytes.len() {
        fs::write(root.0.join("bad-1.vcr"), &bytes[..length]).unwrap();
        let listing = next.list().unwrap();
        assert_eq!(listing.records.len(), 1);
        assert_eq!(listing.problems.len(), 1);
    }
    let mut oversized = info.clone();
    oversized.title = "a".repeat(8193);
    assert!(next.write(&oversized, b"payload").is_err());
    assert_eq!(next.read(&info.id).unwrap().1, b"payload");
}

#[test]
fn recovery_count_is_bounded_without_removing_any_existing_copy() {
    let root = Directory::new();
    let store = Store::at(root.0.clone()).unwrap();
    for n in 0..MAX_RECORDS {
        let info = store.info(
            store.key(n as u64),
            "Workbook".into(),
            String::new(),
            &selection(),
            "vi-VN".into(),
        );
        store.write(&info, b"payload").unwrap();
    }
    let info = store.info(
        store.key(999),
        "Workbook".into(),
        String::new(),
        &selection(),
        "vi-VN".into(),
    );
    assert!(
        store
            .write(&info, b"payload")
            .unwrap_err()
            .to_string()
            .contains("128 records")
    );
    assert_eq!(store.entries().unwrap().len(), MAX_RECORDS);
}

fn complete_workbook() -> Workbook {
    let mut book = Workbook::default();
    let id = book.sheets().first().unwrap().id();
    book.rename_sheet(id, "Bảng điểm").unwrap();
    let hidden = book.add_sheet("Ghi chú").unwrap();
    book.set_visibility(hidden, Visibility::VeryHidden).unwrap();
    let style = book.styles.derive(StyleId::DEFAULT, |s| {
        s.font.underline = Underline::Double;
        s.font.bold = true;
        s.font.color = Color::Theme(4, 350);
        s.num_fmt = vietcell_core::style::NumFmt::new("0.00\" điểm\"");
    });
    book.theme.colors[4] = 0x123456;
    book.manual_calculation = true;
    book.names.push(vietcell_model::workbook::DefinedName {
        name: "Diem".into(),
        scope: Some(id),
        formula: "'Bảng điểm'!A1".into(),
        comment: "Tiếng Việt".into(),
        hidden: false,
    });
    let sheet = book.sheet_mut(id).unwrap();
    sheet.tab_colour = Some([14, 115, 89]);
    sheet.lines.rows.hide(3, Hidden::ByFilter);
    sheet.lines.rows.hide(4, Hidden::ByHand);
    sheet.lines.set_row_height(9, 36.0).unwrap();
    sheet.lines.set_col_width(7, 125.0).unwrap();
    sheet.print.header[0] = "Bảng điểm — &A".into();
    sheet
        .print
        .areas
        .push(RangeAddr::parse_a1("$A$1:D9").unwrap());
    sheet.print.title_rows = Some((1, 1));
    sheet.print.row_breaks = vec![5];
    let address = CellAddr::new(1, 1).unwrap();
    sheet
        .cells
        .set(
            address,
            Cell {
                style,
                content: CellContent::Value(Value::text("Nguyễn Thị Hồng — e\u{301}")),
                attributes: Some(CellAttributes {
                    note: Some(1),
                    comment: Some(2),
                    hyperlink: Some(3),
                    validation: Some(4),
                    rich_text: Some(5),
                    checkbox: true,
                }),
            },
        )
        .unwrap();
    sheet
        .hyperlinks
        .insert(address, "https://example.invalid".into());
    sheet.notes.insert(
        address,
        Note {
            text: "Nhận xét chính xác".into(),
            author: "Thầy Hà".into(),
            visible: true,
            ..Default::default()
        },
    );
    let anchor = CellAddr::new(1, 4).unwrap();
    sheet
        .cells
        .set(
            anchor,
            Cell {
                content: CellContent::Formula {
                    source: "=SEQUENCE(3)".into(),
                    cached: Value::Number(1.0),
                    dirty: true,
                },
                ..Default::default()
            },
        )
        .unwrap();
    sheet
        .spill_ranges
        .insert(anchor, RangeAddr::parse_a1("D1:D3").unwrap());
    for row in [2, 3] {
        sheet
            .cells
            .set(
                CellAddr::new(row, 4).unwrap(),
                Cell {
                    content: CellContent::Spill {
                        anchor,
                        value: Value::Number(row as f64),
                    },
                    ..Default::default()
                },
            )
            .unwrap();
    }
    sheet
        .cells
        .set(
            CellAddr::new(vietcell_core::addr::MAX_ROW, 16384).unwrap(),
            Cell::value(Value::Logical(true)),
        )
        .unwrap();
    book
}

#[test]
fn internal_snapshot_preserves_full_current_content_without_recalculating_or_converting_xlsx() {
    let original = complete_workbook();
    let mut selected = selection();
    selected.areas = vec![
        RangeAddr::parse_a1("$A1:A$1").unwrap(),
        RangeAddr::columns(2, 4, Anchor::Absolute, Anchor::Relative).unwrap(),
    ];
    let bytes = snapshot::encode(&original, DateSystem::Y1904, &selected).unwrap();
    let (restored, system, selection) = snapshot::decode(&bytes).unwrap();
    assert_eq!(original, restored);
    assert_eq!(system, DateSystem::Y1904);
    assert_eq!(selection, selected);
    assert_eq!(
        snapshot::encode(&restored, system, &selection).unwrap(),
        bytes
    );
}

#[test]
fn hostile_snapshot_identifiers_styles_lines_and_versions_are_rejected() {
    let original = complete_workbook();
    let bytes = snapshot::encode(&original, DateSystem::Y1900, &selection()).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    for (pointer, replacement) in [
        ("/version", serde_json::json!(99)),
        ("/sheets/0/cells/0/address", serde_json::json!("XFE1")),
        ("/sheets/0/cells/0/style", serde_json::json!(99999)),
        ("/sheets/0/default_row_height", serde_json::json!(-1)),
        ("/names/0/scope", serde_json::json!(999)),
        ("/selection/sheet", serde_json::json!("Missing")),
    ] {
        let mut invalid = value.clone();
        *invalid.pointer_mut(pointer).unwrap() = replacement;
        assert!(
            snapshot::decode(&serde_json::to_vec(&invalid).unwrap()).is_err(),
            "{pointer}"
        );
    }
    let mut duplicate = value.clone();
    let cells = duplicate
        .pointer_mut("/sheets/0/cells")
        .unwrap()
        .as_array_mut()
        .unwrap();
    cells.insert(1, cells.first().unwrap().clone());
    assert!(snapshot::decode(&serde_json::to_vec(&duplicate).unwrap()).is_err());
}
