//! Automation through the library: ceilings with risk, the default mode, items above a lowered
//! ceiling, the reports, the code mode, the activity log and its checks.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

#[expect(
    dead_code,
    reason = "each test crate uses only some of the shared fixtures"
)]
mod fixtures;

use jiff::{SignedDuration, Timestamp};
use serde_json::json;
use spottor::auto::activity::{self, active_time};
use spottor::auto::ceiling::{CeilingSource, limits};
use spottor::auto::code_mode::{Recorded, hold_to_ceilings, record_code};
use spottor::auto::config::Timeout;
use spottor::auto::stats::on_behalf;
use spottor::diag::{Code, Diagnostic, Registry};
use spottor::model::activity::{ActivityLog, EndCause, Period, PeriodState};
use spottor::model::grade::Grade;
use spottor::model::history::WorkMode;
use spottor::model::history::{Author, Mode, Rung, WriteAct, WriteRecord};
use spottor::model::id::{AreaId, ItemId, RequirementId};
use spottor::model::kinds::{CodeRecord, ContentHash, OnBehalf, Risk, Selector};
use spottor::model::link::ParentId;
use spottor::model::policy::{Policies, Policy};
use spottor::model::setup::Layer;
use spottor::model::{ItemKind, Spec};
use spottor::store::Config;
use spottor::store::load::Outcome;
use spottor::write::{Touch, Transaction, TxError, Writer};

use fixtures::{Fixture, code, codes, mode, n, now, today};

fn person(mode: Option<Mode>) -> Writer {
    Writer {
        date: today(),
        mode,
        author: Author::Person {
            name: "nikessel".into(),
        },
        loosen: false,
        why: None,
        release: None,
    }
}

fn write(mode: Mode, act: WriteAct) -> WriteRecord {
    WriteRecord {
        date: today(),
        act,
        mode,
        author: Author::Person {
            name: "nikessel".into(),
        },
        why: None,
        release: None,
    }
}

fn t(s: &str) -> Timestamp {
    s.parse().unwrap()
}

/// Risk policies that set a ceiling alone.
fn ceilings(levels: &[(Risk, Rung)]) -> Policies {
    levels
        .iter()
        .map(|(r, c)| {
            let p = Policy {
                ceiling: Some(*c),
                ..Policy::default()
            };
            (*r, p)
        })
        .collect()
}

fn req() -> RequirementId {
    AreaId::new(code("CORE"), n(1))
}

/// One area CORE with a requirement CORE-R001 and a decision CORE-D001.
fn fixture() -> Fixture {
    let mut f = Fixture::new();
    f.area("CORE", &[]);
    let g = f.group(901);
    let need = f.need(901, &[g]);
    f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.decision("CORE", 1);
    f
}

fn open(f: &Fixture) -> (Config, Registry) {
    (
        Config::load(&f.repo(), &f.spec_dir()).unwrap(),
        Registry::standard(),
    )
}

/// Amend CORE-R001 at a mode, through the transaction.
fn amend_requirement(f: &Fixture, mode: Mode) -> Result<(), TxError> {
    let (config, registry) = open(f);
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now())?;
    tx.apply(&person(Some(mode)), |spec| {
        let id = req();
        spec.requirements.get_mut(&id).unwrap().core.title = "Renamed".into();
        Ok(vec![Touch::Item(
            ItemId::Requirement(id),
            WriteAct::Amended,
        )])
    })?
    .check(today())?
    .commit()?;
    Ok(())
}

#[test]
fn a_write_naming_no_mode_records_autonomous_whatever_the_working_mode() {
    let mut f = fixture();
    f.spec.file.autonomy.work = "recommend:agent_first".parse::<WorkMode>().unwrap();
    f.spec.file.autonomy.kinds.insert(
        ItemKind::Decision,
        Layer {
            ceiling: None,
            work: Some("options:owner_first".parse().unwrap()),
        },
    );
    f.save();
    let (config, registry) = open(&f);
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap();
    let d: ItemId = "CORE-D001".parse().unwrap();
    let dd = d.clone();
    tx.apply(&person(None), move |spec| {
        spec.core_mut(&dd).unwrap().title = "Renamed".into();
        Ok(vec![Touch::Item(dd, WriteAct::Amended)])
    })
    .unwrap()
    .check(today())
    .unwrap()
    .commit()
    .unwrap();
    let spec = f.loaded().spec;
    let writes = &spec.item(&d).unwrap().core().writes;
    assert_eq!(writes[0].mode, Mode::Autonomous);
}

