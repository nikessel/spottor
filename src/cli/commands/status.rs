//! `status <ID> <STATE>`: move an item through its lifecycle. A retired item holds its cause and
//! moves to the retired file of its kind; it does not come back.

use std::str::FromStr;

use super::super::{CliError, Env};
use super::apply::{Done, current, transact};
use crate::model::Spec;
use crate::model::history::WriteAct;
use crate::model::id::ItemId;
use crate::model::lifecycle::{Lifecycle, RetireCause};
use crate::write::{ChangeError, Touch};

/// A state to move to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum State {
    /// Put forward, not yet accepted.
    Proposed,
    /// Accepted and in force.
    Active,
    /// Not wanted now.
    Later,
    /// No longer in force; needs --cause.
    Retired,
}

/// A cause as written on the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CauseArg(pub RetireCause);

/// Why a cause does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a cause: superseded-by:ID, deleted, answered, finished, abandoned, refuted or other:TEXT"
)]
pub struct CauseError(String);

impl FromStr for CauseArg {
    type Err = CauseError;
    fn from_str(s: &str) -> Result<Self, CauseError> {
        let bad = || CauseError(s.to_owned());
        Ok(CauseArg(match s.split_once(':') {
            Some(("superseded-by", id)) => {
                RetireCause::SupersededBy(ItemId::parse(id).map_err(|_| bad())?)
            }
            Some(("other", text)) => RetireCause::Other(text.parse().map_err(|_| bad())?),
            Some(_) => return Err(bad()),
            None => match s {
                "deleted" => RetireCause::Deleted,
                "answered" => RetireCause::Answered,
                "finished" => RetireCause::Finished,
                "abandoned" => RetireCause::Abandoned,
                "refuted" => RetireCause::Refuted,
                _ => return Err(bad()),
            },
        }))
    }
}

/// Arguments of `status`.
#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    /// The item.
    pub id: ItemId,
    /// The state to move it to.
    #[arg(value_enum)]
    pub state: State,
    /// Why it retires: superseded-by:ID, deleted, answered (a question), finished or abandoned
    /// (a spike), refuted (an assumption), or other:TEXT.
    #[arg(long, value_name = "CAUSE", required_if_eq("state", "retired"))]
    pub cause: Option<CauseArg>,
}

/// Run `status`.
///
/// # Errors
///
/// Fails as `apply::transact` does, the change refusing when the item does not exist, is retired
/// or is in that state already, or when the cause is missing, given without `retired`, or does not
/// fit the item.
pub fn run(env: &Env, a: StatusArgs) -> Result<u8, CliError> {
    let today = env.today;
    transact(env, |spec| {
        let id = current(spec, &a.id)?;
        let next = match a.state {
            State::Proposed => Lifecycle::Proposed { since: today },
            State::Active => Lifecycle::Active { since: today },
            State::Later => Lifecycle::Later { since: today },
            State::Retired => {
                let cause = a
                    .cause
                    .clone()
                    .ok_or_else(|| ChangeError::refused(StatusRefusal::NoCause))?;
                check_cause(spec, &id, &cause.0)?;
                Lifecycle::Retired {
                    since: today,
                    cause: cause.0,
                }
            }
        };
        if a.cause.is_some() && a.state != State::Retired {
            return Err(ChangeError::refused(StatusRefusal::CauseNotRetired));
        }
        set(spec, &id, next)
    })
}

fn same_state(a: &Lifecycle, b: &Lifecycle) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

fn set(spec: &mut Spec, id: &ItemId, next: Lifecycle) -> Result<Done, ChangeError> {
    let core = spec
        .core_mut(id)
        .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
    if core.status.is_retired() {
        return Err(ChangeError::refused(StatusRefusal::Retired(id.clone())));
    }
    if same_state(&core.status, &next) {
        return Err(ChangeError::refused(StatusRefusal::Already(
            id.clone(),
            name(&next),
        )));
    }
    let said = format!("{id} is {} now", name(&next));
    core.status = next;
    Ok(Done {
        touched: vec![Touch::Item(id.clone(), WriteAct::Status)],
        said,
    })
}

fn name(l: &Lifecycle) -> &'static str {
    match l {
        Lifecycle::Proposed { .. } => "proposed",
        Lifecycle::Active { .. } => "active",
        Lifecycle::Later { .. } => "later",
        Lifecycle::Retired { .. } => "retired",
    }
}

/// A cause fits the kind it retires: answered a question, finished a spike, refuted an
/// assumption; a superseding item exists and is in force.
fn check_cause(spec: &Spec, id: &ItemId, cause: &RetireCause) -> Result<(), ChangeError> {
    let fits = |ok: bool, what: &'static str| {
        if ok {
            Ok(())
        } else {
            Err(ChangeError::refused(StatusRefusal::CauseUnfit(
                id.clone(),
                what,
            )))
        }
    };
    match cause {
        RetireCause::Answered => {
            fits(matches!(id, ItemId::Question(_)), "answered")?;
            if let ItemId::Question(q) = id
                && spec.questions.get(q).is_some_and(|q| q.answer.is_none())
            {
                return Err(ChangeError::refused(StatusRefusal::Unanswered(id.clone())));
            }
            Ok(())
        }
        RetireCause::Finished => fits(matches!(id, ItemId::Spike(_)), "finished"),
        RetireCause::Refuted => fits(matches!(id, ItemId::Assumption(_)), "refuted"),
        RetireCause::SupersededBy(by) => {
            if by == id {
                return Err(ChangeError::refused(StatusRefusal::SupersedesItself(
                    id.clone(),
                )));
            }
            match spec.item(by) {
                None => Err(ChangeError::NoSuchItem(by.clone())),
                Some(i) if i.core().status.is_retired() => Err(ChangeError::refused(
                    StatusRefusal::RetiredReplacement(by.clone(), id.clone()),
                )),
                Some(_) => Ok(()),
            }
        }
        RetireCause::Deleted | RetireCause::Abandoned | RetireCause::Other(_) => Ok(()),
    }
}

/// The kind a retire cause is for, in words.
fn cause_is_for(what: &str) -> &'static str {
    match what {
        "answered" => "a question",
        "finished" => "a spike",
        _ => "an assumption",
    }
}

/// Why a change of state is refused.
#[derive(Debug, thiserror::Error)]
pub(crate) enum StatusRefusal {
    /// A retire with no cause.
    #[error("a retired item holds its cause: add --cause CAUSE")]
    NoCause,
    /// A cause with a state other than retired.
    #[error("--cause goes with the state `retired`")]
    CauseNotRetired,
    /// A change of state of a retired item.
    #[error("{0} is retired, and a retired item does not come back; create a new item instead")]
    Retired(ItemId),
    /// The state the item is in already.
    #[error("{0} is {1} already")]
    Already(ItemId, &'static str),
    /// A cause for another kind of item.
    #[error(
        "{0} is a {kind}; the cause `{1}` is for {is_for}",
        kind = .0.kind(),
        is_for = cause_is_for(.1)
    )]
    CauseUnfit(ItemId, &'static str),
    /// `answered` for a question with no answer.
    #[error("{0} has no answer yet: link the decision that answers it first")]
    Unanswered(ItemId),
    /// An item superseded by itself.
    #[error("{0} cannot supersede itself")]
    SupersedesItself(ItemId),
    /// A replacement that is retired.
    #[error("{0} is retired; name the item in force that replaces {1}")]
    RetiredReplacement(ItemId, ItemId),
}
