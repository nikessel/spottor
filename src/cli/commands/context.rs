//! `context <ID>`: write the context of an item, level by level or whole from a file, with its
//! references; or mark it current. Each is a write of context: its own act, held to the setup's
//! entry for context, and no change to what the item says.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::super::{CliError, Env};
use super::apply::{Done, current, transact};
use crate::model::Spec;
use crate::model::context::{ContextLevel, ContextRef, as_of_now};
use crate::model::history::WriteAct;
use crate::model::id::{IdError, ItemId};
use crate::model::spec::Resolution;
use crate::write::{ChangeError, Touch};

/// Arguments of `context`.
#[derive(Debug, clap::Args)]
#[command(group(clap::ArgGroup::new("change").multiple(true).required(true)))]
pub struct ContextArgs {
    /// The item.
    pub id: ItemId,
    /// The summary: what the item is and why it exists, in two or three sentences (empty clears).
    #[arg(long, group = "change", value_name = "TEXT")]
    pub summary: Option<String>,
    /// The overview: the terms, the problem, and what it touches.
    #[arg(long, group = "change", value_name = "TEXT")]
    pub overview: Option<String>,
    /// The detail: scenarios, hard cases, trade-offs, shapes.
    #[arg(long, group = "change", value_name = "TEXT")]
    pub detail: Option<String>,
    /// The record: where it came from and when.
    #[arg(long, group = "change", value_name = "TEXT")]
    pub record: Option<String>,
    /// The whole context from a TOML file: `summary`, `overview`, `detail`, `record`, and
    /// `[[refs]]` each with `item` and an optional `quote`. It replaces every level and reference.
    #[arg(long, group = "change", value_name = "PATH", conflicts_with_all = ["summary", "overview", "detail", "record"])]
    pub file: Option<PathBuf>,
    /// Refer to an item, pinned at its revision now (repeat for each).
    #[arg(long = "ref", group = "change", value_name = "ID")]
    pub refs: Vec<ItemId>,
    /// Refer to a report with a sentence copied from it: `ID=TEXT`.
    #[arg(long, group = "change", value_name = "ID=TEXT")]
    pub quote: Vec<String>,
    /// Remove a reference.
    #[arg(long, group = "change", value_name = "ID")]
    pub unref: Vec<ItemId>,
    /// Mark the context current: it was read again against the item, its code and its
    /// references, and nothing needed changing.
    #[arg(long, group = "change", conflicts_with_all = ["summary", "overview", "detail", "record", "file", "refs", "quote", "unref"])]
    pub reviewed: bool,
}

/// A context as a file holds it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextFile {
    /// What it is and why it exists.
    #[serde(default)]
    pub summary: String,
    /// The terms, the problem, and what it touches.
    #[serde(default)]
    pub overview: String,
    /// Scenarios, hard cases, trade-offs, shapes.
    #[serde(default)]
    pub detail: String,
    /// Where it came from and when.
    #[serde(default)]
    pub record: String,
    /// The items it refers to.
    #[serde(default)]
    pub refs: Vec<RefEntry>,
}

/// A reference as a file holds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefEntry {
    /// The item.
    pub item: ItemId,
    /// A sentence copied from the report.
    #[serde(default)]
    pub quote: Option<String>,
}

impl ContextFile {
    /// Read a context file.
    ///
    /// # Errors
    ///
    /// Fails with `CliError::Usage` when the file cannot be read or is not a context file.
    pub fn read(path: &Path) -> Result<ContextFile, CliError> {
        let text = fs::read_to_string(path)
            .map_err(|e| CliError::usage(ContextUsage::Read(path.to_owned(), e)))?;
        toml::from_str(&text)
            .map_err(|e| CliError::usage(ContextUsage::NotContext(path.to_owned(), e)))
    }

    /// The file as an edit that replaces the whole context.
    pub fn into_edit(self) -> ContextEdit {
        ContextEdit {
            levels: vec![
                (ContextLevel::Summary, self.summary),
                (ContextLevel::Overview, self.overview),
                (ContextLevel::Detail, self.detail),
                (ContextLevel::Record, self.record),
            ],
            refs: Some(self.refs.into_iter().map(|r| (r.item, r.quote)).collect()),
            ..ContextEdit::default()
        }
    }
}

/// A change to a context.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContextEdit {
    /// Levels to set (an empty text clears the level).
    pub levels: Vec<(ContextLevel, String)>,
    /// Every reference, replacing those there are.
    pub refs: Option<Vec<(ItemId, Option<String>)>>,
    /// References to add, or to set again with or without a quote.
    pub add: Vec<(ItemId, Option<String>)>,
    /// References to remove.
    pub remove: Vec<ItemId>,
}

