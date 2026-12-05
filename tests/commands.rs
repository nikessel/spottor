//! The writing commands end to end: new for every kind, amend, link, unlink, status, move, and
//! the commands that read history from git (check --base, move --collisions).
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use spottor::cli::git::{Git, MainSource};
use spottor::model::id::ItemId;
use spottor::model::kinds::Answer;
use spottor::model::spec::Resolution;
use spottor::store::Repo;
use spottor::store::config::Config;
use spottor::store::load::{Outcome, load};

fn spottor(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .args(["--date", "2026-11-25", "--author", "tester"])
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

fn ok(dir: &Path, args: &[&str]) -> String {
    let o = spottor(dir, args);
    assert!(o.status.success(), "{args:?}: {}", text(&o));
    text(&o)
}

fn refused(dir: &Path, args: &[&str]) -> String {
    let o = spottor(dir, args);
    assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o));
    text(&o)
}

/// A spec-wide id, built so no id of spottor's own spec is written in this file.
fn sid(prefix: &str, n: u32) -> String {
    format!("{prefix}-{n:03}")
}

fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .args([
            "-c",
            "user.name=tester",
            "-c",
            "user.email=tester@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run git");
    assert!(o.status.success(), "git {args:?}: {}", text(&o));
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

fn git_repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "main"]);
    d
}

fn commit_all(dir: &Path, msg: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", msg]);
}

