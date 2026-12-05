//! Links: each held by the citing item with the revision of its target.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::grade::{Assessment, Grade};
use super::id::{
    AssumptionId, DecisionId, IdError, ItemId, NeedId, NonGoalId, ReportId, RequirementId,
};
use super::revision::Revision;
use super::text::NonEmptyText;

/// What a link pins of its target: the revision it was reviewed at, and the target's grade then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pin {
    /// The target's revision when the link was last reviewed.
    pub revision: Revision,
    /// The target's grade when the link was last reviewed (graded targets only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grade: Option<Assessment>,
}

impl Pin {
    /// A pin at a revision, for an ungraded target.
    pub fn at(revision: Revision) -> Pin {
        Pin {
            revision,
            grade: None,
        }
    }
}

/// The term of a dictionary, as cited: words one space apart, each a letter followed by letters,
/// digits, `-` and `_` (`ledger`, `lock-in`, `check in`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TermName(String);

/// Why a term name does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a term name: words of letters, digits and inner hyphens, one space apart")]
pub struct TermNameError(String);

impl TermName {
    /// Parse a name.
    ///
    /// # Errors
    ///
    /// Fails when the name is empty, or a word in it does not start with a letter or holds
    /// something other than letters, digits, `-` and `_`.
    pub fn parse(s: &str) -> Result<TermName, TermNameError> {
        let word = |w: &str| {
            w.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && w.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        };
        if s.split(' ').all(word) {
            Ok(TermName(s.to_owned()))
        } else {
            Err(TermNameError(s.to_owned()))
        }
    }

    /// A name spottor itself defines, such as a built-in term; a test parses each.
    pub(crate) fn known(name: &'static str) -> TermName {
        TermName(name.to_owned())
    }

    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for TermName {
    type Error = TermNameError;
    fn try_from(s: String) -> Result<Self, TermNameError> {
        TermName::parse(&s)
    }
}

impl From<TermName> for String {
    fn from(t: TermName) -> String {
        t.0
    }
}

impl fmt::Display for TermName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The grounds an item cites, each kind in its own map, each with its pin.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Citations {
    /// Decisions.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub decisions: BTreeMap<DecisionId, Pin>,
    /// Assumptions.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assumptions: BTreeMap<AssumptionId, Pin>,
    /// Reports.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reports: BTreeMap<ReportId, Pin>,
    /// Dictionary terms.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub terms: BTreeMap<TermName, Revision>,
}

impl Citations {
    /// Whether nothing is cited.
    pub fn is_empty(&self) -> bool {
        self.decisions.is_empty()
            && self.assumptions.is_empty()
            && self.reports.is_empty()
            && self.terms.is_empty()
    }

    /// Each cited item with its pin.
    pub fn items(&self) -> impl Iterator<Item = (ItemId, &Pin)> {
        let d = self
            .decisions
            .iter()
            .map(|(k, p)| (ItemId::from(k.clone()), p));
        let a = self
            .assumptions
            .iter()
            .map(|(k, p)| (ItemId::from(k.clone()), p));
        let r = self
            .reports
            .iter()
            .map(|(k, p)| (ItemId::from(k.clone()), p));
        d.chain(a).chain(r)
    }
}

/// What a requirement can refine.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ParentId {
    /// A need.
    Need(NeedId),
    /// A non-goal.
    NonGoal(NonGoalId),
    /// Another requirement.
    Requirement(RequirementId),
}

impl ParentId {
    /// Parse an id of one of the three kinds.
    ///
    /// # Errors
    ///
    /// Fails with `IdError::WrongKind` when the text is an id of another kind, and as
    /// `ItemId::parse` does when it is no id.
    pub fn parse(s: &str) -> Result<ParentId, IdError> {
        match ItemId::parse(s)? {
            ItemId::Need(n) => Ok(ParentId::Need(n)),
            ItemId::NonGoal(n) => Ok(ParentId::NonGoal(n)),
            ItemId::Requirement(r) => Ok(ParentId::Requirement(r)),
            other => Err(IdError::WrongKind {
                id: s.to_owned(),
                found: other.kind(),
                expected: "need, non-goal or requirement",
            }),
        }
    }
}

