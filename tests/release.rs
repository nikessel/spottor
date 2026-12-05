//! Releases: recorded with their version, date and commit, planned several at once, the check
//! that a release can carry every change to a locked item, and the review each release starts.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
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

/// Run as an agent acting for the owner.
fn agent(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .args(["--date", "2026-11-25", "--for", "owner"])
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .env("SPOTTOR_AGENT", "claude/test")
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

const DECISION: &str = "spec/areas/CORE/decisions/001.json";
const REQUIREMENT: &str = "spec/areas/CORE/requirements/001.json";

/// A git repository with a spec at `spec/` (ceiling and working mode `autonomous`), an area CORE,
/// a need, a decision CORE-D001 rated major and a requirement CORE-R001 rated patch that cites it.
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
    for args in [
        &[
            "new",
            "area",
            "CORE",
            "--name",
            "Core",
            "--purpose",
            "It holds a part.",
            "--risk",
            "low",
        ][..],
        &[
            "new",
            "group",
            "--title",
            "Owner",
            "--description",
            "The owner.",
        ],
        &[
            "new",
            "need",
            "--title",
            "N",
            "--statement",
            "An owner needs Demo to do it.",
            "--serves",
            "GROUP-001=high/likely@2027-01-25",
        ],
        &[
            "new",
            "decision",
            "--area",
            "CORE",
            "--title",
            "D",
            "--ruling",
            "Do it so.",
            "--chosen",
            "json",
            "--summary",
            "So.",
            "--because",
            "It does.",
            "--rejected",
            "otherwise::Not so.::It does not.",
            "--lock-in",
            "major",
        ],
        &[
            "new",
            "requirement",
            "--area",
            "CORE",
            "--title",
            "R",
            "--statement",
            "Demo SHALL do it.",
            "--parent",
            "NEED-001",
            "--risk",
            "low",
            "--lock-in",
            "patch",
            "--enforcer",
            "test:A type cannot see a file.",
            "--cites",
            "CORE-D001",
        ],
    ] {
        ok(p, args);
    }
    d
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

fn last_write(item: &Value) -> &Value {
    item["writes"].as_array().unwrap().last().unwrap()
}

fn acts(item: &Value) -> Vec<String> {
    item["writes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["act"].as_str().unwrap().to_owned())
        .collect()
}

const SPEC: &str = "spec/spec.json";
const CHECK_IN: &str = "spec/check-ins/001.json";

fn json_out(o: &str) -> Value {
    serde_json::from_str(o.trim()).unwrap_or_else(|e| panic!("{e}: {o}"))
}

/// Lock an item by hand.
fn lock(dir: &Path, id: &str) {
    ok(dir, &["amend", "item", id, "--locked", "Scripts parse it."]);
}

/// Change the main text of an item.
fn change(dir: &Path, id: &str, extra: &[&str]) -> String {
    let text = if id.contains("-R") {
        "Demo SHALL do it otherwise."
    } else {
        "Do it otherwise."
    };
    let mut args = vec!["amend", "item", id, "--text", text];
    args.extend_from_slice(extra);
    ok(dir, &args)
}

#[test]
fn a_release_records_version_date_and_commit() {
    let d = repo();
    let p = d.path();
    let git = |args: &[&str]| {
        let o = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .current_dir(p)
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", text(&o));
        String::from_utf8(o.stdout).unwrap().trim().to_owned()
    };
    git(&["commit", "-q", "--allow-empty", "-m", "start"]);
    let head = git(&["rev-parse", "HEAD"]);
    let out = ok(p, &["release", "1.0.0"]);
    assert!(out.contains("released 1.0.0 (the first release)"), "{out}");
    let spec = json_file(p, SPEC);
    assert_eq!(
        spec["releases"]["done"],
        serde_json::json!([{"version": "1.0.0", "date": "2026-11-25", "base": head}]),
        "{spec}"
    );
    assert_eq!(last_write(&spec)["act"], "released", "{spec}");
}

#[test]
fn a_version_that_skips_is_refused() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    for skip in ["1.0.2", "1.2.0", "3.0.0", "1.0.0", "0.9.0", "1.0.1-rc.1"] {
        let out = refused(p, &["release", skip]);
        assert!(out.contains("refused"), "{skip}: {out}");
    }
    let plan = refused(p, &["release", "plan", "1.1.1"]);
    assert!(
        plan.contains("not the next patch, minor or major"),
        "{plan}"
    );
    for next in ["1.0.1", "1.1.0", "2.0.0"] {
        ok(p, &["release", "plan", next]);
    }
    ok(p, &["release", "1.0.1"]);
    let spec = json_file(p, SPEC);
    assert_eq!(
        spec["releases"]["planned"],
        serde_json::json!(["1.1.0", "2.0.0"]),
        "{spec}"
    );
}

#[test]
fn a_first_release_is_needed_before_one_is_planned() {
    let d = repo();
    let p = d.path();
    let out = refused(p, &["release", "plan", "1.0.0"]);
    assert!(out.contains("no release is recorded yet"), "{out}");
}

#[test]
fn a_patch_is_refused_while_a_locked_minor_item_changed() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    ok(p, &["amend", "item", "CORE-R001", "--lock-in", "minor"]);
    lock(p, "CORE-R001");
    change(p, "CORE-R001", &[]);
    let out = refused(p, &["release", "1.0.1"]);
    assert!(
        out.contains("CORE-R001: rated minor; this release is a patch"),
        "{out}"
    );
    let out = ok(p, &["release", "1.1.0"]);
    assert!(out.contains("shipped changes to locked CORE-R001"), "{out}");
    let req = json_file(p, REQUIREMENT);
    assert_eq!(req["locked"]["revision"], revision(p, "CORE-R001"), "{req}");
    assert_eq!(last_write(&req)["act"], "released", "{req}");
}