fn read(dir: &Path, rel: &str) -> String {
    fs::read_to_string(dir.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// These tests are about the commands, not the language: its checks are allowed.
fn allow_lang(dir: &Path) {
    let path = dir.join("spottor.toml");
    let mut config = fs::read_to_string(&path).unwrap_or_default();
    config.push_str("\n[lints]\nlang = \"allow\"\n");
    fs::write(path, config).unwrap();
}

/// The question and options of the decision of `spec_in`, each option argued.
const DECISION_OPTIONS: &str = r#"question = "Which format holds the spec?"

[options.json]
summary = "JSON."
gain = "Any program reads it."
cost = "No comments."
because = "Any program reads it."

[options.toml]
summary = "TOML."
gain = "People write it by hand."
cost = "Enums are awkward."
because = "Awkward enums."
"#;

/// The options of a question, each argued.
const QUESTION_OPTIONS: &str = r#"[options.json]
summary = "JSON files."
gain = "Any program reads them."
cost = "No comments."

[options.toml]
summary = "TOML files."
gain = "People write them by hand."
cost = "Enums are awkward."
"#;

/// A spec with areas SHIP and CORE (CORE may depend on SHIP), a group, a need, a decision and a
/// requirement that refines the need and cites the decision.
fn spec_in(dir: &Path) {
    fs::write(dir.join("decision.toml"), DECISION_OPTIONS).unwrap();
    ok(
        dir,
        &[
            "new",
            "spec",
            "spec",
            "--title",
            "Demo",
            "--work",
            "autonomous",
            "--ceiling",
            "autonomous",
        ],
    );
    allow_lang(dir);
    ok(
        dir,
        &[
            "new",
            "area",
            "SHIP",
            "--name",
            "Ship",
            "--purpose",
            "Shipping.",
            "--risk",
            "low",
        ],
    );
    ok(
        dir,
        &[
            "new",
            "area",
            "CORE",
            "--name",
            "Core",
            "--purpose",
            "The core.",
            "--risk",
            "low",
            "--may-depend-on",
            "SHIP",
        ],
    );
    ok(
        dir,
        &[
            "new",
            "group",
            "--context",
            "It is here for the test.",
            "--title",
            "Author",
            "--description",
            "The author.",
        ],
    );
    ok(
        dir,
        &[
            "new",
            "need",
            "--context",
            "It is here for the test.",
            "--title",
            "N",
            "--statement",
            "A developer can explain it.",
            "--serves",
            &format!("{}=high/likely@2027-01-25", sid("GROUP", 1)),
        ],
    );
    ok(
        dir,
        &[
            "new",
            "decision",
            "--context",
            "It is here for the test.",
            "--area",
            "CORE",
            "--title",
            "D",
            "--ruling",
            "Use JSON.",
            "--chosen",
            "json",
            "--options-file",
            "decision.toml",
            "--lock-in",
            "major",
        ],
    );
    requirement(dir, "CORE", &["--cites", "CORE-D001"]);
}

fn requirement(dir: &Path, area: &str, extra: &[&str]) -> String {
    let need = sid("NEED", 1);
    let mut args = vec![
        "new",
        "requirement",
        "--context",
        "It is here for the test.",
        "--area",
        area,
        "--title",
        "R",
        "--statement",
        "The tool SHALL do it.",
        "--parent",
        &need,
        "--risk",
        "low",
        "--lock-in",
        "patch",
        "--enforcer",
        "test:A type cannot see a file.",
    ];
    args.extend_from_slice(extra);
    ok(dir, &args)
}

fn check(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let mut all = vec!["check"];
    all.extend_from_slice(args);
    let o = spottor(dir, &all);
    (o.status.code(), text(&o))
}

fn loaded(dir: &Path) -> spottor::model::Spec {
    match load(&dir.join("spec"), Path::new("spec")).unwrap() {
        Outcome::Loaded(l) => l.spec,
        Outcome::Unreadable(d) => panic!("{d:?}"),
    }
}

#[test]
fn every_kind_is_created_through_the_transaction_with_its_writer() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    fs::write(dir.join("question.toml"), QUESTION_OPTIONS).unwrap();
    ok(
        dir,
        &[
            "new",
            "wont",
            "--context",
            "It is here for the test.",
            "--title",
            "No server",
            "--statement",
            "The tool runs no server.",
            "--guard",
            "A builder would add a web server to show the views.",
        ],
    );
    ok(
        dir,
        &[
            "new",
            "dimension",
            "--context",
            "It is here for the test.",
            "--title",
            "Disk",
            "--kind",
            "fault",
            "--meaning",
            "The disk fills.",
            "--degree",
            "nearly full",
            "--degree",
            "full",
        ],
    );
    ok(
        dir,
        &[
            "new",
            "question",
            "--context",
            "It is here for the test.",
            "--area",
            "CORE",
            "--title",
            "Q",
            "--question",
            "Which format?",
            "--options-file",
            "question.toml",
        ],
    );
    ok(
        dir,
        &[
            "new",
            "assumption",
            "--context",
            "It is here for the test.",
            "--area",
            "CORE",
            "--title",
            "A",
            "--statement",
            "Specs stay small.",
            "--grade",
            "medium@2027-01-25",
            "--signpost",
            "A spec passes a thousand items.",
        ],
    );
    ok(
        dir,
        &[
            "new",
            "spike",
            "--context",
            "It is here for the test.",
            "--area",
            "CORE",
            "--title",
            "S",
            "--aim",
            "Learn how fast a load is.",
            "--ends",
            "2027-01-25",
        ],
    );
    fs::create_dir_all(dir.join("spec/areas/CORE/reports")).unwrap();
    fs::write(
        dir.join("spec/areas/CORE/reports/timing.md"),
        "# Timing\n\nFast.\n",
    )
    .unwrap();
    ok(
        dir,
        &[
            "new",
            "report",
            "--context",
            "It is here for the test.",
            "--area",
            "CORE",
            "--title",
            "Timing",
            "--file",
            "timing.md",
            "--grade",
            "medium@2027-01-25",
        ],
    );
    for rel in [
        "spec/non-goals/001.json",
        "spec/dimensions/001.json",
        "spec/areas/CORE/questions/001.json",
        "spec/areas/CORE/assumptions/001.json",
        "spec/areas/CORE/spikes/001.json",
        "spec/areas/CORE/reports/001.json",
    ] {
        let f = read(dir, rel);
        assert!(f.contains("\"act\": \"created\""), "{rel}: {f}");
        assert!(f.contains("\"name\": \"tester\""), "{rel}: {f}");
        assert!(f.contains("\"mode\": \"autonomous\""), "{rel}: {f}");
    }
    let report = read(dir, "spec/areas/CORE/reports/001.json");
    assert!(report.contains("\"file\": \"timing.md\""), "{report}");
    let (code, out) = check(dir, &["--deny-warnings"]);
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn a_flag_of_another_kind_is_refused_before_the_command_runs() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    let out = refused(
        dir,
        &[
            "new",
            "question",
            "--context",
            "It is here for the test.",
            "--area",
            "CORE",
            "--title",
            "Q",
            "--question",
            "Which?",
            "--grade",
            "medium@2027-01-25",
        ],
    );
    assert!(out.contains("--grade"), "{out}");
    assert!(!dir.join("spec/areas/CORE/questions").exists());
}

#[test]
fn amend_rewords_an_item_and_keeps_its_id() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    let out = ok(
        dir,
        &[
            "amend",
            "item",
            "CORE-R001",
            "--text",
            "The tool SHALL do it at once.",
        ],
    );
    ok(
        dir,
        &[
            "context",
            "CORE-R001",
            "--overview",
            "Waiting costs the author.",
        ],
    );
    assert!(out.contains("amended CORE-R001"), "{out}");
    let req = read(dir, "spec/areas/CORE/requirements/001.json");
    assert!(req.contains("The tool SHALL do it at once."), "{req}");
    assert!(req.contains("Waiting costs the author."), "{req}");
    assert!(req.contains("\"act\": \"amended\""), "{req}");
    assert!(!dir.join("spec/areas/CORE/requirements/002.json").exists());
}

