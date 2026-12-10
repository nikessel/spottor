//! `render`: write the markdown views of the specs a run covers, where git ignores them.

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::cli::output::{stderrln, stdout, stdoutln};
use crate::diag::EXIT_DENIED;
use crate::store::LockGuard;
use crate::store::atomic::{remove, write_atomic};
use crate::store::load::{Outcome, load};
use crate::view::{self, IGNORE_FILE, IGNORE_TEXT, ViewChange, Views};
use crate::write::diff::unified;

/// Arguments of `render`.
#[derive(Debug, clap::Args)]
pub struct RenderArgs {}

/// Run `render`.
///
/// # Errors
///
/// Fails outside a repository, without a spec, when the lock is held, when a spec's files or its
/// views on disk cannot be read, or when a view cannot be written or removed. A spec that does not
/// read gives an exit code instead.
pub fn run(env: &Env, _args: RenderArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let _lock = if env.run == Run::Write {
        Some(LockGuard::acquire(&repo.lock_path())?)
    } else {
        None
    };
    let specs = env.some_specs(&repo)?;
    let mut unreadable = false;
    for dir in specs {
        let shown = repo.relative(&dir).to_owned();
        let loaded = match load(&dir, &shown)? {
            Outcome::Loaded(l) => l,
            Outcome::Unreadable(_) => {
                stderrln!(
                    "error: {} cannot be read; run `spottor check` for the reasons",
                    shown.display()
                )?;
                unreadable = true;
                continue;
            }
        };
        if !loaded.unloaded.is_empty() {
            stderrln!(
                "warning: {} has files that do not load; the views leave them out (run `spottor check`)",
                shown.display()
            )?;
        }
        let mut changes = view::changes(&Views::of(&loaded.spec), &view::written(&dir)?);
        let ignore = dir.join(IGNORE_FILE);
        let old = std::fs::read(&ignore).ok();
        if old.as_deref() != Some(IGNORE_TEXT.as_bytes()) {
            changes.push(ViewChange {
                path: IGNORE_FILE.into(),
                old,
                new: Some(IGNORE_TEXT.as_bytes().to_vec()),
            });
        }
        for change in changes {
            let path = shown.join(&change.path);
            if env.run == Run::DryRun {
                let text = |b: &Option<Vec<u8>>| {
                    b.as_ref().map(|b| String::from_utf8_lossy(b).into_owned())
                };
                stdout!(
                    "{}",
                    unified(
                        &path.display().to_string(),
                        text(&change.old).as_deref(),
                        text(&change.new).as_deref()
                    )
                )?;
                continue;
            }
            match &change.new {
                Some(bytes) => {
                    write_atomic(&dir.join(&change.path), bytes)?;
                    stdoutln!("rendered {}", path.display())?;
                }
                None => {
                    remove(&dir.join(&change.path))?;
                    stdoutln!("removed {}", path.display())?;
                }
            }
        }
    }
    Ok(if unreadable { EXIT_DENIED } else { 0 })
}
