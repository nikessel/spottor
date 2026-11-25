//! The working tree as content: listing files the way git sees them, reading them, hashing a
//! directory as git's tree, and asking git for content it holds.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use super::hash::{EntryMode, ObjectId, TreeEntry, blob_id, tree_content, tree_id};
use super::selector::RelPath;
use crate::store::Repo;

/// Why content could not be read.
#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    /// A file system error.
    #[error("cannot read {path}: {source}")]
    Io {
        /// The path, relative to the root.
        path: String,
        /// Why.
        #[source]
        source: io::Error,
    },
    /// There is no git binary to run.
    #[error("there is no git binary to run")]
    NoGit,
    /// git failed.
    #[error("git {args} failed: {message}")]
    Git {
        /// The arguments.
        args: String,
        /// What it said.
        message: String,
    },
}

/// How files are listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lister {
    /// By git: tracked files and untracked files git does not ignore.
    Git,
    /// By walking the directory (no git repository, or no git binary): every file but `.git`.
    Walk,
}

/// The content of a working tree.
#[derive(Debug)]
pub struct Worktree<'a> {
    repo: &'a Repo,
    lister: Lister,
    /// Why git, run in a repository that has a `.git`, could not be used: then no content reads,
    /// rather than the walk standing in for git silently.
    broken: Option<(String, String)>,
    files: OnceCell<Vec<String>>,
}

fn git_output(root: &Path, args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>, ContentError> {
    let err = |message: String| ContentError::Git {
        args: args.join(" "),
        message,
    };
    let mut child = Command::new("git")
        .args(args)
        .current_dir(root)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                ContentError::NoGit
            } else {
                err(e.to_string())
            }
        })?;
    if let (Some(bytes), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin.write_all(bytes).map_err(|e| err(e.to_string()))?;
    }
    let out = child.wait_with_output().map_err(|e| err(e.to_string()))?;
    if !out.status.success() {
        return Err(err(String::from_utf8_lossy(&out.stderr).trim().to_owned()));
    }
    Ok(out.stdout)
}

