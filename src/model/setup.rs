//! `spec.json` and `area.json`: settings, conditions, shared reasons, events and the autonomy setup.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ItemKind;
use super::history::{Rung, WorkMode, WriteRecord};
use super::id::{AreaCode, DimensionId};
use super::kinds::Risk;
use super::point::{Deferral, NamedEvents};
use super::policy::Policies;

/// The format version this build writes and reads.
pub const FORMAT_VERSION: FormatVersion = FormatVersion(semver::Version::new(0, 2, 0));

/// The first format version with a guard that holds anchors (a guard written as an object).
pub const GUARD_ANCHORS: FormatVersion = FormatVersion(semver::Version::new(0, 2, 0));

/// The oldest format version that holds everything in a spec: a write raises the spec's
/// recorded version to it, and never lowers it, so a build too old for what was written refuses
/// the spec instead of misreading it.
pub fn format_needed(spec: &crate::model::Spec) -> FormatVersion {
    let anchored_guard = spec
        .non_goals
        .values()
        .flat_map(|n| &n.guards)
        .any(|g| !g.enforcer.is_empty());
    if anchored_guard {
        GUARD_ANCHORS
    } else {
        FormatVersion(semver::Version::new(0, 1, 0))
    }
}

/// A format version: a semantic version of any form, pre-release and build parts included.
///
/// A build reads a newer version only within its own caret range, as cargo matches a dependency:
/// the numbers up to and including the first that is not zero stay the same. So a change older
/// builds cannot read moves that number (`0.1.0` to `0.2.0`), and one that only adds what an
/// older build can skip moves a later one (`0.1.0` to `0.1.1`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FormatVersion(semver::Version);

impl FormatVersion {
    /// The numbers up to and including the first that is not zero, the rest as zero: two
    /// versions with the same key are in one caret range.
    fn caret_key(&self) -> (u64, u64, u64) {
        let v = &self.0;
        match (v.major, v.minor) {
            (0, 0) => (0, 0, v.patch),
            (0, minor) => (0, minor, 0),
            (major, _) => (major, 0, 0),
        }
    }

    /// The caret range of this version, as `0.1.x` or `1.x.x`: the versions a build of it reads.
    pub fn caret_range(&self) -> String {
        match self.caret_key() {
            (0, 0, patch) => format!("0.0.{patch}"),
            (0, minor, _) => format!("0.{minor}.x"),
            (major, _, _) => format!("{major}.x.x"),
        }
    }
}

/// Why a text is not a format version.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a format version: a semantic version, as `0.1.0`")]
pub struct FormatVersionError(String);

impl FromStr for FormatVersion {
    type Err = FormatVersionError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        semver::Version::parse(s)
            .map(FormatVersion)
            .map_err(|_| FormatVersionError(s.to_owned()))
    }
}

impl fmt::Display for FormatVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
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

/// How a build stands to a spec's format version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compatibility {
    /// The build's version or older: read and write.
    Same,
    /// Newer, within the build's caret range: read, but never write (fields may be unknown).
    NewerInRange,
    /// Newer, outside the build's caret range: refuse to read.
    NewerOutOfRange,
}

impl FormatVersion {
    /// How this build stands to `self`.
    pub fn compatibility(&self) -> Compatibility {
        self.compatibility_with(&FORMAT_VERSION)
    }

    /// How a build that writes `build` stands to `self`. Build parts do not count; a
    /// pre-release is older than its release, as semantic versions order them.
    pub fn compatibility_with(&self, build: &FormatVersion) -> Compatibility {
        if self.0.cmp_precedence(&build.0).is_le() {
            Compatibility::Same
        } else if self.caret_key() == build.caret_key() {
            Compatibility::NewerInRange
        } else {
            Compatibility::NewerOutOfRange
        }
    }
}

/// The version record of a spec.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

/// The key of a shared reason, cited as `@key`: lower-case words joined by `-` or `_`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ReasonKey(String);

/// Why a reason key does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a reason key: words of lower-case letters and digits joined by single `-` or `_`, as `no-files`"
)]
pub struct ReasonKeyError(String);

impl ReasonKey {
    /// Parse a key.
    ///
    /// # Errors
    ///
    /// Fails when the key is not words of lower-case letters and digits joined by single `-` or
    /// `_`.
    pub fn parse(s: &str) -> Result<ReasonKey, ReasonKeyError> {
        if crate::model::text::is_key(s, &['-', '_']) {
            Ok(ReasonKey(s.to_owned()))
        } else {
            Err(ReasonKeyError(s.to_owned()))
        }
    }

