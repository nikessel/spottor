//! `render`: write the markdown views of every spec at or below where it runs.

use std::collections::BTreeMap;

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::diag::EXIT_DENIED;
use crate::store::LockGuard;
use crate::store::atomic::{remove, write_atomic};
use crate::store::load::{Outcome, load};
use crate::view::{self, Views};
use crate::write::diff::unified;

/// Arguments of `render`.
#[derive(Debug, clap::Args)]
pub struct RenderArgs {
    /// Write nothing: list the views out of step, and exit 1 if there are any.
    #[arg(long)]
    pub check: bool,
}

/// Run `render`.
pub fn run(env: &Env, args: RenderArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let writes = !args.check && env.run == Run::Write;
    let _lock = if writes {
        Some(LockGuard::acquire(&repo.lock_path())?)
    } else {
        None
    };
    let specs = env.specs(&repo)?;
    if specs.is_empty() {
        return Err(CliError::Usage(
            "no spec at or below this directory; create one with `spottor init`".into(),
        ));
    }
    let mut out_of_step = 0usize;
    let mut unreadable = false;
    for dir in specs {
        let shown = repo.relative(&dir).to_owned();
        let loaded = match load(&dir, &shown)? {
            Outcome::Loaded(l) => l,
            Outcome::Unreadable(_) => {
                eprintln!(
                    "error: {} cannot be read; run `spottor check` for the reasons",
                    shown.display()
                );
                unreadable = true;
                continue;
            }
        };
        if !loaded.unloaded.is_empty() {
            eprintln!(
                "warning: {} has files that do not load; the views leave them out (run `spottor check`)",
                shown.display()
            );
        }
        let views = Views::of(&loaded.spec);
        let changes = match view::committed(&dir)? {
            Some(committed) => view::changes(&views, &committed),
            None => view::changes(&views, &BTreeMap::new()),
        };
        for change in changes {
            out_of_step += 1;
            let path = shown.join(&change.path);
            if args.check {
                println!("{}", path.display());
                continue;
            }
            if env.run == Run::DryRun {
                let text = |b: &Option<Vec<u8>>| {
                    b.as_ref().map(|b| String::from_utf8_lossy(b).into_owned())
                };
                print!(
                    "{}",
                    unified(
                        &path.display().to_string(),
                        text(&change.old).as_deref(),
                        text(&change.new).as_deref()
                    )
                );
                continue;
            }
            match &change.new {
                Some(bytes) => {
                    write_atomic(&dir.join(&change.path), bytes)?;
                    println!("rendered {}", path.display());
                }
                None => {
                    remove(&dir.join(&change.path))?;
                    println!("removed {}", path.display());
                }
            }
        }
    }
    Ok(if unreadable || (args.check && out_of_step > 0) {
        EXIT_DENIED
    } else {
        0
    })
}
