//! `emptiness_refused_at_runtime`: empty input refused by a check where a non-empty type exists.
use std::sync::OnceLock;

use clippy_utils::diagnostics::span_lint_and_then;
use clippy_utils::is_lang_item_or_ctor;
use clippy_utils::macros::{is_panic, root_macro_call};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{Block, Expr, ExprKind, LangItem, StmtKind};
use rustc_lint::{LateContext, LateLintPass};
use rustc_middle::ty::{self, Ty};
use rustc_span::sym;
use serde::Deserialize;

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// When the repo names its non-empty types in the configuration, flags an `if x.is_empty()`
    /// (no `else` needed) on a `String`, `str`, `Vec` or slice whose block refuses the value: it
    /// holds `return Err(..)`, `return None` or a `panic!`. With no types configured it flags
    /// nothing.
    ///
    /// An `if x.is_empty()` that returns `Ok(..)`, `Some(..)` or another value (an early exit
    /// with an answer), a negated check, and checks on other collections are not flagged.
    ///
    /// Configuration, in `dylint.toml`:
    /// ```toml
    /// [emptiness_refused_at_runtime]
    /// # The repo's types that cannot be empty, named in the help text. Default empty, which
    /// # turns the lint off.
    /// non_empty_types = ["nonempty::NonEmpty", "my_crate::NonEmptyString"]
    /// ```
    ///
    /// ### Why is this bad?
    /// Parse, don't validate: when a type exists that cannot be empty, taking it moves the check
    /// to the one place the value is built, and the compiler shows every caller what it must
    /// provide. A check at run time is repeated, forgotten, and found only when it fails.
    ///
    /// ### When an expect is acceptable
    /// Only at the boundary that builds the non-empty value from outside input (a parser or a
    /// constructor), or where the value comes from a library outside the repo and is not kept
    /// (say which in the reason).
    ///
    /// ### Example
    /// ```rust,ignore
    /// pub fn mean(values: &[f64]) -> Option<f64> {
    ///     if values.is_empty() { return None; }
    ///     ..
    /// }
    /// ```
    /// Use instead: `pub fn mean(values: &NonEmpty<f64>) -> f64`.
    pub EMPTINESS_REFUSED_AT_RUNTIME,
    Deny,
    "empty input refused at run time where a non-empty type exists"
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Config {
    non_empty_types: Vec<String>,
}

fn config() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG
        .get_or_init(|| dylint_linting::config_or_default::<Config>("emptiness_refused_at_runtime"))
}

/// `true` for `String`, `str`, `Vec` and slices.
fn is_sequence<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> bool {
    match ty.peel_refs().kind() {
        ty::Str | ty::Slice(_) => true,
        ty::Adt(def, _) => {
            cx.tcx.is_lang_item(def.did(), LangItem::String)
                || cx.tcx.is_diagnostic_item(sym::Vec, def.did())
        }
        _ => false,
    }
}

/// `true` when `expr` is `Err(..)` or `None`.
fn is_refusal_value(cx: &LateContext<'_>, expr: &Expr<'_>) -> bool {
    let (path_expr, item) = match expr.kind {
        ExprKind::Call(func, _) => (func, LangItem::ResultErr),
        ExprKind::Path(_) => (expr, LangItem::OptionNone),
        _ => return false,
    };
    let ExprKind::Path(ref qpath) = path_expr.kind else {
        return false;
    };
    matches!(
        cx.qpath_res(qpath, path_expr.hir_id),
        Res::Def(DefKind::Ctor(..) | DefKind::Variant, did) if is_lang_item_or_ctor(cx, did, item)
    )
}

/// `true` when `expr` is `return Err(..)`, `return None` or a `panic!`.
fn refuses(cx: &LateContext<'_>, expr: &Expr<'_>) -> bool {
    if let ExprKind::Ret(Some(value)) = expr.kind {
        return is_refusal_value(cx, value);
    }
    root_macro_call(expr.span).is_some_and(|call| is_panic(cx, call.def_id))
}

fn block_refuses(cx: &LateContext<'_>, block: &Block<'_>) -> bool {
    block.stmts.iter().any(|stmt| match stmt.kind {
        StmtKind::Expr(expr) | StmtKind::Semi(expr) => refuses(cx, expr),
        _ => false,
    }) || block.expr.is_some_and(|expr| refuses(cx, expr))
}

impl<'tcx> LateLintPass<'tcx> for EmptinessRefusedAtRuntime {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        if expr.span.from_expansion() || config().non_empty_types.is_empty() {
            return;
        }
        let ExprKind::If(cond, then, _) = expr.kind else {
            return;
        };
        let ExprKind::MethodCall(method, receiver, [], _) = cond.peel_drop_temps().kind else {
            return;
        };
        if method.ident.name.as_str() != "is_empty"
            || !is_sequence(cx, cx.typeck_results().expr_ty(receiver))
        {
            return;
        }
        let ExprKind::Block(block, _) = then.kind else {
            return;
        };
        if !block_refuses(cx, block) {
            return;
        }
        let types = config().non_empty_types.join("`, `");
        span_lint_and_then(
            cx,
            EMPTINESS_REFUSED_AT_RUNTIME,
            cond.span,
            "empty input is refused here at run time, though a non-empty type exists",
            |diag| {
                diag.help(format!(
                    "take a non-empty type (`{types}`) so empty input cannot reach this code"
                ));
            },
        );
    }
}
