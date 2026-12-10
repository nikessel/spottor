//! The check of each requirement's anchors, and each guard's: drift, moves, lost content,
//! unreadable files, test and lint enforcers, reasons of weaker enforcers, active requirements
//! neither built nor deferred or built only in part, and code records missing or named by nothing.

use std::collections::BTreeMap;

use super::content::ContentError;
use super::drift::{Status, reviewed_diff, status};
use super::resolve::{ResolveError, Resolver, Selected};
use super::selector::{SelectorError, Target};
use super::{Build, build_deferred, build_of, resolver};
use crate::diag::{Code, Ctx, Diagnostic, Subject};
use crate::model::Spec;
use crate::model::id::ItemId;
use crate::model::kinds::{ContentHash, EnforcerClass, Requirement, Role, Selector};
use crate::model::lifecycle::Lifecycle;
use crate::model::point::Act;
use crate::model::setup::Reason;
use crate::model::spec::Holder;
use crate::parse::{ParseFailure, PartKind};
use crate::store::layout::CODE_JSON;

/// The anchor checks of a spec.
pub fn anchors(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, req) in &spec.requirements {
        if req.core.status.is_retired() {
            continue;
        }
        let subject = Subject::Item(ItemId::Requirement(id.clone()));
        reasons(spec, req, &subject, &mut out);
        if matches!(req.core.status, Lifecycle::Active { .. })
            && req.anchors.is_empty()
            && !build_deferred(spec, id, ctx.today)
        {
            out.push(
                Diagnostic::new(
                    Code::RequirementNotBuilt,
                    subject.clone(),
                    format!("{id} is active, has no anchor, and its build is not deferred"),
                )
                .help(format!(
                    "anchor it with `spottor anchor {id} --impl SELECTOR`, or defer its build"
                ))
                .about(Act::Build),
            );
        }
        if let (Lifecycle::Active { .. }, Build::Partly(missing)) =
            (&req.core.status, build_of(req))
            && !build_deferred(spec, id, ctx.today)
        {
            out.push(
                Diagnostic::new(
                    Code::RequirementPartlyBuilt,
                    subject.clone(),
                    format!("{id} is built in part, and its build is not deferred: not built yet: {missing}"),
                )
                .help(format!(
                    "build the rest and clear the note with `spottor anchor {id} --built`, or defer its build"
                ))
                .about(Act::Build),
            );
        }
    }
    records(spec, ctx, &mut out);
    if spec.anchored().all(|a| a.anchors.is_empty()) {
        return out;
    }
    let res = match resolver(ctx.repo, ctx.config) {
        Ok(r) => r,
        Err(e) => {
            out.push(Diagnostic::new(
                Code::BadContentConfig,
                Subject::Spec,
                e.to_string(),
            ));
            return out;
        }
    };
    // Each piece of code is resolved once, however many requirements and guards name it.
    let mut seen: BTreeMap<&Selector, Result<Found, SelectorError>> = BTreeMap::new();
    for a in spec.anchored() {
        if a.retired {
            continue;
        }
        let id = &a.holder;
        for (role, sel) in a.anchors {
            let Some(record) = spec.code.get(sel) else {
                continue;
            };
            let found = seen
                .entry(sel)
                .or_insert_with(|| look(&res, sel, &record.hash));
            match found {
                Ok(found) => check_anchor(&res, id, role, sel, &record.hash, found, &mut out),
                Err(e) => out.push(Diagnostic::new(
                    Code::BadSelector,
                    Subject::Item(id.item()),
                    format!("{id}: {e}"),
                )),
            }
        }
    }
    for p in res.session.problems() {
        out.push(Diagnostic::new(Code::ParseCacheProblem, Subject::Spec, p));
    }
    for p in res.wt.save_index() {
        out.push(Diagnostic::new(Code::IndexProblem, Subject::Spec, p));
    }
    out
}

