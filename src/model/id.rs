//! Item ids: spec-wide (`NEED-NNN`) and area-scoped (`AREA-RNNN`), one type per kind.

use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ItemKind;

/// Why a text is not an id.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdError {
    /// The text breaks the grammar of ids.
    #[error("`{text}` {why}")]
    Malformed {
        /// The text as written.
        text: String,
        /// Where it breaks the grammar.
        why: IdFault,
    },
    /// A valid id, but of another kind than the one expected here.
    #[error("`{id}` is a {found} id, expected a {expected} id")]
    WrongKind {
        /// The id as written.
        id: String,
        /// The kind the id names.
        found: ItemKind,
        /// The kind the place needs.
        expected: &'static str,
    },
}

/// Where a text breaks the grammar of ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum IdFault {
    /// The text has no `-` between its prefix and its number.
    #[error("is not an id: expected PREFIX-NNN or AREA-XNNN")]
    Shape,
    /// The number part is missing, not decimal, or zero.
    #[error("has no valid number: ids count from 001")]
    Number,
    /// The area code breaks the area code grammar.
    #[error(
        "is not an area code: 1 to 6 capital letters or digits, starting with a letter, and not NEED, WONT, DIM, GROUP or EV"
    )]
    AreaCode,
}

impl IdFault {
    /// This fault in `text`.
    fn at(self, text: &str) -> IdError {
        IdError::Malformed {
            text: text.to_owned(),
            why: self,
        }
    }
}

/// The number of an item, counting from 1, shown with at least three digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(u32);

impl Number {
    /// The first number of a kind.
    pub const FIRST: Number = Number(1);

    /// A number, refused when zero.
    pub fn new(n: u32) -> Option<Number> {
        (n > 0).then_some(Number(n))
    }

    /// The number as an integer.
    pub fn get(self) -> u32 {
        self.0
    }

    /// The number after this one.
    pub fn next(self) -> Number {
        Number(self.0.saturating_add(1))
    }

    /// Parse the digits of an id (at least three, no sign).
    ///
    /// # Errors
    ///
    /// Fails with `IdFault::Number` when the digits are fewer than three, padded past three, not
    /// all digits, zero, or too large for a number.
    pub fn parse(digits: &str, whole: &str) -> Result<Number, IdError> {
        let padded_too_far = digits.len() > 3 && digits.starts_with('0');
        if digits.len() < 3 || padded_too_far || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(IdFault::Number.at(whole));
        }
        digits
            .parse::<u32>()
            .ok()
            .and_then(Number::new)
            .ok_or_else(|| IdFault::Number.at(whole))
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:03}", self.0)
    }
}

/// The prefixes of spec-wide ids, which no area code may take.
const SPEC_PREFIXES: [&str; 6] = ["NEED", "WONT", "DIM", "GROUP", "EV", "CHK"];

/// The code of an area, such as `CORE`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AreaCode(String);

impl AreaCode {
    /// Parse an area code.
    ///
    /// # Errors
    ///
    /// Fails with `IdFault::AreaCode` when the code does not start with a capital, holds anything
    /// but capitals and digits, is longer than six, or is the prefix of a spec-wide id.
    pub fn parse(s: &str) -> Result<AreaCode, IdError> {
        let mut chars = s.chars();
        let first_ok = chars.next().is_some_and(|c| c.is_ascii_uppercase());
        let rest_ok = chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        if !first_ok || !rest_ok || s.len() > 6 || SPEC_PREFIXES.contains(&s) {
            return Err(IdFault::AreaCode.at(s));
        }
        Ok(AreaCode(s.to_owned()))
    }

    /// The code as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AreaCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for AreaCode {
    type Err = IdError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        AreaCode::parse(s)
    }
}

/// A kind whose ids are spec-wide, as `NEED-NNN`.
pub trait SpecScoped: Copy + Ord + fmt::Debug + std::hash::Hash {
    /// The prefix before the dash.
    const PREFIX: &'static str;
    /// The kind.
    const KIND: ItemKind;
}

/// A kind whose ids belong to an area, as `AREA-RNNN`.
pub trait AreaScoped: Copy + Ord + fmt::Debug + std::hash::Hash {
    /// The letter after the dash.
    const LETTER: char;
    /// The kind.
    const KIND: ItemKind;
}

