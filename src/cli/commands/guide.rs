//! `guide`: print the method guide, or the guide of a kind. Needs no repository.

use super::super::{CliError, Env};
use crate::cli::output::stdout;
use crate::guide::{self, Topic};
use crate::model::Spec;
use crate::store::layout;
use crate::store::load::{Outcome, load};

/// Arguments of `guide`.
#[derive(Debug, clap::Args)]
pub struct GuideArgs {
    /// The guide: the method guide when left out, else a kind (`requirement`, `non-goal`, ...),
    /// `area`, or `commands`.
    #[arg(value_enum)]
    pub topic: Option<Topic>,
}

/// Run `guide`.
///
/// # Errors
///
/// For the method guide, fails when the repository or the specs in it cannot be searched, when
/// `--spec` names no directory, when the configuration or its `[guide]` does not read, or when the
/// areas of the one spec cannot be listed. The other topics do not fail.
pub fn run(env: &Env, args: GuideArgs) -> Result<u8, CliError> {
    let text = match args.topic.unwrap_or(Topic::Method) {
        Topic::Method => {
            // Without a repository the start directory stands in as the root, and with no
            // configuration file there the default way to disagree applies.
            let repo = env.repo()?;
            let ways = guide::disagree_of(&env.config(&repo, &env.cwd)?)?;
            let specs = env.specs(&repo)?;
            // An area that sets its own way is checked against the spec, where there is one.
            let held = match specs.as_slice() {
                [spec] if !ways.areas.is_empty() => Some(layout::held_areas(spec)?),
                _ => None,
            };
            // The setup of each spec in reach: what the owner asks for, every session.
            let loaded: Vec<(String, Option<Spec>)> = specs
                .iter()
                .map(|dir| {
                    let shown = repo.relative(dir);
                    let spec = match load(dir, shown) {
                        Ok(Outcome::Loaded(l)) => Some(l.spec),
                        _ => None,
                    };
                    let shown = shown.display().to_string();
                    (
                        if shown.is_empty() {
                            ".".to_owned()
                        } else {
                            shown
                        },
                        spec,
                    )
                })
                .collect();
            let setups: Vec<(String, Option<&Spec>)> = loaded
                .iter()
                .map(|(shown, spec)| (shown.clone(), spec.as_ref()))
                .collect();
            guide::method(&ways, held.as_ref(), &setups)
        }
        other => other.text().to_owned(),
    };
    stdout!("{text}")?;
    Ok(0)
}
