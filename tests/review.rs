//! Review: due items and their causes, events and backstops, deferrals, weak grounds, and the
//! review, defer and fire commands end to end.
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

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use fixtures::{Fixture, code, n, today};
use jiff::civil::Date;
use spottor::diag::{Code, Ctx, Diagnostic, Level, Registry, Subject};
use spottor::model::dictionary::{Term, TermKind, TermStatus};
use spottor::model::grade::Grade;
use spottor::model::id::{AreaId, AssumptionId, DecisionId, ItemId, RequirementId};
use spottor::model::kinds::{Assumption, Verdict};
use spottor::model::link::{ParentId, TermName};
use spottor::model::point::{Act, DeferTarget, Deferral, Event, EventName, NamedEvent, Point};
use spottor::model::text::NonEmptyText;
use spottor::review::deferral::{Holder, deferred};
use spottor::review::points::Clock;
use spottor::store::Config;

// ---------------------------------------------------------------- fixtures

struct Ids {
    req: RequirementId,
    dec: DecisionId,
    asm: AssumptionId,
}

fn date(s: &str) -> Date {
    s.parse().unwrap()
}

fn assumption(fx: &mut Fixture, i: u32, grade: &str) -> AssumptionId {
    let id = AreaId::new(code("CORE"), n(i));
    fx.spec.assumptions.insert(
        id.clone(),
        Assumption {
            core: fixtures::core(format!("assumption {i}")),
            statement: "Users run it daily.".into(),
            grade: grade.parse::<Grade>().unwrap(),
            signpost: "A user says otherwise.".into(),
            verdict: Verdict::Open,
        },
    );
    id
}

/// CORE-R001 (refines NEED-001) cites CORE-D001, whose grounds cite CORE-A001.
fn base() -> (Fixture, Ids) {
    let mut fx = Fixture::new();
    fx.area("CORE", &[]);
    let g = fx.group(1);
    let need = fx.need(1, &[g]);
    let asm = assumption(&mut fx, 1, "high/likely@2027-06-01");
    let dec = fx.decision("CORE", 1);
    let pin = fx.pin(&ItemId::Assumption(asm.clone()));
    fx.spec
        .decisions
        .get_mut(&dec)
        .unwrap()
        .grounds
        .assumptions
        .insert(asm.clone(), pin);
    let req = fx.requirement("CORE", 1, ParentId::Need(need), &[]);
    fx.cite(&req, &dec);
    // These tests are about review, not the language: its checks are allowed.
    fs::write(
        fx.root().join("spottor.toml"),
        "[lints]\nlang = \"allow\"\n",
    )
    .unwrap();
    (fx, Ids { req, dec, asm })
}

fn config(fx: &Fixture) -> Config {
    Config::load(&fx.repo(), &fx.spec_dir()).unwrap()
}

/// Run every check on a date, with the configuration on disk; codes it allows are dropped.
fn check_on(fx: &Fixture, on: Date) -> Vec<Diagnostic> {
    let config = config(fx);
    let repo = fx.repo();
    let ctx = Ctx {
        today: on,
        spec_dir: Path::new("spec"),
        config: &config,
        repo: &repo,
    };
    Registry::standard()
        .run(&fx.spec, &ctx)
        .into_iter()
        .filter(|d| config.lints.level(d.code) != spottor::diag::Level::Allow)
        .collect()
}

fn with(d: &[Diagnostic], code: Code) -> Vec<&Diagnostic> {
    d.iter().filter(|d| d.code == code).collect()
}

fn due_for(d: &[Diagnostic], id: &ItemId) -> Option<String> {
    d.iter()
        .find(|d| d.code == Code::DueForReview && d.subject == Subject::Item(id.clone()))
        .map(|d| d.message.clone())
}

fn deferral(act: Act, until: Point) -> Deferral {
    Deferral {
        act,
        until,
        reason: "It waits for the first users.".parse().unwrap(),
    }
}

fn named(fx: &mut Fixture, name: &str, backstop: &str, fired: Option<&str>) -> Point {
    let name = EventName::parse(name).unwrap();
    fx.spec.file.events.insert(
        name.clone(),
        NamedEvent {
            how_you_will_know: NonEmptyText::new("A user opens an issue.").unwrap(),
            backstop: date(backstop),
            fired: fired.map(date),
        },
    );
    Point::Event(Event::Named { name })
}

// ---------------------------------------------------------------- due

#[test]
fn a_spec_whose_pins_are_current_has_nothing_due() {
    let (fx, _) = base();
    let d = check_on(&fx, today());
    assert!(with(&d, Code::DueForReview).is_empty(), "{d:?}");
    assert!(d.is_empty(), "{d:?}");
}

#[test]
fn a_changed_citation_makes_the_citing_item_due() {
    let (mut fx, ids) = base();
    fx.spec.decisions.get_mut(&ids.dec).unwrap().ruling = "We do it otherwise.".into();
    let d = check_on(&fx, today());
    let msg = due_for(&d, &ItemId::Requirement(ids.req.clone())).expect("requirement due");
    assert!(msg.contains("CORE-D001 has a new revision"), "{msg}");
    // The decision itself cites nothing that changed.
    assert_eq!(due_for(&d, &ItemId::Decision(ids.dec)), None);
}