#[test]
fn a_later_parent_needs_its_reason_and_unlinking_the_first_promotes_the_next() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    requirement(dir, "CORE", &[]);
    let out = refused(dir, &["link", "CORE-R002", "CORE-R001"]);
    assert!(out.contains("--reason"), "{out}");
    ok(
        dir,
        &[
            "link",
            "CORE-R002",
            "CORE-R001",
            "--reason",
            "It narrows that one.",
        ],
    );
    let req = read(dir, "spec/areas/CORE/requirements/002.json");
    assert!(req.contains("It narrows that one."), "{req}");
    ok(dir, &["unlink", "CORE-R002", &sid("NEED", 1)]);
    let req: serde_json::Value =
        serde_json::from_str(&read(dir, "spec/areas/CORE/requirements/002.json")).unwrap();
    let parents = req["parents"].as_array().unwrap();
    assert_eq!(parents.len(), 1, "{req}");
    assert_eq!(parents[0]["parent"], "CORE-R001");
    assert!(parents[0].get("reason").is_none(), "{req}");
    let out = refused(dir, &["unlink", "CORE-R002", "CORE-R001"]);
    assert!(out.contains("only parent"), "{out}");
}

#[test]
fn a_need_links_a_group_only_with_a_grade() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    ok(
        dir,
        &[
            "new",
            "group",
            "--title",
            "Users",
            "--description",
            "Open-source users.",
        ],
    );
    let (need, group) = (sid("NEED", 1), sid("GROUP", 2));
    let out = refused(dir, &["link", &need, &group]);
    assert!(out.contains("--grade"), "{out}");
    ok(dir, &["link", &need, &group, "--grade", "low@2027-01-25"]);
    let f = read(dir, "spec/needs/001.json");
    assert!(f.contains(&format!("\"{group}\"")), "{f}");
    assert!(f.contains("\"act\": \"linked\""), "{f}");
}

#[test]
fn a_grade_given_with_no_review_point_gets_the_configured_one() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    let path = dir.join("spottor.toml");
    let config = fs::read_to_string(&path).unwrap();
    fs::write(
        path,
        format!("{config}[review.points]\nmedium = \"3w\"\n[review.kinds.need]\nlow = \"1w\"\n"),
    )
    .unwrap();
    ok(
        dir,
        &[
            "new",
            "assumption",
            "--area",
            "CORE",
            "--title",
            "A",
            "--statement",
            "Specs stay small.",
            "--grade",
            "medium",
            "--signpost",
            "A spec passes a thousand items.",
        ],
    );
    let f = read(dir, "spec/areas/CORE/assumptions/001.json");
    assert!(
        f.contains("2026-12-16"),
        "three weeks after 2026-11-25: {f}"
    );
    ok(
        dir,
        &[
            "new",
            "group",
            "--title",
            "Users",
            "--description",
            "Open-source users.",
        ],
    );
    ok(
        dir,
        &["link", &sid("NEED", 1), &sid("GROUP", 2), "--grade", "low"],
    );
    let f = read(dir, "spec/needs/001.json");
    assert!(
        f.contains("2026-12-02"),
        "the need's own wait, one week: {f}"
    );
}

#[test]
fn retiring_moves_the_item_to_the_retired_file_with_its_cause() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    requirement(dir, "CORE", &[]);
    ok(dir, &["status", "CORE-R002", "active"]);
    assert!(read(dir, "spec/areas/CORE/requirements/002.json").contains("\"active\""));
    ok(
        dir,
        &[
            "status",
            "CORE-R002",
            "retired",
            "--cause",
            "superseded-by:CORE-R001",
        ],
    );
    assert!(!dir.join("spec/areas/CORE/requirements/002.json").exists());
    let retired = read(dir, "spec/.retired/requirement.json");
    assert!(retired.contains("\"CORE-R002\""), "{retired}");
    assert!(
        retired.contains("\"superseded_by\": \"CORE-R001\""),
        "{retired}"
    );
    let out = refused(dir, &["status", "CORE-R002", "active"]);
    assert!(out.contains("does not come back"), "{out}");
    let (code, out) = check(dir, &[]);
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn retiring_needs_a_cause_that_fits_the_kind() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    let out = refused(dir, &["status", "CORE-R001", "retired"]);
    assert!(out.contains("--cause"), "{out}");
    let out = refused(
        dir,
        &["status", "CORE-R001", "retired", "--cause", "answered"],
    );
    assert!(out.contains("for a question"), "{out}");
    assert!(dir.join("spec/areas/CORE/requirements/001.json").exists());
}

