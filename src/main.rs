//! The spottor binary: parse arguments, run, print, exit.

use std::process::ExitCode;

use clap::Parser;
use spottor::cli::{Cli, report_error, run};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let format = cli.format;
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(e) => ExitCode::from(report_error(&e, format)),
    }
}
