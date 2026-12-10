//! The generated-code tokens of a `quote!`-family macro call, as the pre-expansion lints
//! `unsafe_in_quote` and `non_absolute_path_in_quote` see them.
//!
//! A call counts when its path is one of [`QUOTE_MACROS`], bare (imported) or qualified by one of
//! [`QUOTE_CRATES`]. Its generated code is every token of its input except:
//! - the span expression before the first top-level `=>` of the `_spanned` forms (caller code);
//! - an interpolation `#ident` (the caller's tokens), which becomes one [`Tok::Interp`];
//! - the `#` of a repetition `#( .. ) sep* `, and its separator and `*`; the group's contents are
//!   generated code, read like any other group.
//!
//! `#[..]` and `#![..]` stay literal: quote interpolates only `#ident` and `#( .. )`.
use rustc_ast::token::{Delimiter, Token, TokenKind};
use rustc_ast::tokenstream::{TokenStream, TokenTree};
use rustc_ast::{MacCall, Path};
use rustc_span::{Symbol, kw};

/// The macros whose input is generated code.
pub const QUOTE_MACROS: &[&str] = &[
    "quote",
    "quote_spanned",
    "parse_quote",
    "parse_quote_spanned",
];

/// The crates that define them; a qualified call must name one (`quote::quote!`, `syn::parse_quote!`).
pub const QUOTE_CRATES: &[&str] = &["quote", "syn"];

/// One element of a call's flattened generated code.
#[derive(Clone, Copy, Debug)]
pub enum Tok<'a> {
    /// A literal token of the generated code.
    Lit(&'a Token),
    /// An interpolation `#ident`: tokens the caller supplies.
    Interp,
    /// The start of a delimited group.
    Open,
    /// The end of a delimited group.
    Close,
}

/// The flattened generated code of `mac`, or `None` when it is not a quote-family call.
pub fn generated_code(mac: &MacCall) -> Option<Vec<Tok<'_>>> {
    let name = quote_macro(&mac.path)?;
    let trees: Vec<&TokenTree> = mac.args.tokens.iter().collect();
    let body = if name.ends_with("_spanned") {
        let arrow = trees
            .iter()
            .position(|tree| is_token(tree, &TokenKind::FatArrow))?;
        &trees[arrow + 1..]
    } else {
        &trees[..]
    };
    let mut out = Vec::new();
    flatten(body, &mut out);
    Some(out)
}

/// The name of the quote macro `path` calls, if it calls one.
fn quote_macro(path: &Path) -> Option<&'static str> {
    let segments: Vec<Symbol> = path
        .segments
        .iter()
        .map(|segment| segment.ident.name)
        .filter(|name| *name != kw::PathRoot)
        .collect();
    let (last, qualifier) = segments.split_last()?;
    let name = QUOTE_MACROS.iter().find(|name| **name == last.as_str())?;
    match qualifier {
        [] => Some(name),
        [krate] if QUOTE_CRATES.contains(&krate.as_str()) => Some(name),
        _ => None,
    }
}

fn is_token(tree: &TokenTree, kind: &TokenKind) -> bool {
    matches!(tree, TokenTree::Token(token, _) if token.kind == *kind)
}

fn flatten<'a>(trees: &[&'a TokenTree], out: &mut Vec<Tok<'a>>) {
    let mut i = 0;
    while i < trees.len() {
        let tree = trees[i];
        match tree {
            TokenTree::Token(token, _) if token.kind == TokenKind::Pound => {
                match trees.get(i + 1) {
                    Some(TokenTree::Token(next, _)) if next.ident().is_some() => {
                        out.push(Tok::Interp);
                        i += 2;
                        continue;
                    }
                    Some(TokenTree::Delimited(_, _, Delimiter::Parenthesis, inner)) => {
                        push_group(inner, out);
                        // `*` directly, or a one-token separator and `*`.
                        let star = |at: usize| {
                            trees.get(at).is_some_and(|t| is_token(t, &TokenKind::Star))
                        };
                        i += if star(i + 2) {
                            3
                        } else if star(i + 3) {
                            4
                        } else {
                            2
                        };
                        continue;
                    }
                    _ => out.push(Tok::Lit(token)),
                }
            }
            TokenTree::Token(token, _) => out.push(Tok::Lit(token)),
            TokenTree::Delimited(_, _, _, inner) => push_group(inner, out),
        }
        i += 1;
    }
}

fn push_group<'a>(inner: &'a TokenStream, out: &mut Vec<Tok<'a>>) {
    out.push(Tok::Open);
    let trees: Vec<&TokenTree> = inner.iter().collect();
    flatten(&trees, out);
    out.push(Tok::Close);
}
