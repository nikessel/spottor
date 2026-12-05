//! What every command reads from the global options and the environment.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use jiff::Timestamp;
use jiff::civil::Date;

use super::{Cli, CliError};
use crate::diag::Format;
use crate::model::history::{Answer, Author, Mode};
use crate::store::{Config, Repo};
use crate::write::Writer;

/// `--format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum OutputFormat {
    /// For people.
    Human,
    /// One JSON object per line.
    Json,
}

/// Whether a write happens or only shows its diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run {
    /// Write.
    Write,
    /// Show the diff; write nothing.
    DryRun,
}

/// The resolved global options.
#[derive(Debug, Clone)]
pub struct Env {
    /// Where the command runs.
    pub cwd: PathBuf,
    /// `--repo`.
    pub repo: Option<PathBuf>,
    /// `--spec`.
    pub spec: Option<PathBuf>,
    /// Today.
    pub today: Date,
    /// Now, as the clock read once at the start of the run.
    pub now: Timestamp,
    /// Write or dry run.
    pub run: Run,
    /// Output format.
    pub format: OutputFormat,
    mode: Option<Mode>,
    for_owner: Option<String>,
    author: Option<String>,
    loosen: bool,
    release: Option<semver::Version>,
    user_config: Option<PathBuf>,
}

impl Env {
    /// Resolve from the parsed command line.
    ///
    /// # Errors
    ///
    /// Fails with `CliError::Output` when the current directory cannot be read.
    pub fn from_cli(cli: &Cli) -> Result<Env, CliError> {
        // Canonical, as the root is: a symlinked directory then still lies inside the root.
        let cwd = std::fs::canonicalize(std::env::current_dir()?)?;
        let now = Timestamp::now();
        let today = match cli.date {
            Some(d) => d,
            None => now.to_zoned(jiff::tz::TimeZone::UTC).date(),
        };
        Ok(Env {
            cwd,
            repo: cli.repo.clone(),
            spec: cli.spec.clone(),
            today,
            now,
            run: if cli.dry_run { Run::DryRun } else { Run::Write },
            format: cli.format,
            mode: cli.mode.clone(),
            for_owner: cli.for_owner.clone(),
            author: cli.author.clone(),
            loosen: cli.loosen,
            release: cli.release.clone(),
            user_config: user_config_dir(),
        })
    }

    /// Where discovery starts.
    pub fn start(&self) -> &Path {
        self.repo.as_deref().unwrap_or(&self.cwd)
    }

    /// The repository.
    ///
    /// # Errors
    ///
    /// Fails with `CliError::Repo` when the start directory cannot be resolved, or a `.git` file on
    /// the way up cannot be read or names no `gitdir:`.
    pub fn repo(&self) -> Result<Repo, CliError> {
        self.repo_at(self.start())
    }

    /// The repository at or above `start`.
    ///
    /// # Errors
    ///
    /// Fails with `CliError::Repo` when `start` or a `.git` file above it cannot be read.
    pub fn repo_at(&self, start: &Path) -> Result<Repo, CliError> {
        Ok(Repo::discover(start)?.with_user_config(self.user_config.clone()))
    }

    /// How to print diagnostics: colour only on a terminal (and never with `NO_COLOR`).
    pub fn diag_format(&self) -> Format {
        match self.format {
            OutputFormat::Json => Format::Json,
            OutputFormat::Human => Format::Human {
                color: std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(),
            },
        }
    }

    /// The specs a run covers: `--spec`; else, with `--repo`, each spec in the repository; else the
    /// spec around where it runs, else those below it, else the one spec of the repository.
    ///
    /// # Errors
    ///
    /// Fails with `CliError::Usage` when the `--spec` directory does not exist, and with
    /// `CliError::Repo` when a directory searched for specs cannot be read.
    pub fn specs(&self, repo: &Repo) -> Result<Vec<PathBuf>, CliError> {
        if let Some(s) = &self.spec {
            let abs = if s.is_absolute() {
                s.clone()
            } else {
                self.cwd.join(s)
            };
            // One spec, one path: the configuration and activity are found by its canonical form.
            let abs = std::fs::canonicalize(&abs)
                .map_err(|e| CliError::usage(EnvUsage::Spec(s.clone(), e)))?;
            return Ok(vec![abs]);
        }
        if self.repo.is_some() {
            return Ok(repo.find_specs(&repo.root)?);
        }
        if let Some(dir) = repo.spec_around(&self.cwd) {
            return Ok(vec![dir]);
        }
        let below = repo.find_specs(&self.cwd)?;
        if !below.is_empty() {
            return Ok(below);
        }
        let all = repo.find_specs(&repo.root)?;
        Ok(if all.len() == 1 { all } else { Vec::new() })
    }

    /// The specs a run covers, at least one.
    ///
    /// # Errors
    ///
    /// Fails as `Env::specs` does, and with `CliError::Usage` when the run covers no spec.
    pub fn some_specs(&self, repo: &Repo) -> Result<Vec<PathBuf>, CliError> {
        let specs = self.specs(repo)?;
        if !specs.is_empty() {
            return Ok(specs);
        }
        match repo.find_specs(&repo.root)?.len() {
            0 => Err(CliError::usage(EnvUsage::NoSpec)),
            n => Err(CliError::usage(EnvUsage::NoSpecHere(n))),
        }
    }

