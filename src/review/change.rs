//! The changes the review commands make, as closures for the write transaction: review an item or
//! area, defer an act, declare and fire a named event.

use jiff::civil::Date;

use super::checks::one_sentence;
use super::config::ReviewSection;
use super::due::{Cited, Current, current, pinned};
use super::points::{Clock, PointText, act_word};
use crate::model::Spec;
use crate::model::context::{ContextReview, ReviewOutcome};
use crate::model::history::{Author, WriteAct};
use crate::model::id::{AreaCode, ItemId};
use crate::model::kinds::Core;
use crate::model::link::{Citations, Pin};
use crate::model::point::{Act, DeferTarget, Deferral, Event, EventName, NamedEvent, Point};
use crate::model::reviewlog::ReviewNote;
use crate::model::spec::ItemRef;
use crate::model::text::NonEmptyText;
use crate::model::{ItemKind, grade::Grade};
use crate::write::{ChangeError, Touch};

use super::text::GradeText;

/// What a review records besides the revisions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReviewRequest {
    /// A note on what the reviewer found.
    pub note: Option<String>,
    /// The next review point of the item's grades.
    pub next: Option<Point>,
    /// A new grade for the item.
    pub grade: Option<GradeText>,
    /// Re-pin only this link.
    pub only: Option<Cited>,
    /// A person's review, which joins the item's context; the note goes with it.
    pub person: Option<PersonReview>,
}

/// A person's review of an item: who gave it and what it came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonReview {
    /// The person.
    pub by: String,
    /// What it came to.
    pub outcome: ReviewOutcome,
}

/// The person a review is recorded for: an agent records it only for the person it acts for, and a
/// person only for themselves. With no name given, that person.
///
/// # Errors
///
/// Fails with `ChangeError::Refused` when `by` names someone other than that person.
pub fn review_by(author: &Author, by: Option<&str>) -> Result<String, ChangeError> {
    let (own, whose) = match author {
        Author::Agent { acting_for, .. } => (acting_for, "the person you act for"),
        Author::Person { name } => (name, "yourself"),
    };
    match by {
        None => Ok(own.clone()),
        Some(b) if b == own => Ok(own.clone()),
        Some(b) => Err(ChangeError::refused(ReviewRefusal::NotYours {
            whose,
            own: own.clone(),
            by: b.to_owned(),
        })),
    }
}

fn no_area(code: &AreaCode) -> ChangeError {
    ChangeError::NoSuchArea {
        code: code.clone(),
        help: "name an area of the spec".to_owned(),
    }
}

fn live<'a>(spec: &'a Spec, id: &ItemId) -> Result<ItemRef<'a>, ChangeError> {
    let item = spec
        .item(id)
        .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
    if item.core().status.is_retired() {
        return Err(ChangeError::refused(ReviewRefusal::Retired(id.clone())));
    }
    Ok(item)
}

/// Review an item or an area: re-pin the links, set the grade and the next point, clear the
/// deferrals that came back and any put-off review, and keep the note.
///
/// # Errors
///
/// Fails with `ChangeError::NoSuchItem` or `ChangeError::NoSuchArea` when the target does not
/// exist, and `ChangeError::Refused` when the item is retired, the request asks for what the target
/// cannot hold (a grade, a link, a note or a context where there is none), the next point is not a
/// later date or a declared event, or the note is empty.
pub fn review(
    spec: &mut Spec,
    target: &DeferTarget,
    req: &ReviewRequest,
    config: &ReviewSection,
    today: Date,
) -> Result<Vec<Touch>, ChangeError> {
    match target {
        DeferTarget::Item(id) => review_item(spec, id, req, config, today),
        DeferTarget::Area(code) => review_area(spec, code, req, today),
    }
}

fn review_area(
    spec: &mut Spec,
    code: &AreaCode,
    req: &ReviewRequest,
    today: Date,
) -> Result<Vec<Touch>, ChangeError> {
    if req.note.is_some()
        || req.next.is_some()
        || req.grade.is_some()
        || req.only.is_some()
        || req.person.is_some()
    {
        return Err(ChangeError::refused(ReviewRefusal::AreaHoldsNone(
            code.clone(),
        )));
    }
    let keep = {
        let clock = Clock::new(spec, today);
        let entry = spec.areas.get(code).ok_or_else(|| no_area(code))?;
        kept_deferrals(&clock, &entry.area.deferrals)
    };
    let entry = spec.areas.get_mut(code).ok_or_else(|| no_area(code))?;
    entry.area.deferrals = keep;
    Ok(vec![Touch::Area(code.clone(), WriteAct::Reviewed)])
}

