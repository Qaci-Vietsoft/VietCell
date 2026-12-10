//! That the interface runs, accepts typing and reports a result with no display present.
//!
//! Proving "no display" needs the variables actually gone from the environment, and removing one
//! in-process is `unsafe` in this edition, which the workspace forbids. So the test re-runs
//! itself in a child process with every display handle removed. The child does the work; the
//! parent only checks the child succeeded.

use crate::support::{harness, type_and_commit, value_at};
use std::process::Command;
use vietcell_core::value::Value;

/// Set in the child, so it does the work instead of spawning another child.
const CHILD: &str = "VIETCELL_HEADLESS_CHILD";
const TEST: &str = "headless::typing_into_a_cell_reads_back_with_no_display_present";

#[test]
fn typing_into_a_cell_reads_back_with_no_display_present() {
    if std::env::var_os(CHILD).is_some() {
        assert!(
            std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none(),
            "the child must run with no display handle, or it proves nothing",
        );
        let mut harness = harness();
        // Vietnamese conventions: a dot groups thousands and a comma is the decimal mark.
        type_and_commit(&mut harness, "1.234,5");
        assert_eq!(
            value_at(harness.state(), "A1"),
            Value::Number(1234.5),
            "the number a person typed must reach the cell through the command layer",
        );
        return;
    }

    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => unreachable!("a test binary knows its own path: {e}"),
    };
    let output = Command::new(exe)
        .args([TEST, "--exact", "--nocapture"])
        .env(CHILD, "1")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output();
    let output = match output {
        Ok(output) => output,
        Err(e) => unreachable!("the test binary must be runnable: {e}"),
    };
    assert!(
        output.status.success(),
        "the interface did not run with the display unset:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "the child must have actually run the check, not filtered it away:\n{}",
        String::from_utf8_lossy(&output.stdout),
    );
}
