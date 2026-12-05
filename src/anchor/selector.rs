//! The selector grammar: what an anchor selects, written as text in the spec.
//!
//! - `src/store/` a directory (ends in `/`), hashed as git's tree of it
//! - `src/store/lock.rs` a file, hashed as git's blob of it
//! - `src/store/lock.rs:10-20` lines 10 to 20 (`:10` for one line)
//! - `docs/guide.md#the-lock` a markdown heading by its slug, with its section
//! - `src/store/lock.rs::LockGuard::acquire` a named part, found by the file's parser
//! - `Cargo.toml::lints::clippy::unwrap_used` a lint in a manifest's `[lints]`
//!
//! Paths are relative to the repository root and written with `/`.

use std::fmt;

use crate::model::text::NonEmptyText;

/// A path relative to the repository root, written with `/`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelPath(String);

impl RelPath {
    /// Parse a relative path: no leading `/`, no `.` or `..` and no empty component.
    ///
    /// # Errors
    ///
    /// Fails with `SelectorFault::BadPath` when the path is empty, starts with `/`, holds a `\`, or
    /// has an empty, `.` or `..` component.
    pub fn parse(s: &str) -> Result<RelPath, SelectorError> {
        let ok = !s.is_empty()
            && !s.starts_with('/')
            && !s.contains('\\')
            && s.split('/').all(|c| !c.is_empty() && c != "." && c != "..");
        if ok {
            Ok(RelPath(s.to_owned()))
        } else {
            Err(SelectorFault::BadPath.at(s))
        }
    }

    /// The path as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether `other` is this path or lies below it.
    pub fn contains(&self, other: &str) -> bool {
        other == self.0
            || other
                .strip_prefix(self.0.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    }

    /// The parent directory, if any.
    pub fn parent(&self) -> Option<&str> {
        self.0.rsplit_once('/').map(|(p, _)| p)
    }

    /// The file name.
    pub fn file_name(&self) -> &str {
        self.0.rsplit_once('/').map_or(&self.0, |(_, n)| n)
    }
}

impl fmt::Display for RelPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What an anchor selects.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Target {
    /// A directory, recursively.
    Dir(RelPath),
    /// A whole file.
    File(RelPath),
    /// Lines of a file, both ends included, counted from 1.
    Lines {
        /// The file.
        file: RelPath,
        /// The first line.
        first: usize,
        /// The last line.
        last: usize,
    },
    /// A markdown heading, by its slug, with its section.
    Heading {
        /// The file.
        file: RelPath,
        /// The slug.
        slug: String,
    },
    /// A named part, found by the file's parser.
    Part {
        /// The file.
        file: RelPath,
        /// The path within the file.
        path: Vec<String>,
    },
}

/// Why a selector does not parse: the text, and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{text}` {why}")]
pub struct SelectorError {
    /// The text that does not parse.
    pub text: String,
    /// What is wrong with it.
    pub why: SelectorFault,
}

/// What is wrong with a selector's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SelectorFault {
    /// A bad path.
    #[error("is not a path relative to the repository root (no leading `/`, no `.` or `..`)")]
    BadPath,
    /// A bad line range.
    #[error("is not a line range: write `FILE:FIRST-LAST` with 1 <= FIRST <= LAST")]
    BadLines,
    /// An empty part of a named path.
    #[error("has an empty name in its path; write `FILE::outer::inner`")]
    BadPart,
    /// An empty heading.
    #[error("names no heading after `#`")]
    BadHeading,
    /// A typed path that leads out of the repository.
    #[error("leads outside the repository root")]
    LeavesRoot,
}

impl SelectorFault {
    /// This fault in `text`.
    fn at(self, text: &str) -> SelectorError {
        SelectorError {
            text: text.to_owned(),
            why: self,
        }
    }
}

/// Split a part path at `::` outside angle brackets (`<Foo as fmt::Display>::fmt`).
fn split_part_path(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ':' if depth == 0 && chars.peek() == Some(&':') => {
                chars.next();
                out.push(cur.trim().to_owned());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    out.push(cur.trim().to_owned());
    out
}

fn parse_lines(s: &str) -> Option<(usize, usize)> {
    let (a, b) = s.split_once('-').unwrap_or((s, s));
    let all_digits = |x: &str| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit());
    if !all_digits(a) || !all_digits(b) {
        return None;
    }
    let (first, last) = (a.parse().ok()?, b.parse().ok()?);
    (first >= 1 && first <= last).then_some((first, last))
}

/// Split a selector into its path and the rest, in the order [`Target::parse`] reads them.
fn split_path(s: &str) -> (&str, &str) {
    let at = if let Some(i) = s.find("::") {
        i
    } else if let Some(i) = s.rfind('#') {
        i
    } else if let Some(i) = s.rfind(':') {
        i
    } else if s.ends_with('/') {
        s.len() - 1
    } else {
        s.len()
    };
    s.split_at(at)
}

