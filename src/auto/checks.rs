//! The automation checks: items above a lowered ceiling, overlapping periods, `[activity]`.

use crate::diag::{Code, Ctx, Diagnostic, Registry, Subject};
use crate::model::Spec;
use crate::model::activity::{ACTIVITY_LOG, Activity, Period, PeriodState};
use crate::model::history::{WriteAct, WriteRecord};
use crate::model::lifecycle::Lifecycle;
use crate::model::point::Act;
use crate::store::layout::item_path;
use crate::write::Touch;

use super::activity::overlaps;
use super::ceiling::limits;
use super::config::ActivitySection;

/// Register the passes.
pub fn register(r: &mut Registry) {
    r.register("auto-above-ceiling", above_ceiling);
    r.register("auto-activity", activity_log);
}

/// The last write that set what an item says, and whether a review came after it.
fn last_content_write(writes: &[WriteRecord]) -> Option<(&WriteRecord, bool)> {
    let i = writes
        .iter()
        .rposition(|w| matches!(w.act, WriteAct::Created | WriteAct::Amended))?;
    let reviewed = writes[i + 1..].iter().any(|w| w.act == WriteAct::Reviewed);
    Some((&writes[i], reviewed))
}

/// Each live item whose last content write is above the ceiling in force now, with no review
/// since: the ceiling was lowered after it was written, so it comes back for review.
pub fn above_ceiling(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        let core = item.core();
        if matches!(core.status, Lifecycle::Retired { .. }) {
            continue;
        }
        let Some((w, false)) = last_content_write(&core.writes) else {
            continue;
        };
        let l = limits(spec, &Touch::Item(id.clone(), w.act));
        if !l.is_above(&w.mode) {
            continue;
        }
        out.push(
            Diagnostic::new(
                Code::AboveCeiling,
                Subject::Item(id.clone()),
                format!(
                    "{id} was written at mode {} on {}, above its ceiling {} in force now",
                    w.mode,
                    w.date,
                    l.resolved.ceiling.as_str()
                ),
            )
            .at(ctx.spec_dir.join(item_path(&id)))
            .help("review it at a mode within the ceiling (`spottor review`), or amend it")
            .about(Act::Review),
        );
    }
    out
}

fn shown(p: &Period) -> String {
    match p.state {
        PeriodState::Open { .. } => format!("{} (open)", p.start),
        PeriodState::Ended { at, .. } => format!("{} to {at}", p.start),
    }
}

/// The activity log: overlapping periods of one human; a wrong `[activity]` section.
pub fn activity_log(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let path = ctx.spec_dir.join(ACTIVITY_LOG);
    let settings = match ActivitySection::of(ctx.config) {
        Ok(s) => s,
        Err(e) => {
            return vec![
                Diagnostic::new(Code::ActivityConfig, Subject::Spec, e.to_string())
                    .help("fix the [activity] section of spottor.toml (see docs/format.md)"),
            ];
        }
    };
    // A malformed log is reported where it is read.
    let Activity::Read(log) = &spec.activity else {
        return Vec::new();
    };
    overlaps(log, settings.timeout)
        .into_iter()
        .map(|(a, b)| {
            Diagnostic::new(
                Code::OverlappingPeriods,
                Subject::File(path.clone()),
                format!(
                    "two periods of {} overlap: {} and {}",
                    a.human,
                    shown(&a),
                    shown(&b)
                ),
            )
            .at(path.clone())
            .help("a merge brought work done in two places at once; correct the times by hand")
        })
        .collect()
}