/// Every selector a requirement or guard names has a record, and every record is named by one
/// (live or retired: a retired item keeps its anchors).
fn records(spec: &Spec, ctx: &Ctx<'_>, out: &mut Vec<Diagnostic>) {
    for a in spec.anchored() {
        let id = &a.holder;
        for (_, sel) in a.anchors {
            if !spec.code.contains_key(sel) {
                out.push(
                    Diagnostic::new(
                        Code::CodeRecordMissing,
                        Subject::Item(id.item()),
                        format!("{id} names the code {sel}, which has no record in {CODE_JSON}"),
                    )
                    .help(format!(
                        "record its content as reviewed with `spottor anchor {id} --review`"
                    )),
                );
            }
        }
    }
    let file = ctx.spec_dir.join(CODE_JSON);
    for sel in spec.code.keys() {
        if spec.holders_naming(sel).next().is_none() {
            out.push(
                Diagnostic::new(
                    Code::CodeRecordOrphan,
                    Subject::File(file.clone()),
                    format!(
                        "no requirement or guard names the code {sel}, which has a record in {CODE_JSON}"
                    ),
                )
                .at(file.clone())
                .help("anchor a requirement or guard to it, or remove the record"),
            );
        }
    }
}

/// A selector, parsed, and the state of its content against its record.
struct Found {
    t: Target,
    status: Result<Status, ContentError>,
}

/// Parse and resolve one selector; the error when it does not parse.
fn look(res: &Resolver<'_>, sel: &Selector, hash: &ContentHash) -> Result<Found, SelectorError> {
    let t = Target::parse(sel.as_str())?;
    let status = status(res, &t, hash);
    Ok(Found { t, status })
}

/// A weaker enforcer gives a reason: each enforcer of the requirement, and each enforcer anchor's
/// class (an anchor of a class the requirement does not list has given none). A reason that names
/// a shared reason the spec does not hold gives none either.
fn reasons(spec: &Spec, req: &Requirement, subject: &Subject, out: &mut Vec<Diagnostic>) {
    for e in &req.enforcers {
        if let Some(Err(bad)) = e.reason() {
            out.push(
                Diagnostic::new(
                    Code::EnforcerWithoutReason,
                    subject.clone(),
                    format!("the {} enforcer's reason does not read: {bad}", e.class()),
                )
                .help(
                    "name a shared reason as `@key`, or write the reason out without a leading `@`",
                ),
            );
        }
        if let Some(Ok(Reason::Shared(key))) = e.reason()
            && !spec.file.reasons.contains_key(&key)
        {
            out.push(
                Diagnostic::new(
                    Code::EnforcerWithoutReason,
                    subject.clone(),
                    format!(
                        "the {} enforcer names the shared reason `@{}`, which `spec.json` does not hold",
                        e.class(),
                        key.as_str()
                    ),
                )
                .help(format!(
                    "add `{}` to `reasons` in `spec.json` (`spottor amend item ID --why {}:@{} --shared TEXT`), or write the reason out",
                    key.as_str(),
                    e.class(),
                    key.as_str()
                )),
            );
        }
        if e.why_not_stronger().is_some_and(|w| w.trim().is_empty()) {
            out.push(
                Diagnostic::new(
                    Code::EnforcerWithoutReason,
                    subject.clone(),
                    format!(
                        "the {} enforcer gives no reason why a stronger class cannot enforce it",
                        e.class()
                    ),
                )
                .help("write why_not_stronger"),
            );
        }
    }
    for ea in &req.anchors.enforcer {
        let listed = req.enforcers.iter().any(|e| e.class() == ea.class);
        if ea.class != EnforcerClass::Construction && !listed {
            out.push(
                Diagnostic::new(
                    Code::EnforcerWithoutReason,
                    subject.clone(),
                    format!(
                        "the {} anchor {} is of a class the requirement does not list, so it gives no reason why a stronger class cannot enforce it",
                        ea.class, ea.selector
                    ),
                )
                .help(format!(
                    "anchor it again with `--enforcer {}:SELECTOR --why REASON`",
                    ea.class
                )),
            );
        }
    }
}