impl TryFrom<ItemId> for ParentId {
    type Error = ItemId;
    fn try_from(id: ItemId) -> Result<ParentId, ItemId> {
        match id {
            ItemId::Need(n) => Ok(ParentId::Need(n)),
            ItemId::NonGoal(n) => Ok(ParentId::NonGoal(n)),
            ItemId::Requirement(r) => Ok(ParentId::Requirement(r)),
            other => Err(other),
        }
    }
}

impl From<ParentId> for ItemId {
    fn from(p: ParentId) -> ItemId {
        match p {
            ParentId::Need(n) => ItemId::Need(n),
            ParentId::NonGoal(n) => ItemId::NonGoal(n),
            ParentId::Requirement(r) => ItemId::Requirement(r),
        }
    }
}

impl fmt::Display for ParentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ItemId::from(self.clone()).fmt(f)
    }
}

impl std::str::FromStr for ParentId {
    type Err = IdError;
    fn from_str(s: &str) -> Result<Self, IdError> {
        ParentId::parse(s)
    }
}

impl Serialize for ParentId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ParentId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        ParentId::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// The first parent of a requirement: no reason needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstParent {
    /// The parent.
    pub parent: ParentId,
    /// Its pin.
    pub pin: Pin,
}

/// A later parent: holds its own reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaterParent {
    /// The parent.
    pub parent: ParentId,
    /// Its pin.
    pub pin: Pin,
    /// Why the requirement also refines this parent.
    pub reason: NonEmptyText,
}

/// The parents of a requirement: at least one, and a reason on each after the first.
///
/// On disk, a list: `[{"parent", "revision"}, {"parent", "revision", "reason"}, ...]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<RawParent>", into = "Vec<RawParent>")]
pub struct Parents {
    /// The first parent.
    pub first: FirstParent,
    /// Each later one.
    pub later: Vec<LaterParent>,
}

impl Parents {
    /// Every parent id, first first.
    pub fn ids(&self) -> impl Iterator<Item = &ParentId> {
        std::iter::once(&self.first.parent).chain(self.later.iter().map(|l| &l.parent))
    }

    /// Every parent with its pin.
    pub fn pins(&self) -> impl Iterator<Item = (&ParentId, &Pin)> {
        std::iter::once((&self.first.parent, &self.first.pin))
            .chain(self.later.iter().map(|l| (&l.parent, &l.pin)))
    }
}

/// One parent as written on disk.
#[derive(Debug, Serialize, Deserialize)]
pub struct RawParent {
    parent: ParentId,
    revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    grade: Option<Assessment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

/// Why a list of parents does not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParentsError {
    /// No parent at all.
    #[error("a requirement needs at least one parent")]
    Empty,
    /// A later parent with no reason.
    #[error(
        "parent {position} ({parent}) has no reason; each parent after the first holds its own"
    )]
    NoReason {
        /// 1-based position.
        position: usize,
        /// The parent.
        parent: String,
    },
    /// A first parent with a reason (not canonical: the first needs none).
    #[error("the first parent ({0}) holds a reason; only later parents hold one")]
    FirstHasReason(String),
}

