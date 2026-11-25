//! `guide`: print the method guide, or the guide of a kind. Needs no repository.

use super::super::{CliError, Env};
use crate::guide::{self, Topic};

/// Arguments of `guide`.
#[derive(Debug, clap::Args)]
pub struct GuideArgs {
    /// The guide: the method guide when left out, else a kind (`requirement`, `non-goal`, ...),
    /// `area`, or `commands`.
    #[arg(value_enum)]
    pub topic: Option<Topic>,
}

/// Run `guide`.
pub fn run(env: &Env, args: GuideArgs) -> Result<u8, CliError> {
    let text = match args.topic.unwrap_or(Topic::Method) {
        Topic::Method => {
            // Without a repository the start directory stands in as the root, and with no
            // configuration file there the default way to disagree applies.
            let repo = env.repo()?;
            let (disagree, source) = guide::disagree_of(&env.config(&repo, &env.cwd)?)?;
            guide::method(disagree, source)
        }
        other => other.text().to_owned(),
    };
    print!("{text}");
    Ok(0)
}
