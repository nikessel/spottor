//! `ignored_test_without_reason`: an `#[ignore]` on a test that does not say why.
//!
//! A pre-expansion lint: a non-test build drops `#[test]` functions during expansion, so the
//! attributes are read as written (see `lint_utils::test_attr`).
use clippy_utils::diagnostics::span_lint_and_then;
use lint_utils::test_attr::test_fn;
use rustc_ast::{Item, LitKind};
use rustc_lint::{EarlyContext, EarlyLintPass};
use rustc_span::sym;

dylint_linting::declare_pre_expansion_lint! {
    /// ### What it does
    /// Flags an `#[ignore]` on a test (a function with `#[test]`, `#[<path>::test]`, `#[rstest]`
    /// or `#[test_case(..)]`) that gives no reason: a bare `#[ignore]`, or `#[ignore = ".."]`
    /// whose string is empty or whitespace.
    ///
    /// ### Why is this bad?
    /// An ignored test silently stops guarding anything. The reason, shown by `cargo test`, says
    /// what must change before it runs again.
    ///
    /// ### When an expect is acceptable
    /// Never: writing the reason costs as much as writing the `expect`.
    ///
    /// ### Example
    /// ```rust,ignore
    /// #[test]
    /// #[ignore] // flagged
    /// fn fetches() {}
    ///
    /// #[test]
    /// #[ignore = "needs network"] // fine
    /// fn fetches_live() {}
    /// ```
    pub IGNORED_TEST_WITHOUT_REASON,
    Deny,
    "an `#[ignore]` on a test that gives no reason"
}

impl EarlyLintPass for IgnoredTestWithoutReason {
    fn check_item(&mut self, cx: &EarlyContext<'_>, item: &Item) {
        if test_fn(item).is_none() {
            return;
        }
        for attr in item.attrs.iter().filter(|attr| attr.has_name(sym::ignore)) {
            let has_reason = attr
                .meta()
                .and_then(|meta| meta.name_value_literal().cloned())
                .is_some_and(|lit| matches!(lit.kind, LitKind::Str(reason, _) if !reason.as_str().trim().is_empty()));
            if !has_reason {
                span_lint_and_then(
                    cx,
                    IGNORED_TEST_WITHOUT_REASON,
                    attr.span,
                    "this `#[ignore]` gives no reason",
                    |diag| {
                        diag.help("write `#[ignore = \"<what must change before it runs>\"]`");
                    },
                );
            }
        }
    }
}