#[test]
fn a_changed_term_makes_each_item_using_it_due() {
    let (mut fx, ids) = base();
    let term = TermName::parse("backstop").unwrap();
    let mut t = Term {
        kind: TermKind::Noun { plural: None },
        definition: "A date by which a wait ends.".into(),
        status: TermStatus::Approved,
    };
    let entry = fx.spec.areas.get_mut(&code("CORE")).unwrap();
    entry.dictionary.insert(term.clone(), t.clone());
    let req = fx.spec.requirements.get_mut(&ids.req).unwrap();
    req.cites.terms.insert(term.clone(), t.revision());
    assert!(
        due_for(
            &check_on(&fx, today()),
            &ItemId::Requirement(ids.req.clone())
        )
        .is_none()
    );
    t.definition = "An event that fires by itself at a date.".into();
    fx.spec
        .areas
        .get_mut(&code("CORE"))
        .unwrap()
        .dictionary
        .insert(term, t);
    let msg = due_for(&check_on(&fx, today()), &ItemId::Requirement(ids.req)).expect("due");
    assert!(msg.contains("term `backstop` has a new revision"), "{msg}");
}

#[test]
fn a_fallen_grade_makes_the_citing_item_due() {
    let (mut fx, ids) = base();
    fx.spec.assumptions.get_mut(&ids.asm).unwrap().grade = "medium@2027-06-01".parse().unwrap();
    let msg = due_for(&check_on(&fx, today()), &ItemId::Decision(ids.dec)).expect("due");
    assert!(
        msg.contains("the grade of CORE-A001 fell from high/likely to medium"),
        "{msg}"
    );
}

#[test]
fn a_citation_of_a_graded_item_that_pins_no_grade_is_due() {
    let (mut fx, ids) = base();
    let pin = fx
        .spec
        .decisions
        .get_mut(&ids.dec)
        .unwrap()
        .grounds
        .assumptions
        .get_mut(&ids.asm)
        .unwrap();
    pin.grade = None;
    let msg = due_for(&check_on(&fx, today()), &ItemId::Decision(ids.dec.clone())).expect("due");
    assert!(
        msg.contains("the grade of CORE-A001 is not pinned"),
        "{msg}"
    );
}

#[test]
fn a_risen_grade_brings_nothing_back() {
    let (mut fx, ids) = base();
    let asm = fx.spec.assumptions.get_mut(&ids.asm).unwrap();
    let before = spottor::model::kinds::Item::revision(&*asm);
    asm.grade = "very_high/very_likely@2027-06-01".parse().unwrap();
    assert_eq!(spottor::model::kinds::Item::revision(&*asm), before);
    assert_eq!(
        due_for(&check_on(&fx, today()), &ItemId::Decision(ids.dec.clone())),
        None
    );
    // A fall afterwards is measured against the grade the citer read, not the risen one.
    fx.spec.assumptions.get_mut(&ids.asm).unwrap().grade =
        "high/likely@2027-06-01".parse().unwrap();
    assert_eq!(
        due_for(&check_on(&fx, today()), &ItemId::Decision(ids.dec.clone())),
        None
    );
    fx.spec.assumptions.get_mut(&ids.asm).unwrap().grade =
        "high/about_as_likely_as_not@2027-06-01".parse().unwrap();
    let msg = due_for(&check_on(&fx, today()), &ItemId::Decision(ids.dec)).expect("due");
    assert!(msg.contains("fell from high/likely"), "{msg}");
}

#[test]
fn a_report_grade_is_not_part_of_its_revision() {
    let mut rep = spottor::model::kinds::Report {
        core: fixtures::core("report 1".into()),
        file: "r.md".into(),
        grade: "medium@2027-06-01".parse().unwrap(),
        content: spottor::model::revision::Revision::of_bytes(b"# Findings"),
    };
    let before = spottor::model::kinds::Item::revision(&rep);
    rep.grade = "very_high/virtually_certain@2027-06-01".parse().unwrap();
    assert_eq!(spottor::model::kinds::Item::revision(&rep), before);
}

#[test]
fn a_rephrase_is_marked_on_the_due_citation() {
    let (mut fx, ids) = base();
    let dec = fx.spec.decisions.get_mut(&ids.dec).unwrap();
    let before = spottor::model::kinds::Item::revision(&*dec);
    dec.ruling = "We do it like so.".into();
    let after = spottor::model::kinds::Item::revision(&*dec);
    dec.core.review.mark_rephrase(before, after);
    let msg = due_for(&check_on(&fx, today()), &ItemId::Requirement(ids.req)).expect("due");
    assert!(
        msg.contains("CORE-D001 was rephrased (wording only)"),
        "{msg}"
    );
}

/// Rewrite a saved file with one field taken out of its JSON.
fn cut(fx: &Fixture, rel: &str, take: impl FnOnce(&mut serde_json::Value)) {
    let mut v: serde_json::Value = serde_json::from_str(&fx.read(rel)).unwrap();
    take(&mut v);
    fx.write_raw(rel, &serde_json::to_string_pretty(&v).unwrap());
}

fn malformed(fx: &Fixture, rel: &str) -> bool {
    let at = Path::new("spec").join(rel);
    fx.check()
        .iter()
        .any(|d| d.code == Code::MalformedFile && d.path.as_deref() == Some(at.as_path()))
}

#[test]
fn a_grade_does_not_load_without_its_review_point() {
    let (fx, _) = base();
    fx.save();
    let rel = "areas/CORE/assumptions/001.json";
    assert!(!malformed(&fx, rel));
    cut(&fx, rel, |v| {
        v["grade"].as_object_mut().unwrap().remove("review");
    });
    assert!(malformed(&fx, rel));
}

