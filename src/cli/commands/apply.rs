//! The shape every writing command shares: open the transaction on the one spec, apply a change,
//! check it, write it (or show its diff), and say what was done.

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::cli::output::{stdout, stdoutln};
use crate::diag::Registry;
use crate::model::Spec;
use crate::model::id::ItemId;
use crate::model::point::DeferTarget;
use crate::model::spec::Resolution;
use crate::model::text::NonEmptyText;
use crate::write::{ChangeError, Touch, Transaction};

/// What a change did, in words, with what it touched.
#[derive(Debug)]
pub struct Done {
    /// Every item, area or setup written, with its act.
    pub touched: Vec<Touch>,
    /// One line for the author: `amended CORE-R001`.
    pub said: String,
}

/// Run one change on the spec through the transaction; exit code 0 when written.
///
/// # Errors
///
/// Fails as `transact_why` does.
pub fn transact(
    env: &Env,
    change: impl FnOnce(&mut Spec) -> Result<Done, ChangeError>,
) -> Result<u8, CliError> {
    transact_why(env, None, change)
}

/// [`transact`], recording `why` on each write whose act names its reason (a lock, an unlock).
///
/// # Errors
///
/// Fails outside a repository, without one spec to write to, when the configuration does not read,
/// or when the author cannot be named. Fails with `CliError::Tx` when the spec does not load or
/// its lock is held, when the change refuses, when the changed spec adds errors or breaks a limit
/// on automation, or when the write does not go through.
pub fn transact_why(
    env: &Env,
    why: Option<NonEmptyText>,
    change: impl FnOnce(&mut Spec) -> Result<Done, ChangeError>,
) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let registry = Registry::standard();
    let writer = crate::write::Writer {
        why,
        ..env.writer(&repo)?
    };
    let tx = Transaction::open(
        &repo,
        &dir,
        &config,
        &registry,
        env.run == Run::DryRun,
        env.now,
    )?;
    let mut said = String::new();
    let changed = tx.apply(&writer, |spec| {
        let done = change(spec)?;
        said = done.said;
        Ok(done.touched)
    })?;
    let written = changed.check(env.today)?.commit()?;
    super::super::output::print_notes(&written.notes)?;
    match env.run {
        Run::DryRun => stdout!("{}", written.diff)?,
        Run::Write => {
            stdoutln!("{said}")?;
            for f in written.files {
                let verb = if repo.root.join(&f).exists() {
                    "wrote"
                } else {
                    "removed"
                };
                stdoutln!("  {verb} {}", f.display())?;
            }
        }
    }
    Ok(0)
}

/// A refusal in words.
pub fn refuse(msg: impl Into<String>) -> ChangeError {
    ChangeError::Refused(msg.into())
}

/// The id an item holds now: an old id leads, through the moves recorded, to its item.
///
/// # Errors
///
/// Fails with `ChangeError::Refused` when the item the id led to was erased, and with
/// `ChangeError::NoSuchItem` when the id never named an item.
pub fn current(spec: &Spec, id: &ItemId) -> Result<ItemId, ChangeError> {
    match spec.resolve(id) {
        Resolution::Held(now) | Resolution::Moved(now) => Ok(now),
        Resolution::Erased(at) => Err(refuse(format!(
            "{id} no longer names an item: {at} was erased"
        ))),
        Resolution::Nowhere => Err(ChangeError::NoSuchItem(id.clone())),
    }
}

/// The id an item of one kind holds now; a move keeps the kind, so another kind is a refusal.
///
/// # Errors
///
/// Fails as `current` does, and with `ChangeError::Refused` when the id leads to an item of
/// another kind.
pub fn current_of<T>(spec: &Spec, id: &T) -> Result<T, ChangeError>
where
    T: Clone + std::fmt::Display + Into<ItemId> + TryFrom<ItemId, Error = ItemId>,
{
    T::try_from(current(spec, &id.clone().into())?)
        .map_err(|now| refuse(format!("{id} leads to {now}, an item of another kind")))
}

/// What a review or a deferral targets, an old item id followed to the id it holds now.
///
/// # Errors
///
/// Fails as `current` does for an item; an area never fails.
pub fn current_target(spec: &Spec, target: &DeferTarget) -> Result<DeferTarget, ChangeError> {
    Ok(match target {
        DeferTarget::Item(id) => DeferTarget::Item(current(spec, id)?),
        DeferTarget::Area(a) => DeferTarget::Area(a.clone()),
    })
}
