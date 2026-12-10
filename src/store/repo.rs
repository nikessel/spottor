//! The repository: its root, its git directory (the linked worktree's own, where there is one),
//! and the specs around or below a directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The file that makes a directory a spec.
pub const SPEC_FILE: &str = "spec.json";

/// Why the repository cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    /// A `.git` file that does not name a git directory.
    #[error("{} does not name a git directory (expected `gitdir: PATH`)", .0.display())]
    BadGitFile(PathBuf),
    /// A file system error.
    #[error("cannot read {}: {source}", path.display())]
    Io {
        /// The path.
        path: PathBuf,
        /// The cause.
        #[source]
        source: io::Error,
    },
}

/// A repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    /// The root of the working tree.
    pub root: PathBuf,
    /// The git directory of this working tree, if it is a git repository.
    pub git_dir: Option<PathBuf>,
    /// The user's configuration directory, as the CLI read it from the environment.
    user_config: Option<PathBuf>,
}

fn io_err(path: &Path) -> impl FnOnce(io::Error) -> RepoError + '_ {
    move |source| RepoError::Io {
        path: path.to_owned(),
        source,
    }
}

impl Repo {
    /// Find the repository at or above `start`: the nearest `.git`, else the nearest `spottor.toml`,
    /// else `start` itself without git.
    ///
    /// # Errors
    ///
    /// Fails with `RepoError::Io` when `start` cannot be made canonical (it does not exist, say),
    /// and as [`Repo::find`] does.
    pub fn discover(start: &Path) -> Result<Repo, RepoError> {
        let start = fs::canonicalize(start).map_err(io_err(start))?;
        Ok(Self::find(&start)?.unwrap_or_else(|| Repo {
            // No repository at all: the start directory stands in as the root, so a spec in a
            // plain directory is still checked.
            root: start.clone(),
            git_dir: None,
            user_config: None,
        }))
    }

    /// The repository at or above `start` (canonical), or `None` when there is neither a `.git`
    /// nor a `spottor.toml` at or above it.
    ///
    /// # Errors
    ///
    /// Fails with `RepoError::Io` when a `.git` file cannot be read, and `RepoError::BadGitFile`
    /// when it does not start with `gitdir:`.
    pub fn find(start: &Path) -> Result<Option<Repo>, RepoError> {
        for dir in start.ancestors() {
            let dot_git = dir.join(".git");
            if dot_git.is_dir() {
                return Ok(Some(Repo {
                    root: dir.to_owned(),
                    git_dir: Some(dot_git),
                    user_config: None,
                }));
            }
            if dot_git.is_file() {
                let text = fs::read_to_string(&dot_git).map_err(io_err(&dot_git))?;
                let target = text
                    .trim()
                    .strip_prefix("gitdir:")
                    .map(str::trim)
                    .ok_or(RepoError::BadGitFile(dot_git.clone()))?;
                let git_dir = dir.join(target);
                return Ok(Some(Repo {
                    root: dir.to_owned(),
                    git_dir: Some(git_dir),
                    user_config: None,
                }));
            }
        }
        for dir in start.ancestors() {
            if dir.join("spottor.toml").is_file() || dir.join(".config/spottor.toml").is_file() {
                return Ok(Some(Repo {
                    root: dir.to_owned(),
                    git_dir: None,
                    user_config: None,
                }));
            }
        }
        Ok(None)
    }

    /// A repository without git at `root`, such as a commit's tree copied out of git, that reads
    /// the user's configuration directory as `self` does.
    pub fn without_git(&self, root: PathBuf) -> Repo {
        Repo {
            root,
            git_dir: None,
            user_config: self.user_config.clone(),
        }
    }

    /// The repository, with the user's configuration directory (`$XDG_CONFIG_HOME` or
    /// `~/.config`) the CLI read.
    pub fn with_user_config(self, dir: Option<PathBuf>) -> Repo {
        Repo {
            user_config: dir,
            ..self
        }
    }

    /// The user's configuration directory; `None` where it is unknown.
    pub fn user_config(&self) -> Option<&Path> {
        self.user_config.as_deref()
    }

    /// spottor's own directory: `<git dir>/spottor`, or `.spottor` at the root without git.
    pub fn state_dir(&self) -> PathBuf {
        match &self.git_dir {
            Some(g) => g.join("spottor"),
            None => self.root.join(".spottor"),
        }
    }

