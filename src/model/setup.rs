//! `spec.json` and `area.json`: settings, conditions, shared reasons, events and the autonomy setup.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ItemKind;
use super::history::{Mode, Rung, WriteRecord};
use super::id::{AreaCode, DimensionId};
use super::kinds::Risk;
use super::point::{Deferral, NamedEvents};

/// The format version this build writes and reads.
pub const FORMAT_VERSION: FormatVersion = FormatVersion { major: 1, minor: 0 };

/// A format version, `MAJOR.MINOR`: a newer minor only adds what an older build can skip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FormatVersion {
    /// Bumped when an older build can no longer read the files.
    pub major: u32,
    /// Bumped when the files only gain what an older build can skip.
    pub minor: u32,
}

/// Why a text is not a format version.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a format version: MAJOR.MINOR, as `1.0`")]
pub struct FormatVersionError(String);

impl FromStr for FormatVersion {
    type Err = FormatVersionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || FormatVersionError(s.to_owned());
        let (a, b) = s.split_once('.').ok_or_else(err)?;
        Ok(FormatVersion {
            major: a.parse().map_err(|_| err())?,
            minor: b.parse().map_err(|_| err())?,
        })
    }
}

impl fmt::Display for FormatVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl Serialize for FormatVersion {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for FormatVersion {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// How this build stands to a spec's format version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compatibility {
    /// This build's version or older: read and write.
    Same,
    /// A newer minor of this build's major: read, but never write (fields may be unknown).
    NewerMinor,
    /// A newer major: refuse to read.
    NewerMajor,
}

impl FormatVersion {
    /// How this build stands to `self`.
    pub fn compatibility(self) -> Compatibility {
        if self.major > FORMAT_VERSION.major {
            Compatibility::NewerMajor
        } else if self.major == FORMAT_VERSION.major && self.minor > FORMAT_VERSION.minor {
            Compatibility::NewerMinor
        } else {
            Compatibility::Same
        }
    }
}

/// The version record of a spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatRecord {
    /// The format version the files are written in.
    pub version: FormatVersion,
}

/// A wait, in days or weeks, written `10d` or `4w`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// Days.
    Days(u32),
    /// Weeks.
    Weeks(u32),
}

/// Why a wait does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a wait: a number then d or w, as `10d` or `4w`")]
pub struct WaitError(String);

impl FromStr for Wait {
    type Err = WaitError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || WaitError(s.to_owned());
        let (n, unit) = s.split_at(s.char_indices().last().map_or(0, |(i, _)| i));
        let n: u32 = n.parse().map_err(|_| err())?;
        match unit {
            "d" => Ok(Wait::Days(n)),
            "w" => Ok(Wait::Weeks(n)),
            _ => Err(err()),
        }
    }
}

impl fmt::Display for Wait {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Wait::Days(n) => write!(f, "{n}d"),
            Wait::Weeks(n) => write!(f, "{n}w"),
        }
    }
}

impl Serialize for Wait {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Wait {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// Spec-wide settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// The most words a statement may have.
    pub word_limit: u32,
    /// The default wait before a proposed item comes back.
    pub wait: Wait,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            word_limit: 25,
            wait: Wait::Weeks(4),
        }
    }
}

/// What the spec's statements may name as their subject.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subjects {
    /// The product's proper name.
    pub product: String,
    /// Systems the statements may name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub systems: Vec<String>,
}

/// The key of a shared reason, cited as `@key`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReasonKey(pub String);

/// A reason: shared (`@key`, defined once in `spec.json`) or written out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// A shared reason.
    Shared(ReasonKey),
    /// Text.
    Text(String),
}

impl Serialize for Reason {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Reason::Shared(k) => s.collect_str(&format_args!("@{}", k.0)),
            Reason::Text(t) => s.serialize_str(t),
        }
    }
}

impl Reason {
    /// Read a reason as written: `@key` names a shared reason, anything else is the text itself.
    pub fn read(s: &str) -> Reason {
        match s.strip_prefix('@') {
            Some(k) => Reason::Shared(ReasonKey(k.to_owned())),
            None => Reason::Text(s.to_owned()),
        }
    }
}

impl<'de> Deserialize<'de> for Reason {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Reason::read(&String::deserialize(d)?))
    }
}

