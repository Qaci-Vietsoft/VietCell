//! `cargo xtask ci` — the one command that runs every check.
//!
//! The specification is explicit that "a check that did not run SHALL NOT be reported as
//! passing", so [`Outcome`] has no boolean: a check either passed, failed, or was skipped with a
//! stated reason, and the three are printed differently and counted separately. A skip is not a
//! failure by default, because the scenario that motivates it is a check whose inputs are
//! genuinely unavailable. `--no-skips` turns every skip into a failure, which is how continuous
//! integration and the change's own sign-off demand that nothing was quietly passed over.
//!
//! Every check runs even after one fails, so one run tells you everything that is wrong rather
//! than only the first thing.

use std::fmt;
use std::path::Path;
use std::process::Command;

/// What running one check produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    /// The check ran and found something wrong. `detail` is a short reason; the check itself has
    /// already printed the specifics.
    Failed(String),
    /// The check did not run. `reason` says why, so a skip is never mistaken for a pass.
    Skipped(String),
}

impl Outcome {
    fn marker(&self) -> &'static str {
        match self {
            Self::Passed => "passed ",
            Self::Failed(_) => "FAILED ",
            Self::Skipped(_) => "skipped",
        }
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Passed => f.write_str("passed"),
            Self::Failed(detail) => write!(f, "FAILED: {detail}"),
            Self::Skipped(reason) => write!(f, "skipped: {reason}"),
        }
    }
}

/// One check's name and what running it produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub name: String,
    pub outcome: Outcome,
}

/// How the run came out, counted by outcome.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
}

impl Tally {
    /// Count the reports.
    pub fn of(reports: &[Report]) -> Self {
        let mut tally = Self::default();
        for report in reports {
            match report.outcome {
                Outcome::Passed => tally.passed += 1,
                Outcome::Failed(_) => tally.failed += 1,
                Outcome::Skipped(_) => tally.skipped += 1,
            }
        }
        tally
    }

    /// Whether the run should fail. A skip fails only when the caller demanded none.
    pub fn failing(self, no_skips: bool) -> bool {
        self.failed > 0 || (no_skips && self.skipped > 0)
    }
}

/// Render the summary a reader sees, with one line per check. Pure so its wording is testable.
pub fn summary(reports: &[Report], no_skips: bool) -> String {
    let mut out = String::from("\nci summary\n");
    for report in reports {
        out.push_str(&format!("  {}  {}\n", report.outcome.marker(), report.name,));
        match &report.outcome {
            Outcome::Failed(detail) => out.push_str(&format!("            {detail}\n")),
            Outcome::Skipped(reason) => out.push_str(&format!("            {reason}\n")),
            Outcome::Passed => {}
        }
    }

    let tally = Tally::of(reports);
    out.push_str(&format!(
        "\n{} passed, {} failed, {} skipped\n",
        tally.passed, tally.failed, tally.skipped,
    ));

    if tally.skipped > 0 {
        out.push_str(if no_skips {
            "a skipped check is a failure under --no-skips: it did not run, so it did not pass\n"
        } else {
            "a skipped check did NOT pass; it did not run. Use --no-skips to make that fail.\n"
        });
    }
    if tally.failing(no_skips) {
        out.push_str("ci: FAILED\n");
    } else {
        out.push_str("ci: OK\n");
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Running the checks
// ---------------------------------------------------------------------------------------------

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned())
}

/// Run a cargo subcommand, streaming its output, and turn the result into an outcome.
///
/// A missing component is a skip rather than a failure: the check could not run. Anything else
/// the command reports is a failure.
fn cargo_check(name: &str, args: &[&str], needs: Option<&str>) -> Outcome {
    if let Some(component) = needs
        && !component_available(component)
    {
        return Outcome::Skipped(format!(
            "{component} is not installed; run `rustup component add {component}`",
        ));
    }

    println!("\n=== {name}: {} {} ===", cargo(), args.join(" "));
    match Command::new(cargo()).args(args).status() {
        Err(error) => Outcome::Skipped(format!("could not start cargo: {error}")),
        Ok(status) if status.success() => Outcome::Passed,
        Ok(status) => Outcome::Failed(match status.code() {
            Some(code) => format!("`cargo {}` exited with status {code}", args.join(" ")),
            None => format!("`cargo {}` was terminated by a signal", args.join(" ")),
        }),
    }
}

