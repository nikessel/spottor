//! Check-ins: items that record what the owner understood of the items they cover, at their
//! revisions; the setting in the spec that says which areas they cover, when one is due and what
//! due does.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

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

fn ok(dir: &Path, args: &[&str]) -> String {
    let o = run(dir, args);
    assert!(o.status.success(), "spottor {args:?}: {}", text(&o));
    text(&o)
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

/// Add an assumption to an area; returns what the write printed.
fn assumption(dir: &Path, area: &str) -> String {
    ok(
        dir,
        &[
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
        ],
    )
}

/// Record a check-in covering what `covers` names; returns what the write printed.
fn check_in(dir: &Path, covers: &[&str]) -> String {
    let mut args = vec![
        "new",
        "check-in",
        "--title",
        "After the rework",
        "--asked",
        "Why do specs stay small?",
        "--answered",
        "Each area holds one part.",
        "--outcome",
        "Understood.",
        "--covers",
    ];
    args.extend_from_slice(covers);
    ok(dir, &args)
}

fn json_file(dir: &Path, rel: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(dir.join(rel)).unwrap()).unwrap()
}

fn revision(dir: &Path, id: &str) -> String {
    let o = ok(dir, &["--format", "json", "show", id]);
    let v: Value = serde_json::from_str(&o).unwrap();
    v.get("revision")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned()
}

