//! The checks of the item model, registered with the check registry.

use std::collections::BTreeMap;

use petgraph::algo::tarjan_scc;
use petgraph::graph::{DiGraph, NodeIndex};

use crate::diag::{Code, Ctx, Diagnostic, Registry, Subject};
use crate::model::Spec;
use crate::model::id::{ItemId, RequirementId};
use crate::model::kinds::{Answer, LockIn};
use crate::model::lifecycle::Lifecycle;
use crate::model::link::ParentId;
use crate::store::layout;

/// Register the model's passes.
pub fn register(r: &mut Registry) {
    r.register("broken-links", broken_links);
    r.register("parent-cycles", parent_cycles);
    r.register("requirements-in-areas", requirements_in_areas);
    r.register("area-dependencies", area_dependencies);
    r.register("citations-across-areas", citations_across_areas);
    r.register("needs-serve-groups", needs_serve_groups);
    r.register("decisions-reject-something", decisions_reject_something);
    r.register(
        "one-way-requirements-rest-on-decisions",
        one_way_rest_on_decisions,
    );
    r.register("non-goals-name-guards", non_goals_name_guards);
    r.register("answers-held-on-both-sides", answers_held_on_both_sides);
}

fn at(ctx: &Ctx<'_>, id: &ItemId) -> std::path::PathBuf {
    ctx.spec_dir.join(layout::item_path(id))
}

/// Every item an item names (a link, an answer, a report, a successor, a weak ground) exists, live
/// or retired, or a tombstone leads on from it.
fn broken_links(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        let links: Vec<ItemId> = item.links().into_iter().map(|(t, _)| t).collect();
        for target in item.refs() {
            if spec.item(&target).is_none() && !spec.unreadable.contains(&target) {
                let help = match spec.tombstones.get(&target) {
                    Some(t) => format!(
                        "{target} no longer names an item ({:?}); name what replaced it",
                        t.fate
                    ),
                    None if links.contains(&target) => format!(
                        "create {target}, or remove the link with `spottor unlink {id} {target}`"
                    ),
                    None => format!("create {target}, or edit {id} so it no longer names it"),
                };
                out.push(
                    Diagnostic::new(
                        Code::BrokenLink,
                        Subject::Item(id.clone()),
                        format!("{id} names {target}, which does not exist"),
                    )
                    .at(at(ctx, &id))
                    .help(help),
                );
            }
        }
    }
    out
}

/// The parent links of requirements form no cycle; each cycle is named in full.
fn parent_cycles(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut graph = DiGraph::<&RequirementId, ()>::new();
    let index: BTreeMap<&RequirementId, NodeIndex> = spec
        .requirements
        .keys()
        .map(|k| (k, graph.add_node(k)))
        .collect();
    for (id, req) in &spec.requirements {
        let from = index[id];
        for p in req.parents.ids() {
            if let ParentId::Requirement(parent) = p
                && let Some(&to) = index.get(parent)
            {
                graph.add_edge(from, to, ());
            }
        }
    }
    let mut out = Vec::new();
    for scc in tarjan_scc(&graph) {
        let is_cycle = scc.len() > 1 || scc.first().is_some_and(|n| graph.contains_edge(*n, *n));
        if !is_cycle {
            continue;
        }
        let mut members: Vec<&RequirementId> = scc.iter().map(|n| graph[*n]).collect();
        members.sort();
        let Some(lowest) = members.first() else {
            continue;
        };
        let first = ItemId::Requirement((*lowest).clone());
        let members: Vec<String> = members.iter().map(ToString::to_string).collect();
        out.push(
            Diagnostic::new(
                Code::ParentCycle,
                Subject::Item(first.clone()),
                format!(
                    "the parent links form a cycle through {}",
                    members.join(", ")
                ),
            )
            .at(at(ctx, &first))
            .help(
                "a parent covers a larger part than its child; remove the link that points back up",
            ),
        );
    }
    out
}

/// Each requirement belongs to an area that exists; with no area at all, say how to add one.
fn requirements_in_areas(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    spec.requirements
        .keys()
        .filter(|id| !spec.areas.contains_key(id.area()))
        .map(|id| {
            let item = ItemId::Requirement(id.clone());
            let help = if spec.areas.is_empty() {
                format!("the spec has no area yet; add one first with `spottor new area {} --name NAME --purpose TEXT --risk low`", id.area())
            } else {
                format!("add the area with `spottor new area {} --name NAME --purpose TEXT --risk low`, or move the requirement", id.area())
            };
            Diagnostic::new(Code::RequirementWithoutArea, Subject::Item(item.clone()), format!("{item} is in area {}, which does not exist", id.area()))
                .at(at(ctx, &item))
                .help(help)
        })
        .collect()
}

/// `may_depend_on` names existing areas, never the area itself.
fn area_dependencies(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (code, entry) in &spec.areas {
        for dep in &entry.area.may_depend_on {
            let why = if dep == code {
                Some("itself")
            } else if !spec.areas.contains_key(dep) {
                Some("an area that does not exist")
            } else {
                None
            };
            if let Some(why) = why {
                out.push(
                    Diagnostic::new(
                        Code::UnknownAreaDependency,
                        Subject::Area(code.clone()),
                        format!("area {code} may depend on {dep}, {why}"),
                    )
                    .at(ctx
                        .spec_dir
                        .join(layout::area_path(code))
                        .join(layout::AREA_JSON))
                    .help("remove it from `may_depend_on`"),
                );
            }
        }
    }
    out
}

