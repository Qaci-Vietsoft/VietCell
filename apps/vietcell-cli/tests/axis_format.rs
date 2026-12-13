#![cfg(test)]
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_model::Workbook;

#[test]
fn actual_cli_formats_rows_and_columns_and_xlsx_reopen_preserves_the_layout() {
    let root = std::env::temp_dir().join(format!(
        "vietcell-cli-axis-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vietcell-cli"))
        .args(["script", "--json"])
        .current_dir(&root)
        .env("VIETCELL_RECOVERY_DIR", &root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"cell.set cell=A1 text=keep\nrow.format range=2:3 size=31,5\ncolumn.format range=B:D size=120,5\nrow.format range=3:3 visibility=hidden\ncolumn.format range=E:E size=1785\ncolumn.format range=F:F size=1\nrow.format range=4:4 size=546\nfile.save path=layout.xlsx\n").unwrap();
    let output = child.wait_with_output().unwrap();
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
    assert_eq!(outcomes.len(), 8);
    assert!(outcomes.iter().all(|r| r["success"] == true));
    assert!(
        outcomes[2]["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w.as_str().unwrap().contains("làm tròn"))
    );
    let mut reader = Session::new(cmd::workbook::registry().unwrap()).unwrap();
    let result = reader.execute(
        "file.open",
        ParamValues::new().with(
            "path",
            ParamValue::Text(root.join("layout.xlsx").display().to_string()),
        ),
    );
    assert!(result.outcome.is_complete(), "{result:?}");
    let book = reader
        .active_document()
        .unwrap()
        .content()
        .as_any()
        .downcast_ref::<Workbook>()
        .unwrap();
    let sheet = &book.sheets()[0];
    assert_eq!(sheet.lines.rows.get(2).size, Some(31.5));
    assert!(sheet.lines.rows.is_hidden(3));
    assert_eq!(sheet.lines.rows.get(4).size, Some(546.0));
    assert_eq!(sheet.lines.cols.get(5).size, Some(1785.0));
    assert_eq!(sheet.lines.cols.get(6).size, Some(1.0));
    assert_eq!(sheet.lines.cols.get(3).size, Some(121.0));
    assert_eq!(
        sheet.cells.get("A1".parse().unwrap()).cached_value(),
        &vietcell_core::value::Value::text("keep")
    );
    fs::remove_file(root.join("layout.xlsx")).unwrap();
    fs::remove_dir(root).unwrap();
}
