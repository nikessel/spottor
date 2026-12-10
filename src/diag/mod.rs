//! Diagnostics: codes with stable ids, names, groups and levels; rendering; the check registry.

mod code;
mod levels;
mod registry;
mod render;

pub(crate) use code::did_you_mean;
pub use code::{Code, Floor, Group};
pub use levels::{LevelError, Levels};
pub use registry::{CheckPass, Ctx, Registry};
pub use render::{Format, Rendered, Tally, render};

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::id::{AreaCode, ItemId};
use crate::model::point::Act;

/// How strongly a diagnostic is reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Not reported.
    Allow,
    /// Reported; fails only under `--deny-warnings`.
    Warn,
    /// Reported; fails the run.
    Deny,
}

impl Level {
    /// The word used in output.
    pub fn label(self) -> &'static str {
        match self {
            Level::Allow => "allow",
            Level::Warn => "warning",
            Level::Deny => "error",
        }
    }

    /// Parse a configuration word.
    pub fn parse(s: &str) -> Option<Level> {
        match s {
            "allow" => Some(Level::Allow),
            "warn" => Some(Level::Warn),
            "deny" => Some(Level::Deny),
            _ => None,
        }
    }
}

/// What a diagnostic is about: the key used to tell an old error from a new one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    /// An item.
    Item(ItemId),
    /// An area.
    Area(AreaCode),
    /// A file, by path relative to the repository.
    File(PathBuf),
    /// The spec as a whole.
    Spec,
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Subject::Item(i) => i.fmt(f),
            Subject::Area(a) => write!(f, "area {a}"),
            Subject::File(p) => p.display().fmt(f),
            Subject::Spec => f.write_str("the spec"),
        }
    }
}

/// One finding of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// What kind of finding.
    pub code: Code,
    /// What it is about.
    pub subject: Subject,
    /// The message, one sentence.
    pub message: String,
    /// The file it points at, relative to the repository root, if any.
    pub path: Option<PathBuf>,
    /// What to do about it.
    pub help: Option<String>,
    /// The act it is about, if any: while that act of its subject is deferred, a warning is held back.
    pub act: Option<Act>,
}

impl Diagnostic {
    /// A diagnostic with no path and no help.
    pub fn new(code: Code, subject: Subject, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            code,
            subject,
            message: message.into(),
            path: None,
            help: None,
            act: None,
        }
    }

    /// Point at a file.
    pub fn at(mut self, path: impl Into<PathBuf>) -> Diagnostic {
        self.path = Some(path.into());
        self
    }

    /// Add a help line.
    pub fn help(mut self, help: impl Into<String>) -> Diagnostic {
        self.help = Some(help.into());
        self
    }

    /// Say which act of its subject the diagnostic is about (decide, build, review, refine).
    pub fn about(mut self, act: Act) -> Diagnostic {
        self.act = Some(act);
        self
    }

    /// The key that identifies the finding across two runs: code and subject.
    pub fn key(&self) -> (Code, Subject) {
        (self.code, self.subject.clone())
    }
}

/// A diagnostic with the level the configuration gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leveled {
    /// The level.
    pub level: Level,
    /// The diagnostic.
    pub diagnostic: Diagnostic,
}

/// Errors a run cannot go on from: exit code 2.
pub const EXIT_CANNOT_RUN: u8 = 2;
/// Something at deny level: exit code 1.
pub const EXIT_DENIED: u8 = 1;
