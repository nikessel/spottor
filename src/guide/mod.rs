//! Guidance: the guides the binary prints (area GUIDE).
//!
//! The guides are markdown files in `guides/`, built into the binary, so `guide` needs no
//! repository. The method guide holds the way to disagree that the configuration sets
//! (`[guide] disagree`, and `[guide.areas]` for an area that sets its own), and the working mode
//! and ceiling that the setup of each spec in reach sets per scope; the help of each command
//! that writes ends with the rules for what it writes, taken from the same files.

mod help;

pub use help::{Help, help_of, with_rules};

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::auto::ceiling::{Scope, holds_its_own, in_force};
use crate::model::id::AreaCode;
use crate::model::{ItemKind, Spec};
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
    /// A check-in.
    CheckIn,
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
            ItemKind::CheckIn => Topic::CheckIn,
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
            Topic::CheckIn => include_str!("../../guides/check-in.md"),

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

/// The line of the method guide that the setup of each spec replaces.
const SETUP_MARK: &str = "<!-- the setup -->";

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
    /// The areas that set their own way, by code.
    #[serde(default)]
    pub areas: BTreeMap<AreaCode, Disagree>,
}

/// The ways to disagree the configuration sets: one for the spec, and those of the areas that
/// set their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ways {
    /// The way for the spec.
    pub spec: Disagree,
    /// Whether a key set it.
    pub source: Source,
    /// The areas that set their own way.
    pub areas: BTreeMap<AreaCode, Disagree>,
}

/// The ways to disagree the configuration sets.
///
/// # Errors
///
/// Fails with `ConfigError::Section` when `[guide]` does not have the shape of `GuideSection`.
pub fn disagree_of(config: &Config) -> Result<Ways, ConfigError> {
    let section: GuideSection = config.section("guide")?.unwrap_or_default();
    let (spec, source) = match section.disagree {
        Some(d) => (d, Source::Configured),
        None => (Disagree::default(), Source::Default),
    };
    Ok(Ways {
        spec,
        source,
        areas: section.areas,
    })
}

/// The method guide with the ways to disagree and the setups filled in. `held` names the areas
/// of the specs the guide is printed for, where it knows them; an area it lacks is flagged.
/// `setups` names each spec in reach by its path, with the spec where it reads.
pub fn method(
    ways: &Ways,
    held: Option<&BTreeSet<AreaCode>>,
    setups: &[(String, Option<&Spec>)],
) -> String {
    let origin = match ways.source {
        Source::Configured => format!(
            "This repository sets `[guide] disagree = \"{}\"` in `spottor.toml`.",
            ways.spec.as_str()
        ),
        Source::Default => format!(
            "No configuration sets the way to disagree, so it is `{}`, the default. Set `[guide] disagree = \"direct\"` or `\"guided\"` in `spottor.toml` to choose.",
            ways.spec.as_str()
        ),
    };
    let mut filled = format!("{}\n{origin}", ways.spec.text().trim_end());
    if !ways.areas.is_empty() {
        filled.push_str(&areas_of(ways, held));
    }
    Topic::Method
        .text()
        .replace(DISAGREE_MARK, &filled)
        .replace(SETUP_MARK, &setups_of(setups))
}