/// Apply an edit to the context of an item, then pin every reference and the item's revision and
/// code as they are now: the context explains them as of this write.
///
/// # Errors
///
/// Fails with `ChangeError::NoSuchItem` when the item, or an item a new reference names, does not
/// exist, and with `ChangeError::Refused` when the item is retired, a reference to remove is not
/// there, a quote is empty, or a reference names an erased item.
pub fn write_context(spec: &mut Spec, id: &ItemId, edit: ContextEdit) -> Result<(), ChangeError> {
    let missing = || ChangeError::NoSuchItem(id.clone());
    let old = spec
        .item(id)
        .ok_or_else(missing)?
        .core()
        .context
        .refs
        .clone();
    let mut wanted: Vec<(ItemId, Option<String>)> = match edit.refs {
        Some(all) => all,
        None => old
            .iter()
            .map(|r| (r.item.clone(), r.quote.clone()))
            .collect(),
    };
    for (target, quote) in edit.add {
        wanted.retain(|(t, _)| *t != target);
        wanted.push((target, quote));
    }
    for target in &edit.remove {
        if !wanted.iter().any(|(t, _)| t == target) {
            return Err(ChangeError::refused(ContextRefusal::NoReference(
                id.clone(),
                target.clone(),
            )));
        }
        wanted.retain(|(t, _)| t != target);
    }
    let mut refs: Vec<ContextRef> = Vec::new();
    for (target, quote) in wanted {
        // A reference already held keeps its place when its item is gone, so `check` reports it;
        // a new one must name an item. An old id leads to the item that holds it now.
        let now = match spec.resolve(&target) {
            Resolution::Held(t) | Resolution::Moved(t) => t,
            _ if old.iter().any(|r| r.item == target) => target.clone(),
            _ => current(spec, &target)?,
        };
        if refs.iter().any(|r| r.item == now) {
            continue;
        }
        let revision = match spec.item(&now) {
            Some(item) => item.revision(),
            None => match old.iter().find(|r| r.item == target) {
                Some(r) => r.revision.clone(),
                None => return Err(ChangeError::NoSuchItem(now)),
            },
        };
        if quote.as_deref().is_some_and(|q| q.trim().is_empty()) {
            return Err(ChangeError::refused(ContextRefusal::EmptyQuote(now)));
        }
        refs.push(ContextRef {
            item: now,
            revision,
            quote,
        });
    }
    let as_of = as_of_now(spec, spec.item(id).ok_or_else(missing)?);
    let core = spec.core_mut(id).ok_or_else(missing)?;
    if core.status.is_retired() {
        return Err(ChangeError::refused(ContextRefusal::Retired(id.clone())));
    }
    for (level, text) in edit.levels {
        *core.context.level_mut(level) = text.trim().to_owned();
    }
    core.context.refs = refs;
    core.context.as_of = Some(as_of);
    Ok(())
}

fn quoted(s: &str) -> Result<(ItemId, Option<String>), CliError> {
    let (id, text) = s
        .split_once('=')
        .ok_or_else(|| CliError::usage(ContextUsage::NotQuote(s.to_owned())))?;
    let id = ItemId::parse(id.trim()).map_err(|e| CliError::usage(ContextUsage::Id(e)))?;
    Ok((id, Some(text.to_owned())))
}

/// Run `context`.
///
/// # Errors
///
/// Fails with `CliError::Usage` when the context file does not read or a quote is not ID=TEXT,
/// and as `apply::transact` and `write_context` do otherwise.
pub fn run(env: &Env, a: ContextArgs) -> Result<u8, CliError> {
    let mut edit = match &a.file {
        Some(p) => ContextFile::read(p)?.into_edit(),
        None => ContextEdit::default(),
    };
    for (level, text) in [
        (ContextLevel::Summary, &a.summary),
        (ContextLevel::Overview, &a.overview),
        (ContextLevel::Detail, &a.detail),
        (ContextLevel::Record, &a.record),
    ] {
        if let Some(t) = text {
            edit.levels.push((level, t.clone()));
        }
    }
    edit.add.extend(a.refs.iter().map(|r| (r.clone(), None)));
    for q in &a.quote {
        edit.add.push(quoted(q)?);
    }
    edit.remove.extend(a.unref.iter().cloned());
    let said = if a.reviewed {
        "marked current"
    } else {
        "wrote"
    };
    transact(env, |spec| {
        let id = current(spec, &a.id)?;
        write_context(spec, &id, edit)?;
        Ok(Done {
            touched: vec![Touch::Item(id.clone(), WriteAct::Context)],
            said: format!("{said} the context of {id}"),
        })
    })
}

/// What `context` cannot run with.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ContextUsage {
    /// The file cannot be read.
    #[error("cannot read {path}: {1}", path = .0.display())]
    Read(PathBuf, std::io::Error),
    /// The file is not a context file.
    #[error("{path} is not a context file: {message}", path = .0.display(), message = .1.message())]
    NotContext(PathBuf, toml::de::Error),
    /// A quote not written as ID=TEXT.
    #[error("`{0}`: write a quote as ID=TEXT")]
    NotQuote(String),
    /// The id of a quote does not parse.
    #[error(transparent)]
    Id(IdError),
}

/// Why a write of context is refused.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ContextRefusal {
    /// A reference to remove that the context does not hold.
    #[error("the context of {0} holds no reference to {1}")]
    NoReference(ItemId, ItemId),
    /// A quote of blanks.
    #[error("the quote of {0} is empty")]
    EmptyQuote(ItemId),
    /// The context of a retired item.
    #[error("{0} is retired; its context is kept as it was")]
    Retired(ItemId),
}
