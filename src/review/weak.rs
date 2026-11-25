//! Weak grounds: an item that rests on an assumption or report graded below the configured
//! confidence waits for the grade to grow, or records why it goes ahead.
//!
//! The wait is a deferral of the item whose point is the event of that grade reaching the level;
//! its backstop is the review point of the cited item's grade. The reason lives in the item's
//! review record, one sentence per weak ground.

use crate::model::Spec;
use crate::model::grade::Confidence;
use crate::model::id::ItemId;
use crate::model::link::Citations;
use crate::model::point::{Event, Point};
use crate::model::spec::ItemRef;

/// One weak ground an item rests on without a wait or a reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeakGround {
    /// The item resting on it.
    pub item: ItemId,
    /// The ground.
    pub ground: ItemId,
    /// The ground's confidence.
    pub confidence: Confidence,
}

fn grounds(item: ItemRef<'_>) -> Option<&Citations> {
    match item {
        ItemRef::Requirement(r) => Some(&r.cites),
        ItemRef::Decision(d) => Some(&d.grounds),
        _ => None,
    }
}

/// Whether the item waits for the grade of `ground` to reach `level` or above.
fn waits_for(core: &crate::model::kinds::Core, ground: &ItemId, level: Confidence) -> bool {
    core.deferrals.iter().any(|d| {
        matches!(&d.until, Point::Event(Event::GradeReaches { item, confidence })
            if item == ground && *confidence >= level)
    })
}

/// Every weak ground, below `weak_below`, that its item neither waits for nor explains.
pub fn unexplained(spec: &Spec, weak_below: Confidence) -> Vec<WeakGround> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        let core = item.core();
        if core.status.is_retired() {
            continue;
        }
        let Some(cites) = grounds(item) else { continue };
        for (ground, _) in cites.items() {
            let Some(confidence) = spec
                .item(&ground)
                .and_then(|g| g.assessment())
                .map(|a| a.confidence())
            else {
                continue;
            };
            if confidence >= weak_below
                || waits_for(core, &ground, weak_below)
                || core.review.weak_grounds.contains_key(&ground)
            {
                continue;
            }
            out.push(WeakGround {
                item: id.clone(),
                ground,
                confidence,
            });
        }
    }
    out
}
