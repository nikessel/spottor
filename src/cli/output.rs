//! All of spottor's output goes through here: the `stdout!` and `stderr!` macros, and diagnostics,
//! which go to stdout or, past the output limit, to a file with a summary.
//!
//! A failed write, a closed pipe included, is returned to the caller rather than panicking as
//! `print!` does.

use std::fmt;
use std::io::{self, Write};
use std::path::PathBuf;

use super::{CliError, OutputFormat};
use crate::diag::{Format, Leveled, Tally, render};
use crate::store::Repo;
use crate::store::atomic::write_atomic;
use crate::write::TxError;

/// Write to standard output, as `print!` does; `stdoutln!` ends the line.
macro_rules! stdout {
    ($($arg:tt)*) => {
        $crate::cli::output::write_out(format_args!($($arg)*))
    };
}

/// Write a line to standard output, as `println!` does.
macro_rules! stdoutln {
    () => {
        $crate::cli::output::write_out(format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::cli::output::write_out(format_args!("{}\n", format_args!($($arg)*)))
    };
}

/// Write to standard error, as `eprint!` does; `stderrln!` ends the line.
macro_rules! stderr {
    ($($arg:tt)*) => {
        $crate::cli::output::write_err(format_args!($($arg)*))
    };
}

/// Write a line to standard error, as `eprintln!` does.
macro_rules! stderrln {
    ($($arg:tt)*) => {
        $crate::cli::output::write_err(format_args!("{}\n", format_args!($($arg)*)))
    };
}

pub(crate) use {stderrln, stdout, stdoutln};

/// Write to standard output.
pub(crate) fn write_out(args: fmt::Arguments<'_>) -> Result<(), CliError> {
    io::stdout().lock().write_fmt(args)?;
    Ok(())
}

/// Write to standard error.
pub(crate) fn write_err(args: fmt::Arguments<'_>) -> Result<(), CliError> {
    io::stderr().lock().write_fmt(args)?;
    Ok(())
}

/// Write the error that ends a run to standard error. No caller is left to take a failure here,
/// and standard error is where it would be reported, so a failure is dropped.
pub(crate) fn write_last_word(args: fmt::Arguments<'_>) {
    let written = io::stderr().lock().write_fmt(args);
    drop(written);
}

/// Whether `e` is standard output closed by its reader, as `spottor .. | head` does: the reader
/// has what it wanted, so nothing is reported.
pub(crate) fn is_closed_pipe(e: &CliError) -> bool {
    matches!(e, CliError::Output(io) if io.kind() == io::ErrorKind::BrokenPipe)
}

/// Print diagnostics; over `limit` lines, write them to a file in spottor's directory instead.
pub fn print_diagnostics(
    diags: &[Leveled],
    format: Format,
    limit: usize,
    repo: &Repo,
) -> Result<Tally, CliError> {
    let out = render(diags, format);
    let mut stdout = io::stdout().lock();
    if out.lines > limit {
        let name = match format {
            Format::Json => "check-output.jsonl",
            Format::Human { .. } => "check-output.txt",
        };
        let path: PathBuf = repo.state_dir().join(name);
        let plain = match format {
            Format::Human { .. } => render(diags, Format::Human { color: false }).text,
            Format::Json => out.text.clone(),
        };
        write_atomic(&path, plain.as_bytes())?;
        match format {
            Format::Human { .. } => writeln!(
                stdout,
                "{}; {} lines of output written to {}",
                out.tally.summary(),
                out.lines,
                path.display()
            )?,
            Format::Json => writeln!(
                stdout,
                "{}",
                serde_json::json!({
                    "errors": out.tally.errors,
                    "warnings": out.tally.warnings,
                    "lines": out.lines,
                    "written_to": path.display().to_string(),
                })
            )?,
        }
    } else {
        stdout.write_all(out.text.as_bytes())?;
        if let Format::Human { .. } = format
            && (out.tally.errors + out.tally.warnings) > 0
        {
            writeln!(stdout, "{}", out.tally.summary())?;
        }
    }
    Ok(out.tally)
}

/// Print a write's warnings and notes for the author, on standard error.
///
/// # Errors
///
/// [`CliError::Output`] when standard error cannot be written.
pub fn print_notes(notes: &[String]) -> Result<(), CliError> {
    for n in notes {
        stderrln!("{n}")?;
    }
    Ok(())
}

/// Print the errors a refused write would have added.
///
/// # Errors
///
/// [`CliError::Output`] when standard error cannot be written.
pub fn print_refusal(new: &[Leveled], format: OutputFormat) -> Result<(), CliError> {
    stderr!("{}", render(new, refusal_format(format)).text)
}

/// The format of a refusal's errors.
fn refusal_format(format: OutputFormat) -> Format {
    match format {
        OutputFormat::Json => Format::Json,
        OutputFormat::Human => Format::Human { color: false },
    }
}

/// Write the error that ends a run, with the errors a refused write would have added.
pub(crate) fn print_last_error(e: &CliError, format: OutputFormat) {
    if let CliError::Tx(TxError::Refused(new)) = e {
        write_last_word(format_args!("{}", render(new, refusal_format(format)).text));
    }
    write_last_word(format_args!("error: {e}\n"));
}
