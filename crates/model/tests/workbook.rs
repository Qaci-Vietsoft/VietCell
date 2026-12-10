use vietcell_model::{
    Workbook,
    sheet::{name::NameError, visibility::Visibility},
    workbook::WorkbookError,
};

#[test]
fn names_count_unicode_characters_and_reject_conflicts_without_changing_order() {
    let mut book = Workbook::default();
    let first = book.sheets()[0].id();
    let name = "ế".repeat(31);
    book.rename_sheet(first, &name).unwrap();
    assert_eq!(book.sheet(first).unwrap().name(), name);
    let second = book.add_sheet("Kế hoạch").unwrap();
    assert_eq!(
        book.add_sheet("KẾ HOẠCH"),
        Err(WorkbookError::Name(NameError::Duplicate {
            name: "Kế hoạch".to_owned()
        }))
    );
    assert_eq!(
        book.rename_sheet(first, "Tên/sai"),
        Err(WorkbookError::Name(NameError::Reserved { character: '/' }))
    );
    assert_eq!(book.sheet(first).unwrap().name(), name);
    book.move_sheet(second, 0).unwrap();
    assert_eq!(book.sheets()[0].id(), second);
}

#[test]
fn visibility_and_deletion_always_leave_a_visible_sheet() {
    let mut book = Workbook::default();
    let first = book.sheets()[0].id();
    assert_eq!(
        book.delete_sheet(first),
        Err(WorkbookError::LastVisibleSheet)
    );
    assert_eq!(
        book.set_visibility(first, Visibility::Hidden),
        Err(WorkbookError::LastVisibleSheet)
    );
    let hidden = book.add_sheet("Ẩn").unwrap();
    let very_hidden = book.add_sheet("Ẩn sâu").unwrap();
    book.set_visibility(hidden, Visibility::Hidden).unwrap();
    book.set_visibility(very_hidden, Visibility::VeryHidden)
        .unwrap();
    assert_eq!(
        book.unhide_list().map(|s| s.id()).collect::<Vec<_>>(),
        [hidden]
    );
    book.set_visibility(very_hidden, Visibility::Visible)
        .unwrap();
    book.delete_sheet(first).unwrap();
    assert_eq!(book.sheets().len(), 2);
}
