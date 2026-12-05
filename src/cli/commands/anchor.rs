//! `anchor <REQ>`: anchor a requirement to what implements it and what enforces it, remove an
//! anchor, record the current content of its anchors as reviewed, or say what of it is not built
//! yet; `anchor <WONT-nnn/gN>` does the same for what enforces a guard of a non-goal; and the fix
//! `check --fix` makes for anchors that moved.

use std::path::Path;

use super::super::env::Run;
use super::super::{CliError, Env};
use super::apply::current_of;
use crate::anchor::drift::{Status, status};
use crate::anchor::resolve::{ResolveError, Resolver, Selected, Selection};
use crate::anchor::selector::{SelectorError, Target, rebase};
use crate::anchor::{AnchorError, EnforcerRefusal, resolver};
use crate::auto::code_mode::{CodeModeArg, Recorded, hold_to_ceilings, record_code};
use crate::cli::output::{stderrln, stdout, stdoutln};
use crate::diag::Registry;
use crate::model::history::WriteAct;
use crate::model::id::{ItemId, NonGoalId};
use crate::model::kinds::{
    Anchors, ContentHash, Enforcer, EnforcerAnchor, EnforcerClass, Role, Selector,
};
use crate::model::spec::Holder;
use crate::parse::PartKind;
use crate::store::{Config, Repo};
use crate::write::{ChangeError, Touch, Transaction};

/// Arguments of `anchor`.
#[derive(Debug, clap::Args)]
pub struct AnchorArgs {
    /// The requirement, or a guard of a non-goal as `WONT-nnn/gN` (N its place, from 1), which
    /// holds enforcer anchors only.
    pub id: String,
    /// Anchor what implements it. A selector, its path read from the current directory: `DIR/`,
    /// `FILE`, `FILE:FIRST-LAST`, `FILE#heading`, `FILE::path::to::part` (a Rust symbol:
    /// `src/a.rs::Type::method`, `src/a.rs::<Type as Trait>::f`).
    #[arg(long = "impl", value_name = "SELECTOR")]
    pub implementation: Vec<String>,
    /// Anchor what enforces it: `CLASS:SELECTOR`, CLASS one of construction, analysis, test,
    /// inspection. `lint:NAME` selects a lint in the root `Cargo.toml` (`analysis:lint:clippy::unwrap_used`);
    /// `FILE::lints::LIB::NAME` a lint of a dylint library, set in the crate root `FILE`
    /// (`analysis:src/main.rs::lints::dev_lints::string_error`).
    #[arg(long, value_name = "CLASS:SELECTOR")]
    pub enforcer: Vec<String>,
    /// Why no stronger class can enforce it, when an enforcer's class is new to the requirement.
    #[arg(long, value_name = "REASON")]
    pub why: Option<String>,
    /// Remove an anchor, by its selector.
    #[arg(long, value_name = "SELECTOR")]
    pub remove: Vec<String>,
    /// Record the current content of every anchor of the requirement as reviewed.
    #[arg(long)]
    pub review: bool,
    /// Mark the requirement as built in part: say what of its statement the anchored code does not
    /// do yet. It needs an implementation anchor.
    #[arg(long, value_name = "TEXT", conflicts_with = "built")]
    pub unbuilt: Option<String>,
    /// Clear the note of what is not built: the anchored code does all the statement says.
    #[arg(long)]
    pub built: bool,
    /// The mode the anchored code was written at.
    #[command(flatten)]
    pub code: CodeModeArg,
}

/// A selector as a user writes it, relative to the root: `lint:NAME` names a lint of the root
/// manifest, and a path is read from `here`, where the run is (relative to the root).
fn typed(here: &str, written: &str) -> Result<String, SelectorError> {
    match written.strip_prefix("lint:") {
        Some(lint) => Ok(format!("Cargo.toml::lints::{lint}")),
        None => rebase(written, here),
    }
}

/// A selector as a user writes it in `here`, in canonical form.
///
/// # Errors
///
/// Fails with `AnchorError::Selector` when the selector does not parse or leads out of the
/// repository, with `AnchorError::Content` when git cannot say whether its path is a file or a
/// directory, and with `AnchorError::Resolve` when a part it names cannot be found.
pub fn user_target(res: &Resolver<'_>, here: &str, written: &str) -> Result<Target, AnchorError> {
    let t = match Target::parse(&typed(here, written)?)? {
        Target::File(p) if !res.wt.is_file(p.as_str())? && res.wt.is_dir(p.as_str())? => {
            Target::Dir(p)
        }
        t => t,
    };
    Ok(res.canonical(&t)?)
}

