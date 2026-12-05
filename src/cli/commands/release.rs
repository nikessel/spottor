//! `spottor release VERSION`: record a release, after the release check, and start the review of
//! the items it ships that are not locked; `release plan|unplan VERSION`; `release answer CHK-NNN`.

use std::collections::{BTreeMap, BTreeSet};

use semver::Version;

use super::super::env::Run;
use super::super::{CliError, Env, OutputFormat};
use super::apply::{Done, refuse, transact};
use crate::cli::output::{stderrln, stdout, stdoutln};
use crate::diag::Registry;
use crate::model::Spec;
use crate::model::history::{Answer, Author, Mode, WriteAct};
use crate::model::id::{CheckInId, ItemId};
use crate::model::kinds::{CheckInOf, LockIn, ReleaseVerdict, Risk};
use crate::model::lifecycle::Lifecycle;
use crate::model::lock::{self, Lock, LockedBy};
use crate::model::policy::{ReleaseReviewer, reaching};
use crate::rel::{Refusal, ShipError, Shipped};
use crate::write::{ChangeError, Touch, Transaction};

/// `spottor release`.
#[derive(Debug, clap::Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct ReleaseArgs {
    /// Plan, unplan, or answer a review.
    #[command(subcommand)]
    pub action: Option<ReleaseAction>,
    /// The version to record: the next patch, minor or major release of the last one recorded
    /// (the first takes any version). With --dry-run, only the release check runs.
    #[arg(value_name = "VERSION")]
    pub version: Option<Version>,
}

/// What `release` does besides recording one.
#[derive(Debug, clap::Subcommand)]
pub enum ReleaseAction {
    /// Plan a release: the next patch, minor or major of the last one recorded. Several may be
    /// planned at once; a change to a locked item goes in the smallest that can carry it.
    Plan {
        /// The version.
        version: Version,
    },
    /// Drop a planned release from the plan.
    Unplan {
        /// The version.
        version: Version,
    },
    /// Answer the review a release started: lock items, leave them unlocked, or correct a
    /// rating or a risk.
    Answer(AnswerArgs),
}

/// `release answer`.
#[derive(Debug, clap::Args)]
pub struct AnswerArgs {
    /// The review, a check-in the release started (`CHK-NNN`).
    #[arg(value_name = "CHECK-IN", value_parser = check_in_of)]
    pub review: CheckInId,
    /// An item users rely on as it shipped: locked from this release on.
    #[arg(long, value_name = "ID", value_parser = item_of)]
    pub locked: Vec<ItemId>,
    /// An item left unlocked.
    #[arg(long, value_name = "ID", value_parser = item_of)]
    pub unlocked: Vec<ItemId>,
    /// Correct the lock-in rating or the risk of an item answered in this write, as
    /// `ID=major` or `ID=high`; a lower risk loosens a limit.
    #[arg(long, value_name = "ID=RATING|RISK", value_parser = rerate_of)]
    pub rerate: Vec<(ItemId, Rerate)>,
    /// Answer every item not answered yet and not named: `locked` or `unlocked`. With nothing
    /// else, `--rest unlocked` settles the review in one write that changes nothing.
    #[arg(long, value_name = "ANSWER", value_enum)]
    pub rest: Option<Rest>,
}

/// The answer `--rest` gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Rest {
    /// Locked from this release on.
    Locked,
    /// Left unlocked.
    Unlocked,
}

/// A corrected rating or risk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rerate {
    /// A lock-in rating.
    LockIn(LockIn),
    /// A risk.
    Risk(Risk),
}

fn check_in_of(s: &str) -> Result<CheckInId, String> {
    CheckInId::parse(s).map_err(|e| e.to_string())
}

fn item_of(s: &str) -> Result<ItemId, String> {
    ItemId::parse(s).map_err(|e| e.to_string())
}

fn rerate_of(s: &str) -> Result<(ItemId, Rerate), String> {
    let (id, value) = s
        .split_once('=')
        .ok_or_else(|| format!("`{s}` is not ID=RATING or ID=RISK, as CORE-D001=major"))?;
    let id = item_of(id.trim())?;
    let value = value.trim();
    let r = <LockIn as clap::ValueEnum>::from_str(value, false)
        .map(Rerate::LockIn)
        .or_else(|_| <Risk as clap::ValueEnum>::from_str(value, false).map(Rerate::Risk))
        .map_err(|_| {
            format!(
                "`{value}` is no lock-in rating (patch, minor, major, never) and no risk (low, medium, high, critical)"
            )
        })?;
    Ok((id, r))
}

