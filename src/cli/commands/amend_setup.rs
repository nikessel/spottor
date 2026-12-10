//! `amend area <CODE>` and `amend spec`: change the settings of an area or of the spec, each a
//! write recorded on the area or on the spec's setup. Raising a ceiling or a working mode, or
//! lowering a risk, loosens a limit on the agent: the transaction refuses it without `--loosen`.
//! A working mode set above the ceiling in force where it is set is refused; lowering a ceiling
//! never is, since the ceiling caps the working mode. `amend spec --policy LEVEL` sets the risk
//! policy of a level; easing one, or dropping it, loosens a limit too. `amend spec --checkins-...`
//! sets the check-ins: turning them off, dropping an area, waiting longer or doing less when due
//! loosens a limit as well.

use super::super::{CliError, Env};
use super::apply::{Done, transact};
use crate::auto::ceiling::work_refused;
use crate::model::checkins::{Checkins, DueDoes};
use crate::model::grade::Confidence;
use crate::model::history::{Rung, WorkMode, WriteAct};
use crate::model::id::AreaCode;
use crate::model::kinds::Risk;
use crate::model::policy::{LintKey, LintKeyError, Policy, Raised, RaisedError, ReleaseReviewer};
use crate::model::setup::{ContextSetup, Criticality, Layer, SpecFile, Wait};
use crate::model::{ItemKind, Spec};
use crate::write::{ChangeError, Touch};

/// A kind of item as `--kind` names it: `decision`, `non-goal` (or `non_goal`).
fn kind_of(s: &str) -> Result<ItemKind, SetupArgError> {
    ItemKind::ALL
        .into_iter()
        .find(|k| k.name() == s || k.name().replace('-', "_") == s)
        .ok_or_else(|| SetupArgError::NoKind(s.to_owned()))
}

/// Why a value of `amend area` or `amend spec` does not parse.
#[derive(Debug, thiserror::Error)]
pub(crate) enum SetupArgError {
    /// A name that is no kind of item.
    #[error(
        "`{0}` is no kind of item; give one of {names}",
        names = ItemKind::ALL.iter().map(|k| k.name()).collect::<Vec<_>>().join(", ")
    )]
    NoKind(String),
    /// A name that is no confidence.
    #[error("`{0}` is no confidence; give very_low, low, medium, high or very_high")]
    NoConfidence(String),
    /// `--lint` with no `=`.
    #[error("`{0}` is not KEY=LEVEL, as `requirement-not-built=deny`")]
    NotKeyLevel(String),
    /// The key of `--lint` names no diagnostic.
    #[error(transparent)]
    Key(#[from] LintKeyError),
    /// The level of `--lint` is no level a policy raises to.
    #[error(transparent)]
    Level(#[from] RaisedError),
}

/// Why a change to the setup is refused.
#[derive(Debug, thiserror::Error)]
pub(crate) enum SetupRefusal {
    /// `--kind` or `--context` with no limit.
    #[error(
        "--kind and --context say where a limit goes: give --ceiling, --unset-ceiling, --work or --unset-work"
    )]
    NoLimit,
    /// A working mode for context.
    #[error("writes of context take a ceiling only, no working mode")]
    ContextWork,
    /// `--drop-policy` for a risk with no policy.
    #[error("the spec sets no policy for risk {risk}", risk = crate::view::text::risk(*.0))]
    NoPolicy(Risk),
    /// A policy's working mode above the ceiling in force for it.
    #[error(
        "the working mode {work} is above the ceiling {rung} in force for the policy of risk {risk}, so no write could take it; name a working mode at or below the ceiling",
        rung = .ceiling.as_str(),
        risk = crate::view::text::risk(*.level)
    )]
    PolicyWork {
        /// The policy's working mode.
        work: WorkMode,
        /// The ceiling in force for the policy.
        ceiling: Rung,
        /// The risk of the policy.
        level: Risk,
    },
    /// `--checkins-off` with check-ins off.
    #[error("check-ins are off already")]
    CheckinsOff,
    /// An area that does not exist.
    #[error("area {0} does not exist")]
    NoArea(AreaCode),
    /// A check-in setting with check-ins off.
    #[error("check-ins are off: turn them on with --checkins-due-after N")]
    CheckinsOffSet,
    /// `--checkins-drop-area` for an area not named.
    #[error("check-ins do not name area {0}")]
    NotNamed(AreaCode),
    /// An amendment of an area that changes nothing.
    #[error("this changes nothing in area {0}; name what to change")]
    AreaUnchanged(AreaCode),
    /// `--cost` or `--criticality` alone, with no criticality held.
    #[error(
        "the spec states no criticality yet: give --criticality LEVEL and --cost TEXT together"
    )]
    NoCriticality,
    /// An unset of the spec's own ceiling or working mode.
    #[error(
        "the spec always holds a ceiling and a working mode: set another with --ceiling or --work"
    )]
    UnsetSpec,
    /// An amendment of the spec that changes nothing.
    #[error("this changes nothing in the spec's settings; name what to change")]
    SpecUnchanged,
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
            return Err(ChangeError::refused(SetupRefusal::NoLimit));
        }
        if self.context && self.work().is_some() {
            return Err(ChangeError::refused(SetupRefusal::ContextWork));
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
            Some(why) => Err(ChangeError::refused(why)),
            None => Ok(()),
        }
    }
}

