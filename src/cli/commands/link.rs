//! `link` and `unlink`: a citation, a parent with its reason, a need's served group with its
//! grade, a spike's report, a question's answer. Each link pins the target's revision (and grade).

use super::super::{CliError, Env};
use super::apply::{Done, current, transact};
use crate::model::grade::Grade;
use crate::model::history::WriteAct;
use crate::model::id::{DecisionId, ItemId, QuestionId};
use crate::model::kinds::Answer;
use crate::model::link::{Citations, FirstParent, GroupLink, LaterParent, ParentId, Pin};
use crate::model::spec::Resolution;
use crate::model::text::NonEmptyText;
use crate::model::{ItemKind, Spec};
use crate::review::text::GradeText;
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
    /// The grade of a need's link to a group: `high/likely@2027-01-25` (with no point, the
    /// configuration's for the confidence).
    #[arg(long, value_name = "GRADE")]
    pub grade: Option<GradeText>,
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
///
/// # Errors
///
/// Fails with `CliError::Usage` when `--grade` does not resolve, and as `apply::transact` does
/// otherwise: the change refuses when an item does not exist or is retired, the kinds do not link,
/// the link is there already, or `--reason` or `--grade` is missing or does not fit the link.
pub fn run_link(env: &Env, a: LinkArgs) -> Result<u8, CliError> {
    let grade = match &a.grade {
        Some(g) => {
            let repo = env.repo()?;
            let config = env.config(&repo, &env.one_spec(&repo)?)?;
            Some(
                g.resolve(&config.review, ItemKind::Need, env.today)
                    .map_err(CliError::usage)?,
            )
        }
        None => None,
    };
    transact(env, |spec| link(spec, &a, grade))
}

/// Run `unlink`.
///
/// # Errors
///
/// Fails as `apply::transact` does, the change refusing when the item that holds the link does
/// not exist, it does not link to the other, or the link is the only parent of a requirement.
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
        return Err(ChangeError::refused(LinkRefusal::RetiredTarget(id.clone())));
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
    ChangeError::refused(LinkRefusal::Cannot(from.clone(), to.clone()))
}

fn already(from: &ItemId, to: &ItemId) -> ChangeError {
    ChangeError::refused(LinkRefusal::Already(from.clone(), to.clone()))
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

/// A decision answers a question. Both hold the link, the decision's `answers` and the question's
/// `answer`, so it reads the same from either side; this writes both or neither.
pub(crate) fn answer(spec: &mut Spec, d: &DecisionId, q: &QuestionId) -> Result<(), ChangeError> {
    let (dec, question) = match (spec.decisions.get(d), spec.questions.get(q)) {
        (Some(dec), Some(question)) => (dec, question),
        (None, _) => return Err(ChangeError::NoSuchItem(ItemId::Decision(d.clone()))),
        (_, None) => return Err(ChangeError::NoSuchItem(ItemId::Question(q.clone()))),
    };
    let held_by_d = dec.answers.as_ref() == Some(q);
    let held_by_q = matches!(&question.answer, Some(Answer::Decision(h)) if h == d);
    if held_by_d && held_by_q {
        return Err(already(
            &ItemId::Decision(d.clone()),
            &ItemId::Question(q.clone()),
        ));
    }
    if let Some(other) = dec.answers.as_ref().filter(|h| *h != q) {
        return Err(ChangeError::refused(LinkRefusal::AnswersOther(
            d.clone(),
            other.clone(),
        )));
    }
    if question.answer.is_some() && !held_by_q {
        return Err(ChangeError::refused(LinkRefusal::Answered(q.clone())));
    }
    if let Some(dec) = spec.decisions.get_mut(d) {
        dec.answers = Some(q.clone());
    }
    if let Some(question) = spec.questions.get_mut(q) {
        question.answer = Some(Answer::Decision(d.clone()));
    }
    Ok(())
}

/// Remove a decision's answer to a question from both sides; whether either side held it.
fn unanswer(spec: &mut Spec, d: &DecisionId, q: &QuestionId) -> bool {
    let mut held = false;
    if let Some(dec) = spec.decisions.get_mut(d)
        && dec.answers.as_ref() == Some(q)
    {
        dec.answers = None;
        held = true;
    }
    if let Some(question) = spec.questions.get_mut(q)
        && matches!(&question.answer, Some(Answer::Decision(h)) if h == d)
    {
        question.answer = None;
        held = true;
    }
    held
}

fn link(spec: &mut Spec, a: &LinkArgs, grade: Option<Grade>) -> Result<Done, ChangeError> {
    let (from, to) = (&current(spec, &a.from)?, &current(spec, &a.to)?);
    if from == to {
        return Err(ChangeError::refused(LinkRefusal::Itself(from.clone())));
    }
    let p = pin(spec, to)?;
    let missing = || ChangeError::NoSuchItem(from.clone());
    if spec
        .item(from)
        .is_some_and(|i| i.core().status.is_retired())
    {
        return Err(ChangeError::refused(LinkRefusal::Retired(from.clone())));
    }
    if a.reason.is_some() && !matches!(from, ItemId::Requirement(_)) {
        return Err(ChangeError::refused(LinkRefusal::ReasonNotRequirement));
    }
    if a.grade.is_some() && !matches!((from, to), (ItemId::Need(_), ItemId::Group(_))) {
        return Err(ChangeError::refused(LinkRefusal::GradeNotNeed));
    }
    // An answer is held on both sides, so the target is written too.
    let mut both = false;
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
                    .and_then(|r| NonEmptyText::new(r).ok())
                    .ok_or_else(|| {
                        ChangeError::refused(LinkRefusal::LaterNoReason(to.clone(), from.clone()))
                    })?;
                req.parents.later.push(LaterParent {
                    parent,
                    pin: p,
                    reason,
                });
            } else {
                if a.reason.is_some() {
                    return Err(ChangeError::refused(LinkRefusal::ReasonForCitation));
                }
                match cite(&mut req.cites, to, p) {
                    Some(true) => {}
                    Some(false) => return Err(already(from, to)),
                    None => return Err(cannot(from, to)),
                }
            }
        }
        ItemId::Decision(d) => {
            if let ItemId::Question(q) = to {
                answer(spec, d, q)?;
                both = true;
            } else {
                let dec = spec.decisions.get_mut(d).ok_or_else(missing)?;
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
            let grade = grade.ok_or_else(|| ChangeError::refused(LinkRefusal::NoGrade))?;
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
                return Err(ChangeError::refused(LinkRefusal::HasReport(from.clone())));
            }
            spike.report = Some(r.clone());
        }
        ItemId::Question(q) => {
            let ItemId::Decision(d) = to else {
                return Err(cannot(from, to));
            };
            answer(spec, d, q)?;
            both = true;
        }
        _ => return Err(cannot(from, to)),
    }
    let mut touched = vec![Touch::Item(from.clone(), WriteAct::Linked)];
    if both {
        touched.push(Touch::Item(to.clone(), WriteAct::Linked));
    }
    Ok(Done {
        touched,
        said: format!("linked {from} to {to}"),
    })
}

