//! Reports: the decisions an agent took for a human, least sure first; what each mode later
//! cost; the active time of each human.

use std::collections::BTreeMap;

use jiff::{SignedDuration, Timestamp};
use serde::Serialize;

use crate::model::Spec;
use crate::model::activity::ActivityLog;
use crate::model::grade::Assessment;
use crate::model::history::{Mode, WriteAct};
use crate::model::id::DecisionId;
use crate::model::kinds::Risk;
use crate::model::lifecycle::{Lifecycle, RetireCause};

use super::activity::active_time;
use super::config::Timeout;

/// A decision an agent took for a human.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OnBehalfRow {
    /// The decision.
    pub id: DecisionId,
    /// Its title.
    pub title: String,
    /// The human it was taken for.
    pub of: String,
    /// How sure the agent is that the human would have chosen it.
    pub assessment: Assessment,
    /// The risk of its area.
    pub area_risk: Option<Risk>,
    /// Why.
    pub why: String,
}

/// The order of sureness: confidence, then likelihood (none before any).
fn sureness(
    a: Assessment,
) -> (
    crate::model::grade::Confidence,
    Option<crate::model::grade::Likelihood>,
) {
    (a.confidence(), a.likelihood())
}

/// The live decisions an agent took for a human, least sure first, then the riskier area first.
pub fn on_behalf(spec: &Spec) -> Vec<OnBehalfRow> {
    let mut rows: Vec<OnBehalfRow> = spec
        .decisions
        .iter()
        .filter(|(_, d)| !matches!(d.core.status, Lifecycle::Retired { .. }))
        .filter_map(|(id, d)| {
            let ob = d.on_behalf.as_ref()?;
            Some(OnBehalfRow {
                id: id.clone(),
                title: d.core.title.clone(),
                of: ob.of.clone(),
                assessment: ob.grade.assessment,
                area_risk: spec.areas.get(id.area()).map(|e| e.area.risk),
                why: ob.why.clone(),
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        sureness(a.assessment)
            .cmp(&sureness(b.assessment))
            .then(b.area_risk.cmp(&a.area_risk))
            .then(a.id.cmp(&b.id))
    });
    rows
}

/// A mode as the cost report groups it: the rung with its order; every unknown mode as one.
fn mode_key(m: &Mode) -> String {
    match m {
        Mode::Unknown(_) => "unknown".to_owned(),
        other => other.to_string(),
    }
}

/// What the items written at one mode later cost.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ModeCost {
    /// Items created at this mode.
    pub items: u64,
    /// Of those, items amended after they were created.
    pub amended: u64,
    /// Of those, items retired, by cause.
    pub retired: BTreeMap<String, u64>,
    /// Of those, items amended or retired (each item once).
    pub changed: u64,
}

impl ModeCost {
    /// The share of the items that changed later, in percent; `None` with no items.
    pub fn share_changed(&self) -> Option<u64> {
        (self.changed * 100).checked_div(self.items)
    }

    /// All retired, whatever the cause.
    pub fn retired_total(&self) -> u64 {
        self.retired.values().sum()
    }
}

/// The cost report: per mode, and how many items changed later of each.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Costs {
    /// Per mode (by its text).
    pub modes: BTreeMap<String, ModeCost>,
    /// Items with no creation write (made before writes were recorded).
    pub unrecorded: u64,
}

fn cause_name(c: &RetireCause) -> &'static str {
    match c {
        RetireCause::SupersededBy(_) => "superseded",
        RetireCause::Deleted => "deleted",
        RetireCause::Answered => "answered",
        RetireCause::Finished => "finished",
        RetireCause::Abandoned => "abandoned",
        RetireCause::Refuted => "refuted",
        RetireCause::Other(_) => "other",
    }
}

/// Total the items of each mode (the mode of the write that created them) with how many were
/// amended or retired later.
pub fn costs(spec: &Spec) -> Costs {
    let mut c = Costs::default();
    for (_, item) in spec.items() {
        let core = item.core();
        let Some(i) = core.writes.iter().position(|w| w.act == WriteAct::Created) else {
            c.unrecorded += 1;
            continue;
        };
        let key = mode_key(&core.writes[i].mode);
        let m = c.modes.entry(key).or_default();
        m.items += 1;
        let amended = core.writes[i + 1..]
            .iter()
            .any(|w| w.act == WriteAct::Amended);
        if amended {
            m.amended += 1;
        }
        let retired = match &core.status {
            Lifecycle::Retired { cause, .. } => Some(cause_name(cause)),
            _ => None,
        };
        if let Some(cause) = retired {
            *m.retired.entry(cause.to_owned()).or_default() += 1;
        }
        if amended || retired.is_some() {
            m.changed += 1;
        }
    }
    c
}

/// The active time of each human from the log, open periods counted until `now`.
pub fn active(
    log: &ActivityLog,
    timeout: Timeout,
    now: Timestamp,
) -> BTreeMap<String, SignedDuration> {
    active_time(log, timeout, now)
}

/// A duration as hours and minutes.
pub fn hours_minutes(d: SignedDuration) -> String {
    let mins = d.as_secs() / 60;
    format!("{}h{:02}m", mins / 60, mins % 60)
}
