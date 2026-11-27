//! `anchor <REQ>`: anchor a requirement to what implements it and what enforces it, remove an
//! anchor, record the current content of its anchors as reviewed, or say what of it is not built
//! yet; and the fix `check --fix`
//! makes for anchors that moved.

use std::path::Path;

use super::super::env::Run;
use super::super::{CliError, Env};
use super::apply::current_of;
use crate::anchor::drift::{Status, status};
use crate::anchor::resolve::{Resolver, Selected, Selection};
use crate::anchor::selector::{SelectorError, Target, rebase};
use crate::anchor::{AnchorError, resolver};
use crate::auto::code_mode::{CodeModeArg, Recorded, hold_to_ceilings, record_code};
use crate::diag::Registry;
use crate::model::history::WriteAct;
use crate::model::id::{ItemId, RequirementId};
use crate::model::kinds::{
    ContentHash, Enforcer, EnforcerAnchor, EnforcerClass, Requirement, Role, Selector,
};
use crate::parse::PartKind;
use crate::store::{Config, Repo};
use crate::write::{ChangeError, Touch, Transaction};

/// Arguments of `anchor`.
#[derive(Debug, clap::Args)]
pub struct AnchorArgs {
    /// The requirement.
    pub id: String,
    /// Anchor what implements it. A selector, its path read from the current directory: `DIR/`,
    /// `FILE`, `FILE:FIRST-LAST`, `FILE#heading`, `FILE::path::to::part` (a Rust symbol:
    /// `src/a.rs::Type::method`, `src/a.rs::<Type as Trait>::f`).
    #[arg(long = "impl", value_name = "SELECTOR")]
    pub implementation: Vec<String>,
    /// Anchor what enforces it: `CLASS:SELECTOR`, CLASS one of construction, analysis, test,
    /// inspection. `lint:NAME` selects a lint in the root `Cargo.toml` (`analysis:lint:clippy::unwrap_used`).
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
pub fn user_target(res: &Resolver<'_>, here: &str, written: &str) -> Result<Target, AnchorError> {
    let t = match Target::parse(&typed(here, written)?)? {
        Target::File(p) if !res.wt.is_file(p.as_str())? && res.wt.is_dir(p.as_str())? => {
            Target::Dir(p)
        }
        t => t,
    };
    Ok(res.canonical(&t)?)
}

fn refused(msg: String) -> ChangeError {
    ChangeError::Refused(msg)
}

/// A test enforcer that names a part must be a test; a lint enforcer must be denied.
fn check_enforcer(class: EnforcerClass, t: &Target, now: &Selected) -> Result<(), ChangeError> {
    match class {
        EnforcerClass::Test
            if matches!(t, Target::Part { .. })
                && !matches!(now.part, Some((PartKind::Function, true))) =>
        {
            Err(refused(format!(
                "{t} is not a test: a test is a function with an attribute whose last segment is `test`"
            )))
        }
        EnforcerClass::Analysis => match &now.lint {
            Some((lint, level)) if !level.denies() => Err(refused(format!(
                "the lint {lint} is set to {level} in the manifest; a lint enforcer must be denied or forbidden"
            ))),
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

/// Give the requirement an enforcer of `class` if it has none; a class weaker than construction
/// needs a reason.
fn ensure_enforcer(
    req: &mut Requirement,
    class: EnforcerClass,
    why: Option<&str>,
) -> Result<(), ChangeError> {
    if req.enforcers.iter().any(|e| e.class() == class) {
        return Ok(());
    }
    let reason = match (class, why) {
        (EnforcerClass::Construction, _) => String::new(),
        (_, Some(w)) if !w.trim().is_empty() => w.trim().to_owned(),
        _ => {
            return Err(refused(format!(
                "the requirement has no {class} enforcer yet, and a {class} enforcer is weaker than construction: say why no stronger class can enforce it with --why"
            )));
        }
    };
    req.enforcers.push(Enforcer::of(class, reason));
    req.enforcers.sort_by_key(Enforcer::class);
    Ok(())
}

fn requirement_id(s: &str) -> Result<RequirementId, CliError> {
    match ItemId::parse(s) {
        Ok(ItemId::Requirement(r)) => Ok(r),
        Ok(other) => Err(CliError::Usage(format!(
            "{other} is a {}; only a requirement has anchors",
            other.kind()
        ))),
        Err(e) => Err(CliError::Usage(e.to_string())),
    }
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
pub fn run(env: &Env, args: AnchorArgs) -> Result<u8, CliError> {
    if args.implementation.is_empty()
        && args.enforcer.is_empty()
        && args.remove.is_empty()
        && !args.review
        && args.unbuilt.is_none()
        && !args.built
        && args.code.code_mode.is_none()
    {
        return Err(CliError::Usage(
            "name what to do: --impl, --enforcer, --remove, --review, --unbuilt, --built or --code-mode"
                .into(),
        ));
    }
    let unbuilt = match args.unbuilt.as_deref().map(str::trim) {
        Some("") => {
            return Err(CliError::Usage(
                "--unbuilt needs a text: what of the statement the code does not do yet".into(),
            ));
        }
        u => u.map(str::to_owned),
    };
    let id = requirement_id(&args.id)?;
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
            .ok_or_else(|| {
                CliError::Usage(format!(
                    "`{s}` is not CLASS:SELECTOR (classes: construction, analysis, test, inspection)"
                ))
            })?;
        let t = user_target(&res, &here, sel)?;
        let now = res.select(&t).map_err(AnchorError::from)?;
        check_enforcer(class, &t, &now).map_err(|e| AnchorError::Refused(e.to_string()))?;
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

    let tx = Transaction::open(&repo, &dir, &config, &registry, env.run == Run::DryRun)?;
    let mut kept: Vec<Selected> = Vec::new();
    let mut report: Vec<String> = Vec::new();
    let mut held = id.clone();
    let declared = args.code.code_mode.as_ref();
    let names_new = !new_impl.is_empty() || !new_enf.is_empty();
    let changed = tx.apply(&writer, |spec| {
        // An old id leads to the requirement that holds it now.
        let id = current_of(spec, &id)?;
        held = id.clone();
        let req = spec
            .requirements
            .get_mut(&id)
            .ok_or_else(|| ChangeError::NoSuchItem(ItemId::Requirement(id.clone())))?;
        let mut act = None;
        let mut dropped: Vec<Selector> = Vec::new();
        for (sel, forms) in &removed {
            let before = req.anchors.implementation.len() + req.anchors.enforcer.len();
            let gone = |s: &Selector| forms.contains(&s.0);
            dropped.extend(req.anchors.all().map(|(_, s)| s).filter(|s| gone(s)).cloned());
            req.anchors.implementation.retain(|s| !gone(s));
            req.anchors.enforcer.retain(|a| !gone(&a.selector));
            if before == req.anchors.implementation.len() + req.anchors.enforcer.len() {
                return Err(refused(format!("{id} has no anchor {sel}")));
            }
            report.push(format!("removed {sel}"));
            act = Some(WriteAct::Unlinked);
        }
        // A selector may implement and enforce the same requirement (a type that enforces by
        // construction), but holds each role once.
        let taken = |req: &Requirement, sel: &str, implements: bool| {
            req.anchors
                .all()
                .any(|(role, s)| s.0 == sel && (role == Role::Implementation) == implements)
        };
        // The code this write names, with its content now.
        let mut named: Vec<(Selector, ContentHash)> = Vec::new();
        for (t, now) in new_impl {
            let sel = t.to_string();
            if taken(req, &sel, true) {
                return Err(refused(format!(
                    "{id} is already anchored to {sel}; record its content with --review"
                )));
            }
            req.anchors.implementation.push(Selector(sel.clone()));
            report.push(format!("implemented by {sel} ({})", &now.id.hex()[..12]));
            named.push((Selector(sel), now.id.content_hash()));
            kept.push(now);
            act = Some(WriteAct::Linked);
        }
        for (class, t, now) in new_enf {
            let sel = t.to_string();
            if taken(req, &sel, false) {
                return Err(refused(format!(
                    "{id} is already anchored to {sel}; record its content with --review"
                )));
            }
            ensure_enforcer(req, class, args.why.as_deref())?;
            req.anchors.enforcer.push(EnforcerAnchor {
                class,
                selector: Selector(sel.clone()),
            });
            report.push(format!(
                "enforced ({class}) by {sel} ({})",
                &now.id.hex()[..12]
            ));
            named.push((Selector(sel), now.id.content_hash()));
            kept.push(now);
            act = Some(WriteAct::Linked);
        }
        match (&unbuilt, args.built, req.anchors.unbuilt.is_some()) {
            (Some(text), _, _) => {
                if req.anchors.unbuilt.as_ref() != Some(text) {
                    req.anchors.unbuilt = Some(text.clone());
                    report.push(format!("built in part; not built yet: {text}"));
                    act = act.or(Some(WriteAct::Linked));
                }
            }
            (None, true, true) => {
                req.anchors.unbuilt = None;
                report.push("built in full".to_owned());
                act = act.or(Some(WriteAct::Linked));
            }
            (None, true, false) => {
                return Err(refused(format!(
                    "{id} is not marked as built in part; nothing to clear"
                )));
            }
            (None, false, _) => {}
        }
        // A note of what is not built stands beside code that does the rest.
        if req.anchors.unbuilt.is_some() && req.anchors.implementation.is_empty() {
            return Err(refused(format!(
                "{id} has no implementation anchor, so nothing of it is built: anchor what exists with --impl, or clear the note with --built"
            )));
        }
        let own: Vec<Selector> = req.anchors.all().map(|(_, s)| s.clone()).collect();
        if args.review {
            for sel in &own {
                let t = Target::parse(&sel.0).map_err(|e| refused(format!("{sel}: {e}")))?;
                let now = res
                    .select(&t)
                    .map_err(|e| refused(format!("cannot review {sel}: {e}")))?;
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
        // Code drops out of `code.json` once no requirement names it.
        for sel in &dropped {
            if spec.naming(sel).next().is_none() && spec.code.remove(sel).is_some() {
                report.push(format!("dropped the record of {sel}"));
            }
        }
        // A declared mode is for the code this write names, else for all the requirement's code.
        if declared.is_some() && !names_new {
            if own.is_empty() {
                return Err(refused(format!(
                    "{id} names no code; anchor it first, with --code-mode beside --impl or --enforcer"
                )));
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
            let line = match record_code(spec, &id, sel, hash.clone(), declared, &writer) {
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
            Some(a) => vec![Touch::Item(ItemId::Requirement(id.clone()), a)],
            None => Vec::new(),
        })
    })?;
    let written = changed.check(env.today)?.commit()?;
    super::super::output::print_notes(&written.notes);
    match env.run {
        Run::DryRun => print!("{}", written.diff),
        Run::Write => {
            keep(&res, &kept)?;
            for r in &report {
                println!("{held}: {r}");
            }
            for f in written.files {
                println!("  wrote {}", f.display());
            }
        }
    }
    warn_index(&res);
    Ok(0)
}

/// Write spottor's index of content hashes back; a problem with it only costs time, so it is a
/// warning.
pub fn warn_index(res: &Resolver<'_>) {
    for p in res.wt.save_index() {
        eprintln!("warning: {p}");
    }
}

/// `check --fix`: record the new place of each piece of code whose content is found once
/// elsewhere, in its record and in each live requirement that names it. Returns what moved, one
/// line for each requirement.
pub fn fix_moved(
    env: &Env,
    repo: &Repo,
    dir: &Path,
    config: &Config,
) -> Result<Vec<String>, CliError> {
    let registry = Registry::standard();
    let res = resolver(repo, config)?;
    let tx = Transaction::open(repo, dir, config, &registry, env.run == Run::DryRun)?;
    let spec = tx.spec();
    let mut moves: Vec<(Selector, Selector)> = Vec::new();
    for (sel, record) in &spec.code {
        let live = spec.naming(sel).any(|(_, r)| !r.core.status.is_retired());
        let Ok(t) = Target::parse(&sel.0) else {
            continue;
        };
        if !live {
            continue;
        }
        if let Status::Moved(to) = status(&res, &t, &record.hash).map_err(AnchorError::from)? {
            moves.push((sel.clone(), Selector(to.to_string())));
        }
    }
    warn_index(&res);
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
            // A retired requirement keeps the old selector, and so the record under it.
            let still_named = spec.naming(from).next().is_some();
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
    super::super::output::print_notes(&written.notes);
    if env.run == Run::DryRun {
        print!("{}", written.diff);
    }
    Ok(lines)
}
