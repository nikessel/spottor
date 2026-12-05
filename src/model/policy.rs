//! Risk policies: what a spec asks of the items at each level of risk. A level the spec sets no
//! policy for changes nothing; a policy may set a ceiling, a working mode, stricter lint levels,
//! the evidence a decision needs, check-ins and a review interval. A policy only adds limits: its
//! lint levels are warn or deny, never allow, so no policy lowers a level.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::grade::Confidence;
use super::history::{Rung, WorkMode};
use super::id::ItemId;
use super::kinds::Risk;
use super::setup::Wait;
use super::spec::Spec;
use crate::diag::{Code, Group, Level};

/// The policy of each level of risk the spec sets one for.
pub type Policies = BTreeMap<Risk, Policy>;

/// What a code, a name or a group of diagnostics in a policy's lints names, as `[lints]` keys do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LintKey {
    /// One code.
    Code(Code),
    /// A group of codes.
    Group(Group),
}

impl LintKey {
    /// The name it is written with: a code's name, or a group's.
    pub fn name(self) -> &'static str {
        match self {
            LintKey::Code(c) => c.name(),
            LintKey::Group(g) => g.name(),
        }
    }

    /// Whether it names `code`, by itself or by a group of it.
    pub fn names(self, code: Code) -> bool {
        match self {
            LintKey::Code(c) => c == code,
            LintKey::Group(g) => code.groups().contains(&g),
        }
    }
}

impl PartialOrd for LintKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LintKey {
    /// By name, so a policy's lints are written in the order a reader looks for them.
    fn cmp(&self, other: &Self) -> Ordering {
        self.name().cmp(other.name())
    }
}

/// Why a text names no diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is no diagnostic code, name or group")]
pub struct LintKeyError(String);

impl FromStr for LintKey {
    type Err = LintKeyError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Code::find(s)
            .map(LintKey::Code)
            .or_else(|| {
                Group::ALL
                    .iter()
                    .find(|g| g.name() == s)
                    .map(|g| LintKey::Group(*g))
            })
            .ok_or_else(|| LintKeyError(s.to_owned()))
    }
}

impl fmt::Display for LintKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl Serialize for LintKey {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for LintKey {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// A level a policy may raise a diagnostic to: there is no `allow`, so no policy lowers one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Raised {
    /// A warning.
    Warn,
    /// An error.
    Deny,
}

impl Raised {
    /// The level it raises to.
    pub fn level(self) -> Level {
        match self {
            Raised::Warn => Level::Warn,
            Raised::Deny => Level::Deny,
        }
    }

    /// The word as written.
    pub fn as_str(self) -> &'static str {
        match self {
            Raised::Warn => "warn",
            Raised::Deny => "deny",
        }
    }
}

/// Why a text is no raised level.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is no level a policy may set: warn or deny (a policy never lowers a level)")]
pub struct RaisedError(String);

impl FromStr for Raised {
    type Err = RaisedError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "warn" => Ok(Raised::Warn),
            "deny" => Ok(Raised::Deny),
            _ => Err(RaisedError(s.to_owned())),
        }
    }
}

/// What a decision under the policy rests on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    /// The least confidence of an assumption or a report a decision may rest on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grounds: Option<Confidence>,
    /// Whether the owner takes every decision: none may be taken on their behalf.
    #[serde(default, skip_serializing_if = "is_false")]
    pub owner_decides: bool,
    /// Whether a decision needs every level of its context.
    #[serde(default, skip_serializing_if = "is_false")]
    pub full_context: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes a reference
fn is_false(b: &bool) -> bool {
    !*b
}

impl Evidence {
    /// Whether it asks for nothing.
    pub fn is_empty(&self) -> bool {
        *self == Evidence::default()
    }
}

/// What a level of risk asks of the items it reaches. Every field is optional; one that is unset
/// asks nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    /// The highest rung a write may take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<Rung>,
    /// The working mode: where it is stricter than the setup's, it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<WorkMode>,
    /// Diagnostics raised to a stricter level, by code, name or group.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lints: BTreeMap<LintKey, Raised>,
    /// What a decision rests on.
    #[serde(default, skip_serializing_if = "Evidence::is_empty")]
    pub evidence: Evidence,
    /// Whether check-ins cover the items.
    #[serde(default, skip_serializing_if = "is_false")]
    pub checkins: bool,
    /// How long an item may go without a review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_every: Option<Wait>,
    /// Who answers the review a release starts; unset, anyone may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_review: Option<ReleaseReviewer>,
}

/// Who answers the review a release starts of the items a policy reaches, from the least strict.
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
pub enum ReleaseReviewer {
    /// No review asks about them.
    None,
    /// Anyone may answer, the agent too: the review can be automated.
    Agent,
    /// The owner answers: an answer at a mode the owner did not answer is refused.
    Owner,
}

impl ReleaseReviewer {
    /// The word for it.
    pub fn as_str(self) -> &'static str {
        match self {
            ReleaseReviewer::None => "none",
            ReleaseReviewer::Agent => "agent",
            ReleaseReviewer::Owner => "owner",
        }
    }
}

impl fmt::Display for ReleaseReviewer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A wait in days, to compare two.
pub fn days(w: Wait) -> u64 {
    match w {
        Wait::Days(n) => u64::from(n),
        Wait::Weeks(n) => u64::from(n) * 7,
    }
}

fn stricter<T: Ord>(a: Option<T>, b: Option<T>) -> Option<T> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

impl Policy {
    /// Whether it asks nothing.
    pub fn is_empty(&self) -> bool {
        *self == Policy::default()
    }

