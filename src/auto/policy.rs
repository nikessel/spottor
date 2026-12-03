//! What the risk policies change in the checks: the level a diagnostic is reported at, and the
//! evidence a decision under a policy needs (grounds of some confidence, the owner's own call).
//! The ceilings and working modes of the policies are in [`super::ceiling`], the interval of
//! review in the review area, and the context a decision needs in the model's checks.

use crate::diag::{Code, Ctx, Diagnostic, Level, Leveled, Levels, Registry, Subject};
use crate::model::Spec;
use crate::model::id::ItemId;
use crate::model::kinds::Risk;
use crate::model::policy::{Policy, reaching};
use crate::model::spec::ItemRef;
use crate::store::layout::item_path;
use crate::view::text::risk;

/// Register the passes.
pub fn register(r: &mut Registry) {
    r.register("auto-policy-grounds", grounds_below_policy);
    r.register("auto-policy-owner", decided_for_owner);
}

/// The policy that reaches what a diagnostic is about: an item's (its area's risk, and a
/// requirement's own), an area's (its risk); none for a file or the spec.
fn of_subject(spec: &Spec, subject: &Subject) -> Option<Policy> {
    match subject {
        Subject::Item(id) => Some(reaching(spec, id)),
        Subject::Area(code) => spec
            .areas
            .get(code)
            .and_then(|e| spec.file.policies.get(&e.area.risk))
            .cloned(),
        Subject::File(_) | Subject::Spec => None,
    }
}

/// The level the policies of its subject raise a diagnostic to, if they raise it: by their lints,
/// and a decision's missing context to an error where a policy asks for full context.
pub fn raise(spec: &Spec, d: &Diagnostic) -> Option<Level> {
    let policy = of_subject(spec, &d.subject)?;
    let full = d.code == Code::MissingContext
        && policy.evidence.full_context
        && matches!(&d.subject, Subject::Item(ItemId::Decision(_)));
    let by_context = full.then_some(Level::Deny);
    policy.raise(d.code).max(by_context)
}

/// Give each diagnostic its level: the configuration's, raised where a policy of its subject
/// raises it; those at allow are dropped. Without a spec (one that does not read), the
/// configuration's alone.
pub fn leveled(levels: &Levels, spec: Option<&Spec>, diags: Vec<Diagnostic>) -> Vec<Leveled> {
    match spec {
        Some(s) => levels.apply_with(diags, |d| raise(s, d)),
        None => levels.apply(diags),
    }
}

/// The level of a diagnostic, its policy counted.
pub fn level_of(levels: &Levels, spec: &Spec, d: &Diagnostic) -> Level {
    levels.level_with(d.code, raise(spec, d))
}

/// The live decisions, each with the policy that reaches it.
fn decisions(spec: &Spec) -> impl Iterator<Item = (ItemId, ItemRef<'_>, Policy)> + '_ {
    spec.decisions.iter().filter_map(|(id, d)| {
        if d.core.status.is_retired() {
            return None;
        }
        let id = ItemId::Decision(id.clone());
        let policy = reaching(spec, &id);
        Some((id, ItemRef::Decision(d), policy))
    })
}

/// The levels whose policy sets what `pick` reads, in words: `high`, or `high and critical`.
fn levels_setting(spec: &Spec, id: &ItemId, pick: impl Fn(&Policy) -> bool) -> String {
    let words: Vec<&str> = crate::model::policy::levels_of(spec, id)
        .into_iter()
        .filter(|r| spec.file.policies.get(r).is_some_and(&pick))
        .map(|r: Risk| risk(r))
        .collect();
    words.join(" and ")
}

/// Each live decision under a policy that asks for grounds of some confidence, resting on an
/// assumption or a report graded below it.
pub fn grounds_below_policy(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, item, policy) in decisions(spec) {
        let (Some(least), ItemRef::Decision(d)) = (policy.evidence.grounds, item) else {
            continue;
        };
        for (ground, _) in d.grounds.items() {
            let Some(confidence) = spec
                .item(&ground)
                .and_then(|g| g.assessment())
                .map(|a| a.confidence())
            else {
                continue;
            };
            if confidence >= least {
                continue;
            }
            let levels = levels_setting(spec, &id, |p| p.evidence.grounds.is_some());
            out.push(
                Diagnostic::new(
                    Code::GroundsBelowPolicy,
                    Subject::Item(id.clone()),
                    format!(
                        "{id} rests on {ground}, of confidence {}, below the {} its policy of risk {levels} asks for",
                        confidence.as_str(),
                        least.as_str()
                    ),
                )
                .at(ctx.spec_dir.join(item_path(&id)))
                .help(format!(
                    "raise the grade of {ground} with evidence, or rest {id} on other grounds; the policy is the owner's to change"
                )),
            );
        }
    }
    out
}

/// Each live decision taken on the owner's behalf under a policy that asks the owner to take
/// every decision.
pub fn decided_for_owner(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, item, policy) in decisions(spec) {
        let ItemRef::Decision(d) = item else { continue };
        let Some(behalf) = &d.on_behalf else { continue };
        if !policy.evidence.owner_decides {
            continue;
        }
        let levels = levels_setting(spec, &id, |p| p.evidence.owner_decides);
        out.push(
            Diagnostic::new(
                Code::DecidedForOwner,
                Subject::Item(id.clone()),
                format!(
                    "{id} was taken on behalf of {}, where its policy of risk {levels} asks the owner to decide",
                    behalf.of
                ),
            )
            .at(ctx.spec_dir.join(item_path(&id)))
            .help(format!(
                "put {id} to the owner, and record their ruling in a decision that supersedes it"
            )),
        );
    }
    out
}
