//! Loosening: a write that eases a limit spottor holds the agent to (a ceiling raised or unset, a
//! working mode raised, a risk lowered, a field of a risk policy eased or the policy dropped, the
//! check-ins eased or turned off, an item unlocked). The transaction refuses it unless the write passes
//! `--loosen`, and then records an act of its own on what it loosened. A write whose changes only
//! tighten such limits is held to no ceiling: an agent may always ask for less autonomy.

use std::fmt;

use crate::model::grade::Confidence;
use crate::model::history::{Rung, WorkMode, WriteAct};
use crate::model::id::{AreaCode, ItemId};
use crate::model::lock::{self, Lock};
use crate::model::policy::{Policy, days};
use crate::model::setup::{AreaAutonomy, AutonomySetup};
use crate::model::{ItemKind, Spec};
use crate::view::text::risk;
use crate::write::Touch;

/// One limit a write eases, from what to what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loosening {
    /// Where the loosening is recorded, with the act [`WriteAct::Loosened`].
    pub touch: Touch,
    /// The limit, in words: `the ceiling of decisions in area STORE`.
    pub what: String,
    /// Its value before, in words (`unset` when the layer set none).
    pub from: String,
    /// Its value after, in words.
    pub to: String,
}

impl fmt::Display for Loosening {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {} to {}", self.what, self.from, self.to)
    }
}

/// A layer of the setup: the spec or an area, the whole of it or one kind in it.
type Scope<'a> = (Option<&'a AreaCode>, Option<ItemKind>);

fn scope_words((area, kind): Scope<'_>) -> String {
    let place = match area {
        Some(a) => format!("area {a}"),
        None => "the spec".to_owned(),
    };
    match kind {
        Some(k) => format!("{k}s in {place}"),
        None => place,
    }
}

fn touch_of(area: Option<&AreaCode>) -> Touch {
    match area {
        Some(a) => Touch::Area(a.clone(), WriteAct::Loosened),
        None => Touch::Setup(WriteAct::Loosened),
    }
}

fn word<T: fmt::Display>(v: Option<T>) -> String {
    v.map_or_else(|| "unset".to_owned(), |v| v.to_string())
}

/// A ceiling is a limit wherever it is set: raising one, or unsetting it, loosens, even where a
/// stricter layer holds for now (it would hold no more once that layer is raised).
fn ceiling(
    out: &mut Vec<Loosening>,
    area: Option<&AreaCode>,
    what: String,
    b: Option<Rung>,
    a: Option<Rung>,
) {
    if rises(b, a) {
        out.push(Loosening {
            touch: touch_of(area),
            what,
            from: word(b.map(Rung::as_str)),
            to: word(a.map(Rung::as_str)),
        });
    }
}

/// The scopes a layer of the working mode reaches, as (area, kind): the most specific layer
/// holds, so a layer reaches every scope under it.
fn reached<'a>(scope: Scope<'a>, areas: &[&'a AreaCode]) -> Vec<Scope<'a>> {
    let kinds: Vec<Option<ItemKind>> = match scope.1 {
        Some(k) => vec![Some(k)],
        None => std::iter::once(None)
            .chain(ItemKind::ALL.map(Some))
            .collect(),
    };
    let places: Vec<Option<&AreaCode>> = match scope.0 {
        Some(a) => vec![Some(a)],
        None => std::iter::once(None)
            .chain(areas.iter().copied().map(Some))
            .collect(),
    };
    places
        .into_iter()
        .flat_map(|p| kinds.iter().map(move |k| (p, *k)))
        .collect()
}

/// The setup of the spec with the autonomy of each area (empty where the area is new).
struct Side<'a> {
    setup: &'a AutonomySetup,
    spec: &'a Spec,
}

