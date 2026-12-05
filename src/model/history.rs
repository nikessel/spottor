//! The write history of an item: each write with its date, act, mode and author.

use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::text::NonEmptyText;

/// Which party leads where a rung offers both orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// The agent puts its view first.
    AgentFirst,
    /// The owner puts theirs first.
    OwnerFirst,
}

/// The rungs of the autonomy ladder, lowest first. A ceiling is a rung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rung {
    /// Every idea with an effect is the owner's.
    FactsOnly,
    /// The agent lays out options; the owner chooses.
    Options,
    /// The agent recommends; the owner chooses.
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

/// A way of working: a rung, with its order where it has one. A setup names it as the working mode,
/// and old records, from before a mode recorded its outcome, hold it as `before:OLD`. Ordered from
/// the strictest: `facts_only` < `options:owner_first` < `options:agent_first` <
/// `recommend:owner_first` < `recommend:agent_first` < `autonomous`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkMode {
    /// Facts only.
    FactsOnly,
    /// Options, in an order.
    Options(Order),
    /// A recommendation, in an order.
    Recommend(Order),
    /// The agent chose.
    Autonomous,
}

impl WorkMode {
    /// The rung.
    pub fn rung(self) -> Rung {
        match self {
            WorkMode::FactsOnly => Rung::FactsOnly,
            WorkMode::Options(_) => Rung::Options,
            WorkMode::Recommend(_) => Rung::Recommend,
            WorkMode::Autonomous => Rung::Autonomous,
        }
    }

    /// The working mode held under a ceiling: itself at or below it, else the ceiling's rung,
    /// keeping its order where it has one, and the agent first where it has none.
    pub fn capped(self, ceiling: Rung) -> WorkMode {
        if self.rung() <= ceiling {
            return self;
        }
        let order = match self {
            WorkMode::Options(o) | WorkMode::Recommend(o) => o,
            _ => Order::AgentFirst,
        };
        match ceiling {
            Rung::FactsOnly => WorkMode::FactsOnly,
            Rung::Options => WorkMode::Options(order),
            Rung::Recommend => WorkMode::Recommend(order),
            Rung::Autonomous => WorkMode::Autonomous,
        }
    }

    /// Its place from the strictest: by rung, and within a rung the owner first.
    fn rank(self) -> (Rung, u8) {
        let order = |o| match o {
            Order::OwnerFirst => 0,
            Order::AgentFirst => 1,
        };
        match self {
            WorkMode::Options(o) | WorkMode::Recommend(o) => (self.rung(), order(o)),
            _ => (self.rung(), 0),
        }
    }
}

impl PartialOrd for WorkMode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for WorkMode {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.rank().cmp(&other.rank())
    }
}

impl fmt::Display for WorkMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkMode::FactsOnly => f.write_str("facts_only"),
            WorkMode::Options(o) => write!(f, "options:{}", o.as_str()),
            WorkMode::Recommend(o) => write!(f, "recommend:{}", o.as_str()),
            WorkMode::Autonomous => f.write_str("autonomous"),
        }
    }
}

/// Why a text is not a working mode.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a working mode: facts_only, options:owner_first, options:agent_first, \
     recommend:owner_first, recommend:agent_first or autonomous"
)]
pub struct WorkModeError(String);

impl FromStr for WorkMode {
    type Err = WorkModeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let order = |o| match o {
            "agent_first" => Some(Order::AgentFirst),
            "owner_first" => Some(Order::OwnerFirst),
            _ => None,
        };
        match s.split_once(':') {
            None if s == "facts_only" => Some(WorkMode::FactsOnly),
            None if s == "autonomous" => Some(WorkMode::Autonomous),
            Some(("options", o)) => order(o).map(WorkMode::Options),
            Some(("recommend", o)) => order(o).map(WorkMode::Recommend),
            _ => None,
        }
        .ok_or_else(|| WorkModeError(s.to_owned()))
    }
}

impl Serialize for WorkMode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for WorkMode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

impl Order {
    /// The word as written.
    pub fn as_str(self) -> &'static str {
        match self {
            Order::AgentFirst => "agent_first",
            Order::OwnerFirst => "owner_first",
        }
    }
}

