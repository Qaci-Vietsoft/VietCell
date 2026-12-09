//! Repository tasks: the checks that enforce what the specifications require.
//!
//! Subcommands arrive with the tasks that implement them. `ci` is the single command that runs
//! every check; until a check exists it is reported as skipped, never as passed.

use std::process::ExitCode;

const USAGE: &str = "\
usage: cargo xtask <subcommand>

subcommands:
  (none yet)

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
        other => {
            eprintln!("xtask: unknown subcommand `{other}`");
            eprint!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}
