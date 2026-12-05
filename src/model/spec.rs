//! A whole spec in memory: its setup, its items by kind, its areas and what has retired.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use super::ItemKind;
use super::activity::Activity;
use super::dictionary::Dictionary;
use super::grade::Assessment;
use super::id::{
    AreaCode, AssumptionId, CheckInId, DecisionId, DimensionId, GroupId, IdError, ItemId, NeedId,
    NonGoalId, Number, QuestionId, ReportId, RequirementId, SpikeId,
};
use super::kinds::{
    Assumption, CheckIn, CodeRecords, Core, Decision, Dimension, Group, Item, Need, NonGoal,
    Question, Report, Requirement, Role, Selector, Spike,
};
use super::lifecycle::{Lifecycle, RetireCause};
use super::revision::Revision;
use super::setup::{Area, SpecFile};

/// An area with the files beside its `area.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaEntry {
    /// `area.json`.
    pub area: Area,
    /// The area's own terms.
    pub dictionary: Dictionary,
    /// Its loose findings (markdown, no ids).
    pub findings: Option<String>,
}

/// What became of an id that no longer names an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fate {
    /// The item moved to this id.
    MovedTo(ItemId),
    /// The item was erased; the id is never given again.
    Erased,
}

/// A tombstone: an id kept so it leads somewhere and is never given out again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tombstone {
    /// Since when.
    pub since: Date,
    /// What became of it.
    pub fate: Fate,
}

/// Where an id leads now, following the moves recorded in tombstones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// An item holds the id itself (live or retired).
    Held(ItemId),
    /// The item moved, perhaps more than once; it holds this id now.
    Moved(ItemId),
    /// The item (at this id, reached through any moves) was erased.
    Erased(ItemId),
    /// The id was never given, or a move leads to an id that names nothing.
    Nowhere,
}

/// A whole spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    /// `spec.json`.
    pub file: SpecFile,
    /// Spec-wide terms.
    pub dictionary: Dictionary,
    /// Spec-wide findings.
    pub findings: Option<String>,
    /// Needs.
    pub needs: BTreeMap<NeedId, Need>,
    /// Non-goals.
    pub non_goals: BTreeMap<NonGoalId, NonGoal>,
    /// User groups.
    pub groups: BTreeMap<GroupId, Group>,
    /// Dimensions.
    pub dimensions: BTreeMap<DimensionId, Dimension>,
    /// Reports, spec-wide and per area.
    pub reports: BTreeMap<ReportId, Report>,
    /// Areas by code.
    pub areas: BTreeMap<AreaCode, AreaEntry>,
    /// Requirements.
    pub requirements: BTreeMap<RequirementId, Requirement>,
    /// Decisions.
    pub decisions: BTreeMap<DecisionId, Decision>,
    /// Questions.
    pub questions: BTreeMap<QuestionId, Question>,
    /// Assumptions.
    pub assumptions: BTreeMap<AssumptionId, Assumption>,
    /// Spikes.
    pub spikes: BTreeMap<SpikeId, Spike>,
    /// Check-ins.
    pub check_ins: BTreeMap<CheckInId, CheckIn>,
    /// The records of anchored code, by selector (`code.json`).
    pub code: CodeRecords,
    /// Ids that no longer name an item.
    pub tombstones: BTreeMap<ItemId, Tombstone>,
    /// Ids whose file exists but could not be read; never given out again while it exists.
    pub unreadable: BTreeSet<ItemId>,
    /// Kinds whose retired file exists but could not be read: the numbers already given to them
    /// are unknown, so none is given out until the file reads.
    pub unreadable_retired: BTreeSet<ItemKind>,
    /// The hash of each live report's markdown as it reads on disk, set on load (a report whose
    /// markdown does not read has none). A review takes it as the report's content.
    pub report_markdown: BTreeMap<ReportId, Revision>,
    /// The activity log (`activity.log`), written only by the activity commands.
    pub activity: Activity,
}

/// The numbers given to a kind are not all known: its retired file does not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "the file of retired {kind}s does not read, so the numbers already given are unknown; fix it by hand first (`spottor check` names it)"
)]
pub struct NumbersUnknown {
    /// The kind.
    pub kind: ItemKind,
}

