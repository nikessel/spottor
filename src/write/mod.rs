//! The write transaction: load, change in memory, check, refuse a new error, write atomically
//! under the lock with a write record on each item touched. Typestate keeps the order.

pub mod diff;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use jiff::civil::Date;

use crate::diag::{Code, Ctx, Diagnostic, Level, Leveled, Registry, Subject};
use crate::model::Spec;
use crate::model::history::{Author, Mode, Rung, WriteAct, WriteRecord};
use crate::model::id::{AreaCode, ItemId};
use crate::model::setup::{FORMAT_VERSION, FormatVersion};
use crate::store::atomic::{self, WriteError};
use crate::store::canonical::CanonicalError;
use crate::store::load::{LoadError, Loaded, Outcome};
use crate::store::{Config, LockError, LockGuard, Repo, load, render};

/// What a change touched, so the transaction records a write on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Touch {
    /// An item.
    Item(ItemId, WriteAct),
    /// An area's setup.
    Area(AreaCode, WriteAct),
    /// The spec's setup.
    Setup(WriteAct),
}

/// Why a change could not be made in memory.
#[derive(Debug, thiserror::Error)]
pub enum ChangeError {
    /// A named item does not exist.
    #[error("{0} does not exist")]
    NoSuchItem(ItemId),
    /// A named area does not exist.
    #[error("area {code} does not exist; {help}")]
    NoSuchArea {
        /// The code.
        code: AreaCode,
        /// How to add one.
        help: String,
    },
    /// Anything else the change refuses, in words.
    #[error("{0}")]
    Refused(String),
}

/// Who writes, and at which mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Writer {
    /// The date of the write.
    pub date: Date,
    /// The mode named on the command line; `None` takes the setup's default.
    pub mode: Option<Mode>,
    /// The author.
    pub author: Author,
}

/// Why a transaction stopped.
#[derive(Debug, thiserror::Error)]
pub enum TxError {
    /// The lock is held or stale.
    #[error(transparent)]
    Lock(#[from] LockError),
    /// The spec could not be read.
    #[error(transparent)]
    Load(#[from] LoadError),
    /// `spec.json` is unreadable.
    #[error("the spec cannot be read; run `spottor check` for the reasons")]
    Unreadable(Vec<Diagnostic>),
    /// The spec is in a newer minor format; writing would drop what this build does not know.
    #[error(
        "the spec is written in format version {0}, newer than this spottor writes ({FORMAT_VERSION}); install a newer spottor to change it"
    )]
    NewerFormat(FormatVersion),
    /// The change itself refused.
    #[error(transparent)]
    Change(#[from] ChangeError),
    /// A write above its ceiling.
    #[error("the write to {target} at mode {mode} is above its ceiling {}; name a lower mode with --mode", ceiling.as_str())]
    AboveCeiling {
        /// What was written.
        target: String,
        /// The mode.
        mode: Mode,
        /// The ceiling.
        ceiling: Rung,
    },
    /// The change adds errors that were not there before.
    #[error("the change adds {} error(s); nothing was written", .0.len())]
    Refused(Vec<Leveled>),
    /// Rendering failed.
    #[error(transparent)]
    Render(#[from] CanonicalError),
    /// Writing failed.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The committed views could not be read.
    #[error(transparent)]
    View(#[from] crate::view::ViewError),
}

/// Whether the transaction may write.
#[derive(Debug)]
pub enum Access {
    /// Writes, holding the lock.
    Write(LockGuard),
    /// Shows the diff and writes nothing; takes no lock.
    DryRun,
}

/// What every state carries.
#[derive(Debug)]
struct Base<'a> {
    dir: PathBuf,
    shown: PathBuf,
    config: &'a Config,
    registry: &'a Registry,
    access: Access,
    loaded: Loaded,
    before: BTreeMap<PathBuf, Vec<u8>>,
}

/// State: loaded, nothing changed yet.
#[derive(Debug)]
pub struct Opened;
/// State: changed in memory.
#[derive(Debug)]
pub struct Changed {
    spec: Spec,
}
/// State: checked; safe to write.
#[derive(Debug)]
pub struct Checked {
    after: BTreeMap<PathBuf, Vec<u8>>,
    /// The committed views the change brings out of step, rewritten with it.
    views: Vec<crate::view::ViewChange>,
}

/// A write transaction in state `S`.
#[derive(Debug)]
pub struct Transaction<'a, S> {
    base: Base<'a>,
    state: S,
}

/// What a finished transaction did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// Files written or removed, relative to the repository.
    pub files: Vec<PathBuf>,
    /// The unified diff (always computed; printed under `--dry-run`).
    pub diff: String,
}