#[test]
fn a_decision_answers_a_question_on_both_sides() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    for t in ["Q1", "Q2"] {
        ok(
            dir,
            &[
                "new",
                "question",
                "--area",
                "CORE",
                "--title",
                t,
                "--question",
                "Which?",
            ],
        );
    }
    ok(
        dir,
        &[
            "new",
            "decision",
            "--area",
            "CORE",
            "--title",
            "D2",
            "--ruling",
            "Use YAML.",
            "--chosen",
            "yaml",
            "--summary",
            "YAML.",
            "--because",
            "People read it.",
            "--rejected",
            "toml::TOML.::Awkward enums.",
            "--lock-in",
            "patch",
            "--answers",
            "CORE-Q001",
        ],
    );
    let spec = loaded(dir);
    let (q1, q2) = ("CORE-Q001".to_owned(), "CORE-Q002".to_owned());
    let answer = |spec: &spottor::model::Spec, q: &str| {
        spec.questions
            .iter()
            .find(|(id, _)| id.to_string() == q)
            .and_then(|(_, q)| q.answer.clone())
    };
    assert!(
        matches!(answer(&spec, &q1), Some(Answer::Decision(d)) if d.to_string() == "CORE-D002"),
        "{:?}",
        answer(&spec, &q1)
    );
    // Linked from the question's side, the decision names it too; unlinked from the decision's
    // side, neither does.
    ok(dir, &["link", &q2, "CORE-D001"]);
    let spec = loaded(dir);
    let d1 = spec
        .decisions
        .iter()
        .find(|(id, _)| id.to_string() == "CORE-D001")
        .unwrap()
        .1;
    assert_eq!(
        d1.answers.as_ref().map(ToString::to_string),
        Some(q2.clone())
    );
    let out = refused(dir, &["link", "CORE-D002", &q2]);
    assert!(out.contains("answers CORE-Q001"), "{out}");
    ok(dir, &["unlink", "CORE-D001", &q2]);
    let spec = loaded(dir);
    assert_eq!(answer(&spec, &q2), None);
    let (code, out) = check(dir, &[]);
    assert_eq!(code, Some(0), "{out}");
    // An answered question retires as answered.
    ok(dir, &["status", &q1, "retired", "--cause", "answered"]);
}

#[test]
fn move_gives_the_item_the_next_id_of_the_other_area() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    let out = ok(dir, &["move", "CORE-D001", "--to", "SHIP"]);
    assert!(out.contains("moved CORE-D001 to SHIP-D001"), "{out}");
    assert!(!dir.join("spec/areas/CORE/decisions/001.json").exists());
    let moved = read(dir, "spec/areas/SHIP/decisions/001.json");
    assert!(moved.contains("Use JSON."), "{moved}");
    assert!(moved.contains("\"act\": \"moved\""), "{moved}");
}

