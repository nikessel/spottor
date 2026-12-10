//! The built-in Rust parser: syn reads the file; each named part is found by its path within the
//! file, and hashed over its tokens in the fixed form (see [`super::tokens`]).

use proc_macro2::{LineColumn, Span};
use syn::spanned::Spanned;
use syn::{Attribute, ImplItem, Item, TraitItem};

use super::tokens::fixed_text;
use super::{Part, PartKind};

/// Why a Rust file gives no parts.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("line {line}: {message}")]
pub struct RustError {
    /// The line of the error (1-based).
    pub line: usize,
    /// What syn says.
    pub message: String,
}

/// The byte offset of each line's start, to turn spans into slices.
struct Lines<'a> {
    src: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn new(src: &'a str) -> Lines<'a> {
        let mut starts = vec![0];
        starts.extend(src.match_indices('\n').map(|(i, _)| i + 1));
        Lines { src, starts }
    }

    /// The byte offset of a line and column (column counted in characters).
    fn offset(&self, lc: LineColumn) -> usize {
        let Some(&start) = self.starts.get(lc.line.saturating_sub(1)) else {
            return self.src.len();
        };
        self.src[start..]
            .char_indices()
            .nth(lc.column)
            .map_or(self.src.len(), |(i, _)| start + i)
    }

    fn slice(&self, span: Span) -> &'a str {
        let (a, b) = (self.offset(span.start()), self.offset(span.end()));
        // Invariant: both offsets come from `char_indices` of this source (or its length), so
        // they fall on char boundaries, and a span's start is never after its end.
        &self.src[a..b]
    }
}

/// Every named part of a Rust file, outermost first.
///
/// # Errors
///
/// Fails when syn cannot parse the source as a Rust file; the error names the line.
pub fn parts(src: &str) -> Result<Vec<Part>, RustError> {
    let file = syn::parse_file(src).map_err(|e| RustError {
        line: e.span().start().line,
        message: e.to_string(),
    })?;
    let lines = Lines::new(src);
    let mut out = Vec::new();
    let mut w = Walker {
        lines: &lines,
        out: &mut out,
    };
    w.items(&file.items, &[])?;
    Ok(merge_same_paths(out))
}

/// Parts of one path and kind (a definition for each `cfg`, say) are one part: their texts in
/// file order, from the first one's first line to the last one's last line. A test only if each
/// is.
fn merge_same_paths(parts: Vec<Part>) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::with_capacity(parts.len());
    for p in parts {
        match out
            .iter_mut()
            .find(|o| o.path == p.path && o.kind == p.kind)
        {
            Some(o) => {
                o.text.push('\n');
                o.text.push_str(&p.text);
                o.first_line = o.first_line.min(p.first_line);
                o.last_line = o.last_line.max(p.last_line);
                o.test &= p.test;
            }
            None => out.push(p),
        }
    }
    out
}

fn is_test(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .any(|a| a.path().segments.last().is_some_and(|s| s.ident == "test"))
}

/// Text without whitespace, for the name of an impl's type or trait.
fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

struct Walker<'w, 'a> {
    lines: &'w Lines<'a>,
    out: &'w mut Vec<Part>,
}

impl Walker<'_, '_> {
    fn push(
        &mut self,
        prefix: &[String],
        name: String,
        kind: PartKind,
        span: Span,
        test: bool,
    ) -> Result<Vec<String>, RustError> {
        let mut path = prefix.to_vec();
        path.push(name);
        let text = fixed_text(self.lines.slice(span)).map_err(|e| RustError {
            line: span.start().line,
            message: e.to_string(),
        })?;
        self.out.push(Part {
            path: path.clone(),
            kind,
            first_line: span.start().line,
            last_line: span.end().line,
            test,
            text,
        });
        Ok(path)
    }

    fn items(&mut self, items: &[Item], prefix: &[String]) -> Result<(), RustError> {
        for item in items {
            self.item(item, prefix)?;
        }
        Ok(())
    }

