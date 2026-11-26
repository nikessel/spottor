//! `new <kind>`: one subcommand per kind, each with only its own flags, all through the transaction.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use jiff::civil::Date;

use super::super::env::Run;
use super::super::{CliError, Env};
use super::apply::{current, current_of};
use crate::diag::Registry;
use crate::model::ItemKind;
use crate::model::Spec;
use crate::model::history::{Author, Delegation, Mode, WriteAct};
use crate::model::id::{
    AreaCode, AreaId, AssumptionId, DecisionId, DimensionId, GroupId, ItemId, NonGoalId,
    QuestionId, ReportId, SpecId, SpikeId,
};
use crate::model::kinds::{
    Assumption, Chosen, Core, Decision, Dimension, DimensionKind, Enforcer, Group, LockIn, Need,
    NonGoal, OnBehalf, OptionKey, Question, QuestionOption, Rejected, Report, Requirement, Risk,
    Spike, Verdict,
};
use crate::model::link::{Citations, FirstParent, GroupLink, LaterParent, ParentId, Parents, Pin};
use crate::model::point::{Event, EventName, Point};
use crate::model::revision::Revision;
use crate::model::setup::Area;
use crate::model::spec::AreaEntry;
use crate::review::text::GradeText;
use crate::store::layout;
use crate::write::{ChangeError, Touch, Transaction};

/// The kinds `new` creates.
#[derive(Debug, clap::Subcommand)]
pub enum NewCommand {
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
    /// A paragraph of rationale.
    #[arg(long)]
    pub rationale: Vec<String>,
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
}

/// `new need`.
#[derive(Debug, clap::Args)]
pub struct NeedArgs {
    /// A short title.
    #[arg(long)]
    pub title: String,
    /// The statement.
    #[arg(long)]
    pub statement: String,
    /// A group served, with the link's grade: `GROUP-NNN=high/likely@2027-01-25`.
    #[arg(long, value_name = "GROUP=GRADE")]
    pub serves: Vec<String>,
    /// A paragraph of rationale.
    #[arg(long)]
    pub rationale: Vec<String>,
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
    /// How hard it is to undo.
    #[arg(long, value_enum)]
    pub lock_in: LockIn,
    /// An enforcer: `construction`, or `analysis:WHY`, `test:WHY`, `inspection:WHY` saying why a stronger class cannot.
    #[arg(long, value_name = "CLASS[:WHY]", required = true)]
    pub enforcer: Vec<String>,
    /// A decision, assumption or report it rests on.
    #[arg(long, value_name = "ID")]
    pub cites: Vec<ItemId>,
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
    /// The chosen option's key.
    #[arg(long, value_name = "KEY")]
    pub chosen: String,
    /// What the chosen option is.
    #[arg(long)]
    pub summary: String,
    /// Why it was chosen.
    #[arg(long)]
    pub because: String,
    /// A rejected option: `KEY::SUMMARY::BECAUSE`.
    #[arg(long, value_name = "KEY::SUMMARY::BECAUSE")]
    pub rejected: Vec<String>,
    /// How hard it is to undo.
    #[arg(long, value_enum)]
    pub lock_in: LockIn,
    /// A decision, assumption or report it rests on.
    #[arg(long, value_name = "ID")]
    pub cites: Vec<ItemId>,
    /// A paragraph of context.
    #[arg(long)]
    pub context: Vec<String>,
    /// The question it answers.
    #[arg(long, value_name = "ID")]
    pub answers: Option<QuestionId>,
    /// The human the agent decided for.
    #[arg(long, value_name = "NAME", requires_all = ["on_behalf_grade", "on_behalf_why"])]
    pub on_behalf_of: Option<String>,
    /// How sure the agent is the human would have chosen this: `GRADE@DATE` (with no point,
    /// the configuration's for the confidence).
    #[arg(long, value_name = "GRADE", requires = "on_behalf_of")]
    pub on_behalf_grade: Option<GradeText>,
    /// One sentence on why.
    #[arg(long, value_name = "TEXT", requires = "on_behalf_of")]
    pub on_behalf_why: Option<String>,
}

fn usage(msg: String) -> ChangeError {
    ChangeError::Refused(msg)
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
                return Err(usage(format!(
                    "{other} is a {}; an item cites decisions, assumptions and reports",
                    other.kind()
                )));
            }
        }
    }
    Ok(c)
}

