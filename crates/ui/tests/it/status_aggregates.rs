//! The status bar's selection aggregates (Trung bình, Đếm, Tổng by default; Đếm số, Nhỏ nhất and
//! Lớn nhất on request), written from the approved `add-status-bar-aggregates` delta of
//! `ui/application-shell` before the feature existed.
//!
//! Every test runs in a child process whose platform configuration and data directories point at
//! a fresh temporary directory. The aggregate choice is persisted by requirement, so a test that
//! turns "Tổng" off would otherwise hide it for every later test in the run, and for the person
//! running the suite in their own copy of the application. Changing the environment in-process is
//! `unsafe` in this edition, which the workspace forbids, hence the child (as `headless.rs` does).
//!
//! The status bar is read from the accessibility tree. A plain label exposes its text as the
//! node's value rather than its name, so both are read.

use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::{
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use vietcell_core::{
    addr::{CellAddr, MAX_ROW},
    value::Value,
};
use vietcell_engine::{
    Session,
    cmd::{self, ParamValue, ParamValues},
};
use vietcell_i18n::Catalogue;
use vietcell_model::Workbook;
use vietcell_ui::Shell;

/// Set in the child, so it does the work instead of spawning another child.
const CHILD: &str = "VIETCELL_STATUS_AGGREGATES_CHILD";

/// The aggregate names the delta lists, as the status bar prefixes them.
const NAMES: [&str; 6] = [
    "Trung bình",
    "Đếm",
    "Đếm số",
    "Nhỏ nhất",
    "Lớn nhất",
    "Tổng",
];

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Names the step a child runs when one scenario spans more than one process.
const PHASE: &str = "VIETCELL_STATUS_AGGREGATES_PHASE";

/// Run `body` in a child process with its own empty configuration and data directories.
///
/// In the parent this spawns the test binary on exactly `name` and asserts the child ran and
/// passed; in the child it runs `body`.
fn isolated(name: &str, body: impl FnOnce()) {
    if std::env::var_os(CHILD).is_some() {
        body();
        return;
    }
    let home = Home::new();
    run_child(name, &home, None);
}

/// A temporary directory standing in for the user's profile, removed when dropped (also when
/// a child's failure unwinds the parent).
struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        Self(fresh_directory())
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Spawn the test binary on exactly `name`, with `home` as its whole user profile and `phase`
/// (if any) telling it which step to run. Asserts the child ran the test and it passed.
fn run_child(name: &str, home: &Home, phase: Option<&str>) {
    let home = &home.0;
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => unreachable!("a test binary knows its own path: {e}"),
    };
    let test = format!("status_aggregates::{name}");
    let mut command = Command::new(exe);
    command
        .args([test.as_str(), "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .env("APPDATA", home.join("AppData").join("Roaming"))
        .env("LOCALAPPDATA", home.join("AppData").join("Local"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("HOME", home)
        .env("USERPROFILE", home);
    if let Some(phase) = phase {
        command.env(PHASE, phase);
    }
    let output = match command.output() {
        Ok(output) => output,
        Err(e) => unreachable!("the test binary must be runnable: {e}"),
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let step = phase.map(|p| format!(" (phase {p})")).unwrap_or_default();
    assert!(
        output.status.success(),
        "{name}{step} failed in its isolated child process:\n{stdout}{stderr}",
    );
    assert!(
        stdout.contains("1 passed"),
        "the child must have actually run {name}{step}, not filtered it away:\n{stdout}",
    );
}

fn fresh_directory() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "vietcell-ui-status-aggregates-{}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    for sub in [
        path.join("AppData").join("Roaming"),
        path.join("AppData").join("Local"),
        path.join("config"),
        path.join("data"),
    ] {
        if let Err(e) = std::fs::create_dir_all(&sub) {
            unreachable!("{}: {e}", sub.display());
        }
    }
    path
}

fn cell(text: &str) -> CellAddr {
    match text.parse() {
        Ok(cell) => cell,
        Err(e) => unreachable!("`{text}` must parse: {e}"),
    }
}

fn done(session: &mut Session, command: &str, params: ParamValues) {
    let outcome = session.execute(command, params);
    assert!(
        outcome.outcome.is_complete(),
        "{command} must succeed for the test to mean anything: {:?}",
        outcome.outcome,
    );
}

/// A session with one new workbook in `locale`, holding `cells` typed as a person would type them.
fn session(locale: &str, cells: &[(&str, &str)]) -> Session {
    let registry = match cmd::workbook::registry() {
        Ok(registry) => registry,
        Err(e) => unreachable!("the workbook registry must build: {e}"),
    };
    let mut session = match Session::new(registry) {
        Ok(session) => session,
        Err(e) => unreachable!("a session over that registry must open: {e}"),
    };
    done(&mut session, "file.new", ParamValues::new());
    // Explicit, because the default follows LC_ALL/LANG and a CI runner may say en_US.
    done(
        &mut session,
        "data.setLocale",
        ParamValues::new().with("locale", ParamValue::Text(locale.to_owned())),
    );
    for (address, text) in cells {
        done(
            &mut session,
            "cell.set",
            ParamValues::new()
                .with("cell", ParamValue::Cell(cell(address)))
                .with("text", ParamValue::Text((*text).to_owned())),
        );
    }
    session
}

fn catalogue() -> Catalogue {
    match Catalogue::vietnamese() {
        Ok(catalogue) => catalogue,
        Err(e) => unreachable!("the Vietnamese catalogue must load: {e}"),
    }
}

/// The interface over `shell`, laid out once with VietCell's fonts and tokens.
fn harness_over(shell: Shell) -> Harness<'static, Shell> {
    let mut installed = false;
    let mut harness = Harness::new_ui_state(
        move |ui, shell: &mut Shell| {
            if !installed {
                vietcell_ui::fonts::install(ui.ctx());
                vietcell_ui::theme::install(ui.ctx());
                installed = true;
            }
            shell.show(ui);
        },
        shell,
    );
    harness.set_size(egui::vec2(1400.0, 800.0));
    harness.run();
    harness
}

/// The interface as the application opens it, over a vi-VN workbook holding `cells`.
fn open(cells: &[(&str, &str)]) -> Harness<'static, Shell> {
    harness_over(Shell::from_session(session("vi-VN", cells), catalogue()))
}

/// The application as `apps/vietcell` builds it: the shell constructor the real app uses.
fn open_as_the_application(cells: &[(&str, &str)]) -> Harness<'static, Shell> {
    harness_over(Shell::from_session_with_assistant(
        session("vi-VN", cells),
        catalogue(),
    ))
}