impl<'a> Worktree<'a> {
    /// The working tree of a repository; git lists its files when it is a git working tree. A
    /// repository with a `.git` that git fails on reads no content (each read is the error): the
    /// walk stands in only where there is no `.git` or no git binary.
    pub fn new(repo: &'a Repo) -> Worktree<'a> {
        let (lister, broken) = match repo.git_dir {
            None => (Lister::Walk, None),
            Some(_) => {
                match git_output(&repo.root, &["rev-parse", "--is-inside-work-tree"], None) {
                    Ok(o) if o.starts_with(b"true") => (Lister::Git, None),
                    // Inside a `.git` directory: no working tree for git to list.
                    Ok(_) | Err(ContentError::NoGit) => (Lister::Walk, None),
                    Err(ContentError::Git { args, message }) => {
                        (Lister::Git, Some((args, message)))
                    }
                    Err(e) => (Lister::Git, Some(("rev-parse".into(), e.to_string()))),
                }
            }
        };
        Worktree {
            repo,
            lister,
            broken,
            files: OnceCell::new(),
        }
    }

    fn usable(&self) -> Result<(), ContentError> {
        match &self.broken {
            None => Ok(()),
            Some((args, message)) => Err(ContentError::Git {
                args: args.clone(),
                message: message.clone(),
            }),
        }
    }

    /// How files are listed.
    pub fn lister(&self) -> Lister {
        self.lister
    }

    /// The repository.
    pub fn repo(&self) -> &Repo {
        self.repo
    }

    /// Every content file, relative to the root, sorted.
    pub fn files(&self) -> Result<&[String], ContentError> {
        if let Some(f) = self.files.get() {
            return Ok(f);
        }
        self.usable()?;
        let listed = self.list()?;
        Ok(self.files.get_or_init(|| listed))
    }

    fn list(&self) -> Result<Vec<String>, ContentError> {
        let mut out = match self.lister {
            Lister::Git => {
                let raw = git_output(
                    &self.repo.root,
                    &[
                        "ls-files",
                        "-z",
                        "--cached",
                        "--others",
                        "--exclude-standard",
                    ],
                    None,
                )?;
                raw.split(|b| *b == 0)
                    .filter(|p| !p.is_empty())
                    .map(|p| String::from_utf8_lossy(p).into_owned())
                    // A tracked file deleted from the working tree is no content.
                    .filter(|p| {
                        fs::symlink_metadata(self.repo.root.join(p))
                            .is_ok_and(|m| m.is_file() || m.file_type().is_symlink())
                    })
                    .collect()
            }
            Lister::Walk => {
                let mut out = Vec::new();
                self.walk(&self.repo.root, "", &mut out)?;
                out
            }
        };
        out.sort();
        out.dedup();
        Ok(out)
    }

    fn walk(&self, dir: &Path, rel: &str, out: &mut Vec<String>) -> Result<(), ContentError> {
        let io = |source| ContentError::Io {
            path: rel.to_owned(),
            source,
        };
        for entry in fs::read_dir(dir).map_err(io)? {
            let entry = entry.map_err(io)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == ".git" || name == ".spottor" {
                continue;
            }
            let child = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            let ft = entry.file_type().map_err(io)?;
            if ft.is_dir() {
                self.walk(&entry.path(), &child, out)?;
            } else {
                out.push(child);
            }
        }
        Ok(())
    }

    /// The files at or below a directory.
    pub fn files_under(&self, dir: &str) -> Result<Vec<&str>, ContentError> {
        Ok(self
            .files()?
            .iter()
            .map(String::as_str)
            .filter(|f| {
                dir.is_empty() || (f.starts_with(dir) && f.as_bytes().get(dir.len()) == Some(&b'/'))
            })
            .collect())
    }

    /// Whether a path is a content file.
    pub fn is_file(&self, rel: &str) -> Result<bool, ContentError> {
        Ok(self
            .files()?
            .binary_search_by(|f| f.as_str().cmp(rel))
            .is_ok())
    }

    /// Whether a path is a directory holding content.
    pub fn is_dir(&self, rel: &str) -> Result<bool, ContentError> {
        Ok(!self.files_under(rel)?.is_empty())
    }

    /// The bytes of a file.
    pub fn read(&self, rel: &str) -> Result<Vec<u8>, ContentError> {
        let p = self.repo.root.join(rel);
        let meta = fs::symlink_metadata(&p).map_err(|source| ContentError::Io {
            path: rel.to_owned(),
            source,
        })?;
        let io = |source| ContentError::Io {
            path: rel.to_owned(),
            source,
        };
        if meta.file_type().is_symlink() {
            let target = fs::read_link(&p).map_err(io)?;
            return Ok(target.to_string_lossy().into_owned().into_bytes());
        }
        fs::read(&p).map_err(io)
    }

    fn mode(&self, rel: &str) -> Result<EntryMode, ContentError> {
        let meta =
            fs::symlink_metadata(self.repo.root.join(rel)).map_err(|source| ContentError::Io {
                path: rel.to_owned(),
                source,
            })?;
        if meta.file_type().is_symlink() {
            return Ok(EntryMode::Symlink);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if meta.permissions().mode() & 0o111 != 0 {
                return Ok(EntryMode::Executable);
            }
        }
        Ok(EntryMode::File)
    }

    /// Git's tree id of a directory, as its content is now; with every tree object it is made
    /// of, so they can be written into git.
    pub fn dir_tree(&self, dir: &RelPath) -> Result<(ObjectId, Vec<Vec<u8>>), ContentError> {
        #[derive(Default)]
        struct Node {
            files: Vec<(String, EntryMode, ObjectId)>,
            dirs: BTreeMap<String, Node>,
        }
        let mut root = Node::default();
        for f in self.files_under(dir.as_str())? {
            let rest = &f[dir.as_str().len() + 1..];
            let mut node = &mut root;
            let mut parts: Vec<&str> = rest.split('/').collect();
            let name = parts.pop().unwrap_or(rest);
            for p in parts {
                node = node.dirs.entry(p.to_owned()).or_default();
            }
            let id = blob_id(&self.read(f)?);
            node.files.push((name.to_owned(), self.mode(f)?, id));
        }
        fn build(node: Node, trees: &mut Vec<Vec<u8>>) -> ObjectId {
            let mut entries: Vec<TreeEntry> = node
                .files
                .into_iter()
                .map(|(name, mode, id)| TreeEntry { name, mode, id })
                .collect();
            for (name, child) in node.dirs {
                let id = build(child, trees);
                entries.push(TreeEntry {
                    name,
                    mode: EntryMode::Tree,
                    id,
                });
            }
            trees.push(tree_content(entries.clone()));
            tree_id(entries)
        }
        let mut trees = Vec::new();
        let id = build(root, &mut trees);
        Ok((id, trees))
    }

    /// Whether git can be asked for objects.
    pub fn has_git(&self) -> bool {
        self.lister == Lister::Git
    }

    /// Write content into git's object store, so a later drift can show the diff from it.
    pub fn store(&self, kind: &str, bytes: &[u8]) -> Result<(), ContentError> {
        if !self.has_git() {
            return Ok(());
        }
        self.usable()?;
        git_output(
            &self.repo.root,
            &["hash-object", "-w", "-t", kind, "--stdin"],
            Some(bytes),
        )?;
        Ok(())
    }

    /// Whether git holds an object: `rev-parse --verify --quiet` exits 1, silently, exactly when
    /// the name resolves to no object; any other failure is git's.
    fn holds(&self, spec: &str) -> Result<bool, ContentError> {
        self.usable()?;
        let out = Command::new("git")
            .args(["rev-parse", "--verify", "--quiet", spec])
            .current_dir(&self.repo.root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| ContentError::Git {
                args: "rev-parse --verify".into(),
                message: e.to_string(),
            })?;
        match out.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(ContentError::Git {
                args: format!("rev-parse --verify {spec}"),
                message: String::from_utf8_lossy(&out.stderr).trim().to_owned(),
            }),
        }
    }

