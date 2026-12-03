//! The activity log at work: toggles, the timeout, active time, overlaps, the current spec, and
//! the check a write meets while no owner is active.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::{SignedDuration, Timestamp};

use super::AutoError;
use super::config::Timeout;
use crate::model::activity::{
    ACTIVITY_LOG, Activity, ActivityLog, Checkin, EndCause, Period, PeriodState,
};
use crate::model::history::{Author, Mode, Rung};
use crate::model::{ItemRef, Spec};
use crate::store::Repo;
use crate::store::atomic::write_atomic;

/// The file in spottor's directory that names the current spec.
pub const CURRENT_SPEC: &str = "current-spec";

/// The owner behind an author: the person, or the owner an agent works for.
pub fn owner_of(author: &Author) -> &str {
    match author {
        Author::Person { name } => name,
        Author::Agent { acting_for, .. } => acting_for,
    }
}

/// Now, to the second (the log keeps whole seconds).
pub fn now() -> Result<Timestamp, AutoError> {
    let t = Timestamp::now();
    Ok(Timestamp::from_second(t.as_second())?)
}

/// A period as it stands at `now`: an open period past its timeout has ended, as timed out, at
/// its last toggle on plus the timeout.
pub fn as_of(p: &Period, timeout: Timeout, now: Timestamp) -> PeriodState {
    match (p.state, timeout.span()) {
        (PeriodState::Open { renewed }, Some(span)) => match renewed.checked_add(span) {
            Ok(deadline) if deadline <= now => PeriodState::Ended {
                at: deadline,
                by: EndCause::Timeout,
            },
            // Not yet due, or due past the last time jiff can hold: still open.
            _ => p.state,
        },
        _ => p.state,
    }
}

/// End, as timed out, every open period past its timeout. Returns how many ended.
pub fn end_timed_out(log: &mut ActivityLog, timeout: Timeout, now: Timestamp) -> usize {
    let ended: Vec<Period> = log
        .periods
        .values()
        .filter_map(|p| {
            let state = as_of(p, timeout, now);
            (state != p.state).then(|| Period { state, ..p.clone() })
        })
        .collect();
    let n = ended.len();
    for p in ended {
        log.replace(p);
    }
    n
}

/// The open period of an owner, if any (after timeouts are applied).
pub fn open_period<'a>(log: &'a ActivityLog, owner: &str) -> Option<&'a Period> {
    log.periods
        .values()
        .find(|p| p.owner == owner && matches!(p.state, PeriodState::Open { .. }))
}

/// The owners active at `now`.
pub fn active_owners(log: &ActivityLog, timeout: Timeout, now: Timestamp) -> BTreeSet<String> {
    log.periods
        .values()
        .filter(|p| matches!(as_of(p, timeout, now), PeriodState::Open { .. }))
        .map(|p| p.owner.clone())
        .collect()
}

/// What a toggle on did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    /// A new period began.
    Started,
    /// The owner was active already; the timeout starts again from now.
    Renewed,
}

/// Toggle an owner on: start a period, or reset the timeout of the open one.
pub fn toggle_on(log: &mut ActivityLog, owner: &str, timeout: Timeout, now: Timestamp) -> On {
    end_timed_out(log, timeout, now);
    if let Some(open) = open_period(log, owner) {
        let renewed = Period {
            state: PeriodState::Open { renewed: now },
            ..open.clone()
        };
        log.replace(renewed);
        return On::Renewed;
    }
    log.replace(Period {
        owner: owner.to_owned(),
        start: now,
        state: PeriodState::Open { renewed: now },
    });
    On::Started
}

/// Toggle an owner off: end the open period by the toggle.
pub fn toggle_off(
    log: &mut ActivityLog,
    owner: &str,
    timeout: Timeout,
    now: Timestamp,
) -> Result<Period, AutoError> {
    end_timed_out(log, timeout, now);
    end(log, owner, now, EndCause::Toggle).ok_or_else(|| AutoError::NotActive {
        owner: owner.to_owned(),
    })
}

