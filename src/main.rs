//! The spottor binary: parse arguments, run, print, exit.

// The lints of lints/shared (dev-lints) this crate relies on, each held by a requirement of the DEV
// area: spottor's own check reads this line and that each lint is denied.
#![cfg_attr(
    dylint_lib = "dev_lints",
    deny(
        bogus_allow_reason,
        branch_in_test,
        deser_bypasses_constructor,
        emptiness_refused_at_runtime,
        error_message_branch,
        ignored_test_without_reason,
        lossy_as_conversion,
        public_newtype_field,
        real_sleep_in_test,
        restricted_use,
        silent_error_fallback,
        string_error,
        test_without_assertion,
        unordered_in_output
    )
)]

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