#[test]
fn a_grade_whose_review_point_came_is_due() {
    let (fx, ids) = base();
    let id = ItemId::Assumption(ids.asm);
    assert!(due_for(&check_on(&fx, date("2027-05-31")), &id).is_none());
    let msg = due_for(&check_on(&fx, date("2027-06-01")), &id).expect("due");
    assert!(msg.contains("2027-06-01 passed"), "{msg}");
}

#[test]
fn a_deferral_does_not_load_without_its_point_or_its_reason() {
    let (mut fx, ids) = base();
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals
        .push(deferral(Act::Build, Point::Date(date("2027-01-25"))));
    fx.save();
    let rel = "areas/CORE/requirements/001.json";
    let good = fx.read(rel);
    assert!(!malformed(&fx, rel));
    for field in ["until", "reason"] {
        fx.write_raw(rel, &good);
        cut(&fx, rel, |v| {
            v["deferrals"][0].as_object_mut().unwrap().remove(field);
        });
        assert!(malformed(&fx, rel), "{field}");
    }
    for blank in ["", "  "] {
        fx.write_raw(rel, &good);
        cut(&fx, rel, |v| v["deferrals"][0]["reason"] = blank.into());
        assert!(malformed(&fx, rel), "{blank:?}");
    }
}

#[test]
fn a_deferral_that_came_back_makes_its_item_due_until_acted_on() {
    let (mut fx, ids) = base();
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals
        .push(deferral(Act::Build, Point::Date(date("2027-01-25"))));
    let id = ItemId::Requirement(ids.req);
    assert!(due_for(&check_on(&fx, date("2027-01-24")), &id).is_none());
    for later in ["2027-01-25", "2027-09-01"] {
        let msg = due_for(&check_on(&fx, date(later)), &id).expect("due");
        assert!(msg.contains("its deferred build came back"), "{msg}");
    }
}

#[test]
fn a_deferral_back_longer_than_escalate_after_is_an_error() {
    let (mut fx, ids) = base();
    let p = named(&mut fx, "second-user", "2027-06-01", Some("2027-02-01"));
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals = vec![deferral(Act::Build, Point::Date(date("2027-01-25")))];
    fx.spec.decisions.get_mut(&ids.dec).unwrap().core.deferrals = vec![
        deferral(Act::Decide, p),
        // A grade reached has no known date, so it never turns.
        deferral(
            Act::Review,
            Point::Event(Event::GradeReaches {
                item: ItemId::Assumption(ids.asm.clone()),
                confidence: spottor::model::grade::Confidence::Low,
            }),
        ),
    ];
    let overdue = |fx: &Fixture, on: &str| -> Vec<String> {
        with(&check_on(fx, date(on)), Code::DeferralOverdue)
            .iter()
            .map(|d| d.message.clone())
            .collect()
    };
    // Off by default: the item is only due.
    assert_eq!(overdue(&fx, "2028-01-01"), Vec::<String>::new());
    fs::write(
        fx.root().join("spottor.toml"),
        "[lints]\nlang = \"allow\"\n[review]\nescalate_after = \"2w\"\n",
    )
    .unwrap();
    assert_eq!(overdue(&fx, "2027-02-07"), Vec::<String>::new());
    let at = overdue(&fx, "2027-02-08");
    assert_eq!(at.len(), 1, "{at:?}");
    assert!(
        at[0].contains("the deferred build of CORE-R001 came back on 2027-01-25, 2w or more ago"),
        "{at:?}"
    );
    let at = overdue(&fx, "2027-02-15");
    assert_eq!(at.len(), 2, "{at:?}");
    assert!(
        at.iter()
            .any(|m| m.contains("deferred decide of CORE-D001 came back on 2027-02-01")),
        "{at:?}"
    );
    assert_eq!(
        Code::DeferralOverdue.default_level(),
        spottor::diag::Level::Deny
    );
}

// ---------------------------------------------------------------- events and backstops

#[test]
fn a_fired_event_brings_back_each_item_waiting_on_it() {
    let (mut fx, ids) = base();
    let p = named(&mut fx, "second-user", "2027-06-01", None);
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals
        .push(deferral(Act::Build, p.clone()));
    fx.spec.assumptions.get_mut(&ids.asm).unwrap().grade.review = p;
    let req = ItemId::Requirement(ids.req.clone());
    let asm = ItemId::Assumption(ids.asm.clone());
    let d = check_on(&fx, today());
    assert!(
        due_for(&d, &req).is_none() && due_for(&d, &asm).is_none(),
        "{d:?}"
    );
    let name = EventName::parse("second-user").unwrap();
    fx.spec.file.events.get_mut(&name).unwrap().fired = Some(date("2026-12-01"));
    let d = check_on(&fx, date("2026-12-01"));
    for id in [&req, &asm] {
        let msg = due_for(&d, id).expect("due");
        assert!(msg.contains("event `second-user` happened"), "{msg}");
    }
}

#[test]
fn a_backstop_fires_its_event_when_its_date_passes() {
    let (mut fx, ids) = base();
    let p = named(&mut fx, "second-user", "2027-06-01", None);
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals
        .push(deferral(Act::Build, p.clone()));
    let req = ItemId::Requirement(ids.req);
    assert!(due_for(&check_on(&fx, date("2027-05-31")), &req).is_none());
    let msg = due_for(&check_on(&fx, date("2027-06-01")), &req).expect("due");
    assert!(
        msg.contains("the backstop of `second-user` (2027-06-01) passed unfired"),
        "{msg}"
    );
    // The clock says the same of the point itself.
    assert!(Clock::new(&fx.spec, date("2027-06-01")).came(&p).is_some());
}