#[test]
fn a_move_rewrites_each_mention_of_the_old_id() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    ok(dir, &["move", "CORE-D001", "--to", "SHIP"]);
    let req = read(dir, "spec/areas/CORE/requirements/001.json");
    assert!(req.contains("\"SHIP-D001\""), "{req}");
    assert!(!req.contains("\"CORE-D001\""), "{req}");
    // A mention as a map key follows too: a need's served group.
    ok(dir, &["move", &sid("GROUP", 1)]);
    let need = read(dir, "spec/needs/001.json");
    assert!(need.contains(&format!("\"{}\"", sid("GROUP", 2))), "{need}");
    assert!(
        !need.contains(&format!("\"{}\"", sid("GROUP", 1))),
        "{need}"
    );
    let (code, out) = check(dir, &[]);
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn an_old_id_still_leads_to_the_item_that_holds_it_now() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    ok(dir, &["move", "CORE-D001", "--to", "SHIP"]);
    ok(dir, &["move", "SHIP-D001"]);
    let spec = loaded(dir);
    let old = ItemId::parse("CORE-D001").unwrap();
    let now = ItemId::parse("SHIP-D002").unwrap();
    assert_eq!(spec.resolve(&old), Resolution::Moved(now.clone()));
    assert_eq!(
        spec.resolve(&ItemId::parse("SHIP-D001").unwrap()),
        Resolution::Moved(now.clone())
    );
    let out = ok(dir, &["amend", "item", "CORE-D001", "--title", "Format"]);
    assert!(out.contains("amended SHIP-D002"), "{out}");
    // Every command that names an item follows an old id: review, defer, anchor, and a new
    // item's parent and citations.
    let out = ok(dir, &["review", "CORE-D001", "--note", "Still right."]);
    assert!(
        out.contains("wrote spec/areas/SHIP/decisions/002.json"),
        "{out}"
    );
    let out = ok(
        dir,
        &[
            "defer",
            "CORE-D001",
            "--act",
            "decide",
            "--until",
            "2027-01-25",
            "--reason",
            "The format waits on the reader.",
        ],
    );
    assert!(
        out.contains("wrote spec/areas/SHIP/decisions/002.json"),
        "{out}"
    );
    ok(dir, &["move", &sid("NEED", 1)]);
    let out = requirement(dir, "CORE", &["--cites", "CORE-D001"]);
    assert!(out.contains("created CORE-R002"), "{out}");
    let req = read(dir, "spec/areas/CORE/requirements/002.json");
    assert!(req.contains(&format!("\"{}\"", sid("NEED", 2))), "{req}");
    assert!(req.contains("\"SHIP-D002\""), "{req}");
    ok(dir, &["move", "CORE-R002", "--to", "SHIP"]);
    fs::write(dir.join("notes.md"), "# Notes\n").unwrap();
    let out = ok(dir, &["anchor", "CORE-R002", "--impl", "notes.md"]);
    assert!(out.contains("SHIP-R001: implemented by notes.md"), "{out}");
}

#[test]
fn an_id_given_once_is_not_given_again_after_a_move() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    requirement(dir, "CORE", &[]);
    ok(dir, &["move", "CORE-R002", "--to", "SHIP"]);
    let out = requirement(dir, "CORE", &[]);
    assert!(out.contains("created CORE-R003"), "{out}");
}

#[test]
fn check_against_a_base_reports_only_the_errors_that_are_new() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    requirement(dir, "CORE", &[]);
    // An error already at the base: a requirement rated never that cites no accepted decision.
    let path = dir.join("spec/areas/CORE/requirements/002.json");
    let req = read(dir, "spec/areas/CORE/requirements/002.json");
    fs::write(&path, req.replace("\"patch\"", "\"never\"")).unwrap();
    commit_all(dir, "base");
    // The error moves with its item, so the move is not refused and the error is not new.
    ok(dir, &["move", "CORE-R002", "--to", "SHIP"]);
    let (code, out) = check(dir, &[]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("SHIP-R001"), "{out}");
    let (code, out) = check(dir, &["--base", "HEAD"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(!out.contains("error["), "{out}");
    // A new error is reported.
    fs::write(dir.join("spec/needs/009.json"), "{").unwrap();
    let (code, out) = check(dir, &["--base", "HEAD"]);
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("needs/009.json"), "{out}");
    assert!(!out.contains("M012"), "{out}");
}

#[test]
fn a_command_that_needs_history_says_it_needs_git() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    let out = refused(dir, &["check", "--base", "HEAD"]);
    assert!(out.contains("needs git"), "{out}");
    let out = refused(dir, &["move", "--collisions"]);
    assert!(out.contains("needs git"), "{out}");
    let (code, out) = check(dir, &[]);
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn an_item_of_a_merged_branch_whose_id_collides_takes_the_next_free_id() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    commit_all(dir, "base");
    git(dir, &["checkout", "-q", "-b", "feature"]);
    requirement(dir, "CORE", &["--cites", "CORE-D001"]);
    ok(
        dir,
        &[
            "new",
            "decision",
            "--area",
            "CORE",
            "--title",
            "D2",
            "--ruling",
            "Keep it.",
            "--chosen",
            "keep",
            "--summary",
            "Keep.",
            "--because",
            "It works.",
            "--rejected",
            "drop::Drop.::It breaks.",
            "--lock-in",
            "patch",
        ],
    );
    ok(dir, &["link", "CORE-R002", "CORE-D002"]);
    commit_all(dir, "feature adds CORE-R002 and CORE-D002");
    git(dir, &["checkout", "-q", "main"]);
    requirement(dir, "CORE", &[]);
    requirement(dir, "CORE", &[]);
    commit_all(dir, "main adds CORE-R002 and CORE-R003");
    git(dir, &["checkout", "-q", "feature"]);
    let out = ok(dir, &["move", "--collisions"]);
    assert!(out.contains("CORE-R002"), "{out}");
    assert!(out.contains("is now CORE-R004"), "{out}");
    let moved = read(dir, "spec/areas/CORE/requirements/004.json");
    assert!(moved.contains("\"CORE-D002\""), "{moved}");
    // The decision did not collide and keeps its id; the old id is released, not tombstoned.
    assert!(dir.join("spec/areas/CORE/decisions/002.json").exists());
    assert!(!dir.join("spec/.retired/requirement.json").exists());
    commit_all(dir, "renumber");
    git(dir, &["merge", "-q", "--no-edit", "main"]);
    let (code, out) = check(dir, &[]);
    assert_eq!(code, Some(0), "{out}");
    for n in ["002", "003", "004"] {
        assert!(
            dir.join(format!("spec/areas/CORE/requirements/{n}.json"))
                .exists()
        );
    }
    let out = refused(dir, &["move", "--collisions"]);
    assert!(out.contains("nothing to renumber"), "{out}");
}