    /// The strictest of two policies, field by field: the lower ceiling and working mode, the
    /// higher lint level and confidence, every flag either sets, the shorter interval.
    pub fn strictest(mut self, other: &Policy) -> Policy {
        self.ceiling = stricter(self.ceiling, other.ceiling);
        self.work = stricter(self.work, other.work);
        for (k, r) in &other.lints {
            let mine = self.lints.entry(*k).or_insert(*r);
            *mine = (*mine).max(*r);
        }
        let (e, o) = (&mut self.evidence, &other.evidence);
        e.grounds = e.grounds.max(o.grounds);
        e.owner_decides |= o.owner_decides;
        e.full_context |= o.full_context;
        self.checkins |= other.checkins;
        self.review_every = match (self.review_every, other.review_every) {
            (Some(a), Some(b)) => Some(if days(b) < days(a) { b } else { a }),
            (a, b) => a.or(b),
        };
        self.release_review = self.release_review.max(other.release_review);
        self
    }

    /// Who answers the review a release starts: as set, else anyone.
    pub fn release_reviewer(&self) -> ReleaseReviewer {
        self.release_review.unwrap_or(ReleaseReviewer::Agent)
    }

    /// The level its lints raise `code` to, if they raise it: the highest of the entries that
    /// name it, by itself or by a group.
    pub fn raise(&self, code: Code) -> Option<Level> {
        self.lints
            .iter()
            .filter(|(k, _)| k.names(code))
            .map(|(_, r)| r.level())
            .max()
    }

    /// The policy in words, one clause per field it sets.
    pub fn clauses(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(c) = self.ceiling {
            out.push(format!("ceiling `{}`", c.as_str()));
        }
        if let Some(w) = self.work {
            out.push(format!("work at `{w}` at most"));
        }
        if !self.lints.is_empty() {
            let lints: Vec<String> = self
                .lints
                .iter()
                .map(|(k, r)| format!("`{k}` {}", r.as_str()))
                .collect();
            out.push(format!("lints {}", lints.join(", ")));
        }
        if let Some(g) = self.evidence.grounds {
            out.push(format!(
                "decisions rest on grounds of confidence `{}` or more",
                g.as_str()
            ));
        }
        if self.evidence.owner_decides {
            out.push("no decision taken on the owner's behalf".to_owned());
        }
        if self.evidence.full_context {
            out.push("decisions hold every level of context".to_owned());
        }
        if self.checkins {
            out.push("check-ins cover it".to_owned());
        }
        if let Some(w) = self.review_every {
            out.push(format!("a review every {w}"));
        }
        match self.release_review {
            Some(ReleaseReviewer::None) => out.push("no release review".to_owned()),
            Some(r) => out.push(format!("release reviews answered by the {r}")),
            None => {}
        }
        out
    }
}

/// The levels of risk whose policy reaches an item: its area's risk, and a requirement's own risk.
/// An item outside any area is reached by none.
pub fn levels_of(spec: &Spec, id: &ItemId) -> Vec<Risk> {
    let mut out = Vec::new();
    if let Some(e) = id.area().and_then(|a| spec.areas.get(a)) {
        out.push(e.area.risk);
    }
    if let ItemId::Requirement(r) = id
        && let Some(r) = spec.requirements.get(r)
        && !out.contains(&r.risk)
    {
        out.push(r.risk);
    }
    out
}

/// The policy that reaches an item: the strictest of those of its levels of risk, field by field
/// (empty where the spec sets none for them).
pub fn reaching(spec: &Spec, id: &ItemId) -> Policy {
    levels_of(spec, id)
        .iter()
        .filter_map(|r| spec.file.policies.get(r))
        .fold(Policy::default(), Policy::strictest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lint_key_reads_a_code_a_name_or_a_group_and_is_written_by_name() {
        let k: LintKey = "C008".parse().unwrap();
        assert_eq!(k, LintKey::Code(Code::RequirementNotBuilt));
        assert_eq!(k.to_string(), "requirement-not-built");
        let g: LintKey = "review".parse().unwrap();
        assert!(g.names(Code::DueForReview));
        assert!(!g.names(Code::RequirementNotBuilt));
        assert!("nope".parse::<LintKey>().is_err());
    }

    #[test]
    fn a_policy_never_lowers_a_level() {
        assert!(serde_json::from_str::<Policy>(r#"{"lints": {"C008": "allow"}}"#).is_err());
        let p: Policy = serde_json::from_str(r#"{"lints": {"C008": "deny"}}"#).unwrap();
        assert_eq!(p.raise(Code::RequirementNotBuilt), Some(Level::Deny));
        assert_eq!(p.raise(Code::DueForReview), None);
    }

    #[test]
    fn two_policies_meet_in_the_strictest_of_each_field() {
        let a: Policy = serde_json::from_str(
            r#"{"ceiling": "recommend", "lints": {"anchor": "warn"}, "evidence": {"grounds": "low"}, "review_every": "8w"}"#,
        )
        .unwrap();
        let b: Policy = serde_json::from_str(
            r#"{"ceiling": "options", "work": "options:owner_first", "lints": {"anchor": "deny"}, "evidence": {"grounds": "high", "owner_decides": true}, "review_every": "30d"}"#,
        )
        .unwrap();
        let s = a.strictest(&b);
        assert_eq!(s.ceiling, Some(Rung::Options));
        assert_eq!(s.work, Some("options:owner_first".parse().unwrap()));
        assert_eq!(s.raise(Code::AnchorDrift), Some(Level::Deny));
        assert_eq!(s.evidence.grounds, Some(Confidence::High));
        assert!(s.evidence.owner_decides);
        assert_eq!(s.review_every, Some(Wait::Days(30)));
    }
}
