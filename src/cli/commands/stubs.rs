//! Commands not built yet: each has its own arguments struct, to be filled by its area.

use super::super::CliError;

/// Refuse a command that is not built yet (exit code 2).
pub fn not_built(name: &'static str) -> Result<u8, CliError> {
    Err(CliError::NotBuilt(name))
}

/// Arguments of `amend` (not built yet).
#[derive(Debug, clap::Args)]
pub struct AmendArgs {}

/// Arguments of `link` (not built yet).
#[derive(Debug, clap::Args)]
pub struct LinkArgs {}

/// Arguments of `unlink` (not built yet).
#[derive(Debug, clap::Args)]
pub struct UnlinkArgs {}

/// Arguments of `status` (not built yet).
#[derive(Debug, clap::Args)]
pub struct StatusArgs {}

/// Arguments of `review` (not built yet).
#[derive(Debug, clap::Args)]
pub struct ReviewArgs {}

/// Arguments of `defer` (not built yet).
#[derive(Debug, clap::Args)]
pub struct DeferArgs {}

/// Arguments of `fire` (not built yet).
#[derive(Debug, clap::Args)]
pub struct FireArgs {}

/// Arguments of `move` (not built yet).
#[derive(Debug, clap::Args)]
pub struct MoveArgs {}

/// Arguments of `term` (not built yet).
#[derive(Debug, clap::Args)]
pub struct TermArgs {}

/// Arguments of `word` (not built yet).
#[derive(Debug, clap::Args)]
pub struct WordArgs {}

/// Arguments of `show` (not built yet).
#[derive(Debug, clap::Args)]
pub struct ShowArgs {}

/// Arguments of `render` (not built yet).
#[derive(Debug, clap::Args)]
pub struct RenderArgs {}

/// Arguments of `linttext` (not built yet).
#[derive(Debug, clap::Args)]
pub struct LintTextArgs {}

/// Arguments of `guide` (not built yet).
#[derive(Debug, clap::Args)]
pub struct GuideArgs {}

/// Arguments of `active` (not built yet).
#[derive(Debug, clap::Args)]
pub struct ActiveArgs {}

/// Arguments of `stats` (not built yet).
#[derive(Debug, clap::Args)]
pub struct StatsArgs {}

/// Arguments of `checkin` (not built yet).
#[derive(Debug, clap::Args)]
pub struct CheckinArgs {}