/// The words of an outcome enum, each with its value.
macro_rules! outcome {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $v:ident = $word:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$vdoc])* $v),+
        }

        impl $name {
            /// Every value, in the order written.
            pub const ALL: &'static [$name] = &[$($name::$v),+];

            /// The word as written.
            pub fn as_str(self) -> &'static str {
                match self {
                    $($name::$v => $word),+
                }
            }

            fn parse(s: &str) -> Option<$name> {
                Self::ALL.iter().copied().find(|v| v.as_str() == s)
            }
        }
    };
}

outcome!(
    /// Options shown first, with no pick: what the owner answered.
    OptionsFirst {
        /// Chose one of the options.
        Picked = "picked",
        /// Answered their own way.
        Own = "own",
    }
);

outcome!(
    /// The owner answered first, then saw the options.
    OptionsAfter {
        /// Kept their own answer.
        Kept = "kept",
        /// Took one of the options instead.
        Switched = "switched",
    }
);

outcome!(
    /// The agent's pick shown first: what the owner answered.
    PickFirst {
        /// Took the agent's pick.
        Took = "took",
        /// Chose another of the options.
        Other = "other",
        /// Answered their own way.
        Own = "own",
    }
);

outcome!(
    /// The owner answered first, then saw the agent's pick.
    PickAfter {
        /// Kept their own answer.
        Kept = "kept",
        /// Took the agent's pick instead.
        Took = "took",
        /// Took another of the options instead.
        Other = "other",
    }
);

/// What the owner was shown, in which order, and what they answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Answer {
    /// They saw it and told the agent to decide.
    Delegated,
    /// The idea was theirs; the agent gave facts only.
    FactsOnly,
    /// They saw options with no pick, then answered.
    OptionsAgentFirst(OptionsFirst),
    /// They answered, then saw options.
    OptionsOwnerFirst(OptionsAfter),
    /// They saw the agent's pick, then answered.
    RecommendAgentFirst(PickFirst),
    /// They answered, then saw the agent's pick.
    RecommendOwnerFirst(PickAfter),
}

impl Answer {
    /// The rung: `delegated` counts as `autonomous`.
    pub fn rung(self) -> Rung {
        match self {
            Answer::Delegated => Rung::Autonomous,
            Answer::FactsOnly => Rung::FactsOnly,
            Answer::OptionsAgentFirst(_) | Answer::OptionsOwnerFirst(_) => Rung::Options,
            Answer::RecommendAgentFirst(_) | Answer::RecommendOwnerFirst(_) => Rung::Recommend,
        }
    }

    /// Every answer, in the order written.
    pub fn all() -> Vec<Answer> {
        let mut out = vec![Answer::Delegated, Answer::FactsOnly];
        out.extend(
            OptionsFirst::ALL
                .iter()
                .map(|&o| Answer::OptionsAgentFirst(o)),
        );
        out.extend(
            OptionsAfter::ALL
                .iter()
                .map(|&o| Answer::OptionsOwnerFirst(o)),
        );
        out.extend(
            PickFirst::ALL
                .iter()
                .map(|&o| Answer::RecommendAgentFirst(o)),
        );
        out.extend(
            PickAfter::ALL
                .iter()
                .map(|&o| Answer::RecommendOwnerFirst(o)),
        );
        out
    }

    fn parse(s: &str) -> Option<Answer> {
        Some(match s.split(':').collect::<Vec<_>>()[..] {
            ["delegated"] => Answer::Delegated,
            ["facts_only"] => Answer::FactsOnly,
            ["options", "agent_first", o] => Answer::OptionsAgentFirst(OptionsFirst::parse(o)?),
            ["options", "owner_first", o] => Answer::OptionsOwnerFirst(OptionsAfter::parse(o)?),
            ["recommend", "agent_first", o] => Answer::RecommendAgentFirst(PickFirst::parse(o)?),
            ["recommend", "owner_first", o] => Answer::RecommendOwnerFirst(PickAfter::parse(o)?),
            _ => return None,
        })
    }
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Answer::Delegated => f.write_str("delegated"),
            Answer::FactsOnly => f.write_str("facts_only"),
            Answer::OptionsAgentFirst(o) => write!(f, "options:agent_first:{}", o.as_str()),
            Answer::OptionsOwnerFirst(o) => write!(f, "options:owner_first:{}", o.as_str()),
            Answer::RecommendAgentFirst(o) => write!(f, "recommend:agent_first:{}", o.as_str()),
            Answer::RecommendOwnerFirst(o) => write!(f, "recommend:owner_first:{}", o.as_str()),
        }
    }
}