    /// The one spec a write goes to.
    ///
    /// # Errors
    ///
    /// Fails as `Env::some_specs` does, and with `CliError::Usage` when the run covers more than
    /// one spec.
    pub fn one_spec(&self, repo: &Repo) -> Result<PathBuf, CliError> {
        let mut specs = self.some_specs(repo)?;
        match specs.len() {
            1 => Ok(specs.remove(0)),
            n => Err(CliError::usage(EnvUsage::Specs(n))),
        }
    }

    /// Where the run is, relative to the root (`""` at the root, or when it runs outside it): the
    /// directory a typed selector is read from.
    pub fn here(&self, repo: &Repo) -> String {
        match self.cwd.strip_prefix(&repo.root) {
            Ok(p) => p.to_string_lossy().replace('\\', "/"),
            // Outside the root, a selector is read from the root.
            Err(_) => String::new(),
        }
    }

    /// The configuration for a spec directory.
    ///
    /// # Errors
    ///
    /// Fails with `CliError::Config` when the root has two configuration files, the directory lies
    /// outside the repository, or a `spottor.toml` on the way down cannot be read or is wrong.
    pub fn config(&self, repo: &Repo, dir: &Path) -> Result<Config, CliError> {
        Ok(Config::load(repo, dir)?)
    }

    /// Who writes: an agent from `SPOTTOR_AGENT` (`name/model`) acting `--for` an owner, else a
    /// person from `--author` or git's `user.name`.
    ///
    /// # Errors
    ///
    /// Fails with `CliError::Usage` when `SPOTTOR_AGENT` is not UTF-8 `NAME/MODEL`, when an agent
    /// writes without `--for`, when `--for` or the mode delegated come without `SPOTTOR_AGENT`, or
    /// when a person has neither `--author` nor git's `user.name`; and with `CliError::Output` when
    /// git cannot be run.
    pub fn writer(&self, repo: &Repo) -> Result<Writer, CliError> {
        let author = match std::env::var("SPOTTOR_AGENT") {
            Ok(agent) => {
                let (name, model) = agent
                    .split_once('/')
                    .ok_or_else(|| CliError::usage(EnvUsage::NotNameModel(agent.clone())))?;
                let acting_for = self
                    .for_owner
                    .clone()
                    .ok_or_else(|| CliError::usage(EnvUsage::NoOwner))?;
                Author::Agent {
                    name: name.to_owned(),
                    model: model.to_owned(),
                    acting_for,
                }
            }
            Err(std::env::VarError::NotUnicode(agent)) => {
                return Err(CliError::usage(EnvUsage::NotUnicode(agent)));
            }
            Err(std::env::VarError::NotPresent) => {
                let delegated = matches!(
                    self.mode,
                    Some(Mode::Seen {
                        answer: Answer::Delegated,
                        ..
                    })
                );
                if self.for_owner.is_some() || delegated {
                    return Err(CliError::usage(EnvUsage::NoAgent));
                }
                Author::Person {
                    name: self.person(repo)?,
                }
            }
        };
        Ok(Writer {
            date: self.today,
            mode: self.mode.clone(),
            author,
            loosen: self.loosen,
            why: None,
            release: self.release.clone(),
        })
    }

    fn person(&self, repo: &Repo) -> Result<String, CliError> {
        if let Some(a) = &self.author {
            return Ok(a.clone());
        }
        let out = Process::new("git")
            .args(["config", "user.name"])
            .current_dir(&repo.root)
            .output()?;
        let name = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if !out.status.success() || name.is_empty() {
            return Err(CliError::usage(EnvUsage::NoAuthor));
        }
        Ok(name)
    }
}

/// What the run's environment and global flags cannot be run with.
#[derive(Debug, thiserror::Error)]
pub(crate) enum EnvUsage {
    /// `--spec` names a path that cannot be resolved.
    #[error("--spec {path}: {1}", path = .0.display())]
    Spec(PathBuf, std::io::Error),
    /// No spec in the repository.
    #[error("no spec in this repository; create one with `spottor init`")]
    NoSpec,
    /// No spec around or below, and this many in the repository.
    #[error(
        "no spec around or below this directory, and the repository holds {0}; name one with --spec DIR"
    )]
    NoSpecHere(usize),
    /// This many specs, where a write needs one.
    #[error("{0} specs below this directory; name one with --spec DIR")]
    Specs(usize),
    /// `SPOTTOR_AGENT` not written as NAME/MODEL.
    #[error("SPOTTOR_AGENT is `{0}`; write it as NAME/MODEL, as `claude/claude-opus-5-5`")]
    NotNameModel(String),
    /// An agent with no `--for`.
    #[error("an agent writes for its owner: name them with --for NAME")]
    NoOwner,
    /// `SPOTTOR_AGENT` that is not UTF-8.
    #[error(
        "SPOTTOR_AGENT is `{lossy}`, which is not UTF-8; write it as NAME/MODEL",
        lossy = .0.to_string_lossy()
    )]
    NotUnicode(std::ffi::OsString),
    /// `--for` or the mode delegated with no agent.
    #[error("--for and the mode delegated describe an agent's write; set SPOTTOR_AGENT=NAME/MODEL")]
    NoAgent,
    /// A person with no name.
    #[error("who is writing? set git's user.name or pass --author NAME")]
    NoAuthor,
}

/// The user's configuration directory: `$XDG_CONFIG_HOME`, else `$HOME/.config`; an empty variable
/// counts as unset. `None` where neither is set.
fn user_config_dir() -> Option<PathBuf> {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty());
    match (set("XDG_CONFIG_HOME"), set("HOME")) {
        (Some(x), _) => Some(PathBuf::from(x)),
        (None, Some(h)) => Some(PathBuf::from(h).join(".config")),
        (None, None) => None,
    }
}
