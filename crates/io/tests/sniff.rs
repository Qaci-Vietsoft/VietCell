#![cfg(test)]
use vietcell_io::{
    Error,
    sniff::{self, Format},
};

#[test]
fn content_beats_the_extension_and_absence_is_not_a_mismatch() {
    let csv = "Họ tên;Điểm\r\nNguyễn Thị Ánh;8,75\r\n".as_bytes();
    let renamed = sniff::detect(csv, Some("xlsx")).unwrap();
    assert_eq!(renamed.format, Format::Delimited);
    assert!(renamed.extension_mismatch);
    assert!(!sniff::detect(csv, None).unwrap().extension_mismatch);
    assert!(!sniff::detect(csv, Some("CSV")).unwrap().extension_mismatch);
    let mut long = vec![b'a'; sniff::PREFIX_BYTES + 50];
    long.push(0);
    assert_eq!(
        sniff::detect(&long, None).unwrap().prefix_bytes,
        sniff::PREFIX_BYTES
    );
}
#[test]
fn xls_cell_text_is_not_mistaken_for_an_encrypted_package_directory() {
    let bytes =
        craft_xls::testing::workbook(&[("Bảng điểm", vec![vec!["Á EncryptedPackage".into()]])])
            .unwrap();
    assert_eq!(
        sniff::detect(&bytes, Some("xlsx")).unwrap().format,
        Format::Xls
    );
}
#[test]
fn compound_directory_identifies_encryption_without_scanning_cell_data() {
    let bytes = craft_xls::testing::compound("EncryptedPackage", b"encrypted workbook").unwrap();
    assert_eq!(
        sniff::detect(&bytes, Some("xlsx")).err(),
        Some(Error::Encrypted)
    );
}
#[test]
fn unknown_content_reports_how_much_was_inspected() {
    let result = sniff::detect(b"\x89PNG\r\n\x1a\n\0", Some("xlsx")).unwrap_err();
    assert_eq!(result, Error::Unrecognized { inspected: 9 });
    let utf16 = [0xff, 0xfe, b'A', 0, b';', 0, b'B', 0];
    assert_eq!(
        sniff::detect(&utf16, None).unwrap().format,
        Format::Delimited
    );
}
