//! What review keeps in an item: rephrases of its wording, notes of each review, and the reasons
//! it goes ahead on weak grounds.

use std::collections::BTreeMap;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::id::ItemId;
use super::revision::Revision;

/// A change of an item's revision that its author marked as a change of wording only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rephrase {
    /// The revision before.
    pub from: Revision,
    /// The revision after.
    pub to: Revision,
}

/// The note of one review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewNote {
    /// When the review was made.
    pub date: Date,
    /// What the reviewer found.
    pub note: String,
}

/// The review record of an item (the `review` field of every item file, left out when empty).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewLog {
    /// Revision changes marked as wording only, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rephrases: Vec<Rephrase>,
    /// The notes of past reviews, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<ReviewNote>,
    /// For each weak ground the item rests on without waiting, the one sentence on why.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub weak_grounds: BTreeMap<ItemId, String>,
}

impl ReviewLog {
    /// Whether nothing is recorded.
    pub fn is_empty(&self) -> bool {
        self.rephrases.is_empty() && self.notes.is_empty() && self.weak_grounds.is_empty()
    }

    /// Whether the change from revision `pinned` to `now` was wording only: a chain of rephrases
    /// leads from one to the other.
    pub fn rephrased(&self, pinned: &Revision, now: &Revision) -> bool {
        let mut at = pinned;
        // Each step follows a different record, so the walk ends after at most one pass.
        for _ in 0..self.rephrases.len() {
            if at == now {
                break;
            }
            match self.rephrases.iter().rev().find(|r| &r.from == at) {
                Some(r) => at = &r.to,
                None => return false,
            }
        }
        at == now && pinned != now
    }

    /// Record that the change from `from` to `to` was wording only.
    pub fn mark_rephrase(&mut self, from: Revision, to: Revision) {
        if from != to {
            self.rephrases.push(Rephrase { from, to });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(s: &str) -> Revision {
        Revision::of_bytes(s.as_bytes())
    }

    #[test]
    fn a_chain_of_rephrases_leads_from_the_pin_to_now() {
        let mut log = ReviewLog::default();
        log.mark_rephrase(r("a"), r("b"));
        log.mark_rephrase(r("b"), r("c"));
        assert!(log.rephrased(&r("a"), &r("c")));
        assert!(log.rephrased(&r("b"), &r("c")));
        assert!(!log.rephrased(&r("a"), &r("d")));
        assert!(!log.rephrased(&r("c"), &r("c")));
    }

    #[test]
    fn a_change_of_meaning_after_a_rephrase_is_no_rephrase() {
        let mut log = ReviewLog::default();
        log.mark_rephrase(r("a"), r("b"));
        // b -> c was not marked: the meaning changed.
        assert!(!log.rephrased(&r("a"), &r("c")));
    }
}
