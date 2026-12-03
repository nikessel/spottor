//! `init`: create `spottor.toml` (if absent) and a spec, leading with the autonomy setup.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use super::super::env::Run;
use super::super::git::{Git, GitError};
use super::super::{CliError, Env};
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
    /// The directory of the new spec.
    pub dir: PathBuf,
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

const SETUP_HELP: &str = "init needs the autonomy setup before anything else:\n  \
--ceiling RUNG   the highest rung a write may take: facts_only, options, recommend or autonomous\n  \
--work WORK      how the agent works below it: facts_only, options:owner_first, options:agent_first,\n                   \
recommend:owner_first, recommend:agent_first or autonomous";

/// Run `init`.
pub fn run(env: &Env, args: InitArgs) -> Result<u8, CliError> {
    let (Some(ceiling), Some(work)) = (args.ceiling, args.work) else {
        return Err(CliError::Usage(SETUP_HELP.to_owned()));
    };
    let dir = if args.dir.is_absolute() {
        args.dir.clone()
    } else {
        env.cwd.join(&args.dir)
    };
    fs::create_dir_all(&dir)?;
    let canonical = fs::canonicalize(&dir)?;
    let repo = match Repo::find(&canonical)? {
        Some(r) => r,
        None => Repo {
            root: env.cwd.clone(),
            git_dir: None,
        },
    };
    if dir.join(crate::store::repo::SPEC_FILE).exists() {
        return Err(CliError::Usage(format!(
            "{} already holds a spec",
            repo.relative(&dir).display()
        )));
    }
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
        risk_binding: BTreeMap::new(),
        criticality: None,
        writes: vec![WriteRecord {
            date: env.today,
            act: WriteAct::Setup,
            mode: writer.mode.clone().unwrap_or(Mode::Autonomous),
            author: writer.author,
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
            print!(
                "{}",
                unified(
                    &repo.relative(p).display().to_string(),
                    None,
                    Some(&String::from_utf8_lossy(b))
                )
            );
        }
        return Ok(0);
    }
    let _lock = LockGuard::acquire(&repo.lock_path())?;
    for (p, b) in &files {
        write_atomic(p, b)?;
    }
    println!("created the spec in {}", repo.relative(&dir).display());
    println!(
        "ids are final only once merged into `{main}` (set `main_branch` in [spec] of {CONFIG_FILE} to change it); a merge that brings two items with one id conflicts in git, and `spottor check` reports any id held twice"
    );
    Ok(0)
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
