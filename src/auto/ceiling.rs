//! The ceiling a write is held to: the strictest of the spec, the area, the kind, and the policies
//! of the risk of the area and of the item; and the working mode the owner asks for: the most
//! specific layer's, or a policy's where it is stricter, capped by that ceiling.

use std::collections::BTreeMap;
use std::fmt;

use crate::model::history::{Mode, Rung, WorkMode, WriteAct};
use crate::model::id::{AreaCode, ItemId};
use crate::model::kinds::Risk;
use crate::model::policy::Policy;
use crate::model::setup::Resolved;
use crate::model::{ItemKind, Spec};
use crate::store::layout::area_dir;
use crate::write::Touch;

/// Which layer set the ceiling that holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CeilingSource {
    /// The autonomy setup of the spec, its kinds, or the area's setup.
    Setup,
    /// The policy of the area's risk.
    AreaRisk(Risk),
    /// The policy of the item's own risk.
    ItemRisk(Risk),
}

/// The ceiling of a write, with where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// The strictest ceiling.
    pub resolved: Resolved,
    /// The layer that set the ceiling.
    pub source: CeilingSource,
    /// The working mode the owner asks for, capped by the ceiling; none for a write of context,
    /// which takes a ceiling only.
    pub work: Option<WorkMode>,
    /// The working mode that applies before the ceiling caps it: the setup's, or a policy's where
    /// it is stricter.
    pub set: Option<WorkMode>,
}

impl Limits {
    /// The mode a write gets: the one it names, else `autonomous`. No setup sets another, since a
    /// write the owner answered names what they saw and answered.
    pub fn mode_of(&self, named: Option<&Mode>) -> Mode {
        named.cloned().unwrap_or(Mode::Autonomous)
    }

    /// Whether a mode is above the ceiling (an unknown mode never is; see [`Mode::is_above`]).
    pub fn is_above(&self, mode: &Mode) -> bool {
        mode.is_above(self.resolved.ceiling)
    }

    /// The working mode a mode departs from by being above it, if it does (an unknown mode never
    /// does, nor any mode where no working mode applies).
    pub fn work_below(&self, mode: &Mode) -> Option<WorkMode> {
        let work = self.work?;
        mode.as_work().is_some_and(|m| m > work).then_some(work)
    }
}

/// The risk of the item itself, for the kinds that carry one.
fn item_risk(spec: &Spec, id: &ItemId) -> Option<Risk> {
    match id {
        ItemId::Requirement(r) => spec.requirements.get(r).map(|r| r.risk),
        _ => None,
    }
}

/// The ceiling and working mode of the setup for a kind (or the whole) in an area (or spec-wide),
/// with the policy of the area's risk; the working mode capped by the ceiling.
pub fn setup_limits(spec: &Spec, kind: Option<ItemKind>, area: Option<&AreaCode>) -> Limits {
    let entry = area.and_then(|a| spec.areas.get(a));
    let autonomy = entry.map(|e| &e.area.autonomy);
    let resolved = spec.file.autonomy.resolve(kind, autonomy);
    let set = spec.file.autonomy.resolve_work(kind, autonomy);
    let mut limits = Limits {
        work: Some(set.capped(resolved.ceiling)),
        set: Some(set),
        resolved,
        source: CeilingSource::Setup,
    };
    if let Some(e) = entry {
        limits.apply(
            spec.file.policies.get(&e.area.risk),
            CeilingSource::AreaRisk(e.area.risk),
        );
    }
    limits
}

impl Limits {
    /// Apply a policy: its ceiling where it is lower, its working mode where it is stricter, and
    /// the working mode capped by the ceiling again.
    fn apply(&mut self, policy: Option<&Policy>, from: CeilingSource) {
        let Some(p) = policy else { return };
        if let Some(r) = p.ceiling
            && r < self.resolved.ceiling
        {
            self.resolved.ceiling = r;
            self.source = from;
        }
        self.set = match (self.set, p.work) {
            (Some(s), Some(w)) => Some(s.min(w)),
            (s, _) => s,
        };
        self.work = self.set.map(|w| w.capped(self.resolved.ceiling));
    }
}

/// The limits of a write to what `touch` names. A write of context is held to the setup's entry for
/// context alone, and has no working mode.
pub fn limits(spec: &Spec, touch: &Touch) -> Limits {
    if let Touch::Item(id, WriteAct::Context) = touch {
        let area = id.area().and_then(|a| spec.areas.get(a));
        return Limits {
            resolved: spec
                .file
                .autonomy
                .resolve_context(area.map(|e| &e.area.autonomy)),
            source: CeilingSource::Setup,
            work: None,
            set: None,
        };
    }
    let (kind, area, item) = match touch {
        Touch::Item(id, _) => (Some(id.kind()), id.area(), Some(id)),
        Touch::Area(code, _) => (None, Some(code), None),
        Touch::Setup(_) => (None, None, None),
    };
    let mut limits = setup_limits(spec, kind, area);
    if let Some(risk) = item.and_then(|id| item_risk(spec, id)) {
        limits.apply(spec.file.policies.get(&risk), CeilingSource::ItemRisk(risk));
    }
    limits
}