/// A confidence as `--grounds` names it: very_low, low, medium, high or very_high.
fn confidence_of(s: &str) -> Result<Confidence, SetupArgError> {
    Confidence::parse(s).ok_or_else(|| SetupArgError::NoConfidence(s.to_owned()))
}

/// A diagnostic and the level a policy raises it to, as `--lint KEY=LEVEL` names them.
fn lint_of(s: &str) -> Result<(LintKey, Raised), SetupArgError> {
    let (key, level) = s
        .split_once('=')
        .ok_or_else(|| SetupArgError::NotKeyLevel(s.to_owned()))?;
    Ok((key.parse::<LintKey>()?, level.parse::<Raised>()?))
}

/// A field of a risk policy that `--unset` removes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum PolicyField {
    /// The least confidence of the grounds of a decision.
    Grounds,
    /// That the owner takes every decision.
    OwnerDecides,
    /// That a decision holds every level of its context.
    FullContext,
    /// That check-ins cover the level.
    Checkins,
    /// The interval of review.
    ReviewEvery,
    /// Who answers the review a release starts.
    ReleaseReview,
}

/// The risk policy of a level, set with `amend spec --policy LEVEL`.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct PolicyArgs {
    /// Set the policy of a level of risk (low, medium, high or critical): with it, --ceiling,
    /// --work, --unset-ceiling and --unset-work apply to the policy, beside the flags below. A
    /// level with no policy changes nothing.
    #[arg(long, value_name = "LEVEL", value_enum, conflicts_with_all = ["kind", "context", "drop_policy"])]
    pub policy: Option<Risk>,
    /// Raise a diagnostic, named by code, name or group, to warn or deny at this level:
    /// `KEY=LEVEL`, as `requirement-not-built=deny`. A policy never lowers a level.
    #[arg(long, value_name = "KEY=LEVEL", value_parser = lint_of, requires = "policy")]
    pub lint: Vec<(LintKey, Raised)>,
    /// Remove the raise of a diagnostic from the policy; loosens a limit.
    #[arg(long, value_name = "KEY", requires = "policy")]
    pub unset_lint: Vec<LintKey>,
    /// The least confidence of an assumption or a report a decision at this level may rest on.
    #[arg(long, value_name = "CONFIDENCE", value_parser = confidence_of, requires = "policy")]
    pub grounds: Option<Confidence>,
    /// The owner takes every decision at this level: none may be taken on their behalf.
    #[arg(long, requires = "policy")]
    pub owner_decides: bool,
    /// A decision at this level needs every level of its context.
    #[arg(long, requires = "policy")]
    pub full_context: bool,
    /// Check-ins cover the items at this level.
    #[arg(long, requires = "policy")]
    pub checkins: bool,
    /// How long an item at this level may go without a review, as `8w` or `30d`.
    #[arg(long, value_name = "WAIT", requires = "policy")]
    pub review_every: Option<Wait>,
    /// Who answers the review a release starts of the items at this level: `owner` (the owner
    /// answers), `agent` (anyone may) or `none` (no review asks about them).
    #[arg(long, value_name = "WHO", value_enum, requires = "policy")]
    pub release_review: Option<ReleaseReviewer>,
    /// Remove a field of the policy: grounds, owner-decides, full-context, checkins,
    /// review-every or release-review; loosens a limit.
    #[arg(long, value_name = "FIELD", value_enum, requires = "policy")]
    pub unset: Vec<PolicyField>,
    /// Drop the policy of a level of risk, so the level changes nothing; loosens every limit it set.
    #[arg(long, value_name = "LEVEL", value_enum)]
    pub drop_policy: Option<Risk>,
}

