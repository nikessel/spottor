//! Releases: the versions a spec's product has shipped and the ones planned, in `spec.json`
//! (`"releases"`), and the kind of a release, which says which lock-in ratings it can carry.

use std::collections::BTreeSet;
use std::fmt;

use jiff::civil::Date;
use semver::Version;
use serde::{Deserialize, Serialize};

use super::kinds::LockIn;

/// The releases of a spec: those done, in order, and those planned. Absent, none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Releases {
    /// The releases done, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub done: Vec<Release>,
    /// The releases planned: each a next patch, minor or major of the last one done.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub planned: BTreeSet<Version>,
}

impl Releases {
    /// Whether it holds nothing.
    pub fn is_empty(&self) -> bool {
        self.done.is_empty() && self.planned.is_empty()
    }

    /// The last release done.
    pub fn last(&self) -> Option<&Release> {
        self.done.last()
    }

    /// The kind of a release of `version` after the last one done; `None` when it is not a next
    /// patch, minor or major of it, or when none is done.
    pub fn kind_of(&self, version: &Version) -> Option<ReleaseKind> {
        kind(&self.last()?.version, version)
    }

    /// The planned releases that can carry a change to a locked item of rating `rating`, the
    /// smallest first.
    pub fn carriers(&self, rating: LockIn) -> impl Iterator<Item = &Version> + '_ {
        self.planned
            .iter()
            .filter(move |v| self.kind_of(v).is_some_and(|k| k.carries(rating)))
    }
}

/// One release done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    /// Its version.
    pub version: Version,
    /// The date it was recorded.
    pub date: Date,
    /// The commit the release was recorded on (git's `HEAD` then); none outside git.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
}

/// The kind of a release, from the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseKind {
    /// Users see no difference.
    Patch,
    /// Adds, keeping the old way.
    Minor,
    /// Users' files, scripts or tools must change.
    Major,
}

impl ReleaseKind {
    /// The word for it.
    pub fn as_str(self) -> &'static str {
        match self {
            ReleaseKind::Patch => "patch",
            ReleaseKind::Minor => "minor",
            ReleaseKind::Major => "major",
        }
    }

    /// Whether a release of this kind can carry a change to a locked item of rating `rating`:
    /// a rating of its kind or below; `never`, none.
    pub fn carries(self, rating: LockIn) -> bool {
        let needs = match rating {
            LockIn::Patch => ReleaseKind::Patch,
            LockIn::Minor => ReleaseKind::Minor,
            LockIn::Major => ReleaseKind::Major,
            LockIn::Never => return false,
        };
        needs <= self
    }
}

impl fmt::Display for ReleaseKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Whether a version has no pre-release and no build part: only such a version is released.
pub fn is_plain(v: &Version) -> bool {
    v.pre.is_empty() && v.build.is_empty()
}

/// The kind of a release of `next` after `last`; `None` when `next` is not the next patch, minor
/// or major of `last`, or either has a pre-release or build part. From 1.0.0 on, semantic
/// versioning's rule; before it, cargo's: the first number that is not zero counts as the major,
/// so `0.y.z` to `0.y.(z+1)` is a minor and a patch in one, and `0.0.z` has only majors.
pub fn kind(last: &Version, next: &Version) -> Option<ReleaseKind> {
    if !is_plain(last) || !is_plain(next) {
        return None;
    }
    let v = |major, minor, patch| Version::new(major, minor, patch);
    let (ma, mi, pa) = (last.major, last.minor, last.patch);
    let candidates = if ma > 0 {
        vec![
            (v(ma, mi, pa + 1), ReleaseKind::Patch),
            (v(ma, mi + 1, 0), ReleaseKind::Minor),
            (v(ma + 1, 0, 0), ReleaseKind::Major),
        ]
    } else if mi > 0 {
        vec![
            (v(0, mi, pa + 1), ReleaseKind::Minor),
            (v(0, mi + 1, 0), ReleaseKind::Major),
            (v(1, 0, 0), ReleaseKind::Major),
        ]
    } else {
        vec![
            (v(0, 0, pa + 1), ReleaseKind::Major),
            (v(0, 1, 0), ReleaseKind::Major),
            (v(1, 0, 0), ReleaseKind::Major),
        ]
    };
    candidates
        .into_iter()
        .find(|(c, _)| c == next)
        .map(|(_, k)| k)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn k(last: &str, next: &str) -> Option<ReleaseKind> {
        kind(&last.parse().unwrap(), &next.parse().unwrap())
    }

    #[test]
    fn from_one_on_only_the_next_patch_minor_or_major_is_taken() {
        assert_eq!(k("1.2.3", "1.2.4"), Some(ReleaseKind::Patch));
        assert_eq!(k("1.2.3", "1.3.0"), Some(ReleaseKind::Minor));
        assert_eq!(k("1.2.3", "2.0.0"), Some(ReleaseKind::Major));
        for skip in [
            "1.2.5",
            "1.3.1",
            "1.4.0",
            "2.0.1",
            "3.0.0",
            "1.2.3",
            "1.2.2",
            "1.2.4-rc.1",
        ] {
            assert_eq!(k("1.2.3", skip), None, "{skip}");
        }
    }

    #[test]
    fn before_one_the_first_nonzero_number_is_the_major() {
        assert_eq!(k("0.4.1", "0.4.2"), Some(ReleaseKind::Minor));
        assert_eq!(k("0.4.1", "0.5.0"), Some(ReleaseKind::Major));
        assert_eq!(k("0.4.1", "1.0.0"), Some(ReleaseKind::Major));
        assert_eq!(k("0.0.3", "0.0.4"), Some(ReleaseKind::Major));
        assert_eq!(k("0.0.3", "0.1.0"), Some(ReleaseKind::Major));
        assert_eq!(k("0.0.3", "1.0.0"), Some(ReleaseKind::Major));
        assert_eq!(k("0.4.1", "0.4.3"), None);
        assert_eq!(k("0.4.1", "0.6.0"), None);
    }

    #[test]
    fn a_kind_carries_the_ratings_up_to_its_own() {
        assert!(ReleaseKind::Patch.carries(LockIn::Patch));
        assert!(!ReleaseKind::Patch.carries(LockIn::Minor));
        assert!(ReleaseKind::Minor.carries(LockIn::Minor));
        assert!(!ReleaseKind::Minor.carries(LockIn::Major));
        assert!(ReleaseKind::Major.carries(LockIn::Major));
        assert!(!ReleaseKind::Major.carries(LockIn::Never));
    }
}