impl TryFrom<Vec<RawParent>> for Parents {
    type Error = ParentsError;
    fn try_from(raw: Vec<RawParent>) -> Result<Self, Self::Error> {
        let mut it = raw.into_iter();
        let first = it.next().ok_or(ParentsError::Empty)?;
        if first.reason.is_some() {
            return Err(ParentsError::FirstHasReason(first.parent.to_string()));
        }
        let later = it
            .enumerate()
            .map(|(i, p)| match p.reason.map(NonEmptyText::new) {
                Some(Ok(reason)) => Ok(LaterParent {
                    parent: p.parent,
                    pin: Pin {
                        revision: p.revision,
                        grade: p.grade,
                    },
                    reason,
                }),
                _ => Err(ParentsError::NoReason {
                    position: i + 2,
                    parent: p.parent.to_string(),
                }),
            })
            .collect::<Result<_, _>>()?;
        Ok(Parents {
            first: FirstParent {
                parent: first.parent,
                pin: Pin {
                    revision: first.revision,
                    grade: first.grade,
                },
            },
            later,
        })
    }
}

impl From<Parents> for Vec<RawParent> {
    fn from(p: Parents) -> Self {
        std::iter::once(RawParent {
            parent: p.first.parent,
            revision: p.first.pin.revision,
            grade: p.first.pin.grade,
            reason: None,
        })
        .chain(p.later.into_iter().map(|l| RawParent {
            parent: l.parent,
            revision: l.pin.revision,
            grade: l.pin.grade,
            reason: Some(l.reason.into()),
        }))
        .collect()
    }
}

/// Find, in a raw requirement file, each later parent with no reason (JSON pointers).
pub fn parents_without_reason(value: &serde_json::Value) -> Vec<String> {
    let Some(list) = value.get("parents").and_then(|p| p.as_array()) else {
        return Vec::new();
    };
    list.iter()
        .enumerate()
        .skip(1)
        .filter(|(_, p)| {
            p.get("reason")
                .and_then(|r| r.as_str())
                .is_none_or(|r| r.trim().is_empty())
        })
        .map(|(i, _)| format!("/parents/{i}"))
        .collect()
}

/// A need's link to a user group it serves, with its own grade.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupLink {
    /// The group's revision when reviewed.
    pub revision: Revision,
    /// How sure the spec is that the need is the group's.
    pub grade: Grade,
}

/// Find, in a raw need file, each group link with no grade (the group ids).
pub fn group_links_without_grade(value: &serde_json::Value) -> Vec<String> {
    let Some(map) = value.get("serves").and_then(|p| p.as_object()) else {
        return Vec::new();
    };
    map.iter()
        .filter(|(_, l)| l.get("grade").is_none_or(|g| g.is_null()))
        .map(|(k, _)| k.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_term_name_is_words_that_start_with_a_letter_one_space_apart() {
        for good in [
            "ledger",
            "check-in",
            "must_use",
            "JSON Schema",
            "PhantomData",
        ] {
            assert_eq!(TermName::parse(good).unwrap().as_str(), good);
        }
        for bad in ["", "9lives", "two  spaces", " lead", "a.b"] {
            assert!(TermName::parse(bad).is_err(), "{bad:?} parsed");
        }
    }

    fn rev() -> &'static str {
        "0123456789ab"
    }

    #[test]
    fn a_later_parent_without_reason_does_not_read() {
        let text = format!(
            r#"[{{"parent":"NEED-901","revision":"{0}"}},{{"parent":"NEED-902","revision":"{0}"}}]"#,
            rev()
        );
        let err = serde_json::from_str::<Parents>(&text).unwrap_err();
        assert!(err.to_string().contains("has no reason"), "{err}");
    }

    #[test]
    fn a_later_parent_with_reason_reads_and_writes_back() {
        let text = format!(
            r#"[{{"parent":"NEED-901","revision":"{0}"}},{{"parent":"XMPL-R002","revision":"{0}","reason":"Also a part of it."}}]"#,
            rev()
        );
        let p: Parents = serde_json::from_str(&text).unwrap();
        assert_eq!(p.later.len(), 1);
        assert_eq!(serde_json::to_string(&p).unwrap(), text);
    }

    #[test]
    fn no_parent_does_not_read() {
        assert!(serde_json::from_str::<Parents>("[]").is_err());
    }
}
