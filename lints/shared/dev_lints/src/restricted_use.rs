//! `restricted_use`: each repo's rules on where a path, type or method may be used.
use clippy_utils::diagnostics::{span_lint_and_then, span_lint_hir_and_then};
use clippy_utils::paths::{PathNS, lookup_path_str};
use lint_utils::test_code::is_in_test;
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LocalDefId};
use rustc_hir::{Expr, ExprKind, HirId, ItemKind, Node, Path, QPath};
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_span::Span;
use serde::Deserialize;
use std::sync::Mutex;

/// The suffix that makes a path entry a module wildcard.
const WILDCARD: &str = "::*";

/// The root every `allowed_in` entry starts at.
const CRATE_ROOT: &str = "crate";

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Applies the rules of the `[restricted_use]` table in `dylint.toml`. Each rule names paths
    /// that may be used only inside the modules it allows; a use anywhere else is flagged with the
    /// rule's id and reason. A path entry, written from its crate's name, is one of:
    /// - a function or method (`std::time::Instant::now`): flagged where it is called or named,
    ///   by path (`Instant::now()`, `let f = Instant::now;`) or as a method (`t.elapsed()`);
    /// - a type (`std::time::Instant`): flagged at every written mention, in a signature, a field,
    ///   an expression, a pattern or a bound (an inferred type mentions nothing);
    /// - a module wildcard (`std::net::*`): every item the module holds or re-exports, at any
    ///   depth, and the inherent methods of its types; a trait method is the trait's
    ///   (`stream.read(..)` is `std::io::Read::read`, not under `std::net`).
    ///
    /// Re-exports resolve: `std::time::Duration` is `core::time::Duration`. A path whose crate is
    /// not a dependency matches nothing. `use` items are not flagged (the uses they import are),
    /// nor is code expanded from another crate's macro.
    ///
    /// `allowed_in` lists modules as `crate::a::b`, each allowing the module and its descendants.
    /// An exception that waives nothing fails: an `allowed_in` module that exists in the crate
    /// being compiled but in which the rule never fired is flagged at the module (where several
    /// entries cover a use, the most specific one waives it). An entry naming no module of the
    /// crate is skipped: the rules are per workspace and the crates differ.
    ///
    /// `tests = "skip"` exempts test code from a rule: a `#[test]` function, an item under
    /// `#[cfg(test)]`, and integration-test files (`tests/*.rs`). The default, `"check"`, holds
    /// test code to the rule too.
    ///
    /// ```toml
    /// [restricted_use]
    /// rules = [
    ///     { id = "clock", paths = ["std::time::Instant::now", "std::time::SystemTime::now"],
    ///       allowed_in = ["crate::watchdog"], reason = "time is read only by the watchdog" },
    ///     { id = "fs-writes", paths = ["std::fs::write"], allowed_in = ["crate::store"],
    ///       reason = "only the store writes files", tests = "skip" },
    /// ]
    /// ```
    ///
    /// ### Why is this bad?
    /// Some capabilities (the clock, the network, the filesystem) are confined to one module so
    /// the rest of the code stays deterministic and testable; a use elsewhere breaks that quietly.
    /// A stale exception widens the rule for nothing.
    ///
    /// ### When an expect is acceptable
    /// Rarely: the place for an exception is the rule's `allowed_in`. An expect fits a one-off use
    /// the rule's reason does not apply to (e.g. a timing measurement in a benchmark-only
    /// function), with the reason saying why.
    ///
    /// ### Example
    /// ```rust,ignore
    /// mod handler { fn f() { let t = std::time::Instant::now(); } } // `clock` allows only watchdog
    /// ```
    /// Use instead: take the time from `crate::watchdog`, or pass it in.
    pub RESTRICTED_USE,
    Deny,
    "a restricted path is used outside the modules its rule allows"
}

/// The `[restricted_use]` table of `dylint.toml`.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    rules: Vec<Rule>,
}

/// One rule: `paths` may be used only in `allowed_in`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    id: String,
    paths: Vec<String>,
    #[serde(default)]
    allowed_in: Vec<String>,
    reason: String,
    #[serde(default)]
    tests: Tests,
}

/// Whether a rule applies to test code.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Tests {
    /// Test code is held to the rule like any other.
    #[default]
    Check,
    /// The rule is about the product's code: test code is skipped.
    Skip,
}

/// A path entry, resolved.
struct Entry {
    /// The entry as configured.
    text: String,
    /// The definitions it names; for a wildcard, the module and everything under it.
    defs: FxHashSet<DefId>,
    wildcard: bool,
}

