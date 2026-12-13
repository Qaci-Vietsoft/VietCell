#![cfg(test)]
//! Original corpus files are checked for provenance, integrity and their declared round trip.
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path};

fn corpus_files(folder: &Path, root: &Path, files: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            corpus_files(&path, root, files);
        } else if path.file_name().unwrap() != "manifest.json" {
            files.insert(
                path.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
}
// Style ids and unused interning slots are process-local storage, not file semantics.
fn canonical(book: &vietcell_io::FileWorkbook) -> vietcell_io::FileWorkbook {
    let mut result = book.clone();
    result.styles = Default::default();
    for sheet in &mut result.sheets {
        for cell in &mut sheet.cells {
            cell.style = result.styles.intern(book.styles.get(cell.style).clone());
        }
    }
    result
}
fn missing_provenance(files: &BTreeSet<String>, records: &[serde_json::Value]) -> Vec<String> {
    files
        .iter()
        .filter(|file| {
            !records.iter().any(|record| {
                record["path"].as_str() == Some(file.as_str())
                    && ["provenance", "license", "expectations"]
                        .iter()
                        .all(|field| {
                            record[*field]
                                .as_str()
                                .is_some_and(|text| !text.trim().is_empty())
                        })
            })
        })
        .cloned()
        .collect()
}
#[test]
fn unlisted_files_and_empty_provenance_fail_the_corpus_lint() {
    let files = BTreeSet::from(["unowned.xlsx".to_owned()]);
    assert_eq!(missing_provenance(&files, &[]), vec!["unowned.xlsx"]);
    let mut record = serde_json::json!({"path":"unowned.xlsx","provenance":" ","license":"MIT OR Apache-2.0","expectations":"cell values"});
    assert_eq!(
        missing_provenance(&files, &[record.clone()]),
        vec!["unowned.xlsx"]
    );
    record["provenance"] = "Original test fixture".into();
    assert!(missing_provenance(&files, &[record]).is_empty());
}
#[test]
fn corpus_provenance_integrity_and_declared_model_roundtrips_are_enforced() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    let records = manifest["fixtures"].as_array().unwrap();
    assert!(!records.is_empty());
    let mut found = BTreeSet::new();
    corpus_files(&root, &root, &mut found);
    assert!(
        missing_provenance(&found, records).is_empty(),
        "every file needs recorded provenance"
    );
    let mut listed = BTreeSet::new();
    for record in records {
        let name = record["path"].as_str().unwrap();
        assert!(
            !name.starts_with('/') && !name.contains("..") && !name.contains('\\'),
            "invalid corpus path"
        );
        assert!(listed.insert(name.to_owned()), "duplicate corpus entry");
        for field in ["provenance", "expectations", "license"] {
            assert!(
                !record[field].as_str().unwrap().trim().is_empty(),
                "{name} has no {field}"
            );
        }
        let bytes = std::fs::read(root.join(name)).unwrap();
        let checksum = Sha256::digest(&bytes)
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect::<String>();
        assert_eq!(
            record["sha256"].as_str().unwrap(),
            checksum,
            "{name} content changed without a manifest update"
        );
        let before = vietcell_io::spreadsheet::read(&bytes).unwrap();
        assert_eq!(before.format, record["format"].as_str().unwrap());
        assert_eq!(
            before.form.unwrap().label(),
            record["form"].as_str().unwrap()
        );
        let written = vietcell_io::spreadsheet::write(&before.workbook).unwrap();
        assert_eq!(
            written,
            vietcell_io::spreadsheet::write(&before.workbook).unwrap(),
            "{name} output is not deterministic"
        );
        let after = vietcell_io::spreadsheet::read(&written).unwrap();
        assert_eq!(
            canonical(&after.workbook),
            canonical(&before.workbook),
            "{name} changed modeled content"
        );
    }
    assert_eq!(
        found, listed,
        "every corpus file needs its own provenance manifest entry"
    );
}
