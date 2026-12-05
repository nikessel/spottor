//! `init` and `new spec`: create `spottor.toml` (if absent) and a spec, leading with the autonomy
//! setup; `init` where it runs, `new spec` in a named directory.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::super::env::Run;
use super::super::git::{Git, GitError};
use super::super::{CliError, Env};
use crate::cli::output::{stdout, stdoutln};
use crate::model::Spec;
use crate::model::history::{Mode, Rung, WorkMode, WriteAct, WriteRecord};
use crate::model::setup::{
    AutonomySetup, FORMAT_VERSION, FormatRecord, Settings, SpecFile, Subjects,
};
use crate::store::atomic::write_atomic;
use crate::store::config::CONFIG_FILE;
use crate::store::{LockGuard, Repo, render};
use crate::write::diff::unified;

/// Arguments of `init`.
#[derive(Debug, clap::Args)]
pub struct InitArgs {
    /// The spec's title and setup.
    #[command(flatten)]
    pub spec: SpecArgs,
}

/// Arguments of `new spec`.
#[derive(Debug, clap::Args)]
pub struct NewSpecArgs {
    /// The directory of the new spec.
    pub dir: PathBuf,
    /// The spec's title and setup.
    #[command(flatten)]
    pub spec: SpecArgs,
}

/// What a new spec starts with.
#[derive(Debug, clap::Args)]
pub struct SpecArgs {
    /// The spec's title.
    #[arg(long)]
    pub title: String,
    /// The product's proper name, the subject of its statements (defaults to the title).
    #[arg(long)]
    pub product: Option<String>,
    /// The highest rung any write may take: facts_only, options, recommend or autonomous.
    #[arg(long, value_name = "RUNG")]
    pub ceiling: Option<Rung>,
    /// How the agent works below the ceiling, unless an area or a kind says otherwise (asked
    /// first: no item before the setup).
    #[arg(long, value_name = "WORK")]
    pub work: Option<WorkMode>,
}

const SETUP_HELP: &str = "a new spec needs the autonomy setup before anything else:\n  \
--ceiling RUNG   the highest rung a write may take: facts_only, options, recommend or autonomous\n  \
--work WORK      how the agent works below it: facts_only, options:owner_first, options:agent_first,\n                   \
recommend:owner_first, recommend:agent_first or autonomous";

/// Run `init`: the spec in the directory where it runs.
///
/// # Errors
///
/// Fails with `CliError::Usage` when `--ceiling` or `--work` is missing, the working mode is above
/// the ceiling, or the directory holds a spec or lies inside one. Fails too when the repository
/// cannot be searched, git cannot be asked for the main branch, the author cannot be named, the
/// lock is held, or a file cannot be written.
pub fn run(env: &Env, args: InitArgs) -> Result<u8, CliError> {
    create(env, env.cwd.clone(), args.spec)
}

/// Run `new spec`: the spec in the directory named.
///
/// # Errors
///
/// Fails as `run` does.
pub fn run_new(env: &Env, args: NewSpecArgs) -> Result<u8, CliError> {
    let dir = if args.dir.is_absolute() {
        args.dir
    } else {
        env.cwd.join(&args.dir)
    };
    create(env, dir, args.spec)
}

