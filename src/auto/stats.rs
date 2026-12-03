//! Reports: the decisions an agent took for an owner, least sure first; the active time of each
//! owner.

use jiff::SignedDuration;
use serde::Serialize;

use crate::model::Spec;
use crate::model::grade::Assessment;
use crate::model::id::DecisionId;
use crate::model::kinds::Risk;
use crate::model::lifecycle::Lifecycle;

/// A decision an agent took for an owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OnBehalfRow {
    /// The decision.
    pub id: DecisionId,
    /// Its title.
    pub title: String,
    /// The owner it was taken for.
    pub of: String,
    /// How sure the agent is that the owner would have chosen it.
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

/// The live decisions an agent took for an owner, least sure first, then the riskier area first.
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

/// A duration as hours and minutes.
pub fn hours_minutes(d: SignedDuration) -> String {
    let mins = d.as_secs() / 60;
    format!("{}h{:02}m", mins / 60, mins % 60)
}
