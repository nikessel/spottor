//! A fixture for each diagnostic code: a spec, its configuration and its content, which `check`
//! reports with that code. The match in [`arrange`] names every code and has no wildcard, so a new
//! code does not compile until it has a fixture; the test runs each one through the binary.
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
#[expect(
    dead_code,
    reason = "each test crate uses only some of the shared support"
)]
mod support;

use std::collections::BTreeMap;
use std::fs;

use jiff::Timestamp;
use spottor::diag::Code;
use spottor::model::activity::{ActivityLog, EndCause, Period, PeriodState};
use spottor::model::context::{ContextRef, as_of_now};
use spottor::model::dictionary::{Term, TermKind, TermStatus};
use spottor::model::history::{Author, Mode, Rung, WriteAct, WriteRecord};
use spottor::model::id::{AreaId, ItemId, NeedId, RequirementId, SpecId};
use spottor::model::kinds::{Assumption, Enforcer, LockIn, NonGoal, OnBehalf, Selector, Verdict};
use spottor::model::lifecycle::Lifecycle;
use spottor::model::link::{ParentId, TermName};
use spottor::model::point::{Act, Deferral, Event, EventName, Point};
use spottor::model::revision::Revision;
use spottor::model::setup::FORMAT_VERSION;

use fixtures::{code, core, n, today};
use support::{LIB, Lab, text};

const REQ: &str = "areas/ZZ/requirements/001.json";

/// A spec on which `check` reports nothing: the one requirement is still proposed.
fn base() -> Lab {
    let mut lab = Lab::new();
    let req = lab.req.clone();
    lab.fx.spec.requirements.get_mut(&req).unwrap().core.status =
        Lifecycle::Proposed { since: today() };
    lab.fx.save();
    lab
}

/// The codes `check` reports, read from its JSON lines (or from the file they go to past the
/// output limit).
fn reported(lab: &Lab) -> Vec<String> {
    let file = lab.root().join(".git/spottor/check-output.jsonl");
    if file.exists() {
        fs::remove_file(&file).unwrap();
    }
    let o = lab.run(&["--format", "json", "check"]);
    let out = if file.exists() {
        fs::read_to_string(&file).unwrap()
    } else {
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    out.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.get("code").and_then(|c| c.as_str()).map(str::to_owned))
        .collect()
}

/// The need the requirement refines.
fn first(lab: &Lab) -> ParentId {
    lab.fx
        .spec
        .requirements
        .get(&lab.req)
        .expect("the lab's requirement")
        .parents
        .first
        .parent
        .clone()
}

/// Change the one requirement, then save.
fn with_req(lab: &mut Lab, f: impl FnOnce(&mut spottor::model::kinds::Requirement)) {
    let req = lab.req.clone();
    f(lab.fx.spec.requirements.get_mut(&req).unwrap());
    lab.fx.save();
}

fn statement(lab: &mut Lab, s: &str) {
    with_req(lab, |r| r.statement = s.into());
}

fn config(lab: &Lab, toml: &str) {
    lab.write("spottor.toml", toml);
}

/// Replace text in a spec file.
fn edit(lab: &Lab, rel: &str, from: &str, to: &str) {
    let old = lab.fx.read(rel);
    let new = old.replace(from, to);
    assert_ne!(old, new, "`{from}` is not in {rel}");
    lab.fx.write_raw(rel, &new);
}

/// Content to anchor, committed.
fn content(lab: &Lab) {
    lab.write("src/lib.rs", LIB);
    lab.write("src/util/mod.rs", "pub fn util() {}\n");
    lab.write("src/util/more.rs", "pub fn more() {}\n");
    lab.commit();
}

fn anchor(lab: &Lab, args: &[&str]) {
    let o = lab.anchor(args);
    assert!(o.status.success(), "anchor {args:?}: {}", text(&o));
}

fn deferral(act: Act, until: Point, reason: &str) -> Deferral {
    Deferral {
        act,
        until,
        reason: reason.parse().unwrap(),
    }
}

fn past() -> Point {
    Point::Date("2026-11-01".parse().unwrap())
}

fn noun(plural: &str, definition: &str) -> Term {
    Term {
        kind: TermKind::Noun {
            plural: Some(plural.into()),
        },
        definition: definition.into(),
        status: TermStatus::Approved,
    }
}