/// Create a spec in `dir`, which must neither hold a spec nor lie inside one.
fn create(env: &Env, dir: PathBuf, args: SpecArgs) -> Result<u8, CliError> {
    let (Some(ceiling), Some(work)) = (args.ceiling, args.work) else {
        return Err(CliError::usage(InitUsage::NoSetup));
    };
    if work.rung() > ceiling {
        return Err(CliError::usage(InitUsage::WorkAboveCeiling(work, ceiling)));
    }
    let repo = env.repo_at(&env.cwd)?;
    let held = |d: &Path| d.join(crate::store::repo::SPEC_FILE).is_file();
    let around = dir
        .ancestors()
        .filter(|d| d.starts_with(&repo.root) || *d == dir)
        .find(|d| held(d));
    if let Some(spec) = around {
        return Err(CliError::usage(if spec == dir {
            InitUsage::HoldsSpec(shown(&repo, &dir))
        } else {
            InitUsage::InsideSpec(shown(&repo, &dir), shown(&repo, spec))
        }));
    }
    // The directory is made by the first write into it, under the lock; a dry run makes none.
    let dir = canonical_to_be(&dir)?;
    let repo = match Repo::find(&dir)? {
        Some(r) => r.with_user_config(repo.user_config().map(Path::to_owned)),
        None => repo,
    };
    let writer = env.writer(&repo)?;
    let file = SpecFile {
        format: FormatRecord {
            version: FORMAT_VERSION,
        },
        title: args.title.clone(),
        settings: Settings::default(),
        subjects: Subjects {
            product: args.product.unwrap_or(args.title),
            systems: Vec::new(),
        },
        dimensions: BTreeMap::new(),
        reasons: BTreeMap::new(),
        events: BTreeMap::new(),
        autonomy: AutonomySetup {
            ceiling,
            work,
            kinds: BTreeMap::new(),
            context: Default::default(),
        },
        policies: BTreeMap::new(),
        checkins: None,
        releases: Default::default(),
        criticality: None,
        writes: vec![WriteRecord {
            date: env.today,
            act: WriteAct::Setup,
            mode: writer.mode.clone().unwrap_or(Mode::Autonomous),
            author: writer.author,
            why: None,
            release: None,
        }],
    };
    let mut files: Vec<(PathBuf, Vec<u8>)> = render(&Spec::new(file))?
        .into_iter()
        .map(|(p, b)| (dir.join(p), b))
        .collect();
    let main = main_branch(&repo)?;
    let has_config = repo.root.join(CONFIG_FILE).is_file()
        || repo.root.join(".config").join(CONFIG_FILE).is_file();
    if !has_config {
        let text = format!(
            "# spottor configuration. Nearer spottor.toml files in subdirectories override key by key.\n\n[spec]\n# Ids are final only on the main branch; ids made elsewhere are renumbered on merge.\n# Unset, it is found each time: origin/HEAD, then main, then master. Found now: {main}.\n# main_branch = \"{main}\"\n"
        );
        files.push((repo.root.join(CONFIG_FILE), text.into_bytes()));
    }
    // The activity log is merged by union: each side's lines are kept.
    files.push((
        dir.join(".gitattributes"),
        crate::auto::GITATTRIBUTES.as_bytes().to_vec(),
    ));
    if env.run == Run::DryRun {
        for (p, b) in &files {
            stdout!(
                "{}",
                unified(
                    &repo.relative(p).display().to_string(),
                    None,
                    Some(&String::from_utf8_lossy(b))
                )
            )?;
        }
        return Ok(0);
    }
    let _lock = LockGuard::acquire(&repo.lock_path())?;
    for (p, b) in &files {
        write_atomic(p, b)?;
    }
    stdoutln!("created the spec in {}", shown(&repo, &dir))?;
    stdoutln!(
        "ids are final only once merged into `{main}` (set `main_branch` in [spec] of {CONFIG_FILE} to change it); a merge that brings two items with one id conflicts in git, and `spottor check` reports any id held twice"
    )?;
    Ok(0)
}

/// `dir` made canonical, where its last parts may not exist yet: the nearest ancestor that exists
/// is resolved, and the parts below it are kept as they are.
fn canonical_to_be(dir: &Path) -> io::Result<PathBuf> {
    let mut below: Vec<&OsStr> = Vec::new();
    let mut at = dir;
    loop {
        match fs::canonicalize(at) {
            Ok(found) => return Ok(below.iter().rev().fold(found, |p, part| p.join(part))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => match (at.file_name(), at.parent()) {
                (Some(part), Some(parent)) => {
                    below.push(part);
                    at = parent;
                }
                _ => return Err(e),
            },
            Err(e) => return Err(e),
        }
    }
}

/// A directory as messages name it: relative to the root, `.` for the root itself.
/// What `init` cannot create a spec with.
#[derive(Debug, thiserror::Error)]
pub(crate) enum InitUsage {
    /// No ceiling or no working mode.
    #[error("{SETUP_HELP}")]
    NoSetup,
    /// A working mode above the ceiling.
    #[error(
        "the working mode {0} is above the ceiling {rung}, so no write could take it; name a working mode at or below the ceiling",
        rung = .1.as_str()
    )]
    WorkAboveCeiling(WorkMode, Rung),
    /// A directory that holds a spec, as shown.
    #[error("{0} already holds a spec")]
    HoldsSpec(String),
    /// A directory inside a spec, and that spec's directory, as shown.
    #[error("{0} is inside the spec in {1}; a spec cannot hold another")]
    InsideSpec(String, String),
}

fn shown(repo: &Repo, dir: &Path) -> String {
    match repo.relative(dir) {
        p if p.as_os_str().is_empty() => ".".to_owned(),
        p => p.display().to_string(),
    }
}

/// The main branch to name in the configuration, commented out so that the lookup keeps running
/// (a pinned `main` would read the local branch and never `origin/HEAD`): found locally (`origin/HEAD`, then `main`, then `master`), and
/// `main` where there is no git, or a repository with no branch yet.
fn main_branch(repo: &Repo) -> Result<String, CliError> {
    if repo.git_dir.is_none() {
        return Ok("main".to_owned());
    }
    match Git::of(repo, "init")?.main_branch(None) {
        Ok(m) => Ok(m.name().to_owned()),
        Err(GitError::NoMainBranch) => Ok("main".to_owned()),
        Err(e) => Err(e.into()),
    }
}