impl PolicyArgs {
    /// Apply the flags to the policies of the spec, with the ceiling and working mode `limits`
    /// names; a policy that ends up asking nothing is dropped.
    fn apply(&self, file: &mut SpecFile, limits: &LimitArgs) -> Result<(), ChangeError> {
        if let Some(level) = self.drop_policy {
            if file.policies.remove(&level).is_none() {
                return Err(ChangeError::refused(SetupRefusal::NoPolicy(level)));
            }
            return Ok(());
        }
        let Some(level) = self.policy else {
            return Ok(());
        };
        let p = file.policies.entry(level).or_default();
        if let Some(c) = limits.ceiling() {
            p.ceiling = c;
        }
        if let Some(w) = limits.work() {
            p.work = w;
        }
        for (key, raised) in &self.lint {
            p.lints.insert(*key, *raised);
        }
        for key in &self.unset_lint {
            p.lints.remove(key);
        }
        if let Some(g) = self.grounds {
            p.evidence.grounds = Some(g);
        }
        p.evidence.owner_decides |= self.owner_decides;
        p.evidence.full_context |= self.full_context;
        p.checkins |= self.checkins;
        if let Some(w) = self.review_every {
            p.review_every = Some(w);
        }
        if let Some(r) = self.release_review {
            p.release_review = Some(r);
        }
        for field in &self.unset {
            match field {
                PolicyField::Grounds => p.evidence.grounds = None,
                PolicyField::OwnerDecides => p.evidence.owner_decides = false,
                PolicyField::FullContext => p.evidence.full_context = false,
                PolicyField::Checkins => p.checkins = false,
                PolicyField::ReviewEvery => p.review_every = None,
                PolicyField::ReleaseReview => p.release_review = None,
            }
        }
        if let Some(why) = work_above_policy(file.autonomy.ceiling, level, p) {
            return Err(ChangeError::refused(why));
        }
        if p.is_empty() {
            file.policies.remove(&level);
        }
        Ok(())
    }
}

/// The check-ins of the spec, set with `amend spec --checkins-...`.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct CheckinsArgs {
    /// Name an area that check-ins cover (beside the areas of a risk whose policy asks for them).
    #[arg(long, value_name = "CODE")]
    pub checkins_area: Vec<AreaCode>,
    /// Stop naming an area as covered; loosens a limit.
    #[arg(long, value_name = "CODE")]
    pub checkins_drop_area: Vec<AreaCode>,
    /// An area is due a check-in once this many of its live items are covered by none at their
    /// revision; turns check-ins on, where they are off.
    #[arg(long, value_name = "N")]
    pub checkins_due_after: Option<std::num::NonZeroU32>,
    /// What due does: nothing (the views show it), note (the default) or warning.
    #[arg(long, value_name = "DOES", value_enum)]
    pub checkins_due: Option<DueDoes>,
    /// Turn check-ins off; loosens a limit.
    #[arg(long, conflicts_with_all = ["checkins_area", "checkins_drop_area", "checkins_due_after", "checkins_due"])]
    pub checkins_off: bool,
}