/// The diagnostics of loading the spec once `file`'s autonomy setup is replaced.
fn load_with_autonomy(file: &str, autonomy: serde_json::Value) -> Vec<Diagnostic> {
    let f = fixture();
    f.save();
    let mut v: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&f.read(file)).unwrap();
    v.insert("autonomy".to_owned(), autonomy);
    f.write_raw(file, &serde_json::to_string_pretty(&v).unwrap());
    let d = match f.outcome() {
        Outcome::Loaded(l) => l.diagnostics,
        Outcome::Unreadable(d) => d,
    };
    // Written by hand here, so not in canonical form; only whether it reads matters.
    d.into_iter()
        .filter(|d| d.code != Code::NonCanonical)
        .collect()
}

fn assert_refused(file: &str, autonomy: serde_json::Value, says: &str) {
    let d = load_with_autonomy(file, autonomy);
    assert!(
        codes(&d).contains(&Code::MalformedFile) && d.iter().any(|d| d.message.contains(says)),
        "{file}, {says}: {d:?}"
    );
}

#[test]
fn a_setup_holds_no_default_mode() {
    let held = load_with_autonomy(
        "spec.json",
        json!({"ceiling": "autonomous", "work": "recommend:agent_first",
               "kinds": {"decision": {"ceiling": "recommend", "work": "options:owner_first"}}}),
    );
    assert_eq!(codes(&held), vec![], "{held:?}");
    let held = load_with_autonomy(
        "areas/CORE/area.json",
        json!({"ceiling": "options", "work": "facts_only"}),
    );
    assert_eq!(codes(&held), vec![], "{held:?}");
    assert_refused(
        "spec.json",
        json!({"ceiling": "autonomous", "work": "autonomous", "default": "autonomous"}),
        "autonomy/default`",
    );
    assert_refused(
        "spec.json",
        json!({"ceiling": "autonomous", "work": "autonomous",
               "kinds": {"decision": {"default": "autonomous"}}}),
        "autonomy/kinds/decision/default`",
    );
    assert_refused(
        "spec.json",
        json!({"ceiling": "autonomous", "default": "autonomous"}),
        "missing field `work`",
    );
    assert_refused(
        "areas/CORE/area.json",
        json!({"ceiling": "options", "default": "autonomous"}),
        "autonomy/default`",
    );
}

#[test]
fn context_takes_no_working_mode() {
    let held = load_with_autonomy(
        "spec.json",
        json!({"ceiling": "autonomous", "work": "autonomous", "context": {"ceiling": "options"}}),
    );
    assert_eq!(codes(&held), vec![], "{held:?}");
    for word in ["work", "default"] {
        assert_refused(
            "spec.json",
            json!({"ceiling": "autonomous", "work": "autonomous",
                   "context": {"ceiling": "options", word: "autonomous"}}),
            &format!("autonomy/context/{word}`"),
        );
    }
}

