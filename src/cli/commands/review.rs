//! `review <ID|AREA>`: record the revisions an item now rests on, its next review point and a note.

use jiff::civil::Date;

use super::super::env::Run;
use super::super::{CliError, Env};
use super::apply::{current, current_target};
use crate::cli::output::{stdout, stdoutln};
use crate::diag::Registry;
use crate::model::Spec;
use crate::model::context::ReviewOutcome;
use crate::model::link::{TermName, TermNameError};
use crate::model::point::{Event, Point};
use crate::model::text::NonEmptyText;
use crate::review::change::{self, PersonReview, ReviewRequest};
use crate::review::due::Cited;
use crate::review::text::{GradeText, parse_point, parse_target};
use crate::store::Config;
use crate::write::{ChangeError, Touch, Transaction};

/// Arguments of `review`.
#[derive(Debug, clap::Args)]
pub struct ReviewArgs {
    /// The item (or area) reviewed.
    pub target: String,
    /// What the review found.
    #[arg(long)]
    pub note: Option<String>,
    /// The next review point of the item's grades: a date, a named event, or TARGET:WORD.
    #[arg(long, value_name = "POINT")]
    pub next: Option<String>,
    /// A new grade: `CONFIDENCE[/LIKELIHOOD][@POINT]`; with no point, the configuration gives one.
    #[arg(long, value_name = "GRADE")]
    pub grade: Option<GradeText>,
    /// Re-pin only this link: an item id or a term.
    #[arg(long, value_name = "LINK")]
    pub only: Option<String>,
    /// A person's review: what it came to. It joins the item's context, with the note.
    #[arg(long, value_enum)]
    pub outcome: Option<ReviewOutcome>,
    /// The person who gave the review: an agent records it only for the person it acts for.
    #[arg(long, value_name = "PERSON", requires = "outcome")]
    pub by: Option<String>,
    /// Declare the named event the point waits on.
    #[command(flatten)]
    pub declare: DeclareArgs,
}

/// Declaring a named event where a wait names it for the first time.
#[derive(Debug, Clone, clap::Args)]
pub struct DeclareArgs {
    /// How you will know the named event happened (declares it).
    #[arg(long, value_name = "TEXT", requires = "backstop")]
    pub know: Option<NonEmptyText>,
    /// The date by which whatever waits on the named event comes back anyway (declares it).
    #[arg(long, value_name = "DATE", requires = "know")]
    pub backstop: Option<Date>,
}

impl DeclareArgs {
    /// Declare the named event a point waits on, if asked.
    ///
    /// # Errors
    ///
    /// Fails with `ChangeError::Refused` when the point names no event, and as `change::declare`
    /// does when the event cannot be declared.
    pub fn apply(
        &self,
        spec: &mut Spec,
        point: Option<&Point>,
        today: Date,
    ) -> Result<Vec<Touch>, ChangeError> {
        let (Some(know), Some(backstop)) = (&self.know, self.backstop) else {
            return Ok(Vec::new());
        };
        match point {
            Some(Point::Event(Event::Named { name })) => {
                change::declare(spec, name, know.clone(), backstop, today)
            }
            _ => Err(ChangeError::refused(NoEventNamed)),
        }
    }
}

/// `--know` and `--backstop` with a point that names no event.
#[derive(Debug, thiserror::Error)]
#[error("--know and --backstop declare a named event; the point names none")]
pub(crate) struct NoEventNamed;

/// An item id, else a term name.
fn parse_link(s: &str) -> Result<Cited, TermNameError> {
    match crate::model::id::ItemId::parse(s) {
        Ok(id) => Ok(Cited::Item(id)),
        Err(_) => TermName::parse(s).map(Cited::Term),
    }
}

/// Open a transaction on the one spec, apply a change, check, and write (or show the diff).
///
/// # Errors
///
/// Fails outside a repository, without one spec to write to, when the configuration does not read,
/// or when the author cannot be named. Fails with `CliError::Tx` when the spec does not load or
/// its lock is held, when the change refuses, when the changed spec adds errors or breaks a limit
/// on automation, or when the write does not go through.
pub fn write_change(
    env: &Env,
    describe: &str,
    change: impl FnOnce(&mut Spec, &Config) -> Result<Vec<Touch>, ChangeError>,
) -> Result<u8, CliError> {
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
    let changed = tx.apply(&writer, |spec| change(spec, &config))?;
    let written = changed.check(env.today)?.commit()?;
    super::super::output::print_notes(&written.notes)?;
    match env.run {
        Run::DryRun => stdout!("{}", written.diff)?,
        Run::Write => {
            stdoutln!("{describe}")?;
            for f in written.files {
                stdoutln!("  wrote {}", f.display())?;
            }
        }
    }
    Ok(0)
}

/// Run `review`.
///
/// # Errors
///
/// Fails with `CliError::Usage` when the target or the next point does not parse, and as
/// `write_change` does otherwise: the change refuses when the target does not exist or is retired,
/// the review is recorded for someone else, or it asks for what the target cannot hold.
pub fn run(env: &Env, args: ReviewArgs) -> Result<u8, CliError> {
    let target = parse_target(&args.target).map_err(CliError::usage)?;
    let next = args
        .next
        .as_deref()
        .map(parse_point)
        .transpose()
        .map_err(CliError::usage)?;
    // Who wrote decides whom the review may be recorded for; the transaction refuses the rest.
    let author = match args.outcome {
        Some(_) => Some(env.writer(&env.repo()?)?.author),
        None => None,
    };
    let req = ReviewRequest {
        note: args.note,
        next,
        grade: args.grade,
        only: args
            .only
            .as_deref()
            .map(parse_link)
            .transpose()
            .map_err(CliError::usage)?,
        person: None,
    };
    let declared_point = req
        .next
        .clone()
        .or_else(|| req.grade.as_ref().and_then(|g| g.review.clone()));
    let today = env.today;
    let shown = args.target.clone();
    write_change(env, &format!("reviewed {shown}"), |spec, config| {
        // An old id, of the target or of the one link, leads to the item that holds it now.
        let target = current_target(spec, &target)?;
        let mut req = req;
        if let (Some(outcome), Some(author)) = (args.outcome, &author) {
            let by = change::review_by(author, args.by.as_deref())?;
            req.person = Some(PersonReview { by, outcome });
        }
        if let Some(Cited::Item(id)) = &req.only {
            req.only = Some(Cited::Item(current(spec, id)?));
        }
        let mut touches = args.declare.apply(spec, declared_point.as_ref(), today)?;
        touches.extend(change::review(spec, &target, &req, &config.review, today)?);
        Ok(touches)
    })
}
