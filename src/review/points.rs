//! When a point comes: a date that passed, an event that happened, or the backstop of an event.
//!
//! Every event that has not happened is bounded by later points: a named event by its backstop
//! date, a grade by its own review point, a deferral by its point, an item by its own points. A
//! wait comes back when its event happens or when a bound of it comes, so a chain of events always
//! fires by itself once a date in it passes.

use std::fmt;

use jiff::civil::Date;

use crate::model::Spec;
use crate::model::id::{AreaCode, ItemId};
use crate::model::lifecycle::{Lifecycle, RetireCause};
use crate::model::point::{Act, DeferTarget, Deferral, Event, Point, StateReached};
use crate::model::spec::ItemRef;

/// How a point came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Came {
    /// Its date passed.
    Date(Date),
    /// Its event happened.
    Happened(Event),
    /// Its event had not happened, but a bound of it came (for a named event: its backstop).
    Bound {
        /// The event.
        event: Event,
        /// How the bound came.
        by: Box<Came>,
    },
}

impl fmt::Display for Came {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Came::Date(d) => write!(f, "{d} passed"),
            Came::Happened(e) => write!(f, "{} happened", EventText(e)),
            Came::Bound { event, by } => match (event, by.as_ref()) {
                (Event::Named { name }, Came::Date(d)) => {
                    write!(f, "the backstop of `{name}` ({d}) passed unfired")
                }
                _ => write!(
                    f,
                    "{} has not happened, but its bound came: {by}",
                    EventText(event)
                ),
            },
        }
    }
}

impl Came {
    /// The date it came, where the spec records one: a date, the day a named event was fired, the
    /// day an item reached a state or got a verdict. An event the spec keeps no date of (a grade
    /// reached, an area built, a deferral gone) gives none.
    pub fn on(&self, spec: &Spec) -> Option<Date> {
        match self {
            Came::Date(d) => Some(*d),
            Came::Happened(e) => happened_on(spec, e),
            Came::Bound { by, .. } => by.on(spec),
        }
    }
}

/// The day an event that happened happened, where the spec records it.
fn happened_on(spec: &Spec, e: &Event) -> Option<Date> {
    use crate::model::kinds::Verdict;
    match e {
        Event::Named { name } => spec.file.events.get(name).and_then(|n| n.fired),
        Event::ReportWritten { report } => spec.reports.get(report).map(|r| r.core.status.since()),
        Event::Reaches { item, state } => {
            let i = spec.item(item)?;
            let status = &i.core().status;
            let verdict = match i {
                ItemRef::Assumption(a) => match a.verdict {
                    Verdict::Confirmed { on } | Verdict::Refuted { on } => Some(on),
                    Verdict::Open => None,
                },
                _ => None,
            };
            match state {
                StateReached::Active | StateReached::Retired | StateReached::Finished => {
                    Some(status.since())
                }
                StateReached::Answered => status.is_retired().then(|| status.since()),
                StateReached::Confirmed => verdict,
                StateReached::Refuted => {
                    verdict.or_else(|| status.is_retired().then(|| status.since()))
                }
            }
        }
        Event::GradeReaches { .. } | Event::AreaBuilt { .. } | Event::DeferralBack { .. } => None,
    }
}

/// An event in words.
#[derive(Debug, Clone, Copy)]
pub struct EventText<'a>(pub &'a Event);

impl fmt::Display for EventText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Event::Reaches { item, state } => write!(f, "{item} reaching {}", state_word(*state)),
            Event::ReportWritten { report } => write!(f, "report {report} being written"),
            Event::GradeReaches { item, confidence } => {
                write!(f, "the grade of {item} reaching {}", confidence.as_str())
            }
            Event::AreaBuilt { area } => write!(f, "area {area} being built"),
            Event::DeferralBack { target, act } => {
                write!(
                    f,
                    "the deferral of {} of {} coming back",
                    act_word(*act),
                    TargetText(target)
                )
            }
            Event::Named { name } => write!(f, "event `{name}`"),
        }
    }
}

/// A deferral target in words.
#[derive(Debug, Clone, Copy)]
pub struct TargetText<'a>(pub &'a DeferTarget);

impl fmt::Display for TargetText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            DeferTarget::Item(i) => i.fmt(f),
            DeferTarget::Area(a) => write!(f, "area {a}"),
        }
    }
}

/// A point in words.
#[derive(Debug, Clone, Copy)]
pub struct PointText<'a>(pub &'a Point);

impl fmt::Display for PointText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Point::Date(d) => d.fmt(f),
            Point::Event(e) => EventText(e).fmt(f),
        }
    }
}

/// The word of a state.
pub fn state_word(s: StateReached) -> &'static str {
    match s {
        StateReached::Active => "active",
        StateReached::Retired => "retired",
        StateReached::Answered => "answered",
        StateReached::Finished => "finished",
        StateReached::Confirmed => "confirmed",
        StateReached::Refuted => "refuted",
    }
}

