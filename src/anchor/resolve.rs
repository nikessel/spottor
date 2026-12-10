//! Resolving a selector to the content it selects now, and searching for content that moved.

use std::collections::BTreeMap;

use super::content::{ContentError, Worktree};
use super::hash::ObjectId;
use super::selector::{RelPath, Target, slugify};
use crate::model::kinds::ContentHash;
use crate::parse::cargo::{CargoError, Lint, LintLevel, dylint_level, lint_level};
use crate::parse::{ParseFailure, Part, PartKind, Session};

/// What a selector selects now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selected {
    /// Its hash: a blob id, or a tree id for a directory.
    pub id: ObjectId,
    /// The lines it covers in its file (none for a whole file or directory).
    pub lines: Option<(usize, usize)>,
    /// The content hashed, to keep in git and to diff against.
    pub content: Selection,
    /// For a named part: what it is and whether it is a test.
    pub part: Option<(PartKind, bool)>,
    /// For a lint: the lint and its level.
    pub lint: Option<(Lint, LintLevel)>,
}

/// The content behind a hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// A blob's bytes.
    Blob(Vec<u8>),
    /// A whole file, read only when its content is wanted (its hash may come from an index).
    File(RelPath),
    /// A directory: its tree objects, innermost first.
    Tree(Vec<Vec<u8>>),
}

/// Why a selector selects nothing now.
#[derive(Debug, thiserror::Error)]
pub enum ResolveError {
    /// The file or directory is not there.
    #[error("{0} does not exist")]
    Missing(RelPath),
    /// The directory is not there.
    #[error("{0}/ does not exist")]
    MissingDir(RelPath),
    /// A directory where a file was named.
    #[error("{0} is a directory; select it as `{0}/`")]
    IsDir(RelPath),
    /// The range runs past the end of the file.
    #[error("{file} has {lines} lines; the range runs past its end")]
    PastEnd {
        /// The file.
        file: String,
        /// How many lines it has.
        lines: usize,
    },
    /// No heading with the slug.
    #[error("{file} has no heading `#{slug}`")]
    NoHeading {
        /// The file.
        file: String,
        /// The slug.
        slug: String,
    },
    /// No part with the path.
    #[error("{file} has no part `{path}`")]
    NoPart {
        /// The file.
        file: String,
        /// The path.
        path: String,
    },
    /// Several parts match.
    #[error("`{path}` in {file} matches {}; write one of them in full", candidates.join(", "))]
    Ambiguous {
        /// The file.
        file: String,
        /// The path.
        path: String,
        /// What matched.
        candidates: Vec<String>,
    },
    /// The file could not be parsed.
    #[error("{file} is unreadable: {failure}")]
    Unreadable {
        /// The file.
        file: String,
        /// Why.
        failure: ParseFailure,
    },
    /// The manifest, or the crate root for a dylint lint, sets no level for the lint.
    #[error("{file} sets no level for the lint {lint}")]
    NoLint {
        /// The manifest or crate root.
        file: String,
        /// The lint.
        lint: String,
    },
    /// The manifest is malformed.
    #[error("{file}: {source}")]
    Manifest {
        /// The manifest.
        file: String,
        /// Why.
        #[source]
        source: CargoError,
    },
    /// Content could not be read.
    #[error(transparent)]
    Content(#[from] ContentError),
}

impl ResolveError {
    /// Whether the content could not be read at all (as opposed to being gone).
    pub fn is_unreadable(&self) -> bool {
        matches!(
            self,
            ResolveError::Unreadable { .. } | ResolveError::Manifest { .. }
        )
    }
}

/// A markdown section: a heading and the text up to the next heading of its level or higher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The slug (with `-1`, `-2` for a repeated heading).
    pub slug: String,
    /// The level, 1 to 6.
    pub level: usize,
    /// Its first line (the heading), 1-based.
    pub first: usize,
    /// Its last line.
    pub last: usize,
}

/// The lines of a file, each with its line ending.
pub fn split_lines(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.split_inclusive(|b| *b == b'\n').collect()
}

fn atx_heading(line: &str) -> Option<(usize, String)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let level = rest.len() - rest.trim_start_matches('#').len();
    if !(1..=6).contains(&level) {
        return None;
    }
    let after = &rest[level..];
    if !after.is_empty() && !after.starts_with([' ', '\t']) {
        return None;
    }
    let text = after.trim().trim_end_matches('#').trim_end();
    Some((level, text.to_owned()))
}

