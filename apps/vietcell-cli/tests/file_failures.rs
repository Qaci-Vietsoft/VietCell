#![cfg(test)]
use std::{
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-cli-tệp thử-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        for name in [
            "broken.xlsx",
            "unsupported.pdf",
            "encrypted.xlsx",
            "strict.xlsx",
        ] {
            let _ = std::fs::remove_file(self.0.join(name));
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[test]
fn actual_cli_reports_the_detected_strict_form() {
    let dir = Directory::new();
    let path = dir.0.join("strict.xlsx");
    std::fs::write(
        &path,
        include_bytes!("../../../crates/io/tests/corpus/namespaces/strict.xlsx"),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_vietcell-cli"))
        .args(["run", "file.open"])
        .arg(format!("path={}", path.display()))
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["success"], true);
    assert!(json["warnings"].as_array().unwrap().iter().any(|w| {
        w.as_str()
            .is_some_and(|text| text.contains("Kiểu sổ XLSX: Strict"))
    }));
}
#[test]
fn actual_cli_distinguishes_corruption_unsupported_formats_and_encryption() {
    let dir = Directory::new();
    let encrypted = craft_cfb::write_streams(
        craft_cfb::Version::V3,
        &[("EncryptedPackage", b"opaque ciphertext")],
    )
    .unwrap();
    for (name, data, expected_code) in [
        ("broken.xlsx", b"PK\x03\x04broken".as_slice(), 3),
        ("unsupported.pdf", b"%PDF-1.7".as_slice(), 4),
        ("encrypted.xlsx", encrypted.as_slice(), 5),
    ] {
        let path = dir.0.join(name);
        std::fs::write(&path, data).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_vietcell-cli"))
            .args(["run", "file.open"])
            .arg(format!("path={}", path.display()))
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(expected_code),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(json["status"], "failed");
        assert_eq!(json["success"], false);
        let text = json["text"].as_str().unwrap();
        assert!(text.starts_with("Không thực hiện được:"), "{text}");
        if expected_code == 3 {
            assert!(text.contains("bị hỏng"));
        }
        if expected_code == 5 {
            assert!(text.contains("mật khẩu"));
        }
    }
}
