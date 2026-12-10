//! Releases (area REL): which planned release carries a change to a locked item, the check that a
//! release can ship every change it carries, recording a release with the review it starts, and
//! the lint on a change to a locked item that no planned release can carry.

use std::collections::BTreeMap;

use jiff::civil::Date;
use semver::Version;
use serde::Serialize;

use crate::diag::{Code, Ctx, Diagnostic, Registry, Subject};
use crate::model::Spec;
use crate::model::history::WriteAct;
use crate::model::id::{CheckInId, ItemId, SpecId};
use crate::model::kinds::{CheckIn, CheckInOf, Core, LockIn, ReleaseReview};
use crate::model::lifecycle::Lifecycle;
use crate::model::lock;
use crate::model::policy::{ReleaseReviewer, reaching};
use crate::model::release::{Release, ReleaseKind, is_plain};
use crate::model::spec::NumbersUnknown;
use crate::store::layout::item_path;
use crate::view::text::lock_in;
use crate::write::Touch;

/// Register the pass.
pub fn register(r: &mut Registry) {
    r.register("rel-locked-change-unplanned", unplanned);
}

/// A locked decision or requirement that changed since its lock: its revision is not the one
/// locked, or it was retired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedChange {
    /// The item.
    pub id: ItemId,
    /// Its lock-in rating.
    pub rating: LockIn,
    /// The planned release its change goes in; `None` when no planned release can carry it.
    pub aim: Option<Version>,
    /// Whether the change is that it was retired.
    pub retired: bool,
}

/// Whether a locked item changed since its lock: retired, or at another revision.
pub fn changed(spec: &Spec, id: &ItemId) -> bool {
    let (Some(item), Some((_, Some(l)))) = (spec.item(id), lock::of(spec, id)) else {
        return false;
    };
    item.core().status.is_retired() || l.changed(&item.revision())
}

/// Every locked decision and requirement that changed since its lock, in id order.
pub fn changes(spec: &Spec) -> Vec<LockedChange> {
    let ids = spec
        .decisions
        .keys()
        .cloned()
        .map(ItemId::Decision)
        .chain(spec.requirements.keys().cloned().map(ItemId::Requirement));
    ids.filter(|id| changed(spec, id))
        .filter_map(|id| {
            let (rating, _) = lock::of(spec, &id)?;
            let retired = spec.item(&id).is_some_and(|i| i.core().status.is_retired());
            Some(LockedChange {
                aim: aim(spec, &id, rating),
                id,
                rating,
                retired,
            })
        })
        .collect()
}

/// The planned release a change to a locked item goes in: the largest that a write since the
/// item was locked (or last shipped) aimed it at, where that release is still planned and can
/// carry its rating; else the smallest planned release that can.
pub fn aim(spec: &Spec, id: &ItemId, rating: LockIn) -> Option<Version> {
    let releases = &spec.file.releases;
    let can_carry = |v: &Version| {
        releases.planned.contains(v) && releases.kind_of(v).is_some_and(|k| k.carries(rating))
    };
    let recorded = spec.item(id).and_then(|item| {
        let writes = &item.core().writes;
        let since = writes
            .iter()
            .rposition(|w| matches!(w.act, WriteAct::Locked | WriteAct::Released))
            .map_or(0, |i| i + 1);
        writes
            .iter()
            .skip(since)
            .filter_map(|w| w.release.as_ref())
            .filter(|v| can_carry(v))
            .max()
            .cloned()
    });
    recorded.or_else(|| releases.carriers(rating).next().cloned())
}

/// Why the aim a write names cannot take a change to a locked item, if it cannot.
pub fn aim_refused(spec: &Spec, id: &ItemId, rating: LockIn, at: &Version) -> Option<AimRefusal> {
    let releases = &spec.file.releases;
    if !releases.planned.contains(at) {
        return Some(AimRefusal::NotPlanned(at.clone()));
    }
    match releases.kind_of(at) {
        Some(k) if k.carries(rating) => None,
        Some(k) => Some(AimRefusal::CannotCarry {
            id: id.clone(),
            rating,
            at: at.clone(),
            kind: k,
        }),
        None => Some(AimRefusal::NotNext(at.clone())),
    }
}

