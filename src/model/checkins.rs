//! The check-in settings of a spec (`"checkins"` in `spec.json`): whether check-ins are on, the
//! areas they cover, when an area is due one, and what due does. Absent, check-ins are off.

use std::collections::BTreeSet;
use std::fmt;
use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use super::id::AreaCode;

/// What spottor does when an area is due a check-in, from the least.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum DueDoes {
    /// Nothing: the views show it.
    Nothing,
    /// A note after each write and at the end of `check`.
    #[default]
    Note,
    /// A warning in `check`, which a run that denies warnings cannot pass.
    Warning,
}

impl DueDoes {
    /// The word for it.
    pub fn as_str(self) -> &'static str {
        match self {
            DueDoes::Nothing => "nothing",
            DueDoes::Note => "note",
            DueDoes::Warning => "warning",
        }
    }
}

impl fmt::Display for DueDoes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The check-ins of a spec, when on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checkins {
    /// The areas named as covered; the areas whose risk's policy asks for check-ins are covered too.
    pub areas: BTreeSet<AreaCode>,
    /// An area is due a check-in once this many of its live items are covered by none at their
    /// revision.
    pub due_after: NonZeroU32,
    /// What due does.
    pub due: DueDoes,
}