#[test]
fn a_chain_ends_at_the_review_point_of_the_grade_it_waits_on() {
    let (mut fx, ids) = base();
    // The requirement waits for the assumption to reach very high confidence; the assumption's
    // own review point (2027-06-01) bounds that wait.
    let until = Point::Event(Event::GradeReaches {
        item: ItemId::Assumption(ids.asm.clone()),
        confidence: spottor::model::grade::Confidence::VeryHigh,
    });
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals
        .push(deferral(Act::Build, until));
    let d = check_on(&fx, today());
    assert!(with(&d, Code::ChainWithoutBackstop).is_empty(), "{d:?}");
    let msg = due_for(
        &check_on(&fx, date("2027-06-01")),
        &ItemId::Requirement(ids.req),
    )
    .expect("due by the bound");
    assert!(msg.contains("its bound came"), "{msg}");
}

#[test]
fn a_chain_without_a_backstop_is_reported() {
    let (mut fx, ids) = base();
    // An undeclared named event, and a wait on a requirement that holds no point of its own.
    let undeclared = Point::Event(Event::Named {
        name: EventName::parse("someday").unwrap(),
    });
    let on_req = Point::Event(Event::Reaches {
        item: ItemId::Requirement(ids.req.clone()),
        state: spottor::model::point::StateReached::Active,
    });
    fx.spec
        .decisions
        .get_mut(&ids.dec)
        .unwrap()
        .core
        .deferrals
        .extend([
            deferral(Act::Decide, undeclared),
            deferral(Act::Review, on_req),
        ]);
    let d = check_on(&fx, today());
    let chains = with(&d, Code::ChainWithoutBackstop);
    assert_eq!(chains.len(), 2, "{d:?}");
    assert!(
        chains
            .iter()
            .any(|c| c.message.contains("event `someday` is not declared")),
        "{chains:?}"
    );
    assert!(
        chains
            .iter()
            .any(|c| c.message.contains("no event in it is bounded by a date")),
        "{chains:?}"
    );
}

#[test]
fn a_cycle_of_events_is_reported_through_each_event() {
    let (mut fx, ids) = base();
    let req = DeferTarget::Item(ItemId::Requirement(ids.req.clone()));
    let dec = DeferTarget::Item(ItemId::Decision(ids.dec.clone()));
    let back = |target: DeferTarget| {
        Point::Event(Event::DeferralBack {
            target,
            act: Act::Decide,
        })
    };
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals = vec![deferral(Act::Decide, back(dec))];
    fx.spec.decisions.get_mut(&ids.dec).unwrap().core.deferrals =
        vec![deferral(Act::Decide, back(req))];
    let d = check_on(&fx, today());
    let chains = with(&d, Code::ChainWithoutBackstop);
    assert_eq!(chains.len(), 2, "{d:?}");
    assert!(
        chains[0].message.contains("loops back through"),
        "{chains:?}"
    );
    // A loop never comes back by itself.
    assert!(
        due_for(
            &check_on(&fx, date("2030-01-01")),
            &ItemId::Requirement(ids.req)
        )
        .is_none()
    );
}

// ---------------------------------------------------------------- weak grounds

#[test]
fn weak_grounds_wait_or_say_why() {
    let (mut fx, ids) = base();
    fx.spec.assumptions.get_mut(&ids.asm).unwrap().grade = "low@2027-01-01".parse().unwrap();
    let pin = fx.pin(&ItemId::Assumption(ids.asm.clone()));
    fx.spec
        .decisions
        .get_mut(&ids.dec)
        .unwrap()
        .grounds
        .assumptions
        .insert(ids.asm.clone(), pin);
    let weak = |fx: &Fixture| with(&check_on(fx, today()), Code::WeakGrounds).len();
    assert_eq!(weak(&fx), 1);

    // Waiting for the grade to reach the level is enough.
    let mut waiting = Fixture {
        dir: tempfile::tempdir().unwrap(),
        spec: fx.spec.clone(),
    };
    fs::create_dir(waiting.dir.path().join(".git")).unwrap();
    waiting
        .spec
        .decisions
        .get_mut(&ids.dec)
        .unwrap()
        .core
        .deferrals
        .push(deferral(
            Act::Decide,
            Point::Event(Event::GradeReaches {
                item: ItemId::Assumption(ids.asm.clone()),
                confidence: spottor::model::grade::Confidence::Medium,
            }),
        ));
    assert_eq!(weak(&waiting), 0);

    // So is a reason.
    let dec = fx.spec.decisions.get_mut(&ids.dec).unwrap();
    dec.core.review.weak_grounds.insert(
        ItemId::Assumption(ids.asm.clone()),
        "Nothing better is known yet.".into(),
    );
    assert_eq!(weak(&fx), 0);
}

#[test]
fn the_configuration_sets_where_grounds_turn_weak_and_their_level() {
    let (mut fx, ids) = base();
    fx.spec.assumptions.get_mut(&ids.asm).unwrap().grade = "medium@2027-01-01".parse().unwrap();
    let pin = fx.pin(&ItemId::Assumption(ids.asm.clone()));
    fx.spec
        .decisions
        .get_mut(&ids.dec)
        .unwrap()
        .grounds
        .assumptions
        .insert(ids.asm, pin);
    assert!(with(&check_on(&fx, today()), Code::WeakGrounds).is_empty());
    fs::write(
        fx.root().join("spottor.toml"),
        "[review]\nweak_below = \"high\"\n[lints]\nweak-grounds = \"deny\"\n",
    )
    .unwrap();
    assert_eq!(with(&check_on(&fx, today()), Code::WeakGrounds).len(), 1);
    assert_eq!(config(&fx).lints.level(Code::WeakGrounds), Level::Deny);
}

