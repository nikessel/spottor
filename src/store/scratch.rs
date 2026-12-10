//! Scratch directories in spottor's own directory: files written for a moment, such as a commit
//! copied out of git, and removed again.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::Repo;

/// A scratch directory could not be cleared, made or written.
#[derive(Debug, thiserror::Error)]
#[error("cannot write {}: {source}", path.display())]
pub struct ScratchError {
    /// The path.
    path: PathBuf,
    /// The cause.
    #[source]
    source: io::Error,
}

/// A scratch directory, empty when made and removed when dropped.
#[derive(Debug)]
pub struct Scratch {
    root: PathBuf,
    removed: bool,
}

impl Scratch {
    /// A fresh, empty scratch directory `name` under spottor's directory of `repo`. A copy an
    /// earlier run left behind under the same name is cleared first.
    ///
    /// # Errors
    ///
    /// [`ScratchError`] when the old copy cannot be removed or the directory cannot be made.
    pub fn fresh(repo: &Repo, name: &str) -> Result<Scratch, ScratchError> {
        let root = repo.state_dir().join("history").join(name);
        clear(&root)?;
        fs::create_dir_all(&root).map_err(|source| ScratchError {
            path: root.clone(),
            source,
        })?;
        Ok(Scratch {
            root,
            removed: false,
        })
    }

    /// The directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Write `bytes` at `rel`, relative to the directory, making the directories it needs.
    ///
    /// # Errors
    ///
    /// [`ScratchError`] when a directory or the file cannot be written.
    pub fn write(&self, rel: &Path, bytes: &[u8]) -> Result<(), ScratchError> {
        let dest = self.root.join(rel);
        let io_err = |source| ScratchError {
            path: dest.clone(),
            source,
        };
        if let Some(dir) = dest.parent() {
            fs::create_dir_all(dir).map_err(io_err)?;
        }
        fs::write(&dest, bytes).map_err(io_err)
    }

    /// Remove the directory now, reporting a failure the drop could not.
    ///
    /// # Errors
    ///
    /// [`ScratchError`] when the directory cannot be removed.
    pub fn remove(mut self) -> Result<(), ScratchError> {
        self.removed = true;
        clear(&self.root)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !self.removed {
            // Nothing can be reported from a drop: a copy left behind is cleared before the next
            // scratch directory of the same name.
            let removed = clear(&self.root);
            drop(removed);
        }
    }
}

/// Remove `dir` and all in it; a directory that is not there is already clear.
fn clear(dir: &Path) -> Result<(), ScratchError> {
    match fs::remove_dir_all(dir) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(ScratchError {
            path: dir.to_owned(),
            source,
        }),
    }
}
