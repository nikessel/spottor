//! Risk policies: what a level of risk asks of the items it reaches, set by each spec with
//! `amend spec --policy`, and nothing where the spec sets none.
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

use serde_json::{Value, json};
use spottor::auto::ceiling::{CeilingSource, limits};
use spottor::diag::{Code, Diagnostic};
use spottor::model::history::{Author, Mode, Rung, WorkMode, WriteAct, WriteRecord};
use spottor::model::id::{AreaId, AssumptionId, ItemId};
use spottor::model::kinds::{Assumption, OnBehalf, Risk, Verdict};
use spottor::model::link::ParentId;
use spottor::write::Touch;

use fixtures::{Fixture, code, codes, core, n};

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .args(["--date", "2026-11-25", "--author", "tester"])
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .env_remove("SPOTTOR_AGENT")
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

fn ok(dir: &Path, args: &[&str]) -> Output {
    let o = run(dir, args);
    assert!(o.status.success(), "spottor {args:?}: {}", text(&o));
    o
}

fn refused(dir: &Path, args: &[&str]) -> String {
    let o = run(dir, args);
    assert!(
        !o.status.success(),
        "spottor {args:?} was taken: {}",
        text(&o)
    );
    text(&o)
}

/// A git repository with a spec at `spec/`, at ceiling and working mode `autonomous`, and two
/// areas: CORE of risk high and MISC of risk low.
fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let o = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(d.path())
        .output()
        .expect("run git init");
    assert!(o.status.success(), "{}", text(&o));
    let p = d.path();
    ok(
        p,
        &[
            "new",
            "spec",
            "spec",
            "--title",
            "Demo",
            "--ceiling",
            "autonomous",
            "--work",
            "autonomous",
            "--mode",
            "facts_only",
        ],
    );
    // The words of the test items are no concern here.
    let config = p.join("spottor.toml");
    let mut c = fs::read_to_string(&config).unwrap_or_default();
    c.push_str("\n[lints]\nlang = \"allow\"\n");
    fs::write(config, c).unwrap();
    for (area, risk) in [("CORE", "high"), ("MISC", "low")] {
        ok(
            p,
            &[
                "new",
                "area",
                area,
                "--name",
                area,
                "--purpose",
                "It holds a part.",
                "--risk",
                risk,
            ],
        );
    }
    d
}

/// Add an assumption to an area, with the extra arguments given.
fn assumption(dir: &Path, area: &str, extra: &[&str]) -> Output {
    let mut args = vec![
        "new",
        "assumption",
        "--area",
        area,
        "--title",
        "Small specs",
        "--statement",
        "Specs stay small.",
        "--grade",
        "medium@2027-01-25",
        "--signpost",
        "A spec passes a thousand items.",
    ];
    args.extend_from_slice(extra);
    run(dir, &args)
}

/// The level `check` gives each finding of a code, by subject.
fn levels(dir: &Path, code: &str) -> Vec<(String, String)> {
    let o = run(dir, &["--format", "json", "check"]);
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v.get("code").is_some_and(|c| *c == code))
        .map(|v| {
            (
                v.get("subject").and_then(Value::as_str).unwrap().to_owned(),
                v.get("level").and_then(Value::as_str).unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn a_policy_ceiling_lowers_the_ceiling_of_its_level() {
    let d = repo();
    let p = d.path();
    // Setting a policy tightens: an autonomous write may.
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "high",
            "--ceiling",
            "recommend",
        ],
    );
    let o = assumption(p, "CORE", &[]);
    assert!(!o.status.success(), "{}", text(&o));
    assert!(
        text(&o).contains("above its ceiling recommend"),
        "{}",
        text(&o)
    );
    assert!(assumption(p, "MISC", &[]).status.success());
    assert!(
        assumption(p, "CORE", &["--mode", "recommend:owner_first:kept"])
            .status
            .success()
    );
}

#[test]
fn a_level_with_no_policy_changes_nothing() {
    let d = repo();
    let p = d.path();
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "high",
            "--ceiling",
            "facts_only",
            "--lint",
            "missing-context=deny",
        ],
    );
    // MISC is of risk low, which the spec sets no policy for: the setup alone holds.
    let o = assumption(p, "MISC", &[]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(
        levels(p, "M015"),
        vec![("MISC-A001".to_owned(), "warn".to_owned())]
    );
    let guide = text(&ok(p, &["guide", "method"]));
    assert!(!guide.contains("area MISC"), "{guide}");
}

