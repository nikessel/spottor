//! `term`: add a term to a dictionary, give it a new definition or new inflections, or deprecate
//! it for another; every change through the write transaction.

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::cli::output::{stdout, stdoutln};
use crate::diag::Registry;
use crate::lang::{Scope, resolve};
use crate::model::Spec;
use crate::model::dictionary::{Dictionary, Term, TermKind, TermStatus};
use crate::model::history::WriteAct;
use crate::model::id::AreaCode;
use crate::model::link::TermName;
use crate::write::{ChangeError, Touch, Transaction};

/// The kinds of term, as named on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum KindArg {
    /// A noun (`--plural`).
    Noun,
    /// A verb (`--third`, `--past`, `--past-participle`, `--gerund`).
    Verb,
    /// An adjective (`--comparative`, `--superlative`).
    Adjective,
    /// A proper noun, with no inflection.
    ProperNoun,
    /// A system statements may name as their subject.
    System,
}

/// Inflections, each for the kinds that have it.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct Inflections {
    /// A noun's plural.
    #[arg(long)]
    pub plural: Option<String>,
    /// A verb's third person singular.
    #[arg(long)]
    pub third: Option<String>,
    /// A verb's past tense.
    #[arg(long)]
    pub past: Option<String>,
    /// A verb's past participle.
    #[arg(long)]
    pub past_participle: Option<String>,
    /// A verb's gerund.
    #[arg(long)]
    pub gerund: Option<String>,
    /// An adjective's comparative.
    #[arg(long)]
    pub comparative: Option<String>,
    /// An adjective's superlative.
    #[arg(long)]
    pub superlative: Option<String>,
}

impl Inflections {
    /// The kind with these inflections; a flag the kind does not have is refused.
    ///
    /// # Errors
    ///
    /// Fails, naming the flag, when an inflection is given that a term of the kind does not have.
    pub fn kind(&self, kind: KindArg) -> Result<TermKind, InflectionError> {
        let given: Vec<(&str, bool)> = vec![
            ("--plural", self.plural.is_some()),
            ("--third", self.third.is_some()),
            ("--past", self.past.is_some()),
            ("--past-participle", self.past_participle.is_some()),
            ("--gerund", self.gerund.is_some()),
            ("--comparative", self.comparative.is_some()),
            ("--superlative", self.superlative.is_some()),
        ];
        let allowed: &[&str] = match kind {
            KindArg::Noun => &["--plural"],
            KindArg::Verb => &["--third", "--past", "--past-participle", "--gerund"],
            KindArg::Adjective => &["--comparative", "--superlative"],
            KindArg::ProperNoun | KindArg::System => &[],
        };
        if let Some((flag, _)) = given.iter().find(|(f, set)| *set && !allowed.contains(f)) {
            return Err(InflectionError::NotOfKind(flag));
        }
        Ok(match kind {
            KindArg::Noun => TermKind::Noun {
                plural: self.plural.clone(),
            },
            KindArg::Verb => {
                let need = |v: &Option<String>, flag: &'static str| {
                    v.clone().ok_or(InflectionError::VerbForm(flag))
                };
                TermKind::Verb {
                    third: need(&self.third, "--third")?,
                    past: need(&self.past, "--past")?,
                    past_participle: need(&self.past_participle, "--past-participle")?,
                    gerund: need(&self.gerund, "--gerund")?,
                }
            }
            KindArg::Adjective => TermKind::Adjective {
                comparative: self.comparative.clone(),
                superlative: self.superlative.clone(),
            },
            KindArg::ProperNoun => TermKind::ProperNoun,
            KindArg::System => TermKind::System,
        })
    }
}

fn kind_arg(kind: &TermKind) -> KindArg {
    match kind {
        TermKind::Noun { .. } => KindArg::Noun,
        TermKind::Verb { .. } => KindArg::Verb,
        TermKind::Adjective { .. } => KindArg::Adjective,
        TermKind::ProperNoun => KindArg::ProperNoun,
        TermKind::System => KindArg::System,
    }
}