/// The deferrals a review leaves: those still waiting, except a put-off review (the review is done).
fn kept_deferrals(clock: &Clock<'_>, deferrals: &[Deferral]) -> Vec<Deferral> {
    deferrals
        .iter()
        .filter(|d| d.act != Act::Review && clock.came(&d.until).is_none())
        .cloned()
        .collect()
}

fn review_item(
    spec: &mut Spec,
    id: &ItemId,
    req: &ReviewRequest,
    config: &ReviewSection,
    today: Date,
) -> Result<Vec<Touch>, ChangeError> {
    let item = live(spec, id)?;
    for p in req
        .next
        .iter()
        .chain(req.grade.iter().filter_map(|g| g.review.as_ref()))
    {
        check_point(spec, p, today)?;
    }
    // What each link names now, computed before anything changes.
    let links = pinned(item);
    if let Some(only) = &req.only
        && !links.iter().any(|l| &l.target == only)
    {
        return Err(ChangeError::refused(ReviewRefusal::NoLink(
            id.clone(),
            only.clone(),
        )));
    }
    let fresh: Vec<(Cited, Current)> = links
        .iter()
        .filter(|l| req.only.as_ref().is_none_or(|o| o == &l.target))
        .filter_map(|l| current(spec, id, l).map(|c| (l.target.clone(), c)))
        .collect();
    let keep = kept_deferrals(&Clock::new(spec, today), &item.core().deferrals);
    let came: Vec<bool> = super::points::grade_points(item)
        .into_iter()
        .map(|p| Clock::new(spec, today).came(p).is_some())
        .collect();

    for (target, now) in &fresh {
        repin(spec, id, target, now)?;
    }
    set_grades(spec, id, req, config, today, &came)?;
    // A review records the report's markdown as it is now: a change to it is a new revision, so
    // each item citing the report becomes due.
    if let ItemId::Report(rid) = id
        && let Some(now) = spec.report_markdown.get(rid).cloned()
        && let Some(report) = spec.reports.get_mut(rid)
    {
        report.content = now;
    }
    let core = spec
        .core_mut(id)
        .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
    core.deferrals = keep;
    if let Some(note) = &req.note
        && note.trim().is_empty()
    {
        return Err(ChangeError::refused(ReviewRefusal::EmptyNote));
    }
    match (&req.person, &req.note) {
        (Some(p), note) => core.context.reviews.push(ContextReview {
            date: today,
            by: p.by.clone(),
            outcome: p.outcome,
            note: note.clone().unwrap_or_default(),
        }),
        (None, Some(note)) => core.review.notes.push(ReviewNote {
            date: today,
            note: note.clone(),
        }),
        (None, None) => {}
    }
    Ok(vec![Touch::Item(id.clone(), WriteAct::Reviewed)])
}

fn set_pin(pin: &mut Pin, now: &Current) {
    pin.revision = now.revision.clone();
    pin.grade = now.grade;
}

fn repin_citations(c: &mut Citations, target: &Cited, now: &Current) {
    let pin = match target {
        Cited::Item(ItemId::Decision(d)) => c.decisions.get_mut(d),
        Cited::Item(ItemId::Assumption(a)) => c.assumptions.get_mut(a),
        Cited::Item(ItemId::Report(r)) => c.reports.get_mut(r),
        Cited::Item(_) => None,
        Cited::Term(t) => {
            if let Some(r) = c.terms.get_mut(t) {
                *r = now.revision.clone();
            }
            None
        }
    };
    if let Some(p) = pin {
        set_pin(p, now);
    }
}

