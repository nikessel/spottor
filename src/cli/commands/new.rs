//! `new <kind>`: one subcommand per kind, each with only its own flags, all through the transaction;
//! and `new spec`, which creates a spec as `init` does, in a named directory.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;

use super::super::env::Run;
use super::super::{CliError, Env};
use super::apply::{current, current_of};
use super::context::{ContextEdit, ContextFile, write_context};
use super::options::{OptionsFile, write_options};
use crate::cli::output::{stdout, stdoutln};
use crate::diag::Registry;
use crate::model::ItemKind;
use crate::model::Spec;
use crate::model::context::{ChoiceOption, ContextLevel};
use crate::model::history::{Author, Mode, Rung, WriteAct};
use crate::model::id::{
    AreaCode, AreaId, AssumptionId, CheckInId, DecisionId, DimensionId, GroupId, IdError, ItemId,
    NonGoalId, QuestionId, ReportId, SpecId, SpikeId,
};
use crate::model::kinds::{
    Assumption, CheckIn, CheckInOf, Chosen, Core, Decision, Dimension, DimensionKind, Enforcer,
    Group, Guard, LockIn, Need, NonGoal, OnBehalf, OptionKey, Question, Report, Requirement, Risk,
    Spike, Understanding, Verdict,
};
use crate::model::lifecycle::Lifecycle;
use crate::model::link::{Citations, FirstParent, GroupLink, LaterParent, ParentId, Parents, Pin};
use crate::model::point::{Event, EventName, Point};
use crate::model::revision::Revision;
use crate::model::setup::{Area, AreaAutonomy};
use crate::model::spec::AreaEntry;
use crate::review::text::GradeText;
use crate::store::layout;
use crate::write::{ChangeError, Touch, Transaction};

/// The kinds `new` creates.
#[derive(Debug, clap::Subcommand)]
pub enum NewCommand {
    /// A spec, in the directory named, leading with the autonomy setup.
    Spec(super::init::NewSpecArgs),
    /// A need, spec-wide.
    Need(NeedArgs),
    /// A user group.
    Group(GroupArgs),
    /// An area.
    Area(AreaArgs),
    /// A requirement, in an area.
    Requirement(RequirementArgs),
    /// A decision, in an area.
    Decision(DecisionArgs),
    /// A non-goal, spec-wide: what the product will not do.
    #[command(alias = "wont")]
    NonGoal(NonGoalArgs),
    /// A dimension, spec-wide: a condition the product runs under.
    Dimension(DimensionArgs),
    /// A question, in an area.
    Question(QuestionArgs),
    /// An assumption, in an area.
    Assumption(AssumptionArgs),
    /// A spike, in an area.
    Spike(SpikeArgs),
    /// A report: the sidecar of a markdown file already in the reports directory.
    Report(ReportArgs),
    /// A check-in, spec-wide: what the owner was asked, their answer from memory, how it went,
    /// and the items it covers at their revisions now.
    CheckIn(CheckInArgs),
}

/// `new non-goal`.
#[derive(Debug, clap::Args)]
pub struct NonGoalArgs {
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// The statement.
    #[arg(long)]
    pub statement: String,
    /// A guard: a sentence naming what a builder would likely add unasked, which this blocks.
    #[arg(long)]
    pub guard: Vec<crate::model::text::NonEmptyText>,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// Whether a dimension changes how well the product works, or is a part failing.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum DimensionKindArg {
    /// It changes how well the system works.
    Load,
    /// A part of the system fails.
    Fault,
}