/// A statement using the spec-wide term `ledger`, recorded on the requirement.
fn ledger(lab: &mut Lab) {
    lab.fx.spec.dictionary.insert(
        TermName::parse("ledger").unwrap(),
        noun("ledgers", "Where it is."),
    );
    lab.fx.spec.dictionary.insert(
        TermName::parse("book").unwrap(),
        noun("books", "Where it is."),
    );
    let req = lab.req.clone();
    lab.fx.spec.requirements.get_mut(&req).unwrap().statement =
        "fixture SHALL do the ledgers.".into();
    spottor::lang::record_terms(&mut lab.fx.spec, &ItemId::Requirement(req));
}

fn deprecate(lab: &mut Lab, replacement: &str) {
    ledger(lab);
    lab.fx
        .spec
        .dictionary
        .get_mut(&TermName::parse("ledger").unwrap())
        .unwrap()
        .status = TermStatus::Deprecated {
        replacement: TermName::parse(replacement).unwrap(),
    };
    lab.fx.save();
}

fn period(start: &str, end: &str) -> Period {
    Period {
        owner: "tester".into(),
        start: start.parse::<Timestamp>().unwrap(),
        state: PeriodState::Ended {
            at: end.parse::<Timestamp>().unwrap(),
            by: EndCause::Toggle,
        },
    }
}

const BAD_GRADE_NEED: &str = r#"{
  "title": "need",
  "status": {"proposed": {"since": "2026-11-25"}},
  "statement": "A group 901 needs fixture to do it.",
  "serves": {"GROUP-901": {"revision": "000000000000", "grade": {"confidence": "medium", "likelihood": "likely", "review": {"date": "2027-01-01"}}}}
}"#;

const REPORT: &str = r#"{
  "title": "A report",
  "status": {"proposed": {"since": "2026-11-25"}},
  "context": {"summary": "What was measured."},
  "file": "finding.md",
  "grade": {"confidence": "medium", "review": {"date": "2027-01-01"}},
  "content": "000000000000"
}"#;

const PARSER: &str = "#!/bin/sh\nwhile IFS= read -r line; do\n  case \"$line\" in\n    *'\"hello\"'*) echo '{\"hello\":{\"protocol\":1}}' ;;\n    *) echo '{\"id\":1,\"error\":\"never asked\"}' ;;\n  esac\ndone\n";