/// The word of an act.
pub fn act_word(a: Act) -> &'static str {
    match a {
        Act::Decide => "decide",
        Act::Build => "build",
        Act::Review => "review",
        Act::Refine => "refine",
    }
}

/// The deferrals held by an item or an area.
pub fn deferrals_of<'a>(spec: &'a Spec, target: &DeferTarget) -> &'a [Deferral] {
    match target {
        DeferTarget::Item(id) => spec.item(id).map_or(&[], |i| i.core().deferrals.as_slice()),
        DeferTarget::Area(code) => spec
            .areas
            .get(code)
            .map_or(&[], |e| e.area.deferrals.as_slice()),
    }
}

/// The review points of an item's own grades.
pub fn grade_points(item: ItemRef<'_>) -> Vec<&Point> {
    match item {
        ItemRef::Assumption(a) => vec![&a.grade.review],
        ItemRef::Report(r) => vec![&r.grade.review],
        ItemRef::Need(n) => n.serves.values().map(|l| &l.grade.review).collect(),
        ItemRef::Decision(d) => d.on_behalf.iter().map(|o| &o.grade.review).collect(),
        _ => Vec::new(),
    }
}

/// Whether each requirement in force in an area is built in full.
pub fn area_built(spec: &Spec, area: &AreaCode) -> bool {
    let mut active = spec
        .requirements
        .iter()
        .filter(|(id, r)| id.area() == area && matches!(r.core.status, Lifecycle::Active { .. }))
        .peekable();
    active.peek().is_some() && active.all(|(_, r)| crate::anchor::is_built(r))
}

/// What a chain of events looks like from one point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ending {
    /// It ends at a date, or its event already happened.
    Ends,
    /// It ends in no date.
    Open {
        /// The events of the chain, in order, where it loops back on itself.
        cycle: Option<Vec<Event>>,
        /// The named events it waits on that are not declared.
        undeclared: Vec<String>,
    },
}

/// Points evaluated against a spec on a date.
#[derive(Debug, Clone, Copy)]
pub struct Clock<'a> {
    spec: &'a Spec,
    today: Date,
}

