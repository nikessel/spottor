//! The write history of an item: each write with its date, act, mode and author.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

/// Which party leads where a rung offers both orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// The agent puts its view first.
    AgentFirst,
    /// The human puts theirs first.
    HumanFirst,
}

/// The rungs of the autonomy ladder, lowest first. A ceiling is a rung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rung {
    /// Every idea with an effect is the human's.
    FactsOnly,
    /// The agent lays out options; the human chooses.
    Options,
    /// The agent recommends; the human chooses.
    Recommend,
    /// The agent chooses.
    Autonomous,
}

impl Rung {
    /// The word as written.
    pub fn as_str(self) -> &'static str {
        match self {
            Rung::FactsOnly => "facts_only",
            Rung::Options => "options",
            Rung::Recommend => "recommend",
            Rung::Autonomous => "autonomous",
        }
    }
}

impl FromStr for Rung {
    type Err = ModeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [
            Rung::FactsOnly,
            Rung::Options,
            Rung::Recommend,
            Rung::Autonomous,
        ]
        .into_iter()
        .find(|r| r.as_str() == s)
        .ok_or_else(|| ModeError(s.to_owned()))
    }
}

/// The mode of a write: a rung (with its order where it has one), or unknown with why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Facts only.
    FactsOnly,
    /// Options, in an order.
    Options(Order),
    /// A recommendation, in an order.
    Recommend(Order),
    /// The agent chose.
    Autonomous,
    /// Not known, with why.
    Unknown(String),
}

impl Mode {
    /// The rung, or `None` for an unknown mode.
    pub fn rung(&self) -> Option<Rung> {
        match self {
            Mode::FactsOnly => Some(Rung::FactsOnly),
            Mode::Options(_) => Some(Rung::Options),
            Mode::Recommend(_) => Some(Rung::Recommend),
            Mode::Autonomous => Some(Rung::Autonomous),
            Mode::Unknown(_) => None,
        }
    }

    /// Whether the mode is above a ceiling. An unknown mode is above none: where it stands under a
    /// ceiling below autonomous is `A004 unknown-mode-under-ceiling`, a warning that the levels can
    /// make an error, and a write that adds an error is refused.
    pub fn is_above(&self, ceiling: Rung) -> bool {
        self.rung().is_some_and(|r| r > ceiling)
    }
}

/// Why a mode text does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a mode: facts_only, options:agent_first, options:human_first, recommend:agent_first, recommend:human_first, autonomous or unknown:WHY"
)]
pub struct ModeError(String);

impl FromStr for Mode {
    type Err = ModeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let order = |o: &str| match o {
            "agent_first" => Ok(Order::AgentFirst),
            "human_first" => Ok(Order::HumanFirst),
            _ => Err(ModeError(s.to_owned())),
        };
        match s.split_once(':') {
            None if s == "facts_only" => Ok(Mode::FactsOnly),
            None if s == "autonomous" => Ok(Mode::Autonomous),
            Some(("options", o)) => Ok(Mode::Options(order(o)?)),
            Some(("recommend", o)) => Ok(Mode::Recommend(order(o)?)),
            Some(("unknown", why)) if !why.trim().is_empty() => Ok(Mode::Unknown(why.to_owned())),
            _ => Err(ModeError(s.to_owned())),
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let order = |o: &Order| match o {
            Order::AgentFirst => "agent_first",
            Order::HumanFirst => "human_first",
        };
        match self {
            Mode::FactsOnly => f.write_str("facts_only"),
            Mode::Options(o) => write!(f, "options:{}", order(o)),
            Mode::Recommend(o) => write!(f, "recommend:{}", order(o)),
            Mode::Autonomous => f.write_str("autonomous"),
            Mode::Unknown(why) => write!(f, "unknown:{why}"),
        }
    }
}

/// Whether the human the agent acted for delegated this choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Delegation {
    /// The human handed this choice to the agent.
    Delegated,
    /// The human kept the choice; the agent wrote what the human chose.
    Kept,
}

/// Who wrote: a person, or an agent acting for a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Author {
    /// A person, by name.
    Person {
        /// Name, as git knows it.
        name: String,
    },
    /// An agent.
    Agent {
        /// The agent's name.
        name: String,
        /// The model.
        model: String,
        /// The human it acted for.
        acting_for: String,
        /// Whether that human delegated this choice.
        delegation: Delegation,
    },
}

/// What a write did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WriteAct {
    /// The item was created.
    Created,
    /// Its wording changed or something was added.
    Amended,
    /// It moved in its lifecycle.
    Status,
    /// A link was added.
    Linked,
    /// A link was removed.
    Unlinked,
    /// It was reviewed.
    Reviewed,
    /// An act of it was deferred.
    Deferred,
    /// It moved to another area or number.
    Moved,
    /// The setup (spec or area settings) changed.
    Setup,
    /// Its context or its options were written, or its context marked current: no change to
    /// what the item says.
    Context,
}

/// One write to an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WriteRecord {
    /// When.
    pub date: Date,
    /// What.
    pub act: WriteAct,
    /// At which mode.
    pub mode: Mode,
    /// By whom.
    pub author: Author,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_round_trip_through_text() {
        for text in [
            "facts_only",
            "options:agent_first",
            "recommend:human_first",
            "autonomous",
            "unknown:not built yet",
        ] {
            assert_eq!(text.parse::<Mode>().unwrap().to_string(), text);
        }
        for bad in ["options", "recommend:first", "unknown:", "delegated"] {
            assert!(bad.parse::<Mode>().is_err(), "{bad}");
        }
    }
}
