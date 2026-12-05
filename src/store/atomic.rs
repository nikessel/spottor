//! Atomic file writes, as git does: write beside, sync, rename over, sync the directory.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The steps of an atomic write, for the test-only fault hook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// After the bytes are written to the temporary file.
    Written,
    /// After the temporary file is synced.
    Synced,
    /// After the rename.
    Renamed,
}

/// Why a write failed.
#[derive(Debug, thiserror::Error)]
#[error("cannot write {}: {source}", path.display())]
pub struct WriteError {
    /// The file being written.
    pub path: PathBuf,
    /// The cause.
    #[source]
    pub source: io::Error,
}

/// Write `bytes` to `path` atomically: a reader sees the old file or the new one, never a mix.
///
/// # Errors
///
/// Fails when the directory cannot be made, or the temporary file cannot be written, synced or
/// renamed over `path`; the temporary file is removed again, and the error says if that failed too.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), WriteError> {
    write_with(path, bytes, &mut |_| Ok(()))
}

/// Remove a file, syncing its directory.
///
/// # Errors
///
/// Fails when the file cannot be removed (it is absent, say) or its directory cannot be synced.
pub fn remove(path: &Path) -> Result<(), WriteError> {
    let err = |source| WriteError {
        path: path.to_owned(),
        source,
    };
    fs::remove_file(path).map_err(err)?;
    sync_dir(path).map_err(err)
}

fn temp_path(path: &Path) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the path names no file"))?
        .to_string_lossy();
    Ok(path.with_file_name(format!(".{name}.spottor-tmp-{}", std::process::id())))
}

/// The write, with a hook called after each stage; a hook error stops the write there.
pub(crate) fn write_with(
    path: &Path,
    bytes: &[u8],
    hook: &mut dyn FnMut(Stage) -> io::Result<()>,
) -> Result<(), WriteError> {
    let err = |source| WriteError {
        path: path.to_owned(),
        source,
    };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(err)?;
    }
    let tmp = temp_path(path).map_err(err)?;
    let result = (|| {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        hook(Stage::Written)?;
        file.sync_all()?;
        hook(Stage::Synced)?;
        fs::rename(&tmp, path)?;
        hook(Stage::Renamed)?;
        sync_dir(path)
    })();
    match result {
        Ok(()) => Ok(()),
        Err(failure) if tmp.exists() => match fs::remove_file(&tmp) {
            Ok(()) => Err(err(failure)),
            Err(cleanup) => Err(err(io::Error::other(format!(
                "{failure}; the temporary file {} could not be removed either: {cleanup}",
                tmp.display()
            )))),
        },
        Err(failure) => Err(err(failure)),
    }
}

#[cfg(unix)]
fn sync_dir(path: &Path) -> io::Result<()> {
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => File::open(dir)?.sync_all(),
        _ => Ok(()),
    }
}

#[cfg(not(unix))]
fn sync_dir(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fail_at(stage: Stage) -> impl FnMut(Stage) -> io::Result<()> {
        move |s| {
            if s == stage {
                Err(io::Error::other("cut"))
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn a_write_cut_before_the_rename_leaves_the_old_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.json");
        fs::write(&path, "old").unwrap();
        for stage in [Stage::Written, Stage::Synced] {
            assert!(write_with(&path, b"new", &mut fail_at(stage)).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), "old");
            assert_eq!(
                fs::read_dir(dir.path()).unwrap().count(),
                1,
                "temp file left after {stage:?}"
            );
        }
    }

    #[test]
    fn a_write_cut_after_the_rename_leaves_the_new_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.json");
        fs::write(&path, "old").unwrap();
        assert!(write_with(&path, b"new", &mut fail_at(Stage::Renamed)).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    }

    #[test]
    fn a_whole_write_replaces_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/a.json");
        write_atomic(&path, b"one").unwrap();
        write_atomic(&path, b"two").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "two");
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }
}