/// The core dimensions every spec answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoreDimension {
    /// The clock jumps.
    ClockJump,
    /// Concurrent runs.
    Contention,
    /// A busy processor.
    CpuLoad,
    /// A full disk.
    DiskFull,
    /// Malformed input.
    MalformedInput,
    /// Little memory.
    MemoryPressure,
    /// Power lost.
    PowerLoss,
    /// The process crashes.
    ProcessCrash,
}

/// The spec's answer to a core dimension.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoreAnswer {
    /// In scope, as this dimension item.
    Included(DimensionId),
    /// Out of scope, and why.
    Excluded(Reason),
}

/// An area's answer to a dimension of the checklist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// The area meets the dimension (its requirements say how).
    Applies,
    /// The area is outside it, and why.
    Excluded(Reason),
}

/// The mode a write gets where it names none. Only `autonomous`: a write a human
/// answered names what they saw and answered, which no default can know.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum DefaultMode {
    /// The agent chose; no human saw it.
    #[default]
    Autonomous,
}

impl From<DefaultMode> for Mode {
    fn from(d: DefaultMode) -> Mode {
        match d {
            DefaultMode::Autonomous => Mode::Autonomous,
        }
    }
}

/// An override of the default rung and the ceiling.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Overrides {
    /// The default mode where a write names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<DefaultMode>,
    /// The highest rung a write may take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<Rung>,
}

impl Overrides {
    /// Whether it overrides nothing.
    pub fn is_empty(&self) -> bool {
        self.default.is_none() && self.ceiling.is_none()
    }
}

/// The spec's autonomy setup: a default mode and a ceiling, each overridable per kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutonomySetup {
    /// The default mode.
    pub default: DefaultMode,
    /// The ceiling.
    pub ceiling: Rung,
    /// Per-kind overrides.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<ItemKind, Overrides>,
    /// The default and the ceiling of writes of context, apart from those of the kind (both
    /// `autonomous` when unset).
    #[serde(default, skip_serializing_if = "Overrides::is_empty")]
    pub context: Overrides,
}

/// An area's own autonomy setup, layered over the spec's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AreaAutonomy {
    /// The default mode and ceiling for the area.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<DefaultMode>,
    /// The area's ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<Rung>,
    /// Per-kind overrides in the area.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<ItemKind, Overrides>,
    /// The default and the ceiling of writes of context in the area, over the spec's.
    #[serde(default, skip_serializing_if = "Overrides::is_empty")]
    pub context: Overrides,
}

impl AreaAutonomy {
    fn is_empty(&self) -> bool {
        self.default.is_none()
            && self.ceiling.is_none()
            && self.kinds.is_empty()
            && self.context.is_empty()
    }
}

/// The mode a write gets where it names none, and the ceiling it must stay under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The default mode: the most specific layer that sets one.
    pub default: Mode,
    /// The ceiling: the strictest layer.
    pub ceiling: Rung,
}

impl AutonomySetup {
    /// Resolve for a kind, in an area or spec-wide. Most specific default wins; strictest ceiling holds.
    pub fn resolve(&self, kind: Option<ItemKind>, area: Option<&AreaAutonomy>) -> Resolved {
        let spec_kind = kind.and_then(|k| self.kinds.get(&k));
        let area_kind = area.zip(kind).and_then(|(a, k)| a.kinds.get(&k));
        let layers: [Option<&Overrides>; 2] = [spec_kind, area_kind];
        let mut default = self.default;
        let mut ceiling = self.ceiling;
        if let Some(d) = spec_kind.and_then(|o| o.default) {
            default = d;
        }
        if let Some(a) = area {
            if let Some(d) = a.default {
                default = d;
            }
            if let Some(c) = a.ceiling {
                ceiling = ceiling.min(c);
            }
        }
        if let Some(d) = area_kind.and_then(|o| o.default) {
            default = d;
        }
        for c in layers.into_iter().flatten().filter_map(|o| o.ceiling) {
            ceiling = ceiling.min(c);
        }
        Resolved {
            default: default.into(),
            ceiling,
        }
    }

    /// Resolve for a write of context, in an area or spec-wide: the area's entry for context, else
    /// the spec's, else `autonomous`; the strictest ceiling of the two entries holds. The kind's
    /// setup and the risk binding do not reach it: context explains an item rather than deciding it.
    pub fn resolve_context(&self, area: Option<&AreaAutonomy>) -> Resolved {
        let area = area.map(|a| &a.context);
        let default = area
            .and_then(|a| a.default)
            .or(self.context.default)
            .unwrap_or_default();
        let ceiling = [self.context.ceiling, area.and_then(|a| a.ceiling)]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(Rung::Autonomous);
        Resolved {
            default: default.into(),
            ceiling,
        }
    }
}

