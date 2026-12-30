#![cfg(test)]
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn actual_cli_drives_the_same_search_replace_fill_sort_and_deduplication_commands() {
    let directory = std::env::temp_dir().join(format!(
        "vietcell-cli-editing-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&directory).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vietcell-cli"))
        .args(["script", "--json"])
        .env("VIETCELL_RECOVERY_DIR", &directory)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let script = "cell.set cell=A1 text=\"Hà Nội\"\ncell.set cell=A2 text=\"HA NOI\"\nedit.findAll query=\"ha noi\" ignoreAccents=true\nedit.replace query=\"ha noi\" replacement=HN ignoreAccents=true\nedit.findAll query=HN\nhistory.undo\nedit.findAll query=\"ha noi\" ignoreAccents=true\ncell.set cell=C1 text=2\ncell.set cell=C2 text=4\nedit.fill range=C1:C5 direction=down\nedit.findAll query=10 range=C5\ncell.set cell=D1 text=z\ncell.set cell=E1 text=1\ncell.set cell=D2 text=a\ncell.set cell=E2 text=2\ndata.sort range=D1:E2 keys=D:asc\nedit.findAll query=a range=D1\ncell.set cell=G1 text=hoa\ncell.set cell=G2 text=HOA\ncell.set cell=G3 text=\"hoà\"\ndata.removeDuplicates range=G1:G3\nedit.findAll query=\"hoà\" range=G2 ignoreAccents=false\n";
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    // The CLI creates only its lease here; ordinary script edits do not write recovery copies.
    fs::remove_dir(&directory).unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let outcomes: Vec<serde_json::Value> = serde_json::Deserializer::from_slice(&output.stdout)
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(outcomes.iter().all(|r| r["success"] == true));
    // Find and replace match accents exactly unless asked not to (RT-EDIT-04), so the
    // accent-insensitive steps above say so explicitly.
    let found: Vec<_> = outcomes
        .iter()
        .zip(script.lines())
        .filter(|(_, line)| line.starts_with("edit.findAll "))
        .map(|(r, _)| r["text"].as_str().unwrap())
        .collect();
    assert_eq!(
        found,
        ["2 A1 A2", "2 A1 A2", "2 A1 A2", "1 C5", "1 D1", "1 G2"]
    );
}
