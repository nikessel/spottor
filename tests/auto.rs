//! Automation through the library: ceilings with risk, the default mode, items above a lowered
//! ceiling, the reports, the code mode, the activity log and its checks.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test helpers fail loudly

mod fixtures;

use std::collections::BTreeMap;

use jiff::{SignedDuration, Timestamp};
use spottor::auto::activity::{self, active_time};
use spottor::auto::ceiling::{CeilingSource, limits};
use spottor::auto::code_mode::{Recorded, hold_to_ceilings, record_code};
use spottor::auto::config::Timeout;
use spottor::auto::stats::{costs, on_behalf};
use spottor::diag::{Code, Registry};
use spottor::model::activity::{ActivityLog, EndCause, Period, PeriodState};
use spottor::model::grade::Grade;
use spottor::model::history::{Author, Mode, Order, Rung, WriteAct, WriteRecord};
use spottor::model::id::{AreaId, ItemId, RequirementId};
use spottor::model::kinds::{CodeRecord, ContentHash, OnBehalf, Risk, Selector};
use spottor::model::lifecycle::{Lifecycle, RetireCause};
use spottor::model::link::ParentId;
use spottor::model::setup::Overrides;
use spottor::model::{ItemKind, Spec};
use spottor::store::Config;
use spottor::write::{Touch, Transaction, TxError, Writer};

use fixtures::{Fixture, code, codes, n, today};

fn person(mode: Option<Mode>) -> Writer {
    Writer {
        date: today(),
        mode,
        author: Author::Person {
            name: "nikessel".into(),
        },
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
    }
}

fn t(s: &str) -> Timestamp {
    s.parse().unwrap()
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
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false)?;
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
fn a_write_naming_no_mode_records_the_default_of_its_kind() {
    let mut f = fixture();
    f.spec.file.autonomy.kinds.insert(
        ItemKind::Decision,
        Overrides {
            default: Some(Mode::Recommend(Order::AgentFirst)),
            ceiling: None,
        },
    );
    f.save();
    let (config, registry) = open(&f);
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false).unwrap();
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
    assert_eq!(writes[0].mode, Mode::Recommend(Order::AgentFirst));
}