#[test]
fn the_risk_of_the_item_and_of_its_area_lower_the_ceiling() {
    let mut f = fixture();
    f.spec.file.policies = ceilings(&[
        (Risk::High, Rung::Recommend),
        (Risk::Critical, Rung::Options),
    ]);
    f.spec.requirements.get_mut(&req()).unwrap().risk = Risk::Critical;
    f.save();
    let l = limits(
        &f.spec,
        &Touch::Item(ItemId::Requirement(req()), WriteAct::Amended),
    );
    assert_eq!(l.resolved.ceiling, Rung::Options);
    assert_eq!(l.source, CeilingSource::ItemRisk(Risk::Critical));
    let err = amend_requirement(&f, mode("recommend:owner_first:kept")).unwrap_err();
    assert!(
        matches!(
            err,
            TxError::AboveCeiling {
                ceiling: Rung::Options,
                ..
            }
        ),
        "{err}"
    );
    amend_requirement(&f, mode("options:owner_first:kept")).unwrap();

    // A looser risk on the item does not lift the stricter ceiling of its area.
    let mut f = fixture();
    f.spec.file.policies = ceilings(&[
        (Risk::High, Rung::Recommend),
        (Risk::Critical, Rung::Options),
    ]);
    f.spec.areas.get_mut(&code("CORE")).unwrap().area.risk = Risk::Critical;
    f.spec.requirements.get_mut(&req()).unwrap().risk = Risk::High;
    let l = limits(
        &f.spec,
        &Touch::Item(ItemId::Requirement(req()), WriteAct::Amended),
    );
    assert_eq!(l.resolved.ceiling, Rung::Options);
    assert_eq!(l.source, CeilingSource::AreaRisk(Risk::Critical));

    // The area's risk holds for every item in it, the decision included.
    let mut f = fixture();
    f.spec.file.policies = ceilings(&[(Risk::High, Rung::Recommend)]);
    f.spec.areas.get_mut(&code("CORE")).unwrap().area.risk = Risk::High;
    let d: ItemId = "CORE-D001".parse().unwrap();
    let l = limits(&f.spec, &Touch::Item(d, WriteAct::Amended));
    assert_eq!(l.resolved.ceiling, Rung::Recommend);
    assert_eq!(l.source, CeilingSource::AreaRisk(Risk::High));
    // A risk with no policy leaves the setup's ceiling.
    let g: ItemId = "GROUP-901".parse().unwrap();
    let l = limits(&f.spec, &Touch::Item(g, WriteAct::Amended));
    assert_eq!(
        (l.resolved.ceiling, l.source),
        (Rung::Autonomous, CeilingSource::Setup)
    );
}

#[test]
fn an_item_written_above_a_lowered_ceiling_is_reported_until_reviewed() {
    let mut f = fixture();
    let core = &mut f.spec.requirements.get_mut(&req()).unwrap().core;
    core.writes = vec![write(Mode::Autonomous, WriteAct::Created)];
    f.save();
    assert!(
        !codes(&f.check()).contains(&Code::AboveCeiling),
        "within the ceiling"
    );

    // Lowering the ceiling is a write like any other: reported, not refused.
    let (config, registry) = open(&f);
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap();
    tx.apply(&person(Some(mode("facts_only"))), |spec| {
        spec.file.autonomy.ceiling = Rung::Recommend;
        Ok(vec![Touch::Setup(WriteAct::Setup)])
    })
    .unwrap()
    .check(today())
    .unwrap()
    .commit()
    .unwrap();
    let found = f.check();
    let above: Vec<_> = found
        .iter()
        .filter(|d| d.code == Code::AboveCeiling)
        .collect();
    assert_eq!(above.len(), 1, "{found:?}");
    assert!(above[0].message.contains("CORE-R001"));
    // A deferred review holds the warning back.
    f.spec.file.autonomy.ceiling = Rung::Recommend;
    f.spec
        .requirements
        .get_mut(&req())
        .unwrap()
        .core
        .deferrals
        .push(spottor::model::point::Deferral {
            act: spottor::model::point::Act::Review,
            until: spottor::model::point::Point::Date("2099-01-01".parse().unwrap()),
            reason: "It waits for the first users.".parse().unwrap(),
        });
    f.save();
    assert!(!codes(&f.check()).contains(&Code::AboveCeiling));

    // A review since clears it.
    let mut f2 = fixture();
    f2.spec.file.autonomy.ceiling = Rung::Recommend;
    f2.spec.requirements.get_mut(&req()).unwrap().core.writes = vec![
        write(Mode::Autonomous, WriteAct::Created),
        write(mode("recommend:owner_first:kept"), WriteAct::Reviewed),
    ];
    f2.save();
    assert!(!codes(&f2.check()).contains(&Code::AboveCeiling));
}

