//! The views on disk, and what a render changes in them.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{VIEWS_DIR, Views};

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

/// One view file a render changes: written (`new` is `Some`) or removed (`new` is `None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewChange {
    /// Path relative to the spec directory.
    pub path: PathBuf,
    /// The bytes on disk now, if the file exists.
    pub old: Option<Vec<u8>>,
    /// The bytes to write, or `None` to remove a view the spec no longer has.
    pub new: Option<Vec<u8>>,
}

/// The views on disk (every `.md` file under `views/`), by path relative to the spec directory;
/// empty when the spec has no views directory.
///
/// # Errors
///
/// Fails with `ViewError::Io` when a directory, an entry or a view file under `views/` cannot be
/// read.
pub fn written(spec_dir: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, ViewError> {
    let root = spec_dir.join(VIEWS_DIR);
    if !root.is_dir() {
        return Ok(BTreeMap::new());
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
    Ok(out)
}

/// What differs between the views the spec gives and those on disk, sorted by path.
pub fn changes(views: &Views, written: &BTreeMap<PathBuf, Vec<u8>>) -> Vec<ViewChange> {
    let mut out = Vec::new();
    for (path, bytes) in views.files() {
        let old = written.get(path);
        if old != Some(bytes) {
            out.push(ViewChange {
                path: path.clone(),
                old: old.cloned(),
                new: Some(bytes.clone()),
            });
        }
    }
    for (path, bytes) in written {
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
