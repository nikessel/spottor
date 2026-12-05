//! The fixed form of Rust tokens that a symbol's hash covers.
//!
//! Comments are not tokens, and doc comments, lint levels (`allow`, `warn`, `deny`, `forbid`,
//! `expect`) and `rustfmt` attributes are dropped. What rustfmt adds or removes is undone: a
//! trailing comma, the comma between match arms, braces round a single expression after `=>` or
//! a closure's `|`, the `;` after a final `return`, `break` or `continue`, the order of a run of
//! `use` or `mod` declarations, and braces round a single import. Spacing never counts.

use std::str::FromStr;

use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// A token in the fixed form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    /// An identifier or keyword.
    Ident(String),
    /// One punctuation character.
    Punct(char),
    /// A literal, as written.
    Lit(String),
    /// A delimited group.
    Group(Delim, Vec<Tok>),
}

/// A group's delimiter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delim {
    /// `( )`.
    Paren,
    /// `[ ]`.
    Bracket,
    /// `{ }`.
    Brace,
    /// No delimiter (from macro expansion; not written in source).
    None,
}

/// Why a piece of source does not lex.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the source does not lex as Rust tokens: {0}")]
pub struct LexError(String);

/// Lex source into tokens.
///
/// # Errors
///
/// Fails when the source does not lex as Rust tokens (an unclosed delimiter or string, say).
pub fn lex(src: &str) -> Result<Vec<Tok>, LexError> {
    let ts = TokenStream::from_str(src).map_err(|e| LexError(e.to_string()))?;
    Ok(convert(ts))
}

fn convert(ts: TokenStream) -> Vec<Tok> {
    ts.into_iter()
        .map(|tt| match tt {
            TokenTree::Ident(i) => Tok::Ident(i.to_string()),
            TokenTree::Punct(p) => Tok::Punct(p.as_char()),
            TokenTree::Literal(l) => Tok::Lit(l.to_string()),
            TokenTree::Group(g) => {
                let d = match g.delimiter() {
                    Delimiter::Parenthesis => Delim::Paren,
                    Delimiter::Bracket => Delim::Bracket,
                    Delimiter::Brace => Delim::Brace,
                    Delimiter::None => Delim::None,
                };
                Tok::Group(d, convert(g.stream()))
            }
        })
        .collect()
}

/// Lex, put in the fixed form and render: the text a symbol's hash is taken over.
///
/// # Errors
///
/// Fails when the source does not lex as Rust tokens.
pub fn fixed_text(src: &str) -> Result<String, LexError> {
    let toks = normalize(lex(src)?, Delim::None);
    Ok(render(&toks))
}

const DROPPED_ATTRS: [&str; 8] = [
    "doc", "allow", "warn", "deny", "forbid", "expect", "rustfmt", "clippy",
];

fn is_punct(t: &Tok, c: char) -> bool {
    matches!(t, Tok::Punct(p) if *p == c)
}

fn is_ident(t: &Tok, s: &str) -> bool {
    matches!(t, Tok::Ident(i) if i == s)
}

/// Remove the attributes that never count: `#[doc ..]`, lint levels, `#[rustfmt::..]`.
fn strip_attrs(seq: Vec<Tok>) -> Vec<Tok> {
    let mut out = Vec::with_capacity(seq.len());
    let mut i = 0;
    while let Some(t) = seq.get(i) {
        if is_punct(t, '#') {
            let bang = seq.get(i + 1).is_some_and(|t| is_punct(t, '!'));
            let at = if bang { i + 2 } else { i + 1 };
            if let Some(Tok::Group(Delim::Bracket, inner)) = seq.get(at)
                && let Some(Tok::Ident(name)) = inner.first()
                && DROPPED_ATTRS.contains(&name.as_str())
                // `#[clippy::...]` is a tool attribute; only drop it as a path (`clippy::`).
                && (name != "clippy" || inner.get(1).is_some_and(|t| is_punct(t, ':')))
            {
                i = at + 1;
                continue;
            }
        }
        out.push(t.clone());
        i += 1;
    }
    out
}

/// Put a token sequence (the content of a group with delimiter `delim`) in the fixed form.
pub fn normalize(seq: Vec<Tok>, delim: Delim) -> Vec<Tok> {
    let seq = strip_attrs(seq);
    let mut seq: Vec<Tok> = seq
        .into_iter()
        .map(|t| match t {
            Tok::Group(d, inner) => Tok::Group(d, normalize(inner, d)),
            other => other,
        })
        .collect();
    if matches!(delim, Delim::Brace | Delim::None) {
        drop_final_jump_semicolon(&mut seq);
        seq = sort_declaration_runs(seq);
    }
    seq = unwrap_single_expression_braces(seq);
    if delim == Delim::Brace && has_top_level_fat_arrow(&seq) {
        seq.retain(|t| !is_punct(t, ','));
    }
    drop_trailing_comma(&mut seq, delim);
    seq
}

