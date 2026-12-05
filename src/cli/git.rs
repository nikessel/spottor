//! What spottor asks of git: the main branch, commits, merge bases and the spec at a commit.
//!
//! git is needed for history only. Every call runs the `git` program in the working tree's root;
//! a command that needs history in a directory with no repository says that it needs git.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::store::load::{Outcome, load};
use crate::store::{Repo, Scratch, ScratchError};

/// Why git could not answer.
#[derive(Debug, thiserror::Error)]
pub enum GitError {
    /// The command reads history and there is no git repository.
    #[error(
        "`spottor {command}` needs git: it reads the history, and {} is in no git repository",
        root.display()
    )]
    Absent {
        /// The command that needs history.
        command: &'static str,
        /// Where spottor looked.
        root: PathBuf,
    },
    /// The git program could not be started.
    #[error("cannot run git (is it installed?): {0}")]
    Spawn(#[source] io::Error),
    /// git ran and failed.
    #[error("`git {args}` failed: {stderr}")]
    Failed {
        /// The arguments.
        args: String,
        /// What git said.
        stderr: String,
    },
    /// A revision names no commit.
    #[error("`{rev}` names no commit in the repository at {}", root.display())]
    NoCommit {
        /// The revision.
        rev: String,
        /// The root of the repository asked.
        root: PathBuf,
    },
    /// None of the places the main branch is looked for holds one.
    #[error(
        "no main branch found: no origin/HEAD, no `main` and no `master`; set `main_branch` in [spec] of spottor.toml"
    )]
    NoMainBranch,
    /// git printed something spottor cannot read.
    #[error("cannot read the output of `git {args}`: {why}")]
    Output {
        /// The arguments.
        args: String,
        /// What is wrong.
        why: OutputFault,
    },
    /// The spec read out of git could not be loaded.
    #[error(transparent)]
    Load(#[from] crate::store::load::LoadError),
    /// A file could not be written while copying the spec out of git.
    #[error(transparent)]
    Scratch(#[from] ScratchError),
}

/// What is wrong with what git printed.
#[derive(Debug, thiserror::Error)]
pub enum OutputFault {
    /// The output is not UTF-8.
    #[error(transparent)]
    Text(#[from] std::string::FromUtf8Error),
    /// What should be a commit id is not one.
    #[error("not a full commit id")]
    NotCommitId,
    /// A path in a listing is not UTF-8.
    #[error("a path is not UTF-8")]
    PathNotUtf8,
    /// A listing entry has no tab before its path.
    #[error("no tab")]
    NoTab,
    /// A listing entry lacks its mode, type or object.
    #[error("an entry has fewer than three fields")]
    FewFields,
    /// The child's stdin was not piped.
    #[error("no stdin")]
    NoStdin,
    /// The child's stdout was not piped.
    #[error("no stdout")]
    NoStdout,
    /// The thread writing to git panicked.
    #[error("the writer thread panicked")]
    WriterPanicked,
    /// An object header has no line end.
    #[error("a header has no end")]
    HeaderEnd,
    /// An object header is not UTF-8.
    #[error("a header is not UTF-8")]
    HeaderNotUtf8,
    /// An object header has no size.
    #[error("a header without a size")]
    NoSize,
    /// The output ends before the object's bytes and the line end after them.
    #[error("the output ends inside an object of {size} bytes")]
    EndsInside {
        /// The size the header gave.
        size: usize,
    },
    /// Not as many objects as were asked for.
    #[error("{read} objects read, {asked} asked for")]
    Count {
        /// The objects read.
        read: usize,
        /// The objects asked for.
        asked: usize,
    },
}

/// Where the main branch was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainSource {
    /// `[spec] main_branch` in the configuration.
    Configured,
    /// `origin/HEAD`, which `git clone` records with no network call.
    OriginHead,
    /// A local branch `main`.
    Main,
    /// A local branch `master`.
    Master,
}

/// The main branch: the one whose ids are final.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainBranch {
    /// A revision git reads (`origin/main`, `main`).
    pub rev: String,
    /// Where it was found.
    pub source: MainSource,
}

impl MainBranch {
    /// The branch name to show and to write into the configuration (`main`, not `origin/main`).
    pub fn name(&self) -> &str {
        match self.source {
            MainSource::OriginHead => self.rev.strip_prefix("origin/").unwrap_or(&self.rev),
            _ => &self.rev,
        }
    }
}

