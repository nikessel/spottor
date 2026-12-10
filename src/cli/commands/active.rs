//! `active on|off|status`: the owner toggles whether they are active; each period is logged.

use std::path::Path;

use jiff::Timestamp;

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::auto::activity::{self, On};
use crate::auto::config::ActivitySection;
use crate::auto::{AutoError, activity::owner_of};
use crate::cli::output::{stdout, stdoutln};
use crate::model::activity::{ACTIVITY_LOG, ActivityLog, PeriodState};
use crate::model::history::Author;
use crate::store::{LockGuard, Repo};
use crate::write::diff::unified;

/// The toggle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Toggle {
    /// Start a period (or, while active, reset its timeout).
    On,
    /// End the open period.
    Off,
    /// Show who is active and the current spec.
    Status,
}

/// Arguments of `active`.
#[derive(Debug, clap::Args)]
pub struct ActiveArgs {
    /// on, off or status.
    #[arg(value_enum)]
    pub toggle: Toggle,
    /// The time of the toggle (RFC 3339, as `2026-11-25T19:30:00Z`); defaults to now.
    #[arg(long, value_name = "TIME")]
    pub at: Option<Timestamp>,
}

/// Write the log of `dir` (or, on a dry run, print its diff).
pub(super) fn save(
    env: &Env,
    repo: &Repo,
    dir: &Path,
    before: &ActivityLog,
    after: &ActivityLog,
) -> Result<(), CliError> {
    match env.run {
        Run::DryRun => {
            let old = before.render().map_err(AutoError::from)?;
            let new = after.render().map_err(AutoError::from)?;
            let name = repo.relative(dir).join(ACTIVITY_LOG);
            let had = dir.join(ACTIVITY_LOG).is_file();
            stdout!(
                "{}",
                unified(
                    &name.display().to_string(),
                    had.then_some(old.as_str()),
                    Some(&new)
                )
            )?;
        }
        Run::Write => activity::write_log(dir, after)?,
    }
    Ok(())
}

/// Run `active`.
///
/// # Errors
///
/// Fails outside a repository, without one spec, or when `[activity]` does not read; with
/// `AutoError::AgentToggle` when an agent toggles, and with `AutoError::NotActive` when `off`
/// finds no open period. Fails too when the lock is held, or when the activity log or the
/// current-spec file cannot be read or written.
pub fn run(env: &Env, args: ActiveArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let settings = ActivitySection::of(&config)?;
    let now = match args.at {
        Some(t) => t,
        None => activity::to_the_second(env.now)?,
    };
    if args.toggle == Toggle::Status {
        return status(&repo, &dir, &settings, now);
    }
    let author = env.writer(&repo)?.author;
    let owner = match &author {
        Author::Person { .. } => owner_of(&author).to_owned(),
        Author::Agent { .. } => return Err(AutoError::AgentToggle.into()),
    };
    let _lock = match env.run {
        Run::Write => Some(LockGuard::acquire(&repo.lock_path())?),
        Run::DryRun => None,
    };
    if args.toggle == Toggle::On
        && env.run == Run::Write
        && let Some(old) = activity::other_than_current(&repo, &dir)?
    {
        activity::switch_to(&repo, &dir, &owner, settings.timeout, now)?;
        stdoutln!(
            "the current spec is now {} (it was {})",
            repo.relative(&dir).display(),
            old.display()
        )?;
    }
    let before = activity::read_log(&dir)?;
    let mut log = before.clone();
    match args.toggle {
        Toggle::On => {
            let what = activity::toggle_on(&mut log, &owner, settings.timeout, now);
            save(env, &repo, &dir, &before, &log)?;
            if env.run == Run::Write {
                activity::set_current_spec(&repo, &dir)?;
                match what {
                    On::Started => stdoutln!("{owner} is active from {now}")?,
                    On::Renewed => {
                        stdoutln!("{owner} is still active; the timeout runs from {now}")?
                    }
                }
            }
        }
        Toggle::Off => {
            let ended = activity::toggle_off(&mut log, &owner, settings.timeout, now)?;
            save(env, &repo, &dir, &before, &log)?;
            if env.run == Run::Write {
                stdoutln!("{owner} was active from {} to {now}", ended.start)?;
            }
        }
        Toggle::Status => {}
    }
    Ok(0)
}

fn status(
    repo: &Repo,
    dir: &Path,
    settings: &ActivitySection,
    now: Timestamp,
) -> Result<u8, CliError> {
    let log = activity::read_log(dir)?;
    match activity::current_spec(repo)? {
        Some(c) => stdoutln!("current spec: {}", c.display())?,
        None => stdoutln!("current spec: none yet")?,
    }
    let mut any = false;
    for p in log.periods.values() {
        if let PeriodState::Open { renewed } = activity::as_of(p, settings.timeout, now) {
            any = true;
            stdoutln!(
                "{} is active since {} (last toggled on {renewed}; timeout {})",
                p.owner,
                p.start,
                settings.timeout
            )?;
        }
    }
    if !any {
        stdoutln!("no owner is active")?;
    }
    Ok(0)
}