impl Side<'_> {
    fn area(&self, code: Option<&AreaCode>) -> Option<AreaAutonomy> {
        code.map(|c| {
            self.spec
                .areas
                .get(c)
                .map(|e| e.area.autonomy.clone())
                .unwrap_or_default()
        })
    }

    fn work_in(&self, (area, kind): Scope<'_>) -> WorkMode {
        self.setup.resolve_work(kind, self.area(area).as_ref())
    }

    /// The working mode a layer sets itself, if any.
    fn work_at(&self, (area, kind): Scope<'_>) -> Option<WorkMode> {
        match (self.area(area), kind) {
            (None, None) => Some(self.setup.work),
            (None, Some(k)) => self.setup.kinds.get(&k).and_then(|l| l.work),
            (Some(a), None) => a.work,
            (Some(a), Some(k)) => a.kinds.get(&k).and_then(|l| l.work),
        }
    }

    /// The ceiling a layer sets itself, if any.
    fn ceiling_at(&self, (area, kind): Scope<'_>) -> Option<Rung> {
        match (self.area(area), kind) {
            (None, None) => Some(self.setup.ceiling),
            (None, Some(k)) => self.setup.kinds.get(&k).and_then(|l| l.ceiling),
            (Some(a), None) => a.ceiling,
            (Some(a), Some(k)) => a.kinds.get(&k).and_then(|l| l.ceiling),
        }
    }

    fn context_ceiling(&self, area: Option<&AreaCode>) -> Option<Rung> {
        match self.area(area) {
            None => self.setup.context.ceiling,
            Some(a) => a.context.ceiling,
        }
    }
}

/// Every limit on the agent that `after` eases against `before`: the ceilings and working modes of
/// the spec, its kinds, its areas and their kinds, the ceilings of context, the risk policies, and
/// the risk of each area and requirement. An area or requirement new in `after` eases nothing of its own, but an
/// area's working mode is held to the one it would have had without it.
pub fn loosenings(before: &Spec, after: &Spec) -> Vec<Loosening> {
    let b = Side {
        setup: &before.file.autonomy,
        spec: before,
    };
    let a = Side {
        setup: &after.file.autonomy,
        spec: after,
    };
    let areas: Vec<&AreaCode> = after.areas.keys().collect();
    let places = std::iter::once(None).chain(areas.iter().copied().map(Some));
    let mut out = Vec::new();
    for place in places {
        let scopes = std::iter::once(None).chain(ItemKind::ALL.map(Some));
        for scope in scopes.map(|k| (place, k)) {
            ceiling(
                &mut out,
                place,
                format!("the ceiling of {}", scope_words(scope)),
                b.ceiling_at(scope),
                a.ceiling_at(scope),
            );
            let (from, to) = (b.work_at(scope), a.work_at(scope));
            if from != to
                && reached(scope, &areas)
                    .into_iter()
                    .any(|s| a.work_in(s) > b.work_in(s))
            {
                out.push(Loosening {
                    touch: touch_of(place),
                    what: format!("the working mode of {}", scope_words(scope)),
                    from: word(from),
                    to: word(to),
                });
            }
        }
        ceiling(
            &mut out,
            place,
            format!("the ceiling of context in {}", scope_words((place, None))),
            b.context_ceiling(place),
            a.context_ceiling(place),
        );
    }
    policies(&mut out, before, after);
    checkins(&mut out, before, after);
    locks(&mut out, before, after);
    for (code, entry) in &after.areas {
        if let Some(old) = before.areas.get(code)
            && entry.area.risk < old.area.risk
        {
            out.push(Loosening {
                touch: Touch::Area(code.clone(), WriteAct::Loosened),
                what: format!("the risk of area {code}"),
                from: risk(old.area.risk).to_owned(),
                to: risk(entry.area.risk).to_owned(),
            });
        }
    }
    for (id, req) in &after.requirements {
        if let Some(old) = before.requirements.get(id)
            && req.risk < old.risk
        {
            out.push(Loosening {
                touch: Touch::Item(ItemId::Requirement(id.clone()), WriteAct::Loosened),
                what: format!("the risk of {id}"),
                from: risk(old.risk).to_owned(),
                to: risk(req.risk).to_owned(),
            });
        }
    }
    out
}