impl<'a> Clock<'a> {
    /// A clock over a spec on a date.
    pub fn new(spec: &'a Spec, today: Date) -> Clock<'a> {
        Clock { spec, today }
    }

    /// Whether a point has come, and how.
    pub fn came(&self, point: &Point) -> Option<Came> {
        self.point(point, &mut Vec::new())
    }

    fn point(&self, point: &Point, seen: &mut Vec<Event>) -> Option<Came> {
        match point {
            Point::Date(d) => (*d <= self.today).then_some(Came::Date(*d)),
            Point::Event(e) => self.event(e, seen),
        }
    }

    fn event(&self, e: &Event, seen: &mut Vec<Event>) -> Option<Came> {
        if self.happened(e) {
            return Some(Came::Happened(e.clone()));
        }
        if seen.contains(e) {
            return None;
        }
        seen.push(e.clone());
        let by = self
            .bounds(e)
            .into_iter()
            .find_map(|b| self.point(&b, seen));
        seen.pop();
        by.map(|by| Came::Bound {
            event: e.clone(),
            by: Box::new(by),
        })
    }

    /// Whether an event has happened, on its own terms (not through its bounds).
    pub fn happened(&self, e: &Event) -> bool {
        let spec = self.spec;
        match e {
            Event::Reaches { item, state } => {
                let Some(i) = spec.item(item) else {
                    return false;
                };
                let status = &i.core().status;
                let retired_for = |c: &RetireCause| matches!(status, Lifecycle::Retired { cause, .. } if cause == c);
                match state {
                    StateReached::Active => matches!(status, Lifecycle::Active { .. }),
                    StateReached::Retired => status.is_retired(),
                    StateReached::Answered => {
                        retired_for(&RetireCause::Answered)
                            || matches!(i, ItemRef::Question(q) if q.answer.is_some())
                    }
                    StateReached::Finished => retired_for(&RetireCause::Finished),
                    StateReached::Confirmed => matches!(
                        i,
                        ItemRef::Assumption(a)
                            if matches!(a.verdict, crate::model::kinds::Verdict::Confirmed { on } if on <= self.today)
                    ),
                    StateReached::Refuted => {
                        retired_for(&RetireCause::Refuted)
                            || matches!(
                                i,
                                ItemRef::Assumption(a)
                                    if matches!(a.verdict, crate::model::kinds::Verdict::Refuted { on } if on <= self.today)
                            )
                    }
                }
            }
            Event::ReportWritten { report } => spec.reports.get(report).is_some_and(|r| {
                matches!(
                    r.core.status,
                    Lifecycle::Active { .. } | Lifecycle::Retired { .. }
                )
            }),
            Event::GradeReaches { item, confidence } => spec
                .item(item)
                .and_then(|i| i.assessment())
                .is_some_and(|a| a.confidence() >= *confidence),
            Event::AreaBuilt { area } => area_built(spec, area),
            Event::DeferralBack { target, act } => {
                // A deferral that is gone was acted on: the wait on it is over.
                !deferrals_of(spec, target).iter().any(|d| d.act == *act)
            }
            Event::Named { name } => spec
                .file
                .events
                .get(name)
                .and_then(|n| n.fired)
                .is_some_and(|d| d <= self.today),
        }
    }

    /// The points that bound an event that has not happened: when one comes, the event's waits
    /// come back anyway.
    pub fn bounds(&self, e: &Event) -> Vec<Point> {
        let spec = self.spec;
        let own = |id: &ItemId| -> Vec<Point> {
            let Some(i) = spec.item(id) else {
                return Vec::new();
            };
            let mut out: Vec<Point> = grade_points(i).into_iter().cloned().collect();
            out.extend(i.core().deferrals.iter().map(|d| d.until.clone()));
            if let ItemRef::Spike(s) = i {
                out.push(s.ends.clone());
            }
            out
        };
        match e {
            Event::Named { name } => spec
                .file
                .events
                .get(name)
                .map_or_else(Vec::new, |n| vec![Point::Date(n.backstop)]),
            Event::GradeReaches { item, .. } => spec
                .item(item)
                .map_or_else(Vec::new, |i| grade_points(i).into_iter().cloned().collect()),
            Event::Reaches { item, .. } => own(item),
            Event::ReportWritten { report } => own(&ItemId::Report(report.clone())),
            Event::AreaBuilt { area } => deferrals_of(spec, &DeferTarget::Area(area.clone()))
                .iter()
                .filter(|d| d.act == Act::Build)
                .map(|d| d.until.clone())
                .collect(),
            Event::DeferralBack { target, act } => deferrals_of(spec, target)
                .iter()
                .filter(|d| d.act == *act)
                .map(|d| d.until.clone())
                .collect(),
        }
    }

    /// Whether the chain of events from a point ends at a date.
    pub fn ending(&self, point: &Point) -> Ending {
        let mut path = Vec::new();
        let mut cycle = None;
        let mut undeclared = Vec::new();
        if self.ends(point, &mut path, &mut cycle, &mut undeclared) {
            Ending::Ends
        } else {
            Ending::Open { cycle, undeclared }
        }
    }

    fn ends(
        &self,
        point: &Point,
        path: &mut Vec<Event>,
        cycle: &mut Option<Vec<Event>>,
        undeclared: &mut Vec<String>,
    ) -> bool {
        let e = match point {
            Point::Date(_) => return true,
            Point::Event(e) => e,
        };
        if self.happened(e) {
            return true;
        }
        if let Some(at) = path.iter().position(|p| p == e) {
            if cycle.is_none() {
                *cycle = Some(path.iter().skip(at).cloned().collect());
            }
            return false;
        }
        if let Event::Named { name } = e
            && !self.spec.file.events.contains_key(name)
        {
            undeclared.push(name.to_string());
            return false;
        }
        path.push(e.clone());
        let bounds = self.bounds(e);
        let ok = bounds.iter().any(|b| self.ends(b, path, cycle, undeclared));
        path.pop();
        ok
    }
}

/// A named event that has not fired, with what waits on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unfired<'a> {
    /// Its name.
    pub name: &'a crate::model::point::EventName,
    /// How one will know it happened, and its backstop.
    pub event: &'a crate::model::point::NamedEvent,
    /// The items and areas whose waits name it directly.
    pub waiting: Vec<DeferTarget>,
}

/// The named events not fired by a date, the nearest backstop first, each with what waits on it:
/// for `status` and the attention view, so that nobody forgets to fire one.
pub fn unfired(spec: &Spec, today: Date) -> Vec<Unfired<'_>> {
    let names = |p: &Point, name: &crate::model::point::EventName| matches!(p, Point::Event(Event::Named { name: n }) if n == name);
    let mut out: Vec<Unfired<'_>> = spec
        .file
        .events
        .iter()
        .filter(|(_, e)| e.fired.is_none_or(|d| d > today))
        .map(|(name, event)| {
            let mut waiting: Vec<DeferTarget> = spec
                .items()
                .filter(|(_, i)| {
                    grade_points(*i).into_iter().any(|p| names(p, name))
                        || i.core().deferrals.iter().any(|d| names(&d.until, name))
                        || matches!(i, ItemRef::Spike(s) if names(&s.ends, name))
                })
                .map(|(id, _)| DeferTarget::Item(id))
                .collect();
            waiting.extend(
                spec.areas
                    .iter()
                    .filter(|(_, a)| a.area.deferrals.iter().any(|d| names(&d.until, name)))
                    .map(|(c, _)| DeferTarget::Area(c.clone())),
            );
            Unfired {
                name,
                event,
                waiting,
            }
        })
        .collect();
    out.sort_by_key(|u| u.event.backstop);
    out
}