#[test]
fn a_patch_is_refused_while_a_change_waits_for_the_major() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    ok(p, &["release", "plan", "1.0.1"]);
    ok(p, &["release", "plan", "2.0.0"]);
    lock(p, "CORE-R001");
    change(p, "CORE-R001", &["--release", "2.0.0"]);
    let req = json_file(p, REQUIREMENT);
    assert_eq!(last_write(&req)["release"], "2.0.0", "{req}");
    let out = refused(p, &["release", "1.0.1"]);
    assert!(
        out.contains("CORE-R001: its change is aimed at 2.0.0, a later planned release"),
        "{out}"
    );
    ok(p, &["release", "2.0.0"]);
}

#[test]
fn a_change_goes_to_the_smallest_planned_release() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    for v in ["2.0.0", "1.1.0", "1.0.1"] {
        ok(p, &["release", "plan", v]);
    }
    lock(p, "CORE-D001");
    lock(p, "CORE-R001");
    let too_small = refused(
        p,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--text",
            "Do it otherwise.",
            "--release",
            "1.1.0",
        ],
    );
    assert!(too_small.contains("cannot carry its change"), "{too_small}");
    let unplanned = refused(
        p,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--text",
            "Do it otherwise.",
            "--release",
            "3.0.0",
        ],
    );
    assert!(unplanned.contains("not a planned release"), "{unplanned}");
    change(p, "CORE-D001", &[]);
    change(p, "CORE-R001", &[]);
    assert_eq!(last_write(&json_file(p, DECISION))["release"], "2.0.0");
    assert_eq!(last_write(&json_file(p, REQUIREMENT))["release"], "1.0.1");
    let none = refused(
        p,
        &[
            "amend",
            "item",
            "CORE-R001",
            "--title",
            "R2",
            "--release",
            "2.0.0",
        ],
    );
    assert!(none.contains("changes none"), "{none}");
}

#[test]
fn an_unplanned_change_to_a_locked_item_warns() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    lock(p, "CORE-D001");
    let unlocked = ok(p, &["check"]);
    assert!(!unlocked.contains("V001"), "{unlocked}");
    change(p, "CORE-D001", &[]);
    let out = ok(p, &["check"]);
    assert!(out.contains("V001"), "{out}");
    assert!(out.contains("no planned release can carry it"), "{out}");
    let shown = ok(p, &["show", "CORE-D001"]);
    assert!(
        shown.contains("no planned release can carry its change"),
        "{shown}"
    );
    let config = p.join("spottor.toml");
    let mut c = fs::read_to_string(&config).unwrap();
    c = c.replace("[lints]\n", "[lints]\nlocked-change-unplanned = \"deny\"\n");
    fs::write(&config, c).unwrap();
    lock(p, "CORE-R001");
    let denied = refused(
        p,
        &[
            "amend",
            "item",
            "CORE-R001",
            "--text",
            "Demo SHALL do it otherwise.",
        ],
    );
    assert!(denied.contains("V001"), "{denied}");
}

