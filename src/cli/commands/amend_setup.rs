//! `amend area <CODE>` and `amend spec`: change the settings of an area or of the spec, each a
//! write recorded on the area or on the spec's setup. Raising a ceiling or a working mode, or
//! lowering a risk, loosens a limit on the agent: the transaction refuses it without `--loosen`.
//! A working mode set above the ceiling in force where it is set is refused; lowering a ceiling
//! never is, since the ceiling caps the working mode.

use super::super::{CliError, Env};
use super::apply::{Done, refuse, transact};
use crate::auto::ceiling::work_refused;
use crate::model::history::{Rung, WorkMode, WriteAct};
use crate::model::id::AreaCode;
use crate::model::kinds::Risk;
use crate::model::setup::{ContextSetup, Criticality, Layer};
use crate::model::{ItemKind, Spec};
use crate::write::{ChangeError, Touch};

/// A kind of item as `--kind` names it: `decision`, `non-goal` (or `non_goal`).
fn kind_of(s: &str) -> Result<ItemKind, String> {
    ItemKind::ALL
        .into_iter()
        .find(|k| k.name() == s || k.name().replace('-', "_") == s)
        .ok_or_else(|| {
            let names: Vec<&str> = ItemKind::ALL.iter().map(|k| k.name()).collect();
            format!("`{s}` is no kind of item; give one of {}", names.join(", "))
        })
}

/// Where a ceiling or a working mode goes, and the new values.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct LimitArgs {
    /// Set the ceiling or working mode of one kind of item (`decision`, `non-goal`, ...) rather
    /// than of the whole.
    #[arg(long, value_name = "KIND", value_parser = kind_of, conflicts_with = "context")]
    pub kind: Option<ItemKind>,
    /// Set the ceiling of writes of context rather than of the whole (context takes no working
    /// mode).
    #[arg(long)]
    pub context: bool,
    /// The highest rung a write may take: facts_only, options, recommend or autonomous. Raising
    /// it loosens a limit on the agent.
    #[arg(long, value_name = "RUNG", conflicts_with = "unset_ceiling")]
    pub ceiling: Option<Rung>,
    /// Remove the ceiling of this layer, so the layers around it hold; loosens a limit.
    #[arg(long)]
    pub unset_ceiling: bool,
    /// How the agent works below the ceiling: facts_only, options:owner_first,
    /// options:agent_first, recommend:owner_first, recommend:agent_first or autonomous.
    /// Raising it loosens a limit on the agent.
    #[arg(long, value_name = "WORK", conflicts_with = "unset_work")]
    pub work: Option<WorkMode>,
    /// Remove the working mode of this layer, so the layers around it hold.
    #[arg(long)]
    pub unset_work: bool,
}

impl LimitArgs {
    fn any(&self) -> bool {
        self.ceiling.is_some() || self.unset_ceiling || self.work.is_some() || self.unset_work
    }

    fn scoped(&self) -> bool {
        self.kind.is_some() || self.context
    }

    /// The new ceiling of an optional layer: `Some(new)` when the flags change it.
    fn ceiling(&self) -> Option<Option<Rung>> {
        match (self.ceiling, self.unset_ceiling) {
            (Some(r), _) => Some(Some(r)),
            (None, true) => Some(None),
            (None, false) => None,
        }
    }

    /// The new working mode of an optional layer: `Some(new)` when the flags change it.
    fn work(&self) -> Option<Option<WorkMode>> {
        match (self.work, self.unset_work) {
            (Some(w), _) => Some(Some(w)),
            (None, true) => Some(None),
            (None, false) => None,
        }
    }

    /// Refuse what the flags cannot mean, before anything changes.
    fn check(&self) -> Result<(), ChangeError> {
        if self.scoped() && !self.any() {
            return Err(refuse(
                "--kind and --context say where a limit goes: give --ceiling, --unset-ceiling, --work or --unset-work",
            ));
        }
        if self.context && self.work().is_some() {
            return Err(refuse(
                "writes of context take a ceiling only, no working mode",
            ));
        }
        Ok(())
    }

    /// Apply the ceiling and working mode to a layer of a kind (dropped once it sets nothing).
    fn apply_kind(&self, kinds: &mut std::collections::BTreeMap<ItemKind, Layer>, kind: ItemKind) {
        let layer = kinds.entry(kind).or_default();
        if let Some(c) = self.ceiling() {
            layer.ceiling = c;
        }
        if let Some(w) = self.work() {
            layer.work = w;
        }
        if layer.ceiling.is_none() && layer.work.is_none() {
            kinds.remove(&kind);
        }
    }

    fn apply_context(&self, context: &mut ContextSetup) {
        if let Some(c) = self.ceiling() {
            context.ceiling = c;
        }
    }

    /// Refuse a working mode set above the ceiling in force where it is set, once the change is
    /// made.
    fn check_work(&self, spec: &Spec, area: Option<&AreaCode>) -> Result<(), ChangeError> {
        match self
            .work
            .and_then(|w| work_refused(spec, self.kind, area, w))
        {
            Some(why) => Err(refuse(why)),
            None => Ok(()),
        }
    }
}

