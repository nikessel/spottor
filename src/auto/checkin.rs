//! Check-ins: which areas they cover, which of an area's items no check-in covers at their
//! revision, and when an area is due one. The setting is in the spec (`"checkins"`); an area is
//! covered when the setting names it or when the policy of its risk asks for check-ins.

use std::collections::BTreeMap;

use crate::diag::{Code, Ctx, Diagnostic, Registry, Subject};
use crate::model::Spec;
use crate::model::checkins::{Checkins, DueDoes};
use crate::model::id::{AreaCode, ItemId};
use crate::model::revision::Revision;
use crate::store::layout::{AREA_JSON, area_path};
use crate::store::repo::SPEC_FILE;

/// Register the pass.
pub fn register(r: &mut Registry) {
    r.register("auto-checkin-due", due_areas);
}

/// Why check-ins cover an area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Covered {
    /// The setting names it.
    pub named: bool,
    /// The policy of its risk asks for check-ins.
    pub by_policy: bool,
}

/// One covered area: why, its live items that no check-in covers at their revision, and whether
/// they reach the number the setting sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaCoverage {
    /// The area.
    pub area: AreaCode,
    /// Why it is covered.
    pub why: Covered,
    /// Its live items that no live check-in covers at their revision now, in id order.
    pub uncovered: Vec<ItemId>,
    /// Whether it is due a check-in.
    pub due: bool,
}

/// The areas check-ins cover, with why: named in the setting, or of a risk whose policy asks for
/// check-ins. Empty when check-ins are off. A named area the spec does not hold is left out.
pub fn covered_areas(spec: &Spec) -> BTreeMap<AreaCode, Covered> {
    let Some(set) = &spec.file.checkins else {
        return BTreeMap::new();
    };
    spec.areas
        .iter()
        .filter_map(|(code, entry)| {
            let why = Covered {
                named: set.areas.contains(code),
                by_policy: spec
                    .file
                    .policies
                    .get(&entry.area.risk)
                    .is_some_and(|p| p.checkins),
            };
            (why.named || why.by_policy).then(|| (code.clone(), why))
        })
        .collect()
}

/// The revision each item has in a live check-in of the owner's understanding covering it, any
/// one of them. The review a release starts asks about lock-in, not understanding: it counts not.
fn covered_at(spec: &Spec) -> BTreeMap<&ItemId, Vec<&Revision>> {
    let mut out: BTreeMap<&ItemId, Vec<&Revision>> = BTreeMap::new();
    for c in spec.check_ins.values() {
        if c.core.status.is_retired()
            || !matches!(c.of, crate::model::kinds::CheckInOf::Understanding(_))
        {
            continue;
        }
        for (id, at) in &c.covers {
            out.entry(id).or_default().push(at);
        }
    }
    out
}

/// The live items of an area that no live check-in covers at their revision now.
pub fn uncovered(spec: &Spec, area: &AreaCode) -> Vec<ItemId> {
    let at = covered_at(spec);
    spec.items()
        .filter(|(id, item)| id.area() == Some(area) && !item.core().status.is_retired())
        .filter(|(id, item)| {
            let now = item.revision();
            !at.get(id).is_some_and(|revs| revs.contains(&&now))
        })
        .map(|(id, _)| id)
        .collect()
}

/// Each covered area with its uncovered items and whether it is due, with the setting; `None`
/// when check-ins are off.
pub fn coverage(spec: &Spec) -> Option<(&Checkins, Vec<AreaCoverage>)> {
    let set = spec.file.checkins.as_ref()?;
    let areas = covered_areas(spec)
        .into_iter()
        .map(|(area, why)| {
            let uncovered = uncovered(spec, &area);
            // A u32 always fits a usize on the targets spottor builds for.
            let due = uncovered.len() >= set.due_after.get() as usize;
            AreaCoverage {
                area,
                why,
                uncovered,
                due,
            }
        })
        .collect();
    Some((set, areas))
}

/// The line that says an area is due a check-in.
fn due_line(set: &Checkins, a: &AreaCoverage) -> String {
    format!(
        "area {} is due a check-in: no check-in covers {} of its items at their revision now (the spec sets {})",
        a.area,
        a.uncovered.len(),
        set.due_after
    )
}

/// The notes due check-ins make, one per due area, where the setting says a note (or a warning,
/// whose note follows each write).
pub fn notes(spec: &Spec, on_write: bool) -> Vec<String> {
    let Some((set, areas)) = coverage(spec) else {
        return Vec::new();
    };
    let wanted = match set.due {
        DueDoes::Note => true,
        DueDoes::Warning => on_write,
        DueDoes::Nothing => false,
    };
    if !wanted {
        return Vec::new();
    }
    areas
        .iter()
        .filter(|a| a.due)
        .map(|a| {
            format!(
                "note: {}; go over them with the owner, then record it with `spottor new check-in --covers {}`",
                due_line(set, a),
                a.area
            )
        })
        .collect()
}

/// Each area due a check-in, where the setting says a warning.
pub fn due_areas(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let Some((set, areas)) = coverage(spec) else {
        return Vec::new();
    };
    if set.due != DueDoes::Warning {
        return Vec::new();
    }
    areas
        .iter()
        .filter(|a| a.due)
        .map(|a| {
            Diagnostic::new(Code::CheckinDue, Subject::Area(a.area.clone()), due_line(set, a))
                .at(ctx.spec_dir.join(area_path(&a.area)).join(AREA_JSON))
                .help(format!(
                    "go over the area with the owner, then record it with `spottor new check-in --covers {}`; the setting is in {SPEC_FILE}",
                    a.area
                ))
        })
        .collect()
}