struct ResolvedRule {
    rule: Rule,
    entries: Vec<Entry>,
    /// Per `allowed_in` entry, whether it waived a use.
    waived: Vec<bool>,
}

/// The rules of the crate being compiled. The pass is a unit struct, so its state lives here;
/// the driver compiles one crate per process and runs this pass once, on one thread.
static STATE: Mutex<Vec<ResolvedRule>> = Mutex::new(Vec::new());

fn resolve_entry(cx: &LateContext<'_>, text: &str) -> Entry {
    let mut defs = FxHashSet::default();
    if let Some(module) = text.strip_suffix(WILDCARD) {
        let roots: Vec<DefId> = lookup_path_str(cx.tcx, PathNS::Type, module)
            .into_iter()
            .filter(|did| cx.tcx.def_kind(*did) == DefKind::Mod)
            .collect();
        let mut stack = roots.clone();
        while let Some(did) = stack.pop() {
            if !defs.insert(did) || cx.tcx.def_kind(did) != DefKind::Mod {
                continue;
            }
            let children = match did.as_local() {
                Some(local) => cx.tcx.module_children_local(local),
                None => cx.tcx.module_children(did),
            };
            // What the module holds: its own items, and what it re-exports publicly (a private
            // `use` only borrows a name and would pull in, say, all of `std::io`).
            stack.extend(children.iter().filter_map(|child| {
                let did = child.res.opt_def_id()?;
                let own = roots.iter().any(|root| cx.tcx.is_descendant_of(did, *root));
                (own || child.vis.is_public()).then_some(did)
            }));
        }
        return Entry {
            text: text.to_owned(),
            defs,
            wildcard: true,
        };
    }
    for ns in [PathNS::Type, PathNS::Value] {
        defs.extend(lookup_path_str(cx.tcx, ns, text));
    }
    Entry {
        text: text.to_owned(),
        defs,
        wildcard: false,
    }
}

/// What a use of a definition is a use of.
struct Subjects {
    /// The definition, and the item a constructor builds.
    own: Vec<DefId>,
    /// The type of an inherent method, when the use does not write the type itself; only a
    /// wildcard counts it (a type entry is matched by written mentions).
    self_ty: Option<DefId>,
}

fn subjects(cx: &LateContext<'_>, did: DefId, with_self_ty: bool) -> Subjects {
    let tcx = cx.tcx;
    let mut own = vec![did];
    if let DefKind::Ctor(..) = tcx.def_kind(did)
        && let Some(parent) = tcx.opt_parent(did)
    {
        own.push(parent);
    }
    let self_ty = with_self_ty
        .then(|| tcx.inherent_impl_of_assoc(did))
        .flatten()
        .and_then(|impl_did| tcx.type_of(impl_did).skip_binder().ty_adt_def())
        .map(|adt| adt.did());
    Subjects { own, self_ty }
}

impl Entry {
    fn matches(&self, cx: &LateContext<'_>, subjects: &Subjects) -> bool {
        if !self.wildcard {
            return subjects.own.iter().any(|did| self.defs.contains(did));
        }
        subjects
            .own
            .iter()
            .chain(&subjects.self_ty)
            .flat_map(|&did| std::iter::successors(Some(did), |d| cx.tcx.opt_parent(*d)))
            .any(|did| self.defs.contains(&did))
    }
}

/// The path of the module `module` of the local crate, as `crate::a::b`.
fn module_path(cx: &LateContext<'_>, module: LocalDefId) -> String {
    let mut path = String::from(CRATE_ROOT);
    for segment in cx.tcx.def_path(module.to_def_id()).data {
        path.push_str("::");
        match segment.data.get_opt_name() {
            Some(name) => path.push_str(name.as_str()),
            None => path.push('_'),
        }
    }
    path
}

fn covers(allowed: &str, module: &str) -> bool {
    module == allowed
        || module
            .strip_prefix(allowed)
            .is_some_and(|rest| rest.starts_with("::"))
}

