//! The shape every writing command shares: open the transaction on the one spec, apply a change,
//! check it, write it (or show its diff), and say what was done.

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::diag::Registry;
use crate::model::Spec;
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
pub fn transact(
    env: &Env,
    change: impl FnOnce(&mut Spec) -> Result<Done, ChangeError>,
) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let registry = Registry::standard();
    let writer = env.writer(&repo)?;
    let tx = Transaction::open(&repo, &dir, &config, &registry, env.run == Run::DryRun)?;
    let mut said = String::new();
    let changed = tx.apply(&writer, |spec| {
        let done = change(spec)?;
        said = done.said;
        Ok(done.touched)
    })?;
    let written = changed.check(env.today)?.commit()?;
    match env.run {
        Run::DryRun => print!("{}", written.diff),
        Run::Write => {
            println!("{said}");
            for f in written.files {
                println!("  wrote {}", f.display());
            }
        }
    }
    Ok(0)
}

/// A refusal in words.
pub fn refuse(msg: impl Into<String>) -> ChangeError {
    ChangeError::Refused(msg.into())
}