fn check_anchor(
    res: &Resolver<'_>,
    id: &Holder,
    role: Role,
    sel: &Selector,
    hash: &ContentHash,
    found: &Found,
    out: &mut Vec<Diagnostic>,
) {
    let subject = Subject::Item(id.item());
    let t = &found.t;
    let at = t.path().as_str().to_owned();
    let d = |code, msg: String| Diagnostic::new(code, subject.clone(), msg).at(at.clone());
    let st = match &found.status {
        Ok(s) => s,
        Err(e) => {
            out.push(d(
                Code::ContentUnreadable,
                format!("{id}: the anchor {sel}: {e}"),
            ));
            return;
        }
    };
    match st {
        Status::InStep(now) => enforcer_kind(id, role, t, now, &d, out),
        Status::Drifted { now, found_at } => {
            let mut diag = d(
                Code::AnchorDrift,
                format!("{id}: the content of the anchor {sel} changed since it was reviewed"),
            );
            let mut help = String::new();
            if *found_at > 1 {
                help.push_str(&format!(
                    "the reviewed block is found at {found_at} places, so its new place is not guessed; "
                ));
            }
            help.push_str(&format!(
                "review it, then record it with `spottor anchor {id} --review`"
            ));
            match reviewed_diff(res, t, hash, now) {
                Ok(Some(diff)) => help.push_str(&format!("\n{diff}")),
                Ok(None) => help.push_str(" (git does not hold the reviewed content to diff)"),
                Err(e) => help.push_str(&format!(" (the diff could not be made: {e})")),
            }
            diag = diag.help(help);
            out.push(diag);
            enforcer_kind(id, role, t, now, &d, out);
        }
        Status::Moved(to) => out.push(
            d(
                Code::AnchorMoved,
                format!("{id}: the anchor {sel} moved to {to}"),
            )
            .help("`spottor check --fix` records the new place"),
        ),
        Status::Lost(e) => {
            let lint_missing = matches!(e, ResolveError::NoLint { .. });
            if lint_missing && role == Role::Enforcer(EnforcerClass::Analysis) {
                out.push(d(
                    Code::LintNotDenied,
                    format!("{id}: the lint enforcer {sel} has no level; {e}"),
                ));
            } else {
                out.push(
                    d(
                        Code::AnchorLost,
                        format!("{id}: the anchor {sel} selects nothing: {e}"),
                    )
                    .help("anchor it again where the content is now, or remove the anchor"),
                );
            }
        }
        Status::Unreadable(e) => {
            let code = match e {
                ResolveError::Unreadable {
                    failure: ParseFailure::NotAllowed { .. },
                    ..
                } => Code::ParserNotAllowed,
                _ => Code::UnreadableAnchor,
            };
            out.push(d(
                code,
                format!("{id}: the anchor {sel} is unreadable: {e}"),
            ));
        }
    }
}

/// A test enforcer is a test function; a lint enforcer is a lint the manifest denies.
fn enforcer_kind(
    id: &Holder,
    role: Role,
    t: &Target,
    now: &Selected,
    d: &dyn Fn(Code, String) -> Diagnostic,
    out: &mut Vec<Diagnostic>,
) {
    match role {
        Role::Enforcer(EnforcerClass::Test) => {
            let is_test = matches!(now.part, Some((PartKind::Function, true)));
            let is_part = matches!(t, Target::Part { .. });
            // A test enforcer that names a whole file or directory of tests is allowed.
            if is_part && !is_test {
                out.push(
                    d(
                        Code::NotATest,
                        format!("{id}: the test enforcer {t} is not a function marked as a test"),
                    )
                    .help("a test is a function with an attribute whose last segment is `test`"),
                );
            }
        }
        Role::Enforcer(EnforcerClass::Analysis) => {
            if let Some((lint, level)) = &now.lint
                && !level.denies()
            {
                out.push(
                    d(
                        Code::LintNotDenied,
                        format!(
                            "{id}: the lint enforcer {lint} is set to {level}, so it does not fail the build"
                        ),
                    )
                    .help(lint.how_to_deny(t.path().as_str())),
                );
            }
        }
        _ => {}
    }
}
