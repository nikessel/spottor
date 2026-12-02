//! Context end to end: writing it and the options, recording a person's review, when a human last
//! saw an item, and how `show` and the views print it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test helpers fail loudly

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

/// Who runs a command: the person `tester`, or an agent acting for them.
#[derive(Clone, Copy)]
enum Who {
    Person,
    Agent,
}

fn spottor(dir: &Path, who: Who, date: &str, args: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_spottor"));
    c.args(args)
        .args(["--date", date])
        .current_dir(dir)
        .env("NO_COLOR", "1");
    match who {
        Who::Person => c.args(["--author", "tester"]).env_remove("SPOTTOR_AGENT"),
        Who::Agent => c
            .args(["--for", "tester"])
            .env("SPOTTOR_AGENT", "claude/claude-test"),
    };
    c.output().expect("run spottor")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn ok(dir: &Path, who: Who, date: &str, args: &[&str]) -> String {
    let o = spottor(dir, who, date, args);
    assert!(o.status.success(), "{args:?}: {}", text(&o));
    text(&o)
}

fn refused(dir: &Path, who: Who, date: &str, args: &[&str]) -> String {
    let o = spottor(dir, who, date, args);
    assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o));
    text(&o)
}

/// `show --format json` of one item.
fn shown(dir: &Path, id: &str, extra: &[&str]) -> Value {
    let mut args = vec!["show", id, "--format", "json"];
    args.extend_from_slice(extra);
    serde_json::from_str(&ok(dir, Who::Person, DAY1, &args)).unwrap()
}

fn read(dir: &Path, rel: &str) -> String {
    fs::read_to_string(dir.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

const DAY1: &str = "2026-11-25";
const DAY2: &str = "2026-11-26";
const DAY3: &str = "2026-11-27";

/// The question and options of a decision, each option argued.
const OPTIONS: &str = r#"question = "Which format holds the spec?"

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

[[options.toml.shapes]]
level = "detail"
lang = "toml"
text = "kind = \"decision\""
"#;

/// A spec whose items a person wrote: area CORE, a group, a need, decision CORE-D001 and
/// requirement CORE-R001 citing it. An agent may write at any rung.
fn spec_in(dir: &Path) {
    let p = Who::Person;
    fs::write(dir.join("options.toml"), OPTIONS).unwrap();
    ok(
        dir,
        p,
        DAY1,
        &[
            "init",
            "spec",
            "--title",
            "Demo",
            "--default-mode",
            "autonomous",
            "--ceiling",
            "autonomous",
        ],
    );
    fs::write(dir.join("spottor.toml"), "[lints]\nlang = \"allow\"\n").unwrap();
    ok(
        dir,
        p,
        DAY1,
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
        ],
    );
    ok(
        dir,
        p,
        DAY1,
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
    let group = format!("GROUP-{:03}=high/likely@2027-01-25", 1);
    ok(
        dir,
        p,
        DAY1,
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
            &group,
        ],
    );
    ok(
        dir,
        p,
        DAY1,
        &[
            "new",
            "decision",
            "--context",
            "Which format the spec is kept in.",
            "--area",
            "CORE",
            "--title",
            "D",
            "--ruling",
            "Use JSON.",
            "--chosen",
            "json",
            "--options-file",
            "options.toml",
            "--lock-in",
            "costly",
        ],
    );
    let need = format!("NEED-{:03}", 1);
    ok(
        dir,
        p,
        DAY1,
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
            &need,
            "--risk",
            "low",
            "--lock-in",
            "cheap",
            "--enforcer",
            "test:A type cannot see a file.",
            "--cites",
            "CORE-D001",
        ],
    );
}

fn levels(dir: &Path, who: Who, date: &str, id: &str) -> String {
    ok(
        dir,
        who,
        date,
        &[
            "context",
            id,
            "--summary",
            "Summary text.",
            "--overview",
            "Overview text.",
            "--detail",
            "Detail text.",
            "--record",
            "Record text.",
        ],
    )
}