macro_rules! marker {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {}
    };
}

marker!(
    /// Marker for needs.
    NeedK
);
marker!(
    /// Marker for non-goals.
    NonGoalK
);
marker!(
    /// Marker for dimensions.
    DimensionK
);
marker!(
    /// Marker for user groups.
    GroupK
);
marker!(
    /// Marker for reports.
    ReportK
);
marker!(
    /// Marker for requirements.
    RequirementK
);
marker!(
    /// Marker for decisions.
    DecisionK
);
marker!(
    /// Marker for questions.
    QuestionK
);
marker!(
    /// Marker for assumptions.
    AssumptionK
);
marker!(
    /// Marker for spikes.
    SpikeK
);
marker!(
    /// Marker for check-ins.
    CheckInK
);

impl SpecScoped for NeedK {
    const PREFIX: &'static str = "NEED";
    const KIND: ItemKind = ItemKind::Need;
}
impl SpecScoped for NonGoalK {
    const PREFIX: &'static str = "WONT";
    const KIND: ItemKind = ItemKind::NonGoal;
}
impl SpecScoped for DimensionK {
    const PREFIX: &'static str = "DIM";
    const KIND: ItemKind = ItemKind::Dimension;
}
impl SpecScoped for GroupK {
    const PREFIX: &'static str = "GROUP";
    const KIND: ItemKind = ItemKind::Group;
}
impl SpecScoped for ReportK {
    const PREFIX: &'static str = "EV";
    const KIND: ItemKind = ItemKind::Report;
}
impl SpecScoped for CheckInK {
    const PREFIX: &'static str = "CHK";
    const KIND: ItemKind = ItemKind::CheckIn;
}
impl AreaScoped for RequirementK {
    const LETTER: char = 'R';
    const KIND: ItemKind = ItemKind::Requirement;
}
impl AreaScoped for DecisionK {
    const LETTER: char = 'D';
    const KIND: ItemKind = ItemKind::Decision;
}
impl AreaScoped for QuestionK {
    const LETTER: char = 'Q';
    const KIND: ItemKind = ItemKind::Question;
}
impl AreaScoped for AssumptionK {
    const LETTER: char = 'A';
    const KIND: ItemKind = ItemKind::Assumption;
}
impl AreaScoped for SpikeK {
    const LETTER: char = 'S';
    const KIND: ItemKind = ItemKind::Spike;
}
impl AreaScoped for ReportK {
    const LETTER: char = 'E';
    const KIND: ItemKind = ItemKind::Report;
}

/// A spec-wide id of kind `K`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpecId<K> {
    number: Number,
    kind: PhantomData<K>,
}

impl<K: SpecScoped> SpecId<K> {
    /// The id with this number.
    pub fn new(number: Number) -> Self {
        SpecId {
            number,
            kind: PhantomData,
        }
    }

    /// Its number.
    pub fn number(&self) -> Number {
        self.number
    }

    /// Parse `PREFIX-NNN`.
    ///
    /// # Errors
    ///
    /// Fails with `IdError::WrongKind` when the text is an id of another kind, and otherwise with
    /// `IdFault::Shape`, `IdFault::AreaCode` or `IdFault::Number` when it is no id.
    pub fn parse(s: &str) -> Result<Self, IdError> {
        let (prefix, digits) = s.split_once('-').ok_or_else(|| IdFault::Shape.at(s))?;
        if prefix != K::PREFIX {
            return Err(wrong_kind(s, K::KIND));
        }
        Ok(SpecId::new(Number::parse(digits, s)?))
    }
}

impl<K: SpecScoped> fmt::Display for SpecId<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", K::PREFIX, self.number)
    }
}

/// An area-scoped id of kind `K`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AreaId<K> {
    area: AreaCode,
    number: Number,
    kind: PhantomData<K>,
}

impl<K: AreaScoped> AreaId<K> {
    /// The id with this area and number.
    pub fn new(area: AreaCode, number: Number) -> Self {
        AreaId {
            area,
            number,
            kind: PhantomData,
        }
    }

    /// Its area.
    pub fn area(&self) -> &AreaCode {
        &self.area
    }

