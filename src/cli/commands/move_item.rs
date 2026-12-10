//! `move`: give an item a new id, in another area or as a new number in its own; every mention
//! is rewritten and the old id leads to the item. `move --collisions` renumbers the items of this
//! branch whose ids the main branch gives to other items.

use std::collections::BTreeSet;

use super::super::git::Git;
use super::super::rename::{OldId, Renamed, rename};
use super::super::{CliError, Env};
use super::apply::{Done, transact};
use crate::cli::output::stdoutln;
use crate::model::id::{AreaCode, AreaId, ItemId, Number, ReportId, SpecId};
use crate::model::spec::Fate;
use crate::model::{ItemKind, Spec};
use crate::store::load::Outcome;
use crate::store::{layout, render};
use crate::write::{ChangeError, Touch};

/// Arguments of `move`.
#[derive(Debug, clap::Args)]
pub struct MoveArgs {
    /// The item to move.
    #[arg(required_unless_present = "collisions")]
    pub id: Option<ItemId>,
    /// The area it moves to; without it, the item takes the next number in its own area.
    #[arg(long, value_name = "AREA", conflicts_with = "collisions")]
    pub to: Option<AreaCode>,
    /// Renumber each item of this branch whose id the main branch gives to another item.
    #[arg(long, conflicts_with = "id")]
    pub collisions: bool,
    /// The branch whose ids are final (default: the main branch).
    #[arg(long, value_name = "REV", requires = "collisions")]
    pub onto: Option<String>,
}

/// Run `move`.
///
/// # Errors
///
/// Fails with `CliError::Usage` without an item or `--collisions`, and as `apply::transact` does
/// otherwise: the change refuses when the item or the target area does not exist, or the move does
/// not fit the item. With `--collisions`, fails too with `CliError::Git` when git cannot find the
/// main branch or read the spec on it, with `CliError::Usage` when that spec cannot be read, and
/// with a refusal when no item of the branch collides.
pub fn run(env: &Env, a: MoveArgs) -> Result<u8, CliError> {
    match (a.id, a.collisions) {
        (Some(id), false) => {
            let today = env.today;
            transact(env, |spec| {
                let new = new_id(spec, &id, a.to.as_ref())?;
                let r = rename(spec, &id, &new, OldId::Tombstone, today)
                    .map_err(ChangeError::refused)?;
                Ok(Done {
                    said: format!(
                        "moved {id} to {new}; {} other file(s) now name {new}; {id} still leads to it",
                        r.rewritten
                    ),
                    touched: r.touched,
                })
            })
        }
        (None, true) => collisions(env, a.onto.as_deref()),
        _ => Err(CliError::usage(MoveUsage::NothingNamed)),
    }
}

/// The id an item moves to: the next number of its kind in the target area.
fn new_id(spec: &Spec, id: &ItemId, to: Option<&AreaCode>) -> Result<ItemId, ChangeError> {
    if spec.item(id).is_none() {
        return Err(ChangeError::NoSuchItem(id.clone()));
    }
    let area = match (id.area(), to) {
        (None, Some(_)) => {
            return Err(ChangeError::refused(MoveRefusal::NoAreaKind(id.clone())));
        }
        (Some(own), Some(to)) if own == to => {
            return Err(ChangeError::refused(MoveRefusal::InArea(
                id.clone(),
                to.clone(),
            )));
        }
        (Some(_), Some(to)) => {
            if let ItemId::Report(_) = id {
                return Err(ChangeError::refused(MoveRefusal::Report(
                    id.clone(),
                    to.clone(),
                )));
            }
            if !spec.areas.contains_key(to) {
                return Err(ChangeError::NoSuchArea {
                    code: to.clone(),
                    help: format!(
                        "add it with `spottor new area {to} --name NAME --purpose TEXT --risk low`"
                    ),
                });
            }
            Some(to.clone())
        }
        (own, None) => own.cloned(),
    };
    let n = spec.next_number(id.kind(), area.as_ref())?;
    id_of(id.kind(), area, n).ok_or_else(|| no_area(id))
}

