//! `show`: items with their links both ways, revisions, writes and what comes back when.

use super::super::{CliError, Env, OutputFormat};
use crate::cli::output::{stdout, stdoutln};
use crate::model::context::ContextLevel;
use crate::model::id::ItemId;
use crate::store::load::{Outcome, load};
use crate::view::show::{Depth, show};

/// Arguments of `show`.
#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    /// The ids to show; an old id of a moved item leads to the item.
    #[arg(required = true, value_name = "ID")]
    pub ids: Vec<ItemId>,
    /// Print the context up to this level (every level when left out).
    #[arg(long, value_enum, value_name = "LEVEL")]
    pub level: Option<ContextLevel>,
    /// Leave out the choice of a decision: its ruling, chosen option, reasons and reviews.
    #[arg(long)]
    pub blind: bool,
}

/// Run `show`.
///
/// # Errors
///
/// Fails outside a repository or without one spec; with `CliError::Load` or `CliError::Usage`
/// when the spec cannot be read; and with `CliError::Show` when an id names no item (it was erased,
/// or never given) or an item cannot be turned into JSON.
pub fn run(env: &Env, args: ShowArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let shown = repo.relative(&dir).to_owned();
    let loaded = match load(&dir, &shown)? {
        Outcome::Loaded(l) => l,
        Outcome::Unreadable(_) => {
            return Err(CliError::Usage(format!(
                "{} cannot be read; run `spottor check` for the reasons",
                shown.display()
            )));
        }
    };
    let depth = Depth {
        level: args.level.unwrap_or(ContextLevel::Record),
        blind: args.blind,
    };
    let mut first = true;
    for id in &args.ids {
        let item = show(&loaded.spec, id, env.today, depth)?;
        match env.format {
            OutputFormat::Json => stdoutln!(
                "{}",
                serde_json::to_string(&item)
                    .map_err(crate::view::show::ShowError::from_json(id))?
            )?,
            OutputFormat::Human => {
                if !first {
                    stdoutln!()?;
                }
                stdout!("{}", item.to_text())?;
            }
        }
        first = false;
    }
    Ok(0)
}
