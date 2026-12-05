//! What git knows of the input: which files existed at the baseline, and when each file and each
//! status line first appeared.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use jiff::civil::Date;

use crate::Error;

/// The repository holding the input, and the input's place in it.
#[derive(Debug)]
pub struct History {
    root: PathBuf,
    /// The input directory relative to the root, with a trailing `/` (git's prefix).
    prefix: String,
    baseline: BTreeSet<String>,
    added: BTreeMap<String, Date>,
}

fn git(dir: &Path, args: &[&str]) -> Result<String, Error> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| Error::Git(format!("cannot run git: {e}")))?;
    if !out.status.success() {
        return Err(Error::Git(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    String::from_utf8(out.stdout).map_err(|e| Error::Git(format!("git output is not UTF-8: {e}")))
}

fn date(s: &str) -> Result<Date, Error> {
    s.trim()
        .parse()
        .map_err(|e| Error::Git(format!("`{s}` is not a date: {e}")))
}

impl History {
    /// Read the history of the input directory `input` up to HEAD, with the files at `baseline`.
    pub fn read(input: &Path, baseline: &str) -> Result<History, Error> {
        let root = PathBuf::from(git(input, &["rev-parse", "--show-toplevel"])?.trim());
        let prefix = git(input, &["rev-parse", "--show-prefix"])?
            .trim()
            .to_owned();
        let baseline_files = git(
            &root,
            &["ls-tree", "-r", "--name-only", baseline, "--", &prefix],
        )?
        .lines()
        .map(str::to_owned)
        .collect();
        // Added files, and renamed ones: a rename keeps the date its old path was added, or takes
        // its own date when the old path is outside the input.
        let log = git(
            &root,
            &[
                "log",
                "--reverse",
                "--diff-filter=AR",
                "--name-status",
                "--format=@%ad",
                "--date=short",
                "--",
                &prefix,
            ],
        )?;
        let mut added = BTreeMap::new();
        let mut current = None;
        for line in log.lines().filter(|l| !l.is_empty()) {
            if let Some(d) = line.strip_prefix('@') {
                current = Some(date(d)?);
                continue;
            }
            let d = current
                .ok_or_else(|| Error::Git(format!("git log named {line} before any commit")))?;
            let parts: Vec<&str> = line.split('\t').collect();
            match parts.as_slice() {
                ["A", path] => {
                    added.entry((*path).to_owned()).or_insert(d);
                }
                [r, from, to] if r.starts_with('R') => {
                    let first = added.get(*from).copied().unwrap_or(d);
                    added.entry((*to).to_owned()).or_insert(first);
                }
                _ => return Err(Error::Git(format!("unexpected git log line `{line}`"))),
            }
        }
        Ok(History {
            root,
            prefix,
            baseline: baseline_files,
            added,
        })
    }

    fn path(&self, rel: &Path) -> String {
        format!("{}{}", self.prefix, rel.display())
    }

    /// Whether the file (relative to the input) existed at the baseline.
    pub fn at_baseline(&self, rel: &Path) -> bool {
        self.baseline.contains(&self.path(rel))
    }

    /// The date the file (relative to the input) was first committed.
    pub fn added(&self, rel: &Path) -> Result<Date, Error> {
        let p = self.path(rel);
        self.added.get(&p).copied().ok_or(Error::Git(format!(
            "{p} is in no commit; commit the input first"
        )))
    }

    /// The date `needle` first appeared in the file, or the date the file was added.
    pub fn first_with(&self, rel: &Path, needle: &str) -> Result<Date, Error> {
        let p = self.path(rel);
        let arg = format!("-S{needle}");
        let out = git(
            &self.root,
            &[
                "log",
                "--reverse",
                "--format=%ad",
                "--date=short",
                &arg,
                "--",
                &p,
            ],
        )?;
        match out.lines().next() {
            Some(d) => date(d),
            None => self.added(rel),
        }
    }
}