/// The mode of a write: only a state that can happen can be written, and nothing in
/// it is stored twice. Written as one word: `autonomous`, an answer (`recommend:agent_first:took`)
/// with `+discussed` where the owner asked for more or argued first, `unknown:WHY`, or
/// `before:OLD` for an old record.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Mode {
    /// The setup let the agent choose; no owner had seen it.
    Autonomous,
    /// The owner saw the choice and answered.
    Seen {
        /// What they saw and answered.
        answer: Answer,
        /// Whether they asked for more or argued before answering.
        discussed: bool,
    },
    /// Not known, with why.
    Unknown(String),
    /// An old record: the ladder value it held, and whether its author's delegation was
    /// `delegated`. No new write takes it.
    Before {
        /// The old value.
        old: WorkMode,
        /// The old author's delegation was `delegated`.
        delegated: bool,
    },
}

impl Mode {
    /// The owner's answer, not discussed.
    pub fn seen(answer: Answer) -> Mode {
        Mode::Seen {
            answer,
            discussed: false,
        }
    }

    /// The rung, or `None` for an unknown mode. `delegated` counts as `autonomous`, and an old
    /// record as its old rung.
    pub fn rung(&self) -> Option<Rung> {
        match self {
            Mode::Autonomous => Some(Rung::Autonomous),
            Mode::Seen { answer, .. } => Some(answer.rung()),
            Mode::Unknown(_) => None,
            Mode::Before { old, .. } => Some(old.rung()),
        }
    }

    /// Whether the mode is above a ceiling. An unknown mode is above none: where it stands under a
    /// ceiling below autonomous is `A004 unknown-mode-under-ceiling`, a warning that the levels can
    /// make an error, and a write that adds an error is refused.
    pub fn is_above(&self, ceiling: Rung) -> bool {
        self.rung().is_some_and(|r| r > ceiling)
    }

    /// The way of working the mode shows, to set against a working mode: its rung and order
    /// without the outcome (`delegated` works as `autonomous`); none for an unknown mode.
    pub fn as_work(&self) -> Option<WorkMode> {
        match self {
            Mode::Autonomous => Some(WorkMode::Autonomous),
            Mode::Seen { answer, .. } => Some(match answer {
                Answer::Delegated => WorkMode::Autonomous,
                Answer::FactsOnly => WorkMode::FactsOnly,
                Answer::OptionsAgentFirst(_) => WorkMode::Options(Order::AgentFirst),
                Answer::OptionsOwnerFirst(_) => WorkMode::Options(Order::OwnerFirst),
                Answer::RecommendAgentFirst(_) => WorkMode::Recommend(Order::AgentFirst),
                Answer::RecommendOwnerFirst(_) => WorkMode::Recommend(Order::OwnerFirst),
            }),
            Mode::Unknown(_) => None,
            Mode::Before { old, .. } => Some(*old),
        }
    }

    /// Whether a new write may take it: every mode but an old record's.
    pub fn is_new(&self) -> bool {
        !matches!(self, Mode::Before { .. })
    }
}

/// Why a mode text does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a mode: autonomous, delegated, facts_only, options:agent_first:picked|own, \
     options:owner_first:kept|switched, recommend:agent_first:took|other|own, \
     recommend:owner_first:kept|took|other (each but autonomous may end in +discussed), or \
     unknown:WHY"
)]
pub struct ModeError(String);

