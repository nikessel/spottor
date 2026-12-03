//! The automation checks: items above a lowered ceiling, unknown modes under a ceiling, working
//! modes above their ceilings, overlapping periods, `[activity]`.

use crate::diag::{Code, Ctx, Diagnostic, Registry, Subject};
use crate::model::Spec;
use crate::model::activity::{ACTIVITY_LOG, Activity, Period, PeriodState};
use crate::model::history::{Mode, Rung, WriteAct, WriteRecord};
use crate::model::id::ItemId;
use crate::model::lifecycle::Lifecycle;
use crate::model::point::Act;
use crate::store::layout::{AREA_JSON, area_path, item_path};
use crate::store::repo::SPEC_FILE;
use crate::write::Touch;

use super::activity::overlaps;
use super::ceiling::{holds_its_own, in_force, limits};
use super::config::ActivitySection;

/// Register the passes.
pub fn register(r: &mut Registry) {
    r.register("auto-above-ceiling", above_ceiling);
    r.register("auto-unknown-mode", unknown_under_ceiling);
    r.register("auto-work-above-ceiling", work_above_ceiling);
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

/// Each live item whose last content write is at an unknown mode, with no review at a known mode
/// since, and each live requirement naming code of unknown mode, where the ceiling is below
/// autonomous.
pub fn unknown_under_ceiling(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let below = |touch: Touch| {
        let ceiling = limits(spec, &touch).resolved.ceiling;
        (ceiling < Rung::Autonomous).then_some(ceiling)
    };
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        let core = item.core();
        if core.status.is_retired() {
            continue;
        }
        let Some(i) = core
            .writes
            .iter()
            .rposition(|w| matches!(w.act, WriteAct::Created | WriteAct::Amended))
        else {
            continue;
        };
        let w = &core.writes[i];
        let known_since = core.writes[i + 1..]
            .iter()
            .any(|r| r.act == WriteAct::Reviewed && r.mode.rung().is_some());
        if !matches!(w.mode, Mode::Unknown(_)) || known_since {
            continue;
        }
        if let Some(ceiling) = below(Touch::Item(id.clone(), w.act)) {
            out.push(unknown(
                ctx,
                &id,
                format!(
                    "{id} was written at mode {} on {}, under the ceiling {}",
                    w.mode,
                    w.date,
                    ceiling.as_str()
                ),
            ));
        }
    }
    for (sel, record) in &spec.code {
        if !matches!(record.mode, Mode::Unknown(_)) {
            continue;
        }
        for (rid, req) in spec.naming(sel) {
            if req.core.status.is_retired() {
                continue;
            }
            let id = ItemId::Requirement(rid.clone());
            if let Some(ceiling) = below(Touch::Item(id.clone(), WriteAct::Linked)) {
                out.push(unknown(
                    ctx,
                    &id,
                    format!(
                        "{id} names {} at code mode {}, under the ceiling {}",
                        sel.0,
                        record.mode,
                        ceiling.as_str()
                    ),
                ));
            }
        }
    }
    out
}

/// Each scope of the setup whose working mode in force is above its ceiling in force: the setup
/// asks for work that no write may take. A scope is reported where the clash starts, not again in
/// a scope under it that holds the same two values.
pub fn work_above_ceiling(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let all = in_force(spec);
    let clash = |f: &super::ceiling::InForce| f.work.rung() > f.ceiling;
    let mut out = Vec::new();
    for (scope, f) in &all {
        if !clash(f) || !holds_its_own(&all, scope) {
            continue;
        }
        let (subject, at, amend) = match scope.area {
            Some(a) => (
                Subject::Area(a.clone()),
                ctx.spec_dir.join(area_path(a)).join(AREA_JSON),
                format!("amend area {a}"),
            ),
            None => (
                Subject::Spec,
                ctx.spec_dir.join(SPEC_FILE),
                "amend spec".to_owned(),
            ),
        };
        let kind = scope
            .kind
            .map(|k| format!(" --kind {}", k.name()))
            .unwrap_or_default();
        out.push(
            Diagnostic::new(
                Code::WorkAboveCeiling,
                subject,
                format!(
                    "the working mode of {scope} is {}, above its ceiling {}",
                    f.work,
                    f.ceiling.as_str()
                ),
            )
            .at(at)
            .help(format!(
                "set a working mode at or below {} (`spottor {amend}{kind} --work WORK`), or ask the owner whether to raise the ceiling",
                f.ceiling.as_str()
            )),
        );
    }
    out
}

fn unknown(ctx: &Ctx<'_>, id: &ItemId, message: String) -> Diagnostic {
    Diagnostic::new(
        Code::UnknownModeUnderCeiling,
        Subject::Item(id.clone()),
        message,
    )
    .at(ctx.spec_dir.join(item_path(id)))
    .help("record the mode it was written at: review it at a known mode (`spottor review --mode`), or for code `spottor anchor --code-mode`")
    .about(Act::Review)
}

fn shown(p: &Period) -> String {
    match p.state {
        PeriodState::Open { .. } => format!("{} (open)", p.start),
        PeriodState::Ended { at, .. } => format!("{} to {at}", p.start),
    }
}

/// The activity log: overlapping periods of one owner; a wrong `[activity]` section.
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
                    a.owner,
                    shown(&a),
                    shown(&b)
                ),
            )
            .at(path.clone())
            .help("a merge brought work done in two places at once; correct the times by hand")
        })
        .collect()
}