/// A git repository spottor may ask about history.
#[derive(Debug, Clone)]
pub struct Git {
    root: PathBuf,
}

/// A full commit id: 40 hex digits (SHA-1) or 64 (SHA-256).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit(String);

impl Commit {
    /// A full commit id, or `None` when `hex` is not 40 or 64 lower-case hex digits.
    pub fn parse(hex: &str) -> Option<Commit> {
        let digits = hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        (digits && matches!(hex.len(), 40 | 64)).then(|| Commit(hex.to_owned()))
    }

    /// The id as hex.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The id as hex, owned.
    pub fn into_string(self) -> String {
        self.0
    }
}

impl Git {
    /// The git repository of `repo`, or an error naming the command that needs it.
    ///
    /// # Errors
    ///
    /// Fails with `GitError::Absent` when the repository has no git directory.
    pub fn of(repo: &Repo, command: &'static str) -> Result<Git, GitError> {
        match &repo.git_dir {
            Some(_) => Ok(Git {
                root: repo.root.clone(),
            }),
            None => Err(GitError::Absent {
                command,
                root: repo.root.clone(),
            }),
        }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new("git");
        c.arg("-C").arg(&self.root).args(args);
        c
    }

    /// Run git; its stdout on success, `None` when it exits with status one (a probe that found
    /// nothing), and an error otherwise.
    fn probe(&self, args: &[&str]) -> Result<Option<Vec<u8>>, GitError> {
        let out = self.command(args).output().map_err(GitError::Spawn)?;
        match out.status.code() {
            Some(0) => Ok(Some(out.stdout)),
            Some(1) => Ok(None),
            _ => Err(GitError::Failed {
                args: args.join(" "),
                stderr: String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            }),
        }
    }