/// Why the anchor command refuses a change.
#[derive(Debug, thiserror::Error)]
pub(crate) enum AnchorRefusal {
    /// A weaker enforcer with no `--why`.
    #[error(
        "the requirement has no {0} enforcer yet, and a {0} enforcer is weaker than construction: say why no stronger class can enforce it with --why"
    )]
    NoWhy(EnforcerClass),
    /// A guard past the last of the non-goal's guards.
    #[error("{0} has {1} guards, so no guard {2}")]
    NoGuard(NonGoalId, usize, Holder),
    /// A selector to remove that the holder does not name.
    #[error("{0} has no anchor {1}")]
    NoAnchor(Holder, String),
    /// A selector the holder names in that role already.
    #[error("{0} is already anchored to {1}; record its content with --review")]
    Anchored(Holder, Selector),
    /// `--built` on a requirement not built in part.
    #[error("{0} is not marked as built in part; nothing to clear")]
    NotBuiltInPart(Holder),
    /// A note of what is not built, with no implementation anchor.
    #[error(
        "{0} has no implementation anchor, so nothing of it is built: anchor what exists with --impl, or clear the note with --built"
    )]
    UnbuiltWithoutCode(Holder),
    /// A recorded selector that no longer parses.
    #[error("{0}: {1}")]
    BadSelector(Selector, SelectorError),
    /// Code to review that selects nothing now.
    #[error("cannot review {0}: {1}")]
    CannotReview(Selector, ResolveError),
    /// A code mode for a requirement that names no code.
    #[error("{0} names no code; anchor it first, with --code-mode beside --impl or --enforcer")]
    NoCode(Holder),
}

/// What the anchor command cannot run with.
#[derive(Debug, thiserror::Error)]
pub(crate) enum AnchorUsage {
    /// No flag says what to do.
    #[error(
        "name what to do: --impl, --enforcer, --remove, --review, --unbuilt, --built or --code-mode"
    )]
    NothingNamed,
    /// `--unbuilt` with no text.
    #[error("--unbuilt needs a text: what of the statement the code does not do yet")]
    EmptyUnbuilt,
    /// A flag a guard does not take.
    #[error(
        "{0} is for a requirement; a guard holds only what enforces it (--enforcer, --remove, --review, --code-mode)"
    )]
    NotForGuard(&'static str),
    /// An enforcer not written CLASS:SELECTOR.
    #[error("`{0}` is not CLASS:SELECTOR (classes: construction, analysis, test, inspection)")]
    BadEnforcer(String),
}