#[test]
fn the_main_branch_is_found_from_origin_head_then_main_then_master() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    git(dir, &["init", "-q", "-b", "master"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "first"]);
    let repo = Repo::discover(dir).unwrap();
    let g = Git::of(&repo, "test").unwrap();
    let found = g.main_branch(None).unwrap();
    assert_eq!(
        (found.rev.as_str(), found.source),
        ("master", MainSource::Master)
    );
    git(dir, &["branch", "main"]);
    let found = g.main_branch(None).unwrap();
    assert_eq!(
        (found.rev.as_str(), found.source),
        ("main", MainSource::Main)
    );
    git(dir, &["update-ref", "refs/remotes/origin/trunk", "HEAD"]);
    git(
        dir,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/trunk",
        ],
    );
    let found = g.main_branch(None).unwrap();
    assert_eq!(found.source, MainSource::OriginHead);
    assert_eq!(
        (found.rev.as_str(), found.name()),
        ("origin/trunk", "trunk")
    );
    let found = g.main_branch(Some("release")).unwrap();
    assert_eq!(
        (found.rev.as_str(), found.source),
        ("release", MainSource::Configured)
    );
    // init names what it found but pins nothing, so the lookup keeps reading origin/HEAD.
    ok(
        dir,
        &[
            "new",
            "spec",
            "spec",
            "--title",
            "Demo",
            "--work",
            "autonomous",
            "--ceiling",
            "autonomous",
        ],
    );
    let config = Config::load(&repo, &dir.join("spec")).unwrap();
    assert_eq!(config.spec.main_branch, None);
    assert!(read(dir, "spottor.toml").contains("Found now: trunk."));
}