// ---------------------------------------------------------------- deferral

fn refine_warnings(spec: &spottor::model::Spec, _: &Ctx<'_>) -> Vec<Diagnostic> {
    spec.requirements
        .keys()
        .map(|id| {
            Diagnostic::new(
                Code::NeedWithoutGroup,
                Subject::Item(ItemId::Requirement(id.clone())),
                "nothing refines it",
            )
            .about(Act::Refine)
        })
        .chain(std::iter::once(
            Diagnostic::new(Code::NeedWithoutGroup, Subject::Spec, "about nothing")
                .about(Act::Refine),
        ))
        .collect()
}

#[test]
fn a_deferred_act_holds_back_its_warnings_and_no_other() {
    let (mut fx, ids) = base();
    fx.save();
    let mut r = Registry::new();
    r.register("refine", refine_warnings);
    let run = |fx: &Fixture, on: &str| {
        let config = config(fx);
        let repo = fx.repo();
        let ctx = Ctx {
            today: date(on),
            spec_dir: Path::new("spec"),
            config: &config,
            repo: &repo,
        };
        r.run(&fx.spec, &ctx).len()
    };
    assert_eq!(run(&fx, "2026-11-25"), 2);
    let core = &mut fx.spec.requirements.get_mut(&ids.req).unwrap().core;
    core.deferrals
        .push(deferral(Act::Build, Point::Date(date("2027-01-25"))));
    assert_eq!(
        run(&fx, "2026-11-25"),
        2,
        "a deferred build holds back no refine warning"
    );
    let core = &mut fx.spec.requirements.get_mut(&ids.req).unwrap().core;
    core.deferrals
        .push(deferral(Act::Refine, Point::Date(date("2027-01-25"))));
    assert_eq!(run(&fx, "2026-11-25"), 1);
    assert_eq!(
        run(&fx, "2027-01-25"),
        2,
        "back once the deferral comes back"
    );
    // An error is never held back.
    fs::write(
        fx.root().join("spottor.toml"),
        "[lints]\nlang = \"allow\"\nM009 = \"deny\"\n",
    )
    .unwrap();
    assert_eq!(run(&fx, "2026-11-25"), 2);
}

#[test]
fn a_deferred_area_defers_each_of_its_items() {
    let (mut fx, ids) = base();
    fx.spec.decisions.get_mut(&ids.dec).unwrap().ruling = "Changed.".into();
    let req = ItemId::Requirement(ids.req.clone());
    assert!(due_for(&check_on(&fx, today()), &req).is_some());
    fx.spec
        .areas
        .get_mut(&code("CORE"))
        .unwrap()
        .area
        .deferrals
        .push(deferral(Act::Review, Point::Date(date("2027-01-25"))));
    assert!(matches!(
        deferred(&fx.spec, &req, Act::Review, today()),
        Some(Holder::Area(c, _)) if c == &code("CORE")
    ));
    assert!(deferred(&fx.spec, &req, Act::Build, today()).is_none());
    assert!(due_for(&check_on(&fx, today()), &req).is_none());
    let d = check_on(&fx, date("2027-01-25"));
    assert!(due_for(&d, &req).is_some());
    assert!(
        d.iter()
            .any(|d| d.code == Code::DueForReview && d.subject == Subject::Area(code("CORE"))),
        "{d:?}"
    );
}

#[test]
fn a_deferral_reason_of_more_than_one_sentence_is_a_warning() {
    let (mut fx, ids) = base();
    let mut d = deferral(Act::Build, Point::Date(date("2027-01-25")));
    d.reason = "It waits. Users come first.".parse().unwrap();
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals
        .push(d);
    assert_eq!(with(&check_on(&fx, today()), Code::DeferralReason).len(), 1);
    let core = &mut fx.spec.requirements.get_mut(&ids.req).unwrap().core;
    core.deferrals[0].reason = "It waits for users, e.g. the second one.".parse().unwrap();
    assert!(with(&check_on(&fx, today()), Code::DeferralReason).is_empty());
}

// ---------------------------------------------------------------- the binary

