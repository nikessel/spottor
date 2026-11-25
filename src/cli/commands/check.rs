//! `check`: load every spec at or below where it runs, run the registry, print, set the exit code.

use super::super::output::print_diagnostics;
use super::super::{CliError, Env};
use crate::diag::{Code, Ctx, EXIT_DENIED, Level, Registry};
use crate::store::load::{Outcome, load};

/// Arguments of `check`.
#[derive(Debug, clap::Args)]
pub struct CheckArgs {
    /// Fail on warnings too.
    #[arg(long)]
    pub deny_warnings: bool,
    /// List only the items due for review.
    #[arg(long)]
    pub due: bool,
}

/// Run `check`.
pub fn run(env: &Env, args: CheckArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let registry = Registry::standard();
    let specs = env.specs(&repo)?;
    if specs.is_empty() {
        return Err(CliError::Usage(
            "no spec at or below this directory; create one with `spottor init`".into(),
        ));
    }
    let mut failed = false;
    for dir in specs {
        let config = env.config(&repo, &dir)?;
        let shown = repo.relative(&dir).to_owned();
        let mut diags = config.lints.floor_warnings();
        match load(&dir, &shown)? {
            Outcome::Unreadable(d) => diags.extend(d),
            Outcome::Loaded(loaded) => {
                diags.extend(loaded.diagnostics);
                let ctx = Ctx {
                    today: env.today,
                    spec_dir: &shown,
                    config: &config,
                };
                diags.extend(registry.run(&loaded.spec, &ctx));
            }
        }
        if args.due {
            diags.retain(|d| d.code == Code::DueForReview);
        }
        let mut leveled = config.lints.apply(diags);
        if args.deny_warnings {
            for l in &mut leveled {
                l.level = Level::Deny;
            }
        }
        leveled.sort_by(|a, b| {
            (&a.diagnostic.path, a.diagnostic.code).cmp(&(&b.diagnostic.path, b.diagnostic.code))
        });
        let tally = print_diagnostics(&leveled, env.diag_format(), config.output.limit, &repo)?;
        failed |= tally.errors > 0;
    }
    Ok(if failed { EXIT_DENIED } else { 0 })
}
