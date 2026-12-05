//! `branch_in_test`: an `if`, `match` or `let .. else` in a test's body.
//!
//! A pre-expansion lint: a non-test build drops `#[test]` functions during expansion, and the
//! `if` inside an `assert!` expansion does not exist yet (see `lint_utils::test_attr`).
use clippy_utils::diagnostics::span_lint_and_then;
use lint_utils::test_attr::test_fn;
use rustc_ast::visit::{self, Visitor};
use rustc_ast::{Block, Expr, ExprKind, Item, Local, LocalKind, StmtKind};
use rustc_lint::{EarlyContext, EarlyLintPass};
use rustc_span::Span;

/// Macros that fail the test: a branch whose other arms all end in one asserts.
const PANIC_MACROS: &[&str] = &["panic", "unreachable"];

dylint_linting::declare_pre_expansion_lint! {
    /// ### What it does
    /// Flags an `if`, `if let`, `match` or `let .. else` written in the body of a test (a function
    /// with `#[test]`, `#[<path>::test]`, `#[rstest]` or `#[test_case(..)]`), nested blocks
    /// included. An `else if` chain is flagged once.
    ///
    /// Not flagged:
    /// - code in a closure or a nested item (a helper `fn`), and code inside macro calls such as
    ///   `assert!` (which expands to an `if`);
    /// - assert-like shapes, where every path but one panics: `let P = e else { panic!(..) };`,
    ///   `if c { panic!(..) }`, `if let P = e { .. } else { panic!(..) }`, and a `match` whose
    ///   arms all but one end in `panic!`/`unreachable!`;
    /// - `#[rstest]` `#[case(..)]` tables, which are parameters.
    ///
    /// ### Why is this bad?
    /// A test that branches checks different things on different runs, and the branch that
    /// skips the check passes silently. Each case should be its own test, or a case of a table.
    ///
    /// ### When an expect is acceptable
    /// A test that must check a platform- or environment-dependent outcome that no `cfg` or
    /// separate test can express, with the reason naming it.
    ///
    /// ### Example
    /// ```rust,ignore
    /// #[test]
    /// fn parses() {
    ///     if let Ok(n) = parse("1") { // flagged: an `Err` passes silently
    ///         assert_eq!(n, 1);
    ///     }
    ///     assert_eq!(parse("1"), Ok(1)); // fine
    /// }
    /// ```
    pub BRANCH_IN_TEST,
    Deny,
    "an `if`, `match` or `let .. else` in a test body"
}

/// Returns `true` when `expr` is a panic macro call, or a block holding just one.
fn panics(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::MacCall(mac) => mac
            .path
            .segments
            .last()
            .is_some_and(|seg| PANIC_MACROS.contains(&seg.ident.as_str())),
        ExprKind::Block(block, _) => block_panics(block),
        _ => false,
    }
}

/// Returns `true` when `block` holds just a panic macro call.
fn block_panics(block: &Block) -> bool {
    let [stmt] = &block.stmts[..] else {
        return false;
    };
    match &stmt.kind {
        StmtKind::MacCall(mac) => mac
            .mac
            .path
            .segments
            .last()
            .is_some_and(|seg| PANIC_MACROS.contains(&seg.ident.as_str())),
        StmtKind::Expr(expr) | StmtKind::Semi(expr) => panics(expr),
        _ => false,
    }
}

/// Returns `true` when every path of an `if` but one panics.
fn if_asserts(then: &Block, els: Option<&Expr>) -> bool {
    match els {
        None => block_panics(then),
        Some(els) => !matches!(els.kind, ExprKind::If(..)) && (block_panics(then) || panics(els)),
    }
}

struct Branches {
    found: Vec<Span>,
}

impl Branches {
    /// An `if`, flagged unless `chained` (an `else if` of a flagged `if`) or assert-like.
    fn visit_if(&mut self, expr: &Expr, chained: bool) {
        let ExprKind::If(cond, then, els) = &expr.kind else {
            return;
        };
        if !chained && !if_asserts(then, els.as_deref()) {
            self.found.push(expr.span.until(then.span));
        }
        self.visit_expr(cond);
        self.visit_block(then);
        if let Some(els) = els {
            if matches!(els.kind, ExprKind::If(..)) {
                self.visit_if(els, true);
            } else {
                self.visit_expr(els);
            }
        }
    }
}

impl<'ast> Visitor<'ast> for Branches {
    fn visit_item(&mut self, _item: &'ast Item) {
        // A nested item is not the test's body.
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        match &expr.kind {
            ExprKind::Closure(_) => {}
            ExprKind::If(..) => self.visit_if(expr, false),
            ExprKind::Match(scrutinee, arms, _) => {
                let open_arms = arms
                    .iter()
                    .filter(|arm| !arm.body.as_deref().is_some_and(panics))
                    .count();
                if open_arms > 1 {
                    self.found.push(expr.span.with_hi(scrutinee.span.hi()));
                }
                visit::walk_expr(self, expr);
            }
            _ => visit::walk_expr(self, expr),
        }
    }

    fn visit_local(&mut self, local: &'ast Local) {
        if let LocalKind::InitElse(_, els) = &local.kind
            && !block_panics(els)
        {
            self.found.push(local.span);
        }
        visit::walk_local(self, local);
    }
}

impl EarlyLintPass for BranchInTest {
    fn check_item(&mut self, cx: &EarlyContext<'_>, item: &Item) {
        let Some(body) = test_fn(item).and_then(|func| func.body.as_deref()) else {
            return;
        };
        let mut branches = Branches { found: Vec::new() };
        branches.visit_block(body);
        for span in branches.found {
            span_lint_and_then(cx, BRANCH_IN_TEST, span, "this test branches", |diag| {
                diag.help("assert the expected shape (`assert_eq!`, `assert_matches!`, `let .. else { panic!(..) }`), or split the cases into tests");
            });
        }
    }
}