    /// Run git and require success.
    fn run(&self, args: &[&str]) -> Result<Vec<u8>, GitError> {
        let out = self.command(args).output().map_err(GitError::Spawn)?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(GitError::Failed {
                args: args.join(" "),
                stderr: String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            })
        }
    }

    fn text(args: &[&str], bytes: Vec<u8>) -> Result<String, GitError> {
        String::from_utf8(bytes)
            .map(|s| s.trim().to_owned())
            .map_err(|e| GitError::Output {
                args: args.join(" "),
                why: e.into(),
            })
    }

    /// The commit id git printed.
    fn commit_id(args: &[&str], bytes: Vec<u8>) -> Result<Commit, GitError> {
        let text = Self::text(args, bytes)?;
        Commit::parse(&text).ok_or_else(|| GitError::Output {
            args: args.join(" "),
            why: OutputFault::NotCommitId,
        })
    }

    /// Whether a revision names a commit; its full id if so.
    ///
    /// # Errors
    ///
    /// Fails with `GitError::Spawn` when git cannot be started, `GitError::Failed` when it exits
    /// with a status other than zero or one, and `GitError::Output` when what it prints is not a
    /// commit id.
    pub fn find_commit(&self, rev: &str) -> Result<Option<Commit>, GitError> {
        let spec = format!("{rev}^{{commit}}");
        let args = ["rev-parse", "--verify", "--quiet", spec.as_str()];
        match self.probe(&args)? {
            Some(out) => Ok(Some(Self::commit_id(&args, out)?)),
            None => Ok(None),
        }
    }

    /// The commit a revision names, or an error saying it names none.
    ///
    /// # Errors
    ///
    /// Fails as `Git::find_commit` does, and with `GitError::NoCommit` when the revision names no
    /// commit.
    pub fn commit(&self, rev: &str) -> Result<Commit, GitError> {
        self.find_commit(rev)?.ok_or_else(|| GitError::NoCommit {
            rev: rev.to_owned(),
            root: self.root.clone(),
        })
    }

    /// The main branch: the configured one, else `origin/HEAD`, then `main`, then `master`.
    ///
    /// # Errors
    ///
    /// Fails with `GitError::NoMainBranch` when there is no configured branch, no `origin/HEAD`, no
    /// `main` and no `master`; and with `GitError::Spawn`, `GitError::Failed` or `GitError::Output`
    /// when git cannot be run or answers wrongly.
    pub fn main_branch(&self, configured: Option<&str>) -> Result<MainBranch, GitError> {
        if let Some(c) = configured {
            return Ok(MainBranch {
                rev: c.to_owned(),
                source: MainSource::Configured,
            });
        }
        let args = [
            "symbolic-ref",
            "--quiet",
            "--short",
            "refs/remotes/origin/HEAD",
        ];
        if let Some(out) = self.probe(&args)? {
            return Ok(MainBranch {
                rev: Self::text(&args, out)?,
                source: MainSource::OriginHead,
            });
        }
        for (name, source) in [("main", MainSource::Main), ("master", MainSource::Master)] {
            let full = format!("refs/heads/{name}");
            if self
                .probe(&["rev-parse", "--verify", "--quiet", full.as_str()])?
                .is_some()
            {
                return Ok(MainBranch {
                    rev: name.to_owned(),
                    source,
                });
            }
        }
        Err(GitError::NoMainBranch)
    }

    /// The best common ancestor of two commits, if they have one.
    ///
    /// # Errors
    ///
    /// Fails with `GitError::Spawn` when git cannot be started, `GitError::Failed` when it exits
    /// with a status other than zero or one, and `GitError::Output` when what it prints is not a
    /// commit id.
    pub fn merge_base(&self, a: &Commit, b: &Commit) -> Result<Option<Commit>, GitError> {
        let args = ["merge-base", a.as_str(), b.as_str()];
        match self.probe(&args)? {
            Some(out) => Ok(Some(Self::commit_id(&args, out)?)),
            None => Ok(None),
        }
    }

    /// Copy the files under `path` (relative to the root) at `commit` into `into`, keeping their
    /// paths. Returns whether the commit holds anything there.
    ///
    /// # Errors
    ///
    /// Fails with `GitError::Spawn` or `GitError::Failed` when git cannot list or read the files,
    /// `GitError::Output` when its output cannot be read, and `GitError::Scratch` when a file cannot
    /// be written under `into`.
    pub fn export(&self, commit: &Commit, path: &Path, into: &Scratch) -> Result<bool, GitError> {
        let rel = path.to_string_lossy().into_owned();
        let mut ls_args = vec!["ls-tree", "-r", "-z", commit.as_str()];
        // A spec at the root of the working tree takes the whole tree.
        if !rel.is_empty() {
            ls_args.extend(["--", rel.as_str()]);
        }
        let listing = self.run(&ls_args)?;
        let mut blobs: Vec<(String, PathBuf)> = Vec::new();
        for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
            let bad = |why| GitError::Output {
                args: ls_args.join(" "),
                why,
            };
            let entry = std::str::from_utf8(entry).map_err(|_| bad(OutputFault::PathNotUtf8))?;
            let (meta, file) = entry
                .split_once('\t')
                .ok_or_else(|| bad(OutputFault::NoTab))?;
            let mut parts = meta.split(' ');
            let (Some(mode), Some(kind), Some(object)) = (parts.next(), parts.next(), parts.next())
            else {
                return Err(bad(OutputFault::FewFields));
            };
            // Only regular files are part of a spec; a symlink or submodule is skipped.
            if kind == "blob" && (mode == "100644" || mode == "100755") {
                blobs.push((object.to_owned(), PathBuf::from(file)));
            }
        }
        if blobs.is_empty() {
            return Ok(false);
        }
        let contents = self.cat_blobs(&blobs)?;
        for ((_, file), bytes) in blobs.iter().zip(contents) {
            into.write(file, &bytes)?;
        }
        Ok(true)
    }

    /// The contents of each blob, in order, through one `git cat-file --batch`.
    fn cat_blobs(&self, blobs: &[(String, PathBuf)]) -> Result<Vec<Vec<u8>>, GitError> {
        let args = ["cat-file", "--batch"];
        let mut child = self
            .command(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(GitError::Spawn)?;
        let input: String = blobs.iter().map(|(o, _)| format!("{o}\n")).collect();
        let mut stdin = child.stdin.take().ok_or_else(|| GitError::Output {
            args: args.join(" "),
            why: OutputFault::NoStdin,
        })?;
        // Write from another thread so a full stdout pipe cannot stall the write.
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
        let mut out = Vec::new();
        let mut stdout = child.stdout.take().ok_or_else(|| GitError::Output {
            args: args.join(" "),
            why: OutputFault::NoStdout,
        })?;
        stdout.read_to_end(&mut out).map_err(GitError::Spawn)?;
        let written = writer.join().map_err(|_| GitError::Output {
            args: args.join(" "),
            why: OutputFault::WriterPanicked,
        })?;
        written.map_err(GitError::Spawn)?;
        let status = child.wait_with_output().map_err(GitError::Spawn)?;
        if !status.status.success() {
            return Err(GitError::Failed {
                args: args.join(" "),
                stderr: String::from_utf8_lossy(&status.stderr).trim().to_owned(),
            });
        }
        parse_batch(&out, blobs.len()).map_err(|why| GitError::Output {
            args: args.join(" "),
            why,
        })
    }
}

