#![cfg(test)]
use sha2::{Digest, Sha256};
#[path = "../fuzz/support.rs"]
mod support;

#[test]
fn original_hostile_corpus_has_provenance_and_meets_each_expected_outcome() {
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../fuzz/corpus/manifest.json")).unwrap();
    let records = manifest["fixtures"].as_array().unwrap();
    let cases = support::cases();
    for case in cases.iter().skip(2) {
        support::check(*case);
        let record = records
            .iter()
            .find(|r| r["path"].as_str() == Some(case.name))
            .unwrap();
        assert!(!record["provenance"].as_str().unwrap().trim().is_empty());
        assert!(!record["license"].as_str().unwrap().trim().is_empty());
        let expected = match case.expected {
            support::Expected::Opens => "opens",
            support::Expected::Error => "error",
            support::Expected::WarningOrError => "warning-or-error",
        };
        assert_eq!(record["expected"].as_str().unwrap(), expected);
        let checksum = Sha256::digest(case.bytes)
            .iter()
            .map(|v| format!("{v:02x}"))
            .collect::<String>();
        assert_eq!(record["sha256"].as_str().unwrap(), checksum);
    }
    assert_eq!(records.len() + 2, cases.len());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/corpus");
    let actual: std::collections::BTreeSet<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n != "manifest.json")
        .collect();
    let expected = cases.iter().skip(2).map(|c| c.name.to_owned()).collect();
    assert_eq!(
        actual, expected,
        "every hostile corpus file must be exercised"
    );
}

#[test]
fn shared_text_and_formula_fanout_are_refused_before_dense_import_allocations() {
    for bytes in [
        include_bytes!("../fuzz/corpus/shared-text-expansion.xlsx").as_slice(),
        include_bytes!("../fuzz/corpus/shared-formula-expansion.xlsx").as_slice(),
    ] {
        assert!(matches!(
            vietcell_io::package::inspect(bytes),
            Err(vietcell_io::Error::Limit("64 MiB expanded imported text"))
        ));
    }
}

#[test]
fn damaged_packages_report_zip_or_xml_byte_positions() {
    let raw = include_bytes!("../fuzz/corpus/truncated-package.xlsx");
    let message = vietcell_io::read_package(raw).err().unwrap().to_string();
    assert!(message.contains("ZIP at byte"), "{message}");
    let bytes = include_bytes!("../fuzz/corpus/truncated-xml.xlsx");
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../fuzz/corpus/manifest.json")).unwrap();
    let record = manifest["fixtures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["path"] == "truncated-xml.xlsx")
        .unwrap();
    let message = vietcell_io::read_package(bytes).err().unwrap().to_string();
    assert!(
        message.contains(record["error_part"].as_str().unwrap()),
        "{message}"
    );
    assert!(
        message.contains(&format!(
            "at byte {}:",
            record["error_byte"].as_u64().unwrap()
        )),
        "{message}"
    );
}