/// Run `release`.
///
/// # Errors
///
/// Fails with `CliError::Usage` when neither a version nor an action is named, and as
/// `apply::transact` does otherwise. The change refuses a plan that is not the next release or is
/// planned already, an unplan of what is not planned, and an answer that does not fit the review
/// (an item it does not ask about, one answered already or named twice, an owner's answer given
/// by someone else). A release the release check refuses gives exit code 1 instead.
pub fn run(env: &Env, args: ReleaseArgs) -> Result<u8, CliError> {
    match (args.action, args.version) {
        (Some(ReleaseAction::Plan { version }), _) => plan(env, version),
        (Some(ReleaseAction::Unplan { version }), _) => unplan(env, version),
        (Some(ReleaseAction::Answer(a)), _) => answer(env, a),
        (None, Some(version)) => record(env, &version),
        (None, None) => Err(CliError::Usage(
            "name a VERSION to record, or plan, unplan or answer".to_owned(),
        )),
    }
}

/// Record a release: refuse it where the release check does, else ship it.
fn record(env: &Env, version: &Version) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let registry = Registry::standard();
    let writer = env.writer(&repo)?;
    let base = super::super::git::Git::of(&repo, "release")
        .ok()
        .and_then(|g| g.find_commit("HEAD").ok().flatten())
        .map(|c| c.0);
    let tx = Transaction::open(
        &repo,
        &dir,
        &config,
        &registry,
        env.run == Run::DryRun,
        env.now,
    )?;
    if let Err(refused) = crate::rel::check(tx.spec(), version) {
        print_refused(env.format, version, &refused)?;
        return Ok(1);
    }
    let mut shipped = None;
    let changed = tx.apply(&writer, |spec| {
        let s = crate::rel::ship(spec, version, env.today, base.clone()).map_err(|e| match e {
            ShipError::Refused(r) => refuse(words(&r)),
            ShipError::Numbers(n) => ChangeError::NumbersUnknown(n),
        })?;
        let touched = s.touched.clone();
        shipped = Some(s);
        Ok(touched)
    })?;
    let written = changed.check(env.today)?.commit()?;
    let Some(s) = shipped else {
        return Ok(0);
    };
    super::super::output::print_notes(&written.notes)?;
    let dry = env.run == Run::DryRun;
    match env.format {
        OutputFormat::Json => {
            let v = serde_json::json!({
                "released": version.to_string(),
                "kind": s.kind.map_or("first", |k| k.as_str()),
                "base": base,
                "review": s.review.map(|(id, _)| id.to_string()),
                "items": s.review.map_or(0, |(_, n)| n),
                "shipped": s.shipped.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "dropped": s.dropped.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "dry_run": dry,
            });
            stdoutln!("{v}")?;
        }
        OutputFormat::Human => {
            if dry {
                stdout!("{}", written.diff)?;
            }
            stdoutln!("{}", said(version, &s, dry))?;
            if !dry {
                for f in written.files {
                    stdoutln!("  wrote {}", f.display())?;
                }
            }
        }
    }
    Ok(0)
}

/// The line that says what a release did.
fn said(version: &Version, s: &Shipped, dry: bool) -> String {
    let kind = s
        .kind
        .map_or("the first release".to_owned(), |k| k.to_string());
    let verb = if dry { "would record" } else { "released" };
    let review = match s.review {
        Some((id, n)) => format!("review {id} asks about {n} items"),
        None => "no item is left to review".to_owned(),
    };
    let mut out = format!("{verb} {version} ({kind}); {review}");
    if !s.shipped.is_empty() {
        let ids: Vec<String> = s.shipped.iter().map(ToString::to_string).collect();
        out.push_str(&format!("; shipped changes to locked {}", ids.join(", ")));
    }
    if !s.dropped.is_empty() {
        let v: Vec<String> = s.dropped.iter().map(ToString::to_string).collect();
        out.push_str(&format!("; no longer planned: {}", v.join(", ")));
    }
    out
}