/// The fixture that triggers `wanted`.
fn arrange(wanted: Code) -> Lab {
    let mut owned = base();
    let lab = &mut owned;
    match wanted {
        Code::MalformedFile => lab.fx.write_raw("needs/902.json", "{"),
        Code::NonCanonical => {
            let v: serde_json::Value = serde_json::from_str(&lab.fx.read("needs/901.json")).unwrap();
            lab.fx.write_raw("needs/901.json", &v.to_string());
        }
        Code::NewerFormat => edit(
            lab,
            "spec.json",
            &format!("\"version\": \"{FORMAT_VERSION}\""),
            "\"version\": \"99.0.0\"",
        ),
        Code::LevelFloor => config(lab, "[lints]\nmalformed-file = \"warn\"\n"),
        Code::StrayFile => lab.fx.write_raw("needs/notes.txt", "hello"),
        Code::IndexProblem => {
            content(lab);
            anchor(lab, &["--impl", "src/util/more.rs"]);
            fs::write(lab.root().join(".git/spottor/index"), b"DIRC not an index").unwrap();
        }
        Code::BrokenLink => {
            lab.fx.requirement("ZZ", 2, ParentId::Need("NEED-909".parse().unwrap()), &[]);
            lab.fx.save();
        }
        Code::IdHeldTwice => lab.fx.write_raw(
            ".retired/need.json",
            "{\n  \"items\": {},\n  \"tombstones\": {\n    \"NEED-901\": {\n      \"since\": \"2026-11-25\",\n      \"fate\": \"erased\"\n    }\n  }\n}\n",
        ),
        Code::LikelihoodBelowHigh => lab.fx.write_raw("needs/902.json", BAD_GRADE_NEED),
        Code::ParentCycle => {
            let r2: RequirementId = "ZZ-R002".parse().unwrap();
            let r3: RequirementId = "ZZ-R003".parse().unwrap();
            lab.fx.requirement("ZZ", 2, ParentId::Requirement(r3), &[]);
            lab.fx.requirement("ZZ", 3, ParentId::Requirement(r2), &[]);
            lab.fx.save();
        }
        Code::ParentWithoutReason => {
            let g = lab.fx.group(902);
            let other = lab.fx.need(902, &[g]);
            let first = first(lab);
            lab.fx.requirement("ZZ", 1, first, &[ParentId::Need(other)]);
            lab.fx.spec.requirements.get_mut(&lab.req).unwrap().core.status =
                Lifecycle::Proposed { since: today() };
            lab.fx.save();
            edit(lab, REQ, ",\n      \"reason\": \"It also serves this.\"", "");
        }
        Code::RequirementWithoutArea => {
            let first = first(lab);
            lab.fx.requirement("QQ", 1, first, &[]);
            lab.fx.save();
        }
        Code::CitationAcrossAreas => {
            lab.fx.area("OTHER", &[]);
            let d = lab.fx.decision("OTHER", 1);
            let req = lab.req.clone();
            lab.fx.cite(&req, &d);
            lab.fx.save();
        }
        Code::UngradedGroupLink => {
            let mut v: serde_json::Value = serde_json::from_str(&lab.fx.read("needs/901.json")).unwrap();
            v.pointer_mut("/serves/GROUP-901").and_then(serde_json::Value::as_object_mut).unwrap().remove("grade");
            lab.fx.write_raw("needs/901.json", &serde_json::to_string_pretty(&v).unwrap());
        }
        Code::NeedWithoutGroup => {
            lab.fx.need(902, &[]);
            lab.fx.save();
        }
        Code::UnknownAreaDependency => {
            lab.fx.area("YY", &["XX"]);
            lab.fx.save();
        }
        Code::NeverWithoutDecision => with_req(lab, |r| r.lock_in = LockIn::Never),
        Code::NonGoalWithoutGuard => {
            lab.fx.spec.non_goals.insert(
                SpecId::new(n(1)),
                NonGoal {
                    core: core("No server".into()),
                    statement: "fixture runs no server.".into(),
                    guards: Vec::new(),
                    terms: BTreeMap::new(),
                },
            );
            lab.fx.save();
        }
        Code::OneSidedAnswer => {
            let d = lab.fx.decision("ZZ", 1);
            let q = lab.fx.question("ZZ", 1);
            lab.fx.spec.decisions.get_mut(&d).unwrap().answers = Some(q);
            lab.fx.save();
        }
        Code::MissingContext => {
            let d = lab.fx.decision("ZZ", 1);
            lab.fx.spec.decisions.get_mut(&d).unwrap().rejected.clear();
            lab.fx.save();
        }
        Code::ContextLength => with_req(lab, |r| r.core.context.summary = vec!["word"; 31].join(" ")),
        Code::ContextRefUnknown => with_req(lab, |r| {
            r.core.context.refs.push(ContextRef {
                item: "ZZ-D009".parse().unwrap(),
                revision: Revision::of(&serde_json::json!("x")),
                quote: None,
            })
        }),
        Code::QuoteNotFound => {
            with_req(lab, |r| {
                r.core.context.refs.push(ContextRef {
                    item: "EV-001".parse().unwrap(),
                    revision: Revision::of(&serde_json::json!("x")),
                    quote: Some("The check took 40 ms.".into()),
                })
            });
            lab.fx.write_raw("reports/001.json", REPORT);
            lab.fx.write_raw("reports/finding.md", "# Finding\n\nThe check took 90 ms.\n");
        }
        Code::AboveCeiling => {
            lab.fx.spec.file.autonomy.ceiling = Rung::Recommend;
            with_req(lab, |r| {
                r.core.writes = vec![WriteRecord {
                    date: today(),
                    act: WriteAct::Created,
                    mode: Mode::Autonomous,
                    author: Author::Person {
                        name: "tester".into(),
                    },
                    why: None,
                    release: None,
                }]
            });
        }
        Code::UnknownModeUnderCeiling => {
            lab.fx.spec.file.autonomy.ceiling = Rung::Recommend;
            with_req(lab, |r| {
                r.core.writes = vec![WriteRecord {
                    date: today(),
                    act: WriteAct::Created,
                    mode: Mode::Unknown("not recorded".into()),
                    author: Author::Person {
                        name: "tester".into(),
                    },
                    why: None,
                    release: None,
                }]
            });
        }
        Code::GroundsBelowPolicy => {
            let asm = AreaId::new(code("ZZ"), n(1));
            lab.fx.spec.assumptions.insert(
                asm.clone(),
                Assumption {
                    core: core("assumption".into()),
                    statement: "Users run it daily.".into(),
                    grade: "low@2027-01-01".parse().unwrap(),
                    signpost: "A user says otherwise.".into(),
                    verdict: Verdict::Open,
                },
            );
            let pin = lab.fx.pin(&ItemId::Assumption(asm.clone()));
            let d = lab.fx.decision("ZZ", 1);
            lab.fx.spec.decisions.get_mut(&d).unwrap().grounds.assumptions.insert(asm, pin);
            lab.fx.spec.file.policies =
                serde_json::from_value(serde_json::json!({"low": {"evidence": {"grounds": "medium"}}}))
                    .unwrap();
            lab.fx.save();
        }
        Code::DecidedForOwner => {
            let d = lab.fx.decision("ZZ", 1);
            lab.fx.spec.decisions.get_mut(&d).unwrap().on_behalf = Some(OnBehalf {
                of: "nikessel".into(),
                grade: "high@2027-01-25".parse().unwrap(),
                why: "It follows the drafts.".into(),
            });
            lab.fx.spec.file.policies =
                serde_json::from_value(serde_json::json!({"low": {"evidence": {"owner_decides": true}}}))
                    .unwrap();
            lab.fx.save();
        }
        Code::CheckinDue => {
            lab.fx.decision("ZZ", 1);
            lab.fx.spec.file.checkins = serde_json::from_value(
                serde_json::json!({"areas": ["ZZ"], "due_after": 1, "due": "warning"}),
            )
            .unwrap();
            lab.fx.save();
        }
        Code::LockedChangeUnplanned => {
            // Locked at a revision it no longer has, with no release planned.
            let id = lab.fx.decision("ZZ", 1);
            let why = spottor::model::text::NonEmptyText::new("Scripts parse it.").unwrap();
            let rev = Revision::parse("000000000000").unwrap();
            lab.fx.spec.decisions.get_mut(&id).unwrap().locked =
                Some(spottor::model::lock::Lock::by_hand(rev, why));
            lab.fx.save();
        }
        Code::OverlappingPeriods => {

            let mut log = ActivityLog::default();
            log.replace(period("2026-11-25T10:00:00Z", "2026-11-25T11:00:00Z"));
            log.replace(period("2026-11-25T10:30:00Z", "2026-11-25T11:30:00Z"));
            lab.fx.write_raw("activity.log", &log.render().unwrap());
        }
        Code::ActivityConfig => config(lab, "[activity]\ntimeout = \"soon\"\n"),
        Code::UnknownWord => statement(lab, "fixture SHALL frob it."),
        Code::TooManyWords => {
            lab.fx.spec.file.settings.word_limit = 3;
            lab.fx.save();
        }
        Code::NotRequirementPattern => statement(lab, "IF it is so, fixture SHALL do it."),
        Code::UndeclaredSubject => statement(lab, "the spike SHALL do it."),
        Code::JoinedActs => statement(lab, "fixture SHALL do it and do it again."),
        Code::ModalWord => statement(lab, "fixture SHALL do what it can."),
        Code::VagueWord => {
            config(lab, "[spec]\nvocabulary = \"words.json\"\n");
            lab.write("words.json", "{\"words\": [\"fast\"]}\n");
            statement(lab, "fixture SHALL do it fast.");
        }
        Code::DeprecatedTerm => deprecate(lab, "book"),
        Code::TermRedefined => {
            ledger(lab);
            lab.fx.spec.dictionary.get_mut(&TermName::parse("ledger").unwrap()).unwrap().definition =
                "Where it was.".into();
            lab.fx.save();
        }
        Code::TermOfAnotherArea => {
            lab.fx.area("OTHER", &[]);
            lab.fx.spec.areas.get_mut(&code("OTHER")).unwrap().dictionary
                .insert(TermName::parse("ledger").unwrap(), noun("ledgers", "Where it is."));
            statement(lab, "fixture SHALL do the ledgers.");
        }
        Code::NormativeInProse => with_req(lab, |r| r.core.context.summary = "It MUST be so.".into()),
        Code::UndeclaredStakeholder => {
            let need: NeedId = "NEED-901".parse().unwrap();
            lab.fx.spec.needs.get_mut(&need).unwrap().statement =
                "A spike needs fixture to do it.".into();
            lab.fx.save();
        }
        Code::UnrecordedTerm => {
            lab.fx.spec.dictionary.insert(TermName::parse("spike").unwrap(), noun("spikes", "It is its own."));
            statement(lab, "fixture SHALL do each spike.");
        }
        Code::VocabularyUnreadable => {
            config(lab, "[spec]\nvocabulary = \"words.json\"\n");
            lab.write("words.json", "{\"words\": 3}");
        }
        Code::UnknownReplacement => deprecate(lab, "tome"),
        Code::NotNeedPattern => {
            let need: NeedId = "NEED-901".parse().unwrap();
            lab.fx.spec.needs.get_mut(&need).unwrap().statement = "fixture SHALL do it.".into();
            lab.fx.save();
        }
        Code::DueForReview => with_req(lab, |r| {
            r.core.deferrals.push(deferral(Act::Review, past(), "It waits for the first users."))
        }),
        Code::ChainWithoutBackstop => with_req(lab, |r| {
            let someday = Point::Event(Event::Named {
                name: EventName::parse("someday").unwrap(),
            });
            r.core.deferrals.push(deferral(Act::Build, someday, "It waits for the first users."))
        }),
        Code::WeakGrounds => {
            let asm = AreaId::new(code("ZZ"), n(1));
            lab.fx.spec.assumptions.insert(
                asm.clone(),
                Assumption {
                    core: core("assumption".into()),
                    statement: "Users run it daily.".into(),
                    grade: "low@2027-01-01".parse().unwrap(),
                    signpost: "A user says otherwise.".into(),
                    verdict: Verdict::Open,
                },
            );
            let pin = lab.fx.pin(&ItemId::Assumption(asm.clone()));
            let d = lab.fx.decision("ZZ", 1);
            lab.fx.spec.decisions.get_mut(&d).unwrap().grounds.assumptions.insert(asm, pin);
            lab.fx.save();
        }
        Code::DeferralReason => with_req(lab, |r| {
            let until = Point::Date("2027-01-25".parse().unwrap());
            r.core.deferrals.push(deferral(Act::Build, until, "It waits. Users come first."))
        }),
        Code::ContextDue => {
            let req = ItemId::Requirement(lab.req.clone());
            let as_of = as_of_now(&lab.fx.spec, lab.fx.spec.item(&req).unwrap());
            with_req(lab, |r| {
                r.core.context.as_of = Some(as_of);
                r.statement = "fixture SHALL do it again.".into();
            });
        }
        Code::DeferralOverdue => {
            config(lab, "[review]\nescalate_after = \"2w\"\n");
            with_req(lab, |r| {
                r.core.deferrals.push(deferral(Act::Build, past(), "It waits for the first users."))
            });
        }
        Code::AnchorDrift => {
            content(lab);
            anchor(lab, &["--impl", "src/util/more.rs"]);
            lab.write("src/util/more.rs", "pub fn more() { 1; }\n");
        }
        Code::AnchorMoved => {
            content(lab);
            anchor(lab, &["--impl", "src/lib.rs:26-31"]);
            lab.write("src/lib.rs", &format!("// one\n// two\n{LIB}"));
        }
        Code::AnchorLost => {
            content(lab);
            anchor(lab, &["--impl", "src/util/more.rs"]);
            fs::remove_file(lab.root().join("src/util/more.rs")).unwrap();
        }
        Code::BadSelector => {
            content(lab);
            anchor(lab, &["--impl", "src/lib.rs:26-31"]);
            for file in [REQ, "code.json"] {
                edit(lab, file, "\"src/lib.rs:26-31\"", "\"src/lib.rs:31-26\"");
            }
        }
        Code::EnforcerWithoutReason => with_req(lab, |r| {
            r.enforcers = vec![Enforcer::Inspection {
                why_not_stronger: String::new(),
            }]
        }),
        Code::UngovernedFile => {
            config(lab, "[govern]\ndirs = [\"src\"]\n");
            content(lab);
            anchor(lab, &["--impl", "src/lib.rs"]);
        }
        Code::SpecIdInContent => {
            config(lab, "[govern]\ndirs = [\"src\"]\n");
            lab.write("src/z.rs", "// Implements ZZ-R001.\n");
            lab.commit();
            anchor(lab, &["--impl", "src/"]);
        }
        Code::RequirementNotBuilt => with_req(lab, |r| {
            r.core.status = Lifecycle::Active { since: today() }
        }),
        Code::BadContentConfig => config(lab, "[govern]\ndirs = \"src\"\n"),
        Code::ContentUnreadable => {
            content(lab);
            anchor(lab, &["--impl", "src/lib.rs"]);
            fs::write(lab.root().join(".git/index"), "not an index").unwrap();
        }
        Code::CodeRecordMissing => {
            content(lab);
            anchor(lab, &["--impl", "src/util/more.rs"]);
            lab.fx.write_raw("code.json", "{}\n");
        }
        Code::CodeRecordOrphan => {
            content(lab);
            anchor(lab, &["--impl", "src/util/more.rs"]);
            edit(lab, "code.json", "src/util/more.rs", "src/util/mod.rs");
        }
        Code::RequirementPartlyBuilt => {
            with_req(lab, |r| r.core.status = Lifecycle::Active { since: today() });
            content(lab);
            anchor(lab, &["--impl", "src/lib.rs", "--unbuilt", "The lock is not taken yet."]);
        }
        Code::UnreadableAnchor => {
            content(lab);
            anchor(lab, &["--impl", "src/lib.rs::pick"]);
            lab.write("src/lib.rs", &LIB.replace("pub fn pick(", "pub fn pick(("));
        }
        Code::NotATest => {
            content(lab);
            let why = "It shows only when it runs.";
            anchor(lab, &["--enforcer", "test:src/lib.rs::tests::grows", "--why", why]);
            lab.write("src/lib.rs", &LIB.replace("    #[test]\n", ""));
        }
        Code::LintNotDenied => {
            let manifest = "[package]\nname = \"x\"\n\n[lints.clippy]\nunwrap_used = \"deny\"\n";
            lab.write("Cargo.toml", manifest);
            lab.commit();
            let why = "A lint is analysis.";
            anchor(lab, &["--enforcer", "analysis:lint:clippy::unwrap_used", "--why", why]);
            lab.write("Cargo.toml", &manifest.replace("\"deny\"", "\"warn\""));
        }
        Code::ParserNotAllowed => {
            lab.write("tools/parser.sh", PARSER);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = fs::Permissions::from_mode(0o755);
                fs::set_permissions(lab.root().join("tools/parser.sh"), mode).unwrap();
            }
            lab.write("py/a.py", "def main():\n    return 'a'\n");
            config(lab, "[parsers]\npy = { custom = \"tools/parser.sh\" }\n");
            lab.fx.spec.code = serde_json::from_value(
                serde_json::json!({"py/a.py::main": {"hash": "0123456789ab", "mode": "autonomous"}}),
            )
            .unwrap();
            with_req(lab, |r| {
                r.anchors.implementation = vec![Selector::new("py/a.py::main").unwrap()]
            });
        }
        Code::ParseCacheProblem => {
            content(lab);
            anchor(lab, &["--impl", "src/lib.rs::pick"]);
            let mut dirs = vec![lab.root().join(".git")];
            while let Some(d) = dirs.pop() {
                for e in fs::read_dir(d).unwrap() {
                    let p = e.unwrap().path();
                    if p.is_dir() {
                        dirs.push(p);
                    } else if p.to_string_lossy().contains("cache/parse/") {
                        fs::write(p, "{ broken").unwrap();
                    }
                }
            }
        }
    }
    owned
}

#[test]
fn the_spec_every_fixture_starts_from_reports_nothing() {
    let lab = base();
    assert_eq!(reported(&lab), Vec::<String>::new());
}

#[test]
fn each_diagnostic_code_has_a_fixture_that_triggers_it() {
    // One thread a code: each fixture is its own repository, and most of the time is spent
    // waiting on git and the binary.
    let missed: Vec<String> = std::thread::scope(|s| {
        let runs: Vec<_> = Code::ALL
            .iter()
            .map(|&c| s.spawn(move || (c, reported(&arrange(c)))))
            .collect();
        runs.into_iter()
            .map(|r| r.join().expect("a fixture panicked"))
            .filter(|(c, found)| !found.iter().any(|f| f == c.id()))
            .map(|(c, found)| format!("{} {}: check reported {found:?}", c.id(), c.name()))
            .collect()
    });
    assert!(
        missed.is_empty(),
        "codes no fixture triggers:\n{}",
        missed.join("\n")
    );
}
