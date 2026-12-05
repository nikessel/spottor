//! `word`: add plain words to the repository's vocabulary, or remove them. The vocabulary is
//! shared by every spec that names it; a removal that leaves a spec with a word it no longer
//! knows is refused, as a write that adds an error is.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::super::env::Run;
use super::super::output::print_refusal;
use super::super::{CliError, Env};
use crate::cli::output::{stdout, stdoutln};
use crate::diag::{Code, Level, Leveled, Subject};
use crate::lang::check_with;
use crate::lang::token::{TokenKind, tokenize};
use crate::lang::vocab;
use crate::model::dictionary::Vocabulary;
use crate::store::atomic::write_atomic;
use crate::store::load::{Outcome, load};
use crate::store::{Config, LockGuard, Repo};
use crate::write::diff::unified;

/// `word` subcommands.
#[derive(Debug, clap::Subcommand)]
pub enum WordCommand {
    /// Add plain words: each form is a word of its own (`file`, `files`).
    Add {
        /// The words.
        #[arg(required = true)]
        words: Vec<String>,
    },
    /// Remove plain words.
    Remove {
        /// The words.
        #[arg(required = true)]
        words: Vec<String>,
    },
}

/// Arguments of `word`.
#[derive(Debug, clap::Args)]
pub struct WordArgs {
    /// What to do.
    #[command(subcommand)]
    pub command: WordCommand,
}

/// A plain word is one token of the language: letters first, then letters, digits, `_` or inner
/// hyphens. Upper-case keywords and ids are no words.
fn plain_word(w: &str) -> Result<String, CliError> {
    match tokenize(w).as_slice() {
        [t] if t.kind == TokenKind::Word && t.text == w && !w.contains('\'') => Ok(w.to_owned()),
        _ => Err(CliError::usage(WordUsage::NotPlain(w.to_owned()))),
    }
}

/// What `word` cannot run with.
#[derive(Debug, thiserror::Error)]
pub(crate) enum WordUsage {
    /// A word that is not one plain word.
    #[error(
        "`{0}` is not one plain word: letters, digits and inner hyphens, starting with a letter, and no keyword or id"
    )]
    NotPlain(String),
    /// No vocabulary file named in the configuration.
    #[error(
        "no vocabulary file is named; set `vocabulary = \"PATH\"` under `[spec]` in spottor.toml"
    )]
    NoFile,
    /// A word to remove that is not in the vocabulary.
    #[error("`{0}` is not in the vocabulary")]
    NotThere(String),
    /// A removal that adds this many errors.
    #[error("the removal adds {0} error(s): a spec still uses the word; nothing was written")]
    AddsErrors(usize),
}

/// The errors of each spec that reads this vocabulary file, keyed by code and subject.
fn errors_with(
    specs: &[(PathBuf, PathBuf, Config)],
    vocabulary: &Vocabulary,
) -> Result<Vec<(PathBuf, Leveled)>, CliError> {
    let mut out = Vec::new();
    for (dir, shown, config) in specs {
        if let Outcome::Loaded(l) = load(dir, shown)? {
            let diags = check_with(&l.spec, shown, Some(vocabulary));
            out.extend(
                crate::auto::policy::leveled(&config.lints, Some(&l.spec), diags)
                    .into_iter()
                    .filter(|d| d.level == Level::Deny)
                    .map(|d| (dir.clone(), d)),
            );
        }
    }
    Ok(out)
}

/// The specs of the repository whose configuration names this vocabulary file.
fn readers(repo: &Repo, file: &Path) -> Result<Vec<(PathBuf, PathBuf, Config)>, CliError> {
    let mut out = Vec::new();
    for dir in repo.find_specs(&repo.root)? {
        let config = Config::load(repo, &dir)?;
        if config.vocabulary_file().as_deref() == Some(file) {
            let shown = repo.relative(&dir).to_owned();
            out.push((dir, shown, config));
        }
    }
    Ok(out)
}

/// Run `word`.
///
/// # Errors
///
/// Fails with `CliError::Usage` when no vocabulary file is named, a word is not one plain word, a
/// word to remove is not there, or the removal adds errors to a spec that reads the file. Fails
/// too outside a repository, without one spec, when a configuration does not read, when the lock
/// is held, or when the vocabulary or a spec cannot be read or the vocabulary cannot be written.
pub fn run(env: &Env, args: WordArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let file = config
        .vocabulary_file()
        .ok_or_else(|| CliError::usage(WordUsage::NoFile))?;
    let _lock = match env.run {
        Run::Write => Some(LockGuard::acquire(&repo.lock_path())?),
        Run::DryRun => None,
    };
    let before_text = match std::fs::read_to_string(&file) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(source) => {
            return Err(vocab::VocabularyError::Read {
                path: file.clone(),
                source,
            }
            .into());
        }
    };
    let before = match &before_text {
        Some(_) => vocab::read(&file)?,
        None => Vocabulary::default(),
    };
    let mut after = before.clone();
    let (done, refused_check) = match &args.command {
        WordCommand::Add { words } => {
            let words = words
                .iter()
                .map(|w| plain_word(w))
                .collect::<Result<BTreeSet<_>, _>>()?;
            after.words.extend(words.iter().cloned());
            (format!("added {} word(s)", words.len()), false)
        }
        WordCommand::Remove { words } => {
            let missing: Vec<&String> = words
                .iter()
                .filter(|w| !before.words.contains(*w))
                .collect();
            if let Some(w) = missing.first() {
                return Err(CliError::usage(WordUsage::NotThere((*w).clone())));
            }
            for w in words {
                after.words.remove(w);
            }
            (format!("removed {} word(s)", words.len()), true)
        }
    };
    if refused_check {
        let specs = readers(&repo, &file)?;
        let key = |(dir, l): &(PathBuf, Leveled)| -> (PathBuf, Code, Subject) {
            (dir.clone(), l.diagnostic.code, l.diagnostic.subject.clone())
        };
        let old: BTreeSet<_> = errors_with(&specs, &before)?.iter().map(key).collect();
        let new: Vec<Leveled> = errors_with(&specs, &after)?
            .into_iter()
            .filter(|e| !old.contains(&key(e)))
            .map(|(_, l)| l)
            .collect();
        if !new.is_empty() {
            print_refusal(&new, env.format)?;
            return Err(CliError::usage(WordUsage::AddsErrors(new.len())));
        }
    }
    let after_text = vocab::render(&after)?;
    let shown = repo.relative(&file).display().to_string();
    match env.run {
        Run::DryRun => stdout!(
            "{}",
            unified(&shown, before_text.as_deref(), Some(&after_text))
        )?,
        Run::Write => {
            if before_text.as_deref() != Some(after_text.as_str()) {
                write_atomic(&file, after_text.as_bytes())?;
            }
            stdoutln!("{done}")?;
            stdoutln!("  wrote {shown}")?;
        }
    }
    Ok(0)
}
