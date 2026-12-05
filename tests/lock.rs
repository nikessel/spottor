//! Locks: the owner's record that users rely on a decision or a requirement as it is, by hand with
//! a reason (or by a release's review); taking one off loosens a limit on the agent.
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

/// The page of area CORE in the views, rendered anew.
fn core_page(dir: &Path) -> String {
    ok(dir, &["render"]);
    fs::read_to_string(dir.join("spec/views/areas/CORE.md")).unwrap()
}

#[test]
fn a_lock_records_the_revision_and_why() {
    let d = repo();
    let p = d.path();
    let out = ok(
        p,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--locked",
            "Scripts parse its output.",
        ],
    );
    assert!(out.contains("locked CORE-D001"), "{out}");
    let dec = json_file(p, DECISION);
    assert_eq!(dec["locked"]["revision"], revision(p, "CORE-D001"), "{dec}");
    assert_eq!(dec["locked"]["why"], "Scripts parse its output.", "{dec}");
    assert_eq!(dec["lock_in"], "major", "a lock leaves the rating: {dec}");
    assert_eq!(last_write(&dec)["act"], "locked", "{dec}");
    assert_eq!(
        last_write(&dec)["why"],
        "Scripts parse its output.",
        "{dec}"
    );
    ok(
        p,
        &[
            "amend",
            "item",
            "CORE-R001",
            "--locked",
            "Users rely on it.",
        ],
    );
    let req = json_file(p, REQUIREMENT);
    assert_eq!(req["locked"]["revision"], revision(p, "CORE-R001"), "{req}");
    assert_eq!(req["locked"]["why"], "Users rely on it.", "{req}");
    // A lock that a release's review recorded reads too, and names the release.
    let mut req = req;
    req["locked"] = serde_json::json!({"revision": revision(p, "CORE-R001"), "at": "1.3.0"});
    fs::write(
        p.join(REQUIREMENT),
        serde_json::to_string_pretty(&req).unwrap(),
    )
    .unwrap();
    let shown = ok(p, &["show", "CORE-R001"]);
    assert!(shown.contains("locked at 1.3.0"), "{shown}");
    let check = run(p, &["check"]);
    assert!(!text(&check).contains("S001"), "{}", text(&check));
    // Locked once is enough: a second lock would move the revision it holds.
    let again = refused(p, &["amend", "item", "CORE-D001", "--locked", "Again."]);
    assert!(again.contains("already"), "{again}");
    // Only a decision or a requirement is locked.
    let need = refused(p, &["amend", "item", "NEED-001", "--locked", "No."]);
    assert!(
        need.contains("only a decision or a requirement is locked"),
        "{need}"
    );
}

#[test]
fn locking_by_hand_needs_a_reason() {
    let d = repo();
    let p = d.path();
    refused(p, &["amend", "item", "CORE-D001", "--locked"]);
    let blank = refused(p, &["amend", "item", "CORE-D001", "--locked", "  "]);
    assert!(blank.contains("empty"), "{blank}");
    assert!(json_file(p, DECISION).get("locked").is_none());
    ok(
        p,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--locked",
            "Users rely on it.",
        ],
    );
    refused(
        p,
        &["--loosen", "amend", "item", "CORE-D001", "--unlocked", ""],
    );
    assert!(json_file(p, DECISION)["locked"].is_object());
    let out = ok(
        p,
        &[
            "--loosen",
            "amend",
            "item",
            "CORE-D001",
            "--unlocked",
            "It was never published.",
        ],
    );
    assert!(out.contains("unlocked CORE-D001"), "{out}");
    let dec = json_file(p, DECISION);
    assert!(dec.get("locked").is_none(), "{dec}");
    let unlocked = dec["writes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["act"] == "unlocked")
        .unwrap_or_else(|| panic!("no unlocked write: {dec}"));
    assert_eq!(unlocked["why"], "It was never published.", "{dec}");
    let shown = ok(p, &["show", "CORE-D001"]);
    assert!(
        shown.contains("unlocked at autonomous by tester: It was never published."),
        "{shown}"
    );
    // A lock or an unlock is a write of its own.
    refused(
        p,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--locked",
            "Why.",
            "--title",
            "T",
        ],
    );
}