/// `term` subcommands.
#[derive(Debug, clap::Subcommand)]
pub enum TermCommand {
    /// Add a term to the spec's dictionary, or to an area's with --area.
    Add {
        /// The term: lower-case words, unless a proper noun.
        name: String,
        /// Its kind.
        #[arg(long, value_enum)]
        kind: KindArg,
        /// What it means, as a ruling.
        #[arg(long)]
        definition: String,
        /// Its inflections.
        #[command(flatten)]
        inflections: Inflections,
        /// The area whose dictionary it goes in.
        #[arg(long)]
        area: Option<AreaCode>,
    },
    /// Give a term a new definition: each item that uses it becomes due for review.
    Define {
        /// The term.
        name: String,
        /// The new definition.
        #[arg(long)]
        definition: String,
        /// The area whose dictionary holds it.
        #[arg(long)]
        area: Option<AreaCode>,
    },
    /// Set a term's inflections (its kind stays).
    Inflect {
        /// The term.
        name: String,
        /// The inflections, all of them.
        #[command(flatten)]
        inflections: Inflections,
        /// The area whose dictionary holds it.
        #[arg(long)]
        area: Option<AreaCode>,
    },
    /// Deprecate a term: each use becomes a warning that names the replacement.
    Deprecate {
        /// The term.
        name: String,
        /// The term to use instead.
        #[arg(long)]
        replacement: String,
        /// The area whose dictionary holds it.
        #[arg(long)]
        area: Option<AreaCode>,
    },
}

/// Arguments of `term`.
#[derive(Debug, clap::Args)]
pub struct TermArgs {
    /// What to do.
    #[command(subcommand)]
    pub command: TermCommand,
}

/// An inflection that does not fit the kind of a term.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InflectionError {
    /// A flag of an inflection the kind does not have.
    #[error("{0} is no inflection of a term of this kind")]
    NotOfKind(&'static str),
    /// A form of a verb that is missing, by its flag.
    #[error("a verb gives all four forms; {0} is missing")]
    VerbForm(&'static str),
}

/// Why a write to a dictionary is refused.
#[derive(Debug, thiserror::Error)]
pub(crate) enum TermRefusal {
    /// A term not in the dictionary, of the spec or of an area.
    #[error("`{0}` is not in {place}; add it with `spottor term add`", place = place(.1.as_ref()))]
    NotThere(TermName, Option<AreaCode>),
    /// A term to add that is there already.
    #[error(
        "`{0}` is already in this dictionary; give it a new definition with `spottor term define`"
    )]
    There(TermName),
    /// A definition the term has already.
    #[error("`{0}` already has this definition")]
    SameDefinition(TermName),
    /// A term to replace itself.
    #[error("`{0}` cannot replace itself")]
    ReplacesItself(TermName),
    /// A replacement no reader of the dictionary knows.
    #[error("`{0}` is no term this dictionary's readers know; add it first")]
    UnknownReplacement(TermName),
}

/// The dictionary of area `area`, or the spec's, in words.
fn place(area: Option<&AreaCode>) -> String {
    area.map_or("the spec's dictionary".to_owned(), |a| {
        format!("the dictionary of area {a}")
    })
}

/// The dictionary a term goes in, and what a write to it touches.
fn dictionary<'s>(
    spec: &'s mut Spec,
    area: Option<&AreaCode>,
) -> Result<(&'s mut Dictionary, Touch), ChangeError> {
    match area {
        None => Ok((&mut spec.dictionary, Touch::Setup(WriteAct::Amended))),
        Some(code) => spec
            .areas
            .get_mut(code)
            .map(|e| {
                (
                    &mut e.dictionary,
                    Touch::Area(code.clone(), WriteAct::Amended),
                )
            })
            .ok_or_else(|| ChangeError::NoSuchArea {
                code: code.clone(),
                help: "name an area of the spec, or none for the spec's dictionary".into(),
            }),
    }
}