/// Pin one link of an item at its target's current revision and grade.
fn repin(spec: &mut Spec, id: &ItemId, target: &Cited, now: &Current) -> Result<(), ChangeError> {
    let missing = || ChangeError::NoSuchItem(id.clone());
    match id {
        ItemId::Need(n) => {
            let need = spec.needs.get_mut(n).ok_or_else(missing)?;
            if let Cited::Item(ItemId::Group(g)) = target
                && let Some(link) = need.serves.get_mut(g)
            {
                link.revision = now.revision.clone();
            }
        }
        ItemId::Requirement(r) => {
            let req = spec.requirements.get_mut(r).ok_or_else(missing)?;
            if let Cited::Item(t) = target {
                if &ItemId::from(req.parents.first.parent.clone()) == t {
                    set_pin(&mut req.parents.first.pin, now);
                }
                for l in &mut req.parents.later {
                    if &ItemId::from(l.parent.clone()) == t {
                        set_pin(&mut l.pin, now);
                    }
                }
            }
            repin_citations(&mut req.cites, target, now);
        }
        ItemId::Decision(d) => {
            let dec = spec.decisions.get_mut(d).ok_or_else(missing)?;
            repin_citations(&mut dec.grounds, target, now);
        }
        _ => {}
    }
    Ok(())
}

