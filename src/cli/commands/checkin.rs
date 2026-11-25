//! `checkin`: record a check-in in the activity log.

use jiff::Timestamp;

use super::super::env::Run;
use super::super::{CliError, Env};
use super::active::save;
use crate::auto::activity;
use crate::store::LockGuard;
use crate::store::load::{Outcome, load};

/// Arguments of `checkin`.
#[derive(Debug, clap::Args)]
pub struct CheckinArgs {
    /// The time of the check-in (RFC 3339); defaults to now.
    #[arg(long, value_name = "TIME")]
    pub at: Option<Timestamp>,
}

/// Run `checkin`.
pub fn run(env: &Env, args: CheckinArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let author = env.writer(&repo)?.author;
    let now = match args.at {
        Some(t) => t,
        None => activity::now()?,
    };
    let _lock = match env.run {
        Run::Write => Some(LockGuard::acquire(&repo.lock_path())?),
        Run::DryRun => None,
    };
    let shown = repo.relative(&dir).to_owned();
    let spec = match load(&dir, &shown)? {
        Outcome::Loaded(l) => l.spec,
        Outcome::Unreadable(_) => {
            return Err(CliError::Usage(
                "the spec cannot be read; run `spottor check` for the reasons".into(),
            ));
        }
    };
    let before = activity::readable(&spec.activity)?.clone();
    let mut log = before.clone();
    let since = activity::since_checkin(&spec, &before);
    activity::checkin(&spec, &mut log, author, now);
    save(env, &repo, &dir, &before, &log)?;
    if env.run == Run::Write {
        println!(
            "checked in at {now}; {since} write(s) above recommend since the last check-in before it"
        );
    }
    Ok(0)
}