/// Levelled errors of a spec: load diagnostics plus the registry, at deny level.
fn errors(diags: Vec<Diagnostic>, config: &Config) -> Vec<Leveled> {
    config
        .lints
        .apply(diags)
        .into_iter()
        .filter(|l| l.level == Level::Deny)
        .collect()
}

fn run_checks(spec: &Spec, base: &Base<'_>, today: Date) -> Vec<Diagnostic> {
    let ctx = Ctx {
        today,
        spec_dir: &base.shown,
        config: base.config,
    };
    base.registry.run(spec, &ctx)
}

impl<'a> Transaction<'a, Opened> {
    /// Load the spec in `dir` for a write.
    pub fn open(
        repo: &Repo,
        dir: &Path,
        config: &'a Config,
        registry: &'a Registry,
        dry_run: bool,
    ) -> Result<Self, TxError> {
        let access = if dry_run {
            Access::DryRun
        } else {
            Access::Write(LockGuard::acquire(&repo.lock_path())?)
        };
        let shown = repo.relative(dir).to_owned();
        let loaded = match load(dir, &shown)? {
            Outcome::Loaded(l) => *l,
            Outcome::Unreadable(d) => return Err(TxError::Unreadable(d)),
        };
        if let Some(v) = loaded.newer_minor {
            return Err(TxError::NewerFormat(v));
        }
        let before = render(&loaded.spec)?;
        Ok(Transaction {
            base: Base {
                dir: dir.to_owned(),
                shown,
                config,
                registry,
                access,
                loaded,
                before,
            },
            state: Opened,
        })
    }

    /// The spec as loaded.
    pub fn spec(&self) -> &Spec {
        &self.base.loaded.spec
    }

    /// Apply a change in memory, then record a write (date, act, mode, author) on everything it touched.
    pub fn apply(
        self,
        writer: &Writer,
        change: impl FnOnce(&mut Spec) -> Result<Vec<Touch>, ChangeError>,
    ) -> Result<Transaction<'a, Changed>, TxError> {
        let mut spec = self.base.loaded.spec.clone();
        let touched = change(&mut spec)?;
        for t in touched {
            record(&mut spec, writer, &t)?;
        }
        Ok(Transaction {
            base: self.base,
            state: Changed { spec },
        })
    }
}

fn record(spec: &mut Spec, writer: &Writer, touch: &Touch) -> Result<(), TxError> {
    let (kind, area, target, act) = match touch {
        Touch::Item(id, act) => (Some(id.kind()), id.area().cloned(), id.to_string(), *act),
        Touch::Area(code, act) => (None, Some(code.clone()), format!("area {code}"), *act),
        Touch::Setup(act) => (None, None, "the spec setup".to_owned(), *act),
    };
    let area_setup = area
        .as_ref()
        .and_then(|a| spec.areas.get(a))
        .map(|e| &e.area.autonomy);
    let resolved = spec.file.autonomy.resolve(kind, area_setup);
    let mode = writer.mode.clone().unwrap_or(resolved.default);
    if let Some(rung) = mode.rung()
        && rung > resolved.ceiling
    {
        return Err(TxError::AboveCeiling {
            target,
            mode,
            ceiling: resolved.ceiling,
        });
    }
    let rec = WriteRecord {
        date: writer.date,
        act,
        mode,
        author: writer.author.clone(),
    };
    let writes = match touch {
        Touch::Item(id, _) => spec
            .core_mut(id)
            .map(|c| &mut c.writes)
            .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?,
        Touch::Area(code, _) => spec
            .areas
            .get_mut(code)
            .map(|e| &mut e.area.writes)
            .ok_or_else(|| ChangeError::NoSuchArea {
                code: code.clone(),
                help: "add it first".to_owned(),
            })?,
        Touch::Setup(_) => &mut spec.file.writes,
    };
    writes.push(rec);
    Ok(())
}