#[test]
fn a_policy_raises_a_warning_to_an_error_in_its_level_only() {
    let d = repo();
    let p = d.path();
    // Two items that lack the summary of their context: a warning in each area.
    for area in ["CORE", "MISC"] {
        assert!(assumption(p, area, &[]).status.success());
    }
    assert_eq!(
        levels(p, "M015"),
        vec![
            ("CORE-A001".to_owned(), "warn".to_owned()),
            ("MISC-A001".to_owned(), "warn".to_owned())
        ]
    );
    // The write that raises it adds no error by that alone: tightening is always taken.
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "high",
            "--lint",
            "missing-context=deny",
        ],
    );
    assert_eq!(
        levels(p, "M015"),
        vec![
            ("CORE-A001".to_owned(), "deny".to_owned()),
            ("MISC-A001".to_owned(), "warn".to_owned())
        ]
    );
    // A group raises each code in it; a policy never lowers a level.
    let why = refused(
        p,
        &["amend", "spec", "--policy", "low", "--lint", "model=allow"],
    );
    assert!(why.contains("warn or deny"), "{why}");
    // A new item that adds the error under the policy is refused, as any write that adds one.
    let why = text(&assumption(p, "CORE", &[]));
    assert!(why.contains("M015"), "{why}");
}

#[test]
fn loosening_a_policy_is_refused_without_loosen() {
    let d = repo();
    let p = d.path();
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "high",
            "--ceiling",
            "recommend",
            "--lint",
            "anchor=deny",
            "--grounds",
            "medium",
            "--owner-decides",
            "--review-every",
            "8w",
        ],
    );
    for args in [
        &["--policy", "high", "--ceiling", "autonomous"][..],
        &["--policy", "high", "--unset-ceiling"],
        &["--policy", "high", "--lint", "anchor=warn"],
        &["--policy", "high", "--unset-lint", "anchor"],
        &["--policy", "high", "--grounds", "low"],
        &["--policy", "high", "--unset", "owner-decides"],
        &["--policy", "high", "--review-every", "12w"],
        &["--drop-policy", "high"],
    ] {
        let mut all = vec!["amend", "spec"];
        all.extend_from_slice(args);
        let why = refused(p, &all);
        assert!(why.contains("--loosen"), "{args:?}: {why}");
    }
    // Tightening needs no flag.
    ok(
        p,
        &["amend", "spec", "--policy", "high", "--review-every", "4w"],
    );
    // A working mode above the policy's ceiling is refused, with the flag too.
    let why = refused(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "high",
            "--work",
            "autonomous",
            "--loosen",
        ],
    );
    assert!(why.contains("above the ceiling recommend"), "{why}");
    // With the flag, the loosening goes through and is recorded, not printed.
    let o = ok(p, &["amend", "spec", "--drop-policy", "high", "--loosen"]);
    assert!(!text(&o).contains("loosen"), "{}", text(&o));
    let spec: Value =
        serde_json::from_str(&fs::read_to_string(p.join("spec/spec.json")).unwrap()).unwrap();
    assert!(spec.get("policies").is_none(), "{spec}");
    let acts: Vec<&str> = spec["writes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["act"].as_str().unwrap())
        .collect();
    assert!(acts.contains(&"loosened"), "{acts:?}");
}

#[test]
fn tightening_a_policy_is_taken_at_any_mode() {
    let d = repo();
    let p = d.path();
    ok(p, &["amend", "spec", "--ceiling", "recommend"]);
    // These writes name no mode, so they record `autonomous`, above the ceiling: tightening is taken.
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "high",
            "--ceiling",
            "options",
            "--review-every",
            "8w",
        ],
    );
    ok(
        p,
        &["amend", "spec", "--policy", "high", "--review-every", "4w"],
    );
    // A loosening is held to the ceiling, with the flag too.
    let why = refused(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "high",
            "--review-every",
            "12w",
            "--loosen",
        ],
    );
    assert!(why.contains("above its ceiling recommend"), "{why}");
}

#[test]
fn the_method_guide_prints_the_policies() {
    let d = repo();
    let p = d.path();
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "high",
            "--ceiling",
            "recommend",
            "--work",
            "options:owner_first",
            "--owner-decides",
            "--review-every",
            "8w",
        ],
    );
    let guide = text(&ok(p, &["guide", "method"]));
    // The policy's working mode holds where it is stricter than the setup's.
    assert!(
        guide.contains("- area CORE: work at `options:owner_first`, ceiling `recommend`"),
        "{guide}"
    );
    let line = guide
        .lines()
        .find(|l| l.starts_with("- policy of risk `high`"))
        .unwrap_or_else(|| panic!("no policy line in {guide}"));
    for part in [
        "areas CORE",
        "ceiling `recommend`",
        "`options:owner_first`",
        "on the owner's behalf",
        "every 8w",
    ] {
        assert!(line.contains(part), "{part}: {line}");
    }
}