/// End an owner's open period, by a cause. `None` when the owner has no open period.
pub fn end(log: &mut ActivityLog, owner: &str, now: Timestamp, by: EndCause) -> Option<Period> {
    let open = open_period(log, owner)?.clone();
    let ended = Period {
        state: PeriodState::Ended { at: now, by },
        ..open
    };
    log.replace(ended.clone());
    Some(ended)
}

/// The end of a period for totals and overlaps: its end, else its timeout, else `until`.
fn end_of(p: &Period, timeout: Timeout, until: Timestamp) -> Timestamp {
    match as_of(p, timeout, until) {
        PeriodState::Ended { at, .. } => at,
        PeriodState::Open { .. } => until,
    }
}

/// The active time of each owner in the log, open periods counted until `now`.
pub fn active_time(
    log: &ActivityLog,
    timeout: Timeout,
    now: Timestamp,
) -> BTreeMap<String, SignedDuration> {
    let mut out: BTreeMap<String, SignedDuration> = BTreeMap::new();
    for p in log.periods.values() {
        let span = p.start.duration_until(end_of(p, timeout, now));
        let total = out.entry(p.owner.clone()).or_default();
        *total = total.saturating_add(span.max(SignedDuration::ZERO));
    }
    out
}

/// Pairs of one owner's periods that overlap. An open period runs to its timeout, or with no
/// timeout, without end.
pub fn overlaps(log: &ActivityLog, timeout: Timeout) -> Vec<(Period, Period)> {
    let mut by_owner: BTreeMap<&str, Vec<&Period>> = BTreeMap::new();
    for p in log.periods.values() {
        by_owner.entry(&p.owner).or_default().push(p);
    }
    let mut out = Vec::new();
    for periods in by_owner.values_mut() {
        periods.sort_by_key(|p| p.start);
        for (i, a) in periods.iter().enumerate() {
            let a_end = match (a.state, timeout.span()) {
                (PeriodState::Ended { at, .. }, _) => Some(at),
                // A deadline past the last time jiff can hold never comes: no end.
                (PeriodState::Open { renewed }, Some(span)) => renewed.checked_add(span).ok(),
                (PeriodState::Open { .. }, None) => None,
            };
            for b in &periods[i + 1..] {
                if a_end.is_none_or(|end| b.start < end) {
                    out.push(((*a).clone(), (*b).clone()));
                }
            }
        }
    }
    out
}

