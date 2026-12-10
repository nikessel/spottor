//! Automation: modes, ceilings, risk, the activity log and check-ins (area AUTO).
//!
//! Core records the mode and author of each write; this area resolves the ceiling a write is held
//! to (with risk), keeps the activity log, holds writes to an active owner where the configuration
//! enforces it, names the current spec, says when an area is due a check-in, and reports what each
//! mode cost.

pub mod activity;
pub mod ceiling;
pub mod checkin;
pub mod checks;
pub mod code_mode;
pub mod config;
pub mod loosen;
pub mod policy;
pub mod stats;

use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;

use crate::diag::Registry;
use crate::model::Spec;
use crate::model::activity::LogError;
use crate::model::history::{Author, Mode};
use crate::store::atomic::WriteError;
use crate::store::{Config, ConfigError, Repo};
use config::{ActivitySection, Enforce, OtherSpec};

/// The `.gitattributes` `init` writes in a new spec: git merges the activity log by union.
pub const GITATTRIBUTES: &str = "activity.log merge=union\n";

/// Register the automation checks.
pub fn register(r: &mut Registry) {
    checks::register(r);
    policy::register(r);
    checkin::register(r);
}

/// Why an automation step stopped.
#[derive(Debug, thiserror::Error)]
pub enum AutoError {
    /// `[activity]` is wrong.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// The activity log does not read.
    #[error("the activity log is malformed ({0}); fix it by hand before spottor writes it")]
    MalformedLog(LogError),
    /// A file could not be read.
    #[error("cannot read {}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: io::Error,
    },
    /// A file could not be written.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The log could not be rendered.
    #[error("cannot render the activity log: {0}")]
    Json(#[from] serde_json::Error),
    /// A time out of range.
    #[error("a time out of range: {0}")]
    Time(#[from] jiff::Error),
    /// Toggle off with no open period.
    #[error("{owner} is not active at {at}; toggle on with `spottor active on`")]
    NotActive {
        /// The owner.
        owner: String,
        /// The time asked about, after which timeouts were applied.
        at: jiff::Timestamp,
    },
    /// Only an owner toggles their own activity.
    #[error(
        "an agent does not toggle an owner's activity; the owner runs `spottor active` without SPOTTOR_AGENT"
    )]
    AgentToggle,
    /// A write needing an owner while none is active, where enforced.
    #[error(
        "no owner is active, and a write at mode {mode} needs one; toggle on with `spottor active on`, or write at mode autonomous"
    )]
    NoOwnerActive {
        /// The mode of the write.
        mode: Mode,
    },
    /// A write to a spec other than the current one, where refused.
    #[error(
        "the current spec is {}, not {}; switch with `spottor active on` in the spec you work on",
        current.display(),
        target.display()
    )]
    OtherSpec {
        /// The current spec.
        current: PathBuf,
        /// The spec written to.
        target: PathBuf,
    },
}

/// What the write transaction keeps for automation between its steps.
#[derive(Debug, Clone)]
pub struct TxState {
    settings: ActivitySection,
    repo: Repo,
    dir: PathBuf,
    now: Timestamp,
    /// The current spec, when it is another one than the spec written to.
    other: Option<PathBuf>,
    owner: Option<String>,
    notes: Vec<String>,
}

impl TxState {
    /// On opening a write at `now`: read `[activity]` and refuse a write to another spec where
    /// configured.
    ///
    /// # Errors
    ///
    /// Fails with `AutoError::Config` when `[activity]` does not read, with `AutoError::OtherSpec`
    /// when the write goes to another spec than the current one and that is refused, with
    /// `AutoError::Io` when the current-spec file cannot be read, and with `AutoError::Time` when
    /// `now` is out of range.
    pub fn open(
        repo: &Repo,
        dir: &Path,
        config: &Config,
        now: Timestamp,
    ) -> Result<TxState, AutoError> {
        let settings = ActivitySection::of(config)?;
        let other = activity::other_than_current(repo, dir)?;
        if let (Some(current), OtherSpec::Refuse) = (&other, settings.other_spec) {
            return Err(AutoError::OtherSpec {
                current: current.clone(),
                target: repo.relative(dir).to_owned(),
            });
        }
        Ok(TxState {
            settings,
            repo: repo.clone(),
            dir: dir.to_owned(),
            now: activity::to_the_second(now)?,
            other,
            owner: None,
            notes: Vec::new(),
        })
    }

    /// After the change is made in memory: hold writes needing an owner to an active one, where
    /// the configuration enforces it.
    ///
    /// # Errors
    ///
    /// Fails with `AutoError::NoOwnerActive` when the write needs an owner, none is active, and
    /// the configuration refuses it; and with `AutoError::MalformedLog` or `AutoError::Io` when an
    /// activity log it reads does not parse or cannot be read.
    pub fn applied(
        &mut self,
        before: &Spec,
        modes: &[Mode],
        author: &Author,
    ) -> Result<(), AutoError> {
        self.owner = Some(activity::owner_of(author).to_owned());
        let Some(mode) = modes.iter().find(|m| activity::needs_owner(m)) else {
            return Ok(());
        };
        if self.settings.enforce == Enforce::Off {
            return Ok(());
        }
        let timeout = self.settings.timeout;
        let mut active =
            activity::active_owners(activity::readable(&before.activity)?, timeout, self.now);
        if let Some(other) = &self.other {
            let old = self.repo.root.join(other);
            if old.join(crate::store::repo::SPEC_FILE).is_file() {
                active.extend(activity::active_owners(
                    &activity::read_log(&old)?,
                    timeout,
                    self.now,
                ));
            }
        }
        if !active.is_empty() {
            return Ok(());
        }
        match self.settings.enforce {
            Enforce::Refuse => Err(AutoError::NoOwnerActive { mode: mode.clone() }),
            Enforce::Warn => {
                self.notes.push(format!(
                    "warning: no owner is active, and this write at mode {mode} needs one; toggle on with `spottor active on`"
                ));
                Ok(())
            }
            Enforce::Off => Ok(()),
        }
    }

    /// Keep a note for the author, printed once the write is done.
    pub fn note(&mut self, note: String) {
        self.notes.push(note);
    }

    /// After the checks pass: say which covered areas are due a check-in, where the spec's
    /// setting says a note or a warning.
    pub fn checked(&mut self, after: &Spec) {
        self.notes.extend(checkin::notes(after, true));
    }

    /// After the files are written: the spec written to becomes the current spec. The write is
    /// done by now, so a failure to switch is reported as a warning, not as a failed write.
    pub fn committed(mut self) -> Vec<String> {
        let Some(owner) = self.owner.clone() else {
            return self.notes;
        };
        let shown = self.repo.relative(&self.dir).display().to_string();
        match activity::switch_to(
            &self.repo,
            &self.dir,
            &owner,
            self.settings.timeout,
            self.now,
        ) {
            Ok(Some(_)) => {
                if let Some(old) = &self.other {
                    self.notes.push(format!(
                        "note: the current spec is now {shown} (it was {}); {owner}'s active period moved with it",
                        old.display()
                    ));
                }
            }
            Ok(None) => {}
            Err(e) => self.notes.push(format!(
                "warning: the write is done, but the current spec was not switched to {shown}: {e}"
            )),
        }
        self.notes
    }

    /// The notes of a dry run (nothing switches).
    pub fn notes(self) -> Vec<String> {
        self.notes
    }
}
