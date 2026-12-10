//! `silent_error_fallback`: a `Result`'s error turned into a fallback value and dropped.
use clippy_utils::diagnostics::span_lint_and_then;
use rustc_hir::{Expr, ExprKind, PatKind};
use rustc_lint::{LateContext, LateLintPass};
use rustc_middle::ty::{self, Ty};
use rustc_span::{Symbol, sym};

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags a `Result`'s error turned into a value without being looked at:
    /// - `Result::unwrap_or(..)` and `Result::unwrap_or_default()`;
    /// - `Result::unwrap_or_else(|_| ..)`, where the closure ignores the error (its parameter is
    ///   `_` or a `_`-prefixed name);
    /// - `Result::ok()` whose `Option` goes straight into `unwrap_or(..)`, `unwrap_or_default()` or
    ///   `unwrap_or_else(..)`.
    ///
    /// A bare `.ok()` feeding other `Option` combinators (`and_then`, `map`, `filter`, `?`) is not
    /// flagged, nor is anything on an `Option`.
    ///
    /// ### Why is this bad?
    /// The error disappears: a failed read becomes an empty string, a parse error becomes zero, and
    /// nobody learns that something went wrong.
    ///
    /// ### When an expect is acceptable
    /// Only where the error carries no information the program could act on or report, and the
    /// fallback is the documented meaning of the failure (say so in the reason).
    ///
    /// ### Example
    /// ```rust,ignore
    /// let port = text.parse::<u16>().unwrap_or(8080);
    /// ```
    /// Use instead: return or report the error, e.g. `text.parse::<u16>()?`, or match on it.
    pub SILENT_ERROR_FALLBACK,
    Deny,
    "a `Result`'s error turned into a fallback value without being looked at"
}

/// The `Result`/`Option` methods that replace a missing value with a fallback.
const FALLBACKS: [&str; 3] = ["unwrap_or", "unwrap_or_default", "unwrap_or_else"];

fn is_result<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> bool {
    matches!(ty.peel_refs().kind(), ty::Adt(adt, _) if cx.tcx.is_diagnostic_item(sym::Result, adt.did()))
}

fn is_fallback(name: Symbol) -> bool {
    FALLBACKS.contains(&name.as_str())
}

/// `true` when `arg` is a closure whose one parameter ignores its value (`_` or `_name`).
fn ignores_its_argument(cx: &LateContext<'_>, arg: &Expr<'_>) -> bool {
    let ExprKind::Closure(closure) = arg.kind else {
        return false;
    };
    let body = cx.tcx.hir_body(closure.body);
    let [param] = body.params else {
        return false;
    };
    match param.pat.kind {
        PatKind::Wild => true,
        PatKind::Binding(_, _, ident, None) => ident.as_str().starts_with('_'),
        _ => false,
    }
}

impl<'tcx> LateLintPass<'tcx> for SilentErrorFallback {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        if expr.span.from_expansion() {
            return;
        }
        let ExprKind::MethodCall(method, receiver, args, _) = expr.kind else {
            return;
        };
        if !is_fallback(method.ident.name) {
            return;
        }
        let receiver_ty = cx.typeck_results().expr_ty(receiver);
        let message = if is_result(cx, receiver_ty) {
            if method.ident.name.as_str() == "unwrap_or_else"
                && !args
                    .first()
                    .is_some_and(|arg| ignores_its_argument(cx, arg))
            {
                return;
            }
            "this drops the `Result`'s error and uses a fallback value"
        } else if let ExprKind::MethodCall(inner, inner_receiver, [], _) = receiver.kind
            && inner.ident.name.as_str() == "ok"
            && is_result(cx, cx.typeck_results().expr_ty(inner_receiver))
        {
            "`.ok()` drops the `Result`'s error, and the `Option` falls back to a default"
        } else {
            return;
        };
        span_lint_and_then(cx, SILENT_ERROR_FALLBACK, expr.span, message, |diag| {
            diag.help("return or report the error, or match on it; if the fallback is the documented meaning of the failure, `#[expect(silent_error_fallback, reason = \"..\")]`");
        });
    }
}
