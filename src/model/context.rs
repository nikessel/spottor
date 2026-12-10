//! The context of an item: what it is and why, in levels of detail, with the items it refers to,
//! the reviews a person gave it, and what it explained when last written. It is no part of the
//! item's meaning, so a change to it changes no revision.

use std::fmt;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::id::ItemId;
use super::revision::Revision;
use super::spec::{ItemRef, Spec};

/// A level of detail, shallowest first. Each adds to the one before.
#[derive(
    Debug,
    Clone,
    Copy,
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
pub enum ContextLevel {
    /// What it is and why it exists, in two or three sentences.
    Summary,
    /// The terms, the problem, and what it touches.
    Overview,
    /// Scenarios, hard cases, trade-offs and shapes.
    Detail,
    /// Where it came from and when.
    Record,
}

impl ContextLevel {
    /// Every level, shallowest first.
    pub const ALL: [ContextLevel; 4] = [
        ContextLevel::Summary,
        ContextLevel::Overview,
        ContextLevel::Detail,
        ContextLevel::Record,
    ];

    /// The word as written.
    pub fn as_str(self) -> &'static str {
        match self {
            ContextLevel::Summary => "summary",
            ContextLevel::Overview => "overview",
            ContextLevel::Detail => "detail",
            ContextLevel::Record => "record",
        }
    }
}

impl fmt::Display for ContextLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A reference from a context to an item, pinned at the revision the context was written against,
/// with a sentence copied from a report where one sentence is what matters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextRef {
    /// The item referred to.
    pub item: ItemId,
    /// Its revision when the context was last written or checked.
    pub revision: Revision,
    /// Text copied from the report, which `check` holds to the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
}

/// What a person's review of an item came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum ReviewOutcome {
    /// The person agreed with the item as it was.
    Agreed,
    /// The person asked for a change.
    Changed,
}

impl ReviewOutcome {
    /// The word as written.
    pub fn as_str(self) -> &'static str {
        match self {
            ReviewOutcome::Agreed => "agreed",
            ReviewOutcome::Changed => "changed",
        }
    }
}

/// A person's review of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextReview {
    /// When.
    pub date: Date,
    /// The person.
    pub by: String,
    /// What it came to.
    pub outcome: ReviewOutcome,
    /// What was said.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// What a context explained when it was last written or checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AsOf {
    /// The item's revision.
    pub revision: Revision,
    /// A hash over the reviewed hashes of the item's anchored code, for a requirement with anchors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<Revision>,
}

/// The context of an item.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    /// What it is and why it exists.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    /// The terms, the problem, and what it touches.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub overview: String,
    /// Scenarios, hard cases, trade-offs and shapes.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    /// Where it came from and when.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub record: String,
    /// The items it refers to, each pinned.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<ContextRef>,
    /// The reviews a person gave the item, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reviews: Vec<ContextReview>,
    /// What it explained when last written or checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_of: Option<AsOf>,
}

impl Context {
    /// Whether it holds nothing.
    pub fn is_empty(&self) -> bool {
        *self == Context::default()
    }

    /// The text of a level (empty when left out).
    pub fn level(&self, level: ContextLevel) -> &str {
        match level {
            ContextLevel::Summary => &self.summary,
            ContextLevel::Overview => &self.overview,
            ContextLevel::Detail => &self.detail,
            ContextLevel::Record => &self.record,
        }
    }

    /// The text of a level, to change.
    pub fn level_mut(&mut self, level: ContextLevel) -> &mut String {
        match level {
            ContextLevel::Summary => &mut self.summary,
            ContextLevel::Overview => &mut self.overview,
            ContextLevel::Detail => &mut self.detail,
            ContextLevel::Record => &mut self.record,
        }
    }