/// An item of one area cites an item of another only where its area may depend on that one.
fn citations_across_areas(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        let Some(own) = id.area() else { continue };
        let Some(entry) = spec.areas.get(own) else {
            continue;
        };
        for (target, _) in item.links() {
            let Some(theirs) = target.area() else {
                continue;
            };
            if theirs != own && !entry.area.may_depend_on.contains(theirs) {
                out.push(
                    Diagnostic::new(
                        Code::CitationAcrossAreas,
                        Subject::Item(id.clone()),
                        format!(
                            "{id} cites {target}, but area {own} may not depend on area {theirs}"
                        ),
                    )
                    .at(at(ctx, &id))
                    .help(format!(
                        "add {theirs} to `may_depend_on` in area {own}, or cite something else"
                    )),
                );
            }
        }
    }
    out
}

/// Each need serves at least one group.
fn needs_serve_groups(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    spec.needs
        .iter()
        .filter(|(_, n)| n.serves.is_empty() && !n.core.status.is_retired())
        .map(|(id, _)| {
            let item = ItemId::Need(*id);
            Diagnostic::new(
                Code::NeedWithoutGroup,
                Subject::Item(item.clone()),
                format!("{item} serves no user group"),
            )
            .at(at(ctx, &item))
            .help("link it to the groups it serves, each link with a grade")
        })
        .collect()
}

/// A decision names at least one option it rejected.
fn decisions_reject_something(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    spec.decisions
        .iter()
        .filter(|(_, d)| d.rejected.is_empty() && !d.core.status.is_retired())
        .map(|(id, _)| {
            let item = ItemId::Decision(id.clone());
            Diagnostic::new(Code::DecisionWithoutRejected, Subject::Item(item.clone()), format!("{item} names no rejected option"))
                .at(at(ctx, &item))
                .help("add the options it rejected, each with why: a reader needs them to defend the choice")
        })
        .collect()
}

/// A one-way requirement rests on at least one accepted decision.
fn one_way_rest_on_decisions(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    spec.requirements
        .iter()
        .filter(|(_, r)| r.lock_in == LockIn::OneWay && !r.core.status.is_retired())
        .filter(|(_, r)| {
            !r.cites
                .decisions
                .keys()
                .any(|d| spec.decisions.get(d).is_some_and(|d| matches!(d.core.status, Lifecycle::Active { .. })))
        })
        .map(|(id, _)| {
            let item = ItemId::Requirement(id.clone());
            Diagnostic::new(Code::OneWayWithoutDecision, Subject::Item(item.clone()), format!("{item} is one-way but cites no accepted decision"))
                .at(at(ctx, &item))
                .help("cite the accepted decision that chose this; a one-way choice is decided before it is required")
        })
        .collect()
}

/// A non-goal names at least one guard: what a builder would likely add unasked, which it blocks.
fn non_goals_name_guards(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    spec.non_goals
        .iter()
        .filter(|(_, n)| n.guards.is_empty() && !n.core.status.is_retired())
        .map(|(id, _)| {
            let item = ItemId::NonGoal(*id);
            Diagnostic::new(
                Code::NonGoalWithoutGuard,
                Subject::Item(item.clone()),
                format!("{item} names no guard"),
            )
            .at(at(ctx, &item))
            .help(format!(
                "add one with `spottor amend {item} --guard TEXT`: a sentence naming what a builder would likely add unasked, which this non-goal blocks"
            ))
        })
        .collect()
}

/// A decision that answers a question is the question's answer, and the other way round: the link
/// is held on both sides, so it reads the same from either.
fn answers_held_on_both_sides(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (d, dec) in &spec.decisions {
        let Some(q) = &dec.answers else { continue };
        let Some(question) = spec.questions.get(q) else {
            continue; // a broken link, reported as one
        };
        if !matches!(&question.answer, Some(Answer::Decision(h)) if h == d) {
            let item = ItemId::Decision(d.clone());
            out.push(
                Diagnostic::new(
                    Code::OneSidedAnswer,
                    Subject::Item(item.clone()),
                    format!("{item} answers {q}, but {q} does not name {item} as its answer"),
                )
                .at(at(ctx, &item))
                .help(format!(
                    "make both sides agree: `spottor unlink {item} {q}`, then `spottor link {item} {q}`"
                )),
            );
        }
    }
    for (q, question) in &spec.questions {
        let Some(Answer::Decision(d)) = &question.answer else {
            continue;
        };
        let Some(dec) = spec.decisions.get(d) else {
            continue;
        };
        if dec.answers.as_ref() != Some(q) {
            let item = ItemId::Question(q.clone());
            out.push(
                Diagnostic::new(
                    Code::OneSidedAnswer,
                    Subject::Item(item.clone()),
                    format!("{item} is answered by {d}, but {d} does not name {item} as the question it answers"),
                )
                .at(at(ctx, &item))
                .help(format!(
                    "make both sides agree: `spottor unlink {item} {d}`, then `spottor link {item} {d}`"
                )),
            );
        }
    }
    out
}