#[test]
fn context_is_written_on_command_keeps_the_revision_and_records_its_own_act() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    let before = shown(dir, "CORE-R001", &[]);
    levels(dir, Who::Agent, DAY2, "CORE-R001");
    let after = shown(dir, "CORE-R001", &[]);
    assert_eq!(after["revision"], before["revision"]);
    let context = &after["item"]["context"];
    for (level, text) in [
        ("summary", "Summary text."),
        ("overview", "Overview text."),
        ("detail", "Detail text."),
        ("record", "Record text."),
    ] {
        assert_eq!(context[level], text, "{level}");
    }
    let writes = after["writes"].as_array().unwrap();
    assert_eq!(writes.last().unwrap()["act"], "context");
    // What it explains now: the revision of the item.
    assert_eq!(context["as_of"]["revision"], after["revision"]);
}

#[test]
fn marking_a_context_reviewed_records_what_it_explains_now() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    ok(
        dir,
        Who::Agent,
        DAY2,
        &["context", "CORE-R001", "--ref", "CORE-D001"],
    );
    let first = shown(dir, "CORE-R001", &[]);
    let pinned = first["item"]["context"]["refs"][0]["revision"].clone();
    assert_eq!(pinned, shown(dir, "CORE-D001", &[])["revision"]);
    ok(
        dir,
        Who::Person,
        DAY2,
        &["amend", "CORE-D001", "--text", "Use JSON files."],
    );
    let due = "the context of CORE-R001 is due for another look: CORE-D001 changed";
    let (_, out) = check(dir);
    assert!(out.contains(due), "{out}");
    ok(
        dir,
        Who::Agent,
        DAY2,
        &["context", "CORE-R001", "--reviewed"],
    );
    let now = shown(dir, "CORE-R001", &[]);
    assert_eq!(
        now["item"]["context"]["refs"][0]["revision"],
        shown(dir, "CORE-D001", &[])["revision"]
    );
    assert_ne!(now["item"]["context"]["refs"][0]["revision"], pinned);
    let (_, out) = check(dir);
    assert!(!out.contains(due), "{out}");
}

fn check(dir: &Path) -> (Option<i32>, String) {
    let o = spottor(dir, Who::Person, DAY2, &["check"]);
    (o.status.code(), text(&o))
}

#[test]
fn options_are_written_on_command() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    let three = format!(
        "{OPTIONS}\n[options.yaml]\nsummary = \"YAML.\"\ngain = \"Short.\"\ncost = \"Indentation matters.\"\nbecause = \"Indentation is easy to break.\"\n"
    );
    fs::write(dir.join("three.toml"), three).unwrap();
    let before = shown(dir, "CORE-D001", &[]);
    ok(
        dir,
        Who::Agent,
        DAY2,
        &["options", "CORE-D001", "--file", "three.toml"],
    );
    let after = shown(dir, "CORE-D001", &[]);
    assert_eq!(after["revision"], before["revision"]);
    let item = &after["item"];
    assert_eq!(item["options"]["yaml"]["summary"], "YAML.");
    assert_eq!(item["rejected"]["yaml"], "Indentation is easy to break.");
    assert_eq!(item["chosen"]["key"], "json");
    assert_eq!(
        after["writes"].as_array().unwrap().last().unwrap()["act"],
        "context"
    );
}

#[test]
fn a_persons_review_joins_the_context() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    ok(
        dir,
        Who::Person,
        DAY2,
        &[
            "review",
            "CORE-R001",
            "--outcome",
            "agreed",
            "--note",
            "Fine.",
        ],
    );
    ok(
        dir,
        Who::Agent,
        DAY3,
        &[
            "review",
            "CORE-R001",
            "--outcome",
            "changed",
            "--by",
            "tester",
            "--note",
            "Say when.",
        ],
    );
    let reviews = shown(dir, "CORE-R001", &[])["item"]["context"]["reviews"].clone();
    assert_eq!(
        reviews,
        serde_json::json!([
            {"date": DAY2, "by": "tester", "outcome": "agreed", "note": "Fine."},
            {"date": DAY3, "by": "tester", "outcome": "changed", "note": "Say when."}
        ])
    );
}

