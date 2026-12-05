//! The write transaction: load, change in memory, check, refuse a new error, write atomically
//! under the lock with a write record on each item touched. Typestate keeps the order.

pub mod diff;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use jiff::civil::Date;

use crate::diag::{Code, Ctx, Diagnostic, Level, Leveled, Registry, Subject};
use crate::model::Spec;
use crate::model::history::{Author, Mode, Rung, WorkMode, WriteAct, WriteRecord};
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
    /// The next id of a kind is unknown.
    #[error(transparent)]
    NumbersUnknown(#[from] crate::model::spec::NumbersUnknown),
    /// Anything else the change refuses, as the type of the module that refuses it.
    #[error(transparent)]
    Refused(Box<dyn std::error::Error + Send + Sync>),
}

/// Why a write refuses its change as a whole.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WriteRefusal {
    /// `--release` names a release, and the write changes no locked item.
    #[error("--release {0} aims a change to a locked item, and this write changes none")]
    AimsNothing(semver::Version),
}

impl ChangeError {
    /// A refusal, typed by the module that refuses.
    pub fn refused(e: impl std::error::Error + Send + Sync + 'static) -> ChangeError {
        ChangeError::Refused(Box::new(e))
    }
}

/// Who writes, and at which mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Writer {
    /// The date of the write.
    pub date: Date,
    /// The mode named on the command line; `None` records `autonomous`.
    pub mode: Option<Mode>,
    /// The author.
    pub author: Author,
    /// Whether the write may loosen a limit on the agent (`--loosen`).
    pub loosen: bool,
    /// Why, recorded on each write whose act names its reason (an item locked or unlocked).
    pub why: Option<crate::model::text::NonEmptyText>,
    /// The planned release a change to a locked item is aimed at (`--release`); none, the
    /// smallest planned release that can carry it.
    pub release: Option<semver::Version>,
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
    /// The spec is in a newer format within the caret range; writing would drop what this build
    /// does not know.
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
    /// A write that loosens a limit on the agent, without `--loosen`.
    #[error(
        "this write loosens a limit on the agent: {}; check with the owner first, then pass --loosen",
        .0.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
    )]
    Loosens(Vec<crate::auto::loosen::Loosening>),
    /// A write naming the mode of an old record.
    #[error(
        "the write to {target} names {mode}, the mode of an old record; name its own mode with --mode"
    )]
    OldMode {
        /// What was written.
        target: String,
        /// The mode.
        mode: Mode,
    },
    /// Automation refused the write (the activity it needs, the current spec).
    #[error(transparent)]
    Auto(#[from] crate::auto::AutoError),
    /// The change adds errors that were not there before.
    #[error("the change adds {} error(s); nothing was written", .0.len())]
    Refused(Vec<Leveled>),
    /// The change would write to a file that did not load.
    #[error(
        "the change writes to {}, which does not read; fix it by hand first (`spottor check` says why); nothing was written",
        .0.display()
    )]
    Unloaded(PathBuf),
    /// Rendering failed.
    #[error(transparent)]
    Render(#[from] CanonicalError),
    /// Writing failed.
    #[error(transparent)]
    Write(#[from] WriteError),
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
    repo: Repo,
    dir: PathBuf,
    shown: PathBuf,
    config: &'a Config,
    registry: &'a Registry,
    access: Access,
    loaded: Loaded,
    before: BTreeMap<PathBuf, Vec<u8>>,
    auto: crate::auto::TxState,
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
    /// Warnings and notes for the author, one line each (no owner active, a check-in due).
    pub notes: Vec<String>,
}

/// Levelled errors of a spec: load diagnostics plus the registry, at deny level, as the
/// configuration and the risk policies of `spec` level them. A due item or a due context is left
/// out even where the configuration makes it an error: a change makes its citers due by design,
/// and the review that follows clears them.
fn errors(diags: Vec<Diagnostic>, config: &Config, spec: &Spec) -> Vec<Leveled> {
    crate::auto::policy::leveled(&config.lints, Some(spec), diags)
        .into_iter()
        .filter(|l| {
            l.level == Level::Deny
                && !matches!(l.diagnostic.code, Code::DueForReview | Code::ContextDue)
        })
        .collect()
}

fn run_checks(spec: &Spec, base: &Base<'_>, today: Date) -> Vec<Diagnostic> {
    let ctx = Ctx {
        today,
        spec_dir: &base.shown,
        config: base.config,
        repo: &base.repo,
    };
    base.registry.run(spec, &ctx)
}

impl<'a> Transaction<'a, Opened> {
    /// Load the spec in `dir` for a write that happens at `now` (for the activity log).
    ///
    /// # Errors
    ///
    /// Fails with `TxError::Lock` when the lock is held or stale (not on a dry run),
    /// `TxError::Load` or `TxError::Unreadable` when the spec cannot be read,
    /// `TxError::NewerFormat` when it is in a newer format this build would drop parts of,
    /// `TxError::Render` when it cannot be rendered, and `TxError::Auto` when automation refuses a
    /// write to this spec.
    pub fn open(
        repo: &Repo,
        dir: &Path,
        config: &'a Config,
        registry: &'a Registry,
        dry_run: bool,
        now: jiff::Timestamp,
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
        if let Some(v) = loaded.newer_in_range {
            return Err(TxError::NewerFormat(v));
        }
        let before = render(&loaded.spec)?;
        let auto = crate::auto::TxState::open(repo, dir, config, now)?;
        Ok(Transaction {
            base: Base {
                repo: repo.clone(),
                dir: dir.to_owned(),
                shown,
                config,
                registry,
                access,
                loaded,
                before,
                auto,
            },
            state: Opened,
        })
    }

    /// The spec as loaded.
    pub fn spec(&self) -> &Spec {
        &self.base.loaded.spec
    }

    /// Apply a change in memory, then record a write (date, act, mode, author) on everything it
    /// touched. A change that loosens a limit on the agent is refused unless the writer may
    /// loosen; then each limit loosened gets a write of its own, with the act `loosened`.
    ///
    /// # Errors
    ///
    /// Fails with `TxError::Change` when the change refuses (or `--release` aims at no locked item,
    /// or at a release that cannot take the change), `TxError::Loosens` when it loosens a limit
    /// without `--loosen`, `TxError::AboveCeiling` or `TxError::OldMode` when the mode of a write
    /// is above its ceiling or that of an old record, and `TxError::Auto` when automation refuses
    /// it.
    pub fn apply(
        mut self,
        writer: &Writer,
        change: impl FnOnce(&mut Spec) -> Result<Vec<Touch>, ChangeError>,
    ) -> Result<Transaction<'a, Changed>, TxError> {
        let before = &self.base.loaded.spec;
        let mut spec = before.clone();
        let mut touched = change(&mut spec)?;
        let needed = crate::model::setup::format_needed(&spec);
        if spec.file.format.version < needed {
            spec.file.format.version = needed;
        }
        let loosened = crate::auto::loosen::loosenings(before, &spec);
        if !loosened.is_empty() && !writer.loosen {
            return Err(TxError::Loosens(loosened));
        }
        // Doing an act ends the deferral of it that came back.
        crate::review::change::clear_acted(&mut spec, &touched, writer.date);
        for l in &loosened {
            if !touched.contains(&l.touch) {
                touched.push(l.touch.clone());
            }
        }
        let mut modes = Vec::new();
        let mut departures = Departures::new();
        let mut aimed = 0;
        for t in touched {
            // A write or review of an item's text records the revision of each term it uses.
            if let Touch::Item(id, WriteAct::Created | WriteAct::Amended | WriteAct::Reviewed) = &t
            {
                crate::lang::record_terms(&mut spec, id);
            }
            let free = crate::auto::loosen::only_tightens(before, &spec, &t, &loosened);
            modes.push(record(
                before,
                &mut spec,
                writer,
                &t,
                free,
                &mut departures,
                &mut aimed,
            )?);
        }
        if let Some(v) = &writer.release
            && aimed == 0
        {
            return Err(ChangeError::refused(WriteRefusal::AimsNothing(v.clone())).into());
        }
        for ((scope, work, mode), targets) in departures {
            self.base.auto.note(format!(
                "note: the setup asks for work at {work} in {scope}; this write to {} is {mode}, above it",
                targets.join(", ")
            ));
        }
        self.base.auto.applied(before, &modes, &writer.author)?;
        Ok(Transaction {
            base: self.base,
            state: Changed { spec },
        })
    }
}