/// What a failure of the product costs, as the spec states it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Criticality {
    /// The level.
    pub level: Risk,
    /// One sentence on what a failure costs.
    pub cost: String,
}

/// `spec.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecFile {
    /// The version record, first so it is read before anything else.
    pub format: FormatRecord,
    /// The spec's title.
    pub title: String,
    /// Settings.
    pub settings: Settings,
    /// Subjects of statements.
    pub subjects: Subjects,
    /// Answers to the core dimensions.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dimensions: BTreeMap<CoreDimension, CoreAnswer>,
    /// Shared reasons, cited as `@key`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reasons: BTreeMap<ReasonKey, String>,
    /// Named events, fired by hand.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub events: NamedEvents,
    /// The autonomy setup.
    pub autonomy: AutonomySetup,
    /// The ceiling each item risk allows.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub risk_binding: BTreeMap<Risk, Rung>,
    /// What a failure costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criticality: Option<Criticality>,
    /// Writes to the setup.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub writes: Vec<WriteRecord>,
}

impl SpecFile {
    /// The text of a reason: as written, or the shared reason its key names; `None` when the spec
    /// holds no shared reason of that key.
    pub fn reason_text<'a>(&'a self, r: &'a Reason) -> Option<&'a str> {
        match r {
            Reason::Text(t) => Some(t),
            Reason::Shared(k) => self.reasons.get(k).map(String::as_str),
        }
    }
}

/// `areas/CODE/area.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    /// Its name.
    pub name: String,
    /// What it holds.
    pub purpose: String,
    /// The areas its items may cite.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub may_depend_on: BTreeSet<AreaCode>,
    /// Systems its requirements may name besides the spec's, written as in `spec.json`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<String>,
    /// Risk relative to the spec.
    pub risk: Risk,
    /// The area's autonomy setup.
    #[serde(default, skip_serializing_if = "AreaAutonomy::is_empty")]
    pub autonomy: AreaAutonomy,
    /// The dimension checklist.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub conditions: BTreeMap<DimensionId, Condition>,
    /// Deferrals of the area as a whole.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deferrals: Vec<Deferral>,
    /// Writes to the area's setup.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub writes: Vec<WriteRecord>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strictest_ceiling_and_the_nearest_default_hold() {
        let mut spec = AutonomySetup {
            default: DefaultMode::Autonomous,
            ceiling: Rung::Autonomous,
            kinds: BTreeMap::new(),
            context: Default::default(),
        };
        spec.kinds.insert(
            ItemKind::Decision,
            Overrides {
                default: None,
                ceiling: Some(Rung::Recommend),
            },
        );
        let area = AreaAutonomy {
            default: Some(DefaultMode::Autonomous),
            ceiling: Some(Rung::Autonomous),
            kinds: BTreeMap::new(),
            context: Default::default(),
        };
        let r = spec.resolve(Some(ItemKind::Decision), Some(&area));
        assert_eq!(r.ceiling, Rung::Recommend);
        assert_eq!(r.default, Mode::Autonomous);
        let r = spec.resolve(Some(ItemKind::Need), None);
        assert_eq!((r.default, r.ceiling), (Mode::Autonomous, Rung::Autonomous));
    }

    #[test]
    fn a_default_mode_can_only_be_autonomous() {
        let read = |d: &str| {
            serde_json::from_str::<AutonomySetup>(&format!(
                r#"{{"default": "{d}", "ceiling": "autonomous"}}"#
            ))
        };
        assert_eq!(read("autonomous").unwrap().default, DefaultMode::Autonomous);
        for other in [
            "recommend:agent_first:took",
            "delegated",
            "unknown:x",
            "facts_only",
        ] {
            assert!(read(other).is_err(), "{other}");
        }
    }

    #[test]
    fn waits_read_in_days_or_weeks_and_anything_else_is_an_error() {
        assert_eq!("5d".parse::<Wait>().unwrap(), Wait::Days(5));
        assert_eq!("2w".parse::<Wait>().unwrap(), Wait::Weeks(2));
        for bad in ["5", "d", "5m", "5é", "é", ""] {
            assert!(bad.parse::<Wait>().is_err(), "{bad}");
        }
    }
}