/// Arguments of `amend area`.
#[derive(Debug, clap::Args)]
pub struct AmendAreaArgs {
    /// The area.
    pub code: AreaCode,
    /// A new name.
    #[arg(long)]
    pub name: Option<String>,
    /// A new purpose: what it holds.
    #[arg(long)]
    pub purpose: Option<String>,
    /// A new risk, relative to the spec. Lowering it loosens a limit on the agent.
    #[arg(long, value_enum)]
    pub risk: Option<Risk>,
    /// An area its items may cite, added to those it may already.
    #[arg(long, value_name = "CODE")]
    pub may_depend_on: Vec<AreaCode>,
    /// Its ceilings and working modes.
    #[command(flatten)]
    pub limits: LimitArgs,
}

/// Arguments of `amend spec`.
#[derive(Debug, clap::Args)]
pub struct AmendSpecArgs {
    /// A new title.
    #[arg(long)]
    pub title: Option<String>,
    /// A new name of the product, the subject of its statements.
    #[arg(long)]
    pub product: Option<String>,
    /// What a failure of the product costs its users, as a level.
    #[arg(long, value_enum, value_name = "LEVEL")]
    pub criticality: Option<Risk>,
    /// What a failure costs, in one sentence (with --criticality, or alone to reword it).
    #[arg(long, value_name = "TEXT")]
    pub cost: Option<String>,
    /// Its ceilings and working modes.
    #[command(flatten)]
    pub limits: LimitArgs,
}

/// Run `amend area`.
pub fn run_area(env: &Env, a: &AmendAreaArgs) -> Result<u8, CliError> {
    transact(env, |spec| amend_area(spec, a))
}

/// Run `amend spec`.
pub fn run_spec(env: &Env, a: &AmendSpecArgs) -> Result<u8, CliError> {
    transact(env, |spec| amend_spec(spec, a))
}

fn amend_area(spec: &mut Spec, a: &AmendAreaArgs) -> Result<Done, ChangeError> {
    a.limits.check()?;
    for code in &a.may_depend_on {
        if !spec.areas.contains_key(code) {
            return Err(refuse(format!("area {code} does not exist")));
        }
    }
    let entry = spec
        .areas
        .get_mut(&a.code)
        .ok_or_else(|| ChangeError::NoSuchArea {
            code: a.code.clone(),
            help: format!(
                "add it with `spottor new area {} --name NAME --purpose TEXT --risk RISK`",
                a.code
            ),
        })?;
    let before = entry.area.clone();
    let area = &mut entry.area;
    if let Some(n) = &a.name {
        area.name = n.clone();
    }
    if let Some(p) = &a.purpose {
        area.purpose = p.clone();
    }
    if let Some(r) = a.risk {
        area.risk = r;
    }
    area.may_depend_on.extend(a.may_depend_on.iter().cloned());
    let l = &a.limits;
    match (l.kind, l.context) {
        (Some(k), _) => l.apply_kind(&mut area.autonomy.kinds, k),
        (None, true) => l.apply_context(&mut area.autonomy.context),
        (None, false) => {
            if let Some(c) = l.ceiling() {
                area.autonomy.ceiling = c;
            }
            if let Some(w) = l.work() {
                area.autonomy.work = w;
            }
        }
    }
    if *area == before {
        return Err(refuse(format!(
            "this changes nothing in area {}; name what to change",
            a.code
        )));
    }
    l.check_work(spec, Some(&a.code))?;
    Ok(Done {
        touched: vec![Touch::Area(a.code.clone(), WriteAct::Setup)],
        said: format!("amended area {}", a.code),
    })
}

fn amend_spec(spec: &mut Spec, a: &AmendSpecArgs) -> Result<Done, ChangeError> {
    a.limits.check()?;
    let file = &mut spec.file;
    let before = file.clone();
    if let Some(t) = &a.title {
        file.title = t.clone();
    }
    if let Some(p) = &a.product {
        file.subjects.product = p.clone();
    }
    match (a.criticality, &a.cost, &mut file.criticality) {
        (None, None, _) => {}
        (Some(level), Some(cost), c) => {
            *c = Some(Criticality {
                level,
                cost: cost.clone(),
            });
        }
        (Some(level), None, Some(c)) => c.level = level,
        (None, Some(cost), Some(c)) => c.cost = cost.clone(),
        (_, _, None) => {
            return Err(refuse(
                "the spec states no criticality yet: give --criticality LEVEL and --cost TEXT together",
            ));
        }
    }
    let l = &a.limits;
    let setup = &mut file.autonomy;
    match (l.kind, l.context) {
        (Some(k), _) => l.apply_kind(&mut setup.kinds, k),
        (None, true) => l.apply_context(&mut setup.context),
        (None, false) => {
            if l.unset_ceiling || l.unset_work {
                return Err(refuse(
                    "the spec always holds a ceiling and a working mode: set another with --ceiling or --work",
                ));
            }
            if let Some(c) = l.ceiling {
                setup.ceiling = c;
            }
            if let Some(w) = l.work {
                setup.work = w;
            }
        }
    }
    if *file == before {
        return Err(refuse(
            "this changes nothing in the spec's settings; name what to change",
        ));
    }
    l.check_work(spec, None)?;
    Ok(Done {
        touched: vec![Touch::Setup(WriteAct::Setup)],
        said: "amended the spec".to_owned(),
    })
}