    /// Its number.
    pub fn number(&self) -> Number {
        self.number
    }

    /// Parse `AREA-XNNN`.
    ///
    /// # Errors
    ///
    /// Fails with `IdError::WrongKind` when the text is an id of another kind, and otherwise with
    /// `IdFault::Shape`, `IdFault::AreaCode` or `IdFault::Number` when it is no id.
    pub fn parse(s: &str) -> Result<Self, IdError> {
        let (area, rest) = s.rsplit_once('-').ok_or_else(|| IdFault::Shape.at(s))?;
        let mut chars = rest.chars();
        let letter = chars.next().ok_or_else(|| IdFault::Shape.at(s))?;
        if letter != K::LETTER {
            return Err(wrong_kind(s, K::KIND));
        }
        Ok(AreaId::new(
            AreaCode::parse(area)?,
            Number::parse(chars.as_str(), s)?,
        ))
    }
}

impl<K: AreaScoped> fmt::Display for AreaId<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}{}", self.area, K::LETTER, self.number)
    }
}

fn wrong_kind(s: &str, expected: ItemKind) -> IdError {
    match ItemId::parse(s) {
        Ok(id) => IdError::WrongKind {
            id: s.to_owned(),
            found: id.kind(),
            expected: expected.name(),
        },
        Err(e) => e,
    }
}

/// The id of a need.
pub type NeedId = SpecId<NeedK>;
/// The id of a non-goal.
pub type NonGoalId = SpecId<NonGoalK>;
/// The id of a dimension.
pub type DimensionId = SpecId<DimensionK>;
/// The id of a user group.
pub type GroupId = SpecId<GroupK>;
/// The id of a requirement.
pub type RequirementId = AreaId<RequirementK>;
/// The id of a decision.
pub type DecisionId = AreaId<DecisionK>;
/// The id of a question.
pub type QuestionId = AreaId<QuestionK>;
/// The id of an assumption.
pub type AssumptionId = AreaId<AssumptionK>;
/// The id of a spike.
pub type SpikeId = AreaId<SpikeK>;
/// The id of a check-in.
pub type CheckInId = SpecId<CheckInK>;

/// The id of a report: spec-wide (`EV-NNN`) or in an area (`AREA-ENNN`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReportId {
    /// A spec-wide report.
    Spec(SpecId<ReportK>),
    /// A report of an area.
    Area(AreaId<ReportK>),
}

impl ReportId {
    /// Parse either form.
    ///
    /// # Errors
    ///
    /// Fails with `IdError::WrongKind` when the text is an id of another kind, and as
    /// `ItemId::parse` does when it is no id.
    pub fn parse(s: &str) -> Result<Self, IdError> {
        match ItemId::parse(s)? {
            ItemId::Report(r) => Ok(r),
            other => Err(IdError::WrongKind {
                id: s.to_owned(),
                found: other.kind(),
                expected: ItemKind::Report.name(),
            }),
        }
    }

    /// The area of an area report.
    pub fn area(&self) -> Option<&AreaCode> {
        match self {
            ReportId::Spec(_) => None,
            ReportId::Area(a) => Some(a.area()),
        }
    }

    /// Its number.
    pub fn number(&self) -> Number {
        match self {
            ReportId::Spec(s) => s.number(),
            ReportId::Area(a) => a.number(),
        }
    }
}

impl fmt::Display for ReportId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReportId::Spec(i) => i.fmt(f),
            ReportId::Area(i) => i.fmt(f),
        }
    }
}

/// Any item id, as found in a link or a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemId {
    /// A need.
    Need(NeedId),
    /// A non-goal.
    NonGoal(NonGoalId),
    /// A dimension.
    Dimension(DimensionId),
    /// A user group.
    Group(GroupId),
    /// A report.
    Report(ReportId),
    /// A requirement.
    Requirement(RequirementId),
    /// A decision.
    Decision(DecisionId),
    /// A question.
    Question(QuestionId),
    /// An assumption.
    Assumption(AssumptionId),
    /// A spike.
    Spike(SpikeId),
    /// A check-in.
    CheckIn(CheckInId),
}