/// Each field of a risk policy that `after` eases against `before`: a ceiling or working mode
/// raised or unset, a lint level lowered or dropped, a confidence lowered, a flag turned off, an
/// interval of review made longer or unset; a policy dropped eases every field it set.
fn policies(out: &mut Vec<Loosening>, before: &Spec, after: &Spec) {
    let empty = Policy::default();
    for (level, b) in &before.file.policies {
        let a = after.file.policies.get(level).unwrap_or(&empty);
        let mut push = |field: &str, from: String, to: String| {
            out.push(Loosening {
                touch: Touch::Setup(WriteAct::Loosened),
                what: format!("the {field} of the policy of risk {}", risk(*level)),
                from,
                to,
            });
        };
        if rises(b.ceiling, a.ceiling) {
            push(
                "ceiling",
                word(b.ceiling.map(Rung::as_str)),
                word(a.ceiling.map(Rung::as_str)),
            );
        }
        if rises(b.work, a.work) {
            push("working mode", word(b.work), word(a.work));
        }
        for (key, was) in &b.lints {
            let now = a.lints.get(key);
            if now.is_none_or(|n| n < was) {
                push(
                    &format!("level of `{key}`"),
                    was.as_str().to_owned(),
                    word(now.map(|n| n.as_str())),
                );
            }
        }
        let (be, ae) = (&b.evidence, &a.evidence);
        if ae.grounds < be.grounds {
            push(
                "confidence of grounds",
                word(be.grounds.map(Confidence::as_str)),
                word(ae.grounds.map(Confidence::as_str)),
            );
        }
        for (field, was, now) in [
            ("owner's own decisions", be.owner_decides, ae.owner_decides),
            ("full context", be.full_context, ae.full_context),
            ("check-ins", b.checkins, a.checkins),
        ] {
            if was && !now {
                push(field, "on".to_owned(), "off".to_owned());
            }
        }
        let longer = match (b.review_every, a.review_every) {
            (Some(bw), Some(aw)) => days(aw) > days(bw),
            (Some(_), None) => true,
            (None, _) => false,
        };
        if longer {
            push(
                "interval of review",
                word(b.review_every),
                word(a.review_every),
            );
        }
        if b.release_review.is_some() && a.release_review < b.release_review {
            push(
                "reviewer of releases",
                word(b.release_review),
                word(a.release_review),
            );
        }
    }
}

/// Each part of the check-ins that `after` eases against `before`: turned off, an area no longer
/// named, more uncovered items before one is due, or less done when one is due.
fn checkins(out: &mut Vec<Loosening>, before: &Spec, after: &Spec) {
    let Some(b) = &before.file.checkins else {
        return;
    };
    let mut push = |what: String, from: String, to: String| {
        out.push(Loosening {
            touch: Touch::Setup(WriteAct::Loosened),
            what,
            from,
            to,
        });
    };
    let Some(a) = &after.file.checkins else {
        push(
            "the check-ins".to_owned(),
            "on".to_owned(),
            "off".to_owned(),
        );
        return;
    };
    for code in b.areas.difference(&a.areas) {
        push(
            format!("the check-ins of area {code}"),
            "named".to_owned(),
            "not named".to_owned(),
        );
    }
    if a.due_after > b.due_after {
        push(
            "the uncovered items before a check-in is due".to_owned(),
            b.due_after.to_string(),
            a.due_after.to_string(),
        );
    }
    if a.due < b.due {
        push(
            "what a due check-in does".to_owned(),
            b.due.as_str().to_owned(),
            a.due.as_str().to_owned(),
        );
    }
}

