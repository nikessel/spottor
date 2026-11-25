//! The one lifecycle every kind shares, and the typed causes of retirement.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::id::ItemId;

/// The state of an item, with the date it was reached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Lifecycle {
    /// Put forward, not yet accepted.
    Proposed {
        /// Since when.
        since: Date,
    },
    /// Accepted and in force.
    Active {
        /// Since when.
        since: Date,
    },
    /// Not wanted now.
    Later {
        /// Since when.
        since: Date,
    },
    /// No longer in force; kept in `.retired/`.
    Retired {
        /// Since when.
        since: Date,
        /// Why.
        cause: RetireCause,
    },
}

impl Lifecycle {
    /// The date the state was reached.
    pub fn since(&self) -> Date {
        match self {
            Lifecycle::Proposed { since }
            | Lifecycle::Active { since }
            | Lifecycle::Later { since }
            | Lifecycle::Retired { since, .. } => *since,
        }
    }

    /// Whether the item is retired (and so lives in `.retired/`).
    pub fn is_retired(&self) -> bool {
        matches!(self, Lifecycle::Retired { .. })
    }
}

/// Why an item retired: a typed cause, or free text where none fits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RetireCause {
    /// Replaced by another item.
    SupersededBy(ItemId),
    /// Deleted: no longer wanted.
    Deleted,
    /// A question that was answered.
    Answered,
    /// A spike that finished.
    Finished,
    /// A spike or plan given up.
    Abandoned,
    /// An assumption shown false.
    Refuted,
    /// Any other cause, in words.
    Other(String),
}