/// A fixture with an area CORE and the policies given, written into `spec.json` as a file holds
/// them, so the spec is read the way `check` reads it.
fn with_policies(f: &Fixture, policies: Value) -> Vec<Diagnostic> {
    let path = f.spec_dir().join("spec.json");
    let mut spec: serde_json::Map<String, Value> =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    spec.insert("policies".to_owned(), policies);
    fs::write(&path, serde_json::to_string_pretty(&spec).unwrap() + "\n").unwrap();
    f.check()
}

fn fixture(risk: Risk) -> Fixture {
    let mut f = Fixture::new();
    f.area("CORE", &[]);
    f.spec.areas.get_mut(&code("CORE")).unwrap().area.risk = risk;
    f
}

fn assumption_graded(f: &mut Fixture, grade: &str) -> AssumptionId {
    let id = AreaId::new(code("CORE"), n(1));
    f.spec.assumptions.insert(
        id.clone(),
        Assumption {
            core: core("assumption".into()),
            statement: "Specs stay small.".into(),
            grade: grade.parse().unwrap(),
            signpost: "A spec passes a thousand items.".into(),
            verdict: Verdict::Open,
        },
    );
    id
}

#[test]
fn a_decision_on_weak_grounds_under_a_policy_is_an_error() {
    for (grade, risk, policy, found) in [
        (
            "low@2027-01-25",
            Risk::High,
            json!({"high": {"evidence": {"grounds": "medium"}}}),
            true,
        ),
        (
            "medium@2027-01-25",
            Risk::High,
            json!({"high": {"evidence": {"grounds": "medium"}}}),
            false,
        ),
        (
            "low@2027-01-25",
            Risk::Low,
            json!({"high": {"evidence": {"grounds": "medium"}}}),
            false,
        ),
    ] {
        let mut f = fixture(risk);
        let a = assumption_graded(&mut f, grade);
        let pin = f.pin(&ItemId::Assumption(a.clone()));
        let d = f.decision("CORE", 1);
        f.spec
            .decisions
            .get_mut(&d)
            .unwrap()
            .grounds
            .assumptions
            .insert(a, pin);
        f.save();
        let found_now = with_policies(&f, policy);
        let hits: Vec<&Diagnostic> = found_now
            .iter()
            .filter(|d| d.code == Code::GroundsBelowPolicy)
            .collect();
        assert_eq!(!hits.is_empty(), found, "{grade} {risk:?}: {found_now:?}");
        if found {
            assert!(hits[0].message.contains("CORE-A001"), "{}", hits[0].message);
        }
    }
}

#[test]
fn a_decision_for_the_owner_under_a_policy_is_an_error() {
    for (risk, found) in [(Risk::High, true), (Risk::Medium, false)] {
        let mut f = fixture(risk);
        let d = f.decision("CORE", 1);
        let own = f.decision("CORE", 2);
        f.spec.decisions.get_mut(&d).unwrap().on_behalf = Some(OnBehalf {
            of: "nikessel".into(),
            grade: "high@2027-01-25".parse().unwrap(),
            why: "It follows the drafts.".into(),
        });
        f.save();
        // A flag written out at its default reads as the format leaves it out.
        let all = with_policies(
            &f,
            json!({"high": {"evidence": {"owner_decides": true}, "checkins": false}}),
        );
        assert!(!codes(&all).contains(&Code::MalformedFile), "{all:?}");
        let subjects: Vec<String> = all
            .iter()
            .filter(|x| x.code == Code::DecidedForOwner)
            .map(|x| x.subject.to_string())
            .collect();
        let want = if found { vec![d.to_string()] } else { vec![] };
        assert_eq!(subjects, want, "{risk:?}");
        assert!(!subjects.contains(&own.to_string()));
    }
}

