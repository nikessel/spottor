//! `error_message_branch`: code that compares or matches on an error's message text.
use clippy_utils::diagnostics::span_lint_and_then;
use clippy_utils::expr_or_init;
use clippy_utils::macros::macro_backtrace;
use clippy_utils::ty::implements_trait;
use clippy_utils::visitors::for_each_expr;
use lint_utils::test_code::is_in_test;
use rustc_ast::LitKind;
use rustc_hir::{BinOpKind, Expr, ExprKind, PatExprKind, PatKind};
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_middle::ty::Ty;
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_span::sym;
use std::ops::ControlFlow;

/// Methods that give an error's message: `e.to_string()`, `e.description()`, `e.message()`.
const MESSAGE_METHODS: &[&str] = &["to_string", "description", "message"];

/// String predicates whose receiver is compared with their argument.
const STRING_PREDICATES: &[&str] = &[
    "contains",
    "starts_with",
    "ends_with",
    "matches",
    "eq",
    "ne",
];

/// Methods that keep a string's text, peeled off before looking for the message.
const TEXT_PRESERVING_METHODS: &[&str] = &[
    "as_str",
    "as_ref",
    "deref",
    "trim",
    "to_lowercase",
    "to_ascii_lowercase",
];

/// The type whose `new_display` builds a `format!` argument shown with `{}`.
const FORMAT_ARGUMENT_TYPE: &str = "core::fmt::rt::Argument";

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags, outside test code (`lint_utils::test_code::is_in_test`), a comparison of an
    /// error's message:
    /// - `==`/`!=` with a message on either side;
    /// - `.contains(..)`, `.starts_with(..)`, `.ends_with(..)`, `.matches(..)`, `.eq(..)`,
    ///   `.ne(..)` called on a message;
    /// - a `match` on a message with a string literal arm.
    ///
    /// A message is `e.to_string()`, `e.description()`, `e.message()` or a `format!` showing `e`
    /// with `{}`, where `e`'s type (through references and `Box`) implements
    /// `std::error::Error`; also through `&`, `.as_str()`, `.as_ref()`, `.trim()`,
    /// `.to_lowercase()`, and an immutable local bound to one. Regex matching is out of scope;
    /// comparisons written inside macro expansions (`assert_eq!`) are not flagged.
    ///
    /// ### Why is this bad?
    /// Messages are for people and change freely; code that branches on them breaks silently
    /// when one is reworded. Match on the error's type or kind instead.
    ///
    /// ### When an expect is acceptable
    /// An error from a dependency that exposes nothing but its message, with the reason naming
    /// the dependency.
    ///
    /// ### Example
    /// ```rust,ignore
    /// if err.to_string().contains("not found") { .. } // flagged
    /// if err.kind() == ErrorKind::NotFound { .. } // fine
    /// ```
    pub ERROR_MESSAGE_BRANCH,
    Deny,
    "code that branches on an error's message text"
}

/// Returns `true` when `ty`, through references and `Box`, implements `std::error::Error`.
fn is_error<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> bool {
    let Some(error) = cx.tcx.get_diagnostic_item(clippy_utils::sym::Error) else {
        return false;
    };
    let mut ty = ty.peel_refs();
    while ty.is_box() {
        ty = ty.expect_boxed_ty().peel_refs();
    }
    implements_trait(cx, ty, error, &[])
}

/// Returns `true` when `expr` is a `format!` call with an error shown by `{}`.
fn is_formatted_error<'tcx>(cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) -> bool {
    let is_format = macro_backtrace(expr.span)
        .next()
        .is_some_and(|mac| cx.tcx.is_diagnostic_item(sym::format_macro, mac.def_id));
    if !is_format {
        return false;
    }
    for_each_expr(cx.tcx, expr, |sub| {
        if let ExprKind::Call(callee, [arg]) = sub.kind
            && let ExprKind::Path(qpath) = &callee.kind
            && let Some(def_id) = cx.qpath_res(qpath, callee.hir_id).opt_def_id()
            && cx.tcx.item_name(def_id) == sym::new_display
            && let Some(imp) = cx.tcx.impl_of_assoc(def_id)
            && let Some(adt) = cx
                .tcx
                .type_of(imp)
                .instantiate_identity()
                .skip_norm_wip()
                .ty_adt_def()
            && with_no_trimmed_paths!(cx.tcx.def_path_str(adt.did())) == FORMAT_ARGUMENT_TYPE
            && is_error(cx, cx.typeck_results().expr_ty(arg))
        {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    })
    .is_some()
}

/// Returns `true` when `expr` is an error's message, possibly borrowed, sliced or trimmed.
fn is_message<'tcx>(cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) -> bool {
    let mut expr = expr;
    loop {
        expr = expr_or_init(cx, expr);
        match expr.kind {
            ExprKind::AddrOf(_, _, inner) => expr = inner,
            ExprKind::MethodCall(seg, receiver, [], _)
                if TEXT_PRESERVING_METHODS.contains(&seg.ident.as_str()) =>
            {
                expr = receiver;
            }
            ExprKind::MethodCall(seg, receiver, [], _)
                if MESSAGE_METHODS.contains(&seg.ident.as_str()) =>
            {
                return is_error(cx, cx.typeck_results().expr_ty(receiver));
            }
            _ => return is_formatted_error(cx, expr),
        }
    }
}

fn is_str_lit_pat(pat: &rustc_hir::Pat<'_>) -> bool {
    match pat.kind {
        PatKind::Expr(lit) => matches!(
            lit.kind,
            PatExprKind::Lit { lit, .. } if matches!(lit.node, LitKind::Str(..))
        ),
        PatKind::Or(pats) => pats.iter().any(is_str_lit_pat),
        _ => false,
    }
}

impl<'tcx> LateLintPass<'tcx> for ErrorMessageBranch {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        if expr.span.from_expansion() {
            return;
        }
        let flagged = match expr.kind {
            ExprKind::Binary(op, left, right)
                if matches!(op.node, BinOpKind::Eq | BinOpKind::Ne) =>
            {
                is_message(cx, left) || is_message(cx, right)
            }
            ExprKind::MethodCall(seg, receiver, [_], _)
                if STRING_PREDICATES.contains(&seg.ident.as_str()) =>
            {
                is_message(cx, receiver)
            }
            ExprKind::Match(scrutinee, arms, _) => {
                arms.iter().any(|arm| is_str_lit_pat(arm.pat)) && is_message(cx, scrutinee)
            }
            _ => false,
        };
        if !flagged
            || expr.span.in_external_macro(cx.sess().source_map())
            || is_in_test(cx.tcx, expr.hir_id)
        {
            return;
        }
        let span = match expr.kind {
            ExprKind::Match(scrutinee, ..) => expr.span.with_hi(scrutinee.span.hi()),
            _ => expr.span,
        };
        span_lint_and_then(
            cx,
            ERROR_MESSAGE_BRANCH,
            span,
            "this branches on an error's message text",
            |diag| {
                diag.help("match on the error's type or kind; messages are for people");
            },
        );
    }
}