/// `new dimension`.
#[derive(Debug, clap::Args)]
pub struct DimensionArgs {
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// Load or fault.
    #[arg(long, value_enum)]
    pub kind: DimensionKindArg,
    /// What it means.
    #[arg(long)]
    pub meaning: String,
    /// A degree, mildest first (repeat for each).
    #[arg(long = "degree", required = true)]
    pub degrees: Vec<String>,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new question`.
#[derive(Debug, clap::Args)]
pub struct QuestionArgs {
    /// The area.
    #[arg(long)]
    pub area: AreaCode,
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// The question.
    #[arg(long)]
    pub question: String,
    /// An option: `KEY::SUMMARY`.
    #[arg(long = "option", value_name = "KEY::SUMMARY")]
    pub options: Vec<String>,
    /// The options from a TOML file, as `spottor options --file` reads it.
    #[arg(long, value_name = "PATH")]
    pub options_file: Option<std::path::PathBuf>,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new assumption`.
#[derive(Debug, clap::Args)]
pub struct AssumptionArgs {
    /// The area.
    #[arg(long)]
    pub area: AreaCode,
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// The claim.
    #[arg(long)]
    pub statement: String,
    /// How sure, with its review point: `high/likely@2027-01-25` (with no point, the
    /// configuration's for the confidence).
    #[arg(long, value_name = "GRADE")]
    pub grade: GradeText,
    /// What would show it wrong.
    #[arg(long)]
    pub signpost: String,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new spike`.
#[derive(Debug, clap::Args)]
pub struct SpikeArgs {
    /// The area.
    #[arg(long)]
    pub area: AreaCode,
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// What it aims to learn.
    #[arg(long)]
    pub aim: String,
    /// When it ends: a date `YYYY-MM-DD`, or `event:NAME` for a named event of the spec.
    #[arg(long, value_name = "POINT")]
    pub ends: String,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new check-in`.
#[derive(Debug, clap::Args)]
pub struct CheckInArgs {
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// What the owner was asked.
    #[arg(long)]
    pub asked: String,
    /// The owner's answer, from memory, as they gave it.
    #[arg(long)]
    pub answered: String,
    /// How it went: what the owner knew, and what they did not.
    #[arg(long)]
    pub outcome: String,
    /// The items it covers: an id, or an area code for every live item of the area.
    #[arg(long, value_name = "ID|AREA", num_args = 1.., required = true)]
    pub covers: Vec<String>,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new report`.
#[derive(Debug, clap::Args)]
pub struct ReportArgs {
    /// The area; a spec-wide report without it.
    #[arg(long)]
    pub area: Option<AreaCode>,
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// The markdown file's name, already in the reports directory the sidecar goes to.
    #[arg(long, value_name = "NAME.md")]
    pub file: String,
    /// How sure its findings are, with the review point: `medium@2027-01-25` (with no point,
    /// the configuration's for the confidence).
    #[arg(long, value_name = "GRADE")]
    pub grade: GradeText,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new need`.
#[derive(Debug, clap::Args)]
pub struct NeedArgs {
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// The statement: `<user group> needs <subject> to <response>`, after any EARS clauses.
    #[arg(long)]
    pub statement: String,
    /// A group served, with the link's grade: `GROUP-NNN=high/likely@2027-01-25`.
    #[arg(long, value_name = "GROUP=GRADE")]
    pub serves: Vec<String>,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new group`.
#[derive(Debug, clap::Args)]
pub struct GroupArgs {
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// Who the group is.
    #[arg(long)]
    pub description: String,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new area`.
#[derive(Debug, clap::Args)]
pub struct AreaArgs {
    /// The area code: 1 to 6 capital letters or digits.
    pub code: AreaCode,
    /// Its name.
    #[arg(long)]
    pub name: String,
    /// What it holds.
    #[arg(long)]
    pub purpose: String,
    /// Its risk relative to the spec.
    #[arg(long, value_enum)]
    pub risk: Risk,
    /// An area its items may cite.
    #[arg(long, value_name = "CODE")]
    pub may_depend_on: Vec<AreaCode>,
    /// Its own ceiling, under the spec's: facts_only, options, recommend or autonomous.
    #[arg(long, value_name = "RUNG")]
    pub ceiling: Option<Rung>,
    /// Its own working mode, over the spec's.
    #[arg(long, value_name = "WORK")]
    pub work: Option<crate::model::history::WorkMode>,
}

/// `new requirement`.
#[derive(Debug, clap::Args)]
pub struct RequirementArgs {
    /// The area.
    #[arg(long)]
    pub area: AreaCode,
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// The statement.
    #[arg(long)]
    pub statement: String,
    /// The first parent: a need, non-goal or requirement.
    #[arg(long, value_name = "ID")]
    pub parent: ParentId,
    /// A later parent with its reason: `ID=REASON`.
    #[arg(long = "also", value_name = "ID=REASON")]
    pub also: Vec<String>,
    /// Risk relative to the area.
    #[arg(long, value_enum)]
    pub risk: Risk,
    /// The kind of release that can undo it: patch, minor, major or never.
    #[arg(long, value_enum)]
    pub lock_in: LockIn,
    /// An enforcer: `construction`, or `analysis:WHY`, `test:WHY`, `inspection:WHY` saying why a stronger class cannot.
    #[arg(long, value_name = "CLASS[:WHY]", required = true)]
    pub enforcer: Vec<String>,
    /// A decision, assumption or report it rests on.
    #[arg(long, value_name = "ID")]
    pub cites: Vec<ItemId>,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

/// `new decision`.
#[derive(Debug, clap::Args)]
pub struct DecisionArgs {
    /// The area.
    #[arg(long)]
    pub area: AreaCode,
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// The ruling, one sentence.
    #[arg(long)]
    pub ruling: String,
    /// The question it answers, in plain words.
    #[arg(long, value_name = "TEXT")]
    pub question: Option<String>,
    /// The chosen option's key.
    #[arg(long, value_name = "KEY")]
    pub chosen: String,
    /// What the chosen option is.
    #[arg(long)]
    pub summary: Option<String>,
    /// Why it was chosen.
    #[arg(long)]
    pub because: Option<String>,
    /// A rejected option: `KEY::SUMMARY::BECAUSE`.
    #[arg(long, value_name = "KEY::SUMMARY::BECAUSE")]
    pub rejected: Vec<String>,
    /// The question and the options from a TOML file, as `spottor options --file` reads it.
    #[arg(long, value_name = "PATH")]
    pub options_file: Option<std::path::PathBuf>,
    /// The kind of release that can undo it: patch, minor, major or never.
    #[arg(long, value_enum)]
    pub lock_in: LockIn,
    /// A decision, assumption or report it rests on.
    #[arg(long, value_name = "ID")]
    pub cites: Vec<ItemId>,
    /// The question it answers.
    #[arg(long, value_name = "ID")]
    pub answers: Option<QuestionId>,
    /// The owner the agent decided for.
    #[arg(long, value_name = "NAME", requires_all = ["on_behalf_grade", "on_behalf_why"])]
    pub on_behalf_of: Option<String>,
    /// How sure the agent is the owner would have chosen this: `GRADE@DATE` (with no point,
    /// the configuration's for the confidence).
    #[arg(long, value_name = "GRADE", requires = "on_behalf_of")]
    pub on_behalf_grade: Option<GradeText>,
    /// One sentence on why.
    #[arg(long, value_name = "TEXT", requires = "on_behalf_of")]
    pub on_behalf_why: Option<String>,
    /// The context it starts with.
    #[command(flatten)]
    pub context: NewContextArgs,
}

fn option_key(s: &str) -> Result<OptionKey, ChangeError> {
    OptionKey::parse(s).map_err(ChangeError::refused)
}

/// Why `new` refuses the item it is given.
#[derive(Debug, thiserror::Error)]
pub(crate) enum NewRefusal {
    /// A citation of an item of a kind that is not cited.
    #[error(
        "{0} is a {kind}; an item cites decisions, assumptions and reports",
        kind = .0.kind()
    )]
    NotCitable(ItemId),
    /// An event the spec does not declare.
    #[error("the spec declares no event `{0}`; declare it in spec.json under `events` first")]
    NoEvent(EventName),
    /// A point that is neither a date nor an event.
    #[error("`{0}` is not a point: write a date YYYY-MM-DD or event:NAME")]
    NotPoint(String),
    /// A name to cover that is neither an id nor an area code.
    #[error("`{0}` is neither an id nor an area code: {1}")]
    NeitherIdNorArea(String, IdError),
    /// An area to cover with no live item.
    #[error("area {0} holds no live item to cover")]
    NoLiveItem(AreaCode),
    /// An id to cover that does not parse.
    #[error("`{0}`: {1}")]
    BadId(String, IdError),
    /// A retired item to cover.
    #[error("{0} is retired: a check-in covers live items")]
    RetiredCover(ItemId),
    /// A check-in to cover.
    #[error("{0} is a check-in: cover the items it covered instead")]
    CoverCheckIn(ItemId),
    /// A weaker enforcer with no why, by its class as given.
    #[error("enforcer `{0}` needs why a stronger class cannot: `{0}:WHY`")]
    NeedsWhy(String),
    /// A why for construction.
    #[error("construction is the strongest class; it takes no why")]
    ConstructionWhy,
    /// A class that is not an enforcer class.
    #[error("`{0}` is not an enforcer class: construction, analysis, test or inspection")]
    NoClass(String),
    /// A served group not written as GROUP=GRADE.
    #[error("`{0}`: write a served group as GROUP-NNN=GRADE@DATE")]
    NotServed(String),
    /// An area that exists already.
    #[error("area {0} already exists")]
    AreaExists(AreaCode),
    /// A later parent not written as ID=REASON.
    #[error("`{0}`: a later parent needs its reason: ID=REASON")]
    NotLater(String),
    /// A later parent with an empty reason.
    #[error("the later parent {0} needs a reason")]
    LaterNoReason(ParentId),
    /// A rejected option not written as KEY::SUMMARY::BECAUSE.
    #[error("`{0}`: write a rejected option as KEY::SUMMARY::BECAUSE")]
    NotRejected(String),
    /// Some of the on-behalf flags without the rest.
    #[error("--on-behalf-of, --on-behalf-grade and --on-behalf-why go together")]
    OnBehalfTogether,
    /// A decision an agent took autonomously with no on-behalf grade.
    #[error(
        "{acting_for} did not choose this decision (mode {mode}): say how sure you are that they would choose it with --on-behalf-of {acting_for}, --on-behalf-grade and --on-behalf-why"
    )]
    NotChosen {
        /// The person the agent acts for.
        acting_for: String,
        /// The mode of the write.
        mode: Mode,
    },
    /// An option not written as KEY::SUMMARY.
    #[error("`{0}`: write an option as KEY::SUMMARY")]
    NotOption(String),
}

/// A report file `new report` cannot take.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ReportUsage {
    /// A name that is not a plain markdown file name.
    #[error("`{0}` is not a report file name: a plain name ending in .md, as `briefing-02.md`")]
    NotReportName(String),
    /// A report file that cannot be read.
    #[error("cannot read the report {path}: {1}; write the markdown there first", path = .0.display())]
    Read(PathBuf, std::io::Error),
}

