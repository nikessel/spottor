//! `call_site_error`: `syn::Error::new` does not use `Span::call_site()`.
use crate::def_paths::{call_args, resolve};
use clippy_utils::diagnostics::span_lint_and_then;
use rustc_hir::def_id::DefId;
use rustc_hir::{Expr, ExprKind};
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_span::sym;
use std::sync::OnceLock;

/// The constructor whose span argument is checked (`new_spanned` takes tokens, never a span).
const ERROR_NEW: &[&str] = &["syn::Error::new"];

/// The call-site span constructors.
const CALL_SITE: &[&str] = &[
    "proc_macro2::Span::call_site",
    "proc_macro::Span::call_site",
];

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags a call to `syn::Error::new` whose first (span) argument is written as a direct call
    /// to `proc_macro2::Span::call_site()`, or to `proc_macro::Span::call_site()` converted in
    /// place (`.into()`, `Span::from(..)`). A span taken from a token or syntax node, held in a
    /// variable, or passed through `Error::new_spanned` is left alone; so is a variable that
    /// happens to hold a call-site span.
    ///
    /// ### Why is this bad?
    /// A call-site span points the compile error at the whole macro invocation (the derive line)
    /// instead of the field, attribute or token at fault, so the user cannot see what to fix.
    ///
    /// ### When an expect is acceptable
    /// When the error is about the invocation as a whole and no input token describes it better,
    /// e.g. a derive on an empty input with no tokens to point at. The reason says so.
    ///
    /// ### Example
    /// ```rust,ignore
    /// syn::Error::new(Span::call_site(), "expected a named field")
    /// ```
    /// Use instead: `syn::Error::new(field.span(), ..)` or `syn::Error::new_spanned(&field, ..)`.
    pub CALL_SITE_ERROR,
    Deny,
    "`syn::Error::new` points at the whole macro call"
}

/// `expr` without one in-place conversion, `x.into()` or `T::from(x)`.
fn peel_conversion<'tcx>(cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) -> &'tcx Expr<'tcx> {
    let (did, inner) = match expr.kind {
        ExprKind::MethodCall(_, receiver, [], _) => (
            cx.typeck_results().type_dependent_def_id(expr.hir_id),
            receiver,
        ),
        ExprKind::Call(callee, [arg]) => match &callee.kind {
            ExprKind::Path(qpath) => (cx.qpath_res(qpath, callee.hir_id).opt_def_id(), arg),
            _ => return expr,
        },
        _ => return expr,
    };
    let conversion = did
        .and_then(|did| cx.tcx.trait_of_assoc(did))
        .is_some_and(|tr| {
            cx.tcx.is_diagnostic_item(sym::Into, tr) || cx.tcx.is_diagnostic_item(sym::From, tr)
        });
    if conversion { inner } else { expr }
}

static ERROR_NEW_IDS: OnceLock<Vec<DefId>> = OnceLock::new();
static CALL_SITE_IDS: OnceLock<Vec<DefId>> = OnceLock::new();

impl<'tcx> LateLintPass<'tcx> for CallSiteError {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        if expr.span.in_external_macro(cx.sess().source_map()) {
            return;
        }
        let Some([span, ..]) = call_args(cx, expr, resolve(&ERROR_NEW_IDS, cx, ERROR_NEW)) else {
            return;
        };
        if call_args(
            cx,
            peel_conversion(cx, span),
            resolve(&CALL_SITE_IDS, cx, CALL_SITE),
        )
        .is_none()
        {
            return;
        }
        span_lint_and_then(
            cx,
            CALL_SITE_ERROR,
            span.span,
            "`syn::Error::new` with `Span::call_site()` points at the whole macro call",
            |diag| {
                diag.help("take the span of the token at fault, or use `syn::Error::new_spanned`");
            },
        );
    }
}
