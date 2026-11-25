//! Printing diagnostics: to stdout, or, past the output limit, to a file with a summary.

use std::io::Write;
use std::path::PathBuf;

use super::{CliError, OutputFormat};
use crate::diag::{Format, Leveled, Tally, render};
use crate::store::Repo;
use crate::store::atomic::write_atomic;

/// Print diagnostics; over `limit` lines, write them to a file in spottor's directory instead.
pub fn print_diagnostics(
    diags: &[Leveled],
    format: Format,
    limit: usize,
    repo: &Repo,
) -> Result<Tally, CliError> {
    let out = render(diags, format);
    let mut stdout = std::io::stdout().lock();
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
pub fn print_notes(notes: &[String]) {
    for n in notes {
        eprintln!("{n}");
    }
}

/// Print the errors a refused write would have added.
pub fn print_refusal(new: &[Leveled], format: OutputFormat) {
    let f = match format {
        OutputFormat::Json => Format::Json,
        OutputFormat::Human => Format::Human { color: false },
    };
    eprint!("{}", render(new, f).text);
}
