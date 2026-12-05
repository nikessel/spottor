//! `[review]` in `spottor.toml`: where grounds turn weak, the default review point of a grade by
//! its kind and confidence, and whether a deferral that came back turns into an error.

use std::collections::BTreeMap;

use jiff::civil::Date;
use serde::Deserialize;

use crate::model::ItemKind;
use crate::model::grade::Confidence;
use crate::model::point::Point;
use crate::model::setup::Wait;

/// Why a date cannot be computed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{wait} after {from} is past the last date spottor can hold")]
pub struct DateOverflow {
    /// The start.
    pub from: Date,
    /// The wait.
    pub wait: Wait,
}

/// The date `wait` after `from`.
///
/// # Errors
///
/// Fails when the date is past the last date spottor can hold.
pub fn after(from: Date, wait: Wait) -> Result<Date, DateOverflow> {
    let days = match wait {
        Wait::Days(n) => i64::from(n),
        Wait::Weeks(n) => i64::from(n) * 7,
    };
    jiff::Span::new()
        .try_days(days)
        .and_then(|span| from.checked_add(span))
        .map_err(|_| DateOverflow { from, wait })
}

/// `[review]`.
///
/// ```toml
/// [review]
/// weak_below = "medium"          # grounds graded below this are weak
/// escalate_after = "2w"          # a deferral back this long is an error (off when left out)
/// [review.points]                # the wait before a grade comes back, by confidence
/// low = "4w"
/// [review.kinds.assumption]      # the same, for one kind
/// low = "2w"
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ReviewSection {
    /// A ground graded below this confidence is weak.
    pub weak_below: Confidence,
    /// The wait before a grade comes back, by confidence (over the built-in waits).
    pub points: BTreeMap<Confidence, Wait>,
    /// The same, for one kind (over `points`).
    pub kinds: BTreeMap<ItemKind, BTreeMap<Confidence, Wait>>,
    /// How long a deferral may stay back before it is an error; never when unset.
    pub escalate_after: Option<Wait>,
}

impl Default for ReviewSection {
    fn default() -> Self {
        ReviewSection {
            weak_below: Confidence::Medium,
            points: BTreeMap::new(),
            kinds: BTreeMap::new(),
            escalate_after: None,
        }
    }
}

/// The built-in wait for a confidence: the lower the confidence, the sooner.
pub fn built_in_wait(confidence: Confidence) -> Wait {
    match confidence {
        Confidence::VeryLow => Wait::Weeks(2),
        Confidence::Low => Wait::Weeks(4),
        Confidence::Medium => Wait::Weeks(12),
        Confidence::High => Wait::Weeks(26),
        Confidence::VeryHigh => Wait::Weeks(52),
    }
}

impl ReviewSection {
    /// The wait for a grade of this kind and confidence: the kind's entry, else the spec-wide
    /// entry, else the built-in wait.
    pub fn wait(&self, kind: ItemKind, confidence: Confidence) -> Wait {
        self.kinds
            .get(&kind)
            .and_then(|k| k.get(&confidence))
            .or_else(|| self.points.get(&confidence))
            .copied()
            .unwrap_or(built_in_wait(confidence))
    }

    /// The review point a grade gets when its author names none.
    ///
    /// # Errors
    ///
    /// Fails when the wait from today is past the last date spottor can hold.
    pub fn default_point(
        &self,
        kind: ItemKind,
        confidence: Confidence,
        today: Date,
    ) -> Result<Point, DateOverflow> {
        after(today, self.wait(kind, confidence)).map(Point::Date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_entry_beats_the_spec_entry_which_beats_the_built_in_wait() {
        let s: ReviewSection = toml::from_str(
            "weak_below = \"low\"\n[points]\nlow = \"3w\"\nhigh = \"10d\"\n[kinds.assumption]\nlow = \"1w\"\n",
        )
        .unwrap();
        assert_eq!(s.weak_below, Confidence::Low);
        assert_eq!(
            s.wait(ItemKind::Assumption, Confidence::Low),
            Wait::Weeks(1)
        );
        assert_eq!(s.wait(ItemKind::Report, Confidence::Low), Wait::Weeks(3));
        assert_eq!(s.wait(ItemKind::Report, Confidence::High), Wait::Days(10));
        assert_eq!(
            s.wait(ItemKind::Report, Confidence::Medium),
            built_in_wait(Confidence::Medium)
        );
        let today = Date::constant(2026, 11, 25);
        assert_eq!(
            s.default_point(ItemKind::Assumption, Confidence::Low, today),
            Ok(Point::Date(Date::constant(2026, 12, 2)))
        );
    }

    #[test]
    fn an_unknown_key_in_review_is_refused() {
        assert!(toml::from_str::<ReviewSection>("weak = \"low\"\n").is_err());
    }
}