impl<'a> Transaction<'a, Changed> {
    /// The spec after the change.
    pub fn spec(&self) -> &Spec {
        &self.state.spec
    }

    /// Run the checks before and after; refuse if the change adds an error (by code and subject).
    pub fn check(self, today: Date) -> Result<Transaction<'a, Checked>, TxError> {
        let base = &self.base;
        let mut before_diags = base.loaded.diagnostics.clone();
        before_diags.extend(run_checks(&base.loaded.spec, base, today));
        let before: BTreeSet<(Code, Subject)> = errors(before_diags, base.config)
            .iter()
            .map(|l| l.diagnostic.key())
            .collect();
        let mut after_diags = base.loaded.diagnostics.clone();
        after_diags.extend(run_checks(&self.state.spec, base, today));
        let new: Vec<Leveled> = errors(after_diags, base.config)
            .into_iter()
            .filter(|l| !before.contains(&l.diagnostic.key()))
            .collect();
        if !new.is_empty() {
            return Err(TxError::Refused(new));
        }
        let after = render(&self.state.spec)?;
        let views = crate::view::sync(&self.base.dir, &self.state.spec)?;
        Ok(Transaction {
            base: self.base,
            state: Checked { after, views },
        })
    }
}

impl Transaction<'_, Checked> {
    /// The files that change: written (`Some`) or removed (`None`), relative to the spec directory.
    fn changes(&self) -> Vec<(PathBuf, Option<&[u8]>)> {
        let b = &self.base;
        let mut out = Vec::new();
        for (p, bytes) in &self.state.after {
            if b.before.get(p) != Some(bytes) && !b.loaded.unloaded.contains(p) {
                out.push((p.clone(), Some(bytes.as_slice())));
            }
        }
        for p in b.before.keys() {
            if !self.state.after.contains_key(p)
                && b.loaded.disk.contains_key(p)
                && !b.loaded.unloaded.contains(p)
            {
                out.push((p.clone(), None));
            }
        }
        out
    }

    /// The unified diff of every file the write changes, against the files on disk.
    pub fn diff(&self) -> String {
        let b = &self.base;
        self.changes()
            .into_iter()
            .map(|(p, new)| {
                let old = b
                    .loaded
                    .disk
                    .get(&p)
                    .map(|o| String::from_utf8_lossy(o).into_owned());
                let new = new.map(|n| String::from_utf8_lossy(n).into_owned());
                diff::unified(
                    &b.shown.join(&p).display().to_string(),
                    old.as_deref(),
                    new.as_deref(),
                )
            })
            .chain(self.state.views.iter().map(|v| {
                let text = |b: &Option<Vec<u8>>| {
                    b.as_ref().map(|b| String::from_utf8_lossy(b).into_owned())
                };
                diff::unified(
                    &b.shown.join(&v.path).display().to_string(),
                    text(&v.old).as_deref(),
                    text(&v.new).as_deref(),
                )
            }))
            .collect()
    }

    /// Write every changed file atomically (or, on a dry run, only report the diff).
    pub fn commit(self) -> Result<Written, TxError> {
        let diff = self.diff();
        let changes = self.changes();
        let files = changes
            .iter()
            .map(|(p, _)| p)
            .chain(self.state.views.iter().map(|v| &v.path))
            .map(|p| self.base.shown.join(p))
            .collect();
        if let Access::Write(_) = &self.base.access {
            for (p, bytes) in changes {
                let path = self.base.dir.join(&p);
                match bytes {
                    Some(b) => atomic::write_atomic(&path, b)?,
                    None => atomic::remove(&path)?,
                }
            }
            for v in &self.state.views {
                let path = self.base.dir.join(&v.path);
                match &v.new {
                    Some(b) => atomic::write_atomic(&path, b)?,
                    None => atomic::remove(&path)?,
                }
            }
        }
        Ok(Written { files, diff })
    }
}
