//! `non_absolute_path_in_quote`: literal paths in generated code start at an allowed root.
use crate::quote_tokens::{Tok, generated_code};
use clippy_utils::diagnostics::span_lint_and_then;
use lint_utils::test_attr::is_test_item;
use rustc_ast::token::{IdentIsRaw, Token, TokenKind};
use rustc_ast::{Item, MacCall};
use rustc_lint::{EarlyContext, EarlyLintPass, LintContext};
use rustc_span::{Span, Symbol, kw};
use serde::Deserialize;
use std::sync::OnceLock;

/// The standard-library crates; a path starting at one of them must start at an allowed root.
const STD_CRATES: &[&str] = &["core", "alloc", "std"];

/// The names generated code commonly writes bare, each with its full path. They resolve through
/// the caller's prelude and imports, which the caller may shadow (`type Result<T> = ..;`); all
/// are in the 2021+ prelude (as a type, trait, variant or derive macro) except `PhantomData`,
/// which macro authors tend to assume imported.
const PRELUDE_NAMES: &[(&str, &str)] = &[
    ("AsMut", "::core::convert::AsMut"),
    ("AsRef", "::core::convert::AsRef"),
    ("Box", "::alloc::boxed::Box"),
    ("Clone", "::core::clone::Clone"),
    ("Copy", "::core::marker::Copy"),
    ("Debug", "::core::fmt::Debug"),
    ("Default", "::core::default::Default"),
    ("Drop", "::core::ops::Drop"),
    ("Eq", "::core::cmp::Eq"),
    ("Err", "::core::result::Result::Err"),
    ("Fn", "::core::ops::Fn"),
    ("FnMut", "::core::ops::FnMut"),
    ("FnOnce", "::core::ops::FnOnce"),
    ("From", "::core::convert::From"),
    ("Hash", "::core::hash::Hash"),
    ("Into", "::core::convert::Into"),
    ("IntoIterator", "::core::iter::IntoIterator"),
    ("Iterator", "::core::iter::Iterator"),
    ("None", "::core::option::Option::None"),
    ("Ok", "::core::result::Result::Ok"),
    ("Option", "::core::option::Option"),
    ("PartialEq", "::core::cmp::PartialEq"),
    ("PhantomData", "::core::marker::PhantomData"),
    ("Result", "::core::result::Result"),
    ("Send", "::core::marker::Send"),
    ("Sized", "::core::marker::Sized"),
    ("Some", "::core::option::Option::Some"),
    ("String", "::alloc::string::String"),
    ("Sync", "::core::marker::Sync"),
    ("ToOwned", "::alloc::borrow::ToOwned"),
    ("ToString", "::alloc::string::ToString"),
    ("Vec", "::alloc::vec::Vec"),
];

/// Keywords after which an ident is the name an item declares, not a path.
const DECLARING_KEYWORDS: &[Symbol] = &[
    kw::Const,
    kw::Enum,
    kw::Fn,
    kw::Mod,
    kw::Static,
    kw::Struct,
    kw::Trait,
    kw::Type,
    kw::Union,
];

dylint_linting::impl_pre_expansion_lint! {
    /// ### What it does
    /// In the input of `quote!`, `quote_spanned!`, `parse_quote!` or `parse_quote_spanned!` (the
    /// generated code; interpolations `#x` and the span expression of the `_spanned` forms are the
    /// caller's), flags:
    /// - a path whose first segment is a standard-library crate (`std`, `alloc`, `core`, with or
    ///   without a leading `::`) when that root is not in `allowed_roots`, e.g. `::std::vec::Vec`
    ///   or `core::fmt::Debug` (a relative `core` is never an allowed root unless listed as such);
    /// - a path whose first segment is one of the bare prelude names in `PRELUDE_NAMES` (`Result`,
    ///   `Ok`, `Option`, `Some`, `Vec`, `String`, `Clone`, `Default`, `Iterator`, ..), as a type, a
    ///   trait or bound, a constructor, a pattern, or a derive (`#[derive(Clone)]`).
    ///
    /// Only the first segment counts: segments after `::`, names after `.` (fields, methods),
    /// `self::`, `super::`, `crate::`, `Self`, other crates' paths (`::serde::..`), the name an
    /// item declares (`struct Vec`), and any ident not in the list are left alone.
    ///
    /// Test code is skipped: a quote there builds sample input or expected output
    /// (`parse_quote!(Vec<u8>)`), not code a caller compiles. Test code is a test build (`--test`:
    /// unit tests and `tests/`) and, in every build, a test function or an item under
    /// `#[cfg(test)]` (this lint runs before `cfg` stripping, so a plain build still sees them).
    ///
    /// Being pre-expansion, it sees only quote calls written outside other macro calls: in
    /// `vec![quote! { .. }]` the quote is part of `vec!`'s input and is not checked.
    ///
    /// Configuration, in `dylint.toml`:
    /// ```toml
    /// [non_absolute_path_in_quote]
    /// # The roots a standard-library path may start at. Default `["::core"]`; a derive whose
    /// # users always have `std` may allow `["::core", "::alloc", "::std"]`.
    /// allowed_roots = ["::core"]
    /// ```
    ///
    /// ### Why is this bad?
    /// Generated code resolves its paths in the caller's crate: a bare `Result` picks up the
    /// caller's `type Result<T> = ..` alias, `std::` breaks in a `no_std` crate or under a module
    /// named `std`. Only a path from the crate root (`::core::result::Result`) means one thing
    /// everywhere.
    ///
    /// ### When an expect is acceptable
    /// When the name is the caller's by design, e.g. a macro that deliberately emits the caller's
    /// own `Result` alias, or an enum the macro generates with a variant called `None` (a
    /// declaration the lint cannot tell from a use). The reason names which.
    ///
    /// ### Example
    /// ```rust,ignore
    /// quote! { impl Default for #name { fn default() -> Self { Self(Vec::new()) } } }
    /// ```
    /// Use instead:
    /// ```rust,ignore
    /// quote! { impl ::core::default::Default for #name { .. ::alloc::vec::Vec::new() .. } }
    /// ```
    pub NON_ABSOLUTE_PATH_IN_QUOTE,
    Deny,
    "a literal path in generated code does not start at an allowed root",
    NonAbsolutePathInQuote::default()
}

