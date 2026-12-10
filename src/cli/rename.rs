//! Giving an item a new id: in another area, or a new number in its own. Every mention of the old
//! id is rewritten, and the old id is kept as a tombstone that leads to the new one (or released,
//! when it was only provisional and belongs to another item on the main branch).

use jiff::civil::Date;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::model::Spec;
use crate::model::history::WriteAct;
use crate::model::id::ItemId;
use crate::model::spec::{Fate, Resolution, Tombstone};
use crate::write::Touch;

/// What becomes of the old id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OldId {
    /// Kept as a tombstone that leads to the new id, never given out again.
    Tombstone,
    /// Released: the id was provisional (made on a branch) and another item holds it on the
    /// main branch, so no tombstone is left that would collide with that item.
    Release,
}

/// Why an item cannot take a new id.
#[derive(Debug, thiserror::Error)]
pub enum RenameError {
    /// No item holds the old id.
    #[error("{0} does not exist")]
    NoSuchItem(ItemId),
    /// The new id is of another kind.
    #[error("{old} is a {}, and {new} would be a {}; an item keeps its kind", old.kind(), new.kind())]
    KindChanged {
        /// The old id.
        old: ItemId,
        /// The new id.
        new: ItemId,
    },
    /// The new id was given before.
    #[error("{0} was given before; an id is never given twice")]
    Taken(ItemId),
    /// A file could not be rewritten through JSON.
    #[error("cannot rewrite the mentions of {old} in {at}: {source}")]
    Rewrite {
        /// The old id.
        old: ItemId,
        /// Where.
        at: String,
        /// The cause.
        #[source]
        source: serde_json::Error,
    },
}

/// What a rename did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Renamed {
    /// Every item, area and setup whose file changed, with its act.
    pub touched: Vec<Touch>,
    /// How many items, areas or setups mention the new id in place of the old.
    pub rewritten: usize,
}

/// Whether an id was ever given in this spec (live, retired, tombstoned, moved to, unreadable).
pub fn ever_given(spec: &Spec, id: &ItemId) -> bool {
    spec.resolve(id) != Resolution::Nowhere
        || spec.tombstones.contains_key(id)
        || spec.unreadable.contains(id)
        || spec
            .tombstones
            .values()
            .any(|t| t.fate == Fate::MovedTo(id.clone()))
}

macro_rules! move_entry {
    ($spec:expr, $old:expr, $new:expr, $( $variant:ident => $field:ident ),* $(,)?) => {
        match ($old, $new) {
            $( (ItemId::$variant(o), ItemId::$variant(n)) => {
                let item = $spec.$field.remove(o).ok_or_else(|| RenameError::NoSuchItem($old.clone()))?;
                $spec.$field.insert(n.clone(), item);
            } )*
            _ => return Err(RenameError::KindChanged { old: $old.clone(), new: $new.clone() }),
        }
    };
}

/// Give the item `old` the id `new`: move it, rewrite every mention, and keep or release `old`.
///
/// # Errors
///
/// Fails with `RenameError::KindChanged` when the two ids are of different kinds,
/// `RenameError::NoSuchItem` when no item holds `old`, `RenameError::Taken` when `new` was ever
/// given, and `RenameError::Rewrite` when an item, area or the setup no longer reads back once its
/// mentions are rewritten.
pub fn rename(
    spec: &mut Spec,
    old: &ItemId,
    new: &ItemId,
    old_id: OldId,
    today: Date,
) -> Result<Renamed, RenameError> {
    if old.kind() != new.kind() {
        return Err(RenameError::KindChanged {
            old: old.clone(),
            new: new.clone(),
        });
    }
    if spec.item(old).is_none() {
        return Err(RenameError::NoSuchItem(old.clone()));
    }
    if ever_given(spec, new) {
        return Err(RenameError::Taken(new.clone()));
    }
    move_entry!(spec, old, new,
        Need => needs, NonGoal => non_goals, Group => groups, Dimension => dimensions,
        Report => reports, Requirement => requirements, Decision => decisions,
        Question => questions, Assumption => assumptions, Spike => spikes,
        CheckIn => check_ins,
    );
    let mut touched = Vec::new();
    let mut rewritten = 0;
    let (from, to) = (old.to_string(), new.to_string());
    let mut each = |at: Touch, changed: bool| {
        if changed {
            rewritten += 1;
            touched.push(at);
        }
    };
    macro_rules! rewrite_kind {
        ($($field:ident),*) => {$(
            for (id, item) in spec.$field.iter_mut() {
                let id: ItemId = id.clone().into();
                let changed = rewrite(item, &from, &to).map_err(|source| RenameError::Rewrite {
                    old: old.clone(),
                    at: id.to_string(),
                    source,
                })?;
                if &id != new {
                    each(Touch::Item(id, WriteAct::Linked), changed);
                }
            }
        )*};
    }
    rewrite_kind!(
        needs,
        non_goals,
        groups,
        dimensions,
        reports,
        requirements,
        decisions,
        questions,
        assumptions,
        spikes,
        check_ins
    );

    for (code, entry) in spec.areas.iter_mut() {
        let changed =
            rewrite(&mut entry.area, &from, &to).map_err(|source| RenameError::Rewrite {
                old: old.clone(),
                at: format!("area {code}"),
                source,
            })?;
        each(Touch::Area(code.clone(), WriteAct::Linked), changed);
    }
    let changed = rewrite(&mut spec.file, &from, &to).map_err(|source| RenameError::Rewrite {
        old: old.clone(),
        at: "spec.json".into(),
        source,
    })?;
    each(Touch::Setup(WriteAct::Linked), changed);
    // Shorten every chain of moves that ended at the old id, so each old id leads in one step.
    for t in spec.tombstones.values_mut() {
        if t.fate == Fate::MovedTo(old.clone()) {
            t.fate = Fate::MovedTo(new.clone());
        }
    }
    if old_id == OldId::Tombstone {
        spec.tombstones.insert(
            old.clone(),
            Tombstone {
                since: today,
                fate: Fate::MovedTo(new.clone()),
            },
        );
    }
    touched.push(Touch::Item(new.clone(), WriteAct::Moved));
    Ok(Renamed { touched, rewritten })
}

/// Replace every string and map key that is exactly `from` with `to`, through the item's JSON.
/// Prose that mentions the old id inside a sentence is left as written; the old id still leads
/// to the item through its tombstone.
fn rewrite<T: Serialize + DeserializeOwned>(
    item: &mut T,
    from: &str,
    to: &str,
) -> Result<bool, serde_json::Error> {
    let mut value = serde_json::to_value(&*item)?;
    if !replace(&mut value, from, to) {
        return Ok(false);
    }
    *item = serde_json::from_value(value)?;
    Ok(true)
}

fn replace(value: &mut Value, from: &str, to: &str) -> bool {
    match value {
        Value::String(s) if s == from => {
            *s = to.to_owned();
            true
        }
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |acc, v| replace(v, from, to) | acc),
        Value::Object(map) => {
            let mut changed = false;
            if let Some(v) = map.remove(from) {
                map.insert(to.to_owned(), v);
                changed = true;
            }
            map.values_mut()
                .fold(changed, |acc, v| replace(v, from, to) | acc)
        }
        _ => false,
    }
}
