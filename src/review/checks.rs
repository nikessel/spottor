//! The review checks: due items, chains without a backstop, weak grounds, deferral reasons, and
//! deferrals back for longer than `[review] escalate_after`.

use std::path::PathBuf;

use super::due::{Dueable, due};
use super::points::{Clock, Ending, EventText, PointText, act_word, grade_points};
use super::weak::unexplained;
use crate::diag::{Code, Ctx, Diagnostic, Registry, Subject};
use crate::model::Spec;
use crate::model::id::{AreaCode, ItemId};
use crate::model::point::{Act, Deferral, Point};
use crate::store::layout;

/// Register the review passes.
pub fn register(r: &mut Registry) {
    r.register("due-items", due_items);
    r.register("chains-end-in-backstops", chains_end_in_backstops);
    r.register("weak-grounds", weak_grounds);
    r.register("deferral-reasons", deferral_reasons);
    r.register("overdue-deferrals", overdue_deferrals);
    r.register("context-due", super::context::context_due);
}

fn item_path(ctx: &Ctx<'_>, id: &ItemId) -> PathBuf {
    ctx.spec_dir.join(layout::item_path(id))
}

fn area_path(ctx: &Ctx<'_>, code: &AreaCode) -> PathBuf {
    ctx.spec_dir
        .join(layout::area_path(code))
        .join(layout::AREA_JSON)
}

/// Each due item and area, as one warning listing every cause, about the act of review.
fn due_items(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    due(spec, ctx.today)
        .into_iter()
        .map(|d| {
            let causes: Vec<String> = d.causes.iter().map(ToString::to_string).collect();
            let (subject, path, name) = match &d.what {
                Dueable::Item(id) => (
                    Subject::Item(id.clone()),
                    item_path(ctx, id),
                    id.to_string(),
                ),
                Dueable::Area(code) => (
                    Subject::Area(code.clone()),
                    area_path(ctx, code),
                    code.to_string(),
                ),
            };
            Diagnostic::new(
                Code::DueForReview,
                subject.clone(),
                format!("{subject} is due for review: {}", causes.join("; ")),
            )
            .at(path)
            .help(format!(
                "review it with `spottor review {name} --note TEXT`, or put the review off with `spottor defer {name} --act review --until POINT --reason SENTENCE`"
            ))
            .about(Act::Review)
        })
        .collect()
}

/// Where a wait lives, for the message.
enum Owner<'a> {
    Item(ItemId, &'a str),
    Area(&'a AreaCode),
}

/// Every wait in the spec: grade review points, deferrals, spike ends.
fn waits(spec: &Spec) -> Vec<(Owner<'_>, &Point)> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        if item.core().status.is_retired() {
            continue;
        }
        for p in grade_points(item) {
            out.push((Owner::Item(id.clone(), "the review point of its grade"), p));
        }
        for d in &item.core().deferrals {
            out.push((Owner::Item(id.clone(), deferral_word(d)), &d.until));
        }
        if let crate::model::spec::ItemRef::Spike(s) = item {
            out.push((Owner::Item(id.clone(), "the point that ends it"), &s.ends));
        }
    }
    for (code, e) in &spec.areas {
        for d in &e.area.deferrals {
            out.push((Owner::Area(code), &d.until));
        }
    }
    out
}

fn deferral_word(d: &Deferral) -> &'static str {
    match d.act {
        Act::Decide => "its deferred decide",
        Act::Build => "its deferred build",
        Act::Review => "its deferred review",
        Act::Refine => "its deferred refine",
    }
}

/// Each wait whose chain of events ends at no date.
fn chains_end_in_backstops(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let clock = Clock::new(spec, ctx.today);
    let mut out = Vec::new();
    for (owner, point) in waits(spec) {
        let Ending::Open { cycle, undeclared } = clock.ending(point) else {
            continue;
        };
        let mut why = Vec::new();
        if let Some(c) = cycle {
            let names: Vec<String> = c.iter().map(|e| EventText(e).to_string()).collect();
            why.push(format!("it loops back through {}", names.join(" -> ")));
        }
        for u in &undeclared {
            why.push(format!("event `{u}` is not declared in spec.json"));
        }
        if why.is_empty() {
            why.push("no event in it is bounded by a date".to_owned());
        }
        let (subject, path, what) = match owner {
            Owner::Item(id, what) => (Subject::Item(id.clone()), item_path(ctx, &id), what),
            Owner::Area(code) => (
                Subject::Area(code.clone()),
                area_path(ctx, code),
                "a deferral of the area",
            ),
        };
        out.push(
            Diagnostic::new(
                Code::ChainWithoutBackstop,
                subject.clone(),
                format!(
                    "{what} of {subject} waits on {}, a chain of events that ends in no backstop: {}",
                    PointText(point),
                    why.join("; ")
                ),
            )
            .at(path)
            .help("end the chain at a date: wait on a named event (each has a backstop date), or give the item it waits on a review point or deferral with a date"),
        );
    }
    out
}

