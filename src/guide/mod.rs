//! Guidance: the guides the binary prints (area GUIDE).
//!
//! The guides are markdown files in `guides/`, built into the binary, so `guide` needs no
//! repository. The method guide holds the way to disagree that the configuration sets
//! (`[guide] disagree`); the help of each command that writes ends with the rules for what it
//! writes, taken from the same files.

mod help;

pub use help::{Help, help_of, with_rules};

use serde::Deserialize;

use crate::model::ItemKind;
use crate::store::{Config, ConfigError};

/// A guide `spottor guide` prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum Topic {
    /// How an agent and its owner work with spottor: the method guide.
    Method,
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
    /// An area.
    Area,
    /// A finding: a note with no id, kept in `findings.md`.
    Finding,
    /// The rules of each command that writes.
    Commands,
    /// Writing the context of an item: its levels, its references and its reviews.
    Context,
}

impl Topic {
    /// The guide of a kind of item.
    pub fn of_kind(kind: ItemKind) -> Topic {
        match kind {
            ItemKind::Need => Topic::Need,
            ItemKind::NonGoal => Topic::NonGoal,
            ItemKind::Group => Topic::Group,
            ItemKind::Dimension => Topic::Dimension,
            ItemKind::Report => Topic::Report,
            ItemKind::Requirement => Topic::Requirement,
            ItemKind::Decision => Topic::Decision,
            ItemKind::Question => Topic::Question,
            ItemKind::Assumption => Topic::Assumption,
            ItemKind::Spike => Topic::Spike,
        }
    }

    /// The guide's text as built in (the method guide before the way to disagree is filled in).
    pub fn text(self) -> &'static str {
        match self {
            Topic::Method => include_str!("../../guides/method.md"),
            Topic::Need => include_str!("../../guides/need.md"),
            Topic::NonGoal => include_str!("../../guides/non-goal.md"),
            Topic::Group => include_str!("../../guides/group.md"),
            Topic::Dimension => include_str!("../../guides/dimension.md"),
            Topic::Report => include_str!("../../guides/report.md"),
            Topic::Requirement => include_str!("../../guides/requirement.md"),
            Topic::Decision => include_str!("../../guides/decision.md"),
            Topic::Question => include_str!("../../guides/question.md"),
            Topic::Assumption => include_str!("../../guides/assumption.md"),
            Topic::Spike => include_str!("../../guides/spike.md"),
            Topic::Area => include_str!("../../guides/area.md"),
            Topic::Finding => include_str!("../../guides/finding.md"),
            Topic::Commands => include_str!("../../guides/commands.md"),
            Topic::Context => include_str!("../../guides/context.md"),
        }
    }
}

/// The heading of the section of a kind's guide that holds the rules for writing one.
pub const RULES_HEADING: &str = "Rules for writing one";

/// The line of the method guide that the way to disagree replaces.
const DISAGREE_MARK: &str = "<!-- the way to disagree -->";

/// How the agent tells the owner that something is wrong: `[guide] disagree`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disagree {
    /// The agent says what is wrong and why.
    #[default]
    Direct,
    /// The agent says that something is wrong, gives the facts, and lets the owner find it.
    Guided,
}

impl Disagree {
    /// The setting as written in the configuration.
    pub fn as_str(self) -> &'static str {
        match self {
            Disagree::Direct => "direct",
            Disagree::Guided => "guided",
        }
    }

    fn text(self) -> &'static str {
        match self {
            Disagree::Direct => include_str!("../../guides/disagree-direct.md"),
            Disagree::Guided => include_str!("../../guides/disagree-guided.md"),
        }
    }
}

/// Where the way to disagree came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A `[guide] disagree` key in the configuration.
    Configured,
    /// No key set it (or no repository): the default.
    Default,
}

/// `[guide]` in `spottor.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuideSection {
    /// The way to disagree.
    pub disagree: Option<Disagree>,
}

/// The way to disagree the configuration sets, and whether it set one.
pub fn disagree_of(config: &Config) -> Result<(Disagree, Source), ConfigError> {
    let section: Option<GuideSection> = config.section("guide")?;
    Ok(match section.and_then(|s| s.disagree) {
        Some(d) => (d, Source::Configured),
        None => (Disagree::default(), Source::Default),
    })
}

/// The method guide with the way to disagree filled in.
pub fn method(disagree: Disagree, source: Source) -> String {
    let origin = match source {
        Source::Configured => format!(
            "This repository sets `[guide] disagree = \"{}\"` in `spottor.toml`.",
            disagree.as_str()
        ),
        Source::Default => format!(
            "No configuration sets the way to disagree, so it is `{}`, the default. Set `[guide] disagree = \"direct\"` or `\"guided\"` in `spottor.toml` to choose.",
            disagree.as_str()
        ),
    };
    let filled = format!("{}\n{origin}", disagree.text().trim_end());
    Topic::Method.text().replace(DISAGREE_MARK, &filled)
}

/// The body of the section under `## heading` in a guide, without the heading, trimmed.
pub fn section<'a>(text: &'a str, heading: &str) -> Option<&'a str> {
    let marker = format!("## {heading}\n");
    let start = text.find(&marker)? + marker.len();
    let rest = &text[start..];
    let end = rest.find("\n## ").map_or(rest.len(), |i| i + 1);
    Some(rest[..end].trim())
}

/// The rules for writing an item of a kind: the rules section of its guide.
pub fn rules_of(topic: Topic) -> Option<&'static str> {
    section(topic.text(), RULES_HEADING)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_ends_at_the_next_heading_of_its_level() {
        let text = "# T\n\n## One\n\nfirst\n\n### Sub\n\nstill\n\n## Two\n\nsecond\n";
        assert_eq!(section(text, "One"), Some("first\n\n### Sub\n\nstill"));
        assert_eq!(section(text, "Two"), Some("second"));
        assert_eq!(section(text, "Three"), None);
    }

    #[test]
    fn every_kind_and_the_area_guide_hold_a_rules_section() {
        let missing: Vec<Topic> = ItemKind::ALL
            .into_iter()
            .map(Topic::of_kind)
            .chain([Topic::Area, Topic::Finding])
            .filter(|t| rules_of(*t).is_none_or(str::is_empty))
            .collect();
        assert!(missing.is_empty(), "no rules section in {missing:?}");
    }
}