impl CheckinsArgs {
    /// Apply the flags to the check-ins of the spec.
    fn apply(&self, spec: &mut Spec) -> Result<(), ChangeError> {
        let file = &mut spec.file;
        if self.checkins_off {
            if file.checkins.take().is_none() {
                return Err(ChangeError::refused(SetupRefusal::CheckinsOff));
            }
            return Ok(());
        }
        let named = !self.checkins_area.is_empty() || !self.checkins_drop_area.is_empty();
        if !named && self.checkins_due_after.is_none() && self.checkins_due.is_none() {
            return Ok(());
        }
        for code in &self.checkins_area {
            if !spec.areas.contains_key(code) {
                return Err(ChangeError::refused(SetupRefusal::NoArea(code.clone())));
            }
        }
        let set = match (file.checkins.take(), self.checkins_due_after) {
            (Some(set), _) => set,
            (None, Some(due_after)) => Checkins {
                areas: std::collections::BTreeSet::new(),
                due_after,
                due: DueDoes::default(),
            },
            (None, None) => {
                return Err(ChangeError::refused(SetupRefusal::CheckinsOffSet));
            }
        };
        let set = file.checkins.insert(set);
        set.areas.extend(self.checkins_area.iter().cloned());
        for code in &self.checkins_drop_area {
            if !set.areas.remove(code) {
                return Err(ChangeError::refused(SetupRefusal::NotNamed(code.clone())));
            }
        }
        if let Some(n) = self.checkins_due_after {
            set.due_after = n;
        }
        if let Some(d) = self.checkins_due {
            set.due = d;
        }
        Ok(())
    }
}

/// Why a policy may not hold its working mode, if it may not: it is above the policy's ceiling,
/// or the spec's, so no write could take it.
fn work_above_policy(spec_ceiling: Rung, level: Risk, p: &Policy) -> Option<SetupRefusal> {
    let work = p.work?;
    let ceiling = p.ceiling.unwrap_or(spec_ceiling).min(spec_ceiling);
    (work.rung() > ceiling).then_some(SetupRefusal::PolicyWork {
        work,
        ceiling,
        level,
    })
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
    /// Its risk policies.
    #[command(flatten)]
    pub policy: PolicyArgs,
    /// Its check-ins.
    #[command(flatten)]
    pub checkins: CheckinsArgs,
}

/// Run `amend area`.
///
/// # Errors
///
/// Fails as `apply::transact` does, with `ChangeError::NoSuchArea` when the area does not exist,
/// and with `ChangeError::Refused` when the limits named do not fit together, an area it may
/// depend on does not exist, or the amendment changes nothing.
pub fn run_area(env: &Env, a: &AmendAreaArgs) -> Result<u8, CliError> {
    transact(env, |spec| amend_area(spec, a))
}

/// Run `amend spec`.
///
/// # Errors
///
/// Fails as `apply::transact` does, and with `ChangeError::Refused` when the limits, policies or
/// check-ins named do not fit the spec (a criticality without a cost to start from, a ceiling or
/// working mode unset, check-ins of an area that does not exist), or the amendment changes nothing.
pub fn run_spec(env: &Env, a: &AmendSpecArgs) -> Result<u8, CliError> {
    transact(env, |spec| amend_spec(spec, a))
}

fn amend_area(spec: &mut Spec, a: &AmendAreaArgs) -> Result<Done, ChangeError> {
    a.limits.check()?;
    for code in &a.may_depend_on {
        if !spec.areas.contains_key(code) {
            return Err(ChangeError::refused(SetupRefusal::NoArea(code.clone())));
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
        return Err(ChangeError::refused(SetupRefusal::AreaUnchanged(
            a.code.clone(),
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
            return Err(ChangeError::refused(SetupRefusal::NoCriticality));
        }
    }
    let l = &a.limits;
    let to_policy = a.policy.policy.is_some();
    a.policy.apply(file, l)?;
    a.checkins.apply(spec)?;
    let file = &mut spec.file;
    let setup = &mut file.autonomy;
    match (l.kind, l.context) {
        _ if to_policy => {}
        (Some(k), _) => l.apply_kind(&mut setup.kinds, k),
        (None, true) => l.apply_context(&mut setup.context),
        (None, false) => {
            if l.unset_ceiling || l.unset_work {
                return Err(ChangeError::refused(SetupRefusal::UnsetSpec));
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
        return Err(ChangeError::refused(SetupRefusal::SpecUnchanged));
    }
    if !to_policy {
        l.check_work(spec, None)?;
    }
    Ok(Done {
        touched: vec![Touch::Setup(WriteAct::Setup)],
        said: "amended the spec".to_owned(),
    })
}
