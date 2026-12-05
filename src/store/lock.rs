//! The write lock in the git directory: refused at once, naming the lock; a stale one reported.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Why the lock was not taken.
#[derive(Debug, thiserror::Error)]
pub enum LockError {
    /// Another run holds it.
    #[error(
        "another spottor run holds the write lock {} (process {pid}); wait for it to finish",
        path.display()
    )]
    Held {
        /// The lock file.
        path: PathBuf,
        /// The holder's process id, as written in the lock.
        pid: String,
    },
    /// The holder is gone.
    #[error(
        "the write lock {} was left by process {pid}, which is no longer running; if no spottor run is active, remove it with `rm {}`",
        path.display(),
        path.display()
    )]
    Stale {
        /// The lock file.
        path: PathBuf,
        /// The pid it names.
        pid: String,
    },
    /// The lock could not be created or read.
    #[error("cannot take the write lock {}: {source}", path.display())]
    Io {
        /// The lock file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: io::Error,
    },
}

/// A held lock, released when dropped.
#[derive(Debug)]
pub struct LockGuard {
    path: PathBuf,
}

impl LockGuard {
    /// Take the lock at `path`, refusing at once if it exists.
    ///
    /// # Errors
    ///
    /// Fails with `LockError::Held` when a live process holds the lock, `LockError::Stale` when the
    /// process the lock names is gone, and `LockError::Io` when the lock cannot be created, written
    /// or read.
    pub fn acquire(path: &Path) -> Result<LockGuard, LockError> {
        let io_err = |source| LockError::Io {
            path: path.to_owned(),
            source,
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(io_err)?;
        }
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(mut file) => {
                let guard = LockGuard {
                    path: path.to_owned(),
                };
                writeln!(file, "{}", std::process::id()).map_err(io_err)?;
                file.sync_all().map_err(io_err)?;
                Ok(guard)
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                let pid = match fs::read_to_string(path).map_err(io_err)?.trim() {
                    // The holder took the lock and has not yet written its pid.
                    "" => "unknown".to_owned(),
                    pid => pid.to_owned(),
                };
                if process_alive(&pid) {
                    Err(LockError::Held {
                        path: path.to_owned(),
                        pid,
                    })
                } else {
                    Err(LockError::Stale {
                        path: path.to_owned(),
                        pid,
                    })
                }
            }
            Err(e) => Err(io_err(e)),
        }
    }

    /// The lock file.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        // Nothing can be reported from a drop; a lock left behind is reported as stale next run.
        if let Err(e) = fs::remove_file(&self.path) {
            eprintln!(
                "warning: could not remove the write lock {}: {e}",
                self.path.display()
            );
        }
    }
}

/// Whether a process with this id runs. Where that cannot be told, assume it does.
fn process_alive(pid: &str) -> bool {
    if cfg!(target_os = "linux") {
        match pid.parse::<u32>() {
            Ok(n) => Path::new("/proc").join(n.to_string()).exists(),
            Err(_) => true,
        }
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_lock_is_refused_naming_the_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("spottor/lock");
        let first = LockGuard::acquire(&path).unwrap();
        let err = LockGuard::acquire(&path).unwrap_err();
        assert!(matches!(err, LockError::Held { .. }));
        assert!(err.to_string().contains(&path.display().to_string()));
        drop(first);
        assert!(!path.exists());
        LockGuard::acquire(&path).unwrap();
    }

    #[test]
    fn a_stale_lock_is_reported_with_how_to_remove_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lock");
        fs::write(&path, "999999999\n").unwrap();
        let err = LockGuard::acquire(&path).unwrap_err();
        assert!(matches!(err, LockError::Stale { .. }), "{err}");
        assert!(err.to_string().contains("rm "));
        assert!(
            path.exists(),
            "a stale lock is never removed by spottor itself"
        );
    }

    #[test]
    fn a_lock_whose_holder_has_not_yet_written_its_pid_is_held_not_stale() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lock");
        fs::write(&path, "").unwrap();
        let err = LockGuard::acquire(&path).unwrap_err();
        assert!(matches!(err, LockError::Held { .. }), "{err}");
        assert!(err.to_string().contains("process unknown"), "{err}");
    }
}