#[test]
fn full_context_asks_for_every_level() {
    let d = repo();
    let p = d.path();
    let ctx = p.join("ctx.toml");
    fs::write(&ctx, "summary = \"It holds a choice.\"\n").unwrap();
    let opts = p.join("decision.toml");
    fs::write(
        &opts,
        "question = \"Which format holds the spec?\"\n\n[options.json]\nsummary = \"JSON.\"\n\
         gain = \"Any program reads it.\"\ncost = \"No comments.\"\nbecause = \"Any program reads it.\"\n\n\
         [options.toml]\nsummary = \"TOML.\"\ngain = \"People write it by hand.\"\n\
         cost = \"Enums are awkward.\"\nbecause = \"Awkward enums.\"\n",
    )
    .unwrap();
    for area in ["CORE", "MISC"] {
        ok(
            p,
            &[
                "new",
                "decision",
                "--area",
                area,
                "--title",
                "A choice",
                "--ruling",
                "Use JSON.",
                "--chosen",
                "json",
                "--options-file",
                "decision.toml",
                "--context-file",
                "ctx.toml",
                "--lock-in",
                "major",
                "--mode",
                "options:owner_first:kept",
            ],
        );
    }
    assert_eq!(levels(p, "M015"), vec![]);
    ok(p, &["amend", "spec", "--policy", "high", "--full-context"]);
    let found = run(p, &["--format", "json", "check"]);
    let lines: Vec<Value> = String::from_utf8_lossy(&found.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|v: &Value| v["code"] == "M015")
        .collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["subject"], "CORE-D001");
    assert_eq!(lines[0]["level"], "deny");
    let message = lines[0]["message"].as_str().unwrap();
    for part in ["an overview", "a detail", "a record"] {
        assert!(message.contains(part), "{message}");
    }
}

fn written(f: &mut Fixture, id: &ItemId, dates: &[(&str, WriteAct)]) {
    f.spec.core_mut(id).unwrap().writes = dates
        .iter()
        .map(|(d, act)| WriteRecord {
            date: d.parse().unwrap(),
            act: *act,
            mode: Mode::Autonomous,
            author: Author::Person {
                name: "tester".into(),
            },
            why: None,
            release: None,
        })
        .collect();
}

#[test]
fn an_item_comes_due_when_its_policy_interval_passes() {
    let due = |f: &Fixture, policy: Value| -> Vec<String> {
        with_policies(f, policy)
            .into_iter()
            .filter(|d| d.code == Code::DueForReview)
            .map(|d| d.message)
            .collect()
    };
    let every = json!({"high": {"review_every": "8w"}});
    // Last written 2026-09-01: more than 8 weeks before 2026-11-25.
    let mut f = fixture(Risk::High);
    let a = ItemId::Assumption(assumption_graded(&mut f, "medium@2027-06-01"));
    written(&mut f, &a, &[("2026-09-01", WriteAct::Created)]);
    f.save();
    let found = due(&f, every.clone());
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("every 8w"), "{}", found[0]);
    // No policy, no interval.
    assert_eq!(due(&f, json!({})), Vec::<String>::new());
    // A review since resets it; a context written since does not.
    written(
        &mut f,
        &a,
        &[
            ("2026-09-01", WriteAct::Created),
            ("2026-11-01", WriteAct::Reviewed),
            ("2026-11-20", WriteAct::Context),
        ],
    );
    f.save();
    assert_eq!(due(&f, every.clone()), Vec::<String>::new());
    written(
        &mut f,
        &a,
        &[
            ("2026-09-01", WriteAct::Created),
            ("2026-11-20", WriteAct::Context),
        ],
    );
    f.save();
    assert_eq!(due(&f, every).len(), 1);
}

#[test]
fn a_requirement_takes_the_strictest_of_its_own_and_its_area_policy() {
    let mut f = fixture(Risk::Medium);
    let g = f.group(901);
    let need = f.need(901, &[g]);
    let req = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.spec.requirements.get_mut(&req).unwrap().risk = Risk::High;
    let rid = ItemId::Requirement(req);
    written(&mut f, &rid, &[("2026-10-15", WriteAct::Created)]);
    f.save();
    let found = with_policies(
        &f,
        json!({
            "medium": {"ceiling": "recommend", "work": "options:owner_first", "review_every": "4w"},
            "high": {"ceiling": "options", "work": "recommend:agent_first", "review_every": "12w"}
        }),
    );
    let loaded = f.loaded();
    let l = limits(&loaded.spec, &Touch::Item(rid.clone(), WriteAct::Amended));
    // The ceiling of its own level, the working mode and the interval of its area's.
    assert_eq!(l.resolved.ceiling, Rung::Options);
    assert_eq!(l.source, CeilingSource::ItemRisk(Risk::High));
    assert_eq!(
        l.work,
        Some("options:owner_first".parse::<WorkMode>().unwrap())
    );
    let due: Vec<&Diagnostic> = found
        .iter()
        .filter(|d| d.code == Code::DueForReview && d.subject.to_string() == rid.to_string())
        .collect();
    assert_eq!(due.len(), 1, "{found:?}");
    assert!(due[0].message.contains("every 4w"), "{}", due[0].message);
    assert!(!codes(&found).contains(&Code::MalformedFile));
}
