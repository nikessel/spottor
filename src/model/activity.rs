//! The activity log of a spec: the periods in which an owner was active, and the check-ins.
//!
//! One file, `activity.log`, one JSON object per line, merged by union in git. A period is one
//! line, named by its owner and its start; when a merge brings two versions of one period (an open
//! one and an ended one, say), reading keeps one, so a union merge never doubles a period.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::history::Author;

/// The file name of the activity log, in the spec directory.
pub const ACTIVITY_LOG: &str = "activity.log";

/// How a period ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndCause {
    /// The owner toggled activity off.
    Toggle,
    /// The timeout of the configuration passed with no toggle.
    Timeout,
    /// The owner began work on another spec.
    Switch,
}

/// Where a period stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeriodState {
    /// Still open; the timeout runs from the last toggle on.
    Open {
        /// The last time the owner toggled on (the start, or a later toggle that reset the timeout).
        renewed: Timestamp,
    },
    /// Ended.
    Ended {
        /// When.
        at: Timestamp,
        /// How.
        by: EndCause,
    },
}

/// A period in which an owner was active.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    /// The owner.
    pub owner: String,
    /// When it began.
    pub start: Timestamp,
    /// Open or ended.
    pub state: PeriodState,
}

/// A recorded check-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkin {
    /// Who checked in (a person, or an agent with the owner it works for).
    pub author: Author,
    /// When.
    pub at: Timestamp,
    /// How many writes above recommend the spec held at the check-in; later writes count from here.
    pub above_recommend: u64,
}

/// One line of the log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Entry {
    /// A period.
    Period(Period),
    /// A check-in.
    Checkin(Checkin),
}

/// Why the log does not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("line {line}: {message}")]
pub struct LogError {
    /// The line, from 1.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

/// The activity log: periods by owner and start, and check-ins in time order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActivityLog {
    /// Periods, one per owner and start.
    pub periods: BTreeMap<(String, Timestamp), Period>,
    /// Check-ins, oldest first.
    pub checkins: Vec<Checkin>,
}

/// The activity log as loaded with the spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Activity {
    /// Read (empty when the file is absent).
    Read(ActivityLog),
    /// The file is malformed; none of it is loaded, and nothing writes it until it reads.
    Malformed(LogError),
}

impl Default for Activity {
    fn default() -> Self {
        Activity::Read(ActivityLog::default())
    }
}

/// Of two versions of one period, the one to keep: an ended one over an open one, the earlier
/// end of two ended ones, the later renewal of two open ones.
fn later_version(a: Period, b: Period) -> Period {
    match (&a.state, &b.state) {
        (PeriodState::Ended { at: x, .. }, PeriodState::Ended { at: y, .. }) => {
            if y < x {
                b
            } else {
                a
            }
        }
        (PeriodState::Ended { .. }, PeriodState::Open { .. }) => a,
        (PeriodState::Open { .. }, PeriodState::Ended { .. }) => b,
        (PeriodState::Open { renewed: x }, PeriodState::Open { renewed: y }) => {
            if y > x {
                b
            } else {
                a
            }
        }
    }
}

impl ActivityLog {
    /// Read the log: one JSON object per line; blank lines are skipped.
    pub fn parse(text: &str) -> Result<ActivityLog, LogError> {
        let mut log = ActivityLog::default();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let entry: Entry = serde_json::from_str(line).map_err(|e| LogError {
                line: i + 1,
                message: e.to_string(),
            })?;
            log.add(entry);
        }
        log.checkins.sort_by_key(|c| c.at);
        log.checkins.dedup();
        Ok(log)
    }

    /// Add an entry; a second version of a known period is merged with the first.
    pub fn add(&mut self, entry: Entry) {
        match entry {
            Entry::Period(p) => self.put(p),
            Entry::Checkin(c) => {
                if !self.checkins.contains(&c) {
                    self.checkins.push(c);
                    self.checkins.sort_by_key(|c| c.at);
                }
            }
        }
    }

    /// Put a period, merged with any version already held.
    fn put(&mut self, p: Period) {
        let key = (p.owner.clone(), p.start);
        let kept = match self.periods.remove(&key) {
            Some(old) => later_version(old, p),
            None => p,
        };
        self.periods.insert(key, kept);
    }

    /// Replace a period outright (the tool's own change to it).
    pub fn replace(&mut self, p: Period) {
        self.periods.insert((p.owner.clone(), p.start), p);
    }

    /// The log as written: periods by start, then check-ins, each line one JSON object.
    pub fn render(&self) -> Result<String, serde_json::Error> {
        let mut entries: Vec<(Timestamp, Entry)> = self
            .periods
            .values()
            .map(|p| (p.start, Entry::Period(p.clone())))
            .chain(
                self.checkins
                    .iter()
                    .map(|c| (c.at, Entry::Checkin(c.clone()))),
            )
            .collect();
        entries.sort_by_key(|(t, _)| *t);
        let mut out = String::new();
        for (_, e) in entries {
            out.push_str(&serde_json::to_string(&e)?);
            out.push('\n');
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    fn open(start: &str, renewed: &str) -> Entry {
        Entry::Period(Period {
            owner: "nikessel".into(),
            start: t(start),
            state: PeriodState::Open {
                renewed: t(renewed),
            },
        })
    }

    #[test]
    fn a_union_merge_of_two_versions_of_a_period_reads_as_one() {
        let ended = Entry::Period(Period {
            owner: "nikessel".into(),
            start: t("2026-11-25T10:00:00Z"),
            state: PeriodState::Ended {
                at: t("2026-11-25T11:00:00Z"),
                by: EndCause::Toggle,
            },
        });
        let text = [
            serde_json::to_string(&open("2026-11-25T10:00:00Z", "2026-11-25T10:00:00Z")).unwrap(),
            serde_json::to_string(&ended).unwrap(),
        ]
        .join("\n");
        let log = ActivityLog::parse(&text).unwrap();
        assert_eq!(log.periods.len(), 1);
        assert!(matches!(
            log.periods.values().next().unwrap().state,
            PeriodState::Ended { .. }
        ));
        let again = ActivityLog::parse(&log.render().unwrap()).unwrap();
        assert_eq!(again, log);
    }

    #[test]
    fn a_bad_line_is_reported_with_its_number() {
        let text = format!(
            "{}\nnot json\n",
            serde_json::to_string(&open("2026-11-25T10:00:00Z", "2026-11-25T10:00:00Z")).unwrap()
        );
        assert_eq!(ActivityLog::parse(&text).unwrap_err().line, 2);
    }

    #[test]
    fn a_period_records_its_owner() {
        let line =
            serde_json::to_string(&open("2026-11-25T10:00:00Z", "2026-11-25T10:00:00Z")).unwrap();
        assert!(
            line.starts_with(r#"{"period":{"owner":"nikessel","#),
            "{line}"
        );
        let old = line.replace(r#""owner""#, r#""human""#);
        assert!(ActivityLog::parse(&old).is_err(), "{old}");
    }
}