fn value_at(h: &Harness<'static, Shell>, address: &str) -> Value {
    let document = match h.state().session().active_document() {
        Some(document) => document,
        None => unreachable!("the shell opens a document"),
    };
    let book: &Workbook = match document.content().as_any().downcast_ref() {
        Some(book) => book,
        None => unreachable!("the active document holds a workbook"),
    };
    book.sheets()[0]
        .cells
        .get(cell(address))
        .cached_value()
        .clone()
}

/// Select `from` down to `rows - 1` rows below it, the way a person does: click, then
/// Shift+Down. Asserts the selection really is that range, so a failure later is about the
/// status bar and not about the gesture.
fn select_down(h: &mut Harness<'static, Shell>, from: &str, rows: u32) {
    h.get_by_role_and_label(egui::Role::Cell, &format!("Ô {from}"))
        .click();
    h.run();
    for _ in 1..rows {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
        h.run();
    }
    let start = cell(from);
    let areas = selection(h);
    assert!(
        areas.len() == 1
            && areas[0].left_column() == start.column()
            && areas[0].right_column() == start.column()
            && areas[0].top_row() == start.row()
            && areas[0].bottom_row() == start.row() + rows - 1,
        "the gesture must select {from} and the {} rows below it: {areas:?}",
        rows - 1,
    );
}

fn selection(h: &Harness<'static, Shell>) -> Vec<vietcell_core::addr::RangeAddr> {
    match h.state().session().active_document() {
        Some(document) => document.selection().areas.clone(),
        None => unreachable!("the shell opens a document"),
    }
}