/// Whether a rustup component that provides a cargo subcommand is usable.
fn component_available(component: &str) -> bool {
    let probe = match component {
        "rustfmt" => vec!["fmt", "--version"],
        "clippy" => vec!["clippy", "--version"],
        other => vec![other, "--version"],
    };
    Command::new(cargo())
        .args(&probe)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Turn one of the in-process checks into an outcome.
///
/// Takes a closure rather than a `Result` so the heading prints before the check runs; passing
/// the result directly would evaluate the check first and label its output with the heading of
/// whatever ran before it.
fn inner_check<E: fmt::Display>(name: &str, check: impl FnOnce() -> Result<usize, E>) -> Outcome {
    println!("\n=== {name} ===");
    match check() {
        Ok(0) => Outcome::Passed,
        Ok(n) => Outcome::Failed(format!("{n} violation(s); see above")),
        // The check could not run at all, which is a skip, not a pass and not a finding.
        Err(error) => Outcome::Skipped(format!("could not run: {error}")),
    }
}

/// Run every check. Returns the reports in the order they ran.
pub fn run_all(root: &Path) -> Vec<Report> {
    let mut reports = Vec::new();
    let mut add = |name: &str, outcome: Outcome| {
        reports.push(Report {
            name: name.to_owned(),
            outcome,
        });
    };

    add(
        "fmt",
        cargo_check("fmt", &["fmt", "--all", "--check"], Some("rustfmt")),
    );
    add(
        "clippy",
        cargo_check(
            "clippy",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
            Some("clippy"),
        ),
    );
    add(
        "test",
        cargo_check("test", &["test", "--workspace", "--no-fail-fast"], None),
    );
    add(
        "layers",
        inner_check("layers", || crate::layers::run(&root.join("layers.toml"))),
    );
    add("assets", inner_check("assets", || crate::assets::run(root)));
    add("glyphs", inner_check("glyphs", || crate::glyphs::run(root)));
    add("lints", inner_check("lints", || crate::lints::run(root)));
    add(
        "boundary",
        inner_check("boundary", || crate::boundary::run(root)),
    );
    add(
        "reachability",
        inner_check("reachability", || crate::reachability::run(root)),
    );
    add(
        "i18n-report",
        inner_check("i18n-report", || crate::i18n::run(root)),
    );

    reports
}

/// Run every check and print the summary. Returns the number of checks that mean failure.
pub fn run(root: &Path, no_skips: bool) -> Result<usize, std::convert::Infallible> {
    let reports = run_all(root);
    print!("{}", summary(&reports, no_skips));

    let tally = Tally::of(&reports);
    Ok(if tally.failing(no_skips) {
        tally.failed + if no_skips { tally.skipped } else { 0 }
    } else {
        0
    })
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn report(name: &str, outcome: Outcome) -> Report {
        Report {
            name: name.to_owned(),
            outcome,
        }
    }

    fn mixed() -> Vec<Report> {
        vec![
            report("fmt", Outcome::Passed),
            report(
                "clippy",
                Outcome::Skipped("clippy is not installed".to_owned()),
            ),
            report("test", Outcome::Failed("exited with status 101".to_owned())),
        ]
    }

    #[test]
    fn a_run_with_every_check_passing_is_not_failing() {
        let reports = vec![
            report("fmt", Outcome::Passed),
            report("test", Outcome::Passed),
        ];
        let tally = Tally::of(&reports);
        assert_eq!(
            tally,
            Tally {
                passed: 2,
                failed: 0,
                skipped: 0
            },
        );
        assert!(!tally.failing(false));
        assert!(!tally.failing(true), "no skips to object to");
    }

    #[test]
    fn one_failing_check_fails_the_run() {
        let reports = vec![
            report("fmt", Outcome::Passed),
            report("test", Outcome::Failed("exited with status 101".to_owned())),
        ];
        assert!(Tally::of(&reports).failing(false), "a failure is a failure");
        assert!(summary(&reports, false).contains("ci: FAILED"));
    }

    #[test]
    fn a_skipped_check_is_never_counted_as_passed() {
        let reports = vec![
            report("fmt", Outcome::Passed),
            report(
                "clippy",
                Outcome::Skipped("clippy is not installed".to_owned()),
            ),
        ];
        let tally = Tally::of(&reports);
        assert_eq!(tally.passed, 1, "the skip did not join the passed count");
        assert_eq!(tally.skipped, 1);
    }

    #[test]
    fn the_summary_distinguishes_skipped_from_passed_in_words() {
        let text = summary(&mixed(), false);
        assert!(text.contains("passed   fmt"), "{text}");
        assert!(text.contains("skipped  clippy"), "{text}");
        assert!(text.contains("FAILED   test"), "{text}");
        assert!(
            text.contains("1 passed, 1 failed, 1 skipped"),
            "the three are counted separately: {text}",
        );
        assert!(
            text.contains("did NOT pass"),
            "the run says plainly that a skip is not a pass: {text}",
        );
    }

    #[test]
    fn a_skip_states_its_reason() {
        let text = summary(&mixed(), false);
        assert!(
            text.contains("clippy is not installed"),
            "a skip without a reason is indistinguishable from a silent omission: {text}",
        );
    }

    #[test]
    fn a_skip_alone_does_not_fail_the_run_by_default() {
        let reports = vec![
            report("fmt", Outcome::Passed),
            report("clippy", Outcome::Skipped("not installed".to_owned())),
        ];
        assert!(
            !Tally::of(&reports).failing(false),
            "a check whose inputs are unavailable is reported, not treated as a defect",
        );
        assert!(summary(&reports, false).contains("ci: OK"));
    }

    #[test]
    fn no_skips_turns_a_skip_into_a_failure() {
        let reports = vec![
            report("fmt", Outcome::Passed),
            report("clippy", Outcome::Skipped("not installed".to_owned())),
        ];
        assert!(
            Tally::of(&reports).failing(true),
            "this is how a sign-off demands that nothing was passed over",
        );
        let text = summary(&reports, true);
        assert!(text.contains("ci: FAILED"), "{text}");
        assert!(text.contains("is a failure under --no-skips"), "{text}");
    }

    #[test]
    fn a_check_that_could_not_run_is_a_skip_not_a_pass() {
        let outcome = inner_check("probe", || Err::<usize, &str>("layers.toml is missing"));
        assert_eq!(
            outcome,
            Outcome::Skipped("could not run: layers.toml is missing".to_owned()),
            "an error from a check means it produced no verdict, which is not a pass",
        );
    }

    #[test]
    fn a_check_reporting_violations_is_a_failure() {
        assert_eq!(
            inner_check("probe", || Ok::<usize, &str>(3)),
            Outcome::Failed("3 violation(s); see above".to_owned()),
        );
        assert_eq!(
            inner_check("probe", || Ok::<usize, &str>(0)),
            Outcome::Passed
        );
    }

    #[test]
    fn the_summary_lists_every_check_even_after_one_fails() {
        let text = summary(&mixed(), false);
        for name in ["fmt", "clippy", "test"] {
            assert!(
                text.contains(name),
                "one run must say everything that is wrong, not stop at the first: {text}",
            );
        }
    }
}
