//! `amend item <ID>`: reword an item or add to it, keeping its id; `amend area` and `amend spec`
//! change the settings of an area or of the spec (see [`super::amend_setup`]).

use super::super::{CliError, Env};
use super::apply::{Done, current, refuse, transact};
use crate::model::Spec;
use crate::model::history::WriteAct;
use crate::model::id::ItemId;
use crate::model::kinds::{Enforcer, EnforcerClass, Risk};
use crate::model::revision::Revision;
use crate::model::setup::Reason;
use crate::write::{ChangeError, Touch};

/// What `amend` changes.
#[derive(Debug, clap::Subcommand)]
pub enum AmendCommand {
    /// Reword an item or add to it, keeping its id.
    Item(AmendItemArgs),
    /// Change an area: its name, purpose, risk and dependencies, and its ceilings and working
    /// modes.
    Area(super::amend_setup::AmendAreaArgs),
    /// Change the spec's own settings: its title, product, criticality, and its ceilings and
    /// working modes.
    Spec(super::amend_setup::AmendSpecArgs),
}

/// Arguments of `amend item`.
#[derive(Debug, clap::Args)]
#[command(group(clap::ArgGroup::new("change").multiple(true).required(true)))]
pub struct AmendItemArgs {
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
    /// A guard to add to a non-goal.
    #[arg(long, group = "change")]
    pub guard: Vec<crate::model::text::NonEmptyText>,
    /// A new reason why no stronger class can enforce a requirement, for a class it lists:
    /// `CLASS:REASON`, the reason a sentence or `@key`, naming a shared reason of the spec.
    #[arg(long, group = "change", value_name = "CLASS:REASON")]
    pub why: Option<String>,
    /// With `--why CLASS:@key`: the text of the shared reason `key`, added to the spec when it
    /// holds none of that key.
    #[arg(long, requires = "why", value_name = "TEXT")]
    pub shared: Option<String>,
    /// Mark the new wording as a change of wording only: items citing this one come back for
    /// review marked as rephrased.
    #[arg(long)]
    pub wording_only: bool,
    /// A new risk for a requirement, relative to its area. Lowering it loosens a limit on the
    /// agent.
    #[arg(long, group = "change", value_enum)]
    pub risk: Option<Risk>,
}

/// Run `amend`.
pub fn run(env: &Env, cmd: AmendCommand) -> Result<u8, CliError> {
    match cmd {
        AmendCommand::Item(a) => transact(env, |spec| amend(spec, &a)),
        AmendCommand::Area(a) => super::amend_setup::run_area(env, &a),
        AmendCommand::Spec(a) => super::amend_setup::run_spec(env, &a),
    }
}

fn amend(spec: &mut Spec, a: &AmendItemArgs) -> Result<Done, ChangeError> {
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
    if let Some(risk) = a.risk {
        let ItemId::Requirement(r) = id else {
            return Err(refuse(format!(
                "{id} is a {}; only a requirement has a risk of its own (an area's: `spottor amend area`)",
                id.kind()
            )));
        };
        spec.requirements
            .get_mut(r)
            .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?
            .risk = risk;
    }
    let mut touched = vec![Touch::Item(id.clone(), WriteAct::Amended)];
    if let Some(why) = &a.why
        && reword_reason(spec, id, why, a.shared.as_deref())?
    {
        touched.push(Touch::Setup(WriteAct::Setup));
    }
    if a.wording_only {
        if a.text.is_none() && a.why.is_none() {
            return Err(refuse(
                "--wording-only marks a new wording: give it with --text or --why".to_owned(),
            ));
        }
        mark_rephrase(spec, id, before)?;
    }
    Ok(Done {
        touched,
        said: format!("amended {id}"),
    })
}

/// Reword the reason of each enforcer of class `CLASS` that requirement `id` lists, from `why`
/// (`CLASS:REASON`); with `shared`, add the shared reason the new reason names. Whether the spec's
/// setup changed.
fn reword_reason(
    spec: &mut Spec,
    id: &ItemId,
    why: &str,
    shared: Option<&str>,
) -> Result<bool, ChangeError> {
    let ItemId::Requirement(r) = id else {
        return Err(refuse(format!(
            "{id} is a {}; only a requirement has enforcers",
            id.kind()
        )));
    };
    let (class, reason) = why.split_once(':').ok_or_else(|| {
        refuse(format!(
            "`{why}` is not CLASS:REASON, as `test:@runtime-files` or `test:A sentence.`"
        ))
    })?;
    let class = EnforcerClass::parse(class.trim()).ok_or_else(|| {
        refuse(format!(
            "`{class}` is no enforcer class; give analysis, test or inspection"
        ))
    })?;
    if class == EnforcerClass::Construction {
        return Err(refuse(
            "construction is the strongest class, so it gives no reason".to_owned(),
        ));
    }
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(refuse(format!("give the reason after `{class}:`")));
    }
    let mut setup = false;
    match (Reason::read(reason), shared) {
        (Reason::Shared(key), Some(text)) => {
            if text.trim().is_empty() {
                return Err(refuse(format!(
                    "give the text of `@{}` with --shared",
                    key.0
                )));
            }
            match spec.file.reasons.get(&key) {
                Some(held) if held == text => {}
                Some(_) => {
                    return Err(refuse(format!(
                        "the spec holds another text for `@{}`; leave out --shared to use it",
                        key.0
                    )));
                }
                None => {
                    spec.file.reasons.insert(key, text.to_owned());
                    setup = true;
                }
            }
        }
        (Reason::Text(_), Some(_)) => {
            return Err(refuse(
                "--shared gives the text of a shared reason; name it as `CLASS:@key`".to_owned(),
            ));
        }
        (_, None) => {}
    }
    let req = spec
        .requirements
        .get_mut(r)
        .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
    let mut found = false;
    for e in req.enforcers.iter_mut().filter(|e| e.class() == class) {
        *e = Enforcer::of(class, reason.to_owned());
        found = true;
    }
    if !found {
        return Err(refuse(format!(
            "{id} lists no {class} enforcer; add one with `spottor anchor {id} --enforcer {class}:SELECTOR --why REASON`"
        )));
    }
    Ok(setup)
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
        ItemId::CheckIn(_) => {
            return Err(refuse(format!(
                "{id} is a check-in: it records what was said at the time; record a new check-in instead"
            )));
        }
    })
}
