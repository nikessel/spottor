//! `real_sleep_in_test`: test code that sleeps or reads the real clock.
use clippy_utils::diagnostics::span_lint_and_then;
use lint_utils::test_code::is_in_test;
use rustc_hir::{Expr, ExprKind};
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_middle::ty::print::with_no_trimmed_paths;

/// The functions that sleep or read the real clock, by def path.
const REAL_TIME_PATHS: &[&str] = &[
    "std::thread::sleep",
    "tokio::time::sleep",
    "std::time::Instant::now",
    "std::time::SystemTime::now",
];

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags a use (a call, or the function as a value) of `std::thread::sleep`,
    /// `tokio::time::sleep`, `std::time::Instant::now` or `std::time::SystemTime::now` in test
    /// code: a `#[test]` function, a `#[cfg(test)]` module, or a Cargo integration-test file
    /// (`lint_utils::test_code::is_in_test`).
    ///
    /// ### Why is this bad?
    /// A test that sleeps is slow and, against a deadline, flaky; one that reads the clock gets a
    /// different input on every run. Inject a clock, or use a paused runtime clock.
    ///
    /// ### When an expect is acceptable
    /// A test of the real-clock adapter itself (the one place that must call `now`), or a test
    /// that measures wall time on purpose, with the reason naming it.
    ///
    /// ### Example
    /// ```rust,ignore
    /// #[test]
    /// fn expires() {
    ///     std::thread::sleep(Duration::from_secs(1)); // flagged
    ///     clock.advance(Duration::from_secs(1)); // fine: a fake clock
    /// }
    /// ```
    pub REAL_SLEEP_IN_TEST,
    Deny,
    "a test that sleeps or reads the real clock"
}

impl<'tcx> LateLintPass<'tcx> for RealSleepInTest {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'_>) {
        let ExprKind::Path(qpath) = &expr.kind else {
            return;
        };
        if expr.span.in_external_macro(cx.sess().source_map()) {
            return;
        }
        let Some(def_id) = cx.qpath_res(qpath, expr.hir_id).opt_def_id() else {
            return;
        };
        let path = with_no_trimmed_paths!(cx.tcx.def_path_str(def_id));
        if !REAL_TIME_PATHS.contains(&path.as_str()) || !is_in_test(cx.tcx, expr.hir_id) {
            return;
        }
        span_lint_and_then(
            cx,
            REAL_SLEEP_IN_TEST,
            expr.span,
            format!("this test calls `{path}`"),
            |diag| {
                diag.help("inject a clock and advance it, or use a paused runtime clock");
            },
        );
    }
}