/// A borrowed item of any kind.
#[derive(Debug, Clone, Copy)]
pub enum ItemRef<'a> {
    /// A need.
    Need(&'a Need),
    /// A non-goal.
    NonGoal(&'a NonGoal),
    /// A group.
    Group(&'a Group),
    /// A dimension.
    Dimension(&'a Dimension),
    /// A report.
    Report(&'a Report),
    /// A requirement.
    Requirement(&'a Requirement),
    /// A decision.
    Decision(&'a Decision),
    /// A question.
    Question(&'a Question),
    /// An assumption.
    Assumption(&'a Assumption),
    /// A spike.
    Spike(&'a Spike),
    /// A check-in.
    CheckIn(&'a CheckIn),
}

impl<'a> ItemRef<'a> {
    fn item(self) -> &'a dyn Item {
        match self {
            ItemRef::Need(i) => i,
            ItemRef::NonGoal(i) => i,
            ItemRef::Group(i) => i,
            ItemRef::Dimension(i) => i,
            ItemRef::Report(i) => i,
            ItemRef::Requirement(i) => i,
            ItemRef::Decision(i) => i,
            ItemRef::Question(i) => i,
            ItemRef::Assumption(i) => i,
            ItemRef::Spike(i) => i,
            ItemRef::CheckIn(i) => i,
        }
    }

    /// Shared parts.
    pub fn core(self) -> &'a Core {
        self.item().core()
    }

    /// The revision.
    pub fn revision(self) -> Revision {
        self.item().revision()
    }

    /// The grade, for graded kinds.
    pub fn assessment(self) -> Option<Assessment> {
        self.item().assessment()
    }

    /// Outgoing links with their pinned revisions.
    pub fn links(self) -> Vec<(ItemId, Revision)> {
        self.item().links()
    }

    /// Every item this one names anywhere: its links, the items its own fields name, the item
    /// that superseded it, and the items it records weak grounds on.
    pub fn refs(self) -> Vec<ItemId> {
        let core = self.core();
        let mut out: Vec<ItemId> = self.links().into_iter().map(|(t, _)| t).collect();
        out.extend(self.item().unpinned());
        if let Lifecycle::Retired {
            cause: RetireCause::SupersededBy(by),
            ..
        } = &core.status
        {
            out.push(by.clone());
        }
        out.extend(core.review.weak_grounds.keys().cloned());
        out.sort();
        out.dedup();
        out
    }

    /// The dictionary terms the item records as used, for kinds that record them.
    pub fn terms(self) -> Option<&'a super::kinds::TermPins> {
        self.item().terms()
    }
}

impl Spec {
    /// An empty spec with this setup.
    pub fn new(file: SpecFile) -> Spec {
        Spec {
            file,
            dictionary: Dictionary::new(),
            findings: None,
            needs: BTreeMap::new(),
            non_goals: BTreeMap::new(),
            groups: BTreeMap::new(),
            dimensions: BTreeMap::new(),
            reports: BTreeMap::new(),
            areas: BTreeMap::new(),
            requirements: BTreeMap::new(),
            decisions: BTreeMap::new(),
            questions: BTreeMap::new(),
            assumptions: BTreeMap::new(),
            spikes: BTreeMap::new(),
            check_ins: BTreeMap::new(),
            code: BTreeMap::new(),
            tombstones: BTreeMap::new(),
            unreadable: BTreeSet::new(),
            unreadable_retired: BTreeSet::new(),
            report_markdown: BTreeMap::new(),
            activity: Activity::default(),
        }
    }

    /// The requirements, live or retired, whose anchors name a selector.
    pub fn naming<'a>(
        &'a self,
        sel: &'a Selector,
    ) -> impl Iterator<Item = (&'a RequirementId, &'a Requirement)> + 'a {
        self.requirements
            .iter()
            .filter(move |(_, r)| r.anchors.names(sel))
    }

    /// Every holder of anchors, live or retired: each requirement, then each guard of each
    /// non-goal, with its anchors.
    pub fn anchored(&self) -> impl Iterator<Item = Anchored<'_>> {
        let reqs = self.requirements.iter().map(|(id, r)| Anchored {
            holder: Holder::Requirement(id.clone()),
            retired: r.core.status.is_retired(),
            title: &r.core.title,
            anchors: r.anchors.all().collect(),
        });
        let guards = self.non_goals.iter().flat_map(|(id, n)| {
            n.guards.iter().enumerate().map(move |(i, g)| Anchored {
                holder: Holder::Guard(*id, i + 1),
                retired: n.core.status.is_retired(),
                title: g.text.as_str(),
                anchors: g.all().collect(),
            })
        });
        reqs.chain(guards)
    }

    /// The holders, live or retired, whose anchors name a selector.
    pub fn holders_naming<'a>(
        &'a self,
        sel: &'a Selector,
    ) -> impl Iterator<Item = Anchored<'a>> + 'a {
        self.anchored()
            .filter(move |a| a.anchors.iter().any(|(_, s)| *s == sel))
    }

    /// The item with this id, live or retired.
    pub fn item(&self, id: &ItemId) -> Option<ItemRef<'_>> {
        match id {
            ItemId::Need(i) => self.needs.get(i).map(ItemRef::Need),
            ItemId::NonGoal(i) => self.non_goals.get(i).map(ItemRef::NonGoal),
            ItemId::Group(i) => self.groups.get(i).map(ItemRef::Group),
            ItemId::Dimension(i) => self.dimensions.get(i).map(ItemRef::Dimension),
            ItemId::Report(i) => self.reports.get(i).map(ItemRef::Report),
            ItemId::Requirement(i) => self.requirements.get(i).map(ItemRef::Requirement),
            ItemId::Decision(i) => self.decisions.get(i).map(ItemRef::Decision),
            ItemId::Question(i) => self.questions.get(i).map(ItemRef::Question),
            ItemId::Assumption(i) => self.assumptions.get(i).map(ItemRef::Assumption),
            ItemId::Spike(i) => self.spikes.get(i).map(ItemRef::Spike),
            ItemId::CheckIn(i) => self.check_ins.get(i).map(ItemRef::CheckIn),
        }
    }

    /// The shared parts of an item, to change.
    pub fn core_mut(&mut self, id: &ItemId) -> Option<&mut Core> {
        fn c<T: Item>(t: &mut T) -> &mut Core {
            t.core_mut()
        }
        match id {
            ItemId::Need(i) => self.needs.get_mut(i).map(c),
            ItemId::NonGoal(i) => self.non_goals.get_mut(i).map(c),
            ItemId::Group(i) => self.groups.get_mut(i).map(c),
            ItemId::Dimension(i) => self.dimensions.get_mut(i).map(c),
            ItemId::Report(i) => self.reports.get_mut(i).map(c),
            ItemId::Requirement(i) => self.requirements.get_mut(i).map(c),
            ItemId::Decision(i) => self.decisions.get_mut(i).map(c),
            ItemId::Question(i) => self.questions.get_mut(i).map(c),
            ItemId::Assumption(i) => self.assumptions.get_mut(i).map(c),
            ItemId::Spike(i) => self.spikes.get_mut(i).map(c),
            ItemId::CheckIn(i) => self.check_ins.get_mut(i).map(c),
        }
    }

    /// The terms an item records as used, to change; `None` for a missing item or a kind that
    /// records none.
    pub fn terms_mut(&mut self, id: &ItemId) -> Option<&mut super::kinds::TermPins> {
        fn t<T: Item>(t: &mut T) -> Option<&mut super::kinds::TermPins> {
            t.terms_mut()
        }
        match id {
            ItemId::Need(i) => self.needs.get_mut(i).and_then(t),
            ItemId::NonGoal(i) => self.non_goals.get_mut(i).and_then(t),
            ItemId::Group(i) => self.groups.get_mut(i).and_then(t),
            ItemId::Dimension(i) => self.dimensions.get_mut(i).and_then(t),
            ItemId::Report(i) => self.reports.get_mut(i).and_then(t),
            ItemId::Requirement(i) => self.requirements.get_mut(i).and_then(t),
            ItemId::Decision(i) => self.decisions.get_mut(i).and_then(t),
            ItemId::Question(i) => self.questions.get_mut(i).and_then(t),
            ItemId::Assumption(i) => self.assumptions.get_mut(i).and_then(t),
            ItemId::Spike(i) => self.spikes.get_mut(i).and_then(t),
            ItemId::CheckIn(i) => self.check_ins.get_mut(i).and_then(t),
        }
    }

    /// Every item with its id.
    pub fn items(&self) -> impl Iterator<Item = (ItemId, ItemRef<'_>)> {
        fn each<'a, K: Clone + Into<ItemId>, V>(
            m: &'a BTreeMap<K, V>,
            f: fn(&'a V) -> ItemRef<'a>,
        ) -> impl Iterator<Item = (ItemId, ItemRef<'a>)> {
            m.iter().map(move |(k, v)| (k.clone().into(), f(v)))
        }
        each(&self.needs, ItemRef::Need)
            .chain(each(&self.non_goals, ItemRef::NonGoal))
            .chain(each(&self.groups, ItemRef::Group))
            .chain(each(&self.dimensions, ItemRef::Dimension))
            .chain(each(&self.reports, ItemRef::Report))
            .chain(each(&self.requirements, ItemRef::Requirement))
            .chain(each(&self.decisions, ItemRef::Decision))
            .chain(each(&self.questions, ItemRef::Question))
            .chain(each(&self.assumptions, ItemRef::Assumption))
            .chain(each(&self.spikes, ItemRef::Spike))
            .chain(each(&self.check_ins, ItemRef::CheckIn))
    }

    /// Lead from an id, old or current, to the item that holds it now.
    pub fn resolve(&self, id: &ItemId) -> Resolution {
        let mut at = id.clone();
        let mut seen = BTreeSet::new();
        loop {
            if self.item(&at).is_some() {
                return if &at == id {
                    Resolution::Held(at)
                } else {
                    Resolution::Moved(at)
                };
            }
            if !seen.insert(at.clone()) {
                return Resolution::Nowhere;
            }
            match self.tombstones.get(&at).map(|t| &t.fate) {
                Some(Fate::MovedTo(to)) => at = to.clone(),
                Some(Fate::Erased) => return Resolution::Erased(at),
                None => return Resolution::Nowhere,
            }
        }
    }

    /// The next number for a kind (in an area for area kinds): the highest ever given, plus one.
    ///
    /// Counts live and retired items, tombstones (moved and erased ids) and unreadable files.
    /// Refuses while the kind's retired file does not read, since it holds given numbers.
    ///
    /// # Errors
    ///
    /// Fails with `NumbersUnknown` when the retired file of the kind does not read.
    pub fn next_number(
        &self,
        kind: ItemKind,
        area: Option<&AreaCode>,
    ) -> Result<Number, NumbersUnknown> {
        if self.unreadable_retired.contains(&kind) {
            return Err(NumbersUnknown { kind });
        }
        let given = self
            .items()
            .map(|(id, _)| id)
            .chain(self.tombstones.keys().cloned())
            .chain(self.tombstones.values().filter_map(|t| match &t.fate {
                Fate::MovedTo(to) => Some(to.clone()),
                Fate::Erased => None,
            }))
            .chain(self.unreadable.iter().cloned())
            .filter(|id| id.kind() == kind && id.area() == area)
            .map(|id| id.number())
            .max();
        Ok(given.map_or(Number::FIRST, Number::next))
    }
}

/// What holds anchors: a requirement, or a guard of a non-goal, written `WONT-NNN/gN` (the
/// guard's place among the non-goal's guards, from 1).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Holder {
    /// A requirement.
    Requirement(RequirementId),
    /// A guard of a non-goal.
    Guard(NonGoalId, usize),
}

impl Holder {
    /// The item: the requirement, or the non-goal of the guard.
    pub fn item(&self) -> ItemId {
        match self {
            Holder::Requirement(r) => ItemId::Requirement(r.clone()),
            Holder::Guard(n, _) => ItemId::NonGoal(*n),
        }
    }

    /// Parse a holder: a requirement id, or a non-goal id with `/gN`.
    ///
    /// # Errors
    ///
    /// Fails with `HolderError::Id` when the text is no id, `GuardOf` for a guard of an item other
    /// than a non-goal, `GuardPlace` for a guard whose place is not a number from 1, and
    /// `HoldsNoAnchors` for an id other than a requirement.
    pub fn parse(s: &str) -> Result<Holder, HolderError> {
        if let Some((ng, n)) = s.split_once("/g") {
            let id = match ItemId::parse(ng)? {
                ItemId::NonGoal(id) => id,
                other => return Err(HolderError::GuardOf(other)),
            };
            return match n.parse::<usize>() {
                Ok(n) if n >= 1 => Ok(Holder::Guard(id, n)),
                _ => Err(HolderError::GuardPlace {
                    text: s.to_owned(),
                    non_goal: id,
                }),
            };
        }
        match ItemId::parse(s)? {
            ItemId::Requirement(r) => Ok(Holder::Requirement(r)),
            other => Err(HolderError::HoldsNoAnchors(other)),
        }
    }
}

/// Why text names no holder of anchors.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HolderError {
    /// The text is no id.
    #[error(transparent)]
    Id(#[from] IdError),
    /// A guard of an item other than a non-goal.
    #[error("{0} is a {kind}; only a non-goal has guards", kind = .0.kind())]
    GuardOf(ItemId),
    /// A guard whose place is not a number from 1.
    #[error(
        "`{text}` names no guard: write the non-goal and the guard's place from 1, as `{non_goal}/g1`"
    )]
    GuardPlace {
        /// The text as written.
        text: String,
        /// The non-goal it names.
        non_goal: NonGoalId,
    },
    /// An item that holds no anchors.
    #[error(
        "{0} is a {kind}; only a requirement, or a guard of a non-goal (`WONT-nnn/gN`), has anchors",
        kind = .0.kind()
    )]
    HoldsNoAnchors(ItemId),
}

impl std::fmt::Display for Holder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Holder::Requirement(r) => write!(f, "{r}"),
            Holder::Guard(n, i) => write!(f, "{n}/g{i}"),
        }
    }
}

/// A holder of anchors in a spec, with its anchors.
#[derive(Debug, Clone)]
pub struct Anchored<'a> {
    /// The holder.
    pub holder: Holder,
    /// Whether its item is retired.
    pub retired: bool,
    /// The requirement's title, or the guard's sentence.
    pub title: &'a str,
    /// Its anchors, with their roles.
    pub anchors: Vec<(Role, &'a Selector)>,
}
