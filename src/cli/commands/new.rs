//! `new <kind>`: one subcommand per kind, each with only its own flags, all through the transaction.

use std::collections::{BTreeMap, BTreeSet};

use super::super::env::Run;
use super::super::{CliError, Env};
use crate::diag::Registry;
use crate::model::Spec;
use crate::model::grade::Grade;
use crate::model::history::{Mode, WriteAct};
use crate::model::id::{AreaCode, AreaId, DecisionId, GroupId, ItemId, QuestionId, SpecId};
use crate::model::kinds::{
    Chosen, Core, Decision, Enforcer, Group, LockIn, Need, OnBehalf, OptionKey, Rejected,
    Requirement, Risk,
};
use crate::model::link::{Citations, FirstParent, GroupLink, LaterParent, ParentId, Parents, Pin};
use crate::model::setup::Area;
use crate::model::spec::AreaEntry;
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
    /// A non-goal (not built yet).
    NonGoal(EmptyArgs),
    /// A dimension (not built yet).
    Dimension(EmptyArgs),
    /// A question (not built yet).
    Question(EmptyArgs),
    /// An assumption (not built yet).
    Assumption(EmptyArgs),
    /// A spike (not built yet).
    Spike(EmptyArgs),
    /// A report (not built yet).
    Report(EmptyArgs),
}

/// Arguments of a kind not built yet.
#[derive(Debug, clap::Args)]
pub struct EmptyArgs {}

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
    /// How sure the agent is the human would have chosen this: `GRADE@DATE`.
    #[arg(long, value_name = "GRADE", requires = "on_behalf_of")]
    pub on_behalf_grade: Option<Grade>,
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
                SpecId::new(spec.next_number(crate::model::ItemKind::Need, None));
            let mut serves = BTreeMap::new();
            for s in &a.serves {
                let (g, grade) = s.split_once('=').ok_or_else(|| {
                    usage(format!(
                        "`{s}`: write a served group as GROUP-NNN=GRADE@DATE"
                    ))
                })?;
                let group: GroupId = g.parse().map_err(|e| usage(format!("{e}")))?;
                let grade: Grade = grade.parse().map_err(|e| usage(format!("{e}")))?;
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
                },
            );
            created = Some(id.to_string());
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
        })?,
        NewCommand::Group(a) => tx.apply(&writer, |spec| {
            let id: GroupId = SpecId::new(spec.next_number(crate::model::ItemKind::Group, None));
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
            let first = FirstParent {
                parent: a.parent.clone(),
                pin: pin(spec, &a.parent.clone().into())?,
            };
            let mut later = Vec::new();
            for s in &a.also {
                let (p, reason) = s.split_once('=').ok_or_else(|| {
                    usage(format!("`{s}`: a later parent needs its reason: ID=REASON"))
                })?;
                let parent: ParentId = p.parse().map_err(|e| usage(format!("{e}")))?;
                if reason.trim().is_empty() {
                    return Err(usage(format!("the later parent {parent} needs a reason")));
                }
                later.push(LaterParent {
                    pin: pin(spec, &parent.clone().into())?,
                    parent,
                    reason: reason.to_owned(),
                });
            }
            let enforcers = a
                .enforcer
                .iter()
                .map(|e| enforcer(e))
                .collect::<Result<Vec<_>, _>>()?;
            let id: crate::model::id::RequirementId = AreaId::new(
                a.area.clone(),
                spec.next_number(crate::model::ItemKind::Requirement, Some(&a.area)),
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
            if let Some(q) = &a.answers {
                pin(spec, &ItemId::Question(q.clone()))?;
            }
            let on_behalf = match (&a.on_behalf_of, &a.on_behalf_grade, &a.on_behalf_why) {
                (Some(of), Some(grade), Some(why)) => Some(OnBehalf {
                    of: of.clone(),
                    grade: grade.clone(),
                    why: why.clone(),
                }),
                (None, None, None) => None,
                _ => {
                    return Err(usage(
                        "--on-behalf-of, --on-behalf-grade and --on-behalf-why go together".into(),
                    ));
                }
            };
            let id: DecisionId = AreaId::new(
                a.area.clone(),
                spec.next_number(crate::model::ItemKind::Decision, Some(&a.area)),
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
                answers: a.answers.clone(),
                on_behalf,
            };
            spec.decisions.insert(id.clone(), d);
            created = Some(id.to_string());
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
        })?,
        NewCommand::NonGoal(_) => return super::stubs::not_built("new non-goal"),
        NewCommand::Dimension(_) => return super::stubs::not_built("new dimension"),
        NewCommand::Question(_) => return super::stubs::not_built("new question"),
        NewCommand::Assumption(_) => return super::stubs::not_built("new assumption"),
        NewCommand::Spike(_) => return super::stubs::not_built("new spike"),
        NewCommand::Report(_) => return super::stubs::not_built("new report"),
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