/// The part of the method guide on how the owner asks to work in each spec: the working mode
/// and the ceiling in force in the spec, and in each scope that holds values of its own, with the
/// working mode a ceiling caps where it caps one; the ceiling of context where one is set.
fn setups_of(setups: &[(String, Option<&Spec>)]) -> String {
    if setups.is_empty() {
        return "No spec is in reach of where this runs, so no setup is shown. Run `spottor guide` inside a spec, or name one with `--spec DIR`.".to_owned();
    }
    let mut out = Vec::new();
    for (shown, spec) in setups {
        let Some(spec) = spec else {
            out.push(format!(
                "The spec in `{shown}` does not read, so its setup is not shown; `spottor check` says why."
            ));
            continue;
        };
        let mut lines = vec![format!("The spec in `{shown}`:\n")];
        let all = in_force(spec);
        for (scope, f) in &all {
            if holds_its_own(&all, scope) {
                let capped = if f.caps() {
                    format!(" (`{}` capped by the ceiling)", f.set)
                } else {
                    String::new()
                };
                lines.push(format!(
                    "- {scope}: work at `{}`{capped}, ceiling `{}`",
                    f.work,
                    f.ceiling.as_str()
                ));
            }
        }
        let autonomy = &spec.file.autonomy;
        let context = std::iter::once(None)
            .chain(spec.areas.keys().map(Some))
            .filter_map(|a| {
                let area = a.and_then(|c| spec.areas.get(c)).map(|e| &e.area.autonomy);
                let set = match area {
                    Some(x) => x.context.ceiling.is_some(),
                    None => a.is_none() && autonomy.context.ceiling.is_some(),
                };
                set.then(|| (a, autonomy.resolve_context(area).ceiling))
            });
        for (area, ceiling) in context {
            let scope = Scope { area, kind: None };
            lines.push(format!(
                "- context in {scope}: ceiling `{}`",
                ceiling.as_str()
            ));
        }
        lines.extend(policies_of(spec));
        lines.extend(checkins_of(spec));
        out.push(lines.join("\n"));
    }
    out.join("\n\n")
}

/// One line for each risk policy of a spec: what it asks, and the areas it reaches.
fn policies_of(spec: &Spec) -> Vec<String> {
    spec.file
        .policies
        .iter()
        .map(|(level, p)| {
            let word = crate::view::text::risk(*level);
            let areas: Vec<String> = spec
                .areas
                .iter()
                .filter(|(_, e)| e.area.risk == *level)
                .map(|(c, _)| c.to_string())
                .collect();
            let reach = if areas.is_empty() {
                format!("requirements of risk {word}")
            } else {
                format!("areas {} and requirements of risk {word}", areas.join(", "))
            };
            format!(
                "- policy of risk `{word}` ({reach}): {}",
                p.clauses().join("; ")
            )
        })
        .collect()
}

/// The line on the check-ins of a spec: the areas they cover and why, when one is due and what
/// due does; or, where they are off, that a policy asking for them changes nothing.
fn checkins_of(spec: &Spec) -> Option<String> {
    let Some(set) = &spec.file.checkins else {
        let asking = spec.file.policies.values().any(|p| p.checkins);
        return asking.then(|| {
            "- check-ins: off, so the policies that ask for them change nothing (`amend spec --checkins-due-after N` turns them on)".to_owned()
        });
    };
    let areas: Vec<String> = crate::auto::checkin::covered_areas(spec)
        .into_iter()
        .map(|(code, why)| match (why.named, why.by_policy) {
            (true, true) => format!("{code} (named, and by its policy)"),
            (false, true) => format!("{code} (by its policy)"),
            _ => code.to_string(),
        })
        .collect();
    let areas = if areas.is_empty() {
        "no area yet".to_owned()
    } else {
        format!("areas {}", areas.join(", "))
    };
    Some(format!(
        "- check-ins cover {areas}; an area is due one at {} items covered by none at their revision, and due does `{}`",
        set.due_after, set.due
    ))
}

/// The part of the method guide on the areas that set their own way to disagree.
fn areas_of(ways: &Ways, held: Option<&BTreeSet<AreaCode>>) -> String {
    let mut out = String::from(
        "\n\n### Areas with their own way\n\nThese areas override it in `[guide.areas]`. On an item of one of them, disagree in the area's way:\n\n",
    );
    for (code, way) in &ways.areas {
        let lacking = match held {
            Some(h) if !h.contains(code) => " (no such area in this spec)",
            _ => "",
        };
        out.push_str(&format!("- {code}: {}{lacking}\n", way.as_str()));
    }
    for way in [Disagree::Direct, Disagree::Guided] {
        let codes: Vec<&str> = ways
            .areas
            .iter()
            .filter(|(_, w)| **w == way)
            .map(|(c, _)| c.as_str())
            .collect();
        if way != ways.spec && !codes.is_empty() {
            out.push_str(&format!(
                "\n#### {}: {}\n\n{}\n",
                way.as_str(),
                codes.join(", "),
                way.text().trim_end()
            ));
        }
    }
    out.trim_end().to_owned()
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
