//! The trust step: spottor runs a custom parser named in a repository's configuration only after
//! the user allowed that command, for that repository, as the program files are now. The list
//! lives in the user's own configuration directory, never in the repository.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::CustomSpec;
use crate::anchor::hash::Format;
use crate::store::Repo;
use crate::store::atomic::{WriteError, write_atomic};

/// Why the list of allowed parsers cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum TrustError {
    /// Neither `XDG_CONFIG_HOME` nor `HOME` is set.
    #[error("cannot find the user's configuration directory: set XDG_CONFIG_HOME or HOME")]
    NoHome,
    /// The list could not be read.
    #[error("cannot read {}: {source}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        source: io::Error,
    },
    /// The list is malformed.
    #[error("{} is malformed: {message}", path.display())]
    Malformed {
        /// The file.
        path: PathBuf,
        /// Why.
        message: String,
    },
    /// A program file could not be read.
    #[error("cannot read the parser program {}: {source}", path.display())]
    Program {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        source: io::Error,
    },
    /// The list could not be written.
    #[error(transparent)]
    Write(#[from] WriteError),
}

/// One allowed parser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allowed {
    /// The repository root.
    pub repo: PathBuf,
    /// The extension.
    pub ext: String,
    /// The command.
    pub command: Vec<String>,
    /// The hash of every program file the command names, as they were when allowed.
    pub programs: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    allowed: Vec<Allowed>,
}

/// The file that lists the allowed parsers.
///
/// # Errors
///
/// Fails with `TrustError::NoHome` when neither `XDG_CONFIG_HOME` nor `HOME` is set to a non-empty
/// value.
pub fn list_path() -> Result<PathBuf, TrustError> {
    let base = match (
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
    ) {
        (Some(x), _) if !x.is_empty() => PathBuf::from(x),
        (_, Some(h)) if !h.is_empty() => PathBuf::from(h).join(".config"),
        _ => return Err(TrustError::NoHome),
    };
    Ok(base.join("spottor").join("allowed-parsers.json"))
}

fn read_list(path: &Path) -> Result<List, TrustError> {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(List::default()),
        Err(source) => {
            return Err(TrustError::Read {
                path: path.to_owned(),
                source,
            });
        }
    };
    serde_json::from_slice(&bytes).map_err(|e| TrustError::Malformed {
        path: path.to_owned(),
        message: e.to_string(),
    })
}

/// The hash over the command and each of its words that names a file in the repository.
/// A hash of the parser's command and of each program file it names, as they are now.
///
/// # Errors
///
/// Fails with `TrustError::Program` when a program file the command names cannot be read.
pub fn programs(repo: &Repo, spec: &CustomSpec) -> Result<String, TrustError> {
    let mut all = Vec::new();
    for word in &spec.command {
        all.extend_from_slice(word.as_bytes());
        all.push(0);
        let p = repo.root.join(word);
        if !Path::new(word).is_absolute() && p.is_file() {
            let bytes = fs::read(&p).map_err(|source| TrustError::Program { path: p, source })?;
            all.extend_from_slice(Format::Sha1.blob(&bytes).hex().as_bytes());
        }
        all.push(b'\n');
    }
    Ok(Format::Sha1.blob(&all).hex())
}

fn entry(repo: &Repo, spec: &CustomSpec) -> Result<Allowed, TrustError> {
    Ok(Allowed {
        repo: repo.root.clone(),
        ext: spec.ext.clone(),
        command: spec.command.clone(),
        programs: programs(repo, spec)?,
    })
}

/// Whether the user allowed this parser, as its programs are now.
///
/// # Errors
///
/// Fails with `TrustError::NoHome` when there is no configuration directory, `TrustError::Read` or
/// `TrustError::Malformed` when the list cannot be read, and `TrustError::Program` when a program
/// file cannot be read.
pub fn is_allowed(repo: &Repo, spec: &CustomSpec) -> Result<bool, TrustError> {
    let list = read_list(&list_path()?)?;
    let want = entry(repo, spec)?;
    Ok(list.allowed.contains(&want))
}

/// Allow a parser (replacing an earlier entry for the same repository and extension); the list is
/// written only when `write` is set (a dry run checks the parser and writes nothing).
///
/// # Errors
///
/// Fails with `TrustError::NoHome` when there is no configuration directory, `TrustError::Read` or
/// `TrustError::Malformed` when the list cannot be read, `TrustError::Program` when a program file
/// cannot be read, and `TrustError::Write` when the list cannot be written.
pub fn allow(repo: &Repo, spec: &CustomSpec, write: bool) -> Result<(), TrustError> {
    let path = list_path()?;
    let mut list = read_list(&path)?;
    let want = entry(repo, spec)?;
    list.allowed
        .retain(|a| !(a.repo == want.repo && a.ext == want.ext));
    list.allowed.push(want);
    if write {
        write_list(&path, &list)?;
    }
    Ok(())
}

/// Withdraw the allowance of the parser for an extension in a repository; the list is written only
/// when `write` is set.
///
/// # Errors
///
/// Fails with `TrustError::NoHome` when there is no configuration directory, `TrustError::Read` or
/// `TrustError::Malformed` when the list cannot be read, and `TrustError::Write` when it cannot be
/// written.
pub fn revoke(repo: &Repo, ext: &str, write: bool) -> Result<bool, TrustError> {
    let path = list_path()?;
    let mut list = read_list(&path)?;
    let before = list.allowed.len();
    list.allowed
        .retain(|a| !(a.repo == repo.root && a.ext == ext));
    let removed = list.allowed.len() != before;
    if write && removed {
        write_list(&path, &list)?;
    }
    Ok(removed)
}

fn write_list(path: &Path, list: &List) -> Result<(), TrustError> {
    let mut bytes = serde_json::to_vec_pretty(list).map_err(|e| TrustError::Malformed {
        path: path.to_owned(),
        message: e.to_string(),
    })?;
    bytes.push(b'\n');
    write_atomic(path, &bytes)?;
    Ok(())
}