/// A selector typed in `base`, a directory relative to the root (`""` at the root), written
/// relative to the root: its path joined to `base`, with `.` and `..` resolved by their text alone,
/// so that it can name content that is gone.
///
/// # Errors
///
/// Fails with `SelectorFault::BadPath` when the path is absolute, and with
/// `SelectorFault::LeavesRoot` when its `..` climb above the root.
pub fn rebase(s: &str, base: &str) -> Result<String, SelectorError> {
    let (path, rest) = split_path(s);
    if path.starts_with('/') {
        return Err(SelectorFault::BadPath.at(path));
    }
    let mut parts: Vec<&str> = base.split('/').filter(|c| !c.is_empty()).collect();
    for c in path.split('/') {
        match c {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(SelectorFault::LeavesRoot.at(s));
                }
            }
            c => parts.push(c),
        }
    }
    Ok(format!("{}{rest}", parts.join("/")))
}

impl Target {
    /// Parse a selector.
    ///
    /// # Errors
    ///
    /// Fails with `SelectorFault::BadPart`, `BadHeading` or `BadLines` when the part path, the slug
    /// or the line range is malformed, and with `SelectorFault::BadPath` when the path is not a
    /// relative path.
    pub fn parse(s: &str) -> Result<Target, SelectorError> {
        if let Some((file, rest)) = s.split_once("::") {
            let path = split_part_path(rest);
            if path.iter().any(String::is_empty) {
                return Err(SelectorFault::BadPart.at(s));
            }
            return Ok(Target::Part {
                file: RelPath::parse(file)?,
                path,
            });
        }
        if let Some((file, slug)) = s.rsplit_once('#') {
            let slug = NonEmptyText::new(slug).map_err(|_| SelectorFault::BadHeading.at(s))?;
            return Ok(Target::Heading {
                file: RelPath::parse(file)?,
                slug: slug.into(),
            });
        }
        if let Some((file, range)) = s.rsplit_once(':') {
            let (first, last) = parse_lines(range).ok_or_else(|| SelectorFault::BadLines.at(s))?;
            return Ok(Target::Lines {
                file: RelPath::parse(file)?,
                first,
                last,
            });
        }
        if let Some(dir) = s.strip_suffix('/') {
            return Ok(Target::Dir(RelPath::parse(dir)?));
        }
        Ok(Target::File(RelPath::parse(s)?))
    }

    /// The file (or directory) the selector reads.
    pub fn path(&self) -> &RelPath {
        match self {
            Target::Dir(p) | Target::File(p) => p,
            Target::Lines { file, .. }
            | Target::Heading { file, .. }
            | Target::Part { file, .. } => file,
        }
    }

    /// Whether the selector covers a whole file or directory (not a part of a file).
    pub fn is_whole(&self) -> bool {
        matches!(self, Target::Dir(_) | Target::File(_))
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Target::Dir(p) => write!(f, "{p}/"),
            Target::File(p) => write!(f, "{p}"),
            Target::Lines { file, first, last } if first == last => write!(f, "{file}:{first}"),
            Target::Lines { file, first, last } => write!(f, "{file}:{first}-{last}"),
            Target::Heading { file, slug } => write!(f, "{file}#{slug}"),
            Target::Part { file, path } => write!(f, "{file}::{}", path.join("::")),
        }
    }
}

/// The slug of a heading, as GitHub makes it: lower case, spaces to `-`, other punctuation dropped.
pub fn slugify(text: &str) -> String {
    text.trim()
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_selector_parses_and_prints_back() {
        for s in [
            "src/store/",
            "src/store/lock.rs",
            "src/a.rs:10-20",
            "src/a.rs:7",
            "docs/guide.md#the-lock",
            "src/a.rs::LockGuard::acquire",
            "src/a.rs::<Foo as fmt::Display>::fmt",
            "Cargo.toml::lints::clippy::unwrap_used",
        ] {
            let t = Target::parse(s).unwrap();
            assert_eq!(t.to_string(), s);
        }
        assert_eq!(
            Target::parse("src/a.rs::<Foo as fmt::Display>::fmt").unwrap(),
            Target::Part {
                file: RelPath::parse("src/a.rs").unwrap(),
                path: vec!["<Foo as fmt::Display>".into(), "fmt".into()],
            }
        );
    }

    #[test]
    fn bad_selectors_are_refused() {
        for s in [
            "/abs", "a/../b", "a.rs:0-3", "a.rs:5-3", "a.rs:x", "a.rs::", "a.md#", "",
        ] {
            assert!(Target::parse(s).is_err(), "{s}");
        }
    }

    #[test]
    fn a_typed_selector_is_read_from_where_it_was_typed() {
        for (typed, base, root) in [
            ("a.rs::f", "src", "src/a.rs::f"),
            ("../x.rs::T::f", "src/cli", "src/x.rs::T::f"),
            ("./b/c.md#the-lock", "docs", "docs/b/c.md#the-lock"),
            ("a.rs:3-9", "src", "src/a.rs:3-9"),
            ("../store/", "src/cli", "src/store/"),
            ("../../README.md", "src/cli", "README.md"),
            ("src/a.rs", "", "src/a.rs"),
        ] {
            assert_eq!(rebase(typed, base).unwrap(), root, "{typed} in {base}");
        }
        assert_eq!(
            rebase("../../x.rs", "src"),
            Err(SelectorFault::LeavesRoot.at("../../x.rs"))
        );
        assert!(rebase("/abs.rs", "src").is_err());
    }

    #[test]
    fn a_heading_slug_is_made_as_github_makes_it() {
        assert_eq!(slugify("The Lock: how it works!"), "the-lock-how-it-works");
        assert_eq!(slugify("Part B12 and_more"), "part-b12-and_more");
    }
}
