//! The ceiling a write is held to: the strictest of the spec, the area, the kind, and the risk of
//! the area and of the item through the spec's risk binding.

use crate::model::Spec;
use crate::model::history::{Mode, Rung, WriteAct};
use crate::model::id::ItemId;
use crate::model::kinds::Risk;
use crate::model::setup::Resolved;
use crate::write::Touch;

/// Which layer set the ceiling that holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CeilingSource {
    /// The autonomy setup of the spec, its kinds, or the area's setup.
    Setup,
    /// The area's risk, through the risk binding.
    AreaRisk(Risk),
    /// The item's own risk, through the risk binding.
    ItemRisk(Risk),
}

/// The default mode and the ceiling of a write, with where the ceiling came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// The default mode and the strictest ceiling.
    pub resolved: Resolved,
    /// The layer that set the ceiling.
    pub source: CeilingSource,
}

impl Limits {
    /// The mode a write gets: the one it names, else the default.
    pub fn mode_of(&self, named: Option<&Mode>) -> Mode {
        match named {
            Some(m) => m.clone(),
            None => self.resolved.default.clone(),
        }
    }

    /// Whether a mode is above the ceiling (an unknown mode is, unless the ceiling is autonomous).
    pub fn is_above(&self, mode: &Mode) -> bool {
        mode.is_above(self.resolved.ceiling)
    }
}

/// The risk of the item itself, for the kinds that carry one.
fn item_risk(spec: &Spec, id: &ItemId) -> Option<Risk> {
    match id {
        ItemId::Requirement(r) => spec.requirements.get(r).map(|r| r.risk),
        _ => None,
    }
}

/// The limits of a write to what `touch` names. A write of context is held to the setup's entry for
/// context alone.
pub fn limits(spec: &Spec, touch: &Touch) -> Limits {
    if let Touch::Item(id, WriteAct::Context) = touch {
        let area = id.area().and_then(|a| spec.areas.get(a));
        return Limits {
            resolved: spec
                .file
                .autonomy
                .resolve_context(area.map(|e| &e.area.autonomy)),
            source: CeilingSource::Setup,
        };
    }
    let (kind, area, item) = match touch {
        Touch::Item(id, _) => (Some(id.kind()), id.area(), Some(id)),
        Touch::Area(code, _) => (None, Some(code), None),
        Touch::Setup(_) => (None, None, None),
    };
    let entry = area.and_then(|a| spec.areas.get(a));
    let mut resolved = spec
        .file
        .autonomy
        .resolve(kind, entry.map(|e| &e.area.autonomy));
    let mut source = CeilingSource::Setup;
    let binding = &spec.file.risk_binding;
    let mut tighten = |rung: Option<&Rung>, from: CeilingSource| {
        if let Some(&r) = rung
            && r < resolved.ceiling
        {
            resolved.ceiling = r;
            source = from;
        }
    };
    if let Some(e) = entry {
        tighten(
            binding.get(&e.area.risk),
            CeilingSource::AreaRisk(e.area.risk),
        );
    }
    if let Some(risk) = item.and_then(|id| item_risk(spec, id)) {
        tighten(binding.get(&risk), CeilingSource::ItemRisk(risk));
    }
    Limits { resolved, source }
}