fn on_behalf_of(grade: &str) -> Option<OnBehalf> {
    Some(OnBehalf {
        of: "nikessel".into(),
        grade: grade.parse::<Grade>().unwrap(),
        why: "It follows the drafts.".into(),
    })
}

#[test]
fn decisions_taken_for_the_owner_are_listed_least_sure_first() {
    let mut f = fixture();
    f.decision("CORE", 2);
    f.decision("CORE", 3);
    f.decision("CORE", 4);
    let d = |i| AreaId::new(code("CORE"), n(i));
    f.spec.decisions.get_mut(&d(1)).unwrap().on_behalf = on_behalf_of("high/likely@2027-01-25");
    f.spec.decisions.get_mut(&d(2)).unwrap().on_behalf = on_behalf_of("low@2027-01-25");
    f.spec.decisions.get_mut(&d(3)).unwrap().on_behalf = on_behalf_of("high@2027-01-25");
    // CORE-D004 was the owner's own.
    let rows = on_behalf(&f.spec);
    let ids: Vec<String> = rows.iter().map(|r| r.id.to_string()).collect();
    assert_eq!(ids, ["CORE-D002", "CORE-D003", "CORE-D001"]);
    assert!(rows.iter().all(|r| r.of == "nikessel"));
}

#[test]
fn the_code_mode_is_recorded_and_held_to_the_ceiling() {
    let mut f = fixture();
    f.spec.file.policies = ceilings(&[(Risk::High, Rung::Recommend)]);
    f.spec.requirements.get_mut(&req()).unwrap().risk = Risk::High;
    f.save();
    let w = person(None);
    let sel = |s: &str| Selector::new(s).unwrap();
    let hash = ContentHash::parse("0123456789ab").unwrap();
    let name = |spec: &mut Spec, s: &str| {
        let r = spec.requirements.get_mut(&req()).unwrap();
        r.anchors.implementation.push(sel(s));
    };
    name(&mut f.spec, "src/a.rs");
    let declared = mode("recommend:agent_first:took");
    let r = record_code(
        &mut f.spec,
        &ItemId::Requirement(req()),
        &sel("src/a.rs"),
        hash.clone(),
        Some(&declared),
        &w,
    );
    assert_eq!(r, Recorded::New(declared));
    hold_to_ceilings(&f.spec, [&sel("src/a.rs")]).unwrap();
    // The record is kept in `code.json`.
    f.save();
    assert_eq!(
        f.loaded().spec.code[&sel("src/a.rs")].mode,
        mode("recommend:agent_first:took")
    );
    let mut spec = f.loaded().spec;
    // Linking again without a mode keeps the record's; declaring one changes it.
    let r = record_code(
        &mut spec,
        &ItemId::Requirement(req()),
        &sel("src/a.rs"),
        hash.clone(),
        None,
        &w,
    );
    assert_eq!(r, Recorded::Kept(mode("recommend:agent_first:took")));
    let r = record_code(
        &mut spec,
        &ItemId::Requirement(req()),
        &sel("src/a.rs"),
        hash.clone(),
        Some(&Mode::Autonomous),
        &w,
    );
    assert!(matches!(r, Recorded::Changed { .. }), "{r:?}");
    let err = hold_to_ceilings(&spec, [&sel("src/a.rs")]).unwrap_err();
    assert!(err.to_string().contains("above the ceiling"), "{err}");
    // New code with no mode declared: the setup's default.
    name(&mut spec, "src/b.rs");
    let r = record_code(
        &mut spec,
        &ItemId::Requirement(req()),
        &sel("src/b.rs"),
        hash,
        None,
        &w,
    );
    assert_eq!(r, Recorded::New(Mode::Autonomous));
}