/// A test enforcer that names a part must be a test; a lint enforcer must be denied.
fn check_enforcer(class: EnforcerClass, t: &Target, now: &Selected) -> Result<(), EnforcerRefusal> {
    match class {
        EnforcerClass::Test
            if matches!(t, Target::Part { .. })
                && !matches!(now.part, Some((PartKind::Function, true))) =>
        {
            Err(EnforcerRefusal::NotATest(t.clone()))
        }
        EnforcerClass::Analysis => match &now.lint {
            Some((lint, level)) if !level.denies() => Err(EnforcerRefusal::LintNotDenied {
                lint: lint.clone(),
                level: *level,
                file: t.path().clone(),
            }),
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

/// Give the requirement an enforcer of `class` if it has none; a class weaker than construction
/// needs a reason.
fn ensure_enforcer(
    enforcers: &mut Vec<Enforcer>,
    class: EnforcerClass,
    why: Option<&str>,
) -> Result<(), ChangeError> {
    if enforcers.iter().any(|e| e.class() == class) {
        return Ok(());
    }
    let reason = match (class, why) {
        (EnforcerClass::Construction, _) => String::new(),
        (_, Some(w)) if !w.trim().is_empty() => w.trim().to_owned(),
        _ => {
            return Err(ChangeError::refused(AnchorRefusal::NoWhy(class)));
        }
    };
    enforcers.push(Enforcer::of(class, reason));
    enforcers.sort_by_key(Enforcer::class);
    Ok(())
}

/// A guard holds enforcer anchors only: what catches the breach it names, with no reason asked.
fn guard_usage(args: &AnchorArgs) -> Result<(), CliError> {
    let flag = if !args.implementation.is_empty() {
        "--impl"
    } else if args.unbuilt.is_some() {
        "--unbuilt"
    } else if args.built {
        "--built"
    } else if args.why.is_some() {
        "--why"
    } else {
        return Ok(());
    };
    Err(CliError::usage(AnchorUsage::NotForGuard(flag)))
}

/// The anchors a holder has in the spec, and its enforcers (a guard has none).
fn anchors_of(
    spec: &crate::model::Spec,
    holder: &Holder,
) -> Result<(Anchors, Option<Vec<Enforcer>>), ChangeError> {
    match holder {
        Holder::Requirement(id) => {
            let req = spec
                .requirements
                .get(id)
                .ok_or_else(|| ChangeError::NoSuchItem(holder.item()))?;
            Ok((req.anchors.clone(), Some(req.enforcers.clone())))
        }
        Holder::Guard(n, i) => {
            let ng = spec
                .non_goals
                .get(n)
                .ok_or_else(|| ChangeError::NoSuchItem(holder.item()))?;
            let g = ng.guards.get(i - 1).ok_or_else(|| {
                ChangeError::refused(AnchorRefusal::NoGuard(*n, ng.guards.len(), holder.clone()))
            })?;
            Ok((
                Anchors {
                    enforcer: g.enforcer.clone(),
                    ..Anchors::default()
                },
                None,
            ))
        }
    }
}

/// Write a holder's anchors, and its enforcers, back into the spec.
fn set_anchors(
    spec: &mut crate::model::Spec,
    holder: &Holder,
    anchors: Anchors,
    enforcers: Option<Vec<Enforcer>>,
) -> Result<(), ChangeError> {
    match holder {
        Holder::Requirement(id) => {
            let req = spec
                .requirements
                .get_mut(id)
                .ok_or_else(|| ChangeError::NoSuchItem(holder.item()))?;
            req.anchors = anchors;
            if let Some(e) = enforcers {
                req.enforcers = e;
            }
        }
        Holder::Guard(n, i) => {
            let g = spec
                .non_goals
                .get_mut(n)
                .and_then(|ng| ng.guards.get_mut(i - 1))
                .ok_or_else(|| ChangeError::NoSuchItem(holder.item()))?;
            g.enforcer = anchors.enforcer;
        }
    }
    Ok(())
}

/// Keep the content of each selection in git, so a later drift can show its diff.
fn keep(res: &Resolver<'_>, selections: &[Selected]) -> Result<(), AnchorError> {
    for s in selections {
        match &s.content {
            Selection::Blob(b) => res.wt.store("blob", b)?,
            Selection::File(f) => res.wt.store("blob", &res.wt.content(f.as_str())?)?,
            Selection::Tree(trees) => {
                for t in trees {
                    res.wt.store("tree", t)?;
                }
            }
        }
    }
    Ok(())
}

/// Run `anchor`.
///
/// # Errors
///
/// Fails with `CliError::Usage` when nothing to do is named, the holder or an enforcer is
/// malformed, or a flag does not fit a guard; with `CliError::Anchor` when a new selector does not
/// resolve or an enforcer is not a test or an undenied lint. Fails as `apply::transact` does
/// otherwise, with `ChangeError::Refused` when an anchor is already there or not there to remove,
/// a weaker enforcer has no `--why`, or the note of what is not built does not fit the anchors.
pub fn run(env: &Env, args: AnchorArgs) -> Result<u8, CliError> {
    if args.implementation.is_empty()
        && args.enforcer.is_empty()
        && args.remove.is_empty()
        && !args.review
        && args.unbuilt.is_none()
        && !args.built
        && args.code.code_mode.is_none()
    {
        return Err(CliError::usage(AnchorUsage::NothingNamed));
    }
    let unbuilt = match args.unbuilt.as_deref().map(str::trim) {
        Some("") => {
            return Err(CliError::usage(AnchorUsage::EmptyUnbuilt));
        }
        u => u.map(str::to_owned),
    };
    let id = Holder::parse(&args.id).map_err(CliError::usage)?;
    if matches!(id, Holder::Guard(..)) {
        guard_usage(&args)?;
    }
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let registry = Registry::standard();
    let writer = env.writer(&repo)?;
    let res = resolver(&repo, &config)?;
    let here = env.here(&repo);

    // Resolve every new selector before the write, so a bad one stops it.
    let mut new_impl = Vec::new();
    for s in &args.implementation {
        let t = user_target(&res, &here, s)?;
        let now = res.select(&t).map_err(AnchorError::from)?;
        new_impl.push((t, now));
    }
    let mut new_enf = Vec::new();
    for s in &args.enforcer {
        let (class, sel) = s
            .split_once(':')
            .and_then(|(c, rest)| EnforcerClass::parse(c).map(|c| (c, rest)))
            .ok_or_else(|| CliError::usage(AnchorUsage::BadEnforcer(s.clone())))?;
        let t = user_target(&res, &here, sel)?;
        let now = res.select(&t).map_err(AnchorError::from)?;
        check_enforcer(class, &t, &now).map_err(AnchorError::from)?;
        new_enf.push((class, t, now));
    }
    // A selector to remove matches as written (read from where the run is), as parsed, or as
    // `--impl` would have stored it; the last needs the content, so content that is gone still
    // matches the first two.
    let mut removed = Vec::new();
    for s in &args.remove {
        let written = typed(&here, s).map_err(AnchorError::from)?;
        let mut forms = vec![written.clone()];
        if let Ok(t) = Target::parse(&written) {
            forms.push(t.to_string());
        }
        if let Ok(t) = user_target(&res, &here, s) {
            forms.push(t.to_string());
        }
        forms.dedup();
        removed.push((written, forms));
    }

    let tx = Transaction::open(
        &repo,
        &dir,
        &config,
        &registry,
        env.run == Run::DryRun,
        env.now,
    )?;
    let mut kept: Vec<Selected> = Vec::new();
    let mut report: Vec<String> = Vec::new();
    let mut held = id.clone();
    let declared = args.code.code_mode.as_ref();
    let names_new = !new_impl.is_empty() || !new_enf.is_empty();
    let changed = tx.apply(&writer, |spec| {
        // An old id leads to the item that holds it now.
        let id = match &id {
            Holder::Requirement(r) => Holder::Requirement(current_of(spec, r)?),
            Holder::Guard(n, i) => Holder::Guard(current_of(spec, n)?, *i),
        };
        held = id.clone();
        let (mut anchors, mut enforcers) = anchors_of(spec, &id)?;
        let mut act = None;
        let mut dropped: Vec<Selector> = Vec::new();
        for (sel, forms) in &removed {
            let before = anchors.implementation.len() + anchors.enforcer.len();
            let gone = |s: &Selector| forms.iter().any(|f| f == s.as_str());
            dropped.extend(anchors.all().map(|(_, s)| s).filter(|s| gone(s)).cloned());
            anchors.implementation.retain(|s| !gone(s));
            anchors.enforcer.retain(|a| !gone(&a.selector));
            if before == anchors.implementation.len() + anchors.enforcer.len() {
                return Err(ChangeError::refused(AnchorRefusal::NoAnchor(
                    id.clone(),
                    sel.clone(),
                )));
            }
            report.push(format!("removed {sel}"));
            act = Some(WriteAct::Unlinked);
        }
        // A selector may implement and enforce the same requirement (a type that enforces by
        // construction), but holds each role once.
        let taken = |anchors: &Anchors, sel: &str, implements: bool| {
            anchors
                .all()
                .any(|(role, s)| s.as_str() == sel && (role == Role::Implementation) == implements)
        };
        // The code this write names, with its content now.
        let mut named: Vec<(Selector, ContentHash)> = Vec::new();
        for (t, now) in new_impl {
            let sel = Selector::from(&t);
            if taken(&anchors, sel.as_str(), true) {
                return Err(ChangeError::refused(AnchorRefusal::Anchored(id.clone(), sel)));
            }
            anchors.implementation.push(sel.clone());
            report.push(format!("implemented by {sel} ({})", &now.id.hex()[..12]));
            named.push((sel, now.id.content_hash()));
            kept.push(now);
            act = Some(WriteAct::Linked);
        }
        for (class, t, now) in new_enf {
            let sel = Selector::from(&t);
            if taken(&anchors, sel.as_str(), false) {
                return Err(ChangeError::refused(AnchorRefusal::Anchored(id.clone(), sel)));
            }
            if let Some(enforcers) = enforcers.as_mut() {
                ensure_enforcer(enforcers, class, args.why.as_deref())?;
            }
            anchors.enforcer.push(EnforcerAnchor {
                class,
                selector: sel.clone(),
            });
            report.push(format!(
                "enforced ({class}) by {sel} ({})",
                &now.id.hex()[..12]
            ));
            named.push((sel, now.id.content_hash()));
            kept.push(now);
            act = Some(WriteAct::Linked);
        }
        match (&unbuilt, args.built, anchors.unbuilt.is_some()) {
            (Some(text), _, _) => {
                if anchors.unbuilt.as_ref() != Some(text) {
                    anchors.unbuilt = Some(text.clone());
                    report.push(format!("built in part; not built yet: {text}"));
                    act = act.or(Some(WriteAct::Linked));
                }
            }
            (None, true, true) => {
                anchors.unbuilt = None;
                report.push("built in full".to_owned());
                act = act.or(Some(WriteAct::Linked));
            }
            (None, true, false) => {
                return Err(ChangeError::refused(AnchorRefusal::NotBuiltInPart(id.clone())));
            }
            (None, false, _) => {}
        }
        // A note of what is not built stands beside code that does the rest.
        if anchors.unbuilt.is_some() && anchors.implementation.is_empty() {
            return Err(ChangeError::refused(AnchorRefusal::UnbuiltWithoutCode(id.clone())));
        }
        let own: Vec<Selector> = anchors.all().map(|(_, s)| s.clone()).collect();
        set_anchors(spec, &id, anchors, enforcers)?;
        if args.review {
            for sel in &own {
                let t = Target::parse(sel.as_str()).map_err(|e| {
                    ChangeError::refused(AnchorRefusal::BadSelector(sel.clone(), e))
                })?;
                let now = res.select(&t).map_err(|e| {
                    ChangeError::refused(AnchorRefusal::CannotReview(sel.clone(), e))
                })?;
                match spec.code.get_mut(sel) {
                    Some(r) => {
                        if !now.id.matches(&r.hash) {
                            report.push(format!("reviewed {sel} ({})", &now.id.hex()[..12]));
                        }
                        r.hash = now.id.content_hash();
                    }
                    // Code named with no record gets one, as if newly anchored.
                    None => named.push((sel.clone(), now.id.content_hash())),
                }
                kept.push(now);
            }
            act = act.or(Some(WriteAct::Reviewed));
        }
        // Code drops out of `code.json` once no requirement or guard names it.
        for sel in &dropped {
            if spec.holders_naming(sel).next().is_none() && spec.code.remove(sel).is_some() {
                report.push(format!("dropped the record of {sel}"));
            }
        }
        // A declared mode is for the code this write names, else for all the requirement's code.
        if declared.is_some() && !names_new {
#[cfg_attr(
                dylint_lib = "dev_lints",
                expect(
                    emptiness_refused_at_runtime,
                    reason = "the code the requirement names is read from the spec, not taken as input"
                )
            )]
            if own.is_empty() {
                return Err(ChangeError::refused(AnchorRefusal::NoCode(id.clone())));
            }
            for sel in &own {
                if let Some(r) = spec.code.get(sel)
                    && !named.iter().any(|(s, _)| s == sel)
                {
                    named.push((sel.clone(), r.hash.clone()));
                }
            }
        }
        for (sel, hash) in &named {
            let line = match record_code(spec, &id.item(), sel, hash.clone(), declared, &writer) {
                Recorded::New(m) => format!("code {sel}: mode {m}"),
                Recorded::Kept(m) => {
                    let drifted = spec.code.get(sel).is_some_and(|r| r.hash != *hash);
                    let more = if drifted {
                        "; it changed since its record was reviewed, so review it with --review"
                    } else {
                        ""
                    };
                    format!("code {sel}: keeps its mode {m}{more}")
                }
                Recorded::Changed { from, to } => format!("code {sel}: mode {from} -> {to}"),
            };
            report.push(line);
            act = act.or(Some(WriteAct::Linked));
        }
        hold_to_ceilings(spec, named.iter().map(|(s, _)| s))?;
        Ok(match act {
            Some(a) => vec![Touch::Item(id.item(), a)],
            None => Vec::new(),
        })
    })?;
    let written = changed.check(env.today)?.commit()?;
    super::super::output::print_notes(&written.notes)?;
    match env.run {
        Run::DryRun => stdout!("{}", written.diff)?,
        Run::Write => {
            keep(&res, &kept)?;
            for r in &report {
                stdoutln!("{held}: {r}")?;
            }
            for f in written.files {
                stdoutln!("  wrote {}", f.display())?;
            }
        }
    }
    warn_index(&res)?;
    Ok(0)
}

/// Write spottor's index of content hashes back; a problem with it only costs time, so it is a
/// warning.
///
/// # Errors
///
/// [`CliError::Output`] when the warning cannot be written.
pub fn warn_index(res: &Resolver<'_>) -> Result<(), CliError> {
    for p in res.wt.save_index() {
        stderrln!("warning: {p}")?;
    }
    Ok(())
}

/// `check --fix`: record the new place of each piece of code whose content is found once
/// elsewhere, in its record and in each live requirement that names it. Returns what moved, one
/// line for each requirement.
///
/// # Errors
///
/// Fails when the parsers or the author cannot be set up, with `CliError::Tx` when the spec does
/// not load, its lock is held, or the moves would add errors or not be written, and with
/// `CliError::Anchor` when the content of a recorded selector cannot be read.
pub fn fix_moved(
    env: &Env,
    repo: &Repo,
    dir: &Path,
    config: &Config,
) -> Result<Vec<String>, CliError> {
    let registry = Registry::standard();
    let res = resolver(repo, config)?;
    let tx = Transaction::open(
        repo,
        dir,
        config,
        &registry,
        env.run == Run::DryRun,
        env.now,
    )?;
    let spec = tx.spec();
    let mut moves: Vec<(Selector, Selector)> = Vec::new();
    for (sel, record) in &spec.code {
        let live = spec.holders_naming(sel).any(|h| !h.retired);
        let Ok(t) = Target::parse(sel.as_str()) else {
            continue;
        };
        if !live {
            continue;
        }
        if let Status::Moved(to) = status(&res, &t, &record.hash).map_err(AnchorError::from)? {
            moves.push((sel.clone(), Selector::from(&to)));
        }
    }
    warn_index(&res)?;
    if moves.is_empty() {
        return Ok(Vec::new());
    }
    let mut lines = Vec::new();
    let writer = env.writer(repo)?;
    let changed = tx.apply(&writer, |spec| {
        lines.clear();
        let mut touched = Vec::new();
        for (from, to) in &moves {
            for (id, req) in spec.requirements.iter_mut() {
                if req.core.status.is_retired() || !req.anchors.names(from) {
                    continue;
                }
                for (_, s) in req.anchors.all_mut() {
                    if s == from {
                        *s = to.clone();
                    }
                }
                lines.push(format!("{id}: the anchor {from} moved to {to}"));
                let t = Touch::Item(ItemId::Requirement(id.clone()), WriteAct::Linked);
                if !touched.contains(&t) {
                    touched.push(t);
                }
            }
            for (id, ng) in spec.non_goals.iter_mut() {
                if ng.core.status.is_retired() {
                    continue;
                }
                for (i, g) in ng.guards.iter_mut().enumerate() {
                    let mut moved = false;
                    for e in g.enforcer.iter_mut().filter(|e| e.selector == *from) {
                        e.selector = to.clone();
                        moved = true;
                    }
                    if !moved {
                        continue;
                    }
                    lines.push(format!("{id}/g{}: the anchor {from} moved to {to}", i + 1));
                    let t = Touch::Item(ItemId::NonGoal(*id), WriteAct::Linked);
                    if !touched.contains(&t) {
                        touched.push(t);
                    }
                }
            }
            // A retired item keeps the old selector, and so the record under it.
            let still_named = spec.holders_naming(from).next().is_some();
            let record = if still_named {
                spec.code.get(from).cloned()
            } else {
                spec.code.remove(from)
            };
            // Code already recorded at its new place keeps that record.
            if let Some(r) = record {
                spec.code.entry(to.clone()).or_insert(r);
            }
        }
        Ok(touched)
    })?;
    let written = changed.check(env.today)?.commit()?;
    super::super::output::print_notes(&written.notes)?;
    if env.run == Run::DryRun {
        stdout!("{}", written.diff)?;
    }
    Ok(lines)
}