#[test]
fn unlocking_an_item_is_refused_without_loosen() {
    let d = repo();
    let p = d.path();
    ok(
        p,
        &[
            "amend",
            "item",
            "CORE-R001",
            "--locked",
            "Users rely on it.",
        ],
    );
    let out = refused(
        p,
        &[
            "amend",
            "item",
            "CORE-R001",
            "--unlocked",
            "Nobody uses it.",
        ],
    );
    assert!(out.contains("--loosen"), "{out}");
    assert!(out.contains("the lock of CORE-R001"), "{out}");
    assert!(json_file(p, REQUIREMENT)["locked"].is_object());
    ok(
        p,
        &[
            "--loosen",
            "amend",
            "item",
            "CORE-R001",
            "--unlocked",
            "Nobody uses it.",
        ],
    );
    let req = json_file(p, REQUIREMENT);
    let acts = acts(&req);
    assert!(
        acts.ends_with(&["unlocked".to_owned(), "loosened".to_owned()]),
        "{acts:?}"
    );
    let not = refused(p, &["amend", "item", "CORE-R001", "--unlocked", "Again."]);
    assert!(not.contains("not locked"), "{not}");
}

#[test]
fn locking_is_taken_above_the_ceiling() {
    let d = repo();
    let p = d.path();
    ok(p, &["amend", "spec", "--ceiling", "options"]);
    // A plain amend at autonomous is above the ceiling now...
    let above = refused(p, &["amend", "item", "CORE-D001", "--title", "New"]);
    assert!(above.contains("above its ceiling"), "{above}");
    // ...but a lock only tightens a limit on the agent.
    ok(
        p,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--locked",
            "Users rely on it.",
        ],
    );
    assert!(json_file(p, DECISION)["locked"].is_object());
}

#[test]
fn the_views_show_how_an_item_is_locked() {
    let d = repo();
    let p = d.path();
    let shown = ok(p, &["show", "CORE-D001"]);
    assert!(shown.contains("lock-in major; not locked"), "{shown}");
    assert!(shown.contains("a change: free"), "{shown}");
    let page = core_page(p);
    assert!(page.contains("- **Lock:** not locked"), "{page}");
    ok(
        p,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--locked",
            "Scripts parse its output.",
        ],
    );
    let shown = ok(p, &["show", "CORE-D001"]);
    assert!(
        shown.contains("lock-in major; locked by hand: Scripts parse its output."),
        "{shown}"
    );
    assert!(
        shown.contains("a change: locked: a change needs a major release"),
        "{shown}"
    );
    let json: Value =
        serde_json::from_str(&ok(p, &["--format", "json", "show", "CORE-D001"])).unwrap();
    assert_eq!(json["lock"]["lock_in"], "major", "{json}");
    let page = core_page(p);
    assert!(
        page.contains("- **Lock:** locked by hand: Scripts parse its output."),
        "{page}"
    );
    // A lock by a release names it.
    let before = revision(p, "CORE-R001");
    let mut req = json_file(p, REQUIREMENT);
    req["locked"] = serde_json::json!({"revision": before, "at": "1.3.0"});
    fs::write(
        p.join(REQUIREMENT),
        serde_json::to_string_pretty(&req).unwrap(),
    )
    .unwrap();
    assert!(core_page(p).contains("- **Lock:** locked at 1.3.0"));
    // A change since the lock shows, with the revision locked.
    let was = revision(p, "CORE-D001");
    ok(
        p,
        &["amend", "item", "CORE-D001", "--text", "Do it another way."],
    );
    let page = core_page(p);
    assert!(
        page.contains(&format!(
            "- **Lock:** changed since revision {was}; locked by hand: Scripts parse its output."
        )),
        "{page}"
    );
}

#[test]
fn amend_item_corrects_a_lock_in() {
    let d = repo();
    let p = d.path();
    let before = revision(p, "CORE-R001");
    let out = ok(p, &["amend", "item", "CORE-R001", "--lock-in", "minor"]);
    assert!(out.contains("amended CORE-R001"), "{out}");
    let req = json_file(p, REQUIREMENT);
    assert_eq!(req["lock_in"], "minor", "{req}");
    assert_eq!(
        revision(p, "CORE-R001"),
        before,
        "a rating is not part of the revision"
    );
    let need = refused(p, &["amend", "item", "NEED-001", "--lock-in", "minor"]);
    assert!(need.contains("only a decision or a requirement"), "{need}");
}