#[test]
fn the_risk_of_the_item_and_of_its_area_lower_the_ceiling() {
    let mut f = fixture();
    f.spec.file.risk_binding = BTreeMap::from([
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
    let err = amend_requirement(&f, Mode::Recommend(Order::HumanFirst)).unwrap_err();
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
    amend_requirement(&f, Mode::Options(Order::HumanFirst)).unwrap();

    // A looser risk on the item does not lift the stricter ceiling of its area.
    let mut f = fixture();
    f.spec.file.risk_binding = BTreeMap::from([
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
    f.spec.file.risk_binding = BTreeMap::from([(Risk::High, Rung::Recommend)]);
    f.spec.areas.get_mut(&code("CORE")).unwrap().area.risk = Risk::High;
    let d: ItemId = "CORE-D001".parse().unwrap();
    let l = limits(&f.spec, &Touch::Item(d, WriteAct::Amended));
    assert_eq!(l.resolved.ceiling, Rung::Recommend);
    assert_eq!(l.source, CeilingSource::AreaRisk(Risk::High));
    // A risk with no binding leaves the setup's ceiling.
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
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false).unwrap();
    tx.apply(&person(Some(Mode::FactsOnly)), |spec| {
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
        write(Mode::Recommend(Order::HumanFirst), WriteAct::Reviewed),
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
fn decisions_taken_for_a_human_are_listed_least_sure_first() {
    let mut f = fixture();
    f.decision("CORE", 2);
    f.decision("CORE", 3);
    f.decision("CORE", 4);
    let d = |i| AreaId::new(code("CORE"), n(i));
    f.spec.decisions.get_mut(&d(1)).unwrap().on_behalf = on_behalf_of("high/likely@2027-01-25");
    f.spec.decisions.get_mut(&d(2)).unwrap().on_behalf = on_behalf_of("low@2027-01-25");
    f.spec.decisions.get_mut(&d(3)).unwrap().on_behalf = on_behalf_of("high@2027-01-25");
    // CORE-D004 was the human's own.
    let rows = on_behalf(&f.spec);
    let ids: Vec<String> = rows.iter().map(|r| r.id.to_string()).collect();
    assert_eq!(ids, ["CORE-D002", "CORE-D003", "CORE-D001"]);
    assert!(rows.iter().all(|r| r.of == "nikessel"));
}

#[test]
fn the_cost_report_totals_items_per_mode_with_the_share_changed() {
    let mut f = fixture();
    let g = f.group(902);
    f.need(902, &[g]);
    let auto = |act| write(Mode::Autonomous, act);
    let options = |act| write(Mode::Options(Order::HumanFirst), act);
    let spec: &mut Spec = &mut f.spec;
    let r = req();
    spec.requirements.get_mut(&r).unwrap().core.writes =
        vec![auto(WriteAct::Created), options(WriteAct::Amended)];
    let d = AreaId::new(code("CORE"), n(1));
    spec.decisions.get_mut(&d).unwrap().core.writes = vec![auto(WriteAct::Created)];
    let need: spottor::model::id::NeedId = "NEED-902".parse().unwrap();
    let need = spec.needs.get_mut(&need).unwrap();
    need.core.writes = vec![options(WriteAct::Created), options(WriteAct::Status)];
    need.core.status = Lifecycle::Retired {
        since: today(),
        cause: RetireCause::Deleted,
    };
    let c = costs(spec);
    let a = &c.modes["autonomous"];
    assert_eq!((a.items, a.amended, a.changed), (2, 1, 1));
    assert_eq!(a.share_changed(), Some(50));
    let o = &c.modes["options:human_first"];
    assert_eq!((o.items, o.retired_total(), o.changed), (1, 1, 1));
    assert_eq!(o.retired["deleted"], 1);
    // Groups and the first need were made with no recorded write.
    assert_eq!(c.unrecorded, 3);
}

#[test]
fn the_code_mode_is_recorded_and_held_to_the_ceiling() {
    let mut f = fixture();
    f.spec.file.risk_binding = BTreeMap::from([(Risk::High, Rung::Recommend)]);
    f.spec.requirements.get_mut(&req()).unwrap().risk = Risk::High;
    f.save();
    let w = person(None);
    let sel = |s: &str| Selector(s.into());
    let hash = ContentHash::parse("0123456789ab").unwrap();
    let name = |spec: &mut Spec, s: &str| {
        let r = spec.requirements.get_mut(&req()).unwrap();
        r.anchors.implementation.push(sel(s));
    };
    name(&mut f.spec, "src/a.rs");
    let declared = Mode::Recommend(Order::AgentFirst);
    let r = record_code(
        &mut f.spec,
        &req(),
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
        Mode::Recommend(Order::AgentFirst)
    );
    let mut spec = f.loaded().spec;
    // Linking again without a mode keeps the record's; declaring one changes it.
    let r = record_code(&mut spec, &req(), &sel("src/a.rs"), hash.clone(), None, &w);
    assert_eq!(r, Recorded::Kept(Mode::Recommend(Order::AgentFirst)));
    let r = record_code(
        &mut spec,
        &req(),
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
    let r = record_code(&mut spec, &req(), &sel("src/b.rs"), hash, None, &w);
    assert_eq!(r, Recorded::New(spec.file.autonomy.default.clone()));
}

#[test]
fn the_totals_of_modes_count_the_code_of_each_mode() {
    let mut f = fixture();
    for (s, mode) in [
        ("src/a.rs", Mode::Autonomous),
        ("src/b.rs", Mode::Autonomous),
        ("tests/a.rs::t", Mode::FactsOnly),
        ("old.rs", Mode::Unknown("written before spottor".into())),
    ] {
        let record = CodeRecord {
            hash: ContentHash::parse("0123456789ab").unwrap(),
            mode,
        };
        f.spec.code.insert(Selector(s.into()), record);
    }
    let c = costs(&f.spec);
    assert_eq!(c.code["autonomous"], 2);
    assert_eq!(c.code["facts_only"], 1);
    assert_eq!(c.code["unknown"], 1);
}

fn period(start: &str, state: PeriodState) -> Period {
    Period {
        human: "nikessel".into(),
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
fn active_time_is_totalled_per_human() {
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
        human: "other".into(),
        start: t("2026-11-25T10:00:00Z"),
        state: ended("2026-11-25T10:05:00Z"),
    });
    let total = active_time(&log, Timeout::DEFAULT, t("2026-11-25T18:00:00Z"));
    assert_eq!(total["nikessel"], SignedDuration::from_mins(45 + 40));
    assert_eq!(total["other"], SignedDuration::from_mins(5));
}

#[test]
fn overlapping_periods_of_one_human_are_reported() {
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
        human: "other".into(),
        start: t("2026-11-25T10:30:00Z"),
        state: ended("2026-11-25T10:40:00Z"),
    });
    f.write_raw("activity.log", &log.render().unwrap());
    assert!(
        !codes(&f.check()).contains(&Code::OverlappingPeriods),
        "back to back, and another human's, do not overlap"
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
