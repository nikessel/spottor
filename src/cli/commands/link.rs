//! `link` and `unlink`: a citation, a parent with its reason, a need's served group with its
//! grade, a spike's report, a question's answer. Each link pins the target's revision (and grade).

use super::super::{CliError, Env};
use super::apply::{Done, current, refuse, transact};
use crate::model::Spec;
use crate::model::grade::Grade;
use crate::model::history::WriteAct;
use crate::model::id::ItemId;
use crate::model::kinds::Answer;
use crate::model::link::{Citations, FirstParent, GroupLink, LaterParent, ParentId, Pin};
use crate::model::spec::Resolution;
use crate::write::{ChangeError, Touch};

/// Arguments of `link`.
#[derive(Debug, clap::Args)]
pub struct LinkArgs {
    /// The item that holds the link.
    pub from: ItemId,
    /// What it links to.
    pub to: ItemId,
    /// Why a requirement also refines this parent (needed for every parent after the first).
    #[arg(long)]
    pub reason: Option<String>,
    /// The grade of a need's link to a group: `high/likely@2027-01-25`.
    #[arg(long, value_name = "GRADE")]
    pub grade: Option<Grade>,
}

/// Arguments of `unlink`.
#[derive(Debug, clap::Args)]
pub struct UnlinkArgs {
    /// The item that holds the link.
    pub from: ItemId,
    /// What it links to.
    pub to: ItemId,
}

/// Run `link`.
pub fn run_link(env: &Env, a: LinkArgs) -> Result<u8, CliError> {
    transact(env, |spec| link(spec, &a))
}

/// Run `unlink`.
pub fn run_unlink(env: &Env, a: UnlinkArgs) -> Result<u8, CliError> {
    transact(env, |spec| {
        let from = current(spec, &a.from)?;
        // A link to an item that is gone can still be removed under the id it names.
        let to = match spec.resolve(&a.to) {
            Resolution::Held(now) | Resolution::Moved(now) => now,
            Resolution::Erased(_) | Resolution::Nowhere => a.to.clone(),
        };
        unlink(spec, &from, &to)
    })
}

fn pin(spec: &Spec, id: &ItemId) -> Result<Pin, ChangeError> {
    let item = spec
        .item(id)
        .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
    if item.core().status.is_retired() {
        return Err(refuse(format!("{id} is retired; link to what replaced it")));
    }
    Ok(Pin {
        revision: item.revision(),
        grade: item.assessment(),
    })
}

/// The id as a requirement's parent, if it is of a kind a requirement refines.
fn as_parent(id: &ItemId) -> Option<ParentId> {
    match id {
        ItemId::Need(n) => Some(ParentId::Need(*n)),
        ItemId::NonGoal(n) => Some(ParentId::NonGoal(*n)),
        ItemId::Requirement(r) => Some(ParentId::Requirement(r.clone())),
        _ => None,
    }
}

fn cannot(from: &ItemId, to: &ItemId) -> ChangeError {
    refuse(format!(
        "a {} does not link to a {} ({from} to {to}); a requirement links to parents (needs, non-goals, requirements) and cites decisions, assumptions and reports; a decision cites those and answers a question; a need serves groups; a spike links its report; a question links the decision that answers it",
        from.kind(),
        to.kind()
    ))
}

fn already(from: &ItemId, to: &ItemId) -> ChangeError {
    refuse(format!(
        "{from} already links to {to}; to take its new revision, review the link"
    ))
}

/// Add a citation of `to` to `c`; false when it was there.
fn cite(c: &mut Citations, to: &ItemId, p: Pin) -> Option<bool> {
    Some(match to {
        ItemId::Decision(d) => c.decisions.insert(d.clone(), p).is_none(),
        ItemId::Assumption(a) => c.assumptions.insert(a.clone(), p).is_none(),
        ItemId::Report(r) => c.reports.insert(r.clone(), p).is_none(),
        _ => return None,
    })
}

fn uncite(c: &mut Citations, to: &ItemId) -> bool {
    match to {
        ItemId::Decision(d) => c.decisions.remove(d).is_some(),
        ItemId::Assumption(a) => c.assumptions.remove(a).is_some(),
        ItemId::Report(r) => c.reports.remove(r).is_some(),
        _ => false,
    }
}