/// Every ATX heading's section in a markdown text (headings in fenced code do not count).
pub fn sections(text: &str) -> Vec<Section> {
    let lines: Vec<&str> = text.lines().collect();
    let mut heads: Vec<(usize, usize, String)> = Vec::new();
    let mut fence: Option<String> = None;
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let marker: String = t.chars().take_while(|c| *c == '`' || *c == '~').collect();
        if marker.len() >= 3
            && marker
                .chars()
                .all(|c| c == marker.chars().next().unwrap_or('`'))
        {
            match &fence {
                None => fence = Some(marker),
                Some(open) if marker.starts_with(open.as_str()) => fence = None,
                Some(_) => {}
            }
            continue;
        }
        if fence.is_none()
            && let Some((level, text)) = atx_heading(line)
        {
            heads.push((i + 1, level, text));
        }
    }
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut out = Vec::new();
    for (k, (line, level, text)) in heads.iter().enumerate() {
        let base = slugify(text);
        let n = seen.entry(base.clone()).or_insert(0);
        let slug = if *n == 0 { base } else { format!("{base}-{n}") };
        *n += 1;
        let last = heads
            .iter()
            .skip(k + 1)
            .find(|(_, l, _)| l <= level)
            .map_or(lines.len(), |(next, _, _)| next - 1);
        out.push(Section {
            slug,
            level: *level,
            first: *line,
            last,
        });
    }
    out
}

/// Text without whitespace.
fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// A type or trait without generic arguments or leading path: `fmt::Display` is `Display`.
fn simplify(s: &str) -> String {
    let mut depth = 0;
    let mut out = String::new();
    for c in squeeze(s).chars() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.rsplit("::").next().unwrap_or(&out).to_owned()
}

/// An impl segment `<T>` or `<T as R>`, split.
fn impl_key(seg: &str) -> Option<(String, Option<String>)> {
    let inner = seg.strip_prefix('<')?.strip_suffix('>')?;
    let mut depth = 0;
    for (i, b) in inner.bytes().enumerate() {
        match b {
            b'<' => depth += 1,
            b'>' => depth -= 1,
            b' ' if depth == 0 => {
                if let Some((ty, rest)) = inner.split_at_checked(i)
                    && let Some(tr) = rest.strip_prefix(" as ")
                {
                    return Some((ty.to_owned(), Some(tr.to_owned())));
                }
            }
            _ => {}
        }
    }
    Some((inner.to_owned(), None))
}

/// How one written segment matches one segment of a part: exactly, by an inherent impl, by a
/// trait impl, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum SegMatch {
    Exact,
    Inherent,
    Trait,
}

fn seg_match(want: &str, have: &str) -> Option<SegMatch> {
    if squeeze(want) == squeeze(have) {
        return Some(SegMatch::Exact);
    }
    let (hty, htr) = impl_key(have)?;
    match impl_key(want) {
        Some((wty, wtr)) => {
            let ty_ok = simplify(&wty) == simplify(&hty);
            let tr_ok = match (&wtr, &htr) {
                (None, None) => true,
                (Some(w), Some(h)) => simplify(w) == simplify(h),
                _ => false,
            };
            (ty_ok && tr_ok).then_some(SegMatch::Exact)
        }
        None => (simplify(want) == simplify(&hty)).then_some(if htr.is_none() {
            SegMatch::Inherent
        } else {
            SegMatch::Trait
        }),
    }
}