/// Why a write's aim cannot take its change to a locked item.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AimRefusal {
    /// The release is not planned.
    #[error("{0} is not a planned release; plan it first with `spottor release plan {0}`")]
    NotPlanned(Version),
    /// The release's kind cannot carry a change of the item's rating.
    #[error(
        "{id} is rated {rated}, and {at} is a {kind} release, which cannot carry its change",
        rated = lock_in(*.rating)
    )]
    CannotCarry {
        /// The locked item.
        id: ItemId,
        /// Its rating.
        rating: LockIn,
        /// The release named.
        at: Version,
        /// Its kind.
        kind: ReleaseKind,
    },
    /// The version follows no release done.
    #[error("{0} is no next release of the last one done")]
    NotNext(Version),
}

/// One change a release cannot ship, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refusal {
    /// The item, or none where the refusal is of the version itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    /// Why, in words.
    pub why: String,
}

impl Refusal {
    fn of(id: &ItemId, why: String) -> Refusal {
        Refusal {
            item: Some(id.to_string()),
            why,
        }
    }

    fn version(why: String) -> Refusal {
        Refusal { item: None, why }
    }
}

/// The kind of a release of `version`, or why it cannot be recorded: a version with a
/// pre-release or build part, one that is not the next patch, minor or major of the last release
/// done, or a changed locked item that it cannot carry or whose change waits for a later
/// planned release. The first release takes any version, and has no kind.
///
/// # Errors
///
/// Fails with every refusal at once: one of the version when it has a pre-release or build part or
/// is not a next release, else one per changed locked item the release cannot carry or whose change
/// is aimed at a later planned release.
pub fn check(spec: &Spec, version: &Version) -> Result<Option<ReleaseKind>, Vec<Refusal>> {
    if !is_plain(version) {
        return Err(vec![Refusal::version(format!(
            "{version} has a pre-release or build part; a release is MAJOR.MINOR.PATCH"
        ))]);
    }
    let releases = &spec.file.releases;
    let Some(last) = releases.last() else {
        return Ok(None);
    };
    let Some(kind) = releases.kind_of(version) else {
        return Err(vec![Refusal::version(format!(
            "{version} is not the next patch, minor or major release of {}",
            last.version
        ))]);
    };
    let mut out = Vec::new();
    for c in changes(spec) {
        if !kind.carries(c.rating) {
            let why = match c.rating {
                LockIn::Never => "rated never; no release can carry its change".to_owned(),
                r => format!("rated {}; this release is a {kind}", lock_in(r)),
            };
            out.push(Refusal::of(&c.id, why));
        } else if let Some(aim) = c.aim.as_ref().filter(|a| *a > version) {
            out.push(Refusal::of(
                &c.id,
                format!("its change is aimed at {aim}, a later planned release"),
            ));
        }
    }
    if out.is_empty() {
        Ok(Some(kind))
    } else {
        Err(out)
    }
}

/// What recording a release did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shipped {
    /// Its kind; none for the first release.
    pub kind: Option<ReleaseKind>,
    /// The locked items whose change it shipped.
    pub shipped: Vec<ItemId>,
    /// The review it started, and how many items it asks about; none when it asks about none.
    pub review: Option<(CheckInId, usize)>,
    /// Planned releases it made stale: those at or below it, dropped from the plan.
    pub dropped: Vec<Version>,
    /// Everything written, with its act.
    pub touched: Vec<Touch>,
}

/// Why a release could not be recorded.
#[derive(Debug)]
pub enum ShipError {
    /// The release check refused it.
    Refused(Vec<Refusal>),
    /// The next number of a check-in is unknown.
    Numbers(NumbersUnknown),
}