fn link(spec: &mut Spec, a: &LinkArgs) -> Result<Done, ChangeError> {
    let (from, to) = (&current(spec, &a.from)?, &current(spec, &a.to)?);
    if from == to {
        return Err(refuse(format!("{from} cannot link to itself")));
    }
    let p = pin(spec, to)?;
    let missing = || ChangeError::NoSuchItem(from.clone());
    if spec
        .item(from)
        .is_some_and(|i| i.core().status.is_retired())
    {
        return Err(refuse(format!(
            "{from} is retired; a retired item gains no link"
        )));
    }
    if a.reason.is_some() && !matches!(from, ItemId::Requirement(_)) {
        return Err(refuse("--reason is for a requirement's later parent"));
    }
    if a.grade.is_some() && !matches!((from, to), (ItemId::Need(_), ItemId::Group(_))) {
        return Err(refuse("--grade is for a need's link to a group"));
    }
    match from {
        ItemId::Requirement(r) => {
            let req = spec.requirements.get_mut(r).ok_or_else(missing)?;
            if let Some(parent) = as_parent(to) {
                if req.parents.ids().any(|q| q == &parent) {
                    return Err(already(from, to));
                }
                let reason = a
                    .reason
                    .clone()
                    .filter(|r| !r.trim().is_empty())
                    .ok_or_else(|| {
                        refuse(format!(
                            "{to} would be a later parent of {from}: say why with --reason TEXT"
                        ))
                    })?;
                req.parents.later.push(LaterParent {
                    parent,
                    pin: p,
                    reason,
                });
            } else {
                if a.reason.is_some() {
                    return Err(refuse("--reason is for a parent, not a citation"));
                }
                match cite(&mut req.cites, to, p) {
                    Some(true) => {}
                    Some(false) => return Err(already(from, to)),
                    None => return Err(cannot(from, to)),
                }
            }
        }
        ItemId::Decision(d) => {
            let dec = spec.decisions.get_mut(d).ok_or_else(missing)?;
            if let ItemId::Question(q) = to {
                if dec.answers.is_some() {
                    return Err(refuse(format!(
                        "{from} already answers a question; unlink it first"
                    )));
                }
                dec.answers = Some(q.clone());
            } else {
                match cite(&mut dec.grounds, to, p) {
                    Some(true) => {}
                    Some(false) => return Err(already(from, to)),
                    None => return Err(cannot(from, to)),
                }
            }
        }
        ItemId::Need(n) => {
            let ItemId::Group(g) = to else {
                return Err(cannot(from, to));
            };
            let grade = a.grade.clone().ok_or_else(|| {
                refuse(
                    "a need's link to a group holds a grade: add --grade CONFIDENCE[/LIKELIHOOD]@DATE",
                )
            })?;
            let need = spec.needs.get_mut(n).ok_or_else(missing)?;
            if need.serves.contains_key(g) {
                return Err(already(from, to));
            }
            need.serves.insert(
                *g,
                GroupLink {
                    revision: p.revision,
                    grade,
                },
            );
        }
        ItemId::Spike(s) => {
            let ItemId::Report(r) = to else {
                return Err(cannot(from, to));
            };
            let spike = spec.spikes.get_mut(s).ok_or_else(missing)?;
            if spike.report.is_some() {
                return Err(refuse(format!(
                    "{from} already links a report; unlink it first"
                )));
            }
            spike.report = Some(r.clone());
        }
        ItemId::Question(q) => {
            let ItemId::Decision(d) = to else {
                return Err(cannot(from, to));
            };
            let question = spec.questions.get_mut(q).ok_or_else(missing)?;
            if question.answer.is_some() {
                return Err(refuse(format!(
                    "{from} is answered already; unlink the answer first"
                )));
            }
            question.answer = Some(Answer::Decision(d.clone()));
        }
        _ => return Err(cannot(from, to)),
    }
    Ok(Done {
        touched: vec![Touch::Item(from.clone(), WriteAct::Linked)],
        said: format!("linked {from} to {to}"),
    })
}

fn unlink(spec: &mut Spec, from: &ItemId, to: &ItemId) -> Result<Done, ChangeError> {
    let missing = || ChangeError::NoSuchItem(from.clone());
    let absent = || refuse(format!("{from} does not link to {to}"));
    match from {
        ItemId::Requirement(r) => {
            let req = spec.requirements.get_mut(r).ok_or_else(missing)?;
            if let Some(parent) = as_parent(to) {
                let parents = &mut req.parents;
                if parents.first.parent == parent {
                    if parents.later.is_empty() {
                        return Err(refuse(format!(
                            "{to} is the only parent of {from}; a requirement needs one, so link another first"
                        )));
                    }
                    // The next parent becomes the first, which needs no reason.
                    let next = parents.later.remove(0);
                    parents.first = FirstParent {
                        parent: next.parent,
                        pin: next.pin,
                    };
                } else {
                    let before = parents.later.len();
                    parents.later.retain(|l| l.parent != parent);
                    if parents.later.len() == before {
                        return Err(absent());
                    }
                }
            } else if !uncite(&mut req.cites, to) {
                return Err(absent());
            }
        }
        ItemId::Decision(d) => {
            let dec = spec.decisions.get_mut(d).ok_or_else(missing)?;
            match to {
                ItemId::Question(q) if dec.answers.as_ref() == Some(q) => dec.answers = None,
                _ if uncite(&mut dec.grounds, to) => {}
                _ => return Err(absent()),
            }
        }
        ItemId::Need(n) => {
            let need = spec.needs.get_mut(n).ok_or_else(missing)?;
            let ItemId::Group(g) = to else {
                return Err(absent());
            };
            if need.serves.remove(g).is_none() {
                return Err(absent());
            }
        }
        ItemId::Spike(s) => {
            let spike = spec.spikes.get_mut(s).ok_or_else(missing)?;
            match (to, &spike.report) {
                (ItemId::Report(r), Some(held)) if r == held => spike.report = None,
                _ => return Err(absent()),
            }
        }
        ItemId::Question(q) => {
            let question = spec.questions.get_mut(q).ok_or_else(missing)?;
            match (to, &question.answer) {
                (ItemId::Decision(d), Some(Answer::Decision(held))) if d == held => {
                    question.answer = None;
                }
                _ => return Err(absent()),
            }
        }
        _ => {
            if spec.item(from).is_none() {
                return Err(missing());
            }
            return Err(absent());
        }
    }
    Ok(Done {
        touched: vec![Touch::Item(from.clone(), WriteAct::Unlinked)],
        said: format!("unlinked {from} from {to}"),
    })
}