/// The part a written path names: exactly, else through impl blocks (an inherent impl first).
///
/// # Errors
///
/// Fails with `ResolveError::NoPart` when no part matches the path, and with
/// `ResolveError::Ambiguous` when several match it equally well.
pub fn find_part<'p>(
    parts: &'p [Part],
    want: &[String],
    file: &str,
) -> Result<&'p Part, ResolveError> {
    let written = want.join("::");
    let exact: Vec<&Part> = parts
        .iter()
        .filter(|p| {
            p.path.len() == want.len()
                && p.path
                    .iter()
                    .zip(want)
                    .all(|(h, w)| squeeze(h) == squeeze(w))
        })
        .collect();
    let pick = |c: Vec<&'p Part>| -> Result<&'p Part, ResolveError> {
        match c.as_slice() {
            [one] => Ok(one),
            [] => Err(ResolveError::NoPart {
                file: file.to_owned(),
                path: written.clone(),
            }),
            many => Err(ResolveError::Ambiguous {
                file: file.to_owned(),
                path: written.clone(),
                candidates: many.iter().map(|p| p.display_path()).collect(),
            }),
        }
    };
    if !exact.is_empty() {
        return pick(exact);
    }
    let scored: Vec<(SegMatch, &Part)> = parts
        .iter()
        .filter(|p| p.path.len() == want.len())
        .filter_map(|p| {
            let mut worst = SegMatch::Exact;
            for (h, w) in p.path.iter().zip(want) {
                worst = worst.max(seg_match(w, h)?);
            }
            Some((worst, p))
        })
        .collect();
    let best = scored.iter().map(|(s, _)| *s).min();
    pick(
        scored
            .into_iter()
            .filter(|(s, _)| Some(*s) == best)
            .map(|(_, p)| p)
            .collect(),
    )
}

/// Where content that no longer matches its selector was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Relocation {
    /// Found once, at this selector.
    Moved(Target),
    /// Found at several places; not guessed.
    Several(usize),
    /// Not found.
    NotFound,
}

/// Resolves selectors in a working tree.
#[derive(Debug)]
pub struct Resolver<'a> {
    /// The working tree.
    pub wt: Worktree<'a>,
    /// The parse session.
    pub session: Session<'a>,
    renames: std::cell::OnceCell<BTreeMap<String, String>>,
}