/// The pass's state: how many test items (`#[cfg(test)]`, `#[test]`) enclose the current point.
#[derive(Default)]
pub struct NonAbsolutePathInQuote {
    test_depth: usize,
}

/// The `[non_absolute_path_in_quote]` table of `dylint.toml`.
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    /// The roots, written as in source (`::core`), that a standard-library path may start at.
    allowed_roots: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            allowed_roots: vec!["::core".to_owned()],
        }
    }
}

fn config() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(|| dylint_linting::config_or_default::<Config>("non_absolute_path_in_quote"))
}

/// What the element before a token says about it.
#[derive(Clone, Copy)]
enum Prev<'a> {
    /// The start of a group (or of the input).
    Start,
    Interp,
    Lit(&'a Token),
}

fn plain_ident(token: &Token) -> Option<Symbol> {
    match token.kind {
        TokenKind::Ident(name, IdentIsRaw::No) => Some(name),
        _ => None,
    }
}

/// Whether a `::` after `prev` continues a path (`a::`, `Vec::<T>::`, `#x::`) rather than starting
/// one at the crate root.
fn continues_path(prev: Prev<'_>) -> bool {
    match prev {
        Prev::Start => false,
        Prev::Interp => true,
        Prev::Lit(token) => {
            token.kind == TokenKind::Gt
                || token.ident().is_some_and(|(ident, raw)| {
                    raw == IdentIsRaw::Yes
                        || !ident.is_reserved()
                        || ident.is_path_segment_keyword()
                })
        }
    }
}

/// Whether an ident after `prev` is a path's first segment rather than a later segment, a field or
/// method name, or the name an item declares.
fn starts_path(prev: Prev<'_>) -> bool {
    match prev {
        Prev::Start => true,
        Prev::Interp => false,
        Prev::Lit(token) => {
            !matches!(token.kind, TokenKind::PathSep | TokenKind::Dot)
                && !plain_ident(token).is_some_and(|name| DECLARING_KEYWORDS.contains(&name))
        }
    }
}

fn lint_root(cx: &EarlyContext<'_>, span: Span, root: &str) {
    let allowed = config().allowed_roots.join("`, `");
    span_lint_and_then(
        cx,
        NON_ABSOLUTE_PATH_IN_QUOTE,
        span,
        format!("path in generated code starts at `{root}`, not an allowed root"),
        |diag| {
            diag.help(format!(
                "start it at one of `{allowed}` (`allowed_roots` in dylint.toml)"
            ));
        },
    );
}

impl EarlyLintPass for NonAbsolutePathInQuote {
    fn check_item(&mut self, _cx: &EarlyContext<'_>, item: &Item) {
        if is_test_item(item) {
            self.test_depth = self.test_depth.saturating_add(1);
        }
    }

    fn check_item_post(&mut self, _cx: &EarlyContext<'_>, item: &Item) {
        if is_test_item(item) {
            self.test_depth = self.test_depth.saturating_sub(1);
        }
    }

    fn check_mac(&mut self, cx: &EarlyContext<'_>, mac: &MacCall) {
        if self.test_depth > 0 || cx.sess().is_test_crate() {
            return;
        }
        let Some(code) = generated_code(mac) else {
            return;
        };
        let allowed = |root: &str| config().allowed_roots.iter().any(|r| r == root);
        let next_ident = |at: usize| match code.get(at) {
            Some(Tok::Lit(token)) => plain_ident(token).map(|name| (name, token.span)),
            _ => None,
        };
        let next_is_path_sep = |at: usize| matches!(code.get(at), Some(Tok::Lit(token)) if token.kind == TokenKind::PathSep);
        let mut prev = Prev::Start;
        for (at, tok) in code.iter().enumerate() {
            let Tok::Lit(token) = *tok else {
                prev = match tok {
                    Tok::Interp => Prev::Interp,
                    _ => Prev::Start,
                };
                continue;
            };
            if token.kind == TokenKind::PathSep && !continues_path(prev) {
                if let Some((name, end)) = next_ident(at + 1)
                    && STD_CRATES.contains(&name.as_str())
                {
                    let root = format!("::{name}");
                    if !allowed(&root) {
                        lint_root(cx, token.span.to(end), &root);
                    }
                }
            } else if let Some(name) = plain_ident(token)
                && starts_path(prev)
            {
                let name = name.as_str();
                if STD_CRATES.contains(&name) && next_is_path_sep(at + 1) {
                    if !allowed(name) {
                        lint_root(cx, token.span, name);
                    }
                } else if let Some((_, full)) = PRELUDE_NAMES.iter().find(|(bare, _)| *bare == name)
                {
                    span_lint_and_then(
                        cx,
                        NON_ABSOLUTE_PATH_IN_QUOTE,
                        token.span,
                        format!("bare `{name}` in generated code resolves in the caller's scope"),
                        |diag| {
                            diag.help(format!("write the full path, `{full}`"));
                        },
                    );
                }
            }
            prev = Prev::Lit(token);
        }
    }
}
