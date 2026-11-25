//! The files of a toulmin 0.6.0 spec, as far as this spec uses them.
//!
//! Every type refuses fields it does not know, so a field the converter would silently drop is an
//! error instead. A variant this spec does not use is not modelled: meeting one is an error too.

use std::collections::BTreeMap;

use jiff::civil::Date;
use serde::Deserialize;
use serde_json::Value;

/// `spec.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecFile {
    pub title: String,
    pub max_words: u32,
    pub wait: String,
    #[serde(default)]
    pub profiles: Vec<String>,
    pub dimensions: BTreeMap<String, CoreAnswer>,
    #[serde(default)]
    pub reasons: BTreeMap<String, String>,
    #[serde(default)]
    pub allow: BTreeMap<String, String>,
}

/// The spec's answer to a core dimension.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CoreAnswer {
    Included(String),
    Excluded(String),
}

/// The status of a need, non-goal or dimension.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlainStatus {
    Active,
}

/// When a need is needed.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Horizon {
    Now,
}

/// `needs/NNN.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub title: String,
    pub status: PlainStatus,
    pub horizon: Horizon,
    pub statement: String,
    #[serde(default)]
    pub evidence: BTreeMap<String, String>,
    #[serde(default)]
    pub rationale: Vec<String>,
    #[serde(default)]
    pub allow: BTreeMap<String, String>,
}

/// `non-goals/NNN.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NonGoal {
    pub title: String,
    pub status: PlainStatus,
    pub statement: String,
    pub inference: String,
    pub because: String,
    pub recheck: Recheck,
}

/// A recheck on a schedule.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Recheck {
    Every { every: String, next: Date },
}

/// `dimensions/NNN.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    pub title: String,
    pub status: PlainStatus,
    pub kind: String,
    pub meaning: String,
    pub degrees: Vec<String>,
    #[serde(default)]
    pub rationale: Vec<String>,
}

/// `areas/CODE/area.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub name: String,
    pub purpose: String,
    #[serde(default)]
    pub may_depend_on: Vec<String>,
    pub conditions: BTreeMap<String, AreaCondition>,
    #[serde(default)]
    pub bounds: Option<Bounds>,
    #[serde(default)]
    pub reasons: BTreeMap<String, String>,
}

/// An area's answer to a dimension.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AreaCondition {
    Applies,
    Excluded(String),
    HandledBy(String),
}

/// An area's risk and ceilings.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bounds {
    pub risk: Option<String>,
    pub spec_ceiling: Option<String>,
    pub code_ceiling: Option<String>,
}

/// A link with the revision it was reviewed at.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refines {
    pub parent: String,
    /// The old revision: read so the file is checked whole; the converter pins anew.
    #[allow(dead_code)]
    pub revision: String,
}

/// The level of a requirement.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Level {
    System { refines: Refines },
}

/// How a requirement is enforced.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Enforcer {
    Construction { by: String },
    Test { why_not_construction: String },
}

/// A mode as 0.6.0 writes it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Mode {
    Options(String),
    Autonomous,
    Unknown { reason: String },
}

/// A planned implementation.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planned {
    pub since: Date,
    pub next: Date,
}

/// The implementation of an active requirement.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Implementation {
    Planned(Planned),
}

/// An active requirement's state.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActiveRequirement {
    pub implementation: Implementation,
}

/// The status of a requirement.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RequirementStatus {
    Active(ActiveRequirement),
}

/// `areas/CODE/requirements/NNN.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    pub title: String,
    pub status: RequirementStatus,
    pub level: Level,
    pub lock_in: String,
    pub statement: String,
    pub enforced_by: Vec<Enforcer>,
    #[serde(default)]
    pub decisions: BTreeMap<String, String>,
    #[serde(default)]
    pub terms: BTreeMap<String, String>,
    /// Per-requirement answers to dimensions: spottor keeps none.
    #[serde(default)]
    pub conditions: BTreeMap<String, Value>,
    /// Shared reasons of the area cited by `conditions`: dropped with them.
    #[allow(dead_code)]
    #[serde(default)]
    pub reasons: BTreeMap<String, String>,
    pub spec_mode: Mode,
    pub code_mode: Mode,
    #[serde(default)]
    pub rationale: Vec<String>,
}

/// When a decision was accepted.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct On {
    pub on: Date,
}

/// The status of a decision.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum DecisionStatus {
    Accepted(On),
}

/// The chosen option.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chosen {
    pub key: String,
    pub summary: String,
    pub because: String,
}

/// A rejected option.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rejected {
    pub summary: String,
    pub because: String,
}

/// `areas/CODE/decisions/NNN.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub title: String,
    pub status: DecisionStatus,
    pub lock_in: String,
    pub ruling: String,
    pub chosen: Chosen,
    #[serde(default)]
    pub rejected: BTreeMap<String, Rejected>,
    #[serde(default)]
    pub evidence: BTreeMap<String, String>,
    #[serde(default)]
    pub assumes: BTreeMap<String, String>,
    #[serde(default)]
    pub context: Vec<String>,
    #[serde(default)]
    pub allow: BTreeMap<String, String>,
}

/// The status of an assumption.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssumptionStatus {
    Held,
}

/// A recheck by a date.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByDate {
    pub date: Date,
}

/// When an assumption is checked again.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum AssumptionRecheck {
    By(ByDate),
}

/// `areas/CODE/assumptions/NNN.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assumption {
    pub title: String,
    pub status: AssumptionStatus,
    pub statement: String,
    pub likelihood: String,
    pub signpost: String,
    #[serde(default)]
    pub evidence: BTreeMap<String, String>,
    pub recheck: AssumptionRecheck,
    pub basis: Vec<String>,
}

/// An open question's wait.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Waiting {
    pub since: Date,
    pub next: Date,
}

/// The status of a question.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum QuestionStatus {
    Open(Waiting),
}

/// `areas/CODE/questions/NNN.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub title: String,
    pub status: QuestionStatus,
    pub question: String,
    #[serde(default)]
    pub context: Vec<String>,
}

/// A dictionary term. The kind is read as JSON, since 0.6.0's `system` holds a plural spottor's
/// does not.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub kind: Value,
    pub definition: String,
    pub status: Value,
}