#[test]
fn a_non_goal_that_names_no_guard_is_a_warning() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    ok(
        dir,
        &[
            "new",
            "non-goal",
            "--context",
            "It is here for the test.",
            "--title",
            "No server",
            "--statement",
            "The tool runs no server.",
        ],
    );
    let (code, out) = check(dir, &[]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("warning[M013]"), "{out}");
    ok(
        dir,
        &[
            "amend",
            "item",
            &sid("WONT", 1),
            "--guard",
            "A builder would add a web server to show the views.",
        ],
    );
    let (code, out) = check(dir, &["--deny-warnings"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(!out.contains("M013"), "{out}");
    // A blank guard is no guard: refused on the command line, and does not load from a file.
    let o = spottor(dir, &["amend", "item", &sid("WONT", 1), "--guard", " "]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    let file = dir.join("spec/non-goals/001.json");
    let json = fs::read_to_string(&file).unwrap();
    let blank = json.replace("A builder would add a web server to show the views.", "");
    assert_ne!(json, blank);
    fs::write(&file, blank).unwrap();
    let (code, out) = check(dir, &[]);
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("S001"), "{out}");
}

#[test]
fn an_erased_id_or_a_loop_of_moves_leads_to_no_item() {
    use spottor::model::Spec;
    use spottor::model::spec::{Fate, Tombstone};
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    let mut spec: Spec = loaded(dir);
    let id = |s: &str| ItemId::parse(s).unwrap();
    let stone = |fate| Tombstone {
        since: jiff::civil::Date::constant(2026, 11, 25),
        fate,
    };
    spec.tombstones
        .insert(id("CORE-R007"), stone(Fate::MovedTo(id("CORE-R008"))));
    spec.tombstones.insert(id("CORE-R008"), stone(Fate::Erased));
    spec.tombstones
        .insert(id("CORE-R005"), stone(Fate::MovedTo(id("CORE-R006"))));
    spec.tombstones
        .insert(id("CORE-R006"), stone(Fate::MovedTo(id("CORE-R005"))));
    assert_eq!(
        spec.resolve(&id("CORE-R007")),
        Resolution::Erased(id("CORE-R008"))
    );
    assert_eq!(spec.resolve(&id("CORE-R005")), Resolution::Nowhere);
    assert_eq!(spec.resolve(&id("CORE-R009")), Resolution::Nowhere);
    assert_eq!(
        spec.resolve(&id("CORE-R001")),
        Resolution::Held(id("CORE-R001"))
    );
}

/// Retire CORE-R002 so the retired file of requirements exists; CORE-R003 stays live.
fn with_retired_file(dir: &Path) {
    spec_in(dir);
    requirement(dir, "CORE", &[]);
    requirement(dir, "CORE", &[]);
    ok(
        dir,
        &[
            "status",
            "CORE-R002",
            "retired",
            "--cause",
            "superseded-by:CORE-R001",
        ],
    );
}

#[test]
fn a_write_that_would_change_a_file_that_does_not_read_is_refused() {
    let d = git_repo();
    let dir = d.path();
    with_retired_file(dir);
    let retired = "spec/.retired/requirement.json";
    fs::write(dir.join(retired), "{ broken").unwrap();
    let out = refused(
        dir,
        &[
            "status",
            "CORE-R003",
            "retired",
            "--cause",
            "superseded-by:CORE-R001",
        ],
    );
    assert!(out.contains("does not read"), "{out}");
    assert!(dir.join("spec/areas/CORE/requirements/003.json").exists());
    assert_eq!(read(dir, retired), "{ broken");

    fs::write(dir.join("spec/dictionary.json"), "{ broken").unwrap();
    let out = refused(
        dir,
        &[
            "term",
            "add",
            "spool",
            "--kind",
            "noun",
            "--plural",
            "spools",
            "--definition",
            "Where it is.",
        ],
    );
    assert!(out.contains("does not read"), "{out}");
    assert_eq!(read(dir, "spec/dictionary.json"), "{ broken");
}

#[test]
fn no_id_is_given_while_the_retired_file_of_its_kind_does_not_read() {
    let d = git_repo();
    let dir = d.path();
    with_retired_file(dir);
    // CORE-R003 is the highest live id; were the retired file ignored, the next would still be
    // right here, so retire the highest instead and look for it being given again.
    ok(
        dir,
        &[
            "status",
            "CORE-R003",
            "retired",
            "--cause",
            "superseded-by:CORE-R001",
        ],
    );
    fs::write(dir.join("spec/.retired/requirement.json"), "{ broken").unwrap();
    let o = spottor(
        dir,
        &[
            "new",
            "requirement",
            "--area",
            "CORE",
            "--title",
            "R",
            "--statement",
            "The tool SHALL do it.",
            "--parent",
            &sid("NEED", 1),
            "--risk",
            "low",
            "--lock-in",
            "patch",
            "--enforcer",
            "test:A type cannot see a file.",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(
        text(&o).contains("numbers already given are unknown"),
        "{}",
        text(&o)
    );
    assert!(!dir.join("spec/areas/CORE/requirements/002.json").exists());
    assert!(!dir.join("spec/areas/CORE/requirements/003.json").exists());
}

#[test]
fn fmt_keeps_the_dictionary_of_an_area_whose_area_file_does_not_read() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    ok(
        dir,
        &[
            "term",
            "add",
            "spool",
            "--kind",
            "noun",
            "--plural",
            "spools",
            "--definition",
            "Where it is.",
            "--area",
            "CORE",
        ],
    );
    let dictionary = read(dir, "spec/areas/CORE/dictionary.json");
    fs::write(dir.join("spec/areas/CORE/area.json"), "{ broken").unwrap();
    spottor(dir, &["fmt"]);
    assert_eq!(read(dir, "spec/areas/CORE/dictionary.json"), dictionary);
    assert_eq!(read(dir, "spec/areas/CORE/area.json"), "{ broken");
}

#[test]
fn fmt_keeps_a_retired_item_whose_id_is_also_live() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    requirement(dir, "CORE", &[]);
    let live = "spec/areas/CORE/requirements/002.json";
    let bytes = read(dir, live);
    ok(
        dir,
        &[
            "status",
            "CORE-R002",
            "retired",
            "--cause",
            "superseded-by:CORE-R001",
        ],
    );
    fs::write(dir.join(live), &bytes).unwrap();
    let retired = read(dir, "spec/.retired/requirement.json");
    spottor(dir, &["fmt"]);
    assert_eq!(read(dir, "spec/.retired/requirement.json"), retired);
    let (code, out) = check(dir, &[]);
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("held twice"), "{out}");
}