impl Git {
    /// The spec at `rel` (relative to the root) as of a commit, copied out of git into spottor's
    /// own directory and loaded from there; `None` when the commit holds no spec at that path.
    /// The copy is removed again before this returns.
    ///
    /// # Errors
    ///
    /// Fails with `GitError::Io` when the scratch directory cannot be cleared or written,
    /// `GitError::Load` when the spec at the commit does not load, and as `Git::export` does when
    /// git cannot copy the files out.
    pub fn spec_at(
        &self,
        repo: &Repo,
        commit: &Commit,
        rel: &Path,
        scratch: &str,
    ) -> Result<Option<Outcome>, GitError> {
        let into = Scratch::fresh(repo, scratch)?;
        let found = self.export(commit, rel, &into)?;
        let at = into.root().join(rel);
        let outcome = if found && at.join("spec.json").is_file() {
            Some(load(&at, rel)?)
        } else {
            None
        };
        into.remove()?;
        Ok(outcome)
    }
}

/// A commit's whole tree, copied out of git into spottor's own directory and read as a
/// repository without git, so its anchors resolve against the content of that commit. The copy is
/// removed when the snapshot is dropped.
#[derive(Debug)]
pub struct Snapshot {
    /// The copied tree, as a repository.
    pub repo: Repo,
    /// The directory it is copied into, held so the copy lasts as long as the snapshot.
    _copy: Scratch,
}

impl Git {
    /// The whole tree of a commit, copied out of git.
    ///
    /// # Errors
    ///
    /// Fails with `GitError::Io` when the scratch directory cannot be cleared, made or written, and
    /// as `Git::export` does when git cannot copy the tree out.
    pub fn snapshot(
        &self,
        repo: &Repo,
        commit: &Commit,
        scratch: &str,
    ) -> Result<Snapshot, GitError> {
        let tree = Scratch::fresh(repo, scratch)?;
        self.export(commit, Path::new(""), &tree)?;
        Ok(Snapshot {
            repo: repo.without_git(tree.root().to_owned()),
            _copy: tree,
        })
    }
}

/// Split `git cat-file --batch` output: `<object> <type> <size>\n<bytes>\n` per object.
fn parse_batch(mut out: &[u8], expected: usize) -> Result<Vec<Vec<u8>>, OutputFault> {
    let mut found = Vec::with_capacity(expected);
    while !out.is_empty() {
        let mut parts = out.splitn(2, |b| *b == b'\n');
        let (Some(header), Some(rest)) = (parts.next(), parts.next()) else {
            return Err(OutputFault::HeaderEnd);
        };
        let header = std::str::from_utf8(header).map_err(|_| OutputFault::HeaderNotUtf8)?;
        let size: usize = header
            .rsplit(' ')
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or(OutputFault::NoSize)?;
        // The object's bytes, then the `\n` that ends them.
        let (body, next) = rest
            .split_at_checked(size)
            .and_then(|(body, after)| Some((body, after.split_first()?.1)))
            .ok_or(OutputFault::EndsInside { size })?;
        found.push(body.to_vec());
        out = next;
    }
    if found.len() != expected {
        return Err(OutputFault::Count {
            read: found.len(),
            asked: expected,
        });
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_output_splits_into_each_blob() {
        let out = b"aaa blob 3\nabc\nbbb blob 0\n\nccc blob 2\nx\n\n";
        let got = parse_batch(out, 3).unwrap();
        assert_eq!(got, vec![b"abc".to_vec(), Vec::new(), b"x\n".to_vec()]);
        assert!(parse_batch(b"aaa blob 9\nabc\n", 1).is_err());
    }
}