fn check_use(cx: &LateContext<'_>, hir_id: HirId, span: Span, did: DefId, with_self_ty: bool) {
    if span.in_external_macro(cx.sess().source_map()) {
        return;
    }
    let subjects = subjects(cx, did, with_self_ty);
    let mut state = STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut module = None;
    let mut in_test = None;
    for resolved in state.iter_mut() {
        if resolved.rule.tests == Tests::Skip
            && *in_test.get_or_insert_with(|| is_in_test(cx.tcx, hir_id))
        {
            continue;
        }
        let Some(entry) = resolved
            .entries
            .iter()
            .find(|entry| entry.matches(cx, &subjects))
        else {
            continue;
        };
        let module = module
            .get_or_insert_with(|| module_path(cx, cx.tcx.parent_module(hir_id).to_local_def_id()));
        let waiver = resolved
            .rule
            .allowed_in
            .iter()
            .enumerate()
            .filter(|(_, allowed)| covers(allowed, module))
            .max_by_key(|(_, allowed)| allowed.len())
            .map(|(at, _)| at);
        if let Some(at) = waiver {
            resolved.waived[at] = true;
            continue;
        }
        let rule = &resolved.rule;
        let used = if entry.wildcard {
            let path = with_no_trimmed_paths!(cx.tcx.def_path_str(did));
            format!("`{path}` (under `{}`)", entry.text)
        } else {
            format!("`{}`", entry.text)
        };
        let allowed = if rule.allowed_in.is_empty() {
            "no module".to_owned()
        } else {
            format!("`{}`", rule.allowed_in.join("`, `"))
        };
        span_lint_and_then(
            cx,
            RESTRICTED_USE,
            span,
            format!(
                "{used} is used in `{module}`; rule `{}` allows it only in {allowed}",
                rule.id
            ),
            |diag| {
                diag.note(format!("rule `{}`: {}", rule.id, rule.reason));
            },
        );
    }
}

fn in_use_item(cx: &LateContext<'_>, hir_id: HirId) -> bool {
    matches!(cx.tcx.hir_node(hir_id), Node::Item(item) if matches!(item.kind, ItemKind::Use(..)))
}

impl<'tcx> LateLintPass<'tcx> for RestrictedUse {
    fn check_crate(&mut self, cx: &LateContext<'tcx>) {
        let config = dylint_linting::config_or_default::<Config>("restricted_use");
        let rules = config
            .rules
            .into_iter()
            .map(|rule| ResolvedRule {
                entries: rule
                    .paths
                    .iter()
                    .map(|path| resolve_entry(cx, path))
                    .collect(),
                waived: vec![false; rule.allowed_in.len()],
                rule,
            })
            .collect();
        *STATE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = rules;
    }

    fn check_path(&mut self, cx: &LateContext<'tcx>, path: &Path<'tcx>, hir_id: HirId) {
        if let Res::Def(_, did) = path.res
            && !in_use_item(cx, hir_id)
        {
            check_use(cx, hir_id, path.span, did, true);
        }
    }

    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        match &expr.kind {
            // `Type::method`: the written type is a mention of its own, so only the method counts.
            ExprKind::Path(qpath @ QPath::TypeRelative(..)) => {
                if let Some(did) = cx.qpath_res(qpath, expr.hir_id).opt_def_id() {
                    check_use(cx, expr.hir_id, expr.span, did, false);
                }
            }
            ExprKind::MethodCall(segment, ..) => {
                if let Some(did) = cx.typeck_results().type_dependent_def_id(expr.hir_id) {
                    check_use(cx, expr.hir_id, segment.ident.span, did, true);
                }
            }
            _ => {}
        }
    }

    fn check_crate_post(&mut self, cx: &LateContext<'tcx>) {
        let state = std::mem::take(
            &mut *STATE
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        if state
            .iter()
            .all(|resolved| resolved.waived.iter().all(|waived| *waived))
        {
            return;
        }
        let modules: FxHashMap<String, LocalDefId> = std::iter::once(CRATE_DEF_ID)
            .chain(
                cx.tcx
                    .hir_crate_items(())
                    .definitions()
                    .filter(|did| cx.tcx.def_kind(*did) == DefKind::Mod),
            )
            .map(|did| (module_path(cx, did), did))
            .collect();
        for resolved in &state {
            let rule = &resolved.rule;
            for (allowed, waived) in rule.allowed_in.iter().zip(&resolved.waived) {
                let Some(&module) = modules.get(allowed.as_str()).filter(|_| !waived) else {
                    continue;
                };
                span_lint_hir_and_then(
                    cx,
                    RESTRICTED_USE,
                    cx.tcx.local_def_id_to_hir_id(module),
                    cx.tcx.def_span(module),
                    format!(
                        "rule `{}` allows `{allowed}`, where it never fires",
                        rule.id
                    ),
                    |diag| {
                        diag.help(format!(
                            "remove `{allowed}` from the `allowed_in` of rule `{}`",
                            rule.id
                        ));
                        diag.note(format!("rule `{}`: {}", rule.id, rule.reason));
                    },
                );
            }
        }
    }
}
