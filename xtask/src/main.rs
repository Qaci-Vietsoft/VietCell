//! Repository tasks: the checks that enforce what the specifications require.
//!
//! `ci` is the single command that runs every check; until a check exists it is reported as
//! skipped, never as passed.

mod assets;
mod boundary;
mod ci;
mod glyphs;
mod i18n;
mod layers;
mod lints;
mod reachability;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
usage: cargo xtask <subcommand>

subcommands:
  layers    check the workspace against layers.toml
  assets    check asset and dependency provenance against ATTRIBUTION.md
  lints     check that no guarded lint is silenced instead of fixed
  boundary  reject document-mutation capabilities outside registered command modules
  reachability  every registered command has an interface path or a recorded reason it has none
  i18n-report   translation coverage; --keys prints declared keys as JSON
  ci        run every check; add --no-skips to fail on a check that did not run

Run `cargo xtask` with no argument to see this message.
";

fn main() -> ExitCode {
    let Some(subcommand) = std::env::args().nth(1) else {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    };

    match subcommand.as_str() {
        "help" | "--help" | "-h" => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        "layers" => report("layers", layers::run(&repo_root().join("layers.toml"))),
        "assets" => report(
            "assets",
            if std::env::args().any(|a| a == "--dependencies") {
                assets::print_dependencies()
            } else {
                assets::run(&repo_root())
            },
        ),
        "lints" => report("lints", lints::run(&repo_root())),
        "glyphs" => report("glyphs", glyphs::run(&repo_root())),
        "boundary" => report("boundary", boundary::run(&repo_root())),
        "reachability" => report("reachability", reachability::run(&repo_root())),
        "i18n-report" => report(
            "i18n-report",
            if std::env::args().any(|a| a == "--keys") {
                i18n::print_keys(&repo_root())
            } else {
                i18n::run(&repo_root())
            },
        ),
        "ci" => {
            let no_skips = std::env::args().any(|a| a == "--no-skips");
            report("ci", ci::run(&repo_root(), no_skips))
        }
        other => {
            eprintln!("xtask: unknown subcommand `{other}`");
            eprint!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// Turn a check's outcome into an exit code. A check that could not run is a failure, never a
/// silent pass.
fn report<E: std::fmt::Display>(name: &str, outcome: Result<usize, E>) -> ExitCode {
    match outcome {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("xtask {name}: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The repository root, which is xtask's parent directory. Derived from the manifest location
/// rather than the working directory, so a subcommand behaves the same from anywhere.
fn repo_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().map_or(manifest.clone(), PathBuf::from)
}