    /// A blob git holds, by a full or abbreviated id; `None` when git does not hold it.
    pub fn held_blob(&self, hex: &str) -> Result<Option<Vec<u8>>, ContentError> {
        if !self.has_git() || !self.holds(&format!("{hex}^{{blob}}"))? {
            return Ok(None);
        }
        git_output(&self.repo.root, &["cat-file", "blob", hex], None).map(Some)
    }

    /// The files of a tree git holds, with their blob ids; `None` when git does not hold it.
    pub fn held_tree(&self, hex: &str) -> Result<Option<BTreeMap<String, String>>, ContentError> {
        let spec = format!("{hex}^{{tree}}");
        if !self.has_git() || !self.holds(&spec)? {
            return Ok(None);
        }
        let raw = git_output(&self.repo.root, &["ls-tree", "-r", "-z", &spec], None)?;
        let mut out = BTreeMap::new();
        for rec in raw.split(|b| *b == 0).filter(|r| !r.is_empty()) {
            let rec = String::from_utf8_lossy(rec);
            if let Some((meta, path)) = rec.split_once('\t')
                && let Some(id) = meta.split_whitespace().nth(2)
            {
                out.insert(path.to_owned(), id.to_owned());
            }
        }
        Ok(Some(out))
    }

    /// Exact renames git knows, staged or in recent commits: old path to new path.
    pub fn renames(&self) -> Result<BTreeMap<String, String>, ContentError> {
        let mut out = BTreeMap::new();
        if !self.has_git() {
            return Ok(out);
        }
        let mut collect = |raw: Vec<u8>| {
            for line in String::from_utf8_lossy(&raw).lines() {
                let f: Vec<&str> = line.split('\t').collect();
                if let [status, old, new] = f.as_slice()
                    && *status == "R100"
                {
                    out.entry((*old).to_owned())
                        .or_insert_with(|| (*new).to_owned());
                }
            }
        };
        // A repository with no commit yet has no HEAD to compare with, and no renames.
        if !self.holds("HEAD^{commit}")? {
            return Ok(out);
        }
        let staged = git_output(
            &self.repo.root,
            &[
                "diff",
                "--cached",
                "-M100%",
                "--name-status",
                "--diff-filter=R",
                "HEAD",
            ],
            None,
        )?;
        collect(staged);
        let log = git_output(
            &self.repo.root,
            &[
                "log",
                "-M100%",
                "--name-status",
                "--diff-filter=R",
                "--format=",
                "-n",
                "500",
            ],
            None,
        )?;
        collect(log);
        Ok(out)
    }
}