fn pin(spec: &Spec, id: &ItemId) -> Result<Pin, ChangeError> {
    let item = spec
        .item(id)
        .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
    Ok(Pin {
        revision: item.revision(),
        grade: item.assessment(),
    })
}

fn citations(spec: &Spec, ids: &[ItemId]) -> Result<Citations, ChangeError> {
    let mut c = Citations::default();
    for id in ids {
        // An old id leads to the item that holds it now.
        let id = &current(spec, id)?;
        let p = pin(spec, id)?;
        match id {
            ItemId::Decision(d) => {
                c.decisions.insert(d.clone(), p);
            }
            ItemId::Assumption(a) => {
                c.assumptions.insert(a.clone(), p);
            }
            ItemId::Report(r) => {
                c.reports.insert(r.clone(), p);
            }
            other => {
                return Err(ChangeError::refused(NewRefusal::NotCitable(other.clone())));
            }
        }
    }
    Ok(c)
}

/// A point a spike ends at: a date, or a named event the spec declares.
fn point(spec: &Spec, text: &str) -> Result<Point, ChangeError> {
    if let Some(name) = text.strip_prefix("event:") {
        let name = EventName::parse(name).map_err(ChangeError::refused)?;
        if !spec.file.events.contains_key(&name) {
            return Err(ChangeError::refused(NewRefusal::NoEvent(name)));
        }
        return Ok(Point::Event(Event::Named { name }));
    }
    let date: Date = text
        .parse()
        .map_err(|_| ChangeError::refused(NewRefusal::NotPoint(text.to_owned())))?;
    Ok(Point::Date(date))
}

