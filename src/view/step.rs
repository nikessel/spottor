//! Keeping the committed views in step with the spec: what differs, and the diagnostics for it.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{VIEWS_DIR, Views};
use crate::diag::{Code, Diagnostic, Subject};
use crate::model::Spec;

/// A view directory that could not be read.
#[derive(Debug, thiserror::Error)]
pub enum ViewError {
    /// A file or directory of the views could not be read.
    #[error("cannot read {}: {source}", path.display())]
    Io {
        /// The path.
        path: PathBuf,
        /// The cause.
        #[source]
        source: io::Error,
    },
}

fn io_err(path: &Path) -> impl FnOnce(io::Error) -> ViewError + '_ {
    move |source| ViewError::Io {
        path: path.to_owned(),
        source,
    }
}

/// One view file to bring in step: written (`new` is `Some`) or removed (`new` is `None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewChange {
    /// Path relative to the spec directory.
    pub path: PathBuf,
    /// The bytes committed now, if the file exists.
    pub old: Option<Vec<u8>>,
    /// The bytes to write, or `None` to remove a view the spec no longer has.
    pub new: Option<Vec<u8>>,
}

/// The committed views (every `.md` file under `views/`), by path relative to the spec
/// directory; `None` when the spec has no views directory.
pub fn committed(spec_dir: &Path) -> Result<Option<BTreeMap<PathBuf, Vec<u8>>>, ViewError> {
    let root = spec_dir.join(VIEWS_DIR);
    if !root.is_dir() {
        return Ok(None);
    }
    let mut out = BTreeMap::new();
    let mut stack = vec![PathBuf::from(VIEWS_DIR)];
    while let Some(rel) = stack.pop() {
        let abs = spec_dir.join(&rel);
        for entry in fs::read_dir(&abs).map_err(io_err(&abs))? {
            let entry = entry.map_err(io_err(&abs))?;
            let child = rel.join(entry.file_name());
            let kind = entry.file_type().map_err(io_err(&abs))?;
            if kind.is_dir() {
                stack.push(child);
            } else if child.extension().is_some_and(|e| e == "md") {
                let path = spec_dir.join(&child);
                let bytes = fs::read(&path).map_err(io_err(&path))?;
                out.insert(child, bytes);
            }
        }
    }
    Ok(Some(out))
}

/// What differs between the views the spec gives and the committed ones, sorted by path.
pub fn changes(views: &Views, committed: &BTreeMap<PathBuf, Vec<u8>>) -> Vec<ViewChange> {
    let mut out = Vec::new();
    for (path, bytes) in views.files() {
        let old = committed.get(path);
        if old != Some(bytes) {
            out.push(ViewChange {
                path: path.clone(),
                old: old.cloned(),
                new: Some(bytes.clone()),
            });
        }
    }
    for (path, bytes) in committed {
        if !views.files().contains_key(path) {
            out.push(ViewChange {
                path: path.clone(),
                old: Some(bytes.clone()),
                new: None,
            });
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// The changes that bring the committed views in step with `spec`: none when the spec keeps no
/// views (no `views/` directory), since only `render` starts keeping them.
pub fn sync(spec_dir: &Path, spec: &Spec) -> Result<Vec<ViewChange>, ViewError> {
    Ok(match committed(spec_dir)? {
        Some(c) => changes(&Views::of(spec), &c),
        None => Vec::new(),
    })
}

/// Diagnostics for committed views out of step with the spec in `spec_dir` (absolute); `shown`
/// is the spec directory relative to the repository, for messages.
pub fn in_step(spec: &Spec, spec_dir: &Path, shown: &Path) -> Result<Vec<Diagnostic>, ViewError> {
    let Some(committed) = committed(spec_dir)? else {
        let at = shown.join(VIEWS_DIR);
        return Ok(vec![
            Diagnostic::new(
                Code::ViewsNotRendered,
                Subject::Spec,
                format!("the spec keeps no views: {} does not exist", at.display()),
            )
            .help("run `spottor render` to write them, then commit them"),
        ]);
    };
    let views = Views::of(spec);
    Ok(changes(&views, &committed)
        .into_iter()
        .map(|c| {
            let at = shown.join(&c.path);
            let why = match (&c.old, &c.new) {
                (None, _) => "is missing",
                (Some(_), None) => "is no view of this spec",
                (Some(_), Some(_)) => "differs from what `spottor render` would write",
            };
            Diagnostic::new(
                Code::ViewOutOfStep,
                Subject::File(at.clone()),
                format!("the view {} {why}", at.display()),
            )
            .at(at)
            .help("run `spottor render` to bring the views in step, then commit them")
        })
        .collect())
}
