//! `[context]`: the bounds on the words of each level of a context, for each kind.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::ItemKind;
use super::context::ContextLevel;

/// The bounds of one level: the fewest and the most words it may add.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bounds {
    /// The fewest words, when set.
    pub min: Option<usize>,
    /// The most words, when set.
    pub max: Option<usize>,
}

/// The bounds of each level.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LevelBounds {
    /// `summary`.
    pub summary: Bounds,
    /// `overview`.
    pub overview: Bounds,
    /// `detail`.
    pub detail: Bounds,
    /// `record`.
    pub record: Bounds,
}

impl LevelBounds {
    fn get(&self, level: ContextLevel) -> Bounds {
        match level {
            ContextLevel::Summary => self.summary,
            ContextLevel::Overview => self.overview,
            ContextLevel::Detail => self.detail,
            ContextLevel::Record => self.record,
        }
    }
}

/// `[context]`.
///
/// ```toml
/// [context]                        # words each level adds, for decisions and questions
/// summary  = { max = 60 }          # a level also takes `min`
/// [context.kinds.requirement]      # the same for one kind, over [context]
/// summary  = { max = 30 }
/// ```
///
/// A kind other than a decision or a question takes half of each `[context]` bound, unless its own
/// table sets one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ContextSection {
    /// `summary`, for decisions and questions, over the built-in bounds.
    pub summary: Bounds,
    /// `overview`, likewise.
    pub overview: Bounds,
    /// `detail`, likewise.
    pub detail: Bounds,
    /// `record`, likewise.
    pub record: Bounds,
    /// The bounds for one kind, over the rest.
    pub kinds: BTreeMap<ItemKind, LevelBounds>,
}

/// The built-in maximum of each level, for decisions and questions.
pub fn built_in_max(level: ContextLevel) -> usize {
    match level {
        ContextLevel::Summary => 60,
        ContextLevel::Overview => 200,
        ContextLevel::Detail => 400,
        ContextLevel::Record => 600,
    }
}

/// Whether a kind takes the full bounds: the kinds that weigh options.
fn full(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Decision | ItemKind::Question)
}

impl ContextSection {
    /// The bounds of a level for a kind: the kind's own entry, else the `[context]` entry (halved
    /// for a kind that weighs no options), else the built-in maximum and no minimum.
    pub fn bounds(&self, kind: ItemKind, level: ContextLevel) -> Bounds {
        let own = self
            .kinds
            .get(&kind)
            .map(|k| k.get(level))
            .unwrap_or_default();
        let shared = match level {
            ContextLevel::Summary => self.summary,
            ContextLevel::Overview => self.overview,
            ContextLevel::Detail => self.detail,
            ContextLevel::Record => self.record,
        };
        let scale = |n: usize| if full(kind) { n } else { n / 2 };
        Bounds {
            min: own.min.or(shared.min.map(scale)),
            max: own
                .max
                .or(shared.max.map(scale))
                .or(Some(scale(built_in_max(level)))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_kinds_take_half_unless_their_own_entry_says() {
        let c: ContextSection = toml::from_str(
            "summary = { max = 80, min = 10 }\n[kinds.need]\nsummary = { max = 70 }\n",
        )
        .unwrap();
        let s = ContextLevel::Summary;
        assert_eq!(
            c.bounds(ItemKind::Decision, s),
            Bounds {
                min: Some(10),
                max: Some(80)
            }
        );
        assert_eq!(
            c.bounds(ItemKind::Requirement, s),
            Bounds {
                min: Some(5),
                max: Some(40)
            }
        );
        assert_eq!(
            c.bounds(ItemKind::Need, s),
            Bounds {
                min: Some(5),
                max: Some(70)
            }
        );
        let o = ContextLevel::Overview;
        assert_eq!(c.bounds(ItemKind::Question, o).max, Some(200));
        assert_eq!(c.bounds(ItemKind::Group, o).max, Some(100));
    }
}