/// The hash of a report's markdown, which must already be in the reports directory.
fn report_content(reports_dir: &Path, file: &str) -> Result<Revision, CliError> {
    let plain = !file.is_empty()
        && file.ends_with(".md")
        && !file.contains(['/', '\\'])
        && !file.starts_with('.');
    if !plain {
        return Err(CliError::usage(ReportUsage::NotReportName(file.to_owned())));
    }
    let path = reports_dir.join(file);
    let bytes = fs::read(&path).map_err(|e| CliError::usage(ReportUsage::Read(path.clone(), e)))?;
    Ok(Revision::of_bytes(&bytes))
}

/// The items a check-in covers, each at its revision now: an id names one live item; an area code
/// names every live item of the area.
fn covered(spec: &Spec, names: &[String]) -> Result<BTreeMap<ItemId, Revision>, ChangeError> {
    let mut out = BTreeMap::new();
    for name in names {
        if !name.contains('-') {
            let code = AreaCode::parse(name)
                .map_err(|e| ChangeError::refused(NewRefusal::NeitherIdNorArea(name.clone(), e)))?;
            area_exists(spec, &code)?;
            let before = out.len();
            for (id, item) in spec.items() {
                if id.area() == Some(&code) && !item.core().status.is_retired() {
                    out.insert(id, item.revision());
                }
            }
            if out.len() == before {
                return Err(ChangeError::refused(NewRefusal::NoLiveItem(code)));
            }
            continue;
        }
        let id = ItemId::parse(name)
            .map_err(|e| ChangeError::refused(NewRefusal::BadId(name.clone(), e)))?;
        let item = spec
            .item(&id)
            .ok_or_else(|| ChangeError::NoSuchItem(id.clone()))?;
        if item.core().status.is_retired() {
            return Err(ChangeError::refused(NewRefusal::RetiredCover(id)));
        }
        if id.kind() == ItemKind::CheckIn {
            return Err(ChangeError::refused(NewRefusal::CoverCheckIn(id)));
        }
        out.insert(id, item.revision());
    }
    Ok(out)
}

