#![cfg(test)]
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "vietcell-cli-recovery-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_vietcell-cli"));
        command
            .current_dir(&self.0)
            .env("VIETCELL_RECOVERY_DIR", self.0.join("recovery"));
        command
    }
    fn script(&self, script: &str) -> Vec<serde_json::Value> {
        let mut child = self
            .command()
            .args(["script", "--json"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(script.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let responses: Vec<serde_json::Value> =
            serde_json::Deserializer::from_slice(&output.stdout)
                .into_iter()
                .collect::<Result<_, _>>()
                .unwrap();
        assert!(responses.iter().all(|r| r["success"] == true));
        responses
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let path = fs::canonicalize(&self.0).unwrap();
        assert_eq!(
            path.parent(),
            Some(fs::canonicalize(std::env::temp_dir()).unwrap().as_path())
        );
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("vietcell-cli-recovery-")
        );
        fs::remove_dir_all(path).unwrap();
    }
}
fn records(root: &Directory) -> serde_json::Value {
    let output = root
        .command()
        .args(["run", "file.recoveryList", "--json"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let response: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(response.get("success").unwrap(), true);
    serde_json::from_str(response.get("text").unwrap().as_str().unwrap()).unwrap()
}
#[test]
fn real_cli_records_lists_defers_restores_and_saves_without_replacing_the_original() {
    let root = Directory::new();
    root.script("cell.set cell=A1 text=original\nfile.save path=original.xlsx\ncell.set cell=A1 text=\"Nguyễn Thị Hồng\"\nfile.recoveryRecord\n");
    let original = fs::read(root.0.join("original.xlsx")).unwrap();
    let listing = records(&root);
    let id = listing
        .as_array()
        .unwrap()
        .first()
        .unwrap()
        .get("id")
        .unwrap()
        .as_str()
        .unwrap();
    let deferred = root
        .command()
        .args(["run", "file.recoveryDefer"])
        .arg(format!("id={id}"))
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(deferred.status.code(), Some(0));
    let response: serde_json::Value = serde_json::from_slice(&deferred.stdout).unwrap();
    assert!(
        response
            .get("text")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("bảy ngày")
    );
    assert_eq!(records(&root).as_array().unwrap().len(), 1);
    root.script(&format!(
        "file.recoveryRestore id={id}\nfile.save path=recovered.xlsx\n"
    ));
    assert_eq!(fs::read(root.0.join("original.xlsx")).unwrap(), original);
    assert!(root.0.join("recovered.xlsx").exists());
    assert_eq!(records(&root), serde_json::json!([]));
}
#[test]
fn real_cli_bad_identifiers_report_a_translated_failure_without_touching_files() {
    let root = Directory::new();
    fs::write(root.0.join("sentinel"), b"unchanged").unwrap();
    let output = root
        .command()
        .args(["run", "file.recoveryRestore", "id=../sentinel", "--json"])
        .output()
        .unwrap();
    assert_ne!(output.status.code(), Some(0));
    let response: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(response.get("success").unwrap(), false);
    assert!(
        response
            .get("text")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("khôi phục thất bại")
    );
    assert_eq!(fs::read(root.0.join("sentinel")).unwrap(), b"unchanged");
}
