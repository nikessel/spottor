//! The spottor binary: parse arguments, run, print, exit.

use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches};
use spottor::cli::{Cli, report_error, run};

fn main() -> ExitCode {
    // The help of each command that writes ends with the rules for what it writes.
    let matches = spottor::guide::with_rules(Cli::command()).get_matches();
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => e.exit(),
    };
    let format = cli.format;
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(e) => ExitCode::from(report_error(&e, format)),
    }
}
