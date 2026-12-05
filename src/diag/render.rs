//! Output of diagnostics: as rustc prints them for people, one JSON object per line for programs.

use std::fmt::Write as _;

use serde_json::json;

use super::{Code, Level, Leveled};

/// How to print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// For people; colour only when the output is a terminal.
    Human {
        /// Whether to colour.
        color: bool,
    },
    /// One JSON object per line.
    Json,
}

/// Counts by level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// At deny level.
    pub errors: usize,
    /// At warn level.
    pub warnings: usize,
    /// Items due for review, at any level shown.
    pub due: usize,
}

impl Tally {
    /// Count a list.
    pub fn of(diags: &[Leveled]) -> Tally {
        let mut t = Tally::default();
        for d in diags {
            match d.level {
                Level::Deny => t.errors += 1,
                Level::Warn => t.warnings += 1,
                Level::Allow => {}
            }
            if d.level != Level::Allow && d.diagnostic.code == Code::DueForReview {
                t.due += 1;
            }
        }
        t
    }

    /// `2 errors, 1 warning`.
    pub fn summary(self) -> String {
        let plural = |n: usize, w: &str| {
            if n == 1 {
                format!("{n} {w}")
            } else {
                format!("{n} {w}s")
            }
        };
        let counts = format!(
            "{}, {}",
            plural(self.errors, "error"),
            plural(self.warnings, "warning")
        );
        if self.due == 0 {
            counts
        } else {
            format!("{counts}, {} due for review", self.due)
        }
    }
}

/// Rendered output, with its line count for the output limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// The text.
    pub text: String,
    /// How many lines it has.
    pub lines: usize,
    /// The counts.
    pub tally: Tally,
}

const RED: &str = "\x1b[1;31m";
const YELLOW: &str = "\x1b[1;33m";
const BLUE: &str = "\x1b[1;34m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";

/// Render a list of diagnostics.
pub fn render(diags: &[Leveled], format: Format) -> Rendered {
    let mut text = String::new();
    for l in diags {
        let d = &l.diagnostic;
        match format {
            Format::Json => {
                let obj = json!({
                    "code": d.code.id(),
                    "name": d.code.name(),
                    "level": l.level,
                    "subject": d.subject.to_string(),
                    "message": d.message,
                    "path": d.path.as_ref().map(|p| p.display().to_string()),
                    "help": d.help,
                });
                let _ = writeln!(text, "{obj}");
            }
            Format::Human { color } => {
                let (c, b, blue, r) = match (color, l.level) {
                    (false, _) => ("", "", "", ""),
                    (true, Level::Deny) => (RED, BOLD, BLUE, RESET),
                    (true, _) => (YELLOW, BOLD, BLUE, RESET),
                };
                let _ = writeln!(
                    text,
                    "{c}{}[{}]{r}{b}: {} ({}){r}",
                    l.level.label(),
                    d.code.id(),
                    d.message,
                    d.code.name()
                );
                if let Some(p) = &d.path {
                    let _ = writeln!(text, "  {blue}-->{r} {}", p.display());
                }
                if let Some(h) = &d.help {
                    let _ = writeln!(text, "   {blue}={r} {b}help{r}: {h}");
                }
                text.push('\n');
            }
        }
    }
    let lines = text.lines().count();
    Rendered {
        text,
        lines,
        tally: Tally::of(diags),
    }
}