#[test]
fn an_agent_records_a_review_only_for_the_person_it_acts_for() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    let before = read(dir, "spec/areas/CORE/requirements/001.json");
    let out = refused(
        dir,
        Who::Agent,
        DAY2,
        &[
            "review",
            "CORE-R001",
            "--outcome",
            "agreed",
            "--by",
            "someone",
        ],
    );
    assert!(out.contains("only for the person you act for"), "{out}");
    assert_eq!(read(dir, "spec/areas/CORE/requirements/001.json"), before);
    let out = refused(
        dir,
        Who::Person,
        DAY2,
        &[
            "review",
            "CORE-R001",
            "--outcome",
            "agreed",
            "--by",
            "someone",
        ],
    );
    assert!(out.contains("only for yourself"), "{out}");
}

#[test]
fn show_says_when_a_human_last_saw_an_item_and_whether_an_agent_changed_it_since() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    let seen = |dir: &Path| {
        let s = shown(dir, "CORE-R001", &[]);
        (s["last_seen"].clone(), s["changed_since"].clone())
    };
    // A person wrote it.
    assert_eq!(seen(dir), (Value::from(DAY1), Value::from(false)));
    // A write of context alone changes nothing it says.
    levels(dir, Who::Agent, DAY2, "CORE-R001");
    assert_eq!(seen(dir), (Value::from(DAY1), Value::from(false)));
    // An agent changes it alone.
    ok(
        dir,
        Who::Agent,
        DAY2,
        &[
            "amend",
            "CORE-R001",
            "--text",
            "The tool SHALL do it now.",
            "--mode",
            "autonomous",
        ],
    );
    assert_eq!(seen(dir), (Value::from(DAY1), Value::from(true)));
    let out = ok(dir, Who::Person, DAY2, &["show", "CORE-R001"]);
    assert!(
        out.contains("last seen by a human 2026-11-25; an agent changed it alone since"),
        "{out}"
    );
    // The person agrees to the change.
    ok(
        dir,
        Who::Agent,
        DAY3,
        &["review", "CORE-R001", "--outcome", "agreed"],
    );
    assert_eq!(seen(dir), (Value::from(DAY3), Value::from(false)));
    ok(dir, Who::Person, DAY3, &["render"]);
    let view = read(dir, "spec/views/areas/CORE.md");
    assert!(
        view.contains("- **Last seen by a human:** 2026-11-27\n"),
        "{view}"
    );
}

#[test]
fn an_item_only_an_agent_wrote_alone_was_never_seen() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    ok(
        dir,
        Who::Agent,
        DAY2,
        &[
            "new",
            "group",
            "--context",
            "It is here for the test.",
            "--title",
            "Reader",
            "--description",
            "The reader.",
            "--mode",
            "autonomous",
        ],
    );
    let id = format!("GROUP-{:03}", 2);
    assert_eq!(shown(dir, &id, &[])["last_seen"], Value::Null);
    let out = ok(dir, Who::Person, DAY2, &["show", &id]);
    assert!(out.contains("never seen by a human"), "{out}");
    ok(dir, Who::Person, DAY2, &["render"]);
    let view = read(dir, "spec/views/needs.md");
    assert!(view.contains("- **Last seen by a human:** never"), "{view}");
}

/// Set the setup's entry for writes of context.
fn context_setup(dir: &Path, entry: Value) {
    let path = dir.join("spec/spec.json");
    let mut spec: Value = serde_json::from_str(&read(dir, "spec/spec.json")).unwrap();
    spec["autonomy"]["context"] = entry;
    fs::write(&path, serde_json::to_string_pretty(&spec).unwrap()).unwrap();
}

