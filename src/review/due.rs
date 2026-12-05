//! Due: one state computed from the spec and the date, with every cause that makes an item due.
//!
//! An item is due when a link it holds pins a revision its target no longer has (marked when the
//! change was wording only), when the grade of a cited item fell below the grade pinned, when the
//! review point of one of its own grades came, when the interval of review its risk policy sets
//! passed since it was last written or reviewed, or when one of its deferrals came back. An area is
//! due when one of its own deferrals came back. Retired items are never due.

use std::fmt;

use jiff::civil::Date;

use super::points::{Came, Clock, act_word, grade_points};
use crate::model::Spec;
use crate::model::grade::Assessment;
use crate::model::history::WriteAct;
use crate::model::id::{AreaCode, ItemId};
use crate::model::kinds::TermPins;
use crate::model::link::{Citations, Pin, TermName};
use crate::model::point::{Act, Deferral};
use crate::model::policy::reaching;
use crate::model::revision::Revision;
use crate::model::setup::Wait;
use crate::model::spec::ItemRef;

/// What a link names: an item, or a dictionary term.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cited {
    /// An item.
    Item(ItemId),
    /// A dictionary term, looked up in the citing item's area first, then spec-wide.
    Term(TermName),
}

impl fmt::Display for Cited {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cited::Item(i) => i.fmt(f),
            Cited::Term(t) => write!(f, "term `{t}`"),
        }
    }
}

/// One pinned link: its target and what it pinned of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pinned {
    /// The target.
    pub target: Cited,
    /// The target's revision when the link was last reviewed.
    pub revision: Revision,
    /// The target's grade then, for a graded target.
    pub grade: Option<Assessment>,
}

fn from_pins<'a>(out: &mut Vec<Pinned>, pins: impl Iterator<Item = (ItemId, &'a Pin)>) {
    out.extend(pins.map(|(id, p)| Pinned {
        target: Cited::Item(id),
        revision: p.revision.clone(),
        grade: p.grade,
    }));
}

fn from_terms(out: &mut Vec<Pinned>, terms: &TermPins) {
    out.extend(terms.iter().map(|(t, r)| Pinned {
        target: Cited::Term(t.clone()),
        revision: r.clone(),
        grade: None,
    }));
}

fn from_citations(out: &mut Vec<Pinned>, c: &Citations) {
    from_pins(out, c.items());
    from_terms(out, &c.terms);
}

/// Every link an item holds with a pinned revision: parents, citations, terms and group links.
pub fn pinned(item: ItemRef<'_>) -> Vec<Pinned> {
    let mut out = Vec::new();
    match item {
        ItemRef::Need(n) => {
            out.extend(n.serves.iter().map(|(g, l)| Pinned {
                target: Cited::Item(ItemId::Group(*g)),
                revision: l.revision.clone(),
                grade: None,
            }));
            from_terms(&mut out, &n.terms);
        }
        ItemRef::NonGoal(n) => from_terms(&mut out, &n.terms),
        ItemRef::Requirement(r) => {
            from_pins(
                &mut out,
                r.parents
                    .pins()
                    .map(|(p, pin)| (ItemId::from(p.clone()), pin)),
            );
            from_citations(&mut out, &r.cites);
        }
        ItemRef::Decision(d) => from_citations(&mut out, &d.grounds),
        _ => {}
    }
    out
}

/// What a link names now: its revision, its grade, and whether the change from a pinned revision
/// was wording only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Current {
    /// The revision now.
    pub revision: Revision,
    /// The grade now, for a graded target.
    pub grade: Option<Assessment>,
    /// Whether the change from the pinned revision is a chain of marked rephrases.
    pub rephrased: bool,
}

/// The current state of a link's target, seen from the item `from` (for term lookup); `None`
/// when the target does not exist (a broken link, which the model reports).
pub fn current(spec: &Spec, from: &ItemId, link: &Pinned) -> Option<Current> {
    match &link.target {
        Cited::Item(id) => spec.item(id).map(|t| {
            let revision = t.revision();
            Current {
                rephrased: t.core().review.rephrased(&link.revision, &revision),
                revision,
                grade: t.assessment(),
            }
        }),
        Cited::Term(term) => from
            .area()
            .and_then(|a| spec.areas.get(a))
            .and_then(|e| e.dictionary.get(term))
            .or_else(|| spec.dictionary.get(term))
            .map(|t| Current {
                revision: t.revision(),
                grade: None,
                rephrased: false,
            }),
    }
}

/// Why something is due.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cause {
    /// A linked item or term has a new revision.
    Changed {
        /// What changed.
        target: Cited,
        /// Whether only its wording changed.
        rephrased: bool,
    },
    /// The grade of a cited item fell below the grade pinned.
    GradeFell {
        /// The cited item.
        target: ItemId,
        /// The grade pinned.
        from: Assessment,
        /// The grade now.
        to: Assessment,
    },
    /// A graded item is cited without its grade pinned (a hand edit), so a fall cannot be seen.
    GradeUnpinned {
        /// The cited item.
        target: ItemId,
    },
    /// The review point of one of the item's own grades came.
    ReviewPoint(Came),
    /// The point that ends a spike came.
    SpikeEnds(Came),
    /// The markdown of a report differs from the content its last review recorded.
    ReportEdited,
    /// Its risk policy asks for a review at an interval, which passed since the item was last
    /// created, amended or reviewed.
    Interval {
        /// The interval.
        every: Wait,
        /// The date of the last of those writes.
        last: Date,
    },
    /// A deferral came back.
    DeferralBack {
        /// The act it deferred.
        act: Act,
        /// How its point came.
        came: Came,
    },
}