/// A point a spike ends at: a date, or a named event the spec declares.
fn point(spec: &Spec, text: &str) -> Result<Point, ChangeError> {
    if let Some(name) = text.strip_prefix("event:") {
        let name = EventName::parse(name).map_err(|e| usage(e.to_string()))?;
        if !spec.file.events.contains_key(&name) {
            return Err(usage(format!(
                "the spec declares no event `{name}`; declare it in spec.json under `events` first"
            )));
        }
        return Ok(Point::Event(Event::Named { name }));
    }
    let date: Date = text.parse().map_err(|_| {
        usage(format!(
            "`{text}` is not a point: write a date YYYY-MM-DD or event:NAME"
        ))
    })?;
    Ok(Point::Date(date))
}

/// The hash of a report's markdown, which must already be in the reports directory.
fn report_content(reports_dir: &Path, file: &str) -> Result<Revision, CliError> {
    let plain = !file.is_empty()
        && file.ends_with(".md")
        && !file.contains(['/', '\\'])
        && !file.starts_with('.');
    if !plain {
        return Err(CliError::Usage(format!(
            "`{file}` is not a report file name: a plain name ending in .md, as `briefing-02.md`"
        )));
    }
    let path = reports_dir.join(file);
    let bytes = fs::read(&path).map_err(|e| {
        CliError::Usage(format!(
            "cannot read the report {}: {e}; write the markdown there first",
            path.display()
        ))
    })?;
    Ok(Revision::of_bytes(&bytes))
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
        why.ok_or_else(|| {
            usage(format!(
                "enforcer `{class}` needs why a stronger class cannot: `{class}:WHY`"
            ))
        })
    };
    match class {
        "construction" if why.is_none() => Ok(Enforcer::Construction),
        "construction" => Err(usage(
            "construction is the strongest class; it takes no why".into(),
        )),
        "analysis" => Ok(Enforcer::Analysis {
            why_not_stronger: need_why(why)?,
        }),
        "test" => Ok(Enforcer::Test {
            why_not_stronger: need_why(why)?,
        }),
        "inspection" => Ok(Enforcer::Inspection {
            why_not_stronger: need_why(why)?,
        }),
        _ => Err(usage(format!(
            "`{class}` is not an enforcer class: construction, analysis, test or inspection"
        ))),
    }
}