/// Why a write may not set `work` as the working mode of a kind (or the whole) in an area (or
/// spec-wide), if it may not: it is above the ceiling in force there, so no write could take
/// it. A ceiling lowered under a working mode set before caps it instead. The ceiling counts the
/// policy of the area's risk.
pub fn work_refused(
    spec: &Spec,
    kind: Option<ItemKind>,
    area: Option<&AreaCode>,
    work: WorkMode,
) -> Option<WorkAboveCeiling> {
    let ceiling = setup_limits(spec, kind, area).resolved.ceiling;
    (work.rung() > ceiling).then(|| WorkAboveCeiling {
        work,
        ceiling,
        area: area.cloned(),
        kind,
    })
}

/// A working mode above the ceiling in force in its scope, which no write could take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkAboveCeiling {
    /// The working mode named.
    pub work: WorkMode,
    /// The ceiling in force.
    pub ceiling: Rung,
    /// The area of the scope, or none for the spec.
    pub area: Option<AreaCode>,
    /// The kind of the scope, or none for the whole.
    pub kind: Option<ItemKind>,
}

impl fmt::Display for WorkAboveCeiling {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the working mode {} is above the ceiling {} in force in {}, so no write could take it; name a working mode at or below the ceiling, or ask the owner whether to raise the ceiling",
            self.work,
            self.ceiling.as_str(),
            Scope {
                area: self.area.as_ref(),
                kind: self.kind
            }
        )
    }
}

impl std::error::Error for WorkAboveCeiling {}

/// A scope of the setup: the spec or an area, the whole of it or one kind of item in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Scope<'a> {
    /// The area, or none for the spec.
    pub area: Option<&'a AreaCode>,
    /// The kind, or none for the whole.
    pub kind: Option<ItemKind>,
}

impl<'a> Scope<'a> {
    /// The scope a write to what `touch` names falls in.
    pub fn of(touch: &'a Touch) -> Scope<'a> {
        match touch {
            Touch::Item(id, _) => Scope {
                area: id.area(),
                kind: Some(id.kind()),
            },
            Touch::Area(code, _) => Scope {
                area: Some(code),
                kind: None,
            },
            Touch::Setup(_) => Scope {
                area: None,
                kind: None,
            },
        }
    }

    /// The scopes it lies in directly: an area's kind in the area and in the spec's kind; an
    /// area or a kind in the spec; the spec in none.
    pub fn parents(self) -> Vec<Scope<'a>> {
        let whole = Scope { kind: None, ..self };
        let spec = Scope { area: None, ..self };
        match (self.area, self.kind) {
            (Some(_), Some(_)) => vec![whole, spec],
            (Some(_), None) => vec![whole_spec()],
            (None, Some(_)) => vec![whole_spec()],
            (None, None) => Vec::new(),
        }
    }
}

fn whole_spec<'a>() -> Scope<'a> {
    Scope {
        area: None,
        kind: None,
    }
}

impl fmt::Display for Scope<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.kind, self.area) {
            (Some(k), Some(a)) => write!(f, "{k}s in area {a}"),
            (Some(k), None) => write!(f, "{k}s in the spec"),
            (None, Some(a)) => write!(f, "area {a}"),
            (None, None) => f.write_str("the spec"),
        }
    }
}

/// The ceiling and the working mode in force in a scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InForce {
    /// The ceiling: the strictest layer.
    pub ceiling: Rung,
    /// The working mode: the one that applies, capped by the ceiling.
    pub work: WorkMode,
    /// The working mode that applies, from the most specific layer that sets one or the policy of
    /// the area's risk where it is stricter, before the ceiling caps it.
    pub set: WorkMode,
}

impl InForce {
    /// Whether the ceiling caps the working mode that applies.
    pub fn caps(&self) -> bool {
        self.work != self.set
    }
}

/// The ceiling and working mode in force in every scope of the setup: the spec and each of its
/// kinds, each area and each kind an area holds.
pub fn in_force(spec: &Spec) -> BTreeMap<Scope<'_>, InForce> {
    let places = std::iter::once(None).chain(spec.areas.keys().map(Some));
    let mut out = BTreeMap::new();
    for area in places {
        let kinds = ItemKind::ALL
            .into_iter()
            .filter(|k| area.is_none() || area_dir(*k).is_some());
        for kind in std::iter::once(None).chain(kinds.map(Some)) {
            let l = setup_limits(spec, kind, area);
            let set = l.set.unwrap_or(spec.file.autonomy.work);
            let scope = Scope { area, kind };
            out.insert(
                scope,
                InForce {
                    ceiling: l.resolved.ceiling,
                    work: l.work.unwrap_or(set),
                    set,
                },
            );
        }
    }
    out
}

/// Whether a scope holds values of its own: no scope it lies in holds the same two (the spec
/// always does). A scope that does not is left out where the setup is listed or checked, since
/// the scope it shares them with stands for it.
pub fn holds_its_own(all: &BTreeMap<Scope<'_>, InForce>, scope: &Scope<'_>) -> bool {
    let here = all.get(scope);
    !scope.parents().iter().any(|p| all.get(p) == here)
}
