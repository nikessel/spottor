//! `amend item <ID>`: reword an item or add to it, keeping its id; `amend area` and `amend spec`
//! change the settings of an area or of the spec (see [`super::amend_setup`]).

use super::super::{CliError, Env};
use super::apply::{Done, current, refuse, transact, transact_why};
use crate::model::Spec;
use crate::model::history::WriteAct;
use crate::model::id::ItemId;
use crate::model::kinds::{Enforcer, EnforcerClass, LockIn, Risk};
use crate::model::lock::Lock;
use crate::model::revision::Revision;
use crate::model::setup::Reason;
use crate::model::text::NonEmptyText;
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
    /// A new lock-in rating for a decision or a requirement: the kind of release that can undo
    /// it. The rating does not change with time; set it anew only to correct it.
    #[arg(long, group = "change", value_enum, value_name = "RATING")]
    pub lock_in: Option<LockIn>,
    /// Lock a decision or a requirement, for this reason: users rely on it as it is, so a change
    /// to it needs a release of the kind its lock-in names. A write of its own.
    #[arg(
        long,
        group = "change",
        value_name = "WHY",
        conflicts_with_all = LOCK_CONFLICTS,
        conflicts_with = "unlocked"
    )]
    pub locked: Option<NonEmptyText>,
    /// Take the lock off a decision or a requirement, for this reason. This loosens a limit on
    /// the agent. A write of its own.
    #[arg(long, group = "change", value_name = "WHY", conflicts_with_all = LOCK_CONFLICTS)]
    pub unlocked: Option<NonEmptyText>,
}

/// The flags a lock or an unlock is written without: it is a write of its own.
const LOCK_CONFLICTS: [&str; 7] = [
    "title",
    "text",
    "guard",
    "why",
    "wording_only",
    "risk",
    "lock_in",
];

/// Run `amend`.
///
/// # Errors
///
/// Fails as `apply::transact_why` does, with `ChangeError::NoSuchItem` when the item does not
/// exist, and with `ChangeError::Refused` when the amendment does not fit the item: it is retired,
/// its kind holds no such field, it is locked already or not locked, or an enforcer reason is
/// malformed. `amend area` and `amend spec` fail as `run_area` and `run_spec` do.
pub fn run(env: &Env, cmd: AmendCommand) -> Result<u8, CliError> {
    match cmd {
        AmendCommand::Item(a) => match (&a.locked, &a.unlocked) {
            (Some(why), _) => {
                transact_why(env, Some(why.clone()), |spec| lock(spec, &a.id, Some(why)))
            }
            (None, Some(why)) => {
                transact_why(env, Some(why.clone()), |spec| lock(spec, &a.id, None))
            }
            (None, None) => transact(env, |spec| amend(spec, &a)),
        },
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
        ng.guards
            .extend(a.guard.iter().cloned().map(crate::model::kinds::Guard::new));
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
    if let Some(rating) = a.lock_in {
        let at = match id {
            ItemId::Decision(d) => spec.decisions.get_mut(d).map(|d| &mut d.lock_in),
            ItemId::Requirement(r) => spec.requirements.get_mut(r).map(|r| &mut r.lock_in),
            _ => {
                return Err(refuse(format!(
                    "{id} is a {}; only a decision or a requirement has a lock-in",
                    id.kind()
                )));
            }
        };
        *at.ok_or_else(|| ChangeError::NoSuchItem(id.clone()))? = rating;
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

/// Lock a decision or a requirement at its revision now, for the reason `lock` gives, or with
/// `None` take its lock off. The transaction records the reason on the write.
fn lock(spec: &mut Spec, id: &ItemId, lock: Option<&NonEmptyText>) -> Result<Done, ChangeError> {
    let id = &current(spec, id)?;
    let item = spec
        .item(id)
        .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
    if item.core().status.is_retired() {
        return Err(refuse(format!(
            "{id} is retired; a retired item is not locked or unlocked"
        )));
    }
    let revision = item.revision();
    let slot = crate::model::lock::slot(spec, id).ok_or_else(|| {
        refuse(format!(
            "{id} is a {}; only a decision or a requirement is locked",
            id.kind()
        ))
    })?;
    let act = match (lock, slot.as_ref()) {
        (Some(_), Some(held)) => {
            return Err(refuse(format!(
                "{id} is {} already; to lock it anew, take that lock off first with --unlocked",
                held.by
            )));
        }
        (None, None) => return Err(refuse(format!("{id} is not locked"))),
        (Some(why), None) => {
            *slot = Some(Lock::by_hand(revision, why.clone()));
            WriteAct::Locked
        }
        (None, Some(_)) => {
            *slot = None;
            WriteAct::Unlocked
        }
    };
    Ok(Done {
        touched: vec![Touch::Item(id.clone(), act)],
        said: format!("{} {id}", crate::view::text::write_act(act)),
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
    let reason = NonEmptyText::new(reason.trim())
        .map_err(|_| refuse(format!("give the reason after `{class}:`")))?;
    let mut setup = false;
    match (
        Reason::read(&reason).map_err(|e| refuse(e.to_string()))?,
        shared,
    ) {
        (Reason::Shared(key), Some(text)) => {
            let text = NonEmptyText::new(text).map_err(|_| {
                refuse(format!(
                    "give the text of `@{}` with --shared",
                    key.as_str()
                ))
            })?;
            match spec.file.reasons.get(&key) {
                Some(held) if held == text.as_str() => {}
                Some(_) => {
                    return Err(refuse(format!(
                        "the spec holds another text for `@{}`; leave out --shared to use it",
                        key.as_str()
                    )));
                }
                None => {
                    spec.file.reasons.insert(key, text.into());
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
        *e = Enforcer::of(class, reason.to_string());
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