/// The writes above the working mode of their scope, by scope, working mode and mode: the
/// targets of each, so that one note covers a write that touches many items alike.
type Departures = BTreeMap<(String, WorkMode, String), Vec<String>>;

/// Record the write on what `touch` names. The write is held to the ceiling of the spec before
/// the change (a write may not lift itself over its own ceiling, nor be stopped by the ceiling it
/// lowers; a new area is held to the spec's), but a new item to that of the spec after, which
/// holds its area and its risk; a write that only tightens limits (`free`) is held to none. A
/// write above the working mode of its scope is kept in `departures`, for a note: the working
/// mode is what the owner asks for, not a limit.
fn record(
    before: &Spec,
    spec: &mut Spec,
    writer: &Writer,
    touch: &Touch,
    free: bool,
    departures: &mut Departures,
    aimed: &mut usize,
) -> Result<Mode, TxError> {
    let (target, act) = match touch {
        Touch::Item(id, act) => (id.to_string(), *act),
        Touch::Area(code, act) => (format!("area {code}"), *act),
        Touch::Setup(act) => ("the spec setup".to_owned(), *act),
    };
    let basis = match touch {
        Touch::Item(id, _) if before.item(id).is_none() => &*spec,
        _ => before,
    };
    let limits = crate::auto::ceiling::limits(basis, touch);
    let mode = limits.mode_of(writer.mode.as_ref());
    if !mode.is_new() {
        return Err(TxError::OldMode { target, mode });
    }
    if !free && limits.is_above(&mode) {
        return Err(TxError::AboveCeiling {
            target,
            mode,
            ceiling: limits.resolved.ceiling,
        });
    }
    // A loosening is noted with the write's own act, and a write that only tightens departs
    // from nothing the owner asked.
    if !free
        && act != WriteAct::Loosened
        && let Some(work) = limits.work_below(&mode)
    {
        let scope = crate::auto::ceiling::Scope::of(touch).to_string();
        departures
            .entry((scope, work, mode.to_string()))
            .or_default()
            .push(target.clone());
    }
    let release = match touch {
        Touch::Item(id, _) => aim(before, spec, id, writer.release.as_ref())?,
        _ => None,
    };
    *aimed += usize::from(release.is_some());
    let rec = WriteRecord {
        date: writer.date,
        act,
        mode: mode.clone(),
        author: writer.author.clone(),
        why: matches!(act, WriteAct::Locked | WriteAct::Unlocked)
            .then(|| writer.why.clone())
            .flatten(),
        release,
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
    Ok(mode)
}

/// The planned release a write that changes a locked item aims the change at: the one `named`
/// (refused where it is not planned or cannot carry the item's rating), else the one the item's
/// change goes in already. `None` where the write changes no locked item, or no planned release
/// can carry it (which the check reports).
fn aim(
    before: &Spec,
    after: &Spec,
    id: &ItemId,
    named: Option<&semver::Version>,
) -> Result<Option<semver::Version>, ChangeError> {
    let Some((rating, Some(_))) = crate::model::lock::of(after, id) else {
        return Ok(None);
    };
    let (Some(was), Some(now)) = (before.item(id), after.item(id)) else {
        return Ok(None);
    };
    let retired = |i: crate::model::spec::ItemRef<'_>| i.core().status.is_retired();
    if was.revision() == now.revision() && retired(was) == retired(now) {
        return Ok(None);
    }
    match named {
        Some(v) => match crate::rel::aim_refused(after, id, rating, v) {
            Some(why) => Err(ChangeError::refused(why)),
            None => Ok(Some(v.clone())),
        },
        None => Ok(crate::rel::aim(after, id, rating)),
    }
}

impl<'a> Transaction<'a, Changed> {
    /// The spec after the change.
    pub fn spec(&self) -> &Spec {
        &self.state.spec
    }

    /// Run the checks before and after; refuse if the change adds an error (by code and subject:
    /// a second error with the code and subject of one there before is added too).
    ///
    /// # Errors
    ///
    /// Fails with `TxError::Refused` when the change adds an error, `TxError::Render` when the spec
    /// cannot be rendered, and `TxError::Unloaded` when the change would alter a file that did not
    /// load.
    pub fn check(mut self, today: Date) -> Result<Transaction<'a, Checked>, TxError> {
        let base = &self.base;
        // The errors before are counted under the limits after: an error that only a policy or a
        // risk set by this write makes (a tightening) is not new, since tightening is always taken.
        let baseline = under_limits_of(&base.loaded.spec, &self.state.spec);
        let mut before_diags = base.loaded.diagnostics.clone();
        before_diags.extend(run_checks(&baseline, base, today));
        let mut before: BTreeMap<(Code, Subject), usize> = BTreeMap::new();
        for l in errors(before_diags, base.config, &baseline) {
            *before
                .entry(moved_with(l.diagnostic.key(), &self.state.spec))
                .or_default() += 1;
        }
        let mut after_diags = base.loaded.diagnostics.clone();
        after_diags.extend(run_checks(&self.state.spec, base, today));
        let mut new: Vec<Leveled> = Vec::new();
        for l in errors(after_diags, base.config, &self.state.spec) {
            match before.get_mut(&l.diagnostic.key()) {
                Some(left) if *left > 0 => *left -= 1,
                _ => new.push(l),
            }
        }
        if !new.is_empty() {
            return Err(TxError::Refused(new));
        }
        let after = render(&self.state.spec)?;
        // A file that did not load is never written: refuse a change that would alter it.
        if let Some(p) = base
            .loaded
            .unloaded
            .iter()
            .find(|p| base.before.get(*p) != after.get(*p))
        {
            return Err(TxError::Unloaded(base.shown.join(p)));
        }
        self.base.auto.checked(&self.state.spec);
        Ok(Transaction {
            base: self.base,
            state: Checked { after },
        })
    }
}

