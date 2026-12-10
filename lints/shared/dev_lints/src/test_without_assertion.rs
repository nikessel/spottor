//! `test_without_assertion`: a test whose body asserts nothing.
//!
//! A pre-expansion lint: a non-test build drops `#[test]` functions during expansion, and macro
//! calls are still visible by name (see `lint_utils::test_attr`).
use clippy_utils::diagnostics::span_lint_and_then;
use lint_utils::test_attr::test_fn;
use rustc_ast::token::TokenKind;
use rustc_ast::tokenstream::{TokenStream, TokenTree};
use rustc_ast::visit::{self, Visitor};
use rustc_ast::{Expr, ExprKind, Item, MacCall};
use rustc_lint::{EarlyContext, EarlyLintPass};
use rustc_span::sym;
use serde::Deserialize;
use std::sync::OnceLock;

/// Macro name prefixes that assert: `assert!`, `assert_eq!`, `assert_ne!`, `assert_matches!`,
/// `insta::assert_*_snapshot!` and any other `assert*!`, and `debug_assert*!`.
const ASSERTION_MACRO_PREFIXES: &[&str] = &["assert", "debug_assert"];

/// A method that asserts by itself: `assert_cmd`'s `.assert()`.
const ASSERTION_METHOD: &str = "assert";

/// trybuild: `TestCases::new()` and its checks.
const TRYBUILD_TYPE: &str = "TestCases";
const TRYBUILD_CHECKS: &[&str] = &["compile_fail", "pass"];

dylint_linting::declare_pre_expansion_lint! {
    /// ### What it does
    /// Flags a test (a function with `#[test]`, `#[<path>::test]`, `#[rstest]` or
    /// `#[test_case(..)]`) whose body, closures included and nested items excluded, has none of:
    /// - a macro call whose name starts with `assert` or `debug_assert` (`assert!`, `assert_eq!`,
    ///   `assert_matches!`, `insta::assert_snapshot!`, ...), also inside another macro's tokens;
    /// - a call to a function or method whose name starts with one of `extra_assertion_prefixes`
    ///   (helper assertions such as `assert_valid(x)`), or a `.assert()` method call (`assert_cmd`);
    /// - trybuild: a `TestCases::new()` call and a `.compile_fail(..)` or `.pass(..)` call.
    ///
    /// A test with `#[should_panic]` asserts by its attribute. A `?`-returning test ending in
    /// `Ok(())` does not assert by that alone, nor does `.unwrap()`.
    ///
    /// Counting helper calls by name is a deliberate widening: a project's assertion helpers
    /// would otherwise all need an `expect`.
    ///
    /// Configuration (`dylint.toml`):
    /// ```toml
    /// [test_without_assertion]
    /// # Name prefixes of helper functions and methods that assert. Replaces the default.
    /// extra_assertion_prefixes = ["assert_", "check_"]
    /// ```
    ///
    /// ### Why is this bad?
    /// A test that asserts nothing passes whatever the code does, except panic: it reads as
    /// coverage it does not give.
    ///
    /// ### When an expect is acceptable
    /// A smoke test whose only claim is "this does not panic", with the reason saying so.
    ///
    /// ### Example
    /// ```rust,ignore
    /// #[test]
    /// fn parses() { // flagged
    ///     let _ = parse("1");
    /// }
    ///
    /// #[test]
    /// fn parses_one() { // fine
    ///     assert_eq!(parse("1"), Ok(1));
    /// }
    /// ```
    pub TEST_WITHOUT_ASSERTION,
    Deny,
    "a test that asserts nothing"
}

#[derive(Deserialize)]
#[serde(default)]
struct Config {
    extra_assertion_prefixes: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            extra_assertion_prefixes: vec!["assert_".to_owned(), "check_".to_owned()],
        }
    }
}

fn config() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(|| dylint_linting::config_or_default::<Config>("test_without_assertion"))
}

fn is_assertion_macro_name(name: &str) -> bool {
    ASSERTION_MACRO_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

/// Returns `true` when `tokens` hold an `<assertion macro>!` call, at any depth.
fn tokens_assert(tokens: &TokenStream) -> bool {
    let mut previous_assert_ident = false;
    for tree in tokens.iter() {
        match tree {
            TokenTree::Token(token, _) => {
                if previous_assert_ident && token.kind == TokenKind::Bang {
                    return true;
                }
                previous_assert_ident = token
                    .ident()
                    .is_some_and(|(ident, _)| is_assertion_macro_name(ident.as_str()));
            }
            TokenTree::Delimited(_, _, _, inner) => {
                if tokens_assert(inner) {
                    return true;
                }
                previous_assert_ident = false;
            }
        }
    }
    false
}

#[derive(Default)]
struct Finder {
    prefixes: &'static [String],
    asserts: bool,
    trybuild_new: bool,
    trybuild_check: bool,
}

impl Finder {
    fn is_helper(&self, name: &str) -> bool {
        self.prefixes
            .iter()
            .any(|prefix| name.starts_with(prefix.as_str()))
    }
}

impl<'ast> Visitor<'ast> for Finder {
    fn visit_item(&mut self, _item: &'ast Item) {
        // A nested item is not the test's body.
    }

    fn visit_mac_call(&mut self, mac: &'ast MacCall) {
        let named = mac
            .path
            .segments
            .last()
            .is_some_and(|seg| is_assertion_macro_name(seg.ident.as_str()));
        if named || tokens_assert(&mac.args.tokens) {
            self.asserts = true;
        }
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        match &expr.kind {
            ExprKind::Call(func, _) => {
                if let ExprKind::Path(_, path) = &func.kind {
                    let segs = &path.segments;
                    if segs
                        .last()
                        .is_some_and(|seg| self.is_helper(seg.ident.as_str()))
                    {
                        self.asserts = true;
                    }
                    if let [.., ty, func] = &segs[..]
                        && ty.ident.as_str() == TRYBUILD_TYPE
                        && func.ident.name == sym::new
                    {
                        self.trybuild_new = true;
                    }
                }
            }
            ExprKind::MethodCall(call) => {
                let name = call.seg.ident.as_str();
                if name == ASSERTION_METHOD || self.is_helper(name) {
                    self.asserts = true;
                }
                if TRYBUILD_CHECKS.contains(&name) {
                    self.trybuild_check = true;
                }
            }
            _ => {}
        }
        visit::walk_expr(self, expr);
    }
}

impl EarlyLintPass for TestWithoutAssertion {
    fn check_item(&mut self, cx: &EarlyContext<'_>, item: &Item) {
        let Some(func) = test_fn(item) else {
            return;
        };
        if item
            .attrs
            .iter()
            .any(|attr| attr.has_name(sym::should_panic))
        {
            return;
        }
        let Some(body) = &func.body else {
            return;
        };
        let mut finder = Finder {
            prefixes: &config().extra_assertion_prefixes,
            ..Finder::default()
        };
        finder.visit_block(body);
        if finder.asserts || (finder.trybuild_new && finder.trybuild_check) {
            return;
        }
        span_lint_and_then(
            cx,
            TEST_WITHOUT_ASSERTION,
            func.ident.span,
            "this test asserts nothing",
            |diag| {
                diag.help("assert what the test claims, or mark it `#[should_panic]`");
            },
        );
    }
}
