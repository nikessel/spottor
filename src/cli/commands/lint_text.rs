//! `lint-text`: check one text against the language of a spec, with no write.

use super::super::output::print_diagnostics;
use super::super::{CliError, Env};
use crate::diag::{Diagnostic, EXIT_DENIED, Subject};
use crate::lang::{Lexicon, TextKind, analyse, check::limits, scope_of, vocab};
use crate::model::id::AreaCode;
use crate::store::load::{Outcome, load};

/// Arguments of `lint-text`.
#[derive(Debug, clap::Args)]
pub struct LintTextArgs {
    /// The text.
    pub text: String,
    /// Read it as a text of this area (its terms as well as the spec's).
    #[arg(long)]
    pub area: Option<AreaCode>,
    /// What the text is: a requirement's or a need's statement, a ruling, or prose.
    #[arg(long = "as", value_enum, default_value_t = TextKind::Requirement)]
    pub kind: TextKind,
}

/// Run `lint-text`: print each finding, and exit 1 when one is at deny level.
///
/// # Errors
///
/// Fails outside a repository, without one spec, or when the configuration or the vocabulary does
/// not read; with `CliError::Usage` when the spec cannot be read or `--area` names no area of it;
/// and with `CliError::Output` when the findings cannot be written.
pub fn run(env: &Env, args: LintTextArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let shown = repo.relative(&dir).to_owned();
    let loaded = match load(&dir, &shown)? {
        Outcome::Loaded(l) => *l,
        Outcome::Unreadable(_) => {
            return Err(CliError::usage(crate::cli::Unreadable::Spec));
        }
    };
    let spec = &loaded.spec;
    if let Some(a) = &args.area
        && !spec.areas.contains_key(a)
    {
        return Err(CliError::usage(NoArea(a.clone())));
    }
    let vocabulary = vocab::load(&config)?;
    let lexicon = Lexicon::new(spec, scope_of(args.area.as_ref()), vocabulary.as_ref());
    let subject = match &args.area {
        Some(a) => Subject::Area(a.clone()),
        None => Subject::Spec,
    };
    let analysis = analyse(&lexicon, limits(spec), &args.text, args.kind);
    let diags: Vec<Diagnostic> = analysis
        .findings
        .into_iter()
        .map(|f| {
            let mut d = Diagnostic::new(f.code, subject.clone(), f.message);
            d.help = f.help;
            d
        })
        .collect();
    let leveled = config.lints.apply(diags);
    let tally = print_diagnostics(&leveled, env.diag_format(), config.output.limit, &repo)?;
    Ok(if tally.errors > 0 { EXIT_DENIED } else { 0 })
}

/// `--area` names an area the spec does not hold.
#[derive(Debug, thiserror::Error)]
#[error("area {0} does not exist; name an area of the spec, or none for a spec-wide text")]
pub(crate) struct NoArea(AreaCode);