/// The id of a kind in an area (or spec-wide) with a number; `None` for an area kind with no area.
fn id_of(kind: ItemKind, area: Option<AreaCode>, n: Number) -> Option<ItemId> {
    Some(match (kind, area) {
        (ItemKind::Need, _) => ItemId::Need(SpecId::new(n)),
        (ItemKind::NonGoal, _) => ItemId::NonGoal(SpecId::new(n)),
        (ItemKind::Group, _) => ItemId::Group(SpecId::new(n)),
        (ItemKind::Dimension, _) => ItemId::Dimension(SpecId::new(n)),
        (ItemKind::CheckIn, _) => ItemId::CheckIn(SpecId::new(n)),

        (ItemKind::Report, None) => ItemId::Report(ReportId::Spec(SpecId::new(n))),
        (ItemKind::Report, Some(a)) => ItemId::Report(ReportId::Area(AreaId::new(a, n))),
        (ItemKind::Requirement, Some(a)) => ItemId::Requirement(AreaId::new(a, n)),
        (ItemKind::Decision, Some(a)) => ItemId::Decision(AreaId::new(a, n)),
        (ItemKind::Question, Some(a)) => ItemId::Question(AreaId::new(a, n)),
        (ItemKind::Assumption, Some(a)) => ItemId::Assumption(AreaId::new(a, n)),
        (ItemKind::Spike, Some(a)) => ItemId::Spike(AreaId::new(a, n)),
        (
            ItemKind::Requirement
            | ItemKind::Decision
            | ItemKind::Question
            | ItemKind::Assumption
            | ItemKind::Spike,
            None,
        ) => return None,
    })
}

fn no_area(id: &ItemId) -> ChangeError {
    ChangeError::refused(MoveRefusal::NeedsArea(id.clone()))
}

/// Every id a spec has given (live, retired, tombstoned, moved to, unreadable).
fn given(spec: &Spec) -> BTreeSet<ItemId> {
    spec.items()
        .map(|(id, _)| id)
        .chain(spec.tombstones.keys().cloned())
        .chain(spec.tombstones.values().filter_map(|t| match &t.fate {
            Fate::MovedTo(to) => Some(to.clone()),
            Fate::Erased => None,
        }))
        .chain(spec.unreadable.iter().cloned())
        .collect()
}

fn loaded(o: Option<Outcome>, what: &str) -> Result<Option<Spec>, CliError> {
    match o {
        None => Ok(None),
        Some(Outcome::Loaded(l)) => Ok(Some(l.spec)),
        Some(Outcome::Unreadable(_)) => {
            Err(CliError::usage(MoveUsage::Unreadable(what.to_owned())))
        }
    }
}