#[test]
fn a_modal_or_vague_word_in_a_non_goal_or_an_assumption_is_reported() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    // Only the two words checks are on: the language group stays off for the rest.
    let path = dir.join("spottor.toml");
    let config = fs::read_to_string(&path).unwrap();
    fs::write(path, format!("{config}L006 = \"deny\"\nL007 = \"warn\"\n")).unwrap();
    fn wont(statement: &str) -> Vec<&str> {
        vec![
            "new",
            "wont",
            "--title",
            "No server",
            "--statement",
            statement,
            "--guard",
            "A builder would add a web server to show the views.",
        ]
    }
    let out = refused(dir, &wont("The tool can run no server."));
    assert!(out.contains("L006"), "{out}");
    let out = refused(
        dir,
        &[
            "new",
            "assumption",
            "--area",
            "CORE",
            "--title",
            "A",
            "--statement",
            "Specs should stay small.",
            "--grade",
            "medium@2027-01-25",
            "--signpost",
            "A spec passes a thousand items.",
        ],
    );
    assert!(out.contains("L006"), "{out}");
    ok(dir, &wont("The tool runs no server, as is appropriate."));
    let (_, out) = check(dir, &[]);
    assert!(out.contains("L007"), "{out}");
}

#[test]
fn an_id_written_twice_in_a_retired_file_is_an_error_and_the_file_is_kept() {
    let d = git_repo();
    let dir = d.path();
    with_retired_file(dir);
    let path = "spec/.retired/requirement.json";
    let file: serde_json::Value = serde_json::from_str(&read(dir, path)).unwrap();
    let first = file["items"]["CORE-R002"].to_string();
    let mut second = file["items"]["CORE-R002"].clone();
    second["title"] = serde_json::Value::from("Another copy");
    let twice = format!("{{\"items\": {{\"CORE-R002\": {first}, \"CORE-R002\": {second}}}}}\n");
    fs::write(dir.join(path), &twice).unwrap();
    let (code, out) = check(dir, &[]);
    assert_ne!(code, Some(0), "{out}");
    assert!(out.contains("M002"), "{out}");
    assert!(out.contains("written twice"), "{out}");
    // A rewrite keeping only the last copy would lose the first without a word.
    spottor(dir, &["fmt"]);
    assert_eq!(read(dir, path), twice);
}

#[test]
fn an_edited_report_is_due_and_its_review_makes_each_citer_due() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    let md = dir.join("spec/areas/CORE/reports/timing.md");
    fs::create_dir_all(md.parent().unwrap()).unwrap();
    fs::write(&md, "# Timing\n\nFast.\n").unwrap();
    ok(
        dir,
        &[
            "new",
            "report",
            "--area",
            "CORE",
            "--title",
            "Timing",
            "--file",
            "timing.md",
            "--grade",
            "medium@2027-01-25",
        ],
    );
    requirement(dir, "CORE", &["--cites", "CORE-E001"]);
    let (_, out) = check(dir, &["--due"]);
    assert!(!out.contains("CORE-E001"), "{out}");

    fs::write(&md, "# Timing\n\nSlow after all.\n").unwrap();
    let (_, out) = check(dir, &["--due"]);
    assert!(out.contains("markdown changed"), "{out}");
    assert!(!out.contains("new revision"), "{out}");

    ok(dir, &["review", "CORE-E001"]);
    let (_, out) = check(dir, &["--due"]);
    assert!(!out.contains("markdown changed"), "{out}");
    assert!(out.contains("CORE-E001 has a new revision"), "{out}");
}

#[test]
fn an_amendment_marked_as_wording_only_brings_its_citers_back_as_rephrased() {
    let d = git_repo();
    let dir = d.path();
    spec_in(dir);
    // Wording only needs new wording.
    let o = spottor(
        dir,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--wording-only",
            "--title",
            "D2",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    ok(
        dir,
        &[
            "amend",
            "item",
            "CORE-D001",
            "--text",
            "Use JSON files.",
            "--wording-only",
        ],
    );
    let (_, out) = check(dir, &[]);
    assert!(
        out.contains("CORE-D001 was rephrased (wording only)"),
        "{out}"
    );
    // An amendment not so marked is a new meaning.
    ok(
        dir,
        &["amend", "item", "CORE-D001", "--text", "Use JSON lines."],
    );
    let (_, out) = check(dir, &[]);
    assert!(out.contains("CORE-D001 has a new revision"), "{out}");
}
