//! Review points, events and deferrals: how a wait names when it ends.

use std::collections::BTreeMap;
use std::fmt;

use jiff::civil::Date;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::grade::Confidence;
use super::id::{AreaCode, ItemId, ReportId};
use super::text::NonEmptyText;

/// A point in time at which something comes back: a date or an event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Point {
    /// A calendar date.
    Date(Date),
    /// An event.
    Event(Event),
}

/// A state an event can wait for an item to reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateReached {
    /// The item is accepted (active).
    Active,
    /// The item is retired, for any cause.
    Retired,
    /// A question is answered.
    Answered,
    /// A spike is finished.
    Finished,
    /// An assumption is confirmed.
    Confirmed,
    /// An assumption is refuted.
    Refuted,
}

/// One kind of event, reused wherever something waits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    /// An item reaches a state.
    Reaches {
        /// The item.
        item: ItemId,
        /// The state.
        state: StateReached,
    },
    /// A report is written (becomes active).
    ReportWritten {
        /// The report.
        report: ReportId,
    },
    /// The grade of an item reaches a confidence.
    GradeReaches {
        /// The graded item.
        item: ItemId,
        /// The confidence to reach.
        confidence: Confidence,
    },
    /// Every requirement in force in an area is built.
    AreaBuilt {
        /// The area.
        area: AreaCode,
    },
    /// A deferral of an act comes back.
    DeferralBack {
        /// What is deferred.
        target: DeferTarget,
        /// The act.
        act: Act,
    },
    /// A named event, declared in `spec.json` and fired by hand.
    Named {
        /// Its name.
        name: EventName,
    },
}

/// The name of a hand-fired event: lower-case words joined by `-`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventName(String);

/// Why an event name does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not an event name: lower-case letters, digits and single dashes, as `second-user`"
)]
pub struct EventNameError(String);

impl EventName {
    /// Parse a name.
    ///
    /// # Errors
    ///
    /// Fails when the name is empty or is not words of lower-case letters and digits joined by
    /// single dashes.
    pub fn parse(s: &str) -> Result<EventName, EventNameError> {
        let ok = !s.is_empty()
            && s.split('-').all(|w| {
                !w.is_empty()
                    && w.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            });
        if ok {
            Ok(EventName(s.to_owned()))
        } else {
            Err(EventNameError(s.to_owned()))
        }
    }

    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EventName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for EventName {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for EventName {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        EventName::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// A named event as declared in `spec.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedEvent {
    /// Where to look to know it happened.
    pub how_you_will_know: String,
    /// The date by which whatever waits on it comes back anyway.
    pub backstop: Date,
    /// When it was fired, once it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fired: Option<Date>,
}

/// The named events of a spec.
pub type NamedEvents = BTreeMap<EventName, NamedEvent>;

/// An act that can be deferred.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Decide (a question, a proposed item).
    Decide,
    /// Build (the code of a requirement or an area).
    Build,
    /// Review (a due item: a snooze).
    Review,
    /// Refine (write the children of a need or requirement).
    Refine,
}

/// What a deferral defers: an item or an area as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeferTarget {
    /// One item.
    Item(ItemId),
    /// An area as a whole.
    Area(AreaCode),
}

/// A wait on one act of an item or area, held by the item (or `area.json`) it defers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deferral {
    /// The act that waits.
    pub act: Act,
    /// When it comes back.
    pub until: Point,
    /// One sentence on why.
    pub reason: NonEmptyText,
}