#[test]
fn code_of_unknown_mode_under_a_lower_ceiling_is_reported_on_its_requirement() {
    let mut f = fixture();
    let sel = Selector::new("src/a.rs").unwrap();
    let r = f.spec.requirements.get_mut(&req()).unwrap();
    r.anchors.implementation.push(sel.clone());
    let record = CodeRecord {
        hash: ContentHash::parse("0123456789ab").unwrap(),
        mode: Mode::Unknown("written before spottor".into()),
    };
    f.spec.code.insert(sel.clone(), record);
    f.save();
    assert!(
        !codes(&f.check()).contains(&Code::UnknownModeUnderCeiling),
        "under an autonomous ceiling"
    );
    f.spec.file.autonomy.ceiling = Rung::Recommend;
    f.save();
    let found = f.check();
    let unknown: Vec<_> = found
        .iter()
        .filter(|d| d.code == Code::UnknownModeUnderCeiling)
        .collect();
    assert_eq!(unknown.len(), 1, "{found:?}");
    assert!(unknown[0].message.contains("CORE-R001 names src/a.rs"));
    // The write is not refused for it: the check places it.
    hold_to_ceilings(&f.spec, [&sel]).unwrap();
}

fn period(start: &str, state: PeriodState) -> Period {
    Period {
        owner: "nikessel".into(),
        start: t(start),
        state,
    }
}

fn ended(at: &str) -> PeriodState {
    PeriodState::Ended {
        at: t(at),
        by: EndCause::Toggle,
    }
}

#[test]
fn a_period_past_the_timeout_ends_as_timed_out() {
    let mut log = ActivityLog::default();
    activity::toggle_on(
        &mut log,
        "nikessel",
        Timeout::DEFAULT,
        t("2026-11-25T10:00:00Z"),
    );
    let n = activity::end_timed_out(&mut log, Timeout::DEFAULT, t("2026-11-25T11:00:00Z"));
    assert_eq!(n, 1);
    let p = log.periods.values().next().unwrap();
    assert_eq!(
        p.state,
        PeriodState::Ended {
            at: t("2026-11-25T10:30:00Z"),
            by: EndCause::Timeout
        }
    );
    // With the timeout off, a period stays open.
    let mut log = ActivityLog::default();
    activity::toggle_on(
        &mut log,
        "nikessel",
        Timeout::Off,
        t("2026-11-25T10:00:00Z"),
    );
    assert_eq!(
        activity::end_timed_out(&mut log, Timeout::Off, t("2026-11-26T10:00:00Z")),
        0
    );
}

#[test]
fn active_time_is_totalled_per_owner() {
    let mut log = ActivityLog::default();
    log.replace(period(
        "2026-11-25T10:00:00Z",
        ended("2026-11-25T10:45:00Z"),
    ));
    // Forgotten: counted to its timeout.
    log.replace(period(
        "2026-11-25T12:00:00Z",
        PeriodState::Open {
            renewed: t("2026-11-25T12:10:00Z"),
        },
    ));
    log.replace(Period {
        owner: "other".into(),
        start: t("2026-11-25T10:00:00Z"),
        state: ended("2026-11-25T10:05:00Z"),
    });
    let total = active_time(&log, Timeout::DEFAULT, t("2026-11-25T18:00:00Z"));
    assert_eq!(total["nikessel"], SignedDuration::from_mins(45 + 40));
    assert_eq!(total["other"], SignedDuration::from_mins(5));
}

#[test]
fn overlapping_periods_of_one_owner_are_reported() {
    let f = fixture();
    f.save();
    let mut log = ActivityLog::default();
    log.replace(period(
        "2026-11-25T10:00:00Z",
        ended("2026-11-25T11:00:00Z"),
    ));
    log.replace(period(
        "2026-11-25T11:00:00Z",
        ended("2026-11-25T11:30:00Z"),
    ));
    log.replace(Period {
        owner: "other".into(),
        start: t("2026-11-25T10:30:00Z"),
        state: ended("2026-11-25T10:40:00Z"),
    });
    f.write_raw("activity.log", &log.render().unwrap());
    assert!(
        !codes(&f.check()).contains(&Code::OverlappingPeriods),
        "back to back, and another owner's, do not overlap"
    );
    log.replace(period(
        "2026-11-25T10:50:00Z",
        ended("2026-11-25T11:10:00Z"),
    ));
    f.write_raw("activity.log", &log.render().unwrap());
    let found = f.check();
    let overlapping = found
        .iter()
        .filter(|d| d.code == Code::OverlappingPeriods)
        .count();
    assert_eq!(overlapping, 2, "{found:?}");
}