impl FromStr for Mode {
    type Err = ModeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || ModeError(s.to_owned());
        if let Some(why) = s.strip_prefix("unknown:") {
            return if why.trim().is_empty() {
                Err(bad())
            } else {
                Ok(Mode::Unknown(why.to_owned()))
            };
        }
        if let Some(old) = s.strip_prefix("before:") {
            let (old, delegated) = match old.strip_suffix("+delegated") {
                Some(o) => (o, true),
                None => (old, false),
            };
            return old
                .parse()
                .map(|old| Mode::Before { old, delegated })
                .map_err(|_| bad());
        }
        if s == "autonomous" {
            return Ok(Mode::Autonomous);
        }
        let (base, discussed) = match s.strip_suffix("+discussed") {
            Some(b) => (b, true),
            None => (s, false),
        };
        Answer::parse(base)
            .map(|answer| Mode::Seen { answer, discussed })
            .ok_or_else(bad)
    }
}

/// Parse the mode of a new write: any mode but an old record's `before:OLD`.
///
/// # Errors
///
/// Fails with `NewModeError::Mode` when `s` is not a mode, and `NewModeError::Old` when it is an
/// old record's `before:OLD`.
pub fn new_mode(s: &str) -> Result<Mode, NewModeError> {
    let m: Mode = s.parse()?;
    if m.is_new() {
        Ok(m)
    } else {
        Err(NewModeError::Old(m))
    }
}

/// Why a text is not the mode of a new write.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NewModeError {
    /// Not a mode.
    #[error(transparent)]
    Mode(#[from] ModeError),
    /// The mode of an old record.
    #[error("`{0}` is the mode of an old record; a new write names its own")]
    Old(Mode),
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mode::Autonomous => f.write_str("autonomous"),
            Mode::Seen { answer, discussed } => {
                write!(f, "{answer}{}", if *discussed { "+discussed" } else { "" })
            }
            Mode::Unknown(why) => write!(f, "unknown:{why}"),
            Mode::Before { old, delegated } => {
                write!(
                    f,
                    "before:{old}{}",
                    if *delegated { "+delegated" } else { "" }
                )
            }
        }
    }
}

impl Serialize for Mode {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Mode {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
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
    /// An agent. Whether the owner delegated the choice is in the mode (`delegated`).
    Agent {
        /// The agent's name.
        name: String,
        /// The model.
        model: String,
        /// The owner it acted for.
        acting_for: String,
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
    /// A write loosened a limit it holds on the agent (a ceiling, a working mode, a risk), with
    /// `--loosen`: recorded beside the write's own act.
    Loosened,
    /// The owner recorded that users rely on it as it is: a change now needs a release.
    Locked,
    /// Its lock was taken off: a change needs no particular release.
    Unlocked,
    /// A release was recorded: in the setup, or on a locked item whose change it shipped.
    Released,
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
    /// Why, for an act that names its reason: an item locked or unlocked by hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<NonEmptyText>,
    /// The planned release a change to a locked item is aimed at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<semver::Version>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_round_trip_through_text() {
        for text in [
            "autonomous",
            "delegated",
            "delegated+discussed",
            "facts_only",
            "options:agent_first:picked",
            "options:owner_first:switched+discussed",
            "recommend:agent_first:took",
            "recommend:owner_first:other",
            "unknown:not built yet",
            "unknown:a+b",
            "before:options:owner_first",
            "before:autonomous+delegated",
        ] {
            assert_eq!(text.parse::<Mode>().unwrap().to_string(), text);
        }
    }

    #[test]
    fn only_the_states_that_can_happen_parse() {
        for bad in [
            "options",
            "options:agent_first",
            "recommend:agent_first:kept",
            "recommend:owner_first:own",
            "options:agent_first:switched",
            "options:owner_first:picked",
            "autonomous+discussed",
            "unknown:",
            "unknown: ",
            "before:delegated",
            "before:options:agent_first:picked",
            "before:autonomous+discussed",
            "facts_only+delegated",
        ] {
            assert!(bad.parse::<Mode>().is_err(), "{bad}");
        }
    }

