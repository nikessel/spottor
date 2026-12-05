//! Render a spec into the canonical bytes of each of its files.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::canonical::{CanonicalError, to_canonical};
use super::layout::{self, AREA_JSON, CODE_JSON, DICTIONARY_JSON, FINDINGS_MD, SPEC_JSON};
use crate::model::id::ItemId;
use crate::model::kinds::Item;
use crate::model::spec::Tombstone;
use crate::model::{ItemKind, Spec};

/// `.retired/<kind>.json`: the retired items of a kind and the tombstones of its ids.
#[derive(Debug, Serialize, Deserialize)]
#[serde(bound(
    serialize = "I: Serialize + Ord, T: Serialize",
    deserialize = "I: Deserialize<'de> + Ord, T: Deserialize<'de>"
))]
pub struct RetiredFile<I, T> {
    /// Retired items by id.
    #[serde(default)]
    pub items: BTreeMap<I, T>,
    /// Tombstones by id.
    #[serde(default)]
    pub tombstones: BTreeMap<ItemId, Tombstone>,
}

/// Every file of the spec in canonical form, by path relative to the spec directory.
///
/// # Errors
///
/// Fails when a file cannot be serialized to JSON.
pub fn render(spec: &Spec) -> Result<BTreeMap<PathBuf, Vec<u8>>, CanonicalError> {
    let mut out = BTreeMap::new();
    let mut put = |path: PathBuf, text: String| {
        out.insert(path, text.into_bytes());
    };
    put(PathBuf::from(SPEC_JSON), to_canonical(&spec.file)?);
    put(
        PathBuf::from(DICTIONARY_JSON),
        to_canonical(&spec.dictionary)?,
    );
    if let Some(f) = &spec.findings {
        put(PathBuf::from(FINDINGS_MD), f.clone());
    }
    if !spec.code.is_empty() {
        put(PathBuf::from(CODE_JSON), to_canonical(&spec.code)?);
    }
    for (code, entry) in &spec.areas {
        let dir = layout::area_path(code);
        put(dir.join(AREA_JSON), to_canonical(&entry.area)?);
        put(dir.join(DICTIONARY_JSON), to_canonical(&entry.dictionary)?);
        if let Some(f) = &entry.findings {
            put(dir.join(FINDINGS_MD), f.clone());
        }
    }
    kind(&mut put, spec, ItemKind::Need, &spec.needs)?;
    kind(&mut put, spec, ItemKind::NonGoal, &spec.non_goals)?;
    kind(&mut put, spec, ItemKind::Group, &spec.groups)?;
    kind(&mut put, spec, ItemKind::Dimension, &spec.dimensions)?;
    kind(&mut put, spec, ItemKind::Report, &spec.reports)?;
    kind(&mut put, spec, ItemKind::Requirement, &spec.requirements)?;
    kind(&mut put, spec, ItemKind::Decision, &spec.decisions)?;
    kind(&mut put, spec, ItemKind::Question, &spec.questions)?;
    kind(&mut put, spec, ItemKind::Assumption, &spec.assumptions)?;
    kind(&mut put, spec, ItemKind::Spike, &spec.spikes)?;
    kind(&mut put, spec, ItemKind::CheckIn, &spec.check_ins)?;

    Ok(out)
}

fn kind<I, T>(
    put: &mut impl FnMut(PathBuf, String),
    spec: &Spec,
    kind: ItemKind,
    items: &BTreeMap<I, T>,
) -> Result<(), CanonicalError>
where
    I: Clone + Ord + Serialize + Into<ItemId>,
    T: Item + Serialize,
{
    let mut retired = RetiredFile {
        items: BTreeMap::new(),
        tombstones: BTreeMap::new(),
    };
    for (id, item) in items {
        if item.core().status.is_retired() {
            retired.items.insert(id, item);
        } else {
            put(layout::item_path(&id.clone().into()), to_canonical(item)?);
        }
    }
    retired.tombstones = spec
        .tombstones
        .iter()
        .filter(|(id, _)| id.kind() == kind)
        .map(|(i, t)| (i.clone(), t.clone()))
        .collect();
    if !retired.items.is_empty() || !retired.tombstones.is_empty() {
        put(layout::retired_path(kind), to_canonical(&retired)?);
    }
    Ok(())
}