/// Run `new <kind>`.
pub fn run(env: &Env, cmd: NewCommand) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let registry = Registry::standard();
    let writer = env.writer(&repo)?;
    let today = env.today;
    let tx = Transaction::open(&repo, &dir, &config, &registry, env.run == Run::DryRun)?;
    let mut created: Option<String> = None;
    let changed = match cmd {
        NewCommand::Need(a) => tx.apply(&writer, |spec| {
            let id: crate::model::id::NeedId =
                SpecId::new(spec.next_number(crate::model::ItemKind::Need, None)?);
            let mut serves = BTreeMap::new();
            for s in &a.serves {
                let (g, grade) = s.split_once('=').ok_or_else(|| {
                    usage(format!(
                        "`{s}`: write a served group as GROUP-NNN=GRADE@DATE"
                    ))
                })?;
                let group: GroupId = g.parse().map_err(|e| usage(format!("{e}")))?;
                let group = current_of(spec, &group)?;
                let grade: GradeText = grade.parse().map_err(|e| usage(format!("{e}")))?;
                let grade = grade
                    .resolve(&config.review, ItemKind::Need, today)
                    .map_err(|e| usage(e.to_string()))?;
                let revision = pin(spec, &ItemId::Group(group))?.revision;
                serves.insert(group, GroupLink { revision, grade });
            }
            let mut core = Core::proposed(a.title.clone(), today);
            core.rationale = a.rationale.clone();
            spec.needs.insert(
                id,
                Need {
                    core,
                    statement: a.statement.clone(),
                    serves,
                    terms: BTreeMap::new(),
                },
            );
            created = Some(id.to_string());
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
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
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
        })?,
        NewCommand::Area(a) => tx.apply(&writer, |spec| {
            if spec.areas.contains_key(&a.code) {
                return Err(usage(format!("area {} already exists", a.code)));
            }
            let area = Area {
                name: a.name.clone(),
                purpose: a.purpose.clone(),
                may_depend_on: a.may_depend_on.iter().cloned().collect::<BTreeSet<_>>(),
                risk: a.risk,
                autonomy: Default::default(),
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
                let (p, reason) = s.split_once('=').ok_or_else(|| {
                    usage(format!("`{s}`: a later parent needs its reason: ID=REASON"))
                })?;
                let parent: ParentId = p.parse().map_err(|e| usage(format!("{e}")))?;
                let parent = current_of(spec, &parent)?;
                let reason = reason
                    .parse()
                    .map_err(|_| usage(format!("the later parent {parent} needs a reason")))?;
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
                enforcers,
                anchors: Default::default(),
                cites: citations(spec, &a.cites)?,
                code_mode: Mode::Unknown("not built yet".into()),
            };
            spec.requirements.insert(id.clone(), req);
            created = Some(id.to_string());
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
        })?,
        NewCommand::Decision(a) => tx.apply(&writer, |spec| {
            area_exists(spec, &a.area)?;
            let mut rejected = BTreeMap::new();
            for r in &a.rejected {
                let parts: Vec<&str> = r.splitn(3, "::").collect();
                let [key, summary, because] = parts[..] else {
                    return Err(usage(format!(
                        "`{r}`: write a rejected option as KEY::SUMMARY::BECAUSE"
                    )));
                };
                rejected.insert(
                    OptionKey(key.to_owned()),
                    Rejected {
                        summary: summary.to_owned(),
                        because: because.to_owned(),
                    },
                );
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
                        .map_err(|e| usage(e.to_string()))?,
                    why: why.clone(),
                }),
                (None, None, None) => None,
                _ => {
                    return Err(usage(
                        "--on-behalf-of, --on-behalf-grade and --on-behalf-why go together".into(),
                    ));
                }
            };
            // A choice a human handed to an agent is listed by `stats on-behalf`, so it says
            // whom it was for, how sure the agent is, and why.
            if let Author::Agent {
                acting_for,
                delegation: Delegation::Delegated,
                ..
            } = &writer.author
                && on_behalf.is_none()
            {
                return Err(usage(format!(
                    "{acting_for} delegated this decision: say how sure you are that they would \
                     choose it with --on-behalf-of {acting_for}, --on-behalf-grade and \
                     --on-behalf-why"
                )));
            }
            let id: DecisionId = AreaId::new(
                a.area.clone(),
                spec.next_number(crate::model::ItemKind::Decision, Some(&a.area))?,
            );
            let d = Decision {
                core: Core::proposed(a.title.clone(), today),
                ruling: a.ruling.clone(),
                chosen: Chosen {
                    key: OptionKey(a.chosen.clone()),
                    summary: a.summary.clone(),
                    because: a.because.clone(),
                },
                rejected,
                lock_in: a.lock_in,
                grounds: citations(spec, &a.cites)?,
                context: a.context.clone(),
                // Set below, on both sides.
                answers: None,
                on_behalf,
            };
            spec.decisions.insert(id.clone(), d);
            created = Some(id.to_string());
            let mut touched = vec![Touch::Item(id.clone().into(), WriteAct::Created)];
            if let Some(q) = &answers {
                // The question holds the answer too.
                super::link::answer(spec, &id, q)?;
                touched.push(Touch::Item(ItemId::Question(q.clone()), WriteAct::Linked));
            }
            Ok(touched)
        })?,
        NewCommand::NonGoal(a) => tx.apply(&writer, |spec| {
            let id: NonGoalId = SpecId::new(spec.next_number(ItemKind::NonGoal, None)?);
            let mut core = Core::proposed(a.title.clone(), today);
            core.rationale = a.rationale.clone();
            spec.non_goals.insert(
                id,
                NonGoal {
                    core,
                    statement: a.statement.clone(),
                    guards: a.guard.clone(),
                    terms: BTreeMap::new(),
                },
            );
            created = Some(id.to_string());
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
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
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
        })?,
        NewCommand::Question(a) => tx.apply(&writer, |spec| {
            area_exists(spec, &a.area)?;
            let mut options = BTreeMap::new();
            for o in &a.options {
                let (key, summary) = o
                    .split_once("::")
                    .ok_or_else(|| usage(format!("`{o}`: write an option as KEY::SUMMARY")))?;
                options.insert(
                    OptionKey(key.to_owned()),
                    QuestionOption {
                        summary: summary.to_owned(),
                    },
                );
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
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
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
                        .map_err(|e| usage(e.to_string()))?,
                    signpost: a.signpost.clone(),
                    verdict: Verdict::Open,
                },
            );
            created = Some(id.to_string());
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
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
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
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
                            .map_err(|e| usage(e.to_string()))?,
                        content,
                    },
                );
                created = Some(id.to_string());
                Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
            })?
        }
    };
    let written = changed.check(today)?.commit()?;
    super::super::output::print_notes(&written.notes);
    match env.run {
        Run::DryRun => print!("{}", written.diff),
        Run::Write => {
            if let Some(c) = created {
                println!("created {c}");
            }
            for f in written.files {
                println!("  wrote {}", f.display());
            }
        }
    }
    Ok(0)
}
