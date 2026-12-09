//! Repository tasks: the checks that enforce what the specifications require.
//!
//! `ci` is the single command that runs every check; until a check exists it is reported as
//! skipped, never as passed.

mod layers;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
usage: cargo xtask <subcommand>

subcommands:
  layers    check the workspace against layers.toml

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
        "layers" => match layers::run(&repo_root().join("layers.toml")) {
            Ok(0) => ExitCode::SUCCESS,
            Ok(_) => ExitCode::FAILURE,
            Err(error) => {
                eprintln!("xtask layers: {error}");
                ExitCode::FAILURE
            }
        },
        other => {
            eprintln!("xtask: unknown subcommand `{other}`");
            eprint!("{USAGE}");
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
