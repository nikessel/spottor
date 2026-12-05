//! Locks: the owner's record that users rely on a decision or a requirement as it is, so that a
//! change to it needs a release of the kind its lock-in rating names. An unlocked item costs
//! nothing to change, whatever its rating.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::Spec;
use super::id::ItemId;
use super::kinds::LockIn;
use super::revision::Revision;
use super::text::NonEmptyText;

/// A lock on a decision or a requirement: the revision it locks, and the release or the reason
/// that locked it. On disk, `{"revision": "...", "at": "1.3.0"}` or `{"revision": "...", "why":
/// "..."}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lock {
    /// The item's revision when it was locked, or when a release last shipped a change to it.
    pub revision: Revision,
    /// What locked it.
    #[serde(flatten)]
    pub by: LockedBy,
}

/// What locked an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockedBy {
    /// The review of this release.
    At(semver::Version),
    /// The owner, by hand, for this reason.
    Why(NonEmptyText),
}

impl Lock {
    /// A lock by hand on an item at revision `revision`.
    pub fn by_hand(revision: Revision, why: NonEmptyText) -> Lock {
        Lock {
            revision,
            by: LockedBy::Why(why),
        }
    }

    /// Whether the item changed since it was locked: its revision `now` is not the one locked.
    pub fn changed(&self, now: &Revision) -> bool {
        self.revision != *now
    }
}

impl fmt::Display for LockedBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LockedBy::At(v) => write!(f, "locked at {v}"),
            LockedBy::Why(why) => write!(f, "locked by hand: {why}"),
        }
    }
}

/// What a change to an item costs now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Price {
    /// Not locked: a change needs no particular release.
    Free,
    /// Locked, and a planned release can carry a change: the smallest that can, which a change
    /// goes in.
    Planned(LockIn, semver::Version),
    /// Locked, and no planned release can carry a change: it needs a release of the kind its
    /// rating names; `never`, none can carry it.
    Release(LockIn),
}

impl fmt::Display for Price {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Price::Free => f.write_str("free: not locked, so a change needs no particular release"),
            Price::Planned(l, v) => write!(
                f,
                "cheap now: locked, rated {}, and the planned release {v} can carry a change",
                crate::view::text::lock_in(*l)
            ),
            Price::Release(LockIn::Never) => {
                f.write_str("locked, and rated never: no release can carry a change")
            }
            Price::Release(l) => {
                let kind = match l {
                    LockIn::Patch => "patch",
                    LockIn::Minor => "minor",
                    _ => "major",
                };
                write!(f, "locked: a change needs a {kind} release")
            }
        }
    }
}

/// The lock-in rating of a decision or a requirement, with its lock; `None` for any other kind,
/// which has neither.
pub fn of<'a>(spec: &'a Spec, id: &ItemId) -> Option<(LockIn, Option<&'a Lock>)> {
    match id {
        ItemId::Decision(d) => spec
            .decisions
            .get(d)
            .map(|d| (d.lock_in, d.locked.as_ref())),
        ItemId::Requirement(r) => spec
            .requirements
            .get(r)
            .map(|r| (r.lock_in, r.locked.as_ref())),
        _ => None,
    }
}

/// The lock of a decision or a requirement, to set or take off; `None` for any other kind.
pub fn slot<'a>(spec: &'a mut Spec, id: &ItemId) -> Option<&'a mut Option<Lock>> {
    match id {
        ItemId::Decision(d) => spec.decisions.get_mut(d).map(|d| &mut d.locked),
        ItemId::Requirement(r) => spec.requirements.get_mut(r).map(|r| &mut r.locked),
        _ => None,
    }
}

/// What a change to a decision or a requirement costs now: free while it is unlocked; cheap
/// while a planned release can carry it; else a release of the kind its rating names. `None` for
/// any other kind.
pub fn price(spec: &Spec, id: &ItemId) -> Option<Price> {
    of(spec, id).map(|(rating, lock)| match lock {
        None => Price::Free,
        Some(_) => match spec.file.releases.carriers(rating).next() {
            Some(v) => Price::Planned(rating, v.clone()),
            None => Price::Release(rating),
        },
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn rev() -> Revision {
        Revision::parse("1cc3474d68f4").unwrap()
    }

    #[test]
    fn a_lock_reads_the_release_or_the_reason_beside_the_revision() {
        let at: Lock =
            serde_json::from_str(r#"{"revision": "1cc3474d68f4", "at": "1.3.0"}"#).unwrap();
        assert_eq!(at.by, LockedBy::At(semver::Version::new(1, 3, 0)));
        let why: Lock =
            serde_json::from_str(r#"{"revision": "1cc3474d68f4", "why": "Scripts parse it."}"#)
                .unwrap();
        assert_eq!(
            why,
            Lock::by_hand(rev(), NonEmptyText::new("Scripts parse it.").unwrap())
        );
        assert_eq!(
            serde_json::to_value(&why).unwrap(),
            serde_json::json!({"revision": "1cc3474d68f4", "why": "Scripts parse it."})
        );
        assert!(
            serde_json::from_str::<Lock>(r#"{"revision": "1cc3474d68f4", "why": " "}"#).is_err()
        );
        assert!(serde_json::from_str::<Lock>(r#"{"revision": "1cc3474d68f4"}"#).is_err());
    }
}