    /// The levels that hold text, shallowest first, up to and including `upto`.
    pub fn levels(&self, upto: ContextLevel) -> impl Iterator<Item = (ContextLevel, &str)> {
        ContextLevel::ALL
            .into_iter()
            .filter(move |l| *l <= upto)
            .map(|l| (l, self.level(l)))
            .filter(|(_, t)| !t.trim().is_empty())
    }
}

/// A shape: how the data, a file, a command or code looks, as a markdown code block would hold it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shape {
    /// The level it is shown from.
    pub level: ContextLevel,
    /// The language of the code block (`json`, `toml`, `rust`, `text`).
    pub lang: String,
    /// The code.
    pub text: String,
}

/// An option of a decision or a question, argued at its best.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChoiceOption {
    /// What it is.
    pub summary: String,
    /// What it gains.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub gain: String,
    /// What it costs.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cost: String,
    /// How it looks, each shape at its level.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<Shape>,
}

impl ChoiceOption {
    /// An option with only its summary.
    pub fn summary(summary: impl Into<String>) -> ChoiceOption {
        ChoiceOption {
            summary: summary.into(),
            gain: String::new(),
            cost: String::new(),
            shapes: Vec::new(),
        }
    }
}

/// A pin of an item's anchored code: a hash over the reviewed hashes of the code records a
/// requirement names, in order, so it changes when a review records changed code. `None` for an
/// item with no anchors.
pub fn code_pin(spec: &Spec, item: ItemRef<'_>) -> Option<Revision> {
    let ItemRef::Requirement(r) = item else {
        return None;
    };
    let mut hashes: Vec<&str> = r
        .anchors
        .all()
        .filter_map(|(_, s)| spec.code.get(s))
        .map(|c| c.hash.as_str())
        .collect();
    #[cfg_attr(
        dylint_lib = "dev_lints",
        expect(
            emptiness_refused_at_runtime,
            reason = "no pin is the answer for an item with no recorded code, not a refusal of input"
        )
    )]
    if hashes.is_empty() {
        return None;
    }
    hashes.sort_unstable();
    Some(Revision::of(&serde_json::json!(hashes)))
}

/// What an item's context explains now: its revision and its anchored code.
pub fn as_of_now(spec: &Spec, item: ItemRef<'_>) -> AsOf {
    AsOf {
        revision: item.revision(),
        code: code_pin(spec, item),
    }
}

/// The words of a level of a context: fenced code blocks are left out, and so is any token with no
/// letter or digit (a dash of a list, a lone symbol).
pub fn word_count(text: &str) -> usize {
    let mut fence: Option<&str> = None;
    let mut n = 0;
    for line in text.lines() {
        let trimmed = line.trim_start();
        let marker = ["```", "~~~"].into_iter().find(|m| trimmed.starts_with(m));
        match (fence, marker) {
            (None, Some(m)) => {
                fence = Some(m);
                continue;
            }
            (Some(open), Some(m)) if open == m => {
                fence = None;
                continue;
            }
            (Some(_), _) => continue,
            (None, None) => {}
        }
        n += line
            .split_whitespace()
            .filter(|w| w.chars().any(char::is_alphanumeric))
            .count();
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_blocks_and_bare_symbols_are_not_words() {
        let text = "Two words.\n\n```json\n{\"a\": 1, \"b\": 2}\n```\n- one more — here\n";
        assert_eq!(word_count(text), 5);
        assert_eq!(word_count("~~~\nnot counted\n~~~\nthree words here"), 3);
    }

    #[test]
    fn levels_upto_skip_empty_ones() {
        let c = Context {
            summary: "S.".into(),
            detail: "D.".into(),
            ..Context::default()
        };
        let got: Vec<_> = c.levels(ContextLevel::Detail).map(|(l, _)| l).collect();
        assert_eq!(got, vec![ContextLevel::Summary, ContextLevel::Detail]);
        let got: Vec<_> = c.levels(ContextLevel::Overview).map(|(l, _)| l).collect();
        assert_eq!(got, vec![ContextLevel::Summary]);
    }
}