impl ItemId {
    /// Parse any id.
    ///
    /// # Errors
    ///
    /// Fails with `IdFault::Shape` when the text has no `-` or no known kind letter,
    /// `IdFault::AreaCode` when its prefix is no area code, and `IdFault::Number` when its digits
    /// are no number.
    pub fn parse(s: &str) -> Result<Self, IdError> {
        let (prefix, rest) = s.rsplit_once('-').ok_or_else(|| IdFault::Shape.at(s))?;
        let spec = |n: fn(Number) -> ItemId| Number::parse(rest, s).map(n);
        match prefix {
            "NEED" => return spec(|n| ItemId::Need(SpecId::new(n))),
            "WONT" => return spec(|n| ItemId::NonGoal(SpecId::new(n))),
            "DIM" => return spec(|n| ItemId::Dimension(SpecId::new(n))),
            "GROUP" => return spec(|n| ItemId::Group(SpecId::new(n))),
            "EV" => return spec(|n| ItemId::Report(ReportId::Spec(SpecId::new(n)))),
            "CHK" => return spec(|n| ItemId::CheckIn(SpecId::new(n))),
            _ => {}
        }
        let area = AreaCode::parse(prefix)?;
        let mut chars = rest.chars();
        let letter = chars.next().ok_or_else(|| IdFault::Shape.at(s))?;
        let n = Number::parse(chars.as_str(), s)?;
        Ok(match letter {
            'R' => ItemId::Requirement(AreaId::new(area, n)),
            'D' => ItemId::Decision(AreaId::new(area, n)),
            'Q' => ItemId::Question(AreaId::new(area, n)),
            'A' => ItemId::Assumption(AreaId::new(area, n)),
            'S' => ItemId::Spike(AreaId::new(area, n)),
            'E' => ItemId::Report(ReportId::Area(AreaId::new(area, n))),
            _ => return Err(IdFault::Shape.at(s)),
        })
    }

    /// The kind the id names.
    pub fn kind(&self) -> ItemKind {
        match self {
            ItemId::Need(_) => ItemKind::Need,
            ItemId::NonGoal(_) => ItemKind::NonGoal,
            ItemId::Dimension(_) => ItemKind::Dimension,
            ItemId::Group(_) => ItemKind::Group,
            ItemId::Report(_) => ItemKind::Report,
            ItemId::Requirement(_) => ItemKind::Requirement,
            ItemId::Decision(_) => ItemKind::Decision,
            ItemId::Question(_) => ItemKind::Question,
            ItemId::Assumption(_) => ItemKind::Assumption,
            ItemId::Spike(_) => ItemKind::Spike,
            ItemId::CheckIn(_) => ItemKind::CheckIn,
        }
    }

    /// The area of an area-scoped id.
    pub fn area(&self) -> Option<&AreaCode> {
        match self {
            ItemId::Need(_)
            | ItemId::NonGoal(_)
            | ItemId::Dimension(_)
            | ItemId::Group(_)
            | ItemId::CheckIn(_) => None,
            ItemId::Report(r) => r.area(),
            ItemId::Requirement(i) => Some(i.area()),
            ItemId::Decision(i) => Some(i.area()),
            ItemId::Question(i) => Some(i.area()),
            ItemId::Assumption(i) => Some(i.area()),
            ItemId::Spike(i) => Some(i.area()),
        }
    }

    /// Its number.
    pub fn number(&self) -> Number {
        match self {
            ItemId::Need(i) => i.number(),
            ItemId::NonGoal(i) => i.number(),
            ItemId::Dimension(i) => i.number(),
            ItemId::Group(i) => i.number(),
            ItemId::Report(i) => i.number(),
            ItemId::Requirement(i) => i.number(),
            ItemId::Decision(i) => i.number(),
            ItemId::Question(i) => i.number(),
            ItemId::Assumption(i) => i.number(),
            ItemId::Spike(i) => i.number(),
            ItemId::CheckIn(i) => i.number(),
        }
    }
}

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ItemId::Need(i) => i.fmt(f),
            ItemId::NonGoal(i) => i.fmt(f),
            ItemId::Dimension(i) => i.fmt(f),
            ItemId::Group(i) => i.fmt(f),
            ItemId::Report(i) => i.fmt(f),
            ItemId::Requirement(i) => i.fmt(f),
            ItemId::Decision(i) => i.fmt(f),
            ItemId::Question(i) => i.fmt(f),
            ItemId::Assumption(i) => i.fmt(f),
            ItemId::Spike(i) => i.fmt(f),
            ItemId::CheckIn(i) => i.fmt(f),
        }
    }
}

