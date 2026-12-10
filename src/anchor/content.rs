//! The working tree as content: listing files the way git sees them, reading them, hashing
//! them as git would store them (after its filters, in the repository's object format), hashing
//! a directory as git's tree, and asking git for content it holds. A file whose size, times and
//! inode are those it had when hashed is not read again: its id comes from spottor's index, or
//! from git's.

use std::cell::{OnceCell, RefCell, RefMut};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::hash::{EntryMode, Format, ObjectId, TreeEntry, tree_content};
use super::index::{Entry, Index, Stat};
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
    format: Format,
    hashes: RefCell<Option<Hashes>>,
}

/// The hashes known before reading a file: spottor's index and git's, loaded at the first hash.
#[derive(Debug)]
struct Hashes {
    /// spottor's index, as read or built again; written back when it changed.
    own: Index,
    /// Git's index, when it reads and git's filters are as they were at spottor's last run.
    git: Option<Index>,
    /// Whether `own` changed since it was read.
    changed: bool,
    /// What went wrong with spottor's index, each said once.
    problems: Vec<String>,
}

/// The object format of a repository: `extensions.objectFormat` in the config of its common git
/// directory, a file git reads that setting from alone; SHA-1 when it is unset or there is no
/// git.
pub fn object_format(repo: &Repo) -> Format {
    let Some(text) = repo
        .common_dir()
        .and_then(|d| fs::read_to_string(d.join("config")).ok())
    else {
        return Format::Sha1;
    };
    let mut section = String::new();
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix('[') {
            section = rest
                .split(']')
                .next()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            continue;
        }
        if section != "extensions" {
            continue;
        }
        if let Some((key, value)) = line.split_once('=')
            && key.trim().eq_ignore_ascii_case("objectformat")
        {
            let value = value.split(['#', ';']).next().unwrap_or_default();
            return Format::named(value.trim().trim_matches('"')).unwrap_or(Format::Sha1);
        }
    }
    Format::Sha1
}

