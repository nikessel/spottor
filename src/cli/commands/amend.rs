//! `amend <ID>`: reword an item or add to it, keeping its id.

use super::super::{CliError, Env};
use super::apply::{Done, current, refuse, transact};
use crate::model::Spec;
use crate::model::history::WriteAct;
use crate::model::id::ItemId;
use crate::model::revision::Revision;
use crate::write::{ChangeError, Touch};

/// Arguments of `amend`.
#[derive(Debug, clap::Args)]
#[command(group(clap::ArgGroup::new("change").multiple(true).required(true)))]
pub struct AmendArgs {
    /// The item; it keeps this id.
    pub id: ItemId,
    /// A new title.
    #[arg(long, group = "change")]
    pub title: Option<String>,
    /// The new wording of the item's main sentence: the statement of a need, non-goal,
    /// requirement or assumption, a group's description, a dimension's meaning, a decision's
    /// ruling, a question, or a spike's aim.
    #[arg(long, group = "change")]
    pub text: Option<String>,
    /// A paragraph of rationale to add.
    #[arg(long, group = "change")]
    pub rationale: Vec<String>,
    /// A guard to add to a non-goal.
    #[arg(long, group = "change")]
    pub guard: Vec<crate::model::text::NonEmptyText>,
    /// Mark the new wording as a change of wording only: items citing this one come back for
    /// review marked as rephrased.
    #[arg(long, requires = "text")]
    pub wording_only: bool,
}

/// Run `amend`.
pub fn run(env: &Env, a: AmendArgs) -> Result<u8, CliError> {
    transact(env, |spec| amend(spec, &a))
}

fn amend(spec: &mut Spec, a: &AmendArgs) -> Result<Done, ChangeError> {
    let id = &current(spec, &a.id)?;
    let before = spec.item(id).map(|i| i.revision());
    let core = spec
        .core_mut(id)
        .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
    if core.status.is_retired() {
        return Err(refuse(format!(
            "{id} is retired; a retired item is not amended"
        )));
    }
    if let Some(t) = &a.title {
        core.title = t.clone();
    }
    core.rationale.extend(a.rationale.iter().cloned());
    if let Some(text) = &a.text {
        *main_text(spec, id)? = text.clone();
    }
    if !a.guard.is_empty() {
        let ItemId::NonGoal(n) = id else {
            return Err(refuse(format!(
                "{id} is a {}; only a non-goal holds guards",
                id.kind()
            )));
        };
        let ng = spec
            .non_goals
            .get_mut(n)
            .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
        ng.guards.extend(a.guard.iter().cloned());
    }
    if a.wording_only {
        mark_rephrase(spec, id, before)?;
    }
    Ok(Done {
        touched: vec![Touch::Item(id.clone(), WriteAct::Amended)],
        said: format!("amended {id}"),
    })
}

/// Record on the item that the change from revision `before` to its revision now was wording only.
fn mark_rephrase(
    spec: &mut Spec,
    id: &ItemId,
    before: Option<Revision>,
) -> Result<(), ChangeError> {
    let missing = || ChangeError::NoSuchItem(id.clone());
    let after = spec.item(id).ok_or_else(missing)?.revision();
    let before = before.ok_or_else(missing)?;
    spec.core_mut(id)
        .ok_or_else(missing)?
        .review
        .mark_rephrase(before, after);
    Ok(())
}

/// The main sentence of an item, to reword.
fn main_text<'a>(spec: &'a mut Spec, id: &ItemId) -> Result<&'a mut String, ChangeError> {
    let missing = || ChangeError::NoSuchItem(id.clone());
    Ok(match id {
        ItemId::Need(i) => &mut spec.needs.get_mut(i).ok_or_else(missing)?.statement,
        ItemId::NonGoal(i) => &mut spec.non_goals.get_mut(i).ok_or_else(missing)?.statement,
        ItemId::Group(i) => &mut spec.groups.get_mut(i).ok_or_else(missing)?.description,
        ItemId::Dimension(i) => &mut spec.dimensions.get_mut(i).ok_or_else(missing)?.meaning,
        ItemId::Requirement(i) => &mut spec.requirements.get_mut(i).ok_or_else(missing)?.statement,
        ItemId::Decision(i) => &mut spec.decisions.get_mut(i).ok_or_else(missing)?.ruling,
        ItemId::Question(i) => &mut spec.questions.get_mut(i).ok_or_else(missing)?.question,
        ItemId::Assumption(i) => &mut spec.assumptions.get_mut(i).ok_or_else(missing)?.statement,
        ItemId::Spike(i) => &mut spec.spikes.get_mut(i).ok_or_else(missing)?.aim,
        ItemId::Report(_) => {
            return Err(refuse(format!(
                "{id} is a report; its text is the markdown file, so edit that and review the report"
            )));
        }
    })
}
