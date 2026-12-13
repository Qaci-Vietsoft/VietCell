#![cfg(test)]
use std::io::{Cursor, Write};
use vietcell_io::{Error, package};
fn archive(content: &[u8], method: zip::CompressionMethod) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(
        "xl/worksheets/sheet1.xml",
        zip::write::SimpleFileOptions::default().compression_method(method),
    )
    .unwrap();
    zip.write_all(content).unwrap();
    zip.finish().unwrap().into_inner()
}
#[test]
fn compression_bomb_is_refused_by_headers_before_xml_is_allocated_or_read() {
    let bytes = archive(&vec![0; 1024 * 1024], zip::CompressionMethod::Deflated);
    assert!(bytes.len() < 5000);
    assert!(matches!(
        package::inspect(&bytes),
        Err(Error::Limit("compression ratio 500"))
    ));
}
#[test]
fn excessive_entry_count_is_refused_before_any_part_is_read() {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..=package::MAX_ENTRIES {
        zip.start_file(
            format!("part-{i}"),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    assert!(matches!(
        package::inspect(&bytes),
        Err(Error::Limit("10000 archive entries"))
    ));
}
#[test]
fn recursive_entities_and_external_resources_have_a_zero_expansion_budget() {
    for xml in [
        r#"<!DOCTYPE worksheet [<!ENTITY a "&b;"><!ENTITY b "&a;">]><worksheet>&a;</worksheet>"#,
        r#"<!DOCTYPE worksheet SYSTEM "file:///unavailable"><worksheet/>"#,
    ] {
        let bytes = archive(xml.as_bytes(), zip::CompressionMethod::Stored);
        assert!(matches!(
            package::inspect(&bytes),
            Err(Error::Limit("XML entity expansion 0"))
        ));
    }
}

#[test]
fn text_and_attribute_budgets_use_decoded_characters_and_bound_attribute_count() {
    let allowed = format!(
        "<sst><si><t>{}</t></si></sst>",
        "&amp;".repeat(package::MAX_CELL_CHARACTERS)
    );
    assert!(package::inspect(&archive(allowed.as_bytes(), zip::CompressionMethod::Stored)).is_ok());
    let excessive = format!(
        "<sst><si><t>{}</t></si></sst>",
        "&amp;".repeat(package::MAX_CELL_CHARACTERS + 1)
    );
    assert!(matches!(
        package::inspect(&archive(
            excessive.as_bytes(),
            zip::CompressionMethod::Stored
        )),
        Err(Error::Limit("32767 cell text characters"))
    ));
    let attrs = (0..=package::MAX_XML_ATTRIBUTES)
        .map(|i| format!(" a{i}=\"1\""))
        .collect::<String>();
    let xml = format!("<worksheet{attrs}/>");
    assert!(matches!(
        package::inspect(&archive(xml.as_bytes(), zip::CompressionMethod::Stored)),
        Err(Error::Limit("128 XML attributes per element"))
    ));
    let xml = "<sst><si><t><nested>text</nested></t></si></sst>";
    assert!(matches!(
        package::inspect(&archive(xml.as_bytes(), zip::CompressionMethod::Stored)),
        Err(Error::Corrupt(_))
    ));
}

#[test]
fn package_limit_documentation_matches_enforced_constants() {
    let docs = include_str!("../../../docs/file-formats.md");
    for (name, value) in [
        ("MAX_FILE_BYTES", vietcell_io::MAX_FILE_BYTES as u64),
        ("MAX_CELLS", vietcell_io::MAX_CELLS as u64),
        ("MAX_ENTRIES", package::MAX_ENTRIES as u64),
        ("MAX_UNCOMPRESSED", package::MAX_UNCOMPRESSED),
        ("MAX_PART_BYTES", package::MAX_PART_BYTES),
        ("MAX_COMPRESSION_RATIO", package::MAX_COMPRESSION_RATIO),
        ("MAX_XML_DEPTH", package::MAX_XML_DEPTH as u64),
        ("MAX_XML_ATTRIBUTES", package::MAX_XML_ATTRIBUTES as u64),
        (
            "MAX_ATTRIBUTE_CHARACTERS",
            package::MAX_ATTRIBUTE_CHARACTERS as u64,
        ),
        ("MAX_CELL_CHARACTERS", package::MAX_CELL_CHARACTERS as u64),
        (
            "MAX_FORMULA_CHARACTERS",
            package::MAX_FORMULA_CHARACTERS as u64,
        ),
        ("MAX_IMPORTED_TEXT_BYTES", package::MAX_IMPORTED_TEXT_BYTES),
    ] {
        assert!(
            docs.contains(&format!("| {name} | {value} |")),
            "{name} documentation is stale"
        );
    }
}

#[test]
fn qualified_attributes_cannot_shadow_shared_string_accounting() {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("unusual/strings.xml", options).unwrap();
    write!(zip, "<sst><si><t>{}</t></si></sst>", "a".repeat(32767)).unwrap();
    zip.start_file("unusual/data.xml", options).unwrap();
    write!(zip, "<worksheet xmlns:x=\"urn:foreign\"><sheetData><row>").unwrap();
    for _ in 0..2049 {
        zip.write_all(b"<c t=\"s\" x:t=\"n\"><v>0</v></c>").unwrap();
    }
    zip.write_all(b"</row></sheetData></worksheet>").unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    assert!(matches!(
        package::inspect(&bytes),
        Err(Error::Limit("64 MiB expanded imported text"))
    ));
}

#[test]
fn implicit_addresses_are_bounded_even_in_nonstandard_package_paths() {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(
        "unusual/data.xml",
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
    )
    .unwrap();
    zip.write_all(b"<worksheet xmlns:x=\"urn:foreign\"><sheetData><row>")
        .unwrap();
    for _ in 0..16384 {
        zip.write_all(b"<c><v>1</v></c>").unwrap();
    }
    zip.write_all(
        b"</row><row r=\"1048576\" x:r=\"2\"><c><v>2</v></c></row></sheetData></worksheet>",
    )
    .unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    assert!(matches!(
        package::inspect(&bytes),
        Err(Error::Limit("2000000 cells in dense import rectangle"))
    ));
}