impl<'a> Resolver<'a> {
    /// A resolver over a working tree.
    pub fn new(wt: Worktree<'a>, session: Session<'a>) -> Resolver<'a> {
        Resolver {
            wt,
            session,
            renames: std::cell::OnceCell::new(),
        }
    }

    fn exists(&self, file: &RelPath) -> Result<(), ResolveError> {
        if !self.wt.is_file(file.as_str())? {
            return Err(if self.wt.is_dir(file.as_str())? {
                ResolveError::IsDir(file.clone())
            } else {
                ResolveError::Missing(file.clone())
            });
        }
        Ok(())
    }

    /// A file's content as git would store it.
    fn read_file(&self, file: &RelPath) -> Result<Vec<u8>, ResolveError> {
        self.exists(file)?;
        Ok(self.wt.content(file.as_str())?)
    }

    /// The parts of a file, from the parse cache by the file's blob id where it has them, so
    /// an unchanged file is not read.
    fn parts(&self, file: &RelPath) -> Result<std::rc::Rc<[Part]>, ResolveError> {
        self.exists(file)?;
        let id = self.wt.blob(file.as_str())?;
        let parsed = match self.session.cached(file.as_str(), id) {
            Some(r) => r,
            None => {
                let bytes = self.wt.content(file.as_str())?;
                self.session.parts(file.as_str(), &bytes)
            }
        };
        parsed.map_err(|failure| ResolveError::Unreadable {
            file: file.to_string(),
            failure,
        })
    }

    /// Whether some bytes hash to a reviewed hash, in the repository's object format.
    fn hashes_to(&self, bytes: &[u8], reviewed: &ContentHash) -> bool {
        self.wt.format().blob(bytes).matches(reviewed)
    }

    /// What a selector selects now.
    ///
    /// # Errors
    ///
    /// Fails with `ResolveError::Missing`, `MissingDir` or `IsDir` when the path is not there as
    /// named; with `PastEnd`, `NoHeading`, `NoPart`, `Ambiguous` or `NoLint` when the file holds no
    /// such selection; with `Unreadable` or `Manifest` when the file does not parse; and with
    /// `Content` when the working tree cannot be listed, read or hashed.
    pub fn select(&self, t: &Target) -> Result<Selected, ResolveError> {
        let blob = |bytes: Vec<u8>, lines| Selected {
            id: self.wt.format().blob(&bytes),
            lines,
            content: Selection::Blob(bytes),
            part: None,
            lint: None,
        };
        match t {
            Target::Dir(d) => {
                if !self.wt.is_dir(d.as_str())? {
                    return Err(ResolveError::MissingDir(d.clone()));
                }
                let (id, trees) = self.wt.dir_tree(d)?;
                Ok(Selected {
                    id,
                    lines: None,
                    content: Selection::Tree(trees),
                    part: None,
                    lint: None,
                })
            }
            Target::File(f) => {
                self.exists(f)?;
                Ok(Selected {
                    id: self.wt.blob(f.as_str())?,
                    lines: None,
                    content: Selection::File(f.clone()),
                    part: None,
                    lint: None,
                })
            }
            Target::Lines { file, first, last } => {
                let bytes = self.read_file(file)?;
                let lines = split_lines(&bytes);
                let Some(range) = first.checked_sub(1).and_then(|f| lines.get(f..*last)) else {
                    return Err(ResolveError::PastEnd {
                        file: file.to_string(),
                        lines: lines.len(),
                    });
                };
                Ok(blob(range.concat(), Some((*first, *last))))
            }
            Target::Heading { file, slug } => {
                let bytes = self.read_file(file)?;
                let text = String::from_utf8_lossy(&bytes);
                let want = slugify(slug);
                let s = sections(&text)
                    .into_iter()
                    .find(|s| s.slug == want)
                    .ok_or_else(|| ResolveError::NoHeading {
                        file: file.to_string(),
                        slug: slug.clone(),
                    })?;
                let lines = split_lines(&bytes);
                let range = s.first.checked_sub(1).and_then(|f| lines.get(f..s.last));
                let range = range.ok_or_else(|| ResolveError::PastEnd {
                    file: file.to_string(),
                    lines: lines.len(),
                })?;
                Ok(blob(range.concat(), Some((s.first, s.last))))
            }
            Target::Part { file, path } => {
                if let Some(lint) = (file.file_name() == "Cargo.toml")
                    .then(|| Lint::from_path(path))
                    .flatten()
                {
                    let bytes = self.read_file(file)?;
                    let text = String::from_utf8_lossy(&bytes);
                    let level = lint_level(&text, &lint)
                        .map_err(|source| ResolveError::Manifest {
                            file: file.to_string(),
                            source,
                        })?
                        .ok_or_else(|| ResolveError::NoLint {
                            file: file.to_string(),
                            lint: lint.to_string(),
                        })?;
                    let mut s = blob(lint.text(level).into_bytes(), None);
                    s.lint = Some((lint, level));
                    return Ok(s);
                }
                let parts = self.parts(file)?;
                // `lints::LIB::NAME` in a Rust file is a lint of a dylint library, set in the
                // crate root, unless an item has that very path.
                if let Some(lint) = (file.as_str().ends_with(".rs"))
                    .then(|| Lint::dylint_from_path(path))
                    .flatten()
                    .filter(|_| !parts.iter().any(|p| p.path == *path))
                {
                    let bytes = self.read_file(file)?;
                    let level =
                        dylint_level(&String::from_utf8_lossy(&bytes), &lint).ok_or_else(|| {
                            ResolveError::NoLint {
                                file: file.to_string(),
                                lint: lint.to_string(),
                            }
                        })?;
                    let mut s = blob(lint.text(level).into_bytes(), None);
                    s.lint = Some((lint, level));
                    return Ok(s);
                }
                let p = find_part(&parts, path, file.as_str())?;
                let mut s = blob(
                    p.text.clone().into_bytes(),
                    Some((p.first_line, p.last_line)),
                );
                s.part = Some((p.kind, p.test));
                Ok(s)
            }
        }
    }

    /// Whether a part selector names a lint rather than a part: a lint of the manifest's
    /// `[lints]`, or `lints::LIB::NAME` in a Rust file where no item has that path.
    fn names_lint(&self, file: &RelPath, path: &[String]) -> Result<bool, ResolveError> {
        if file.file_name() == "Cargo.toml" {
            return Ok(path.first().is_some_and(|p| p == "lints"));
        }
        if !file.as_str().ends_with(".rs") || Lint::dylint_from_path(path).is_none() {
            return Ok(false);
        }
        Ok(!self.parts(file)?.iter().any(|p| p.path == path))
    }

    /// The canonical selector of what a selector selects now (a part's full path, a heading's
    /// slug), so the spec holds one spelling.
    ///
    /// # Errors
    ///
    /// Fails, for a part selector, as `Resolver::select` does when the file is not there, does not
    /// parse, or has no single part with the path.
    pub fn canonical(&self, t: &Target) -> Result<Target, ResolveError> {
        match t {
            Target::Part { file, path } if !self.names_lint(file, path)? => {
                let parts = self.parts(file)?;
                let p = find_part(&parts, path, file.as_str())?;
                Ok(Target::Part {
                    file: file.clone(),
                    path: p.path.clone(),
                })
            }
            Target::Heading { file, slug } => Ok(Target::Heading {
                file: file.clone(),
                slug: slugify(slug),
            }),
            other => Ok(other.clone()),
        }
    }

    fn renamed(&self, file: &RelPath) -> Result<Option<RelPath>, ResolveError> {
        if let Some(r) = self.renames.get() {
            return Ok(follow(r, file));
        }
        let r = self.wt.renames()?;
        Ok(follow(self.renames.get_or_init(|| r), file))
    }

    /// Search for reviewed content that its selector no longer selects: in the same file, or in
    /// the file git saw it renamed to.
    ///
    /// # Errors
    ///
    /// Fails with `ResolveError::Content` when the working tree cannot be listed, read or hashed,
    /// or git cannot give its renames; a file that does not parse is searched no further.
    pub fn relocate(&self, t: &Target, reviewed: &ContentHash) -> Result<Relocation, ResolveError> {
        let file = t.path();
        let here = if self.wt.is_file(file.as_str())? {
            file.clone()
        } else {
            match self.renamed(file)? {
                Some(f) if self.wt.is_file(f.as_str())? => f,
                _ => return Ok(Relocation::NotFound),
            }
        };
        let found: Vec<Target> = match t {
            Target::Dir(_) => Vec::new(),
            Target::File(_) => {
                if here != *file && self.wt.blob(here.as_str())?.matches(reviewed) {
                    vec![Target::File(here)]
                } else {
                    Vec::new()
                }
            }
            Target::Lines { first, last, .. } => {
                let bytes = self.wt.content(here.as_str())?;
                let lines = split_lines(&bytes);
                let len = last - first + 1;
                (0..lines.len().saturating_sub(len - 1))
                    .filter(|&i| {
                        lines
                            .get(i..i + len)
                            .is_some_and(|range| self.hashes_to(&range.concat(), reviewed))
                    })
                    .map(|i| Target::Lines {
                        file: here.clone(),
                        first: i + 1,
                        last: i + len,
                    })
                    .collect()
            }
            Target::Heading { .. } => {
                let bytes = self.wt.content(here.as_str())?;
                let text = String::from_utf8_lossy(&bytes);
                let lines = split_lines(&bytes);
                sections(&text)
                    .into_iter()
                    .filter(|s| {
                        s.first
                            .checked_sub(1)
                            .and_then(|f| lines.get(f..s.last))
                            .is_some_and(|range| self.hashes_to(&range.concat(), reviewed))
                    })
                    .map(|s| Target::Heading {
                        file: here.clone(),
                        slug: s.slug,
                    })
                    .collect()
            }
            Target::Part { .. } => {
                match self.parts(&here) {
                    Ok(parts) => parts
                        .iter()
                        .filter(|p| self.hashes_to(p.text.as_bytes(), reviewed))
                        .map(|p| Target::Part {
                            file: here.clone(),
                            path: p.path.clone(),
                        })
                        .collect(),
                    // An unreadable file is reported by the selection itself.
                    Err(_) => Vec::new(),
                }
            }
        };
        Ok(match found.len() {
            0 => Relocation::NotFound,
            1 => found
                .into_iter()
                .next()
                .map_or(Relocation::NotFound, Relocation::Moved),
            n => Relocation::Several(n),
        })
    }
}

fn follow(renames: &BTreeMap<String, String>, file: &RelPath) -> Option<RelPath> {
    let mut cur = renames.get(file.as_str())?;
    // Follow a chain of renames, never looping.
    for _ in 0..renames.len() {
        match renames.get(cur) {
            Some(next) if next != file.as_str() => cur = next,
            _ => break,
        }
    }
    // A path git reports as renamed to is a valid relative path; anything else is no rename.
    RelPath::parse(cur).ok()
}
