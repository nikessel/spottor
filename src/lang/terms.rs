//! The terms an item uses: recorded with their revisions on each write, so that a new definition
//! makes the item due for review.

use super::lexicon::{Home, Lexicon, Scope, resolve, scope_of};
use super::text::{Limits, TextKind, analyse};
use crate::model::id::ItemId;
use crate::model::kinds::TermPins;
use crate::model::link::TermName;
use crate::model::revision::Revision;
use crate::model::{ItemRef, Spec};

/// The text of an item whose terms it records: the meaning-bearing statement or ruling.
pub fn recorded_text(item: ItemRef<'_>) -> Option<&str> {
    match item {
        ItemRef::Need(n) => Some(&n.statement),
        ItemRef::NonGoal(n) => Some(&n.statement),
        ItemRef::Requirement(r) => Some(&r.statement),
        ItemRef::Decision(d) => Some(&d.ruling),
        _ => None,
    }
}

/// The dictionary terms a text uses, read in `lexicon`, each at its revision now. Built-in terms
/// a spec does not define again are not recorded: only a definition in the spec can change.
pub fn used_in(lexicon: &Lexicon<'_>, text: &str) -> TermPins {
    // Only the terms matter here, so the text is read as prose: no finding is wanted.
    let limits = Limits {
        word_limit: usize::MAX,
    };
    analyse(lexicon, limits, text, TextKind::Prose)
        .terms
        .into_iter()
        .filter(|(_, t)| t.home.in_spec())
        .map(|(name, t)| (name, t.revision()))
        .collect()
}

/// The terms an item uses now; `None` for a missing item or a kind that records none.
pub fn used_terms(spec: &Spec, id: &ItemId) -> Option<TermPins> {
    let text = recorded_text(spec.item(id)?)?;
    let lexicon = Lexicon::new(spec, scope_of(id.area()), None);
    Some(used_in(&lexicon, text))
}

/// Record on the item the revision of each term its text uses now (on a write or a review).
/// Returns whether the item records terms at all.
pub fn record_terms(spec: &mut Spec, id: &ItemId) -> bool {
    let Some(used) = used_terms(spec, id) else {
        return false;
    };
    match spec.terms_mut(id) {
        Some(pins) => {
            *pins = used;
            true
        }
        None => false,
    }
}

/// The revision of a term now, as an item of `area` reads it (its area's, the spec's, or the
/// built-in definition); `None` when no dictionary it reads defines the term.
pub fn term_revision(spec: &Spec, scope: Scope<'_>, name: &TermName) -> Option<Revision> {
    resolve(spec, scope, name).map(|t| t.revision())
}

/// A recorded term whose definition is not the one the item recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleTerm {
    /// The term.
    pub name: TermName,
    /// The revision the item recorded.
    pub recorded: Revision,
    /// The revision now; `None` when no dictionary the item reads defines the term any more.
    pub now: Option<Revision>,
}

/// Each term an item recorded whose definition changed since: the item is due for review.
pub fn stale_terms(spec: &Spec, id: &ItemId) -> Vec<StaleTerm> {
    let Some(pins) = spec.item(id).and_then(|i| i.terms()) else {
        return Vec::new();
    };
    let scope = scope_of(id.area());
    pins.iter()
        .filter_map(|(name, recorded)| {
            let now = term_revision(spec, scope, name);
            (now.as_ref() != Some(recorded)).then(|| StaleTerm {
                name: name.clone(),
                recorded: recorded.clone(),
                now,
            })
        })
        .collect()
}

/// Whether a term is defined in the spec itself (an area's or the spec's dictionary).
pub fn defined_in_spec(spec: &Spec, scope: Scope<'_>, name: &TermName) -> bool {
    resolve(spec, scope, name).is_some_and(|t| t.home != Home::Builtin)
}
