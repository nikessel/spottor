//! `which FILE[:LINE]`: the items that govern a file or one of its lines; for a file none governs,
//! the items that govern the files beside it.

use std::path::Path;

use serde_json::json;

use super::super::{CliError, Env, OutputFormat};
use crate::anchor::resolver;
use crate::anchor::selector::RelPath;
use crate::anchor::which::{Governing, Which, which};
use crate::cli::output::{stderrln, stdoutln};
use crate::store::load::{Outcome, load};

/// Arguments of `which`.
#[derive(Debug, clap::Args)]
pub struct WhichArgs {
    /// The file, relative to the current directory, with an optional `:LINE`.
    pub(crate) file: String,
}

fn split_line(s: &str) -> (&str, Option<usize>) {
    match s.rsplit_once(':') {
        Some((f, l)) if !l.is_empty() && l.bytes().all(|b| b.is_ascii_digit()) => {
            (f, l.parse().ok())
        }
        _ => (s, None),
    }
}

fn line_of(g: &Governing) -> String {
    let lines = match g.lines {
        Some((a, b)) if a == b => format!(" (line {a})"),
        Some((a, b)) => format!(" (lines {a}-{b})"),
        None => String::new(),
    };
    format!(
        "  {}  {}  {}{lines}  {}",
        g.item, g.role, g.selector, g.title
    )
}

fn json_of(g: &Governing, how: &str) -> serde_json::Value {
    json!({
        "item": g.item.to_string(),
        "role": g.role.to_string(),
        "selector": g.selector,
        "lines": g.lines.map(|(a, b)| [a, b]),
        "title": g.title,
        "how": how,
    })
}

/// Run `which`.
///
/// # Errors
///
/// Fails with `CliError::Usage` when the file cannot be found or lies outside the repository;
/// fails too when the specs cannot be searched or read, a configuration or its `[parsers]` does
/// not read, or the working tree cannot be listed, read or hashed (`CliError::Anchor`). A spec
/// that does not read is skipped with a warning.
pub fn run(env: &Env, args: WhichArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let (file, line) = split_line(&args.file);
    let abs = if Path::new(file).is_absolute() {
        Path::new(file).to_owned()
    } else {
        env.cwd.join(file)
    };
    let abs = std::fs::canonicalize(&abs)
        .map_err(|e| CliError::usage(WhichUsage::NotFound(file.to_owned(), e)))?;
    let rel = abs
        .strip_prefix(&repo.root)
        .map_err(|_| CliError::usage(WhichUsage::Outside(file.to_owned(), repo.root.clone())))?;
    let rel = RelPath::parse(&rel.to_string_lossy().replace('\\', "/"))
        .map_err(crate::anchor::AnchorError::from)?;
    let mut any = false;
    for dir in repo.find_specs(&repo.root)? {
        let shown = repo.relative(&dir).to_owned();
        let Outcome::Loaded(loaded) = load(&dir, &shown)? else {
            stderrln!(
                "warning: the spec at {} cannot be read; run `spottor check`",
                shown.display()
            )?;
            continue;
        };
        let config = env.config(&repo, &dir)?;
        let res = resolver(&repo, &config)?;
        let answer =
            which(&loaded.spec, &res, &rel, line).map_err(crate::anchor::AnchorError::from)?;
        super::anchor::warn_index(&res)?;
        let at = match line {
            Some(l) => format!("{rel}:{l}"),
            None => rel.to_string(),
        };
        match (answer, env.format) {
            (Which::Governed(items), OutputFormat::Human) => {
                any = true;
                stdoutln!("{at} is governed by:")?;
                for g in &items {
                    stdoutln!("{}", line_of(g))?;
                }
            }
            (Which::Governed(items), OutputFormat::Json) => {
                any = true;
                for g in &items {
                    stdoutln!("{}", json_of(g, "governs"))?;
                }
            }
            (Which::Neighbours { dir, items }, OutputFormat::Human) => {
                any = true;
                let shown_dir = if dir.is_empty() {
                    ".".to_owned()
                } else {
                    format!("{dir}/")
                };
                stdoutln!("no item governs {at}; the items that govern files in {shown_dir}:")?;
                for g in &items {
                    stdoutln!("{}", line_of(g))?;
                }
            }
            (Which::Neighbours { items, .. }, OutputFormat::Json) => {
                any = true;
                for g in &items {
                    stdoutln!("{}", json_of(g, "neighbour"))?;
                }
            }
            (Which::Nothing, _) => {}
        }
    }
    if !any && env.format == OutputFormat::Human {
        stdoutln!("no item governs {} or any file near it", args.file)?;
    }
    Ok(0)
}

/// A file `which` cannot look in.
#[derive(Debug, thiserror::Error)]
pub(crate) enum WhichUsage {
    /// The file cannot be found, as given.
    #[error("cannot find {0}: {1}")]
    NotFound(String, std::io::Error),
    /// The file lies outside the repository at this root.
    #[error("{0} is outside the repository at {root}", root = .1.display())]
    Outside(String, std::path::PathBuf),
}
