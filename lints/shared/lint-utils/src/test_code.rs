//! Where test code is: clippy_utils' test predicates, widened so that Cargo integration-test files
//! and modules under a `cfg` naming a testing feature count as tests.
use clippy_utils::{is_in_cfg_test, is_in_test_function};
use rustc_hir::HirId;
use rustc_hir::attrs::CfgEntry;
use rustc_hir::find_attr;
use rustc_middle::ty::TyCtxt;
use rustc_span::sym;

/// clippy_utils' `is_in_test`, plus Cargo integration-test files.
pub fn is_in_test(tcx: TyCtxt<'_>, hir_id: HirId) -> bool {
    is_in_test_function(tcx, hir_id)
        || is_in_cfg_test(tcx, hir_id)
        || is_in_integration_test_file(tcx, hir_id)
}

/// Returns `true` when `hir_id`'s source file is a Cargo integration-test file.
///
/// Cargo places integration tests in `<package>/tests/*.rs` and compiles each as
/// a separate test binary. Helper functions in these files have no `#[test]` attribute,
/// so `is_in_test_function` misses them.
///
/// Detection: any path component is `tests` and is NOT immediately followed by `src`. Only the
/// part of the path below the working directory counts, so a checkout under a directory named
/// `tests` is not all test code.
/// The `src` exclusion handles library crates whose directory path contains "tests"
/// (e.g. `crates/app/tests/src/lib.rs`).
///
/// Files in `#[cfg(test)]` source modules under `src/tests/` already have
/// `is_in_cfg_test` return `true`, so the redundant match there is harmless.
fn is_in_integration_test_file(tcx: TyCtxt<'_>, hir_id: HirId) -> bool {
    // Use the owning item's def_span rather than the expression's span.
    // Expression spans can be synthetic/macro-expansion spans that don't
    // point to the user's source file; def_span always does.
    let span = tcx.def_span(hir_id.owner.def_id.to_def_id());
    let rustc_span::FileName::Real(real) = tcx.sess.source_map().span_to_filename(span) else {
        return false;
    };
    let Some(path) = real.local_path() else {
        return false;
    };
    let source_map = tcx.sess.source_map();
    let path = source_map
        .working_dir()
        .local_path()
        .and_then(|cwd| path.strip_prefix(cwd).ok())
        .unwrap_or(path);
    let components: Vec<_> = path.components().map(|c| c.as_os_str()).collect();
    // `tests` must have a following component (a file or directory), and neither neighbour may be
    // `src`: `app/tests/src` is a library crate's path, `src/tests/sub` a source module. A
    // leading `tests` (relative to the working directory) has no preceding neighbour.
    components.iter().enumerate().any(|(i, c)| {
        *c == "tests"
            && i + 1 < components.len()
            && components[i + 1] != "src"
            && (i == 0 || components[i - 1] != "src")
    })
}

/// Like [`is_in_test`], but also returns `true` when the node is inside an item gated by a
/// `#[cfg(...)]` naming `feature = "<name>"` for one of `testing_features`, as in
/// `#[cfg(any(test, feature = "testing"))]` on shared mock and fixture modules.
pub fn is_in_test_or_testing(tcx: TyCtxt<'_>, hir_id: HirId, testing_features: &[String]) -> bool {
    if is_in_test(tcx, hir_id) {
        return true;
    }
    tcx.hir_parent_id_iter(hir_id).any(|parent_id| {
        if let Some(cfgs) = find_attr!(tcx.hir_attrs(parent_id), CfgTrace(cfgs) => cfgs) {
            cfgs.iter()
                .any(|(cfg, _)| cfg_entry_names_feature(cfg, testing_features))
        } else {
            false
        }
    })
}

/// Any `feature = "<name>"` leaf counts, wherever it sits in `all`/`any`/`not`.
fn cfg_entry_names_feature(entry: &CfgEntry, testing_features: &[String]) -> bool {
    match entry {
        CfgEntry::All(subs, _) | CfgEntry::Any(subs, _) => subs
            .iter()
            .any(|sub| cfg_entry_names_feature(sub, testing_features)),
        CfgEntry::Not(sub, _) => cfg_entry_names_feature(sub, testing_features),
        CfgEntry::NameValue {
            name,
            value: Some(value),
            ..
        } => {
            *name == sym::feature
                && testing_features
                    .iter()
                    .any(|feature| value.as_str() == feature.as_str())
        }
        _ => false,
    }
}