#[test]
fn a_write_of_context_takes_its_mode_from_the_setup_entry_for_context() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    // Every default is autonomous (AUTO-D023), so what the entry for context decides shows under a
    // lower ceiling of the kind: a write naming no mode gets the default of context and its
    // ceiling, not the kind's.
    let path = dir.join("spec/spec.json");
    let mut spec: Value = serde_json::from_str(&read(dir, "spec/spec.json")).unwrap();
    spec["autonomy"]["ceiling"] = "recommend".into();
    fs::write(&path, serde_json::to_string_pretty(&spec).unwrap()).unwrap();
    levels(dir, Who::Agent, DAY2, "CORE-R001");
    let writes = shown(dir, "CORE-R001", &[])["writes"].clone();
    let last = writes.as_array().unwrap().last().unwrap().clone();
    assert_eq!(last["mode"], "autonomous");
    context_setup(dir, serde_json::json!({"default": "autonomous"}));
    levels(dir, Who::Agent, DAY3, "CORE-R001");
    let writes = shown(dir, "CORE-R001", &[])["writes"].clone();
    let last = writes.as_array().unwrap().last().unwrap().clone();
    assert_eq!(last["mode"], "autonomous");
    assert_eq!(last["date"], DAY3);
}

#[test]
fn a_write_of_context_above_its_ceiling_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    context_setup(dir, serde_json::json!({"ceiling": "options"}));
    let before = read(dir, "spec/areas/CORE/requirements/001.json");
    let out = refused(
        dir,
        Who::Agent,
        DAY2,
        &[
            "context",
            "CORE-R001",
            "--summary",
            "New.",
            "--mode",
            "autonomous",
        ],
    );
    assert!(out.contains("ceiling"), "{out}");
    assert_eq!(read(dir, "spec/areas/CORE/requirements/001.json"), before);
    // Naming no mode is the default, autonomous, which is above it too.
    refused(
        dir,
        Who::Agent,
        DAY2,
        &["context", "CORE-R001", "--summary", "New."],
    );
    ok(
        dir,
        Who::Agent,
        DAY2,
        &[
            "context",
            "CORE-R001",
            "--summary",
            "New.",
            "--mode",
            "options:agent_first:picked",
        ],
    );
}

/// The byte offset of `needle` in `hay`, which must hold it.
fn at(hay: &str, needle: &str) -> usize {
    hay.find(needle)
        .unwrap_or_else(|| panic!("`{needle}` not in:\n{hay}"))
}

#[test]
fn a_decision_no_human_saw_shows_its_answer_after_its_options() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    ok(dir, Who::Person, DAY1, &["render"]);
    let view = read(dir, "spec/views/areas/CORE.md");
    // A person wrote CORE-D001: its answer comes first.
    assert!(
        at(&view, "> Use JSON.") < at(&view, "**Question.**"),
        "{view}"
    );
    ok(
        dir,
        Who::Agent,
        DAY2,
        &[
            "new",
            "decision",
            "--context",
            "How the spec is stored.",
            "--area",
            "CORE",
            "--title",
            "E",
            "--ruling",
            "Use TOML.",
            "--chosen",
            "toml",
            "--options-file",
            "options.toml",
            "--lock-in",
            "costly",
            "--mode",
            "autonomous",
            "--on-behalf-of",
            "tester",
            "--on-behalf-grade",
            "medium@2027-01-25",
            "--on-behalf-why",
            "TOML was named earlier.",
        ],
    );
    ok(dir, Who::Person, DAY2, &["render"]);
    let view = read(dir, "spec/views/areas/CORE.md");
    let e = &view[at(&view, "CORE-D002 E")..];
    let fold = at(
        e,
        "<details><summary>The choice, which no human has seen yet</summary>",
    );
    assert!(at(e, "**Question.**") < fold, "{e}");
    assert!(at(e, "**Option** `toml`") < fold, "{e}");
    assert!(fold < at(e, "Use TOML."), "{e}");
    assert!(fold < at(e, "Awkward enums."), "{e}");
}