fn existing<'d>(
    dictionary: &'d mut Dictionary,
    name: &TermName,
    area: Option<&AreaCode>,
) -> Result<&'d mut Term, ChangeError> {
    dictionary
        .get_mut(name)
        .ok_or_else(|| ChangeError::refused(TermRefusal::NotThere(name.clone(), area.cloned())))
}

fn valid_name(name: &str) -> Result<TermName, ChangeError> {
    TermName::parse(name).map_err(ChangeError::refused)
}

/// Run `term`.
///
/// # Errors
///
/// Fails as `apply::transact` does, with `ChangeError::NoSuchArea` when `--area` names no area,
/// and with `ChangeError::Refused` when the name is malformed, the term is already there (`add`)
/// or not there, the definition is unchanged, an inflection does not fit the kind, or the
/// replacement is the term itself or unknown.
pub fn run(env: &Env, args: TermArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let registry = Registry::standard();
    let writer = env.writer(&repo)?;
    let tx = Transaction::open(
        &repo,
        &dir,
        &config,
        &registry,
        env.run == Run::DryRun,
        env.now,
    )?;
    let mut done = String::new();
    let changed = tx.apply(&writer, |spec| match &args.command {
        TermCommand::Add {
            name,
            kind,
            definition,
            inflections,
            area,
        } => {
            let name = valid_name(name)?;
            let kind = inflections.kind(*kind).map_err(ChangeError::refused)?;
            let (dict, touch) = dictionary(spec, area.as_ref())?;
            if dict.contains_key(&name) {
                return Err(ChangeError::refused(TermRefusal::There(name)));
            }
            dict.insert(
                name.clone(),
                Term {
                    kind,
                    definition: definition.clone(),
                    status: TermStatus::Approved,
                },
            );
            done = format!("added the term `{name}`");
            Ok(vec![touch])
        }
        TermCommand::Define {
            name,
            definition,
            area,
        } => {
            let name = valid_name(name)?;
            let (dict, touch) = dictionary(spec, area.as_ref())?;
            let term = existing(dict, &name, area.as_ref())?;
            if term.definition == *definition {
                return Err(ChangeError::refused(TermRefusal::SameDefinition(name)));
            }
            term.definition = definition.clone();
            done =
                format!("gave `{name}` a new definition; each item that uses it is due for review");
            Ok(vec![touch])
        }
        TermCommand::Inflect {
            name,
            inflections,
            area,
        } => {
            let name = valid_name(name)?;
            let (dict, touch) = dictionary(spec, area.as_ref())?;
            let term = existing(dict, &name, area.as_ref())?;
            term.kind = inflections
                .kind(kind_arg(&term.kind))
                .map_err(ChangeError::refused)?;
            done = format!("set the inflections of `{name}`");
            Ok(vec![touch])
        }
        TermCommand::Deprecate {
            name,
            replacement,
            area,
        } => {
            let name = valid_name(name)?;
            let replacement = valid_name(replacement)?;
            if replacement == name {
                return Err(ChangeError::refused(TermRefusal::ReplacesItself(name)));
            }
            let scope = match area {
                Some(a) => Scope::Area(a),
                None => Scope::Spec,
            };
            if resolve(spec, scope, &replacement).is_none() {
                return Err(ChangeError::refused(TermRefusal::UnknownReplacement(
                    replacement,
                )));
            }
            let (dict, touch) = dictionary(spec, area.as_ref())?;
            let term = existing(dict, &name, area.as_ref())?;
            term.status = TermStatus::Deprecated {
                replacement: replacement.clone(),
            };
            done = format!("deprecated `{name}` for `{replacement}`");
            Ok(vec![touch])
        }
    })?;
    let written = changed.check(env.today)?.commit()?;
    super::super::output::print_notes(&written.notes)?;
    match env.run {
        Run::DryRun => stdout!("{}", written.diff)?,
        Run::Write => {
            stdoutln!("{done}")?;
            for f in written.files {
                stdoutln!("  wrote {}", f.display())?;
            }
        }
    }
    Ok(0)
}