/// The bytes of a file outside the working tree, or none where it is not there.
fn read_if_there(path: &Path) -> Result<Vec<u8>, ContentError> {
    match fs::read(path) {
        Ok(bytes) => Ok(bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(ContentError::Io {
            path: path.display().to_string(),
            source,
        }),
    }
}

fn mode_of(meta: &fs::Metadata) -> EntryMode {
    if meta.file_type().is_symlink() {
        return EntryMode::Symlink;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 != 0 {
            return EntryMode::Executable;
        }
    }
    EntryMode::File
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

/// The output of a git command that exits 1 when it finds nothing (`git config --get-regexp`):
/// empty then.
fn git_status(root: &Path, args: &[&str]) -> Result<Vec<u8>, ContentError> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                ContentError::NoGit
            } else {
                ContentError::Git {
                    args: args.join(" "),
                    message: e.to_string(),
                }
            }
        })?;
    match out.status.code() {
        Some(0) => Ok(out.stdout),
        Some(1) => Ok(Vec::new()),
        _ => Err(ContentError::Git {
            args: args.join(" "),
            message: String::from_utf8_lossy(&out.stderr).trim().to_owned(),
        }),
    }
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
            format: object_format(repo),
            hashes: RefCell::new(None),
        }
    }

    /// The object format the repository names its objects by.
    pub fn format(&self) -> Format {
        self.format
    }

    fn index_path(&self) -> PathBuf {
        self.repo.state_dir().join("index")
    }

    /// spottor's fingerprint of what decides how git turns a file's bytes into a blob: the
    /// object format, the settings of git's filters, and every attributes file. When it differs
    /// from the one spottor's index was written with, neither index is trusted.
    fn setup(&self) -> Result<ObjectId, ContentError> {
        let mut parts: Vec<Vec<u8>> = vec![format!("{:?}", self.format).into_bytes()];
        if self.lister == Lister::Git {
            let config = git_status(
                &self.repo.root,
                &[
                    "config",
                    "-z",
                    "--get-regexp",
                    r"^(core\.(autocrlf|eol|attributesfile|checkroundtripencoding)|filter\..*)$",
                ],
            )?;
            parts.push(config);
            // The repository's own attributes file and the user's: a file that is not there, or a
            // user's directory that is unknown, counts as empty.
            let extra = [
                self.repo
                    .common_dir()
                    .map(|c| c.join("info").join("attributes")),
                self.repo
                    .user_config()
                    .map(|x| x.join("git").join("attributes")),
            ];
            for p in extra {
                parts.push(match p {
                    Some(p) => read_if_there(&p)?,
                    None => Vec::new(),
                });
            }
            for f in self.files()? {
                if f == ".gitattributes" || f.ends_with("/.gitattributes") {
                    parts.push(f.clone().into_bytes());
                    parts.push(self.read(f)?);
                }
            }
        }
        let slices: Vec<&[u8]> = parts.iter().flat_map(|p| [&p[..], b"\0"]).collect();
        Ok(self.format.digest(&slices))
    }

    fn hashes(&self) -> Result<RefMut<'_, Hashes>, ContentError> {
        if self.hashes.borrow().is_none() {
            let loaded = self.load_hashes()?;
            *self.hashes.borrow_mut() = Some(loaded);
        }
        let h = self.hashes.borrow_mut();
        RefMut::filter_map(h, Option::as_mut).map_err(|_| ContentError::Git {
            args: "index".into(),
            message: "the hashes were not loaded".into(),
        })
    }

    fn load_hashes(&self) -> Result<Hashes, ContentError> {
        let setup = self.setup()?;
        let mut problems = Vec::new();
        let (own, same_setup) = match Index::read(&self.index_path(), self.format) {
            Ok(Some(i)) if i.setup == Some(setup) => (i, true),
            // Git's filters or attributes changed: every hash is computed again.
            Ok(Some(_)) => (Index::new(self.format), false),
            Ok(None) => (Index::new(self.format), true),
            Err(e) => {
                problems.push(format!("{e}; it is built again from the content"));
                (Index::new(self.format), true)
            }
        };
        let mut own = own;
        own.setup = Some(setup);
        // Git's index is git's to report on: one that does not read is not used.
        let git = match (&self.repo.git_dir, self.lister, same_setup) {
            (Some(g), Lister::Git, true) => {
                Index::read(&g.join("index"), self.format).ok().flatten()
            }
            _ => None,
        };
        Ok(Hashes {
            own,
            git,
            changed: false,
            problems,
        })
    }

    /// The blob id of a file as git would store it: its bytes after git's filters (line
    /// endings, `ident`, a working-tree encoding, a filter driver such as Git LFS), in the
    /// repository's object format. A symlink's blob is its target.
    ///
    /// # Errors
    ///
    /// Fails as `Worktree::blobs` does, and with `ContentError::Git` when git names no id for the
    /// file.
    pub fn blob(&self, rel: &str) -> Result<ObjectId, ContentError> {
        let ids = self.blobs(&[rel])?;
        ids.into_iter().next().ok_or_else(|| ContentError::Git {
            args: "hash-object".into(),
            message: format!("no id for {rel}"),
        })
    }

    /// The blob ids of files, as [`Worktree::blob`]; a file that looks as it did when hashed is
    /// not read, and the rest go to git together.
    ///
    /// # Errors
    ///
    /// Fails with `ContentError::Io` when a file cannot be read, with `ContentError::NoGit` when
    /// git is needed and absent, and with `ContentError::Git` when git fails on the repository,
    /// fails to hash, or names no id for a file.
    pub fn blobs(&self, rels: &[&str]) -> Result<Vec<ObjectId>, ContentError> {
        self.usable()?;
        let mut h = self.hashes()?;
        let mut out: Vec<Option<ObjectId>> = vec![None; rels.len()];
        let mut stale: Vec<(&mut Option<ObjectId>, &str, Stat)> = Vec::new();
        for (slot, rel) in out.iter_mut().zip(rels) {
            let meta = fs::symlink_metadata(self.repo.root.join(rel)).map_err(|source| {
                ContentError::Io {
                    path: (*rel).to_owned(),
                    source,
                }
            })?;
            let stat = Stat::of(&meta, mode_of(&meta));
            if let Some(id) = h.git.as_ref().and_then(|g| g.fresh(rel, &stat)) {
                // Git has the file: its entry stands, and spottor's own is dropped.
                if h.own.entries.remove(*rel).is_some() {
                    h.changed = true;
                }
                *slot = Some(id);
            } else if let Some(id) = h.own.fresh(rel, &stat) {
                *slot = Some(id);
            } else {
                stale.push((slot, rel, stat));
            }
        }
        let paths: Vec<(&str, bool)> = stale
            .iter()
            .map(|(_, rel, stat)| (*rel, stat.mode == EntryMode::Symlink.bits()))
            .collect();
        let ids = self.hash_files(&paths)?;
        for ((slot, rel, stat), id) in stale.into_iter().zip(ids) {
            // The stat taken before hashing: a file changed meanwhile looks changed next time.
            h.own.entries.insert(rel.to_owned(), Entry { stat, id });
            h.changed = true;
            *slot = Some(id);
        }
        out.into_iter()
            .zip(rels)
            .map(|(id, rel)| {
                id.ok_or_else(|| ContentError::Git {
                    args: "hash-object".into(),
                    message: format!("no id for {rel}"),
                })
            })
            .collect()
    }

    /// Hash files by reading them: by git, which applies its filters, where there is git; each
    /// symlink by its target.
    fn hash_files(&self, paths: &[(&str, bool)]) -> Result<Vec<ObjectId>, ContentError> {
        let mut out: Vec<Option<ObjectId>> = vec![None; paths.len()];
        let mut by_git: Vec<(&mut Option<ObjectId>, &str)> = Vec::new();
        for (slot, (rel, symlink)) in out.iter_mut().zip(paths) {
            if *symlink || self.lister == Lister::Walk {
                *slot = Some(self.format.blob(&self.read(rel)?));
            } else {
                by_git.push((slot, rel));
            }
        }
        // `--stdin-paths` reads one path a line and unquotes one that starts with a quote; any
        // other path is hashed on its own.
        let (batch, single): (Vec<_>, Vec<_>) = by_git
            .into_iter()
            .partition(|(_, rel)| !rel.contains('\n') && !rel.starts_with('"'));
        if !batch.is_empty() {
            let input: String = batch.iter().map(|(_, rel)| format!("{rel}\n")).collect();
            let raw = git_output(
                &self.repo.root,
                &["hash-object", "--stdin-paths"],
                Some(input.as_bytes()),
            )?;
            let ids: Vec<&str> = std::str::from_utf8(&raw)
                .map_err(|_| ContentError::Git {
                    args: "hash-object --stdin-paths".into(),
                    message: "gave output that is not UTF-8".into(),
                })?
                .lines()
                .collect();
            for (n, (slot, _)) in batch.into_iter().enumerate() {
                *slot = ids.get(n).and_then(|h| ObjectId::parse(h));
            }
        }
        for (slot, rel) in single {
            let raw = git_output(&self.repo.root, &["hash-object", "--", rel], None)?;
            *slot = ObjectId::parse(String::from_utf8_lossy(&raw).trim());
        }
        out.into_iter()
            .zip(paths)
            .map(|(id, (rel, _))| {
                id.ok_or_else(|| ContentError::Git {
                    args: "hash-object --stdin-paths".into(),
                    message: format!("gave no object id for {rel}"),
                })
            })
            .collect()
    }

    /// A file's content as git would store it: its bytes, unless git's filters change them,
    /// then the blob git makes of it (written into git's object store to be read back).
    ///
    /// # Errors
    ///
    /// Fails with `ContentError::Io` when the file cannot be read, and with `ContentError::Git` or
    /// `ContentError::NoGit` when git is needed to hash, write or read the blob and cannot.
    pub fn content(&self, rel: &str) -> Result<Vec<u8>, ContentError> {
        let bytes = self.read(rel)?;
        if self.lister == Lister::Walk {
            return Ok(bytes);
        }
        let id = self.blob(rel)?;
        if self.format.blob(&bytes) == id {
            return Ok(bytes);
        }
        if let Some(held) = self.held_blob(&id.hex())? {
            return Ok(held);
        }
        let raw = git_output(&self.repo.root, &["hash-object", "-w", "--", rel], None)?;
        let written = String::from_utf8_lossy(&raw).trim().to_owned();
        git_output(&self.repo.root, &["cat-file", "blob", &written], None)
    }

    /// Write spottor's index back if it changed, and say what went wrong with it on the way.
    /// Losing it costs only time: the next run hashes again.
    pub fn save_index(&self) -> Vec<String> {
        let mut slot = self.hashes.borrow_mut();
        let Some(h) = slot.as_mut() else {
            return Vec::new();
        };
        let mut problems = std::mem::take(&mut h.problems);
        if h.changed {
            match h.own.write(&self.index_path()) {
                Ok(()) => h.changed = false,
                Err(e) => problems.push(e.to_string()),
            }
        }
        problems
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
    ///
    /// # Errors
    ///
    /// Fails with `ContentError::Git` when git fails on the repository or cannot list its files,
    /// and with `ContentError::Io` when a directory of the walk cannot be read.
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
    ///
    /// # Errors
    ///
    /// Fails when the files cannot be listed, as `Worktree::files` does.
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
    ///
    /// # Errors
    ///
    /// Fails when the files cannot be listed, as `Worktree::files` does.
    pub fn is_file(&self, rel: &str) -> Result<bool, ContentError> {
        Ok(self
            .files()?
            .binary_search_by(|f| f.as_str().cmp(rel))
            .is_ok())
    }

    /// Whether a path is a directory holding content.
    ///
    /// # Errors
    ///
    /// Fails when the files cannot be listed, as `Worktree::files` does.
    pub fn is_dir(&self, rel: &str) -> Result<bool, ContentError> {
        Ok(!self.files_under(rel)?.is_empty())
    }

    /// The bytes of a file.
    ///
    /// # Errors
    ///
    /// Fails with `ContentError::Io` when the file, or the target of a symlink, cannot be read.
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
        Ok(mode_of(&meta))
    }

    /// Git's tree id of a directory, as its content is now; with every tree object it is made
    /// of, so they can be written into git.
    ///
    /// # Errors
    ///
    /// Fails when the files under the directory cannot be listed, read or hashed, as
    /// `Worktree::files` and `Worktree::blobs` do.
    pub fn dir_tree(&self, dir: &RelPath) -> Result<(ObjectId, Vec<Vec<u8>>), ContentError> {
        #[derive(Default)]
        struct Node {
            files: Vec<(String, EntryMode, ObjectId)>,
            dirs: BTreeMap<String, Node>,
        }
        let mut root = Node::default();
        let under = self.files_under(dir.as_str())?;
        let ids = self.blobs(&under)?;
        for (f, id) in under.into_iter().zip(ids) {
            let rest = &f[dir.as_str().len() + 1..];
            let mut node = &mut root;
            let mut parts: Vec<&str> = rest.split('/').collect();
            let name = parts.pop().unwrap_or(rest);
            for p in parts {
                node = node.dirs.entry(p.to_owned()).or_default();
            }
            node.files.push((name.to_owned(), self.mode(f)?, id));
        }
        fn build(node: Node, format: Format, trees: &mut Vec<Vec<u8>>) -> ObjectId {
            let mut entries: Vec<TreeEntry> = node
                .files
                .into_iter()
                .map(|(name, mode, id)| TreeEntry { name, mode, id })
                .collect();
            for (name, child) in node.dirs {
                let id = build(child, format, trees);
                entries.push(TreeEntry {
                    name,
                    mode: EntryMode::Tree,
                    id,
                });
            }
            trees.push(tree_content(entries.clone()));
            format.tree(entries)
        }
        let mut trees = Vec::new();
        let id = build(root, self.format, &mut trees);
        Ok((id, trees))
    }

    /// Whether git can be asked for objects.
    pub fn has_git(&self) -> bool {
        self.lister == Lister::Git
    }

    /// Write content into git's object store, so a later drift can show the diff from it.
    ///
    /// # Errors
    ///
    /// Fails with `ContentError::Git` when git fails on the repository or does not write the
    /// object, and with `ContentError::NoGit` when there is no git binary to run.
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
    ///
    /// # Errors
    ///
    /// Fails with `ContentError::Git` when git fails on the repository, or fails to look the blob
    /// up or read it, and with `ContentError::NoGit` when there is no git binary to run.
    pub fn held_blob(&self, hex: &str) -> Result<Option<Vec<u8>>, ContentError> {
        if !self.has_git() || !self.holds(&format!("{hex}^{{blob}}"))? {
            return Ok(None);
        }
        git_output(&self.repo.root, &["cat-file", "blob", hex], None).map(Some)
    }

    /// The files of a tree git holds, with their blob ids; `None` when git does not hold it.
    ///
    /// # Errors
    ///
    /// Fails with `ContentError::Git` when git fails on the repository, or fails to look the tree
    /// up or list it, and with `ContentError::NoGit` when there is no git binary to run.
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
    ///
    /// # Errors
    ///
    /// Fails with `ContentError::Git` when git fails on the repository, or fails to diff the index
    /// or read the log, and with `ContentError::NoGit` when there is no git binary to run.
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