    #[test]
    fn every_answer_parses_from_its_own_text_with_and_without_discussion() {
        let answers = Answer::all();
        assert_eq!(answers.len(), 12);
        for answer in answers {
            for discussed in [false, true] {
                let m = Mode::Seen { answer, discussed };
                assert_eq!(m.to_string().parse::<Mode>().unwrap(), m);
            }
        }
    }

    #[test]
    fn a_mode_compares_with_a_ceiling_by_its_rung() {
        let m = |s: &str| s.parse::<Mode>().unwrap();
        assert_eq!(m("delegated").rung(), Some(Rung::Autonomous));
        assert_eq!(
            m("recommend:owner_first:kept+discussed").rung(),
            Some(Rung::Recommend)
        );
        assert_eq!(m("before:options:agent_first").rung(), Some(Rung::Options));
        assert_eq!(m("unknown:x").rung(), None);
        assert!(m("delegated").is_above(Rung::Recommend));
        assert!(!m("options:agent_first:own").is_above(Rung::Options));
    }

    #[test]
    fn a_mode_reads_owner_first_and_not_human_first() {
        for text in [
            "options:owner_first:kept",
            "recommend:owner_first:took+discussed",
            "before:options:owner_first",
            "before:recommend:owner_first+delegated",
        ] {
            assert_eq!(text.parse::<Mode>().unwrap().to_string(), text);
        }
        for old in [
            "options:human_first:kept",
            "recommend:human_first:other",
            "before:options:human_first",
        ] {
            assert!(old.parse::<Mode>().is_err(), "{old}");
        }
    }

    #[test]
    fn a_working_mode_orders_from_the_strictest() {
        let modes: Vec<WorkMode> = [
            "facts_only",
            "options:owner_first",
            "options:agent_first",
            "recommend:owner_first",
            "recommend:agent_first",
            "autonomous",
        ]
        .into_iter()
        .map(|s| s.parse().unwrap())
        .collect();
        assert!(modes.windows(2).all(|w| w[0] < w[1]), "{modes:?}");
        for m in &modes {
            assert_eq!(m.to_string().parse::<WorkMode>().unwrap(), *m);
        }
        for bad in [
            "options",
            "delegated",
            "options:human_first",
            "recommend:agent_first:took",
        ] {
            assert!(bad.parse::<WorkMode>().is_err(), "{bad}");
        }
    }

    #[test]
    fn a_ceiling_caps_a_working_mode_keeping_its_order() {
        let cap = |w: &str, c: &str| {
            let w: WorkMode = w.parse().unwrap();
            w.capped(c.parse().unwrap()).to_string()
        };
        assert_eq!(
            cap("options:owner_first", "recommend"),
            "options:owner_first"
        );
        assert_eq!(
            cap("recommend:owner_first", "options"),
            "options:owner_first"
        );
        assert_eq!(cap("autonomous", "recommend"), "recommend:agent_first");
        assert_eq!(cap("autonomous", "facts_only"), "facts_only");
        assert_eq!(cap("autonomous", "autonomous"), "autonomous");
    }

    #[test]
    fn a_mode_works_at_its_rung_and_order() {
        let work = |m: &str| m.parse::<Mode>().unwrap().as_work().map(|w| w.to_string());
        assert_eq!(work("autonomous").as_deref(), Some("autonomous"));
        assert_eq!(work("delegated+discussed").as_deref(), Some("autonomous"));
        assert_eq!(
            work("options:owner_first:kept").as_deref(),
            Some("options:owner_first")
        );
        assert_eq!(
            work("recommend:agent_first:took").as_deref(),
            Some("recommend:agent_first")
        );
        assert_eq!(work("unknown:converted"), None);
    }

    #[test]
    fn a_mode_is_written_as_one_string() {
        let m: Mode = "recommend:agent_first:took+discussed".parse().unwrap();
        let json = serde_json::to_string(&m).unwrap();
        assert_eq!(json, "\"recommend:agent_first:took+discussed\"");
        assert_eq!(serde_json::from_str::<Mode>(&json).unwrap(), m);
        assert!(serde_json::from_str::<Mode>(r#"{"options": "owner_first"}"#).is_err());
    }
}
