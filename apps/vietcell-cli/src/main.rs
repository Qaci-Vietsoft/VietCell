//! `vietcell-cli` — the whole command registry, headless.
//!
//! ```text
//! vietcell-cli list [--json]
//! vietcell-cli run <command> [name=value ...] [--json]
//! vietcell-cli script [--json]      # one command per line on standard input
//! ```

use std::io::Read;
use vietcell_cli::{
    Error, open,
    output::{self, Form},
    run, script,
};
use vietcell_i18n::{Catalogue, t};

/// The invocation syntax, held beside the program rather than inside it.
///
/// These three lines are syntax, not prose: `vietcell-cli list` reads the same in every
/// language, exactly as a cell reference does. Keeping them in a data file says that, and keeps
/// the translation check -- which cannot tell a command line from a sentence -- looking only at
/// the one line here that really is prose.
const SYNTAX: &str = include_str!("../usage.txt");

/// How to call the program.
fn usage(catalogue: &Catalogue) -> String {
    format!(
        "{}
{}",
        SYNTAX.trim_end(),
        t!(
            catalogue,
            "script reads one command per line from standard input"
        ),
    )
}

fn main() -> std::process::ExitCode {
    match dispatch() {
        Ok(code) => std::process::ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(Error(message)) => {
            eprintln!("{message}");
            std::process::ExitCode::from(2)
        }
    }
}

fn dispatch() -> Result<i32, Error> {
    let mut arguments: Vec<String> = std::env::args().skip(1).collect();
    let form = if let Some(at) = arguments.iter().position(|a| a == "--json") {
        arguments.remove(at);
        Form::Machine
    } else {
        Form::Human
    };

    let (mut session, catalogue) = open()?;
    match vietcell_engine::io::autosave::Store::platform_directory()
        .and_then(vietcell_engine::io::autosave::Store::at)
    {
        Ok(store) => session = session.with_recovery_store(store),
        Err(error) => eprintln!(
            "{}",
            t!(
                &catalogue,
                "Automatic recovery is unavailable: {detail}",
                detail = error.to_string()
            )
            .text
        ),
    }
    let Some((verb, rest)) = arguments.split_first() else {
        println!("{}", usage(&catalogue));
        return Ok(2);
    };

    match verb.as_str() {
        "list" => {
            let listings = vietcell_cli::commands(&session, &catalogue);
            println!("{}", output::listing(&listings, form));
            Ok(0)
        }
        "run" => {
            let Some((id, parameters)) = rest.split_first() else {
                return Err(Error(
                    t!(&catalogue, "run needs the identifier of a command").to_owned(),
                ));
            };
            let reported = run(&mut session, &catalogue, id, parameters)?;
            println!("{}", output::outcome(&reported, &catalogue, form));
            Ok(output::exit_code(&reported, &catalogue))
        }
        "script" => {
            let mut lines = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut lines) {
                return Err(Error(
                    t!(
                        &catalogue,
                        "Could not read standard input: {reason}",
                        reason = &e.to_string()
                    )
                    .text,
                ));
            }
            let reported = script(&mut session, &catalogue, &lines)?;
            let mut code = 0;
            for one in &reported {
                println!("{}", output::outcome(one, &catalogue, form));
                let this = output::exit_code(one, &catalogue);
                if this != 0 {
                    code = this;
                }
            }
            Ok(code)
        }
        other => Err(Error(format!(
            "{}\n{}",
            t!(&catalogue, "There is no operation {name}", name = other).text,
            usage(&catalogue),
        ))),
    }
}
