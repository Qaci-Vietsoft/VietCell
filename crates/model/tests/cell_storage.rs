use vietcell_core::{
    addr::{CellAddr, MAX_COLUMN, MAX_ROW},
    value::Value,
};
use vietcell_model::cells::*;

#[test]
fn the_last_cell_is_sparse_and_a_million_blank_reads_do_not_grow_storage() {
    let mut sheet = SheetCells::default();
    let last = CellAddr::new(MAX_ROW, MAX_COLUMN).unwrap();
    sheet.set(last, Cell::value(Value::Number(42.0))).unwrap();
    assert_eq!(sheet.len(), 1);
    assert_eq!(sheet.band_count(), 1);
    assert_eq!(sheet.get(last).cached_value(), &Value::Number(42.0));
    let before = sheet.snapshot();
    for row in 1..=1_000_000 {
        assert!(sheet.get(CellAddr::new(row, 1).unwrap()).is_blank_value());
    }
    assert!(sheet.shares_root_with(&before));
    assert_eq!(sheet.estimated_bytes(), before.estimated_bytes());
    sheet.clear(last, ClearKind::All).unwrap();
    assert!(sheet.is_empty());
    assert_eq!(sheet.band_count(), 0);
    assert_eq!(sheet.used_range(), None);
}

#[test]
fn snapshots_share_all_data_and_only_the_touched_band_copies_once() {
    let mut sheet = SheetCells::default();
    for row in 1..=192 {
        sheet
            .set(
                CellAddr::new(row, 1).unwrap(),
                Cell::value(Value::Number(f64::from(row))),
            )
            .unwrap();
    }
    let snapshot = sheet.snapshot();
    assert!(snapshot.shares_root_with(&sheet));
    let stats = sheet
        .set("A1".parse().unwrap(), Cell::value(Value::text("đã sửa")))
        .unwrap();
    assert_eq!(stats.copied_bands, 1);
    assert_eq!(stats.copied_cells, 64);
    assert_eq!(sheet.shared_bands_with(&snapshot), 2);
    assert_eq!(
        snapshot.get("A1".parse().unwrap()).cached_value(),
        &Value::Number(1.0)
    );
    assert_eq!(
        sheet
            .set("A2".parse().unwrap(), Cell::value(Value::Number(99.0)))
            .unwrap()
            .copied_bands,
        0
    );
    drop(snapshot);
    assert_eq!(
        sheet
            .set("A65".parse().unwrap(), Cell::value(Value::Number(99.0)))
            .unwrap()
            .copied_bands,
        0
    );
}

#[test]
fn bulk_write_to_one_shared_band_copies_it_once_and_clearing_preserves_style() {
    let mut sheet = SheetCells::default();
    sheet
        .set(
            "A1".parse().unwrap(),
            Cell {
                style: StyleId(7),
                ..Cell::default()
            },
        )
        .unwrap();
    assert!(sheet.get("A1".parse().unwrap()).is_blank_value());
    assert_eq!(sheet.len(), 1);
    let snapshot = sheet.snapshot();
    let stats = sheet
        .write_batch((1..=64).map(|row| {
            (
                CellAddr::new(row, 1).unwrap(),
                Cell {
                    style: StyleId(7),
                    ..Cell::value(Value::Number(3.0))
                },
            )
        }))
        .unwrap();
    assert_eq!(stats.copied_bands, 1);
    sheet
        .clear("A64".parse().unwrap(), ClearKind::Contents)
        .unwrap();
    assert_eq!(sheet.get("A64".parse().unwrap()).style, StyleId(7));
    assert!(sheet.get("A64".parse().unwrap()).is_blank_value());
    assert!(snapshot.get("A1".parse().unwrap()).is_blank_value());
    sheet.clear("A64".parse().unwrap(), ClearKind::All).unwrap();
    assert_eq!(sheet.used_range().unwrap().bottom, 63);
    sheet
        .set(
            "XFD1048576".parse().unwrap(),
            Cell {
                style: StyleId(9),
                ..Cell::default()
            },
        )
        .unwrap();
    assert_eq!(sheet.used_range().unwrap().bottom, MAX_ROW);
}

