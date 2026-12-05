//! `unsafe_in_quote`: generated code holds no `unsafe` token.
use crate::quote_tokens::{Tok, generated_code};
use clippy_utils::diagnostics::span_lint_and_then;
use rustc_ast::MacCall;
use rustc_ast::token::{IdentIsRaw, TokenKind};
use rustc_lint::{EarlyContext, EarlyLintPass};
use rustc_span::kw;

dylint_linting::declare_pre_expansion_lint! {
    /// ### What it does
    /// Flags every literal `unsafe` keyword in the input of `quote!`, `quote_spanned!`,
    /// `parse_quote!` or `parse_quote_spanned!` (called bare, or as `quote::..`/`syn::..`). Only
    /// the generated code's own tokens count: interpolations (`#x`, and the `#` idents inside
    /// `#( .. )*`) are the caller's, the span expression of the `_spanned` forms is not generated,
    /// and `unsafe` inside a string literal, as a raw ident `r#unsafe`, or outside any quote macro
    /// is not this lint's business.
    ///
    /// ### Why is this bad?
    /// A derive's output compiles inside the user's crate: an `unsafe` block there puts soundness
    /// obligations on code the user never wrote or reviewed, and defeats their `forbid(unsafe_code)`
    /// only by failing to compile.
    ///
    /// ### When an expect is acceptable
    /// Never in a derive whose crate promises safe output. A macro whose documented purpose is to
    /// generate an `unsafe` item (e.g. an `unsafe impl` of a marker trait the user asked for, with
    /// its safety argument checked at expansion time) may expect it on that one call, with the
    /// argument in the reason.
    ///
    /// ### Example
    /// ```rust,ignore
    /// quote! { unsafe { ::core::mem::transmute(#x) } }
    /// ```
    /// Use instead: generate safe code (`::core::convert::From`, a checked constructor).
    pub UNSAFE_IN_QUOTE,
    Deny,
    "generated code holds an `unsafe` token"
}

impl EarlyLintPass for UnsafeInQuote {
    fn check_mac(&mut self, cx: &EarlyContext<'_>, mac: &MacCall) {
        let Some(code) = generated_code(mac) else {
            return;
        };
        for tok in code {
            let Tok::Lit(token) = tok else {
                continue;
            };
            if token.kind == TokenKind::Ident(kw::Unsafe, IdentIsRaw::No) {
                span_lint_and_then(
                    cx,
                    UNSAFE_IN_QUOTE,
                    token.span,
                    "generated code holds `unsafe`",
                    |diag| {
                        diag.help(
                            "generate safe code; the caller's crate never reviewed this block",
                        );
                    },
                );
            }
        }
    }
}