/// Record a release of `version` in `spec`, after [`check`]: append it to the releases done, drop
/// the planned releases at or below it, pin the lock of each changed locked item it ships at the
/// item's revision now (a retired one loses its lock), and start the review of the items it
/// ships that are not locked.
///
/// # Errors
///
/// Fails with `ShipError::Refused` when [`check`] refuses the release, and `ShipError::Numbers`
/// when it starts a review but the file of retired check-ins does not read, so the next check-in
/// number is unknown.
pub fn ship(
    spec: &mut Spec,
    version: &Version,
    date: Date,
    base: Option<String>,
) -> Result<Shipped, ShipError> {
    let kind = check(spec, version).map_err(ShipError::Refused)?;
    let mut touched = vec![Touch::Setup(WriteAct::Released)];
    let mut shipped = Vec::new();
    for c in changes(spec) {
        let now = spec.item(&c.id).map(|i| i.revision());
        if let (Some(slot), Some(now)) = (lock::slot(spec, &c.id), now) {
            match slot {
                Some(l) if !c.retired => l.revision = now,
                _ => *slot = None,
            }
        }
        touched.push(Touch::Item(c.id.clone(), WriteAct::Released));
        shipped.push(c.id);
    }
    let releases = &mut spec.file.releases;
    let dropped: Vec<Version> = releases
        .planned
        .iter()
        .filter(|p| *p <= version)
        .cloned()
        .collect();
    releases.planned.retain(|p| p > version);
    releases.done.push(Release {
        version: version.clone(),
        date,
        base,
    });
    let covers = to_review(spec);
    let review = if covers.is_empty() {
        None
    } else {
        let id: CheckInId = SpecId::new(
            spec.next_number(crate::model::ItemKind::CheckIn, None)
                .map_err(ShipError::Numbers)?,
        );
        let mut core = Core::proposed(format!("Review of release {version}"), date);
        core.status = Lifecycle::Proposed { since: date };
        let n = covers.len();
        spec.check_ins.insert(
            id,
            CheckIn {
                core,
                of: CheckInOf::Release(ReleaseReview {
                    version: version.clone(),
                    verdicts: BTreeMap::new(),
                }),
                covers,
            },
        );
        touched.push(Touch::Item(ItemId::CheckIn(id), WriteAct::Created));
        Some((id, n))
    };
    Ok(Shipped {
        kind,
        shipped,
        review,
        dropped,
        touched,
    })
}

/// The items a release review asks about: each live decision and requirement that is not
/// locked, that no release review covers at its revision now, and whose policy asks for one.
pub fn to_review(spec: &Spec) -> BTreeMap<ItemId, crate::model::revision::Revision> {
    let mut asked: BTreeMap<&ItemId, Vec<&crate::model::revision::Revision>> = BTreeMap::new();
    for c in spec.check_ins.values() {
        if matches!(c.of, CheckInOf::Release(_)) && !c.core.status.is_retired() {
            for (id, at) in &c.covers {
                asked.entry(id).or_default().push(at);
            }
        }
    }
    let ids = spec
        .decisions
        .keys()
        .cloned()
        .map(ItemId::Decision)
        .chain(spec.requirements.keys().cloned().map(ItemId::Requirement));
    ids.filter_map(|id| {
        let item = spec.item(&id)?;
        if item.core().status.is_retired() || !matches!(lock::of(spec, &id), Some((_, None))) {
            return None;
        }
        let now = item.revision();
        if asked.get(&id).is_some_and(|revs| revs.contains(&&now)) {
            return None;
        }
        if reaching(spec, &id).release_reviewer() == ReleaseReviewer::None {
            return None;
        }
        Some((id, now))
    })
    .collect()
}

/// `V001 locked-change-unplanned`: a locked item changed since its lock that no planned release
/// can carry.
fn unplanned(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    changes(spec)
        .into_iter()
        .filter(|c| c.aim.is_none())
        .map(|c| {
            let what = if c.retired { "retired" } else { "changed" };
            let help = match c.rating {
                LockIn::Never => "no release can carry it: undo the change, or take the lock off with `amend item ID --unlocked WHY` once the owner agrees".to_owned(),
                r => format!(
                    "plan a release that can carry a {} change with `spottor release plan VERSION`, or undo the change",
                    lock_in(r)
                ),
            };
            Diagnostic::new(
                Code::LockedChangeUnplanned,
                Subject::Item(c.id.clone()),
                format!(
                    "{} is locked and {what} since, rated {}, and no planned release can carry it",
                    c.id,
                    lock_in(c.rating)
                ),
            )
            .at(ctx.spec_dir.join(item_path(&c.id)))
            .help(help)
        })
        .collect()
}
