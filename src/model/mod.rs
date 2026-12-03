//! The item model: one type per kind, ids, the lifecycle, grades, links and points.

pub mod activity;
pub mod allow;
pub mod checkins;
pub mod checks;

pub mod context;
pub mod context_checks;
pub mod context_config;
pub mod dictionary;
pub mod grade;
pub mod graph;
pub mod history;
pub mod id;
pub mod kinds;
pub mod lifecycle;
pub mod link;
pub mod lock;
pub mod point;
pub mod policy;
pub mod release;
pub mod reviewlog;
pub mod revision;
pub mod setup;
pub mod spec;
pub mod text;

use std::fmt;

use serde::{Deserialize, Serialize};

pub use spec::{ItemRef, Spec};

/// The kinds of item that have ids. Findings have none, and an area is named by its code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// A need.
    Need,
    /// A non-goal.
    NonGoal,
    /// A user group.
    Group,
    /// A dimension.
    Dimension,
    /// A report.
    Report,
    /// A requirement.
    Requirement,
    /// A decision.
    Decision,
    /// A question.
    Question,
    /// An assumption.
    Assumption,
    /// A spike.
    Spike,
    /// A check-in: what the owner understood, at the revisions of the items it covers.
    CheckIn,
}

impl ItemKind {
    /// Every kind.
    pub const ALL: [ItemKind; 11] = [
        ItemKind::Need,
        ItemKind::NonGoal,
        ItemKind::Group,
        ItemKind::Dimension,
        ItemKind::Report,
        ItemKind::Requirement,
        ItemKind::Decision,
        ItemKind::Question,
        ItemKind::Assumption,
        ItemKind::Spike,
        ItemKind::CheckIn,
    ];

    /// The kind's name in prose and in file names (`non-goal`).
    pub fn name(self) -> &'static str {
        match self {
            ItemKind::Need => "need",
            ItemKind::NonGoal => "non-goal",
            ItemKind::Group => "group",
            ItemKind::Dimension => "dimension",
            ItemKind::Report => "report",
            ItemKind::Requirement => "requirement",
            ItemKind::Decision => "decision",
            ItemKind::Question => "question",
            ItemKind::Assumption => "assumption",
            ItemKind::Spike => "spike",
            ItemKind::CheckIn => "check-in",
        }
    }
}

impl fmt::Display for ItemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