/// `move --collisions`: each item this branch added whose id the main branch holds for another
/// item takes the next free id, above every id either side has given; its mentions follow, and the
/// provisional id is released to the main branch's item.
fn collisions(env: &Env, onto: Option<&str>) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let git = Git::of(&repo, "move --collisions")?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let main = match onto {
        Some(rev) => rev.to_owned(),
        None => git.main_branch(config.spec.main_branch.as_deref())?.rev,
    };
    let main_commit = git.commit(&main)?;
    let head = git.commit("HEAD")?;
    let base = git.merge_base(&head, &main_commit)?;
    let rel = repo.relative(&dir).to_owned();
    let Some(on_main) = loaded(git.spec_at(&repo, &main_commit, &rel, "main")?, &main)? else {
        stdoutln!("{main} has no spec at {}; nothing collides", rel.display())?;
        return Ok(0);
    };
    let at_base = match &base {
        Some(b) => loaded(git.spec_at(&repo, b, &rel, "base")?, "the merge base")?,
        None => None,
    };
    let held_on_main = given(&on_main);
    // With no spec at the merge base, every item of the branch is new on it.
    let held_at_base = match &at_base {
        Some(s) => given(s),
        None => BTreeSet::new(),
    };
    let today = env.today;
    let main_files = render(&on_main)?;
    transact(env, |spec| {
        let mine_files = render(spec).map_err(ChangeError::refused)?;
        let mine: Vec<ItemId> = spec
            .items()
            .map(|(id, _)| id)
            .filter(|id| !held_at_base.contains(id) && held_on_main.contains(id))
            .filter(|id| !same_item(&mine_files, &main_files, id))
            .collect();
        #[cfg_attr(
            dylint_lib = "dev_lints",
            expect(
                emptiness_refused_at_runtime,
                reason = "the items to renumber are found by comparing branches, not taken as input"
            )
        )]
        if mine.is_empty() {
            return Err(ChangeError::refused(MoveRefusal::NoCollision(main.clone())));
        }
        let mut touched: Vec<Touch> = Vec::new();
        let mut moved: Vec<(ItemId, ItemId)> = Vec::new();
        for old in mine {
            let new = free_id(spec, &on_main, &old)?;
            let Renamed { touched: t, .. } =
                rename(spec, &old, &new, OldId::Release, today).map_err(ChangeError::refused)?;
            for x in t {
                if !touched.contains(&x) {
                    touched.push(x);
                }
            }
            moved.push((old, new));
        }
        let said = moved
            .iter()
            .map(|(o, n)| format!("{o} (held on {main} by another item) is now {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Done { touched, said })
    })
}

/// Whether the branch's item at `id` is the very item the main branch holds there (the branch
/// already has the main branch's item, by a merge or a cherry-pick).
fn same_item(mine: &Files, theirs: &Files, id: &ItemId) -> bool {
    let p = layout::item_path(id);
    matches!((mine.get(&p), theirs.get(&p)), (Some(a), Some(b)) if a == b)
}

/// The canonical bytes of every file of a spec, by path.
type Files = std::collections::BTreeMap<std::path::PathBuf, Vec<u8>>;

/// The next id of the item's kind and area that neither this branch nor the main branch has given.
fn free_id(spec: &Spec, main: &Spec, old: &ItemId) -> Result<ItemId, ChangeError> {
    let area = old.area().cloned();
    let n = spec
        .next_number(old.kind(), area.as_ref())?
        .max(main.next_number(old.kind(), area.as_ref())?);
    id_of(old.kind(), area, n).ok_or_else(|| no_area(old))
}

/// Why a move is refused.
#[derive(Debug, thiserror::Error)]
pub(crate) enum MoveRefusal {
    /// `--to` for an item of a kind that belongs to no area.
    #[error(
        "{0} is a {kind}, which belongs to no area; move it without --to to renumber it",
        kind = .0.kind()
    )]
    NoAreaKind(ItemId),
    /// `--to` the area the item is in.
    #[error("{0} is in area {1} already")]
    InArea(ItemId, AreaCode),
    /// A report to move to another area.
    #[error(
        "{0} is a report, and its markdown lives in its area's directory; create the report in {1} instead"
    )]
    Report(ItemId, AreaCode),
    /// An area kind with no area.
    #[error("{0} is a {kind} and needs an area", kind = .0.kind())]
    NeedsArea(ItemId),
    /// `--collisions` with no item colliding with the main branch, named as given.
    #[error(
        "no item of this branch holds an id that {0} gives to another item; nothing to renumber"
    )]
    NoCollision(String),
}

/// What `move` cannot run with.
#[derive(Debug, thiserror::Error)]
pub(crate) enum MoveUsage {
    /// Neither an item nor `--collisions`.
    #[error("name an item to move, or pass --collisions")]
    NothingNamed,
    /// A spec on another revision that cannot be read, the revision named as given.
    #[error("the spec on {0} cannot be read; check it out and run `spottor check` there")]
    Unreadable(String),
}
