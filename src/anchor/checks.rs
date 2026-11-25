//! The check of each requirement's anchors: drift, moves, lost content, unreadable files, test and
//! lint enforcers, reasons of weaker enforcers, and active requirements neither built nor deferred.

use super::drift::{Status, reviewed_diff, status};
use super::resolve::{ResolveError, Selected};
use super::selector::Target;
use super::{build_deferred, resolver};
use crate::diag::{Code, Ctx, Diagnostic, Subject};
use crate::model::Spec;
use crate::model::id::{ItemId, RequirementId};
use crate::model::kinds::{Anchor, EnforcerClass, Requirement, Role};
use crate::model::lifecycle::Lifecycle;
use crate::model::point::Act;
use crate::parse::{ParseFailure, PartKind};

/// The anchor checks of a spec.
pub fn anchors(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, req) in &spec.requirements {
        if req.core.status.is_retired() {
            continue;
        }
        let subject = Subject::Item(ItemId::Requirement(id.clone()));
        reasons(req, &subject, &mut out);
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
    }
    if spec.requirements.values().all(|r| r.anchors.is_empty()) {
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
    for (id, req) in &spec.requirements {
        if req.core.status.is_retired() {
            continue;
        }
        for (role, anchor) in req.anchors.all() {
            check_anchor(&res, id, role, anchor, &mut out);
        }
    }
    for p in res.session.problems() {
        out.push(Diagnostic::new(Code::ParseCacheProblem, Subject::Spec, p));
    }
    out
}

/// A weaker enforcer gives a reason: each enforcer of the requirement, and each enforcer anchor's
/// class (an anchor of a class the requirement does not list has given none).
fn reasons(req: &Requirement, subject: &Subject, out: &mut Vec<Diagnostic>) {
    for e in &req.enforcers {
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
                        ea.class, ea.anchor.selector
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
    res: &super::resolve::Resolver<'_>,
    id: &RequirementId,
    role: Role,
    anchor: &Anchor,
    out: &mut Vec<Diagnostic>,
) {
    let subject = Subject::Item(ItemId::Requirement(id.clone()));
    let sel = &anchor.selector;
    let t = match Target::parse(&sel.0) {
        Ok(t) => t,
        Err(e) => {
            out.push(Diagnostic::new(
                Code::BadSelector,
                subject,
                format!("{id}: {e}"),
            ));
            return;
        }
    };
    let at = t.path().as_str().to_owned();
    let d = |code, msg: String| Diagnostic::new(code, subject.clone(), msg).at(at.clone());
    let st = match status(res, &t, &anchor.hash) {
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
        Status::InStep(now) => enforcer_kind(id, role, &t, &now, &d, out),
        Status::Drifted { now, found_at } => {
            let mut diag = d(
                Code::AnchorDrift,
                format!("{id}: the content of the anchor {sel} changed since it was reviewed"),
            );
            let mut help = String::new();
            if found_at > 1 {
                help.push_str(&format!(
                    "the reviewed block is found at {found_at} places, so its new place is not guessed; "
                ));
            }
            help.push_str(&format!(
                "review it, then record it with `spottor anchor {id} --review`"
            ));
            match reviewed_diff(res, &t, &anchor.hash, &now) {
                Ok(Some(diff)) => help.push_str(&format!("\n{diff}")),
                Ok(None) => help.push_str(" (git does not hold the reviewed content to diff)"),
                Err(e) => help.push_str(&format!(" (the diff could not be made: {e})")),
            }
            diag = diag.help(help);
            out.push(diag);
            enforcer_kind(id, role, &t, &now, &d, out);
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
                    format!("{id}: the lint enforcer {sel} is not set in the manifest; {e}"),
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
            let code = match &e {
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
    id: &RequirementId,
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
                    .help("set it to \"deny\" or \"forbid\" in the manifest's [lints]"),
                );
            }
        }
        _ => {}
    }
}