fn spottor(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .args(["--author", "tester"])
        .current_dir(dir)
        .env_remove("SPOTTOR_AGENT")
        .env("NO_COLOR", "1")
        .output()
        .expect("run spottor")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn json(fx: &Fixture, rel: &str) -> serde_json::Value {
    serde_json::from_str(&fx.read(rel)).unwrap()
}

const REQ: &str = "areas/CORE/requirements/001.json";
const ASM: &str = "areas/CORE/assumptions/001.json";

/// The base spec on disk with the decision changed, so the requirement is due.
fn saved_with_change() -> (Fixture, Ids) {
    let (mut fx, ids) = base();
    fx.spec.decisions.get_mut(&ids.dec).unwrap().ruling = "We do it otherwise.".into();
    fx.save();
    (fx, ids)
}

#[test]
fn check_counts_due_items_in_its_tally_and_lists_them_alone_with_due() {
    let (fx, _) = saved_with_change();
    fs::write(fx.root().join("spec/needs/stray.txt"), "x").unwrap();
    let o = spottor(&fx.root(), &["check", "--date", "2026-11-25"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(
        text(&o).contains("0 errors, 2 warnings, 1 due for review"),
        "{}",
        text(&o)
    );
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2026-11-25"]);
    assert!(
        text(&o).contains("0 errors, 1 warning, 1 due for review"),
        "{}",
        text(&o)
    );
    assert!(!text(&o).contains("S005"), "{}", text(&o));
}

#[test]
fn check_with_due_still_reports_a_file_that_does_not_read() {
    let (fx, _) = saved_with_change();
    let need = fs::read_dir(fx.root().join("spec/needs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == "json"))
        .unwrap();
    fs::write(&need, "{").unwrap();
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2026-11-25"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("error[S001]"), "{}", text(&o));
}

#[test]
fn the_configuration_decides_whether_due_items_fail_the_gate() {
    let (fx, _) = saved_with_change();
    let o = spottor(&fx.root(), &["check", "--date", "2026-11-25"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    fs::write(
        fx.root().join("spottor.toml"),
        "[lints]\nlang = \"allow\"\ndue-for-review = \"deny\"\n",
    )
    .unwrap();
    let o = spottor(&fx.root(), &["check", "--date", "2026-11-25"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("error[R001]"), "{}", text(&o));
}

#[test]
fn review_records_the_current_revision_of_each_citation_and_a_note() {
    let (fx, ids) = saved_with_change();
    let o = spottor(
        &fx.root(),
        &[
            "review",
            "CORE-R001",
            "--note",
            "The new ruling still holds.",
            "--date",
            "2026-11-26",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let r = json(&fx, REQ);
    let want = fx.loaded().spec.decisions[&ids.dec].clone();
    assert_eq!(
        r["cites"]["decisions"]["CORE-D001"]["revision"],
        spottor::model::kinds::Item::revision(&want).to_string()
    );
    assert_eq!(
        r["review"]["notes"][0]["note"],
        "The new ruling still holds."
    );
    let last = r["writes"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(last["act"], "reviewed");
    assert_eq!(last["date"], "2026-11-26");
    let o = spottor(&fx.root(), &["check", "--date", "2026-11-26"]);
    assert!(!text(&o).contains("R001"), "{}", text(&o));
}

#[test]
fn review_only_one_link_leaves_the_others_due() {
    let (mut fx, ids) = base();
    fx.spec.decisions.get_mut(&ids.dec).unwrap().ruling = "Changed.".into();
    fx.spec.groups.values_mut().next().unwrap().description = "Other users.".into();
    fx.spec.needs.values_mut().next().unwrap().statement = "Changed need.".into();
    fx.save();
    let o = spottor(
        &fx.root(),
        &[
            "review",
            "CORE-R001",
            "--only",
            "CORE-D001",
            "--date",
            "2026-11-25",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2026-11-25"]);
    let out = text(&o);
    assert!(
        out.contains("CORE-R001 is due for review: NEED-001 has a new revision"),
        "{out}"
    );
    assert!(!out.contains("CORE-D001 has a new revision"), "{out}");
    let o = spottor(
        &fx.root(),
        &[
            "review",
            "CORE-R001",
            "--only",
            "CORE-D404",
            "--date",
            "2026-11-25",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
}

#[test]
fn a_grade_given_with_no_review_point_gets_the_configured_one() {
    let (fx, _) = base();
    fx.save();
    let o = spottor(
        &fx.root(),
        &[
            "review",
            "CORE-A001",
            "--grade",
            "low",
            "--date",
            "2026-11-25",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let a = json(&fx, ASM);
    assert_eq!(a["grade"]["confidence"], "low");
    assert_eq!(
        a["grade"]["review"]["date"], "2026-12-23",
        "four weeks for low by default"
    );
    fs::write(
        fx.root().join("spottor.toml"),
        "[review.kinds.assumption]\nmedium = \"10d\"\n[lints]\nlang = \"allow\"\n",
    )
    .unwrap();
    let o = spottor(
        &fx.root(),
        &[
            "review",
            "CORE-A001",
            "--grade",
            "medium",
            "--date",
            "2026-11-25",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert_eq!(json(&fx, ASM)["grade"]["review"]["date"], "2026-12-05");
    let o = spottor(
        &fx.root(),
        &[
            "review",
            "CORE-A001",
            "--grade",
            "medium@2027-03-01",
            "--date",
            "2026-11-25",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert_eq!(json(&fx, ASM)["grade"]["review"]["date"], "2027-03-01");
}

#[test]
fn reviewing_a_grade_whose_point_came_moves_the_point_on() {
    let (fx, _) = base();
    fx.save();
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2027-06-02"]);
    assert!(text(&o).contains("CORE-A001 is due"), "{}", text(&o));
    let o = spottor(&fx.root(), &["review", "CORE-A001", "--date", "2027-06-02"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert_eq!(
        json(&fx, ASM)["grade"]["review"]["date"],
        "2027-12-01",
        "26 weeks for high"
    );
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2027-06-02"]);
    assert!(!text(&o).contains("CORE-A001 is due"), "{}", text(&o));
    let o = spottor(
        &fx.root(),
        &[
            "review",
            "CORE-R001",
            "--next",
            "2027-01-01",
            "--date",
            "2027-06-02",
        ],
    );
    assert_eq!(
        o.status.code(),
        Some(2),
        "a requirement holds no grade: {}",
        text(&o)
    );
}

#[test]
fn deferring_a_due_review_is_recorded_in_the_item_and_snoozes_it() {
    let (fx, _) = saved_with_change();
    let o = spottor(
        &fx.root(),
        &[
            "defer",
            "CORE-R001",
            "--act",
            "review",
            "--until",
            "2026-12-10",
            "--reason",
            "The ruling settles after the next session.",
            "--date",
            "2026-11-25",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let r = json(&fx, REQ);
    assert_eq!(r["deferrals"][0]["act"], "review");
    assert_eq!(r["deferrals"][0]["until"]["date"], "2026-12-10");
    assert_eq!(
        r["deferrals"][0]["reason"],
        "The ruling settles after the next session."
    );
    let last = r["writes"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(last["act"], "deferred");
    assert_eq!(last["author"]["person"]["name"], "tester");
    assert!(last["mode"].is_object() || last["mode"].is_string());
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2026-12-09"]);
    assert!(!text(&o).contains("R001"), "{}", text(&o));
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2026-12-10"]);
    let out = text(&o);
    assert!(out.contains("CORE-R001 is due"), "{out}");
    assert!(out.contains("its deferred review came back"), "{out}");
}

#[test]
fn deciding_or_refining_clears_the_deferral_of_it_that_came_back() {
    let (mut fx, ids) = base();
    let back = || deferral(Act::Decide, Point::Date(date("2026-12-01")));
    fx.spec.decisions.get_mut(&ids.dec).unwrap().core.deferrals = vec![back()];
    fx.spec
        .requirements
        .get_mut(&ids.req)
        .unwrap()
        .core
        .deferrals = vec![
        deferral(Act::Refine, Point::Date(date("2026-12-01"))),
        // Not back yet: it stays.
        deferral(Act::Build, Point::Date(date("2027-06-01"))),
    ];
    fx.save();
    let due = |fx: &Fixture| {
        text(&spottor(
            &fx.root(),
            &["check", "--due", "--date", "2026-12-05"],
        ))
    };
    let out = due(&fx);
    assert!(out.contains("CORE-D001 is due"), "{out}");
    assert!(out.contains("CORE-R001 is due"), "{out}");
    let o = spottor(
        &fx.root(),
        &["status", "CORE-D001", "active", "--date", "2026-12-05"],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert_eq!(
        json(&fx, "areas/CORE/decisions/001.json").get("deferrals"),
        None
    );
    let o = spottor(
        &fx.root(),
        &[
            "new",
            "requirement",
            "--context",
            "It is here for the test.",
            "--area",
            "CORE",
            "--title",
            "R",
            "--statement",
            "The tool SHALL do it.",
            "--parent",
            "CORE-R001",
            "--risk",
            "low",
            "--lock-in",
            "patch",
            "--enforcer",
            "test:A type cannot see a file.",
            "--date",
            "2026-12-05",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let r = json(&fx, REQ);
    let left: Vec<&str> = r["deferrals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["act"].as_str().unwrap())
        .collect();
    assert_eq!(left, vec!["build"]);
    let out = due(&fx);
    assert!(!out.contains("CORE-D001 is due"), "{out}");
    assert!(!out.contains("its deferred refine came back"), "{out}");
}

#[test]
fn defer_refuses_a_bad_reason_a_past_date_and_an_act_the_kind_lacks() {
    let (fx, _) = base();
    fx.save();
    let before = fx.read(REQ);
    for (args, says) in [
        (
            vec![
                "--act",
                "build",
                "--until",
                "2027-01-01",
                "--reason",
                "One. Two.",
            ],
            "one sentence",
        ),
        (
            vec![
                "--act",
                "build",
                "--until",
                "2026-11-01",
                "--reason",
                "It waits.",
            ],
            "not after today",
        ),
        (
            vec![
                "--act",
                "build",
                "--until",
                "someday",
                "--reason",
                "It waits.",
            ],
            "not declared",
        ),
    ] {
        let mut all = vec!["defer", "CORE-R001"];
        all.extend(args);
        all.extend(["--date", "2026-11-25"]);
        let o = spottor(&fx.root(), &all);
        assert_eq!(o.status.code(), Some(2), "{}", text(&o));
        assert!(text(&o).contains(says), "{}", text(&o));
    }
    let o = spottor(
        &fx.root(),
        &[
            "defer",
            "CORE-D001",
            "--act",
            "build",
            "--until",
            "2027-01-01",
            "--reason",
            "It waits.",
            "--date",
            "2026-11-25",
        ],
    );
    assert!(
        text(&o).contains("a decision has no build to defer"),
        "{}",
        text(&o)
    );
    assert_eq!(fx.read(REQ), before);
}

#[test]
fn defer_declares_a_named_event_and_fire_brings_its_waits_back() {
    let (fx, _) = base();
    fx.save();
    let o = spottor(
        &fx.root(),
        &[
            "defer",
            "CORE",
            "--act",
            "build",
            "--until",
            "second-user",
            "--know",
            "A second user opens an issue.",
            "--backstop",
            "2027-06-01",
            "--reason",
            "The area waits for a second user.",
            "--date",
            "2026-11-25",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let spec: serde_json::Value = json(&fx, "spec.json");
    assert_eq!(spec["events"]["second-user"]["backstop"], "2027-06-01");
    let area = json(&fx, "areas/CORE/area.json");
    assert_eq!(
        area["deferrals"][0]["until"]["event"]["named"]["name"],
        "second-user"
    );
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2026-12-01"]);
    assert!(!text(&o).contains("R001"), "{}", text(&o));
    let o = spottor(&fx.root(), &["fire", "second-user", "--date", "2026-12-01"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert_eq!(
        json(&fx, "spec.json")["events"]["second-user"]["fired"],
        "2026-12-01"
    );
    let o = spottor(&fx.root(), &["check", "--due", "--date", "2026-12-01"]);
    assert!(
        text(&o).contains("area CORE is due for review"),
        "{}",
        text(&o)
    );
    let o = spottor(&fx.root(), &["fire", "second-user", "--date", "2026-12-02"]);
    assert!(
        text(&o).contains("already fired on 2026-12-01"),
        "{}",
        text(&o)
    );
    let o = spottor(&fx.root(), &["fire", "nobody", "--date", "2026-12-02"]);
    assert!(text(&o).contains("not declared"), "{}", text(&o));
    // Reviewing the area clears the deferral that came back.
    let o = spottor(&fx.root(), &["review", "CORE", "--date", "2026-12-02"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(json(&fx, "areas/CORE/area.json").get("deferrals").is_none());
}

#[test]
fn a_dry_run_review_writes_nothing() {
    let (fx, _) = saved_with_change();
    let before = fx.read(REQ);
    let o = spottor(
        &fx.root(),
        &["review", "CORE-R001", "--dry-run", "--date", "2026-11-25"],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(text(&o).contains("+++"), "{}", text(&o));
    assert_eq!(fx.read(REQ), before);
}

#[test]
fn unfired_events_are_listed_nearest_backstop_first_with_what_waits() {
    let (mut fx, ids) = base();
    let late = named(&mut fx, "late-one", "2027-09-01", None);
    let soon = named(&mut fx, "soon-one", "2027-02-01", None);
    named(&mut fx, "fired-one", "2027-01-01", Some("2026-11-20"));
    fx.spec.assumptions.get_mut(&ids.asm).unwrap().grade.review = late;
    fx.spec
        .areas
        .get_mut(&code("CORE"))
        .unwrap()
        .area
        .deferrals
        .push(deferral(Act::Build, soon));
    let u = spottor::review::points::unfired(&fx.spec, today());
    let names: Vec<&str> = u.iter().map(|u| u.name.as_str()).collect();
    assert_eq!(names, ["soon-one", "late-one"]);
    assert_eq!(u[0].waiting, [DeferTarget::Area(code("CORE"))]);
    assert_eq!(
        u[1].waiting,
        [DeferTarget::Item(ItemId::Assumption(ids.asm))]
    );
}

#[test]
fn a_write_that_makes_citers_due_is_not_refused_when_due_items_are_errors() {
    let (fx, _) = base();
    fx.save();
    fs::write(
        fx.root().join("spottor.toml"),
        "[lints]\nlang = \"allow\"\ndue-for-review = \"deny\"\n",
    )
    .unwrap();
    let o = spottor(
        &fx.root(),
        &[
            "review",
            "CORE-A001",
            "--grade",
            "low",
            "--date",
            "2026-11-25",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let o = spottor(&fx.root(), &["check", "--date", "2026-11-25"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(
        text(&o).contains("CORE-D001 is due for review: the grade of CORE-A001 fell"),
        "{}",
        text(&o)
    );
}

#[test]
fn a_context_is_due_once_its_item_is_rephrased_its_code_changes_or_a_reference_changes() {
    use spottor::model::context::{ContextRef, as_of_now};
    let (mut fx, ids) = base();
    let req = ItemId::Requirement(ids.req.clone());
    let dec = ItemId::Decision(ids.dec.clone());
    fx.spec.requirements.get_mut(&ids.req).unwrap().anchors =
        serde_json::from_value(serde_json::json!({"implementation": ["src/a.rs"]})).unwrap();
    fx.spec.code = serde_json::from_value(
        serde_json::json!({"src/a.rs": {"hash": "0123456789ab", "mode": "autonomous"}}),
    )
    .unwrap();
    // Write the context against what the item, its code and the decision it refers to are now.
    let write_context = |fx: &mut Fixture| {
        let revision = fx.spec.item(&dec).unwrap().revision();
        let as_of = as_of_now(&fx.spec, fx.spec.item(&req).unwrap());
        let c = &mut fx.spec.requirements.get_mut(&ids.req).unwrap().core.context;
        c.refs = vec![ContextRef {
            item: dec.clone(),
            revision,
            quote: None,
        }];
        c.as_of = Some(as_of);
    };
    let due = |fx: &Fixture| -> Vec<String> {
        with(&check_on(fx, today()), Code::ContextDue)
            .into_iter()
            .filter(|d| d.subject == Subject::Item(req.clone()))
            .map(|d| d.message.clone())
            .collect()
    };
    write_context(&mut fx);
    assert_eq!(due(&fx), Vec::<String>::new());

    fx.spec.requirements.get_mut(&ids.req).unwrap().statement =
        "The tool SHALL do it twice.".into();
    let found = due(&fx);
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("rephrased"), "{found:?}");
    write_context(&mut fx);
    assert_eq!(due(&fx), Vec::<String>::new());

    fx.spec.code.values_mut().next().unwrap().hash =
        serde_json::from_value(serde_json::json!("ba9876543210")).unwrap();
    let found = due(&fx);
    assert!(found[0].contains("anchored code changed"), "{found:?}");
    write_context(&mut fx);
    assert_eq!(due(&fx), Vec::<String>::new());

    fx.spec.decisions.get_mut(&ids.dec).unwrap().ruling = "Use TOML.".into();
    let found = due(&fx);
    assert!(found[0].contains(&format!("{dec} changed")), "{found:?}");
    assert_eq!(Code::ContextDue.default_level(), Level::Warn);
}