fn unlink(spec: &mut Spec, from: &ItemId, to: &ItemId) -> Result<Done, ChangeError> {
    let missing = || ChangeError::NoSuchItem(from.clone());
    let absent = || ChangeError::refused(LinkRefusal::Absent(from.clone(), to.clone()));
    // An answer is held on both sides, so the target is written too.
    let mut both = false;
    match from {
        ItemId::Requirement(r) => {
            let req = spec.requirements.get_mut(r).ok_or_else(missing)?;
            if let Some(parent) = as_parent(to) {
                let parents = &mut req.parents;
                if parents.first.parent == parent {
                    // The next parent becomes the first, which needs no reason.
                    let mut later = std::mem::take(&mut parents.later).into_iter();
                    let Some(next) = later.next() else {
                        return Err(ChangeError::refused(LinkRefusal::OnlyParent(
                            to.clone(),
                            from.clone(),
                        )));
                    };
                    parents.later = later.collect();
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
            if !spec.decisions.contains_key(d) {
                return Err(missing());
            }
            match to {
                ItemId::Question(q) if unanswer(spec, d, q) => both = true,
                _ if spec
                    .decisions
                    .get_mut(d)
                    .is_some_and(|dec| uncite(&mut dec.grounds, to)) => {}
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
            if !spec.questions.contains_key(q) {
                return Err(missing());
            }
            match to {
                ItemId::Decision(d) if unanswer(spec, d, q) => both = true,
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
    let mut touched = vec![Touch::Item(from.clone(), WriteAct::Unlinked)];
    if both {
        touched.push(Touch::Item(to.clone(), WriteAct::Unlinked));
    }
    Ok(Done {
        touched,
        said: format!("unlinked {from} from {to}"),
    })
}

/// Why a link or an unlink is refused.
#[derive(Debug, thiserror::Error)]
pub(crate) enum LinkRefusal {
    /// A link to a retired item.
    #[error("{0} is retired; link to what replaced it")]
    RetiredTarget(ItemId),
    /// A link between kinds that do not link.
    #[error(
        "a {from_kind} does not link to a {to_kind} ({0} to {1}); a requirement links to parents (needs, non-goals, requirements) and cites decisions, assumptions and reports; a decision cites those and answers a question; a need serves groups; a spike links its report; a question links the decision that answers it",
        from_kind = .0.kind(),
        to_kind = .1.kind()
    )]
    Cannot(ItemId, ItemId),
    /// A link held already.
    #[error("{0} already links to {1}; to take its new revision, review the link")]
    Already(ItemId, ItemId),
    /// A decision that answers another question.
    #[error("{0} already answers {1}; unlink it first")]
    AnswersOther(DecisionId, QuestionId),
    /// A question answered by another decision.
    #[error("{0} is answered already; unlink the answer first")]
    Answered(QuestionId),
    /// A link of an item to itself.
    #[error("{0} cannot link to itself")]
    Itself(ItemId),
    /// A link from a retired item.
    #[error("{0} is retired; a retired item gains no link")]
    Retired(ItemId),
    /// `--reason` from an item not a requirement.
    #[error("--reason is for a requirement's later parent")]
    ReasonNotRequirement,
    /// `--grade` on a link not from a need to a group.
    #[error("--grade is for a need's link to a group")]
    GradeNotNeed,
    /// A later parent with no reason.
    #[error("{0} would be a later parent of {1}: say why with --reason TEXT")]
    LaterNoReason(ItemId, ItemId),
    /// `--reason` on a citation.
    #[error("--reason is for a parent, not a citation")]
    ReasonForCitation,
    /// A need's link to a group with no grade.
    #[error("a need's link to a group holds a grade: add --grade CONFIDENCE[/LIKELIHOOD][@POINT]")]
    NoGrade,
    /// A spike that links a report already.
    #[error("{0} already links a report; unlink it first")]
    HasReport(ItemId),
    /// An unlink of a link not held.
    #[error("{0} does not link to {1}")]
    Absent(ItemId, ItemId),
    /// An unlink of a requirement's only parent.
    #[error("{0} is the only parent of {1}; a requirement needs one, so link another first")]
    OnlyParent(ItemId, ItemId),
}