#[test]
fn a_decision_shown_blind_leaves_out_its_choice() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    ok(
        dir,
        Who::Person,
        DAY2,
        &[
            "review",
            "CORE-D001",
            "--outcome",
            "agreed",
            "--note",
            "Fine.",
        ],
    );
    let out = ok(dir, Who::Person, DAY2, &["show", "CORE-D001", "--blind"]);
    assert!(out.contains("Which format holds the spec?"), "{out}");
    assert!(out.contains("JSON."), "{out}");
    // The ruling, the reason of the choice, a reason of a rejection and a review.
    for hidden in ["Use JSON.", "Awkward enums.", "Fine."] {
        assert!(!out.contains(hidden), "{hidden}: {out}");
    }
    assert!(!out.contains("Chosen"), "{out}");
    assert!(!out.contains("Rejected"), "{out}");
    let json = shown(dir, "CORE-D001", &["--blind"]);
    for key in ["ruling", "chosen", "rejected", "on_behalf"] {
        assert!(json["item"].get(key).is_none(), "{key}: {json}");
    }
    assert!(json.get("choice").is_none(), "{json}");
    assert_eq!(json["text"], "");
    assert!(json["item"]["context"].get("reviews").is_none(), "{json}");
    // Without --blind, all of it.
    let full = ok(dir, Who::Person, DAY2, &["show", "CORE-D001"]);
    for shown in ["Use JSON.", "Awkward enums.", "Fine."] {
        assert!(full.contains(shown), "{shown}: {full}");
    }
}

#[test]
fn an_item_is_shown_to_the_level_asked_for() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    levels(dir, Who::Agent, DAY2, "CORE-D001");
    let summary = ok(
        dir,
        Who::Person,
        DAY2,
        &["show", "CORE-D001", "--level", "summary"],
    );
    assert!(summary.contains("Summary text."), "{summary}");
    for deeper in [
        "Overview text.",
        "Detail text.",
        "Record text.",
        "kind = \"decision\"",
    ] {
        assert!(!summary.contains(deeper), "{deeper}: {summary}");
    }
    let detail = ok(
        dir,
        Who::Person,
        DAY2,
        &["show", "CORE-D001", "--level", "detail"],
    );
    for shown in [
        "Summary text.",
        "Overview text.",
        "Detail text.",
        "kind = \"decision\"",
    ] {
        assert!(detail.contains(shown), "{shown}: {detail}");
    }
    assert!(!detail.contains("Record text."), "{detail}");
    let json = shown(dir, "CORE-D001", &["--level", "overview"]);
    assert_eq!(json["context"]["overview"], "Overview text.");
    assert!(json["context"].get("detail").is_none(), "{json}");
    assert!(json["item"]["context"].get("detail").is_none(), "{json}");
    assert!(json["options"]["toml"].get("shapes").is_none(), "{json}");
    let all = ok(dir, Who::Person, DAY2, &["show", "CORE-D001"]);
    assert!(all.contains("Record text."), "{all}");
}

#[test]
fn the_views_print_every_level_of_a_context() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    spec_in(dir);
    levels(dir, Who::Agent, DAY2, "CORE-R001");
    ok(dir, Who::Person, DAY2, &["render"]);
    let view = read(dir, "spec/views/areas/CORE.md");
    let r = &view[at(&view, "CORE-R001 R")..];
    let mut last = 0;
    for (label, text) in [
        ("**Summary.**", "Summary text."),
        ("**Overview.**", "Overview text."),
        ("**Detail.**", "Detail text."),
        ("**Record.**", "Record text."),
    ] {
        let here = at(r, label);
        assert!(here >= last, "{label}: {r}");
        assert!(at(r, text) > here, "{text}: {r}");
        last = here;
    }
}