#[test]
fn iteration_and_fixture_emission_are_row_major_and_deterministic() {
    let mut sheet = SheetCells::default();
    for address in ["Z65", "B1", "A65", "A1"] {
        sheet
            .set(address.parse().unwrap(), Cell::value(Value::text(address)))
            .unwrap();
    }
    let sequence: Vec<_> = sheet.iter().map(|(a, _)| a.to_string()).collect();
    assert_eq!(sequence, ["A1", "B1", "A65", "Z65"]);
    let emit = || {
        sheet
            .iter()
            .map(|(a, c)| format!("{a}:{c:?}\n"))
            .collect::<String>()
            .into_bytes()
    };
    assert_eq!(emit(), emit());
    assert_eq!(
        sheet
            .visible(UsedRange {
                top: 1,
                bottom: 65,
                left: 1,
                right: 2
            })
            .count(),
        3
    );
}

#[test]
fn a_budget_failure_is_named_atomic_and_leaves_the_store_usable() {
    let mut sheet = SheetCells::new(AllocationBudget {
        cells: 2,
        content_bytes: 10_000,
    });
    sheet
        .set("A1".parse().unwrap(), Cell::value(Value::Number(1.0)))
        .unwrap();
    let before = sheet.snapshot();
    let result = sheet.write_batch(
        [("A2", 2.0), ("A3", 3.0)]
            .map(|(a, v)| (a.parse().unwrap(), Cell::value(Value::Number(v)))),
    );
    assert!(matches!(
        result,
        Err(StorageError::OutOfMemory {
            operation: "write cell"
        })
    ));
    assert!(sheet.shares_root_with(&before));
    assert_eq!(sheet, before);
    sheet
        .set("A1".parse().unwrap(), Cell::value(Value::Number(2.0)))
        .unwrap();
    assert_eq!(
        sheet.get("A1".parse().unwrap()).cached_value(),
        &Value::Number(2.0)
    );
    assert_eq!(
        sheet.set("A1".parse().unwrap(), Cell::value(Value::Number(f64::NAN))),
        Err(StorageError::InvalidNumber)
    );
}

#[test]
fn clearing_a_region_invalidates_bounds_once_and_bounds_queries_do_not_change_content() {
    let mut sheet = SheetCells::default();
    sheet
        .write_batch((1..=10_000).map(|row| {
            (
                CellAddr::new(row, 1).unwrap(),
                Cell::value(Value::Number(1.0)),
            )
        }))
        .unwrap();
    assert_eq!(sheet.used_range().unwrap().bottom, 10_000);
    let before = sheet.snapshot();
    sheet
        .write_batch((5_001..=10_000).map(|row| (CellAddr::new(row, 1).unwrap(), Cell::default())))
        .unwrap();
    let logical_copy = sheet.snapshot();
    assert_eq!(sheet.used_range().unwrap().bottom, 5_000);
    assert_eq!(sheet, logical_copy);
    assert_eq!(before.used_range().unwrap().bottom, 10_000);
    assert_eq!(before.len(), 10_000);
}

#[test]
fn documented_band_granularity_and_cached_bounds_match_logical_content() {
    assert!(
        include_str!("../../../docs/cell-storage.md").contains(&format!(
            "| `BAND_ROWS` | {} |",
            vietcell_model::cells::band::BAND_ROWS
        ))
    );
    let mut first = SheetCells::default();
    let mut second = SheetCells::default();
    for address in ["A1", "B2"] {
        first
            .set(address.parse().unwrap(), Cell::value(Value::Number(1.0)))
            .unwrap();
        second
            .set(address.parse().unwrap(), Cell::value(Value::Number(1.0)))
            .unwrap();
    }
    assert!(!first.shares_root_with(&second));
    assert!(first.used_range().is_some());
    assert_eq!(
        first, second,
        "cache population must not enter document equality"
    );
}