fn has_top_level_fat_arrow(seq: &[Tok]) -> bool {
    seq.windows(2)
        .any(|w| matches!(w, [a, b] if is_punct(a, '=') && is_punct(b, '>')))
}

fn drop_trailing_comma(seq: &mut Vec<Tok>, delim: Delim) {
    if !seq.last().is_some_and(|t| is_punct(t, ',')) {
        return;
    }
    // `(x,)` is a one-element tuple; its comma is meaning, not layout.
    let commas = seq.iter().filter(|t| is_punct(t, ',')).count();
    if delim == Delim::Paren && commas == 1 {
        return;
    }
    seq.pop();
}

/// Whether a brace group's content is one expression (no statement, no `let`).
fn single_expression(content: &[Tok]) -> bool {
    content
        .first()
        .is_some_and(|first| !is_ident(first, "let") && !is_punct(first, '#'))
        && !content.iter().any(|t| is_punct(t, ';'))
}

/// `=> { expr }` becomes `=> expr`, and `| .. | { expr }` becomes `| .. | expr`.
fn unwrap_single_expression_braces(seq: Vec<Tok>) -> Vec<Tok> {
    let mut out: Vec<Tok> = Vec::with_capacity(seq.len());
    for t in seq {
        let after_arrow =
            matches!(out.as_slice(), [.., a, b] if is_punct(a, '=') && is_punct(b, '>'));
        let after_bar = out.last().is_some_and(|p| is_punct(p, '|'));
        match t {
            Tok::Group(Delim::Brace, inner)
                if (after_arrow || after_bar) && single_expression(&inner) =>
            {
                out.extend(inner);
            }
            other => out.push(other),
        }
    }
    out
}

/// A final `return x;` (or `break`, `continue`) loses its `;`, which rustfmt adds.
fn drop_final_jump_semicolon(seq: &mut Vec<Tok>) {
    let Some((last, body)) = seq.split_last() else {
        return;
    };
    if !is_punct(last, ';') {
        return;
    }
    let start = body
        .iter()
        .rposition(|t| is_punct(t, ';') || matches!(t, Tok::Group(Delim::Brace, _)))
        .map_or(0, |p| p + 1);
    if body
        .get(start)
        .is_some_and(|t| is_ident(t, "return") || is_ident(t, "break") || is_ident(t, "continue"))
    {
        seq.pop();
    }
}

/// The `use` or `mod NAME;` declaration starting at `i`, `;` included.
fn declaration_at(seq: &[Tok], i: usize) -> Option<(&[Tok], bool)> {
    let mut j = i;
    if seq.get(j).is_some_and(|t| is_ident(t, "pub")) {
        j += 1;
        if let Some(Tok::Group(Delim::Paren, _)) = seq.get(j) {
            j += 1;
        }
    }
    let is_use = match seq.get(j) {
        Some(t) if is_ident(t, "use") => true,
        Some(t) if is_ident(t, "mod") => {
            let simple = matches!(seq.get(j + 1), Some(Tok::Ident(_)))
                && seq.get(j + 2).is_some_and(|t| is_punct(t, ';'));
            if !simple {
                return None;
            }
            false
        }
        _ => return None,
    };
    let end = seq.get(j..)?.iter().position(|t| is_punct(t, ';'))? + j;
    Some((seq.get(i..=end)?, is_use))
}

fn at_boundary(seq: &[Tok], i: usize) -> bool {
    i.checked_sub(1).is_none_or(|p| {
        matches!(
            seq.get(p),
            Some(Tok::Punct(';') | Tok::Group(Delim::Brace, _))
        )
    })
}

/// Sort each run of adjacent `use` declarations (and of `mod NAME;`), and the trees inside a `use`.
fn sort_declaration_runs(seq: Vec<Tok>) -> Vec<Tok> {
    let mut out = Vec::with_capacity(seq.len());
    let mut i = 0;
    while let Some(t) = seq.get(i) {
        let mut run: Vec<Vec<Tok>> = Vec::new();
        let mut kind = None;
        let mut j = i;
        while at_boundary(&seq, j)
            && let Some((decl, is_use)) = declaration_at(&seq, j)
            && kind.is_none_or(|k| k == is_use)
        {
            kind = Some(is_use);
            j += decl.len();
            let decl = decl.to_vec();
            run.push(if is_use {
                normalize_use_tree(decl)
            } else {
                decl
            });
        }
        if run.is_empty() {
            out.push(t.clone());
            i += 1;
        } else {
            run.sort_by_key(|d| render(d));
            out.extend(run.into_iter().flatten());
            i = j;
        }
    }
    out
}

