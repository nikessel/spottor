//! `check`: load the specs a run covers, run the registry, print, set the exit code.
//! With `--base REV`, only what is new against that commit is reported.

use std::collections::BTreeSet;

use super::super::git::{Git, Snapshot};
use super::super::output::print_diagnostics;
use super::super::{CliError, Env};
use crate::cli::output::{stderrln, stdoutln};
use crate::diag::{Code, Ctx, Diagnostic, EXIT_DENIED, Floor, Level, Registry, Subject};
use crate::model::Spec;
use crate::model::spec::Resolution;
use crate::store::Repo;
use crate::store::load::{Outcome, load};

/// Arguments of `check`.
#[derive(Debug, clap::Args)]
pub struct CheckArgs {
    /// Fail on warnings too.
    #[arg(long)]
    pub deny_warnings: bool,
    /// List only the items due for review (and any error no configuration lowers).
    #[arg(long)]
    pub due: bool,
    /// Report only what is new against this commit (matched by code and item, following moves).
    #[arg(long, value_name = "REV")]
    pub base: Option<String>,
    /// Record the new place of each anchor whose content moved (a write).
    #[arg(long)]
    pub fix: bool,
}

/// The commit `--base` names, its whole tree copied out of git.
struct Base {
    tree: Snapshot,
    rev: String,
}

/// Run `check`.
///
/// # Errors
///
/// Fails outside a repository, without a spec, or when a spec's configuration does not read; with
/// `CliError::Git` when `--base` names no commit or its tree cannot be copied out; with
/// `CliError::Load` when a spec's files cannot be read; and with `CliError::Output` when the
/// findings cannot be written. Findings themselves, and a failed `--fix`, give an exit code.
pub fn run(env: &Env, args: CheckArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let registry = Registry::standard();
    let specs = env.some_specs(&repo)?;
    let base = match &args.base {
        Some(rev) => {
            let git = Git::of(&repo, "check --base")?;
            let commit = git.commit(rev)?;
            Some(Base {
                tree: git.snapshot(&repo, &commit, "base")?,
                rev: rev.clone(),
            })
        }
        None => None,
    };
    let mut failed = false;
    for dir in specs {
        let config = env.config(&repo, &dir)?;
        let shown = repo.relative(&dir).to_owned();
        let mut diags = config.lints.floor_warnings();
        if args.fix {
            // A spec that does not read, or a fix the transaction refuses, stops only this spec.
            match super::anchor::fix_moved(env, &repo, &dir, &config) {
                Ok(lines) => {
                    for line in lines {
                        stdoutln!("fixed: {line}")?;
                    }
                }
                Err(e) => {
                    stderrln!("no anchor fixed in {}: {e}", shown.display())?;
                    failed = true;
                }
            }
        }
        let outcome = load(&dir, &shown)?;
        let share = match &outcome {
            Outcome::Loaded(l) => Some(crate::anchor::BuiltShare::of(&l.spec)),
            Outcome::Unreadable(_) => None,
        };
        diags.extend(findings(&outcome, &registry, env, &shown, &config, &repo));
        if let Some(b) = &base {
            let current = match &outcome {
                Outcome::Loaded(l) => Some(&l.spec),
                Outcome::Unreadable(_) => None,
            };
            let old = known_at(b, &shown, &registry, env, &config, current)?;
            let before = diags.len();
            diags.retain(|d| !old.contains(&d.key()));
            let hidden = before - diags.len();
            if hidden > 0 {
                stderrln!(
                    "{hidden} finding(s) in {} already at {} are not shown",
                    shown.display(),
                    b.rev
                )?;
            }
        }
        if args.due {
            // An error no configuration lowers is never hidden by `--due`.
            diags.retain(|d| d.code == Code::DueForReview || d.code.floor() == Floor::Fixed);
        }
        let spec = match &outcome {
            Outcome::Loaded(l) => Some(&l.spec),
            Outcome::Unreadable(_) => None,
        };
        let mut leveled = crate::auto::policy::leveled(&config.lints, spec, diags);
        if args.deny_warnings {
            for l in &mut leveled {
                l.level = Level::Deny;
            }
        }
        leveled.sort_by(|a, b| {
            (&a.diagnostic.path, a.diagnostic.code).cmp(&(&b.diagnostic.path, b.diagnostic.code))
        });
        let tally = print_diagnostics(&leveled, env.diag_format(), config.output.limit, &repo)?;
        if let Some(s) = share
            && s.active > 0
        {
            match env.format {
                super::super::OutputFormat::Human => stdoutln!("{}", s.summary())?,
                super::super::OutputFormat::Json => stdoutln!(
                    "{}",
                    serde_json::json!({
                        "built": s.built,
                        "partly_built": s.partly,
                        "active": s.active,
                        "planned": s.planned(),
                    })
                )?,
            }
        }
        // The areas due a check-in, where the spec's setting says a note.
        if let (Some(spec), super::super::OutputFormat::Human) = (spec, env.format) {
            for note in crate::auto::checkin::notes(spec, false) {
                stdoutln!("{note}")?;
            }
        }
        failed |= tally.errors > 0;
    }
    Ok(if failed { EXIT_DENIED } else { 0 })
}

/// What loading and the registry find in a spec.
fn findings(
    outcome: &Outcome,
    registry: &Registry,
    env: &Env,
    shown: &std::path::Path,
    config: &crate::store::Config,
    repo: &Repo,
) -> Vec<Diagnostic> {
    match outcome {
        Outcome::Unreadable(d) => d.clone(),
        Outcome::Loaded(loaded) => {
            let mut diags = loaded.diagnostics.clone();
            let ctx = Ctx {
                today: env.today,
                spec_dir: shown,
                config,
                repo,
            };
            diags.extend(registry.run(&loaded.spec, &ctx));
            diags
        }
    }
}

/// The keys (code and subject) of what the spec held at the base commit, each item followed to
/// the id it holds now, so a finding that only moved with its item is not new. The spec at the
/// base is checked against the base's own tree (its anchors); the configuration is today's.
fn known_at(
    base: &Base,
    shown: &std::path::Path,
    registry: &Registry,
    env: &Env,
    config: &crate::store::Config,
    current: Option<&Spec>,
) -> Result<BTreeSet<(Code, Subject)>, CliError> {
    let repo = &base.tree.repo;
    let dir = repo.root.join(shown);
    if !dir.join(crate::store::repo::SPEC_FILE).is_file() {
        // No spec there at the base commit: everything is new.
        return Ok(BTreeSet::new());
    }
    let outcome = load(&dir, shown)?;
    let mut old = config.lints.floor_warnings();
    old.extend(findings(&outcome, registry, env, shown, config, repo));
    Ok(old
        .into_iter()
        .map(|d| {
            let (code, subject) = d.key();
            let subject = match (subject, current) {
                (Subject::Item(id), Some(spec)) => match spec.resolve(&id) {
                    Resolution::Moved(now) => Subject::Item(now),
                    _ => Subject::Item(id),
                },
                (s, _) => s,
            };
            (code, subject)
        })
        .collect())
}
