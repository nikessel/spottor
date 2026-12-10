//! From a file to its items: the requirements and guards whose anchors govern a file or one of its
//! lines, and
//! for a file none governs, the items that govern the files beside it.

use std::collections::BTreeSet;

use super::content::ContentError;
use super::resolve::{ResolveError, Resolver};
use super::selector::{RelPath, Target};
use crate::model::Spec;
use crate::model::kinds::Role;
use crate::model::spec::Holder;

/// One anchor that governs a file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Governing {
    /// The requirement or guard.
    pub item: Holder,
    /// What the anchor does for it.
    pub role: Role,
    /// The selector.
    pub selector: String,
    /// The lines it covers in the file, when it covers part of it.
    pub lines: Option<(usize, usize)>,
    /// The requirement's title, or the guard's sentence.
    pub title: String,
}

/// The answer of `which`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Which {
    /// The items that govern the file (or line).
    Governed(Vec<Governing>),
    /// No item governs it; these govern files in the directory named.
    Neighbours {
        /// The nearest directory whose files some item governs.
        dir: String,
        /// The items, with the anchors in that directory.
        items: Vec<Governing>,
    },
    /// No item governs the file or anything near it.
    Nothing,
}

/// Every anchor of the spec that governs `file` (any line), with the lines it covers.
fn governing(spec: &Spec, res: &Resolver<'_>, file: &str) -> Result<Vec<Governing>, ContentError> {
    let mut out = Vec::new();
    for h in spec.anchored() {
        if h.retired {
            continue;
        }
        for (role, a) in h.anchors {
            let Ok(t) = Target::parse(a.as_str()) else {
                continue;
            };
            let covers = match &t {
                Target::Dir(d) => d.contains(file),
                other => other.path().as_str() == file,
            };
            if !covers {
                continue;
            }
            let lines = if t.is_whole() {
                None
            } else {
                match res.select(&t) {
                    Ok(s) => s.lines,
                    Err(ResolveError::Content(e)) => return Err(e),
                    // A part that cannot be resolved now still governs its file, at no line.
                    Err(_) => None,
                }
            };
            out.push(Governing {
                item: h.holder.clone(),
                role,
                selector: a.as_str().to_owned(),
                lines,
                title: h.title.to_owned(),
            });
        }
    }
    out.sort();
    Ok(out)
}

/// The items that govern `file` (and `line`, when given), else those of its neighbours.
///
/// # Errors
///
/// Fails with the `ContentError` of a working tree whose files cannot be listed, read or hashed; an
/// anchor that resolves to nothing still governs its file.
pub fn which(
    spec: &Spec,
    res: &Resolver<'_>,
    file: &RelPath,
    line: Option<usize>,
) -> Result<Which, ContentError> {
    let mut here = governing(spec, res, file.as_str())?;
    if let Some(l) = line {
        here.retain(|g| g.lines.is_none_or(|(a, b)| a <= l && l <= b));
    }
    if !here.is_empty() {
        return Ok(Which::Governed(here));
    }
    let mut dir = file.parent().map(str::to_owned);
    loop {
        let d = match &dir {
            Some(d) => d.clone(),
            // The root.
            None => String::new(),
        };
        let mut seen = BTreeSet::new();
        let mut items = Vec::new();
        for f in res.wt.files_under(&d)? {
            if f == file.as_str() {
                continue;
            }
            for g in governing(spec, res, f)? {
                if seen.insert((g.item.clone(), g.selector.clone())) {
                    items.push(g);
                }
            }
        }
        if !items.is_empty() {
            items.sort();
            return Ok(Which::Neighbours { dir: d, items });
        }
        match dir {
            None => return Ok(Which::Nothing),
            Some(d) => dir = d.rsplit_once('/').map(|(p, _)| p.to_owned()),
        }
    }
}