#[test]
fn a_patch_ships_while_a_major_is_planned() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    ok(p, &["release", "plan", "1.0.1"]);
    ok(p, &["release", "plan", "2.0.0"]);
    lock(p, "CORE-D001");
    lock(p, "CORE-R001");
    change(p, "CORE-R001", &[]);
    ok(p, &["release", "1.0.1"]);
    let spec = json_file(p, SPEC);
    assert_eq!(
        spec["releases"]["planned"],
        serde_json::json!(["2.0.0"]),
        "{spec}"
    );
    change(p, "CORE-D001", &[]);
    let shown = ok(p, &["show", "CORE-D001"]);
    assert!(
        shown.contains("its change goes in the planned release 2.0.0"),
        "{shown}"
    );
    ok(p, &["release", "2.0.0"]);
    let spec = json_file(p, SPEC);
    assert!(spec["releases"].get("planned").is_none(), "{spec}");
    let versions: Vec<&str> = spec["releases"]["done"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["version"].as_str().unwrap())
        .collect();
    assert_eq!(versions, ["1.0.0", "1.0.1", "2.0.0"]);
}

#[test]
fn a_release_starts_a_review_of_its_unlocked_items() {
    let d = repo();
    let p = d.path();
    lock(p, "CORE-D001");
    let out = ok(p, &["release", "1.0.0"]);
    assert!(out.contains("review CHK-001 asks about 1 items"), "{out}");
    let chk = json_file(p, CHECK_IN);
    assert!(chk["status"]["proposed"].is_object(), "{chk}");
    assert_eq!(chk["release"]["version"], "1.0.0", "{chk}");
    let covered: Vec<&String> = chk["covers"].as_object().unwrap().keys().collect();
    assert_eq!(covered, ["CORE-R001"], "a locked item is not asked about");
    let again = ok(p, &["release", "1.0.1"]);
    assert!(again.contains("no item is left to review"), "{again}");
    change(p, "CORE-R001", &[]);
    let changed = ok(p, &["release", "1.0.2"]);
    assert!(
        changed.contains("review CHK-002 asks about 1 items"),
        "{changed}"
    );
}

#[test]
fn a_review_answer_locks_at_the_release_and_rerates() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    let rerate_alone = refused(
        p,
        &[
            "release",
            "answer",
            "CHK-001",
            "--locked",
            "CORE-D001",
            "--rerate",
            "CORE-R001=high",
        ],
    );
    assert!(
        rerate_alone.contains("not answered in this write"),
        "{rerate_alone}"
    );
    let out = ok(
        p,
        &[
            "release",
            "answer",
            "CHK-001",
            "--locked",
            "CORE-D001",
            "--rerate",
            "CORE-D001=minor",
        ],
    );
    assert!(out.contains("1 left to answer"), "{out}");
    let dec = json_file(p, DECISION);
    assert_eq!(dec["locked"]["at"], "1.0.0", "{dec}");
    assert_eq!(dec["lock_in"], "minor", "{dec}");
    assert_eq!(dec["locked"]["revision"], revision(p, "CORE-D001"), "{dec}");
    let twice = refused(
        p,
        &["release", "answer", "CHK-001", "--unlocked", "CORE-D001"],
    );
    assert!(twice.contains("answered in CHK-001 already"), "{twice}");
    let out = ok(
        p,
        &[
            "release",
            "answer",
            "CHK-001",
            "--unlocked",
            "CORE-R001",
            "--rerate",
            "CORE-R001=high",
        ],
    );
    assert!(out.contains("the review is answered"), "{out}");
    assert_eq!(json_file(p, REQUIREMENT)["risk"], "high");
    let chk = json_file(p, CHECK_IN);
    assert!(chk["status"]["active"].is_object(), "{chk}");
    assert_eq!(
        chk["release"]["verdicts"],
        serde_json::json!({
            "CORE-D001": {"locked": true, "lock_in": "minor"},
            "CORE-R001": {"locked": false, "risk": "high"}
        }),
        "{chk}"
    );
}