impl fmt::Display for Cause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cause::Changed {
                target,
                rephrased: true,
            } => write!(f, "{target} was rephrased (wording only)"),
            Cause::Changed { target, .. } => write!(f, "{target} has a new revision"),
            Cause::GradeFell { target, from, to } => {
                write!(f, "the grade of {target} fell from {from} to {to}")
            }
            Cause::GradeUnpinned { target } => write!(
                f,
                "the grade of {target} is not pinned, so a fall in it cannot be seen"
            ),
            Cause::ReviewPoint(c) => write!(f, "its grade's review point came: {c}"),
            Cause::SpikeEnds(c) => write!(f, "the point that ends it came: {c}"),
            Cause::ReportEdited => write!(
                f,
                "its markdown changed since its last review; a review records the change"
            ),
            Cause::Interval { every, last } => write!(
                f,
                "its risk policy asks for a review every {every}, and it was last written or reviewed on {last}"
            ),
            Cause::DeferralBack { act, came } => {
                write!(f, "its deferred {} came back: {came}", act_word(*act))
            }
        }
    }
}

/// What can be due: an item, or an area as a whole.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dueable {
    /// An item.
    Item(ItemId),
    /// An area.
    Area(AreaCode),
}

/// One due item or area, with every cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Due {
    /// What is due.
    pub what: Dueable,
    /// Why, at least one cause.
    pub causes: Vec<Cause>,
}

/// The causes that make one link due, if any.
pub fn link_cause(spec: &Spec, from: &ItemId, link: &Pinned) -> Option<Cause> {
    let now = current(spec, from, link)?;
    if let (Cited::Item(target), Some(was), Some(is)) = (&link.target, link.grade, now.grade)
        && is.fell_from(was)
    {
        return Some(Cause::GradeFell {
            target: target.clone(),
            from: was,
            to: is,
        });
    }
    if let (Cited::Item(target), None, Some(_)) = (&link.target, link.grade, now.grade) {
        return Some(Cause::GradeUnpinned {
            target: target.clone(),
        });
    }
    (now.revision != link.revision).then(|| Cause::Changed {
        target: link.target.clone(),
        rephrased: now.rephrased,
    })
}

fn deferrals_back(clock: &Clock<'_>, deferrals: &[Deferral]) -> Vec<Cause> {
    deferrals
        .iter()
        .filter_map(|d| {
            clock
                .came(&d.until)
                .map(|came| Cause::DeferralBack { act: d.act, came })
        })
        .collect()
}

/// Every cause that makes one item due (empty when it is not due, or retired).
pub fn causes(spec: &Spec, today: Date, id: &ItemId, item: ItemRef<'_>) -> Vec<Cause> {
    if item.core().status.is_retired() {
        return Vec::new();
    }
    let clock = Clock::new(spec, today);
    let mut out: Vec<Cause> = pinned(item)
        .iter()
        .filter_map(|l| link_cause(spec, id, l))
        .collect();
    out.extend(
        grade_points(item)
            .into_iter()
            .filter_map(|p| clock.came(p))
            .map(Cause::ReviewPoint),
    );
    if let ItemRef::Spike(s) = item
        && let Some(c) = clock.came(&s.ends)
    {
        out.push(Cause::SpikeEnds(c));
    }
    if let (ItemRef::Report(r), ItemId::Report(rid)) = (item, id)
        && spec
            .report_markdown
            .get(rid)
            .is_some_and(|now| now != &r.content)
    {
        out.push(Cause::ReportEdited);
    }
    out.extend(interval(spec, today, id, item));
    out.extend(deferrals_back(&clock, &item.core().deferrals));
    out
}

/// The interval of review of the item's risk policy, where it passed since the item was last
/// created, amended or reviewed (an item with no such write has nothing to count from).
fn interval(spec: &Spec, today: Date, id: &ItemId, item: ItemRef<'_>) -> Option<Cause> {
    let every = reaching(spec, id).review_every?;
    let last = item
        .core()
        .writes
        .iter()
        .rev()
        .find(|w| {
            matches!(
                w.act,
                WriteAct::Created | WriteAct::Amended | WriteAct::Reviewed
            )
        })?
        .date;
    // A date past the last one spottor can hold never comes.
    let due = super::config::after(last, every).ok()?;
    (due <= today).then_some(Cause::Interval { every, last })
}

/// Every due item and area of a spec on a date, items first in id order.
pub fn due(spec: &Spec, today: Date) -> Vec<Due> {
    let clock = Clock::new(spec, today);
    let items = spec.items().filter_map(|(id, item)| {
        let causes = causes(spec, today, &id, item);
        (!causes.is_empty()).then_some(Due {
            what: Dueable::Item(id),
            causes,
        })
    });
    let areas = spec.areas.iter().filter_map(|(code, e)| {
        let causes = deferrals_back(&clock, &e.area.deferrals);
        (!causes.is_empty()).then(|| Due {
            what: Dueable::Area(code.clone()),
            causes,
        })
    });
    items.chain(areas).collect()
}