fn area_exists(spec: &Spec, code: &AreaCode) -> Result<(), ChangeError> {
    if spec.areas.contains_key(code) {
        return Ok(());
    }
    let help = if spec.areas.is_empty() {
        format!(
            "the spec has no area yet: add one first with `spottor new area {code} --name NAME --purpose TEXT --risk low`"
        )
    } else {
        format!(
            "add it with `spottor new area {code} --name NAME --purpose TEXT --risk low`, or name an existing area"
        )
    };
    Err(ChangeError::NoSuchArea {
        code: code.clone(),
        help,
    })
}

fn enforcer(text: &str) -> Result<Enforcer, ChangeError> {
    let (class, why) = match text.split_once(':') {
        Some((c, w)) => (c, Some(w.trim().to_owned()).filter(|w| !w.is_empty())),
        None => (text, None),
    };
    let need_why = |why: Option<String>| {
        why.ok_or_else(|| ChangeError::refused(NewRefusal::NeedsWhy(class.to_owned())))
    };
    match class {
        "construction" if why.is_none() => Ok(Enforcer::Construction),
        "construction" => Err(ChangeError::refused(NewRefusal::ConstructionWhy)),
        "analysis" => Ok(Enforcer::Analysis {
            why_not_stronger: need_why(why)?,
        }),
        "test" => Ok(Enforcer::Test {
            why_not_stronger: need_why(why)?,
        }),
        "inspection" => Ok(Enforcer::Inspection {
            why_not_stronger: need_why(why)?,
        }),
        _ => Err(ChangeError::refused(NewRefusal::NoClass(class.to_owned()))),
    }
}

/// The context a new item starts with: its summary, or the whole context from a file.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct NewContextArgs {
    /// The context's summary: what the item is and why it exists, in two or three sentences.
    #[arg(long = "context", value_name = "TEXT")]
    pub context_summary: Option<String>,
    /// The whole context from a TOML file, as `spottor context --file` reads it.
    #[arg(long, value_name = "PATH", conflicts_with = "context_summary")]
    pub context_file: Option<std::path::PathBuf>,
}

impl NewContextArgs {
    fn edit(&self) -> Result<Option<ContextEdit>, CliError> {
        if let Some(p) = &self.context_file {
            return Ok(Some(ContextFile::read(p)?.into_edit()));
        }
        Ok(self.context_summary.as_ref().map(|s| ContextEdit {
            levels: vec![(ContextLevel::Summary, s.clone())],
            ..ContextEdit::default()
        }))
    }
}

impl NewCommand {
    /// The context the new item starts with, read before the write.
    fn context(&self) -> Result<Option<ContextEdit>, CliError> {
        match self {
            NewCommand::Need(a) => a.context.edit(),
            NewCommand::Group(a) => a.context.edit(),
            NewCommand::Spec(_) | NewCommand::Area(_) => Ok(None),
            NewCommand::Requirement(a) => a.context.edit(),
            NewCommand::Decision(a) => a.context.edit(),
            NewCommand::NonGoal(a) => a.context.edit(),
            NewCommand::Dimension(a) => a.context.edit(),
            NewCommand::Question(a) => a.context.edit(),
            NewCommand::Assumption(a) => a.context.edit(),
            NewCommand::Spike(a) => a.context.edit(),
            NewCommand::Report(a) => a.context.edit(),
            NewCommand::CheckIn(a) => a.context.edit(),
        }
    }

    /// The options file of a new decision or question, read before the write.
    fn options(&self) -> Result<Option<OptionsFile>, CliError> {
        let path = match self {
            NewCommand::Decision(a) => a.options_file.as_ref(),
            NewCommand::Question(a) => a.options_file.as_ref(),
            _ => None,
        };
        path.map(|p| OptionsFile::read(p)).transpose()
    }
}

/// The write of a new item, with the context it starts with.
fn made(
    spec: &mut Spec,
    id: ItemId,
    context: Option<ContextEdit>,
) -> Result<Vec<Touch>, ChangeError> {
    if let Some(edit) = context {
        write_context(spec, &id, edit)?;
    }
    Ok(vec![Touch::Item(id, WriteAct::Created)])
}