macro_rules! into_item_id {
    ($($t:ty => $v:ident),* $(,)?) => {$(
        impl From<$t> for ItemId {
            fn from(id: $t) -> ItemId { ItemId::$v(id) }
        }
        impl TryFrom<ItemId> for $t {
            type Error = ItemId;
            fn try_from(id: ItemId) -> Result<$t, ItemId> {
                match id {
                    ItemId::$v(i) => Ok(i),
                    other => Err(other),
                }
            }
        }
    )*};
}
into_item_id!(
    NeedId => Need, NonGoalId => NonGoal, DimensionId => Dimension, GroupId => Group,
    ReportId => Report, RequirementId => Requirement, DecisionId => Decision,
    QuestionId => Question, AssumptionId => Assumption, SpikeId => Spike,
    CheckInId => CheckIn,
);

/// Ids that read and write as their text form, in JSON values and map keys alike.
macro_rules! text_serde {
    ($t:ty, $parse:expr) => {
        impl Serialize for $t {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.collect_str(self)
            }
        }
        impl<'de> Deserialize<'de> for $t {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let s = String::deserialize(d)?;
                $parse(&s).map_err(serde::de::Error::custom)
            }
        }
        impl FromStr for $t {
            type Err = IdError;
            fn from_str(s: &str) -> Result<Self, IdError> {
                $parse(s)
            }
        }
    };
}

text_serde!(ItemId, ItemId::parse);
text_serde!(ReportId, ReportId::parse);

impl Serialize for AreaCode {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}
impl<'de> Deserialize<'de> for AreaCode {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        AreaCode::parse(&s).map_err(serde::de::Error::custom)
    }
}

impl<K: SpecScoped> Serialize for SpecId<K> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl<'de, K: SpecScoped> Deserialize<'de> for SpecId<K> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        SpecId::parse(&s).map_err(serde::de::Error::custom)
    }
}
impl<K: SpecScoped> FromStr for SpecId<K> {
    type Err = IdError;
    fn from_str(s: &str) -> Result<Self, IdError> {
        SpecId::parse(s)
    }
}
impl<K: AreaScoped> Serialize for AreaId<K> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl<'de, K: AreaScoped> Deserialize<'de> for AreaId<K> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        AreaId::parse(&s).map_err(serde::de::Error::custom)
    }
}
impl<K: AreaScoped> FromStr for AreaId<K> {
    type Err = IdError;
    fn from_str(s: &str) -> Result<Self, IdError> {
        AreaId::parse(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip_through_text() {
        for text in [
            "NEED-901",
            "WONT-902",
            "DIM-910",
            "GROUP-901",
            "EV-903",
            "CHK-004",
            "XMPL-R001",
            "XMPL-D021",
            "AB-Q004",
            "DEMO1-A001",
            "SIXLTR-R001",
            "X-S002",
            "XMPL-E001",
            "NEED-1000",
        ] {
            let id = ItemId::parse(text).unwrap();
            assert_eq!(id.to_string(), text);
        }
    }

    #[test]
    fn malformed_ids_are_refused() {
        for text in [
            "NEED901",
            "NEED-01",
            "NEED-000",
            "xmpl-R001",
            "XMPL-X001",
            "NEED-R001",
            "CHK-R001",
            "XMPL-R",
            "-R001",
            "NEED-0901",
            "SEVENLT-R001",
        ] {
            assert!(ItemId::parse(text).is_err(), "{text} parsed");
        }
    }

    #[test]
    fn a_typed_id_refuses_another_kind() {
        let err = RequirementId::parse("XMPL-D001").unwrap_err();
        assert!(matches!(
            err,
            IdError::WrongKind {
                found: ItemKind::Decision,
                ..
            }
        ));
        assert!(NeedId::parse("WONT-901").is_err());
    }
}
