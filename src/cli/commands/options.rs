//! `options <ID> --file PATH`: write the options of a decision or a question, and for a decision
//! its question and why each option was chosen or rejected. A write of context: none of these is
//! part of what the item says (a decision's ruling and choice, a question's question).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::super::{CliError, Env};
use super::apply::{Done, current, refuse, transact};
use crate::model::Spec;
use crate::model::context::{ChoiceOption, Shape};
use crate::model::history::WriteAct;
use crate::model::id::ItemId;
use crate::model::kinds::{OptionKey, Options};
use crate::write::{ChangeError, Touch};

/// Arguments of `options`.
#[derive(Debug, clap::Args)]
pub struct OptionsArgs {
    /// The decision or question.
    pub id: ItemId,
    /// A TOML file: `question`, then `[options.KEY]` tables of `summary`, `gain`, `cost`,
    /// `because` (for a decision: why it was chosen or rejected) and `shapes`, a list of
    /// `{ level, lang, text }`. It replaces the options there are.
    #[arg(long, value_name = "PATH")]
    pub file: PathBuf,
}

/// An option as a file holds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionEntry {
    /// What it is.
    pub summary: String,
    /// What it gains.
    #[serde(default)]
    pub gain: String,
    /// What it costs.
    #[serde(default)]
    pub cost: String,
    /// How it looks, each shape at its level.
    #[serde(default)]
    pub shapes: Vec<Shape>,
    /// Why it was chosen or rejected (decisions only).
    #[serde(default)]
    pub because: Option<String>,
}

/// The question and the options, as a file holds them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionsFile {
    /// The question.
    #[serde(default)]
    pub question: Option<String>,
    /// The options, by key.
    #[serde(default)]
    pub options: BTreeMap<OptionKey, OptionEntry>,
}

impl OptionsFile {
    /// Read an options file.
    ///
    /// # Errors
    ///
    /// Fails with `CliError::Usage` when the file cannot be read or is not an options file.
    pub fn read(path: &Path) -> Result<OptionsFile, CliError> {
        let text = fs::read_to_string(path)
            .map_err(|e| CliError::Usage(format!("cannot read {}: {e}", path.display())))?;
        toml::from_str(&text).map_err(|e| {
            CliError::Usage(format!(
                "{} is not an options file: {}",
                path.display(),
                e.message()
            ))
        })
    }

    fn options(&self) -> Options {
        self.options
            .iter()
            .map(|(k, o)| {
                (
                    k.clone(),
                    ChoiceOption {
                        summary: o.summary.trim().to_owned(),
                        gain: o.gain.trim().to_owned(),
                        cost: o.cost.trim().to_owned(),
                        shapes: o.shapes.clone(),
                    },
                )
            })
            .collect()
    }
}

/// Write the question and the options of a decision or a question. For a decision, the options must
/// hold its chosen option and each option it rejects, and `because` sets the reasons.
///
/// # Errors
///
/// Fails with `ChangeError::NoSuchItem` when the item does not exist, and with
/// `ChangeError::Refused` when it is neither a decision nor a question, a decision's options leave
/// out its chosen or a rejected option, or a question's file gives a `because` or another wording.
pub fn write_options(spec: &mut Spec, id: &ItemId, file: &OptionsFile) -> Result<(), ChangeError> {
    let missing = || ChangeError::NoSuchItem(id.clone());
    match id {
        ItemId::Decision(d) => {
            let d = spec.decisions.get_mut(d).ok_or_else(missing)?;
            if let Some(q) = &file.question {
                d.question = q.trim().to_owned();
            }
            if file.options.is_empty() {
                return Ok(());
            }
            let chosen = d.chosen.key.clone();
            if !file.options.contains_key(&chosen) {
                return Err(refuse(format!(
                    "{id} chose `{chosen}`; the options must include it"
                )));
            }
            if let Some(k) = d.rejected.keys().find(|k| !file.options.contains_key(*k)) {
                return Err(refuse(format!(
                    "{id} rejects `{k}`; the options must include it"
                )));
            }
            d.options = file.options();
            for (key, o) in &file.options {
                let Some(because) = &o.because else { continue };
                let because = because.trim().to_owned();
                if *key == chosen {
                    d.chosen.because = because;
                } else {
                    d.rejected.insert(key.clone(), because);
                }
            }
        }
        ItemId::Question(q) => {
            let q = spec.questions.get_mut(q).ok_or_else(missing)?;
            if let Some(k) = file.options.iter().find(|(_, o)| o.because.is_some()) {
                return Err(refuse(format!(
                    "{id} is a question, with no choice yet; option `{}` takes no `because`",
                    k.0
                )));
            }
            if let Some(text) = &file.question
                && text.trim() != q.question
            {
                return Err(refuse(format!(
                    "the question of {id} is what it says; reword it with `spottor amend item {id} --text TEXT`"
                )));
            }
            if !file.options.is_empty() {
                q.options = file.options();
            }
        }
        _ => {
            return Err(refuse(format!(
                "{id} is a {}; only a decision or a question holds options",
                id.kind()
            )));
        }
    }
    Ok(())
}

/// Run `options`.
///
/// # Errors
///
/// Fails with `CliError::Usage` when the options file does not read, and as `apply::transact`
/// and `write_options` do otherwise; the change refuses a retired item too.
pub fn run(env: &Env, a: OptionsArgs) -> Result<u8, CliError> {
    let file = OptionsFile::read(&a.file)?;
    transact(env, |spec| {
        let id = current(spec, &a.id)?;
        if spec.item(&id).is_some_and(|i| i.core().status.is_retired()) {
            return Err(refuse(format!(
                "{id} is retired; its options are kept as they were"
            )));
        }
        write_options(spec, &id, &file)?;
        Ok(Done {
            touched: vec![Touch::Item(id.clone(), WriteAct::Context)],
            said: format!("wrote the options of {id}"),
        })
    })
}