/// What `check` reports, as JSON lines.
fn findings(dir: &Path) -> Vec<Value> {
    let o = run(dir, &["--format", "json", "check"]);
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

/// The codes `check` reports.
fn codes(dir: &Path) -> Vec<String> {
    findings(dir)
        .iter()
        .filter_map(|v| v["code"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn a_check_in_records_the_revisions_it_covers() {
    let d = repo();
    let p = d.path();
    assumption(p, "CORE");
    assumption(p, "MISC");
    assumption(p, "MISC");
    let out = check_in(p, &["CORE-A001", "MISC"]);
    assert!(out.contains("created CHK-001"), "{out}");
    let c = json_file(p, "spec/check-ins/001.json");
    assert!(c["status"]["active"].is_object(), "{c}");
    assert_eq!(c["understanding"]["asked"], "Why do specs stay small?");
    assert_eq!(c["understanding"]["answered"], "Each area holds one part.");
    assert_eq!(c["understanding"]["outcome"], "Understood.");
    let covers = c["covers"].as_object().unwrap();
    let ids: Vec<&String> = covers.keys().collect();
    assert_eq!(
        ids,
        ["CORE-A001", "MISC-A001", "MISC-A002"],
        "an area names its items"
    );
    for (id, at) in covers {
        assert_eq!(at.as_str().unwrap(), revision(p, id), "{id}");
    }
    // Only live items, and no check-in.
    assert!(
        refused(
            p,
            &[
                "new",
                "check-in",
                "--title",
                "T",
                "--asked",
                "A",
                "--answered",
                "B",
                "--outcome",
                "C",
                "--covers",
                "CHK-001"
            ]
        )
        .contains("is a check-in")
    );
    // It loads as written, and asks for no context: it holds its own account.
    let all = findings(p);
    assert!(all.iter().all(|f| f["subject"] != "CHK-001"), "{all:?}");
    assert!(
        codes(p).iter().all(|c| !c.starts_with('S')),
        "{:?}",
        codes(p)
    );
}

#[test]
fn a_covered_item_that_changes_makes_the_check_in_stale() {
    let d = repo();
    let p = d.path();
    assumption(p, "CORE");
    assumption(p, "CORE");
    check_in(p, &["CORE"]);
    let shown = ok(p, &["show", "CHK-001"]);
    assert!(shown.contains("covers CORE-A001"), "{shown}");
    assert!(!shown.contains("stale"), "{shown}");
    ok(
        p,
        &[
            "amend",
            "item",
            "CORE-A001",
            "--text",
            "Specs stay under a hundred items.",
        ],
    );
    let shown = ok(p, &["show", "CHK-001"]);
    let a1 = shown
        .lines()
        .find(|l| l.contains("covers CORE-A001"))
        .unwrap();
    let a2 = shown
        .lines()
        .find(|l| l.contains("covers CORE-A002"))
        .unwrap();
    assert!(a1.contains("stale"), "{shown}");
    assert!(!a2.contains("stale"), "{shown}");
    // The views mark it, and a covered item that changed never makes the check-in due.
    ok(p, &["render"]);
    let page = fs::read_to_string(p.join("spec/views/check-ins.md")).unwrap();
    let a1 = page
        .lines()
        .find(|l| l.contains("**Covers:**") && l.contains("CORE-A001"))
        .unwrap();
    assert!(a1.contains("(stale"), "{page}");
    assert!(!codes(p).contains(&"R001".to_owned()), "{:?}", codes(p));
}

/// Set the check-ins with `amend spec`.
fn set(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["amend", "spec"];
    all.extend_from_slice(args);
    ok(dir, &all)
}

const DUE: &str = "area MISC is due a check-in";

#[test]
fn a_due_check_in_notes_warns_or_stays_silent_as_set() {
    let d = repo();
    let p = d.path();
    set(p, &["--checkins-due-after", "2", "--checkins-area", "MISC"]);
    let spec = json_file(p, "spec/spec.json");
    assert_eq!(
        spec["checkins"],
        serde_json::json!({"areas": ["MISC"], "due_after": 2, "due": "note"}),
        "a note by default"
    );
    assert!(
        !assumption(p, "MISC").contains(DUE),
        "one uncovered item of two"
    );
    // Note: after the write and at the end of check.
    assert!(assumption(p, "MISC").contains(DUE));
    assert!(assumption(p, "CORE").contains(DUE), "after each write");
    assert!(ok(p, &["check"]).contains(DUE));
    assert!(!codes(p).contains(&"A008".to_owned()));
    // Warning: a finding, which a check that denies warnings cannot pass.
    set(p, &["--checkins-due", "warning"]);
    assert!(codes(p).contains(&"A008".to_owned()), "{:?}", codes(p));
    refused(p, &["check", "--deny-warnings"]);
    // Nothing: no note and no finding; the views still show it.
    set(p, &["--checkins-due", "nothing", "--loosen"]);
    assert!(!assumption(p, "MISC").contains(DUE));
    assert!(!ok(p, &["check"]).contains(DUE));
    assert!(!codes(p).contains(&"A008".to_owned()), "{:?}", codes(p));
    ok(p, &["render"]);
    let page = fs::read_to_string(p.join("spec/views/check-ins.md")).unwrap();
    assert!(page.contains("| 3 | yes |"), "{page}");
    // A check-in that covers the area settles it.
    set(p, &["--checkins-due", "note"]);
    let out = check_in(p, &["MISC"]);
    assert!(!out.contains(DUE), "{out}");
    assert!(!ok(p, &["check"]).contains(DUE));
}

#[test]
fn a_policy_makes_check_ins_cover_its_areas() {
    let d = repo();
    let p = d.path();
    set(p, &["--checkins-due-after", "1"]);
    assumption(p, "CORE");
    assumption(p, "MISC");
    let check = ok(p, &["check"]);
    assert!(
        !check.contains("is due a check-in"),
        "no area covered: {check}"
    );
    // CORE is of risk high.
    set(p, &["--policy", "high", "--checkins"]);
    let check = ok(p, &["check"]);
    assert!(check.contains("area CORE is due a check-in"), "{check}");
    assert!(!check.contains(DUE), "{check}");
    let guide = ok(p, &["guide"]);
    assert!(
        guide.contains("check-ins cover areas CORE (by its policy)"),
        "{guide}"
    );
}

#[test]
fn easing_the_check_ins_is_refused_without_loosen() {
    let d = repo();
    let p = d.path();
    set(
        p,
        &[
            "--checkins-due-after",
            "5",
            "--checkins-area",
            "CORE",
            "--checkins-area",
            "MISC",
        ],
    );
    // Tightening needs no flag.
    set(
        p,
        &["--checkins-due-after", "3", "--checkins-due", "warning"],
    );
    for args in [
        &["amend", "spec", "--checkins-drop-area", "MISC"][..],
        &["amend", "spec", "--checkins-due-after", "4"],
        &["amend", "spec", "--checkins-due", "note"],
        &["amend", "spec", "--checkins-off"],
    ] {
        let out = refused(p, args);
        assert!(out.contains("--loosen"), "{args:?}: {out}");
        let mut with = args.to_vec();
        with.push("--loosen");
        ok(p, &with);
    }
    assert!(json_file(p, "spec/spec.json").get("checkins").is_none());
    assert!(
        refused(p, &["amend", "spec", "--checkins-area", "CORE"]).contains("--checkins-due-after")
    );
}