    /// The key as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ReasonKey {
    type Error = ReasonKeyError;
    fn try_from(s: String) -> Result<Self, ReasonKeyError> {
        ReasonKey::parse(&s)
    }
}

impl From<ReasonKey> for String {
    fn from(k: ReasonKey) -> String {
        k.0
    }
}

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
            Reason::Shared(k) => s.collect_str(&format_args!("@{}", k.as_str())),
            Reason::Text(t) => s.serialize_str(t),
        }
    }
}

impl Reason {
    /// Read a reason as written: `@key` names a shared reason, anything else is the text itself.
    ///
    /// # Errors
    ///
    /// Fails when the text starts with `@` and the rest is not a reason key.
    pub fn read(s: &str) -> Result<Reason, ReasonKeyError> {
        match s.strip_prefix('@') {
            Some(k) => ReasonKey::parse(k).map(Reason::Shared),
            None => Ok(Reason::Text(s.to_owned())),
        }
    }
}

impl<'de> Deserialize<'de> for Reason {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Reason::read(&String::deserialize(d)?).map_err(serde::de::Error::custom)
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

/// A ceiling and a working mode, each optional, for a kind in the spec or in an area.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layer {
    /// The highest rung a write may take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<Rung>,
    /// How the agent works below the ceiling: an instruction to the agent, never written into a
    /// record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<WorkMode>,
}

/// The setup of writes of context: a ceiling only, since context explains an item rather than
/// deciding it, so the agent writes it without asking.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextSetup {
    /// The highest rung a write of context may take (`autonomous` when unset).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<Rung>,
}

impl ContextSetup {
    /// Whether it sets nothing.
    pub fn is_empty(&self) -> bool {
        self.ceiling.is_none()
    }
}

/// The spec's autonomy setup: a ceiling and a working mode, each of which a kind may change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutonomySetup {
    /// The ceiling.
    pub ceiling: Rung,
    /// The working mode.
    pub work: WorkMode,
    /// Per-kind layers.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<ItemKind, Layer>,
    /// The ceiling of writes of context, apart from that of the kind.
    #[serde(default, skip_serializing_if = "ContextSetup::is_empty")]
    pub context: ContextSetup,
}

/// An area's own autonomy setup, layered over the spec's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AreaAutonomy {
    /// The area's ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling: Option<Rung>,
    /// The area's working mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<WorkMode>,
    /// Per-kind layers in the area.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<ItemKind, Layer>,
    /// The ceiling of writes of context in the area, over the spec's.
    #[serde(default, skip_serializing_if = "ContextSetup::is_empty")]
    pub context: ContextSetup,
}

impl AreaAutonomy {
    fn is_empty(&self) -> bool {
        self.ceiling.is_none()
            && self.work.is_none()
            && self.kinds.is_empty()
            && self.context.is_empty()
    }
}

/// The ceiling a write must stay under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The ceiling: the strictest layer.
    pub ceiling: Rung,
}

impl AutonomySetup {
    /// Resolve for a kind, in an area or spec-wide: the strictest ceiling holds.
    pub fn resolve(&self, kind: Option<ItemKind>, area: Option<&AreaAutonomy>) -> Resolved {
        let spec_kind = kind.and_then(|k| self.kinds.get(&k));
        let area_kind = area.zip(kind).and_then(|(a, k)| a.kinds.get(&k));
        let ceiling = [
            spec_kind.and_then(|l| l.ceiling),
            area.and_then(|a| a.ceiling),
            area_kind.and_then(|l| l.ceiling),
        ]
        .into_iter()
        .flatten()
        .fold(self.ceiling, Rung::min);
        Resolved { ceiling }
    }

    /// Resolve for a write of context, in an area or spec-wide: the strictest ceiling of the
    /// entries for context holds, else `autonomous`. The kind's setup and the risk policies do not
    /// reach it: context explains an item rather than deciding it.
    pub fn resolve_context(&self, area: Option<&AreaAutonomy>) -> Resolved {
        let ceiling = [self.context.ceiling, area.and_then(|a| a.context.ceiling)]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(Rung::Autonomous);
        Resolved { ceiling }
    }