#[test]
fn a_malformed_activity_log_is_reported_and_not_written() {
    let f = fixture();
    f.save();
    f.write_raw("activity.log", "{\"period\": 1}\n");
    assert!(codes(&f.check()).contains(&Code::MalformedFile));
    let spec = f.loaded().spec;
    assert!(activity::readable(&spec.activity).is_err());
}

#[test]
fn a_wrong_activity_section_is_an_error() {
    let f = fixture();
    f.save();
    std::fs::write(
        f.root().join("spottor.toml"),
        "[activity]\ntimeout = \"soon\"\n",
    )
    .unwrap();
    assert!(codes(&f.check()).contains(&Code::ActivityConfig));
    std::fs::write(
        f.root().join("spottor.toml"),
        "[activity]\ntimeout = \"45m\"\nenforce = \"warn\"\n",
    )
    .unwrap();
    assert!(!codes(&f.check()).contains(&Code::ActivityConfig));
}

#[test]
fn a_union_merge_of_two_logs_keeps_every_period_once() {
    let mut ours = ActivityLog::default();
    ours.replace(period(
        "2026-11-25T10:00:00Z",
        PeriodState::Open {
            renewed: t("2026-11-25T10:00:00Z"),
        },
    ));
    let mut theirs = ours.clone();
    // Ours ended the period; theirs added another later.
    ours.replace(period(
        "2026-11-25T10:00:00Z",
        ended("2026-11-25T10:20:00Z"),
    ));
    theirs.replace(period(
        "2026-11-25T12:00:00Z",
        ended("2026-11-25T12:20:00Z"),
    ));
    let union = format!("{}{}", ours.render().unwrap(), theirs.render().unwrap());
    let merged = ActivityLog::parse(&union).unwrap();
    assert_eq!(merged.periods.len(), 2);
    assert!(
        merged
            .periods
            .values()
            .all(|p| matches!(p.state, PeriodState::Ended { .. }))
    );
}

#[test]
fn a_working_mode_loosens_where_it_raises_the_one_in_force() {
    use spottor::auto::loosen::loosenings;
    let mut f = fixture();
    f.spec.file.autonomy.work = "options:owner_first".parse().unwrap();
    f.spec.file.autonomy.ceiling = Rung::Recommend;
    let before = f.spec.clone();
    let with = |change: &dyn Fn(&mut Spec)| {
        let mut after = before.clone();
        change(&mut after);
        loosenings(&before, &after)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    fn area(s: &mut Spec) -> &mut spottor::model::setup::AreaAutonomy {
        &mut s.areas.get_mut(&code("CORE")).unwrap().area.autonomy
    }
    // An area's own working mode above the spec's loosens; one below it does not.
    assert_eq!(
        with(&|s| area(s).work = Some("autonomous".parse().unwrap())),
        ["the working mode of area CORE, unset to autonomous"]
    );
    assert!(with(&|s| area(s).work = Some(WorkMode::FactsOnly)).is_empty());
    // A ceiling raised where a stricter layer holds still loosens: it holds once that layer goes.
    let mut tight = before.clone();
    area(&mut tight).ceiling = Some(Rung::Options);
    let mut raised = tight.clone();
    area(&mut raised).ceiling = Some(Rung::Autonomous);
    assert_eq!(
        loosenings(&tight, &raised)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["the ceiling of area CORE, options to autonomous"]
    );
    // A new area's ceiling is a layer more, and loosens nothing.
    assert!(loosenings(&Spec::new(before.file.clone()), &before).is_empty());
}
