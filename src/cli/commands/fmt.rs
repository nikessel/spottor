//! `fmt`: rewrite every spec file in canonical form; `--check` only lists those that are not.

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::cli::output::{stderrln, stdout, stdoutln};
use crate::diag::{Code, EXIT_DENIED};
use crate::store::atomic::{remove, write_atomic};
use crate::store::load::{Outcome, load};
use crate::store::{LockGuard, render};
use crate::write::diff::unified;

/// Arguments of `fmt`.
#[derive(Debug, clap::Args)]
pub struct FmtArgs {
    /// List the files not in canonical form, and change nothing.
    #[arg(long)]
    pub check: bool,
}

/// Run `fmt`.
///
/// # Errors
///
/// Fails outside a repository, when `--spec` names no directory, when the lock is held, when a
/// spec's files cannot be read or rendered, or when a file cannot be written or removed. A spec
/// that does not read, or one left unformatted under `--check`, gives an exit code instead.
pub fn run(env: &Env, args: FmtArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let writes = !args.check && env.run == Run::Write;
    let _lock = if writes {
        Some(LockGuard::acquire(&repo.lock_path())?)
    } else {
        None
    };
    let mut unformatted = 0usize;
    let mut unreadable = false;
    for dir in env.specs(&repo)? {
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
        if let Some(v) = loaded.newer_in_range {
            stderrln!(
                "error: {} is in format version {v}, newer than this spottor writes; it is left as it is",
                shown.display()
            )?;
            unreadable = true;
            continue;
        }
        if loaded
            .diagnostics
            .iter()
            .any(|d| d.code == Code::MalformedFile)
        {
            stderrln!(
                "warning: malformed files in {} are left as they are; run `spottor check`",
                shown.display()
            )?;
        }
        let rendered = render(&loaded.spec)?;
        let mut changes: Vec<(std::path::PathBuf, Option<&Vec<u8>>)> = rendered
            .iter()
            .filter(|(p, b)| !loaded.unloaded.contains(*p) && loaded.disk.get(*p) != Some(*b))
            .map(|(p, b)| (p.clone(), Some(b)))
            .collect();
        changes.extend(
            loaded
                .disk
                .keys()
                .filter(|p| !rendered.contains_key(*p) && !loaded.unloaded.contains(*p))
                .map(|p| (p.clone(), None)),
        );
        for (rel, bytes) in changes {
            unformatted += 1;
            let path = shown.join(&rel);
            if args.check {
                stdoutln!("{}", path.display())?;
            } else if env.run == Run::DryRun {
                let old = loaded
                    .disk
                    .get(&rel)
                    .map(|b| String::from_utf8_lossy(b).into_owned());
                let new = bytes.map(|b| String::from_utf8_lossy(b).into_owned());
                stdout!(
                    "{}",
                    unified(&path.display().to_string(), old.as_deref(), new.as_deref())
                )?;
            } else {
                match bytes {
                    Some(b) => write_atomic(&dir.join(&rel), b)?,
                    None => remove(&dir.join(&rel))?,
                }
                stdoutln!("formatted {}", path.display())?;
            }
        }
    }
    Ok(if unreadable || (args.check && unformatted > 0) {
        EXIT_DENIED
    } else {
        0
    })
}