/// The spec before a change, under the risk policies and the risks of the spec after it: the
/// baseline its errors are counted against, so that a write that sets a policy or raises a risk
/// adds no error by that alone.
fn under_limits_of(before: &Spec, after: &Spec) -> Spec {
    let mut spec = before.clone();
    spec.file.policies = after.file.policies.clone();
    for (code, entry) in &mut spec.areas {
        if let Some(a) = after.areas.get(code) {
            entry.area.risk = a.area.risk;
        }
    }
    for (id, req) in &mut spec.requirements {
        if let Some(a) = after.requirements.get(id) {
            req.risk = a.risk;
        }
    }
    spec
}

/// An error about an item that moved is the same error under the item's new id.
fn moved_with((code, subject): (Code, Subject), after: &Spec) -> (Code, Subject) {
    match subject {
        Subject::Item(id) => match after.resolve(&id) {
            crate::model::spec::Resolution::Moved(now) => (code, Subject::Item(now)),
            _ => (code, Subject::Item(id)),
        },
        other => (code, other),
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
            .collect()
    }

    /// Write every changed file atomically (or, on a dry run, only report the diff).
    ///
    /// # Errors
    ///
    /// Fails with `TxError::Write` when a file cannot be written or removed; the files written
    /// before it stay written.
    pub fn commit(self) -> Result<Written, TxError> {
        let diff = self.diff();
        let changes = self.changes();
        let files = changes
            .iter()
            .map(|(p, _)| self.base.shown.join(p))
            .collect();
        let notes = if let Access::Write(_) = &self.base.access {
            for (p, bytes) in changes {
                let path = self.base.dir.join(&p);
                match bytes {
                    Some(b) => atomic::write_atomic(&path, b)?,
                    None => atomic::remove(&path)?,
                }
            }
            self.base.auto.committed()
        } else {
            self.base.auto.notes()
        };
        Ok(Written { files, diff, notes })
    }
}