fn words(refused: &[Refusal]) -> String {
    refused
        .iter()
        .map(|r| match &r.item {
            Some(i) => format!("{i}: {}", r.why),
            None => r.why.clone(),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Print why a release was refused: one JSON object, or a line for each reason.
fn print_refused(
    format: OutputFormat,
    version: &Version,
    refused: &[Refusal],
) -> Result<(), CliError> {
    match format {
        OutputFormat::Json => {
            let v = serde_json::json!({"version": version.to_string(), "refused": refused});
            stdoutln!("{v}")?;
        }
        OutputFormat::Human => {
            stderrln!("error: release {version} is refused:")?;
            for r in refused {
                match &r.item {
                    Some(i) => stderrln!("  {i}: {}", r.why)?,
                    None => stderrln!("  {}", r.why)?,
                }
            }
        }
    }
    Ok(())
}

fn plan(env: &Env, version: Version) -> Result<u8, CliError> {
    transact(env, |spec| {
        let releases = &mut spec.file.releases;
        let Some(last) = releases.last() else {
            return Err(refuse(
                "no release is recorded yet: record the version the product is at with `spottor release VERSION` first",
            ));
        };
        let Some(kind) = releases.kind_of(&version) else {
            return Err(refuse(format!(
                "{version} is not the next patch, minor or major release of {}",
                last.version
            )));
        };
        if !releases.planned.insert(version.clone()) {
            return Err(refuse(format!("{version} is planned already")));
        }
        Ok(Done {
            touched: vec![Touch::Setup(WriteAct::Setup)],
            said: format!("planned release {version} ({kind})"),
        })
    })
}

fn unplan(env: &Env, version: Version) -> Result<u8, CliError> {
    transact(env, |spec| {
        if !spec.file.releases.planned.remove(&version) {
            return Err(refuse(format!("{version} is not planned")));
        }
        Ok(Done {
            touched: vec![Touch::Setup(WriteAct::Setup)],
            said: format!("unplanned release {version}"),
        })
    })
}

/// Whether a write records the owner's own answer: a person writing, or an agent at a mode the
/// owner answered (not `autonomous`, not `delegated`).
fn owner_answers(author: &Author, mode: Option<&Mode>) -> bool {
    match author {
        Author::Person { .. } => true,
        Author::Agent { .. } => matches!(
            mode,
            Some(Mode::Seen { answer, .. }) if *answer != Answer::Delegated
        ),
    }
}

fn answer(env: &Env, a: AnswerArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let writer = env.writer(&repo)?;
    let by_owner = owner_answers(&writer.author, writer.mode.as_ref());
    let today = env.today;
    transact(env, |spec| answer_in(spec, &a, by_owner, today))
}

/// Record the answers of `a` in the review it names.
fn answer_in(
    spec: &mut Spec,
    a: &AnswerArgs,
    by_owner: bool,
    today: jiff::civil::Date,
) -> Result<Done, ChangeError> {
    let chk = a.review;
    let c = spec
        .check_ins
        .get(&chk)
        .ok_or(ChangeError::NoSuchItem(ItemId::CheckIn(chk)))?;
    if c.core.status.is_retired() {
        return Err(refuse(format!("{chk} is retired")));
    }
    let CheckInOf::Release(review) = &c.of else {
        return Err(refuse(format!(
            "{chk} records an understanding, not the review of a release"
        )));
    };
    let version = review.version.clone();
    let covers = c.covers.clone();
    let answered: BTreeSet<ItemId> = review.verdicts.keys().cloned().collect();
    let mut verdicts: BTreeMap<ItemId, ReleaseVerdict> = BTreeMap::new();
    let named = a
        .locked
        .iter()
        .map(|id| (id, true))
        .chain(a.unlocked.iter().map(|id| (id, false)));
    for (id, locked) in named {
        if !covers.contains_key(id) {
            return Err(refuse(format!("{chk} does not ask about {id}")));
        }
        if answered.contains(id) {
            return Err(refuse(format!("{id} is answered in {chk} already")));
        }
        let held = matches!(lock::of(spec, id), Some((_, Some(_))));
        if !locked && held {
            return Err(refuse(format!(
                "{id} was locked since the release; take its lock off with `amend item {id} --unlocked WHY` instead"
            )));
        }
        let v = ReleaseVerdict {
            locked,
            lock_in: None,
            risk: None,
        };
        if verdicts.insert(id.clone(), v).is_some() {
            return Err(refuse(format!("{id} is named twice")));
        }
    }
    if let Some(rest) = a.rest {
        for id in covers.keys() {
            if answered.contains(id) || verdicts.contains_key(id) {
                continue;
            }
            // An item locked since the release stays locked, whatever the rest is.
            let held = matches!(lock::of(spec, id), Some((_, Some(_))));
            let v = ReleaseVerdict {
                locked: rest == Rest::Locked || held,
                lock_in: None,
                risk: None,
            };
            verdicts.insert(id.clone(), v);
        }
    }
    if verdicts.is_empty() {
        return Err(refuse(format!(
            "name the answers with --locked ID, --unlocked ID or --rest locked|unlocked; {chk} has no item left to answer"
        )));
    }
    for (id, r) in &a.rerate {
        let v = verdicts.get_mut(id).ok_or_else(|| {
            refuse(format!(
                "{id} is not answered in this write: name it with --locked or --unlocked to rerate it"
            ))
        })?;
        match r {
            Rerate::LockIn(l) => v.lock_in = Some(*l),
            Rerate::Risk(_) if !matches!(id, ItemId::Requirement(_)) => {
                return Err(refuse(format!(
                    "{id} has no risk of its own; a decision takes its area's"
                )));
            }
            Rerate::Risk(k) => v.risk = Some(*k),
        }
    }
    if !by_owner {
        let owners: Vec<String> = verdicts
            .keys()
            .filter(|id| reaching(spec, id).release_reviewer() == ReleaseReviewer::Owner)
            .map(ToString::to_string)
            .collect();
        if !owners.is_empty() {
            return Err(refuse(format!(
                "the policy of {} asks the owner to answer its release review; record the owner's answer at the mode they answered",
                owners.join(", ")
            )));
        }
    }
    let mut touched = Vec::new();
    let mut locked = 0;
    for (id, v) in &verdicts {
        if v.locked
            && matches!(lock::of(spec, id), Some((_, None)))
            && let Some(at) = covers.get(id)
            && let Some(slot) = lock::slot(spec, id)
        {
            *slot = Some(Lock {
                revision: at.clone(),
                by: LockedBy::At(version.clone()),
            });
            touched.push(Touch::Item(id.clone(), WriteAct::Locked));
            locked += 1;
        }
        let mut amended = false;
        if let Some(l) = v.lock_in {
            let rating = match id {
                ItemId::Decision(d) => spec.decisions.get_mut(d).map(|d| &mut d.lock_in),
                ItemId::Requirement(r) => spec.requirements.get_mut(r).map(|r| &mut r.lock_in),
                _ => None,
            };
            if let Some(rating) = rating {
                amended |= *rating != l;
                *rating = l;
            }
        }
        if let (Some(k), ItemId::Requirement(r)) = (v.risk, id)
            && let Some(req) = spec.requirements.get_mut(r)
        {
            amended |= req.risk != k;
            req.risk = k;
        }
        if amended {
            touched.push(Touch::Item(id.clone(), WriteAct::Amended));
        }
    }
    let n = verdicts.len();
    let c = spec
        .check_ins
        .get_mut(&chk)
        .ok_or(ChangeError::NoSuchItem(ItemId::CheckIn(chk)))?;
    if let CheckInOf::Release(review) = &mut c.of {
        review.verdicts.extend(verdicts);
    }
    touched.push(Touch::Item(ItemId::CheckIn(chk), WriteAct::Amended));
    let done = match &c.of {
        CheckInOf::Release(r) => c.covers.keys().all(|id| r.verdicts.contains_key(id)),
        CheckInOf::Understanding(_) => false,
    };
    let mut said = format!("answered {n} items of {chk}, {locked} locked");
    if done {
        c.core.status = Lifecycle::Active { since: today };
        touched.push(Touch::Item(ItemId::CheckIn(chk), WriteAct::Status));
        said.push_str("; the review is answered");
    } else {
        let left = c.covers.len()
            - match &c.of {
                CheckInOf::Release(r) => r.verdicts.len(),
                CheckInOf::Understanding(_) => 0,
            };
        said.push_str(&format!("; {left} left to answer"));
    }
    Ok(Done { touched, said })
}
