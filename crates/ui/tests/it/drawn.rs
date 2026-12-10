//! Drawn-output comparison for a small number of cases.
//!
//! These are deliberately few. A recording fails for any change to the drawing, including ones
//! nobody cares about, so each one has to be worth that cost; what a control exposes belongs in
//! `accessibility.rs`, which does not break when a margin changes.
//!
//! To re-record after an intended change:
//!
//! ```text
//! UPDATE_SNAPSHOTS=1 cargo test -p vietcell-ui --test it matches_its_recording
//! ```
//!
//! The previous image is kept as `<case>.old.png` so the change can be inspected before it is
//! committed.

use crate::support::{harness, type_and_commit};
use egui_kittest::{OsThreshold, SnapshotOptions};

// Keep software-driver device creation and destruction sequential across snapshot cases.
// The ordinary interaction tests do not create a GPU device and remain parallel.
static SNAPSHOT_DEVICE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Recordings live beside the tests rather than under the default directory, so the path says
/// what they are.
fn options() -> SnapshotOptions {
    // Hosted Linux software rendering differs from the compact Windows reference at six
    // pixels (run 48589188965: both cases, 0.6 colour threshold). Keep Windows exact;
    // the altered-drawing test still rejects content changes and retains their diff images.
    SnapshotOptions::new()
        .output_path("tests/recorded")
        .max_failed_pixels(OsThreshold::new(0).linux(6))
}

#[test]
fn the_shell_with_an_empty_workbook_matches_its_recording() {
    let _device = SNAPSHOT_DEVICE.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = harness();
    harness.snapshot_options("shell-empty", &options());
}

#[test]
fn a_committed_value_matches_its_recording() {
    let _device = SNAPSHOT_DEVICE.lock().unwrap_or_else(|e| e.into_inner());
    let mut harness = harness();
    type_and_commit(&mut harness, "1.234,5");
    harness.snapshot_options("cell-with-value", &options());
}

#[test]
fn an_altered_drawing_fails_names_the_case_and_leaves_both_images() {
    let _device = SNAPSHOT_DEVICE.lock().unwrap_or_else(|e| e.into_inner());
    // Done against a throwaway copy of a recording in a temporary directory, so the comparison
    // really runs against a baseline while the repository's own recordings are untouched and no
    // failure artefact is left behind in the tree.
    let case = "altered";
    let directory = std::env::temp_dir().join(format!("vietcell-drawn-{}", std::process::id()));
    if let Err(e) = std::fs::create_dir_all(&directory) {
        unreachable!("a temporary directory must be creatable: {e}");
    }
    let baseline = directory.join(format!("{case}.png"));
    if let Err(e) = std::fs::copy("tests/recorded/shell-empty.png", &baseline) {
        unreachable!("the committed recording must be readable: {e}");
    }

    // The same interface with a value in A1 draws differently from the empty one.
    let mut harness = harness();
    type_and_commit(&mut harness, "1.234,5");
    let result = harness.try_snapshot_options(
        case,
        &options().output_path(directory.to_string_lossy().to_string()),
    );

    let error = match result {
        Ok(()) => unreachable!("a different drawing must not match the recording"),
        Err(error) => error.to_string(),
    };
    assert!(
        error.contains(case),
        "the failure must name the case so a reader knows which drawing moved: {error:?}",
    );
    for suffix in ["new", "diff"] {
        let produced = directory.join(format!("{case}.{suffix}.png"));
        assert!(
            produced.is_file(),
            "the failure must leave {} behind, so the change can be looked at rather than \
             guessed at",
            produced.display(),
        );
    }
    assert!(
        baseline.is_file(),
        "and the recording it was compared against must still be there",
    );

    let _ = std::fs::remove_dir_all(&directory);
}