/// Each weak ground an item rests on with no wait and no reason.
fn weak_grounds(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let below = ctx.config.review.weak_below;
    unexplained(spec, below)
        .into_iter()
        .map(|w| {
            Diagnostic::new(
                Code::WeakGrounds,
                Subject::Item(w.item.clone()),
                format!(
                    "{} rests on {}, graded at {} confidence (weak below {}), and neither waits for it nor says why",
                    w.item,
                    w.ground,
                    w.confidence.as_str(),
                    below.as_str()
                ),
            )
            .at(item_path(ctx, &w.item))
            .help(format!(
                "wait for it with `spottor defer {} --act {} --until {}:{} --reason SENTENCE`, or record why it goes ahead in `review.weak_grounds`",
                w.item,
                act_word(Act::Build),
                w.ground,
                below.as_str()
            ))
        })
        .collect()
}

/// Whether a text is one sentence: not empty, and no sentence end followed by another sentence.
pub fn one_sentence(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return false;
    }
    let chars: Vec<char> = t.chars().collect();
    !chars
        .windows(3)
        .any(|w| matches!(w[0], '.' | '!' | '?') && w[1] == ' ' && w[2].is_uppercase())
}

/// Each deferral whose reason is more than one sentence (an empty reason does not load).
fn deferral_reasons(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let bad = |d: &&Deferral| !one_sentence(&d.reason);
    for (id, item) in spec.items() {
        for d in item.core().deferrals.iter().filter(bad) {
            out.push(reason_diag(
                Subject::Item(id.clone()),
                item_path(ctx, &id),
                d,
            ));
        }
    }
    for (code, e) in &spec.areas {
        for d in e.area.deferrals.iter().filter(bad) {
            out.push(reason_diag(
                Subject::Area(code.clone()),
                area_path(ctx, code),
                d,
            ));
        }
    }
    out
}

/// Each deferral that came back at least `[review] escalate_after` ago and is still there: no one
/// acted on it, reviewed its item or deferred it again. Off when the setting is left out; a
/// deferral back by an event of no known date never turns.
fn overdue_deferrals(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let Some(wait) = ctx.config.review.escalate_after else {
        return Vec::new();
    };
    let clock = Clock::new(spec, ctx.today);
    let overdue = |d: &Deferral| -> Option<jiff::civil::Date> {
        let on = clock.came(&d.until)?.on(spec)?;
        // A wait past the last date spottor can hold never ends.
        let by = super::config::after(on, wait).ok()?;
        (by <= ctx.today).then_some(on)
    };
    let diag = |subject: Subject, path: PathBuf, name: String, d: &Deferral, on| {
        Diagnostic::new(
            Code::DeferralOverdue,
            subject.clone(),
            format!(
                "the deferred {} of {subject} came back on {on}, {wait} or more ago (escalate_after)",
                act_word(d.act)
            ),
        )
        .at(path)
        .help(format!(
            "do the {act} (doing it clears the deferral), review it with `spottor review {name} --note TEXT`, or defer it again with `spottor defer {name} --act {act} --until POINT --reason SENTENCE`",
            act = act_word(d.act)
        ))
    };
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        if item.core().status.is_retired() {
            continue;
        }
        for d in &item.core().deferrals {
            if let Some(on) = overdue(d) {
                out.push(diag(
                    Subject::Item(id.clone()),
                    item_path(ctx, &id),
                    id.to_string(),
                    d,
                    on,
                ));
            }
        }
    }
    for (code, e) in &spec.areas {
        for d in &e.area.deferrals {
            if let Some(on) = overdue(d) {
                out.push(diag(
                    Subject::Area(code.clone()),
                    area_path(ctx, code),
                    code.to_string(),
                    d,
                    on,
                ));
            }
        }
    }
    out
}

fn reason_diag(subject: Subject, path: PathBuf, d: &Deferral) -> Diagnostic {
    Diagnostic::new(
        Code::DeferralReason,
        subject.clone(),
        format!(
            "the deferral of {} of {subject} has a reason of more than one sentence",
            act_word(d.act)
        ),
    )
    .at(path)
    .help("give each deferral one sentence on why the act waits")
}
