//! Matching resolved calls against def paths written as strings (`proc_macro2::Span::call_site`).
use clippy_utils::paths::{PathNS, lookup_path_str};
use rustc_hir::def_id::DefId;
use rustc_hir::{Expr, ExprKind};
use rustc_lint::LateContext;
use std::sync::OnceLock;

/// The `DefId`s of `paths` (value namespace), resolved once per compilation through re-exports:
/// `syn::Error::new` finds the `new` of the `Error` that `syn` re-exports. A path whose crate the
/// compiled crate does not depend on resolves to nothing.
pub fn resolve(
    cache: &'static OnceLock<Vec<DefId>>,
    cx: &LateContext<'_>,
    paths: &[&str],
) -> &'static [DefId] {
    cache.get_or_init(|| {
        paths
            .iter()
            .flat_map(|path| lookup_path_str(cx.tcx, PathNS::Value, path))
            .collect()
    })
}

/// The arguments of `expr` when it calls, by path, a function among `callees`.
pub fn call_args<'tcx>(
    cx: &LateContext<'tcx>,
    expr: &'tcx Expr<'tcx>,
    callees: &[DefId],
) -> Option<&'tcx [Expr<'tcx>]> {
    let ExprKind::Call(callee, args) = expr.kind else {
        return None;
    };
    let ExprKind::Path(qpath) = &callee.kind else {
        return None;
    };
    let def_id = cx.qpath_res(qpath, callee.hir_id).opt_def_id()?;
    callees.contains(&def_id).then_some(args)
}