/// Every write in the spec above recommend: items, areas and the setup. A write of context is left
/// out: it explains an item rather than deciding it.
pub fn writes_above_recommend(spec: &Spec) -> u64 {
    let above = |w: &crate::model::history::WriteRecord| {
        w.mode.rung() > Some(Rung::Recommend) && w.act != crate::model::history::WriteAct::Context
    };
    let items = spec
        .items()
        .flat_map(|(_, i): (_, ItemRef<'_>)| i.core().writes.iter())
        .filter(|w| above(w))
        .count();
    let areas = spec
        .areas
        .values()
        .flat_map(|e| e.area.writes.iter())
        .filter(|w| above(w))
        .count();
    let setup = spec.file.writes.iter().filter(|w| above(w)).count();
    // A usize count always fits in u64 on the targets spottor builds for.
    (items + areas + setup) as u64
}

/// The writes above recommend since the last check-in.
pub fn since_checkin(spec: &Spec, log: &ActivityLog) -> u64 {
    let total = writes_above_recommend(spec);
    match log.checkins.last() {
        Some(c) => total.saturating_sub(c.above_recommend),
        None => total,
    }
}

/// Record a check-in.
pub fn checkin(spec: &Spec, log: &mut ActivityLog, author: Author, now: Timestamp) -> Checkin {
    let c = Checkin {
        author,
        at: now,
        above_recommend: writes_above_recommend(spec),
    };
    log.add(crate::model::activity::Entry::Checkin(c.clone()));
    c
}

/// Whether a write needs an active owner: any mode other than autonomous does.
pub fn needs_owner(mode: &Mode) -> bool {
    *mode != Mode::Autonomous
}

/// The log of a loaded spec, or why it cannot be used.
pub fn readable(activity: &Activity) -> Result<&ActivityLog, AutoError> {
    match activity {
        Activity::Read(log) => Ok(log),
        Activity::Malformed(e) => Err(AutoError::MalformedLog(e.clone())),
    }
}

/// Read the log of the spec in `dir` from disk (empty when absent).
pub fn read_log(dir: &Path) -> Result<ActivityLog, AutoError> {
    let path = dir.join(ACTIVITY_LOG);
    match fs::read_to_string(&path) {
        Ok(text) => ActivityLog::parse(&text).map_err(AutoError::MalformedLog),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(ActivityLog::default()),
        Err(source) => Err(AutoError::Io { path, source }),
    }
}

/// Write the log of the spec in `dir`.
pub fn write_log(dir: &Path, log: &ActivityLog) -> Result<(), AutoError> {
    let text = log.render()?;
    write_atomic(&dir.join(ACTIVITY_LOG), text.as_bytes())?;
    Ok(())
}

/// The spec directory, relative to the repository root, as the current-spec file holds it.
fn key(repo: &Repo, dir: &Path) -> PathBuf {
    repo.relative(dir).to_owned()
}

/// The current spec: the directory the current-spec file names, relative to the root.
pub fn current_spec(repo: &Repo) -> Result<Option<PathBuf>, AutoError> {
    let path = repo.state_dir().join(CURRENT_SPEC);
    match fs::read_to_string(&path) {
        Ok(text) => Ok(Some(PathBuf::from(text.trim_end_matches('\n')))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(AutoError::Io { path, source }),
    }
}

/// Name `dir` as the current spec.
pub fn set_current_spec(repo: &Repo, dir: &Path) -> Result<(), AutoError> {
    let text = format!("{}\n", key(repo, dir).display());
    write_atomic(&repo.state_dir().join(CURRENT_SPEC), text.as_bytes())?;
    Ok(())
}

/// Whether `dir` is another spec than the current one (no current spec: it is not).
pub fn other_than_current(repo: &Repo, dir: &Path) -> Result<Option<PathBuf>, AutoError> {
    Ok(current_spec(repo)?.filter(|c| *c != key(repo, dir)))
}

/// Make `dir` the current spec. An owner's open period in the spec that was current ends there
/// (by the switch) and goes on in `dir`, so active time belongs to one spec. Returns the
/// period's new start when one moved.
pub fn switch_to(
    repo: &Repo,
    dir: &Path,
    owner: &str,
    timeout: Timeout,
    now: Timestamp,
) -> Result<Option<Timestamp>, AutoError> {
    let moved = match other_than_current(repo, dir)? {
        Some(old) => {
            let old_dir = repo.root.join(&old);
            if old_dir.join(crate::store::repo::SPEC_FILE).is_file() {
                let mut old_log = read_log(&old_dir)?;
                end_timed_out(&mut old_log, timeout, now);
                let ended = end(&mut old_log, owner, now, EndCause::Switch);
                if ended.is_some() {
                    write_log(&old_dir, &old_log)?;
                    let mut log = read_log(dir)?;
                    toggle_on(&mut log, owner, timeout, now);
                    write_log(dir, &log)?;
                }
                ended.map(|_| now)
            } else {
                None
            }
        }
        None => None,
    };
    set_current_spec(repo, dir)?;
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    #[test]
    fn toggling_on_while_active_resets_the_timeout() {
        let mut log = ActivityLog::default();
        assert_eq!(
            toggle_on(
                &mut log,
                "nikessel",
                Timeout::DEFAULT,
                t("2026-11-25T10:00:00Z")
            ),
            On::Started
        );
        assert_eq!(
            toggle_on(
                &mut log,
                "nikessel",
                Timeout::DEFAULT,
                t("2026-11-25T10:20:00Z")
            ),
            On::Renewed
        );
        let active = active_owners(&log, Timeout::DEFAULT, t("2026-11-25T10:45:00Z"));
        assert!(active.contains("nikessel"));
        assert_eq!(log.periods.len(), 1);
    }
}