/// Every piece of text the accessibility tree exposes, name or value.
fn exposed_text(h: &Harness<'static, Shell>) -> Vec<String> {
    let mut found = Vec::new();
    for node in h.query_all_by(|_| true) {
        let node = node.accesskit_node();
        if let Some(value) = node.value() {
            found.push(value);
        }
        if let Some(label) = node.label() {
            found.push(label);
        }
    }
    found
}

/// The aggregate texts on screen: anything reading "<aggregate name>: ...".
fn aggregates(h: &Harness<'static, Shell>) -> Vec<String> {
    let mut found: Vec<String> = exposed_text(h)
        .into_iter()
        .filter(|text| {
            NAMES
                .iter()
                .any(|name| text.starts_with(&format!("{name}: ")))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

fn has_aggregate_named(shown: &[String], name: &str) -> bool {
    shown
        .iter()
        .any(|text| text.starts_with(&format!("{name}: ")))
}

/// Open the status bar's context menu by right-clicking the aggregate text `on`, and toggle the
/// menu entry `entry`, then close the menu.
fn toggle_from_status_menu(h: &mut Harness<'static, Shell>, on: &str, entry: &str) {
    let target = on.to_owned();
    let found = h.query_by(move |node| {
        node.value().as_deref() == Some(target.as_str())
            || node.label().as_deref() == Some(target.as_str())
    });
    let Some(node) = found else {
        panic!(
            "aggregate label absent: the status bar does not show {on:?} to right-click; it shows \
             {:?}",
            aggregates(h),
        );
    };
    node.click_secondary();
    h.run();
    let wanted = entry.to_owned();
    let item = h.query_by(move |node| {
        node.label().as_deref() == Some(wanted.as_str())
            || node.value().as_deref() == Some(wanted.as_str())
    });
    let Some(item) = item else {
        panic!(
            "the status bar's right-click menu has no entry named {entry:?}; the interface \
             exposes {:?}",
            exposed_text(h),
        );
    };
    item.click();
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
}

// --- Requirement: Tập tổng hợp trên thanh trạng thái có mặc định và bật thêm được -----------

/// Scenario: Bật thêm Lớn nhất và giữ sau khi mở lại.
///
/// "Closed and reopened" is two child processes in turn over one temporary user profile: the
/// first turns the aggregate on and exits through `on_exit`, the second opens fresh and must still
/// show it. A choice held only in memory, even process-wide, does not survive that.
#[test]
fn enabling_maximum_from_the_status_menu_survives_reopening_the_application() {
    const NAME: &str = "enabling_maximum_from_the_status_menu_survives_reopening_the_application";
    let cells = [("A1", "3"), ("A2", "8")];
    if std::env::var_os(CHILD).is_some() {
        match std::env::var(PHASE).as_deref() {
            // First launch: turn on "Lớn nhất" from the status bar's right-click menu, then
            // close the application the way eframe closes it. The process then exits.
            Ok("enable") => {
                let mut first = open_as_the_application(&cells);
                select_down(&mut first, "A1", 2);
                toggle_from_status_menu(&mut first, "Đếm: 2", "Lớn nhất");
                let mut shell = first.into_state();
                eframe::App::on_exit(&mut shell);
            }
            // Second launch: a different process sharing only the user profile directory, so
            // nothing can be carried over in memory.
            Ok("reopen") => {
                let mut second = open_as_the_application(&cells);
                assert_eq!(value_at(&second, "A1"), Value::Number(3.0));
                assert_eq!(value_at(&second, "A2"), Value::Number(8.0));
                select_down(&mut second, "A1", 2);
                let shown = aggregates(&second);
                assert!(
                    shown.iter().any(|text| text == "Lớn nhất: 8"),
                    "after reopening the application, the status bar must still show the \
                     maximum the person turned on, \"Lớn nhất: 8\": {shown:?}",
                );
            }
            other => unreachable!("{PHASE} must be enable or reopen, not {other:?}"),
        }
        return;
    }
    let home = Home::new();
    run_child(NAME, &home, Some("enable"));
    run_child(NAME, &home, Some("reopen"));
}

/// Scenario: Tắt Tổng.
#[test]
fn turning_sum_off_hides_it_and_keeps_average_and_count() {
    isolated(
        "turning_sum_off_hides_it_and_keeps_average_and_count",
        || {
            let mut h = open(&[
                ("A1", "1"),
                ("A2", "2"),
                ("C1", "10"),
                ("C2", "20"),
                ("C3", "30"),
            ]);
            select_down(&mut h, "A1", 2);
            toggle_from_status_menu(&mut h, "Đếm: 2", "Tổng");

            select_down(&mut h, "C1", 3);
            let shown = aggregates(&h);
            assert!(
                !has_aggregate_named(&shown, "Tổng"),
                "with Tổng turned off, no \"Tổng: ...\" may be shown: {shown:?}",
            );
            assert!(
                shown.iter().any(|text| text == "Trung bình: 20"),
                "Trung bình stays on and reads 20 for 10, 20, 30: {shown:?}",
            );
            assert!(
                shown.iter().any(|text| text == "Đếm: 3"),
                "Đếm stays on and reads 3: {shown:?}",
            );
        },
    );
}

// --- Requirement: Tổng hợp tính theo loại ô và theo locale ---------------------------------

/// Scenario: Vùng có cả số và chữ theo vi-VN.
#[test]
fn a_mixed_range_under_vi_vn_shows_average_count_and_sum_in_vietnamese_notation() {
    isolated(
        "a_mixed_range_under_vi_vn_shows_average_count_and_sum_in_vietnamese_notation",
        || {
            let mut h = open(&[("A1", "1000"), ("A2", "234,5"), ("A3", "ghi chú")]);
            assert_eq!(value_at(&h, "A1"), Value::Number(1000.0));
            assert_eq!(
                value_at(&h, "A2"),
                Value::Number(234.5),
                "under vi-VN \"234,5\" is a number, or the scenario's premise does not hold",
            );
            select_down(&mut h, "A1", 3);
            let shown = aggregates(&h);
            for expected in ["Trung bình: 617,25", "Đếm: 3", "Tổng: 1.234,5"] {
                assert!(
                    shown.iter().any(|text| text == expected),
                    "aggregate label absent: the status bar must show {expected:?} for A1:A3; \
                     it shows {shown:?}",
                );
            }
        },
    );
}

/// The requirement's "Số SHALL được định dạng theo locale đang dùng", beyond the vi-VN example:
/// the same data under en-US uses that locale's separators, so the notation is not hard-coded.
#[test]
fn aggregate_numbers_follow_the_locale_in_use_not_a_fixed_notation() {
    isolated(
        "aggregate_numbers_follow_the_locale_in_use_not_a_fixed_notation",
        || {
            // The values are entered first and the display locale changed after, because
            // `data.setLocale` changes how values are shown and never what they are.
            let mut session = session(
                "vi-VN",
                &[("A1", "1000"), ("A2", "234,5"), ("A3", "ghi chú")],
            );
            done(
                &mut session,
                "data.setLocale",
                ParamValues::new().with("locale", ParamValue::Text("en-US".to_owned())),
            );
            let mut h = harness_over(Shell::from_session(session, catalogue()));
            assert_eq!(value_at(&h, "A2"), Value::Number(234.5));
            select_down(&mut h, "A1", 3);
            let shown = aggregates(&h);
            for expected in ["Trung bình: 617.25", "Đếm: 3", "Tổng: 1,234.5"] {
                assert!(
                    shown.iter().any(|text| text == expected),
                    "aggregate label absent: under en-US the status bar must show {expected:?}; \
                     it shows {shown:?}",
                );
            }
        },
    );
}

/// Scenario: Chỉ có chữ thì chỉ hiện Đếm.
#[test]
fn a_text_only_range_shows_only_the_count() {
    isolated("a_text_only_range_shows_only_the_count", || {
        let mut h = open(&[("B1", "Hà Nội"), ("B2", "Huế")]);
        select_down(&mut h, "B1", 2);
        let shown = aggregates(&h);
        assert!(
            shown.iter().any(|text| text == "Đếm: 2"),
            "aggregate label absent: two non-empty text cells must show \"Đếm: 2\": {shown:?}",
        );
        for hidden in ["Tổng", "Trung bình"] {
            assert!(
                !has_aggregate_named(&shown, hidden),
                "with no numeric cell, {hidden} must be hidden rather than shown as 0: {shown:?}",
            );
        }
    });
}

/// Scenario: Một ô thì không hiện tổng hợp.
///
/// Opens with a two-cell selection that must show aggregates, so the absence that follows is the
/// rule at work and not a status bar that never shows anything.
#[test]
fn a_single_cell_selection_shows_no_aggregates() {
    isolated("a_single_cell_selection_shows_no_aggregates", || {
        let mut h = open(&[("A1", "5"), ("A2", "7")]);
        select_down(&mut h, "A1", 2);
        let control = aggregates(&h);
        assert!(
            !control.is_empty(),
            "aggregate label absent: a two-number selection must show aggregates, or the \
             single-cell check below proves nothing: {control:?}",
        );

        h.get_by_role_and_label(egui::Role::Cell, "Ô A1").click();
        h.run();
        let areas = selection(&h);
        assert!(
            areas.len() == 1 && areas[0].top_row() == 1 && areas[0].bottom_row() == 1,
            "the click must leave A1 alone selected: {areas:?}",
        );
        let shown = aggregates(&h);
        assert!(
            shown.is_empty(),
            "a selection of only A1 must show no aggregate: {shown:?}",
        );
    });
}

/// Scenario: Chọn cả cột.
///
/// The bound is the spec's 50 ms. It is applied to the extra cost of the frames that follow the
/// header click over an ordinary frame of the same interface, so laying out the rest of the window
/// is not counted against it. Before the feature existed that extra cost measured about 5-11 ms
/// (optimised test profile, Windows 11), leaving the aggregate most of the 50 ms. Other tests run
/// in parallel and can only add time, so the best of three trials is taken: one fast trial shows
/// the computation fits, while an implementation that scans the column's million rows is slow in
/// every trial.
#[test]
fn selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds() {
    isolated(
        "selecting_a_whole_column_sums_only_its_data_within_fifty_milliseconds",
        || {
            let mut h = open(&[
                ("A1", "1,5"),
                ("A2", "2"),
                ("A3", "3"),
                ("A4", "4"),
                ("A5", "5"),
            ]);

            let mut best: Option<(Duration, Duration, Duration)> = None;
            for _ in 0..3 {
                // An ordinary frame: one empty cell selected, nothing to aggregate.
                h.get_by_role_and_label(egui::Role::Cell, "Ô C1").click();
                h.run();
                let ordinary = slowest_of_next_frames(&mut h, 3);

                h.get_by_role_and_label(egui::Role::ColumnHeader, "Cột A")
                    .click();
                let column = slowest_of_next_frames(&mut h, 3);
                h.run();
                let extra = column.saturating_sub(ordinary);
                if best.is_none_or(|(fastest, _, _)| extra < fastest) {
                    best = Some((extra, column, ordinary));
                }
            }
            let Some((extra, column, ordinary)) = best else {
                unreachable!("three trials ran");
            };

            let areas = selection(&h);
            assert!(
                areas.len() == 1
                    && areas[0].left_column() == 1
                    && areas[0].right_column() == 1
                    && areas[0].top_row() == 1
                    && areas[0].bottom_row() == MAX_ROW,
                "clicking the header of column A must select the whole column: {areas:?}",
            );
            let shown = aggregates(&h);
            assert!(
                shown.iter().any(|text| text == "Tổng: 15,5"),
                "aggregate label absent: the whole of column A must sum to its five numbers, \
                 \"Tổng: 15,5\": {shown:?}",
            );
            assert!(
                extra < Duration::from_millis(50),
                "computing the whole-column aggregate took {extra:?} beyond an ordinary frame \
                 ({column:?} against {ordinary:?}) in the best of three trials; the spec allows \
                 under 50 ms",
            );
        },
    );
}

/// The longest of the next `frames` frames.
fn slowest_of_next_frames(h: &mut Harness<'static, Shell>, frames: usize) -> Duration {
    let mut slowest = Duration::ZERO;
    for _ in 0..frames {
        let start = Instant::now();
        h.step();
        slowest = slowest.max(start.elapsed());
    }
    slowest
}