    fn item(&mut self, item: &Item, prefix: &[String]) -> Result<(), RustError> {
        let span = item.span();
        match item {
            Item::Fn(f) => {
                self.push(
                    prefix,
                    f.sig.ident.to_string(),
                    PartKind::Function,
                    span,
                    is_test(&f.attrs),
                )?;
            }
            Item::Struct(s) => {
                let path = self.push(prefix, s.ident.to_string(), PartKind::Type, span, false)?;
                for f in &s.fields {
                    if let Some(name) = &f.ident {
                        self.push(&path, name.to_string(), PartKind::Field, f.span(), false)?;
                    }
                }
            }
            Item::Enum(e) => {
                let path = self.push(prefix, e.ident.to_string(), PartKind::Type, span, false)?;
                for v in &e.variants {
                    self.push(
                        &path,
                        v.ident.to_string(),
                        PartKind::Variant,
                        v.span(),
                        false,
                    )?;
                }
            }
            Item::Union(u) => {
                self.push(prefix, u.ident.to_string(), PartKind::Type, span, false)?;
            }
            Item::Type(t) => {
                self.push(prefix, t.ident.to_string(), PartKind::Type, span, false)?;
            }
            Item::Const(c) => {
                self.push(prefix, c.ident.to_string(), PartKind::Value, span, false)?;
            }
            Item::Static(s) => {
                self.push(prefix, s.ident.to_string(), PartKind::Value, span, false)?;
            }
            Item::TraitAlias(t) => {
                self.push(prefix, t.ident.to_string(), PartKind::Trait, span, false)?;
            }
            Item::Macro(m) => {
                if let Some(name) = &m.ident {
                    self.push(prefix, name.to_string(), PartKind::Macro, span, false)?;
                }
            }
            Item::Mod(m) => {
                let path = self.push(prefix, m.ident.to_string(), PartKind::Module, span, false)?;
                if let Some((_, items)) = &m.content {
                    self.items(items, &path)?;
                }
            }
            Item::Trait(t) => {
                let path = self.push(prefix, t.ident.to_string(), PartKind::Trait, span, false)?;
                for ti in &t.items {
                    let name = match ti {
                        TraitItem::Fn(f) => f.sig.ident.to_string(),
                        TraitItem::Const(c) => c.ident.to_string(),
                        TraitItem::Type(t) => t.ident.to_string(),
                        _ => continue,
                    };
                    self.push(&path, name, PartKind::Function, ti.span(), false)?;
                }
            }
            Item::Impl(i) => {
                let ty = squeeze(self.lines.slice(i.self_ty.span()));
                let key = match &i.trait_ {
                    Some((bang, tr, _)) => {
                        let neg = if bang.is_some() { "!" } else { "" };
                        format!("<{ty} as {neg}{}>", squeeze(self.lines.slice(tr.span())))
                    }
                    None => format!("<{ty}>"),
                };
                let path = self.push(prefix, key, PartKind::Impl, span, false)?;
                for ii in &i.items {
                    let (name, kind) = match ii {
                        ImplItem::Fn(f) => (f.sig.ident.to_string(), PartKind::Function),
                        ImplItem::Const(c) => (c.ident.to_string(), PartKind::Value),
                        ImplItem::Type(t) => (t.ident.to_string(), PartKind::Type),
                        _ => continue,
                    };
                    self.push(&path, name, kind, ii.span(), false)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = r#"
//! A file.
use std::fmt;

/// A thing.
pub struct Foo {
    /// Its size.
    pub size: u8,
}

impl Foo {
    pub fn new() -> Foo {
        Foo { size: 0 }
    }
}

impl fmt::Display for Foo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "foo")
    }
}

pub mod inner {
    pub enum Kind { A, B }
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {}

    #[tokio::test]
    async fn it_waits() {}

    fn helper() {}
}
"#;

    fn names(parts: &[Part]) -> Vec<String> {
        parts.iter().map(|p| p.path.join("::")).collect()
    }

    #[test]
    fn each_named_part_is_found_by_its_path() {
        let parts = parts(SRC).unwrap();
        let n = names(&parts);
        for want in [
            "Foo",
            "Foo::size",
            "<Foo>",
            "<Foo>::new",
            "<Foo as fmt::Display>",
            "<Foo as fmt::Display>::fmt",
            "inner",
            "inner::Kind",
            "inner::Kind::A",
            "tests::it_works",
        ] {
            assert!(n.contains(&want.to_owned()), "{want} not in {n:?}");
        }
        let new = parts
            .iter()
            .find(|p| p.path.join("::") == "<Foo>::new")
            .unwrap();
        assert_eq!((new.first_line, new.last_line), (12, 14));
        let foo = parts.iter().find(|p| p.path == ["Foo"]).unwrap();
        assert_eq!(foo.first_line, 5, "a doc comment belongs to its item");
    }

    #[test]
    fn a_test_is_a_function_whose_attribute_ends_in_test() {
        let parts = parts(SRC).unwrap();
        let test = |p: &str| parts.iter().find(|x| x.path.join("::") == p).unwrap().test;
        assert!(test("tests::it_works"));
        assert!(test("tests::it_waits"));
        assert!(!test("tests::helper"));
        assert!(!test("tests"));
    }

    #[test]
    fn definitions_of_one_path_under_each_cfg_are_one_part() {
        let src =
            "#[cfg(unix)]\nfn sync() -> u8 { 1 }\n\n#[cfg(not(unix))]\nfn sync() -> u8 { 2 }\n";
        let parts = parts(src).unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!((parts[0].first_line, parts[0].last_line), (1, 5));
        assert!(parts[0].text.contains('1') && parts[0].text.contains('2'));
    }

    #[test]
    fn a_file_that_does_not_parse_is_an_error_with_its_line() {
        let e = parts("fn ok() {}\nfn broken( {\n").unwrap_err();
        assert!(e.line >= 2, "{e}");
    }
}