    /// The git directory every working tree of the repository shares: a linked worktree's
    /// `commondir`, else its own git directory.
    pub fn common_dir(&self) -> Option<PathBuf> {
        let git_dir = self.git_dir.as_ref()?;
        match fs::read_to_string(git_dir.join("commondir")) {
            Ok(text) => Some(git_dir.join(text.trim())),
            Err(_) => Some(git_dir.clone()),
        }
    }

    /// The write lock.
    pub fn lock_path(&self) -> PathBuf {
        self.state_dir().join("lock")
    }

    /// A path relative to the root, for messages; unchanged when outside the root.
    pub fn relative<'a>(&self, path: &'a Path) -> &'a Path {
        match path.strip_prefix(&self.root) {
            Ok(inside) => inside,
            Err(_) => path,
        }
    }

    /// The spec whose directory holds `dir` (or is `dir`), looking no higher than the root.
    pub fn spec_around(&self, dir: &Path) -> Option<PathBuf> {
        dir.ancestors()
            .take_while(|d| d.starts_with(&self.root))
            .find(|d| d.join(SPEC_FILE).is_file())
            .map(Path::to_owned)
    }

    /// The specs at or below `under`: each directory holding `spec.json`, not looking inside a spec.
    ///
    /// # Errors
    ///
    /// Fails with `RepoError::Io` when a directory or its entries cannot be read.
    pub fn find_specs(&self, under: &Path) -> Result<Vec<PathBuf>, RepoError> {
        let mut found = Vec::new();
        let mut stack = vec![under.to_owned()];
        while let Some(dir) = stack.pop() {
            if dir.join(SPEC_FILE).is_file() {
                found.push(dir);
                continue;
            }
            for entry in fs::read_dir(&dir).map_err(io_err(&dir))? {
                let entry = entry.map_err(io_err(&dir))?;
                let name = entry.file_name();
                let skip = name.to_string_lossy().starts_with('.') || name == "target";
                if !skip && entry.file_type().map_err(io_err(&dir))?.is_dir() {
                    stack.push(entry.path());
                }
            }
        }
        found.sort();
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_are_found_at_or_below_the_start() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join(".git")).unwrap();
        for d in ["a/spec1", "b/c/spec2", "a/spec1/areas/X", "target/spec3"] {
            fs::create_dir_all(root.join(d)).unwrap();
            fs::write(root.join(d).join(SPEC_FILE), "{}").unwrap();
        }
        let repo = Repo::discover(&root.join("a")).unwrap();
        let rel = |v: Vec<PathBuf>| {
            v.iter()
                .map(|p| repo.relative(p).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            rel(repo.find_specs(&repo.root).unwrap()),
            vec![PathBuf::from("a/spec1"), PathBuf::from("b/c/spec2")]
        );
        assert_eq!(
            rel(repo.find_specs(&repo.root.join("b")).unwrap()),
            vec![PathBuf::from("b/c/spec2")]
        );
    }

    #[test]
    fn the_spec_around_a_directory_is_found_no_higher_than_the_root() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(SPEC_FILE), "{}").unwrap();
        let root = dir.path().join("repo");
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::create_dir_all(root.join("s/areas/X")).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("s").join(SPEC_FILE), "{}").unwrap();
        let repo = Repo::discover(&root).unwrap();
        let around = |d: &str| repo.spec_around(&repo.root.join(d));
        assert_eq!(around("s/areas/X"), Some(repo.root.join("s")));
        assert_eq!(around("s"), Some(repo.root.join("s")));
        // The spec above the root is not the repository's.
        assert_eq!(around("src"), None);
    }

    #[test]
    fn a_linked_worktree_uses_its_own_git_dir() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("wt");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(".git"), "gitdir: /elsewhere/.git/worktrees/wt\n").unwrap();
        let repo = Repo::discover(&root).unwrap();
        assert_eq!(
            repo.lock_path(),
            PathBuf::from("/elsewhere/.git/worktrees/wt/spottor/lock")
        );
    }

    #[test]
    fn a_linked_worktree_shares_the_common_git_dir() {
        let dir = tempfile::tempdir().unwrap();
        let own = dir.path().join("main/.git/worktrees/wt");
        fs::create_dir_all(&own).unwrap();
        fs::write(own.join("commondir"), "../..\n").unwrap();
        let root = dir.path().join("wt");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
        let repo = Repo::discover(&root).unwrap();
        assert_eq!(
            fs::canonicalize(repo.common_dir().unwrap()).unwrap(),
            fs::canonicalize(dir.path().join("main/.git")).unwrap()
        );
    }
}