/// Run `new <kind>`.
///
/// # Errors
///
/// `new spec` fails as `init::run_new` does. The other kinds fail outside a repository, without one
/// spec to write to, when the configuration does not read, or when the author cannot be named; with
/// `CliError::Usage` when a context, options or report file cannot be read or is malformed; and
/// with `CliError::Tx` when the spec does not load or its lock is held, a value is malformed or
/// names an item or area that does not exist (`ChangeError`), the new item adds errors or breaks a
/// limit on automation, or the write does not go through.
pub fn run(env: &Env, cmd: NewCommand) -> Result<u8, CliError> {
    let cmd = match cmd {
        NewCommand::Spec(a) => return super::init::run_new(env, a),
        other => other,
    };
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let registry = Registry::standard();
    let writer = env.writer(&repo)?;
    let today = env.today;
    let context = cmd.context()?;
    let options_file = cmd.options()?;
    let tx = Transaction::open(
        &repo,
        &dir,
        &config,
        &registry,
        env.run == Run::DryRun,
        env.now,
    )?;
    let mut created: Option<String> = None;
    let changed = match cmd {
        // Dispatched above, before any spec is looked for.
        NewCommand::Spec(a) => return super::init::run_new(env, a),
        NewCommand::Need(a) => tx.apply(&writer, |spec| {
            let id: crate::model::id::NeedId =
                SpecId::new(spec.next_number(crate::model::ItemKind::Need, None)?);
            let mut serves = BTreeMap::new();
            for s in &a.serves {
                let (g, grade) = s
                    .split_once('=')
                    .ok_or_else(|| ChangeError::refused(NewRefusal::NotServed(s.clone())))?;
                let group: GroupId = g.parse().map_err(ChangeError::refused)?;
                let group = current_of(spec, &group)?;
                let grade: GradeText = grade.parse().map_err(ChangeError::refused)?;
                let grade = grade
                    .resolve(&config.review, ItemKind::Need, today)
                    .map_err(ChangeError::refused)?;
                let revision = pin(spec, &ItemId::Group(group))?.revision;
                serves.insert(group, GroupLink { revision, grade });
            }
            spec.needs.insert(
                id,
                Need {
                    core: Core::proposed(a.title.clone(), today),
                    statement: a.statement.clone(),
                    serves,
                    terms: BTreeMap::new(),
                },
            );
            created = Some(id.to_string());
            made(spec, id.into(), context)
        })?,
        NewCommand::Group(a) => tx.apply(&writer, |spec| {
            let id: GroupId = SpecId::new(spec.next_number(crate::model::ItemKind::Group, None)?);
            spec.groups.insert(
                id,
                Group {
                    core: Core::proposed(a.title.clone(), today),
                    description: a.description.clone(),
                },
            );
            created = Some(id.to_string());
            made(spec, id.into(), context)
        })?,
        NewCommand::Area(a) => tx.apply(&writer, |spec| {
            if spec.areas.contains_key(&a.code) {
                return Err(ChangeError::refused(NewRefusal::AreaExists(a.code.clone())));
            }
            let area = Area {
                name: a.name.clone(),
                purpose: a.purpose.clone(),
                may_depend_on: a.may_depend_on.iter().cloned().collect::<BTreeSet<_>>(),
                subjects: Vec::new(),
                risk: a.risk,
                autonomy: AreaAutonomy {
                    ceiling: a.ceiling,
                    work: a.work,
                    ..AreaAutonomy::default()
                },
                conditions: BTreeMap::new(),
                deferrals: Vec::new(),
                writes: Vec::new(),
            };
            spec.areas.insert(
                a.code.clone(),
                AreaEntry {
                    area,
                    dictionary: BTreeMap::new(),
                    findings: None,
                },
            );
            if let Some(why) = a
                .work
                .and_then(|w| crate::auto::ceiling::work_refused(spec, None, Some(&a.code), w))
            {
                return Err(ChangeError::refused(why));
            }
            created = Some(format!("area {}", a.code));
            Ok(vec![Touch::Area(a.code.clone(), WriteAct::Created)])
        })?,
        NewCommand::Requirement(a) => tx.apply(&writer, |spec| {
            area_exists(spec, &a.area)?;
            let parent = current_of(spec, &a.parent)?;
            let first = FirstParent {
                pin: pin(spec, &parent.clone().into())?,
                parent,
            };
            let mut later = Vec::new();
            for s in &a.also {
                let (p, reason) = s
                    .split_once('=')
                    .ok_or_else(|| ChangeError::refused(NewRefusal::NotLater(s.clone())))?;
                let parent: ParentId = p.parse().map_err(ChangeError::refused)?;
                let parent = current_of(spec, &parent)?;
                let reason = reason
                    .parse()
                    .map_err(|_| ChangeError::refused(NewRefusal::LaterNoReason(parent.clone())))?;
                later.push(LaterParent {
                    pin: pin(spec, &parent.clone().into())?,
                    parent,
                    reason,
                });
            }
            let enforcers = a
                .enforcer
                .iter()
                .map(|e| enforcer(e))
                .collect::<Result<Vec<_>, _>>()?;
            let id: crate::model::id::RequirementId = AreaId::new(
                a.area.clone(),
                spec.next_number(crate::model::ItemKind::Requirement, Some(&a.area))?,
            );
            let req = Requirement {
                core: Core::proposed(a.title.clone(), today),
                statement: a.statement.clone(),
                parents: Parents { first, later },
                risk: a.risk,
                lock_in: a.lock_in,
                locked: None,
                enforcers,
                anchors: Default::default(),
                cites: citations(spec, &a.cites)?,
            };
            spec.requirements.insert(id.clone(), req);
            created = Some(id.to_string());
            made(spec, id.into(), context)
        })?,
        NewCommand::Decision(a) => tx.apply(&writer, |spec| {
            area_exists(spec, &a.area)?;
            let chosen = option_key(&a.chosen)?;
            let mut options = BTreeMap::new();
            if let Some(summary) = &a.summary {
                options.insert(chosen.clone(), ChoiceOption::summary(summary.clone()));
            }
            let mut rejected = BTreeMap::new();
            for r in &a.rejected {
                let parts: Vec<&str> = r.splitn(3, "::").collect();
                let [key, summary, because] = parts[..] else {
                    return Err(ChangeError::refused(NewRefusal::NotRejected(r.clone())));
                };
                let key = option_key(key)?;
                options.insert(key.clone(), ChoiceOption::summary(summary));
                rejected.insert(key, because.to_owned());
            }
            let answers = a
                .answers
                .as_ref()
                .map(|q| current_of(spec, q))
                .transpose()?;
            let on_behalf = match (&a.on_behalf_of, &a.on_behalf_grade, &a.on_behalf_why) {
                (Some(of), Some(grade), Some(why)) => Some(OnBehalf {
                    of: of.clone(),
                    grade: grade
                        .resolve(&config.review, ItemKind::Decision, today)
                        .map_err(ChangeError::refused)?,
                    why: why.clone(),
                }),
                (None, None, None) => None,
                _ => {
                    return Err(ChangeError::refused(NewRefusal::OnBehalfTogether));
                }
            };
            // A choice an agent took for an owner, handed over (`delegated`) or let by the setup
            // (`autonomous`), is listed by `stats on-behalf`, so it says whom it was for, how sure
            // the agent is, and why.
            let mode = writer.mode.clone().unwrap_or(Mode::Autonomous);
            if let Author::Agent { acting_for, .. } = &writer.author
                && mode.rung() == Some(Rung::Autonomous)
                && on_behalf.is_none()
            {
                return Err(ChangeError::refused(NewRefusal::NotChosen {
                    acting_for: acting_for.clone(),
                    mode,
                }));
            }
            let id: DecisionId = AreaId::new(
                a.area.clone(),
                spec.next_number(crate::model::ItemKind::Decision, Some(&a.area))?,
            );
            let d = Decision {
                core: Core::proposed(a.title.clone(), today),
                question: a.question.clone().unwrap_or_default(),
                options,
                ruling: a.ruling.clone(),
                chosen: Chosen {
                    key: chosen,
                    because: a.because.clone().unwrap_or_default(),
                },
                rejected,
                lock_in: a.lock_in,
                locked: None,
                grounds: citations(spec, &a.cites)?,
                // Set below, on both sides.
                answers: None,
                on_behalf,
            };
            spec.decisions.insert(id.clone(), d);
            created = Some(id.to_string());
            if let Some(file) = &options_file {
                write_options(spec, &id.clone().into(), file)?;
            }
            let mut touched = made(spec, id.clone().into(), context)?;
            if let Some(q) = &answers {
                // The question holds the answer too.
                super::link::answer(spec, &id, q)?;
                touched.push(Touch::Item(ItemId::Question(q.clone()), WriteAct::Linked));
            }
            Ok(touched)
        })?,
        NewCommand::NonGoal(a) => tx.apply(&writer, |spec| {
            let id: NonGoalId = SpecId::new(spec.next_number(ItemKind::NonGoal, None)?);
            spec.non_goals.insert(
                id,
                NonGoal {
                    core: Core::proposed(a.title.clone(), today),
                    statement: a.statement.clone(),
                    guards: a.guard.iter().cloned().map(Guard::new).collect(),
                    terms: BTreeMap::new(),
                },
            );
            created = Some(id.to_string());
            made(spec, id.into(), context)
        })?,
        NewCommand::Dimension(a) => tx.apply(&writer, |spec| {
            let id: DimensionId = SpecId::new(spec.next_number(ItemKind::Dimension, None)?);
            spec.dimensions.insert(
                id,
                Dimension {
                    core: Core::proposed(a.title.clone(), today),
                    kind: match a.kind {
                        DimensionKindArg::Load => DimensionKind::Load,
                        DimensionKindArg::Fault => DimensionKind::Fault,
                    },
                    meaning: a.meaning.clone(),
                    degrees: a.degrees.clone(),
                },
            );
            created = Some(id.to_string());
            made(spec, id.into(), context)
        })?,
        NewCommand::Question(a) => tx.apply(&writer, |spec| {
            area_exists(spec, &a.area)?;
            let mut options = BTreeMap::new();
            for o in &a.options {
                let (key, summary) = o
                    .split_once("::")
                    .ok_or_else(|| ChangeError::refused(NewRefusal::NotOption(o.clone())))?;
                options.insert(option_key(key)?, ChoiceOption::summary(summary));
            }
            let id: QuestionId = AreaId::new(
                a.area.clone(),
                spec.next_number(ItemKind::Question, Some(&a.area))?,
            );
            spec.questions.insert(
                id.clone(),
                Question {
                    core: Core::proposed(a.title.clone(), today),
                    question: a.question.clone(),
                    options,
                    answer: None,
                },
            );
            created = Some(id.to_string());
            if let Some(file) = &options_file {
                write_options(spec, &id.clone().into(), file)?;
            }
            made(spec, id.into(), context)
        })?,
        NewCommand::Assumption(a) => tx.apply(&writer, |spec| {
            area_exists(spec, &a.area)?;
            let id: AssumptionId = AreaId::new(
                a.area.clone(),
                spec.next_number(ItemKind::Assumption, Some(&a.area))?,
            );
            spec.assumptions.insert(
                id.clone(),
                Assumption {
                    core: Core::proposed(a.title.clone(), today),
                    statement: a.statement.clone(),
                    grade: a
                        .grade
                        .resolve(&config.review, ItemKind::Assumption, today)
                        .map_err(ChangeError::refused)?,
                    signpost: a.signpost.clone(),
                    verdict: Verdict::Open,
                },
            );
            created = Some(id.to_string());
            made(spec, id.into(), context)
        })?,
        NewCommand::Spike(a) => tx.apply(&writer, |spec| {
            area_exists(spec, &a.area)?;
            let ends = point(spec, &a.ends)?;
            let id: SpikeId = AreaId::new(
                a.area.clone(),
                spec.next_number(ItemKind::Spike, Some(&a.area))?,
            );
            spec.spikes.insert(
                id.clone(),
                Spike {
                    core: Core::proposed(a.title.clone(), today),
                    aim: a.aim.clone(),
                    ends,
                    report: None,
                },
            );
            created = Some(id.to_string());
            made(spec, id.into(), context)
        })?,
        NewCommand::Report(a) => {
            let reports_dir = match &a.area {
                Some(code) => dir.join(layout::area_path(code)).join("reports"),
                None => dir.join("reports"),
            };
            let content = report_content(&reports_dir, &a.file)?;
            tx.apply(&writer, |spec| {
                let id = match &a.area {
                    Some(code) => {
                        area_exists(spec, code)?;
                        ReportId::Area(AreaId::new(
                            code.clone(),
                            spec.next_number(ItemKind::Report, Some(code))?,
                        ))
                    }
                    None => ReportId::Spec(SpecId::new(spec.next_number(ItemKind::Report, None)?)),
                };
                spec.reports.insert(
                    id.clone(),
                    Report {
                        core: Core::proposed(a.title.clone(), today),
                        file: a.file.clone(),
                        grade: a
                            .grade
                            .resolve(&config.review, ItemKind::Report, today)
                            .map_err(ChangeError::refused)?,
                        content,
                    },
                );
                created = Some(id.to_string());
                made(spec, id.into(), context)
            })?
        }
        NewCommand::CheckIn(a) => tx.apply(&writer, |spec| {
            let covers = covered(spec, &a.covers)?;
            let id: CheckInId = SpecId::new(spec.next_number(ItemKind::CheckIn, None)?);
            // A check-in records a conversation that took place: it is in force from the start.
            let mut core = Core::proposed(a.title.clone(), today);
            core.status = Lifecycle::Active { since: today };
            spec.check_ins.insert(
                id,
                CheckIn {
                    core,
                    of: CheckInOf::Understanding(Understanding {
                        asked: a.asked.clone(),
                        answered: a.answered.clone(),
                        outcome: a.outcome.clone(),
                    }),
                    covers,
                },
            );
            created = Some(id.to_string());
            made(spec, id.into(), context)
        })?,
    };
    let written = changed.check(today)?.commit()?;
    super::super::output::print_notes(&written.notes)?;
    match env.run {
        Run::DryRun => stdout!("{}", written.diff)?,
        Run::Write => {
            if let Some(c) = created {
                stdoutln!("created {c}")?;
            }
            for f in written.files {
                stdoutln!("  wrote {}", f.display())?;
            }
        }
    }
    Ok(0)
}
