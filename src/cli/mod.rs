//! The command line: global options, the commands (one module each) and how output is printed.

pub mod commands;
mod env;
pub mod git;
mod output;
pub mod rename;

pub use env::{Env, OutputFormat};

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use jiff::civil::Date;

use crate::diag::EXIT_CANNOT_RUN;
use crate::model::history::Mode;
use crate::store::{ConfigError, RepoError};
use crate::write::TxError;
use commands::*;

/// spottor: a spec in a controlled language, checked, and anchored to the code.
#[derive(Debug, Parser)]
#[command(name = "spottor", version, about, max_term_width = 100)]
pub struct Cli {
    /// Run in this repository instead of the one around the current directory.
    #[arg(long, global = true, value_name = "DIR")]
    pub repo: Option<PathBuf>,
    /// The spec to use, when the current directory is in none and more than one is below it.
    #[arg(long, global = true, value_name = "DIR")]
    pub spec: Option<PathBuf>,
    /// Today's date (YYYY-MM-DD), the only outside input; defaults to the UTC date now.
    #[arg(long, global = true, value_name = "DATE")]
    pub date: Option<Date>,
    /// Show the diff of every file a write would change, and write nothing.
    #[arg(long, global = true)]
    pub dry_run: bool,
    /// Output for people or one JSON object per line.
    #[arg(long, global = true, value_enum, default_value_t = OutputFormat::Human)]
    pub format: OutputFormat,
    /// The mode of this write: autonomous (no owner saw it), delegated (they said "you decide"),
    /// facts_only, options:agent_first:picked|own, options:owner_first:kept|switched,
    /// recommend:agent_first:took|other|own, recommend:owner_first:kept|took|other, each but
    /// autonomous with +discussed where they asked for more or argued first; or unknown:WHY.
    #[arg(long, global = true, value_name = "MODE", value_parser = crate::model::history::new_mode)]
    pub mode: Option<Mode>,
    /// The owner an agent acts for (needed when SPOTTOR_AGENT is set).
    #[arg(long = "for", global = true, value_name = "NAME")]
    pub for_owner: Option<String>,
    /// The person writing, instead of git's user.name.
    #[arg(long, global = true, value_name = "NAME")]
    pub author: Option<String>,
    /// Let this write loosen a limit on the agent: raise or unset a ceiling, raise a working
    /// mode, lower a risk. Check with the owner first.
    #[arg(long, global = true)]
    pub loosen: bool,
    /// Aim this write's change to a locked item at a planned release, instead of the smallest
    /// planned release that can carry it.
    #[arg(long, global = true, value_name = "VERSION")]
    pub release: Option<semver::Version>,
    /// The command.
    #[command(subcommand)]
    pub command: Command,
}

/// The commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a spec in the directory where it runs, leading with the autonomy setup.
    Init(init::InitArgs),
    /// Create a spec in a named directory, an area, or an item; each has its own flags.
    #[command(subcommand)]
    New(Box<new::NewCommand>),
    /// Change an item, an area or the spec's own settings.
    #[command(subcommand)]
    Amend(Box<amend::AmendCommand>),
    /// Add a citation, a parent or an anchor.
    Link(link::LinkArgs),
    /// Remove a citation, a parent or an anchor.
    Unlink(link::UnlinkArgs),
    /// Move an item in its lifecycle.
    Status(status::StatusArgs),
    /// Record that an item was checked again.
    Review(review::ReviewArgs),
    /// Write the context of an item, or mark it current.
    Context(context::ContextArgs),
    /// Write the options of a decision or a question.
    Options(options::OptionsArgs),
    /// Defer an act of an item or area to a point.
    Defer(defer::DeferArgs),
    /// Fire a named event.
    Fire(fire::FireArgs),
    /// Move an item to another area or number; or renumber this branch's colliding ids.
    Move(move_item::MoveArgs),
    /// Edit the dictionary.
    Term(term::TermArgs),
    /// Edit the plain vocabulary.
    Word(word::WordArgs),
    /// Check the spec around the current directory, else every spec below it, else the only one.
    Check(check::CheckArgs),
    /// Show items, with their links both ways.
    Show(show::ShowArgs),
    /// Render the markdown views.
    Render(render::RenderArgs),
    /// Rewrite spec files in canonical form.
    Fmt(fmt::FmtArgs),
    /// Lint one text against the language.
    LintText(lint_text::LintTextArgs),
    /// Print a guide.
    Guide(guide::GuideArgs),
    /// Toggle activity tracking.
    Active(active::ActiveArgs),
    /// Anchor a requirement to what implements and enforces it, or record its anchors as reviewed.
    Anchor(anchor::AnchorArgs),
    /// List the items that govern a file or a line; for a file none governs, those beside it.
    Which(which::WhichArgs),
    /// Allow the custom parser the configuration names for an extension, as it is now.
    AllowParser(allow_parser::AllowParserArgs),
    /// Totals of modes, causes and time.
    Stats(stats::StatsArgs),
    /// Record a release, plan or unplan one, or answer the review a release started.
    Release(release::ReleaseArgs),
}