    /// The working mode for a kind, in an area or spec-wide: the most specific layer that sets
    /// one holds (the area's kind, the area, the spec's kind, the spec).
    pub fn resolve_work(&self, kind: Option<ItemKind>, area: Option<&AreaAutonomy>) -> WorkMode {
        let area_kind = area
            .zip(kind)
            .and_then(|(a, k)| a.kinds.get(&k))
            .and_then(|l| l.work);
        let spec_kind = kind.and_then(|k| self.kinds.get(&k)).and_then(|l| l.work);
        area_kind
            .or(area.and_then(|a| a.work))
            .or(spec_kind)
            .unwrap_or(self.work)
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
    /// The policy of each level of risk the spec sets one for; a level with none changes nothing.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub policies: Policies,
    /// The check-ins: the areas they cover, when one is due and what due does; absent, off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkins: Option<super::checkins::Checkins>,
    /// The releases done and planned; absent, none.
    #[serde(default, skip_serializing_if = "super::release::Releases::is_empty")]
    pub releases: super::release::Releases,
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
    fn a_reason_starting_with_at_names_a_key_and_any_other_is_text() {
        assert_eq!(
            Reason::read("@no-files"),
            Ok(Reason::Shared(ReasonKey::parse("no-files").unwrap()))
        );
        assert_eq!(
            Reason::read("It reads no files."),
            Ok(Reason::Text("It reads no files.".to_owned()))
        );
        assert!(Reason::read("@No files").is_err());
    }

    #[test]
    fn the_strictest_ceiling_holds() {
        let mut spec = AutonomySetup {
            ceiling: Rung::Autonomous,
            work: WorkMode::Autonomous,
            kinds: BTreeMap::new(),
            context: Default::default(),
        };
        spec.kinds.insert(
            ItemKind::Decision,
            Layer {
                ceiling: Some(Rung::Recommend),
                work: None,
            },
        );
        let area = AreaAutonomy {
            ceiling: Some(Rung::Autonomous),
            ..Default::default()
        };
        let r = spec.resolve(Some(ItemKind::Decision), Some(&area));
        assert_eq!(r.ceiling, Rung::Recommend);
        let r = spec.resolve(Some(ItemKind::Need), None);
        assert_eq!(r.ceiling, Rung::Autonomous);
        let area = AreaAutonomy {
            ceiling: Some(Rung::Options),
            ..Default::default()
        };
        let r = spec.resolve(Some(ItemKind::Decision), Some(&area));
        assert_eq!(r.ceiling, Rung::Options);
    }

    #[test]
    fn a_format_version_is_any_semantic_version() {
        assert_eq!("0.2.0".parse::<FormatVersion>().unwrap(), FORMAT_VERSION);
        for good in ["0.1.3", "0.1.0-rc.1", "1.0.0+build.5", "2.3.4-alpha.1+b"] {
            assert_eq!(good.parse::<FormatVersion>().unwrap().to_string(), good);
        }
        for bad in ["1.0", "1", "v1.0.0", "x", ""] {
            assert!(bad.parse::<FormatVersion>().is_err(), "{bad}");
        }
    }

    #[test]
    fn a_build_reads_a_newer_format_only_within_its_caret_range() {
        use Compatibility::{NewerInRange, NewerOutOfRange, Same};
        let v = |s: &str| s.parse::<FormatVersion>().unwrap();
        let cases = [
            ("0.1.0", "0.1.0", Same),
            ("0.1.0", "0.1.0+build", Same),
            ("0.1.0", "0.1.0-rc.1", Same),
            ("0.1.0", "0.0.9", Same),
            ("0.1.0", "0.1.7", NewerInRange),
            ("0.1.0", "0.1.1-rc.1", NewerInRange),
            ("0.1.0", "0.2.0-rc.1", NewerOutOfRange),
            ("0.1.0", "0.2.0", NewerOutOfRange),
            ("0.1.0", "1.0.0", NewerOutOfRange),
            ("0.0.3", "0.0.4", NewerOutOfRange),
            ("1.0.0", "1.4.2", NewerInRange),
            ("1.0.0", "2.0.0", NewerOutOfRange),
        ];
        for (build, file, want) in cases {
            assert_eq!(
                v(file).compatibility_with(&v(build)),
                want,
                "{build} reads {file}"
            );
        }
        assert_eq!(FORMAT_VERSION.caret_range(), "0.2.x");
        // A 0.1.x build refuses a spec this build writes, rather than misread a guard.
        assert_eq!(
            FORMAT_VERSION.compatibility_with(&v("0.1.0")),
            NewerOutOfRange
        );
        assert_eq!(v("1.2.0").caret_range(), "1.x.x");
        assert_eq!(v("0.0.3").caret_range(), "0.0.3");
    }

    #[test]
    fn the_format_version_is_written_with_three_numbers() {
        let record = FormatRecord {
            version: FORMAT_VERSION,
        };
        assert_eq!(
            serde_json::to_string(&record).unwrap(),
            r#"{"version":"0.2.0"}"#
        );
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