#[test]
fn nothing_changes_settles_a_review_in_one_write() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    let (dec, req) = (json_file(p, DECISION), json_file(p, REQUIREMENT));
    let bare = refused(p, &["release", "answer", "CHK-001"]);
    assert!(bare.contains("--rest locked|unlocked"), "{bare}");
    let out = ok(p, &["release", "answer", "CHK-001", "--rest", "unlocked"]);
    assert!(
        out.contains("answered 2 items of CHK-001, 0 locked; the review is answered"),
        "{out}"
    );
    assert_eq!(json_file(p, DECISION), dec, "the items are not written");
    assert_eq!(json_file(p, REQUIREMENT), req, "the items are not written");
    let chk = json_file(p, CHECK_IN);
    assert!(chk["status"]["active"].is_object(), "{chk}");
    assert_eq!(acts(&chk), ["created", "amended", "status"], "{chk}");
}

#[test]
fn an_owner_review_refuses_an_autonomous_answer() {
    let d = repo();
    let p = d.path();
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "low",
            "--release-review",
            "owner",
        ],
    );
    let o = agent(p, &["release", "1.0.0"]);
    assert!(o.status.success(), "{}", text(&o));
    let o = agent(p, &["release", "answer", "CHK-001", "--rest", "unlocked"]);
    assert!(!o.status.success(), "taken: {}", text(&o));
    assert!(
        text(&o).contains("asks the owner to answer"),
        "{}",
        text(&o)
    );
    let o = agent(
        p,
        &[
            "release",
            "answer",
            "CHK-001",
            "--rest",
            "unlocked",
            "--mode",
            "recommend:agent_first:took",
        ],
    );
    assert!(o.status.success(), "{}", text(&o));
}

#[test]
fn a_policy_with_no_release_review_leaves_its_items_out() {
    let d = repo();
    let p = d.path();
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "low",
            "--release-review",
            "none",
        ],
    );
    let out = ok(p, &["release", "1.0.0"]);
    assert!(out.contains("no item is left to review"), "{out}");
}

#[test]
fn lowering_who_answers_release_reviews_is_refused_without_loosen() {
    let d = repo();
    let p = d.path();
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "low",
            "--release-review",
            "owner",
        ],
    );
    let out = refused(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "low",
            "--release-review",
            "agent",
        ],
    );
    assert!(
        out.contains("the reviewer of releases of the policy of risk low"),
        "{out}"
    );
    ok(
        p,
        &[
            "amend",
            "spec",
            "--policy",
            "low",
            "--release-review",
            "agent",
            "--loosen",
        ],
    );
}

#[test]
fn release_prints_json_for_ci() {
    let d = repo();
    let p = d.path();
    let dry = json_out(&ok(
        p,
        &["--format", "json", "--dry-run", "release", "1.0.0"],
    ));
    assert_eq!(dry["dry_run"], true, "{dry}");
    assert!(
        json_file(p, SPEC).get("releases").is_none(),
        "a dry run writes nothing"
    );
    let v = json_out(&ok(p, &["--format", "json", "release", "1.0.0"]));
    assert_eq!(v["released"], "1.0.0", "{v}");
    assert_eq!(v["kind"], "first", "{v}");
    assert_eq!(v["review"], "CHK-001", "{v}");
    assert_eq!(v["items"], 2, "{v}");
    lock(p, "CORE-D001");
    change(p, "CORE-D001", &[]);
    let o = run(p, &["--format", "json", "release", "1.1.0"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    let v = json_out(&String::from_utf8_lossy(&o.stdout));
    assert_eq!(
        v["refused"],
        serde_json::json!([{"item": "CORE-D001", "why": "rated major; this release is a minor"}]),
        "{v}"
    );
}

#[test]
fn the_views_list_each_planned_release_and_its_changes() {
    let d = repo();
    let p = d.path();
    ok(p, &["release", "1.0.0"]);
    ok(p, &["release", "plan", "1.0.1"]);
    ok(p, &["release", "plan", "2.0.0"]);
    lock(p, "CORE-D001");
    lock(p, "CORE-R001");
    change(p, "CORE-D001", &[]);
    change(p, "CORE-R001", &[]);
    ok(p, &["render"]);
    let page = fs::read_to_string(p.join("spec/views/releases.md")).unwrap();
    let patch = page.find("### 1.0.1 (patch)").expect(&page);
    let major = page.find("### 2.0.0 (major)").expect(&page);
    let r = page.find("CORE-R001").expect(&page);
    let d1 = page.find("CORE-D001").expect(&page);
    assert!(patch < r && r < major && major < d1, "{page}");
    assert!(page.contains("| 1.0.0 | 2026-11-25 | - |"), "{page}");
    let shown = ok(p, &["show", "CORE-R001"]);
    assert!(shown.contains("cheap now"), "{shown}");
}