fn grades_mut<'a>(spec: &'a mut Spec, id: &ItemId) -> Vec<&'a mut Grade> {
    match id {
        ItemId::Assumption(a) => spec
            .assumptions
            .get_mut(a)
            .map(|a| &mut a.grade)
            .into_iter()
            .collect(),
        ItemId::Report(r) => spec
            .reports
            .get_mut(r)
            .map(|r| &mut r.grade)
            .into_iter()
            .collect(),
        ItemId::Need(n) => match spec.needs.get_mut(n) {
            Some(n) => n.serves.values_mut().map(|l| &mut l.grade).collect(),
            None => Vec::new(),
        },
        ItemId::Decision(d) => spec
            .decisions
            .get_mut(d)
            .and_then(|d| d.on_behalf.as_mut())
            .map(|o| &mut o.grade)
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

/// Give the item's grades a new grade or point; a grade whose point came gets the next one from
/// the configuration when the author names none.
fn set_grades(
    spec: &mut Spec,
    id: &ItemId,
    req: &ReviewRequest,
    config: &ReviewSection,
    today: Date,
    came: &[bool],
) -> Result<(), ChangeError> {
    let kind = id.kind();
    let grades = grades_mut(spec, id);
    if grades.is_empty() && (req.grade.is_some() || req.next.is_some()) {
        return Err(ChangeError::refused(ReviewRefusal::NoGrade(id.clone())));
    }
    if req.grade.is_some() && grades.len() > 1 {
        return Err(ChangeError::refused(ReviewRefusal::Grades(
            id.clone(),
            grades.len(),
        )));
    }
    let default_point = |c| {
        config
            .default_point(kind, c, today)
            .map_err(ChangeError::refused)
    };
    for (grade, came) in grades.into_iter().zip(came.iter().copied()) {
        if let Some(g) = &req.grade {
            grade.assessment = g.assessment;
        }
        let point = match (&req.grade, &req.next) {
            (
                Some(GradeText {
                    review: Some(p), ..
                }),
                _,
            ) => Some(p.clone()),
            (_, Some(p)) => Some(p.clone()),
            (Some(GradeText { review: None, .. }), None) => {
                Some(default_point(grade.assessment.confidence())?)
            }
            (None, None) if came && req.only.is_none() => {
                Some(default_point(grade.assessment.confidence())?)
            }
            (None, None) => None,
        };
        if let Some(p) = point {
            grade.review = p;
        }
    }
    Ok(())
}

/// Whether an act can be deferred for an item of this kind.
pub fn act_fits(kind: ItemKind, act: Act) -> bool {
    match act {
        Act::Decide | Act::Review => true,
        Act::Build => kind == ItemKind::Requirement,
        Act::Refine => matches!(
            kind,
            ItemKind::Need | ItemKind::NonGoal | ItemKind::Requirement
        ),
    }
}

/// Drop each deferral that came back of an act that a write carried out, as a review drops it: a
/// move in the lifecycle decides, and so does an edit of a decision or a question; a requirement
/// that a write leaves built in full is built, and its area with it once every requirement in
/// force there is; a requirement created or linked under a parent refines that parent. A deferral
/// still waiting stays, and a write that defers changes nothing here.
pub fn clear_acted(spec: &mut Spec, touched: &[Touch], today: Date) {
    let mut acted: Vec<(DeferTarget, Act)> = Vec::new();
    for t in touched {
        let Touch::Item(id, write) = t else {
            continue;
        };
        if *write == WriteAct::Deferred {
            continue;
        }
        let decided = *write == WriteAct::Status
            || (*write == WriteAct::Amended
                && matches!(id, ItemId::Decision(_) | ItemId::Question(_)));
        if decided {
            acted.push((DeferTarget::Item(id.clone()), Act::Decide));
        }
        let ItemId::Requirement(rid) = id else {
            continue;
        };
        let Some(req) = spec.requirements.get(rid) else {
            continue;
        };
        if crate::anchor::is_built(req) {
            acted.push((DeferTarget::Item(id.clone()), Act::Build));
            if super::points::area_built(spec, rid.area()) {
                acted.push((DeferTarget::Area(rid.area().clone()), Act::Build));
            }
        }
        if matches!(write, WriteAct::Created | WriteAct::Linked) {
            for p in req.parents.ids() {
                acted.push((DeferTarget::Item(p.clone().into()), Act::Refine));
            }
        }
    }
    let back: Vec<(DeferTarget, Act)> = {
        let clock = Clock::new(spec, today);
        acted
            .into_iter()
            .filter(|(target, act)| {
                super::points::deferrals_of(spec, target)
                    .iter()
                    .any(|d| d.act == *act && clock.came(&d.until).is_some())
            })
            .collect()
    };
    for (target, act) in back {
        let list = match &target {
            DeferTarget::Item(id) => spec.core_mut(id).map(|c| &mut c.deferrals),
            DeferTarget::Area(code) => spec.areas.get_mut(code).map(|e| &mut e.area.deferrals),
        };
        if let Some(list) = list {
            list.retain(|d| d.act != act);
        }
    }
}

/// Check that a point can be waited on now: a date still ahead, a named event declared.
fn check_point(spec: &Spec, point: &Point, today: Date) -> Result<(), ChangeError> {
    match point {
        Point::Date(d) if *d <= today => {
            Err(ChangeError::refused(ReviewRefusal::NotAhead(*d, today)))
        }
        Point::Event(Event::Named { name }) if !spec.file.events.contains_key(name) => Err(
            ChangeError::refused(ReviewRefusal::Undeclared(name.clone())),
        ),
        _ => Ok(()),
    }
}

/// Defer an act of an item or an area to a point, with a reason of one sentence; a deferral of the
/// same act is replaced.
///
/// # Errors
///
/// Fails with `ChangeError::NoSuchItem` or `ChangeError::NoSuchArea` when the target does not
/// exist, and `ChangeError::Refused` when the item is retired or has no such act, the reason is not
/// one sentence, the point is not a later date or a declared event, or the deferral waits on its
/// own return.
pub fn defer(
    spec: &mut Spec,
    target: &DeferTarget,
    deferral: Deferral,
    today: Date,
) -> Result<Vec<Touch>, ChangeError> {
    if !one_sentence(&deferral.reason) {
        return Err(ChangeError::refused(ReviewRefusal::NotOneSentence));
    }
    check_point(spec, &deferral.until, today)?;
    if let Point::Event(Event::DeferralBack { target: t, act }) = &deferral.until
        && t == target
        && *act == deferral.act
    {
        return Err(ChangeError::refused(ReviewRefusal::OwnReturn));
    }
    let (list, touch) = match target {
        DeferTarget::Item(id) => {
            live(spec, id)?;
            if !act_fits(id.kind(), deferral.act) {
                return Err(ChangeError::refused(ReviewRefusal::NoAct(
                    id.kind(),
                    deferral.act,
                )));
            }
            let core: &mut Core = spec
                .core_mut(id)
                .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
            (
                &mut core.deferrals,
                Touch::Item(id.clone(), WriteAct::Deferred),
            )
        }
        DeferTarget::Area(code) => {
            let entry = spec.areas.get_mut(code).ok_or_else(|| no_area(code))?;
            (
                &mut entry.area.deferrals,
                Touch::Area(code.clone(), WriteAct::Deferred),
            )
        }
    };
    match list.iter_mut().find(|d| d.act == deferral.act) {
        Some(old) => *old = deferral,
        None => list.push(deferral),
    }
    Ok(vec![touch])
}

/// Declare a named event: how one will know it happened, and its backstop date.
///
/// # Errors
///
/// Fails with `ChangeError::Refused` when the event is already declared or the backstop is not
/// after today.
pub fn declare(
    spec: &mut Spec,
    name: &EventName,
    how_you_will_know: NonEmptyText,
    backstop: Date,
    today: Date,
) -> Result<Vec<Touch>, ChangeError> {
    if spec.file.events.contains_key(name) {
        return Err(ChangeError::refused(ReviewRefusal::Declared(name.clone())));
    }
    if backstop <= today {
        return Err(ChangeError::refused(ReviewRefusal::BackstopNotAhead(
            backstop, today,
        )));
    }
    spec.file.events.insert(
        name.clone(),
        NamedEvent {
            how_you_will_know,
            backstop,
            fired: None,
        },
    );
    Ok(vec![Touch::Setup(WriteAct::Setup)])
}

/// Fire a named event today: whatever waits on it comes back.
///
/// # Errors
///
/// Fails with `ChangeError::Refused` when the event is not declared or has already fired.
pub fn fire(spec: &mut Spec, name: &EventName, today: Date) -> Result<Vec<Touch>, ChangeError> {
    let event = spec
        .file
        .events
        .get_mut(name)
        .ok_or_else(|| ChangeError::refused(ReviewRefusal::FireUndeclared(name.clone())))?;
    if let Some(on) = event.fired {
        return Err(ChangeError::refused(ReviewRefusal::Fired(name.clone(), on)));
    }
    event.fired = Some(today);
    Ok(vec![Touch::Setup(WriteAct::Setup)])
}

/// Describe a point for a confirmation line.
pub fn describe(point: &Point) -> String {
    PointText(point).to_string()
}

/// Why a review, a deferral or an event is refused.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ReviewRefusal {
    /// A review for someone other than the author or the person the agent acts for.
    #[error("a review is recorded only for {whose} ({own}), not for {by}")]
    NotYours {
        /// Whom the review may be for, in words.
        whose: &'static str,
        /// The name it may be for.
        own: String,
        /// The name given.
        by: String,
    },
    /// A retired item.
    #[error("{0} is retired")]
    Retired(ItemId),
    /// A grade, link, note or context for an area.
    #[error(
        "area {0} holds no grade, link, note or context; review its items, or defer the area again"
    )]
    AreaHoldsNone(AreaCode),
    /// `--only` names a link the item does not hold.
    #[error("{0} holds no link to {1}")]
    NoLink(ItemId, Cited),
    /// A note of blanks.
    #[error("the note is empty; say what the review found")]
    EmptyNote,
    /// A grade or a next point for an item with no grade.
    #[error("{0} holds no grade, so no review point; to come back to it later, defer its review")]
    NoGrade(ItemId),
    /// One grade for an item holding several.
    #[error("{0} holds {1} grades, one on each group link; grade each link with `link`")]
    Grades(ItemId, usize),
    /// A date to wait on that is not after today.
    #[error("{0} is not after today ({1}); a wait comes back at a later date")]
    NotAhead(Date, Date),
    /// An event to wait on that is not declared.
    #[error("event `{0}` is not declared; declare it with --know TEXT --backstop DATE")]
    Undeclared(EventName),
    /// A reason of more or less than one sentence.
    #[error("the reason must be one sentence on why the act waits")]
    NotOneSentence,
    /// A deferral waiting on its own return.
    #[error("a deferral cannot wait on its own return")]
    OwnReturn,
    /// An act the kind does not have.
    #[error("a {0} has no {act} to defer", act = act_word(*.1))]
    NoAct(ItemKind, Act),
    /// An event declared already.
    #[error("event `{0}` is already declared")]
    Declared(EventName),
    /// A backstop not after today.
    #[error("the backstop {0} is not after today ({1})")]
    BackstopNotAhead(Date, Date),
    /// An event to fire that is not declared.
    #[error(
        "event `{0}` is not declared; declare it where something waits on it (`defer ... --until {0} --know TEXT --backstop DATE`)"
    )]
    FireUndeclared(EventName),
    /// An event fired already.
    #[error("event `{0}` already fired on {1}")]
    Fired(EventName, Date),
}