/// Each decision or requirement whose lock `after` takes off: a change to it then needs no
/// particular release.
fn locks(out: &mut Vec<Loosening>, before: &Spec, after: &Spec) {
    let ids = before
        .decisions
        .keys()
        .cloned()
        .map(ItemId::Decision)
        .chain(before.requirements.keys().cloned().map(ItemId::Requirement));
    for id in ids {
        let held = |spec: &Spec| lock::of(spec, &id).and_then(|(_, l)| l.cloned());
        // A release drops the lock of a retired item it ships: nothing is left to change.
        let retired = after
            .item(&id)
            .is_some_and(|i| i.core().status.is_retired());
        if retired {
            continue;
        }
        if let (Some(was), Some((_, None))) = (held(before), lock::of(after, &id)) {
            out.push(Loosening {
                touch: Touch::Item(id.clone(), WriteAct::Loosened),
                what: format!("the lock of {id}"),
                from: was.by.to_string(),
                to: "unlocked".to_owned(),
            });
        }
    }
}

/// Whether a lock is only put on: none before, one after.
fn locks_or_keeps(b: Option<&Lock>, a: Option<&Lock>) -> bool {
    a == b || (b.is_none() && a.is_some())
}

/// Whether a strictest-is-lowest limit rises: raised, or unset where it was set.
fn rises<T: Ord>(b: Option<T>, a: Option<T>) -> bool {
    match (b, a) {
        (Some(b), Some(a)) => a > b,
        (Some(_), None) => true,
        (None, _) => false,
    }
}

/// Whether what `touch` names changed only in its limits, and only to tighten them: such a
/// write is held to no ceiling. `loosened` is what [`loosenings`] found for the write.
pub fn only_tightens(before: &Spec, after: &Spec, touch: &Touch, loosened: &[Loosening]) -> bool {
    let target = |t: &Touch| match t {
        Touch::Item(id, _) => Touch::Item(id.clone(), WriteAct::Loosened),
        Touch::Area(c, _) => Touch::Area(c.clone(), WriteAct::Loosened),
        Touch::Setup(_) => Touch::Setup(WriteAct::Loosened),
    };
    if loosened.iter().any(|l| l.touch == target(touch)) {
        return false;
    }
    match touch {
        Touch::Setup(_) => {
            let (b, a) = (&before.file, &after.file);
            let mut rest = a.clone();
            rest.autonomy = b.autonomy.clone();
            rest.policies = b.policies.clone();
            rest.checkins = b.checkins.clone();
            rest.writes = b.writes.clone();
            (a.autonomy != b.autonomy || a.policies != b.policies || a.checkins != b.checkins)
                && rest == *b
                && after.dictionary == before.dictionary
        }
        Touch::Area(code, _) => {
            let (Some(b), Some(a)) = (before.areas.get(code), after.areas.get(code)) else {
                return false;
            };
            let mut rest = a.clone();
            rest.area.autonomy = b.area.autonomy.clone();
            rest.area.risk = b.area.risk;
            rest.area.writes = b.area.writes.clone();
            (a.area.autonomy != b.area.autonomy || a.area.risk != b.area.risk) && rest == *b
        }
        Touch::Item(ItemId::Requirement(id), _) => {
            let (Some(b), Some(a)) = (before.requirements.get(id), after.requirements.get(id))
            else {
                return false;
            };
            let mut rest = a.clone();
            rest.risk = b.risk;
            rest.locked.clone_from(&b.locked);
            rest.core.writes = b.core.writes.clone();
            (a.risk != b.risk || a.locked != b.locked)
                && locks_or_keeps(b.locked.as_ref(), a.locked.as_ref())
                && rest == *b
        }
        Touch::Item(ItemId::Decision(id), _) => {
            let (Some(b), Some(a)) = (before.decisions.get(id), after.decisions.get(id)) else {
                return false;
            };
            let mut rest = a.clone();
            rest.locked.clone_from(&b.locked);
            rest.core.writes = b.core.writes.clone();
            a.locked != b.locked
                && locks_or_keeps(b.locked.as_ref(), a.locked.as_ref())
                && rest == *b
        }
        Touch::Item(..) => false,
    }
}