/// Sort the elements of each `{ .. }` in a use tree; `a::{b}` becomes `a::b`.
fn normalize_use_tree(seq: Vec<Tok>) -> Vec<Tok> {
    let mut out = Vec::with_capacity(seq.len());
    for t in seq {
        match t {
            Tok::Group(Delim::Brace, inner) => {
                let mut elems: Vec<Vec<Tok>> = inner
                    .split(|t| is_punct(t, ','))
                    .filter(|e| !e.is_empty())
                    .map(|e| normalize_use_tree(e.to_vec()))
                    .collect();
                elems.sort_by_key(|e| render(e));
                let single = matches!(elems.as_slice(),
                    [only] if !matches!(only.as_slice(), [t] if is_ident(t, "self")));
                if single {
                    out.extend(elems.into_iter().flatten());
                } else {
                    let mut joined = Vec::new();
                    for (k, e) in elems.into_iter().enumerate() {
                        if k > 0 {
                            joined.push(Tok::Punct(','));
                        }
                        joined.extend(e);
                    }
                    out.push(Tok::Group(Delim::Brace, joined));
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Render tokens in a fixed layout: one space between tokens, a line for each statement.
pub fn render(seq: &[Tok]) -> String {
    let mut out = String::new();
    render_into(seq, 0, &mut out);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn newline(out: &mut String, depth: usize) {
    while out.ends_with(' ') {
        out.pop();
    }
    out.push('\n');
    for _ in 0..depth {
        out.push_str("    ");
    }
}

fn render_into(seq: &[Tok], depth: usize, out: &mut String) {
    for t in seq {
        match t {
            Tok::Ident(s) | Tok::Lit(s) => {
                out.push_str(s);
                out.push(' ');
            }
            Tok::Punct(c) => {
                out.push(*c);
                out.push(' ');
                if *c == ';' {
                    newline(out, depth);
                }
            }
            Tok::Group(d, inner) => match d {
                Delim::Brace => {
                    out.push('{');
                    if inner.is_empty() {
                        out.push_str("} ");
                    } else {
                        newline(out, depth + 1);
                        render_into(inner, depth + 1, out);
                        newline(out, depth);
                        out.push_str("} ");
                    }
                }
                Delim::Paren | Delim::Bracket | Delim::None => {
                    let (open, close) = match d {
                        Delim::Paren => ("(", ")"),
                        Delim::Bracket => ("[", "]"),
                        _ => ("", ""),
                    };
                    out.push_str(open);
                    render_into(inner, depth, out);
                    while out.ends_with(' ') {
                        out.pop();
                    }
                    out.push_str(close);
                    out.push(' ');
                }
            },
        }
    }
    while out.ends_with(' ') {
        out.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_same(a: &str, b: &str) {
        assert_eq!(
            fixed_text(a).unwrap(),
            fixed_text(b).unwrap(),
            "\n{a}\n---\n{b}"
        );
    }

    fn assert_differ(a: &str, b: &str) {
        assert_ne!(
            fixed_text(a).unwrap(),
            fixed_text(b).unwrap(),
            "\n{a}\n---\n{b}"
        );
    }

    #[test]
    fn layout_comments_and_docs_do_not_count() {
        assert_same(
            "/// Adds.\nfn add(a: u8, b: u8) -> u8 { a + b }",
            "// a note\nfn add(\n    a: u8, // first\n    b: u8,\n) -> u8 {\n    /* sum */ a + b\n}",
        );
    }

    #[test]
    fn what_rustfmt_adds_does_not_count() {
        assert_same(
            "fn f(x: Option<u8>) -> u8 { match x { Some(v) => { v } None => 0, } }",
            "fn f(x: Option<u8>) -> u8 {\n    match x {\n        Some(v) => v,\n        None => 0,\n    }\n}",
        );
        assert_same(
            "fn f() -> u8 { loop { return 1 } }",
            "fn f() -> u8 { loop { return 1; } }",
        );
        assert_same(
            "fn f() { let g = |x: u8| { x + 1 }; }",
            "fn f() { let g = |x: u8| x + 1; }",
        );
        assert_same(
            "mod m { use b::{y, x}; use a::{c}; mod q; mod p; }",
            "mod m { use a::c; use b::{x, y,}; mod p; mod q; }",
        );
    }

    #[test]
    fn lint_levels_do_not_count_but_other_attributes_do() {
        assert_same(
            "#[allow(dead_code)]\nfn f() {}",
            "#[expect(clippy::x)]\n#[deny(warnings)]\nfn f() {}",
        );
        assert_differ("#[cfg(test)]\nfn f() {}", "fn f() {}");
    }

    #[test]
    fn a_change_of_meaning_counts() {
        assert_differ("fn f() -> u8 { 1 }", "fn f() -> u8 { 2 }");
        assert_differ("fn f() { a(); b(); }", "fn f() { b(); a(); }");
        assert_differ("fn f() -> (u8,) { (1,) }", "fn f() -> (u8) { (1) }");
    }
}
