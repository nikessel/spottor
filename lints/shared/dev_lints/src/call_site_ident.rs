//! `call_site_ident`: an ident a macro introduces uses `Span::mixed_site()`.
use crate::def_paths::{call_args, resolve};
use clippy_utils::diagnostics::span_lint_and_then;
use rustc_hir::def_id::DefId;
use rustc_hir::{Expr, Node};
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_span::{ExpnKind, MacroKind};
use std::sync::OnceLock;

/// The ident constructors whose second argument is the span.
const IDENT_NEW: &[&str] = &["proc_macro2::Ident::new", "proc_macro::Ident::new"];

/// The call-site span constructors.
const CALL_SITE: &[&str] = &[
    "proc_macro2::Span::call_site",
    "proc_macro::Span::call_site",
];

/// The ident-formatting macro, as (crate, name): `quote::format_ident!`.
const FORMAT_IDENT: (&str, &str) = ("quote", "format_ident");

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags an ident built with an explicit call-site span:
    /// - `proc_macro2::Ident::new(_, Span::call_site())` (or `proc_macro::Ident::new`), the span
    ///   argument written as a direct call to `proc_macro2::Span::call_site()` or
    ///   `proc_macro::Span::call_site()`;
    /// - `quote::format_ident!(.., span = Span::call_site())`, matched after expansion: a direct
    ///   `Span::call_site()` call written in the arguments of a `format_ident!` invocation (the
    ///   only `Span` it takes is `span = ..`, the formatted arguments are `IdentFragment`s).
    ///
    /// "A local the macro introduces" is taken to be every such ident: the lint cannot tell a
    /// hidden local from a name the user is meant to see, so it flags all explicit call-site
    /// spans, and the visible ones carry an expect. `format_ident!` without `span = ..` (which
    /// defaults to the call site or the first ident argument's span) and a span held in a
    /// variable are left alone.
    ///
    /// ### Why is this bad?
    /// A call-site ident is unhygienic: a local `__value` the macro emits can capture or be
    /// captured by the user's own `__value`. `Span::mixed_site()` keeps macro locals private to
    /// the expansion, the way `macro_rules!` locals are.
    ///
    /// ### When an expect is acceptable
    /// When the ident is meant to be visible to and named by the user: a generated public item,
    /// method, field or module the user calls by name (e.g. a builder type `FooBuilder`). The
    /// reason names what the user writes to reach it.
    ///
    /// ### Example
    /// ```rust,ignore
    /// let tmp = Ident::new("__value", Span::call_site());
    /// let tmp = format_ident!("__{}", field, span = Span::call_site());
    /// ```
    /// Use instead: `Span::mixed_site()`.
    pub CALL_SITE_IDENT,
    Deny,
    "an ident the macro introduces has a call-site span"
}

static IDENT_NEW_IDS: OnceLock<Vec<DefId>> = OnceLock::new();
static CALL_SITE_IDS: OnceLock<Vec<DefId>> = OnceLock::new();

fn lint(cx: &LateContext<'_>, span: rustc_span::Span, what: &str) {
    span_lint_and_then(
        cx,
        CALL_SITE_IDENT,
        span,
        format!("{what} with `Span::call_site()` is unhygienic"),
        |diag| {
            diag.help("use `Span::mixed_site()` for a name the macro introduces");
        },
    );
}

/// Whether `expr`, a `Span::call_site()` call, is an argument of a `format_ident!` invocation
/// written at its own level: its parent comes from that macro's expansion.
fn in_format_ident(cx: &LateContext<'_>, expr: &Expr<'_>) -> bool {
    let Node::Expr(parent) = cx.tcx.parent_hir_node(expr.hir_id) else {
        return false;
    };
    let ctxt = expr.span.ctxt();
    parent
        .span
        .macro_backtrace()
        .find(|data| data.call_site.ctxt() == ctxt)
        .is_some_and(|data| {
            matches!(data.kind, ExpnKind::Macro(MacroKind::Bang, _))
                && data.macro_def_id.is_some_and(|did| {
                    cx.tcx.crate_name(did.krate).as_str() == FORMAT_IDENT.0
                        && cx.tcx.item_name(did).as_str() == FORMAT_IDENT.1
                })
        })
}

impl<'tcx> LateLintPass<'tcx> for CallSiteIdent {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'tcx>) {
        if expr.span.in_external_macro(cx.sess().source_map()) {
            return;
        }
        let call_site = resolve(&CALL_SITE_IDS, cx, CALL_SITE);
        if let Some([_, span]) = call_args(cx, expr, resolve(&IDENT_NEW_IDS, cx, IDENT_NEW)) {
            if call_args(cx, span, call_site).is_some() {
                lint(cx, span.span, "`Ident::new`");
            }
        } else if call_args(cx, expr, call_site).is_some() && in_format_ident(cx, expr) {
            lint(cx, expr.span, "`format_ident!`");
        }
    }
}