/// Why a command could not run (exit code 2).
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    /// The repository could not be used.
    #[error(transparent)]
    Repo(#[from] RepoError),
    /// The configuration is wrong.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// A transaction stopped.
    #[error(transparent)]
    Tx(#[from] TxError),
    /// A load failed.
    #[error(transparent)]
    Load(#[from] crate::store::load::LoadError),
    /// A write failed.
    #[error(transparent)]
    Write(#[from] crate::store::atomic::WriteError),
    /// The lock could not be taken.
    #[error(transparent)]
    Lock(#[from] crate::store::LockError),
    /// Rendering failed.
    #[error(transparent)]
    Render(#[from] crate::store::canonical::CanonicalError),
    /// git could not answer, or is absent where history is needed.
    #[error(transparent)]
    Git(#[from] git::GitError),
    /// The vocabulary cannot be read.
    #[error(transparent)]
    Vocabulary(#[from] crate::lang::vocab::VocabularyError),
    /// The views on disk could not be read.
    #[error(transparent)]
    View(#[from] crate::view::ViewError),
    /// An item cannot be shown.
    #[error(transparent)]
    Show(#[from] crate::view::show::ShowError),
    /// Bad usage that clap cannot catch, as the type of the command that finds it.
    #[error(transparent)]
    Usage(Box<dyn std::error::Error + Send + Sync>),
    /// An anchor command failed.
    #[error(transparent)]
    Anchor(#[from] crate::anchor::AnchorError),
    /// An automation step stopped.
    #[error(transparent)]
    Auto(#[from] crate::auto::AutoError),
    /// Output could not be written.
    #[error("cannot write output: {0}")]
    Output(#[from] std::io::Error),
}

/// A spec a command reads that cannot be read.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Unreadable {
    /// The spec of the run.
    #[error("the spec cannot be read; run `spottor check` for the reasons")]
    Spec,
    /// The spec in this directory, as shown.
    #[error("{path} cannot be read; run `spottor check` for the reasons", path = .0.display())]
    At(std::path::PathBuf),
}

impl CliError {
    /// Bad usage, typed by the command that finds it.
    pub fn usage(e: impl std::error::Error + Send + Sync + 'static) -> CliError {
        CliError::Usage(Box::new(e))
    }
}

/// Run a parsed command line; returns the exit code.
///
/// # Errors
///
/// Fails with the `CliError` of the command when it cannot run: bad usage, a repository,
/// configuration, spec or git that cannot be read, a refused or failed write, or output that cannot
/// be written.
pub fn run(cli: Cli) -> Result<u8, CliError> {
    let env = Env::from_cli(&cli)?;
    match cli.command {
        Command::Init(a) => init::run(&env, a),
        Command::New(c) => new::run(&env, *c),
        Command::Check(a) => check::run(&env, a),
        Command::Fmt(a) => fmt::run(&env, a),
        Command::Amend(c) => amend::run(&env, *c),
        Command::Link(a) => link::run_link(&env, a),
        Command::Unlink(a) => link::run_unlink(&env, a),
        Command::Status(a) => status::run(&env, a),
        Command::Review(a) => review::run(&env, a),
        Command::Context(a) => context::run(&env, a),
        Command::Options(a) => options::run(&env, a),
        Command::Defer(a) => defer::run(&env, a),
        Command::Fire(a) => fire::run(&env, a),
        Command::Move(a) => move_item::run(&env, a),
        Command::Term(a) => term::run(&env, a),
        Command::Word(a) => word::run(&env, a),
        Command::Show(a) => show::run(&env, a),
        Command::Render(a) => render::run(&env, a),
        Command::LintText(a) => lint_text::run(&env, a),
        Command::Guide(a) => guide::run(&env, a),
        Command::Active(a) => active::run(&env, a),
        Command::Stats(a) => stats::run(&env, a),
        Command::Anchor(a) => anchor::run(&env, a),
        Command::Which(a) => which::run(&env, a),
        Command::AllowParser(a) => allow_parser::run(&env, a),
        Command::Release(a) => release::run(&env, a),
    }
}

/// Print an error the way the binary does, and give its exit code. Standard output closed by its
/// reader is not reported.
pub fn report_error(e: &CliError, format: OutputFormat) -> u8 {
    if !output::is_closed_pipe(e) {
        output::print_last_error(e, format);
    }
    EXIT_CANNOT_RUN
}
