//! Automation through the binary: modes and authors on writes, ceilings, the setup first, the
//! activity commands, enforcement, the current spec, check-ins and the reports.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test helpers fail loudly

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(dir: &Path, args: &[&str], agent: Option<&str>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_spottor"));
    c.args(args)
        .args(["--date", "2026-11-25"])
        .current_dir(dir)
        .env("NO_COLOR", "1");
    match agent {
        Some(a) => c.env("SPOTTOR_AGENT", a),
        None => c.env_remove("SPOTTOR_AGENT").args(["--author", "tester"]),
    };
    c.output().expect("run spottor")
}

fn spottor(dir: &Path, args: &[&str]) -> Output {
    run(dir, args, None)
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn ok(o: Output) -> Output {
    assert!(o.status.success(), "{}", text(&o));
    o
}

fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let o = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(d.path())
        .output()
        .expect("run git init");
    assert!(o.status.success(), "{}", text(&o));
    d
}

/// A spec at `dir` with the given ceiling and the highest working mode under it, set up by the
/// tester alone.
fn init(root: &Path, dir: &str, ceiling: &str) {
    let work = match ceiling {
        "autonomous" => "autonomous",
        "facts_only" => "facts_only",
        rung => &format!("{rung}:agent_first"),
    };
    ok(spottor(
        root,
        &[
            "new",
            "spec",
            dir,
            "--title",
            "Demo",
            "--work",
            work,
            "--ceiling",
            ceiling,
            "--mode",
            "facts_only",
        ],
    ));
}

/// The mode of a write an owner answered: one that needs the owner to be active.
const ANSWERED: &[&str] = &["--mode", "options:owner_first:kept"];

fn new_group(root: &Path, extra: &[&str]) -> Output {
    let mut args = vec![
        "new",
        "group",
        "--title",
        "Developers",
        "--description",
        "People who build it.",
    ];
    args.extend_from_slice(extra);
    spottor(root, &args)
}

fn json(path: &Path) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn config(root: &Path, text: &str) {
    let mut c = fs::read_to_string(root.join("spottor.toml")).unwrap();
    c.push_str(text);
    fs::write(root.join("spottor.toml"), c).unwrap();
}

#[test]
fn a_write_records_its_mode_and_its_author() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    ok(new_group(
        d.path(),
        &["--mode", "recommend:agent_first:other+discussed"],
    ));
    let g = json(&d.path().join("spec/groups/001.json"));
    let w = &g["writes"][0];
    assert_eq!(w["mode"], "recommend:agent_first:other+discussed");
    assert_eq!(
        w["author"],
        serde_json::json!({"person": {"name": "tester"}})
    );
}

#[test]
fn an_agent_write_records_the_owner_it_wrote_for() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    let o = run(
        d.path(),
        &[
            "new",
            "group",
            "--title",
            "Developers",
            "--description",
            "People who build it.",
            "--for",
            "nikessel",
            "--mode",
            "delegated",
        ],
        Some("claude/claude-opus-5-5"),
    );
    ok(o);
    let g = json(&d.path().join("spec/groups/001.json"));
    assert_eq!(
        g["writes"][0]["author"],
        serde_json::json!({"agent": {"name": "claude", "model": "claude-opus-5-5",
                                     "acting_for": "nikessel"}})
    );
    // Whether the owner handed the choice over is in the mode, not beside the author.
    assert_eq!(g["writes"][0]["mode"], "delegated");
}

#[test]
fn an_agent_names_the_owner_it_acts_for() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    let o = run(
        d.path(),
        &[
            "new",
            "group",
            "--title",
            "Developers",
            "--description",
            "People who build it.",
        ],
        Some("claude/claude-opus-5-5"),
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(
        text(&o).contains("an agent writes for its owner: name them with --for NAME"),
        "{}",
        text(&o)
    );
    assert!(!d.path().join("spec/groups/001.json").exists());
    let help = run(d.path(), &["new", "group", "--help"], None);
    assert!(
        text(&help).contains("The owner an agent acts for"),
        "{}",
        text(&help)
    );
}

#[test]
fn an_agent_name_that_is_not_utf8_is_refused_not_read_as_a_person() {
    use std::os::unix::ffi::OsStrExt;
    let d = repo();
    init(d.path(), "spec", "autonomous");
    let o = Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args([
            "new",
            "group",
            "--title",
            "Developers",
            "--description",
            "People who build it.",
        ])
        .args(["--date", "2026-11-25", "--author", "tester"])
        .current_dir(d.path())
        .env("SPOTTOR_AGENT", std::ffi::OsStr::from_bytes(b"claude/\xff"))
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("SPOTTOR_AGENT"), "{}", text(&o));
    assert!(!d.path().join("spec/groups/001.json").exists());
}

#[test]
fn a_write_naming_no_mode_records_autonomous() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    ok(new_group(d.path(), &[]));
    let g = json(&d.path().join("spec/groups/001.json"));
    assert_eq!(g["writes"][0]["mode"], "autonomous");

    // So under a lower ceiling a write names its own mode.
    let d = repo();
    init(d.path(), "spec", "recommend");
    let o = new_group(d.path(), &[]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("above its ceiling"), "{}", text(&o));
}

#[test]
fn a_mode_names_what_the_owner_saw_and_answered_and_nothing_else() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    for bad in [
        "recommend:agent_first",
        "options:agent_first:kept",
        "autonomous+discussed",
        "before:recommend:agent_first",
    ] {
        let o = new_group(d.path(), &["--mode", bad]);
        assert_eq!(o.status.code(), Some(2), "{bad}: {}", text(&o));
        assert!(!d.path().join("spec/groups/001.json").exists(), "{bad}");
    }
    // Only an agent's write can be delegated.
    let o = new_group(d.path(), &["--mode", "delegated"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("SPOTTOR_AGENT"), "{}", text(&o));
}

#[test]
fn a_write_above_the_ceiling_is_refused_and_nothing_is_written() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    let o = new_group(d.path(), &["--mode", "autonomous"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("above its ceiling"), "{}", text(&o));
    assert!(!d.path().join("spec/groups/001.json").exists());
}

#[test]
fn a_write_of_unknown_mode_under_a_lower_ceiling_is_a_warning_the_levels_can_refuse() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    ok(new_group(d.path(), &["--mode", "unknown:not recorded"]));
    let g = json(&d.path().join("spec/groups/001.json"));
    assert_eq!(g["writes"][0]["mode"], "unknown:not recorded");
    let o = spottor(d.path(), &["check"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("A004"), "{}", text(&o));
    // Recording the mode it was written at clears it.
    ok(spottor(
        d.path(),
        &["review", "GROUP-001", "--mode", "options:owner_first:kept"],
    ));
    let o = ok(spottor(d.path(), &["check"]));
    assert!(!text(&o).contains("A004"), "{}", text(&o));

    let d = repo();
    init(d.path(), "spec", "recommend");
    fs::write(
        d.path().join("spottor.toml"),
        "[lints]\nunknown-mode-under-ceiling = \"deny\"\n",
    )
    .unwrap();
    let o = new_group(d.path(), &["--mode", "unknown:not recorded"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("A004"), "{}", text(&o));
    assert!(!d.path().join("spec/groups/001.json").exists());

    let d = repo();
    init(d.path(), "spec", "autonomous");
    ok(new_group(d.path(), &["--mode", "unknown:not recorded"]));
    let o = ok(spottor(d.path(), &["check"]));
    assert!(!text(&o).contains("A004"), "{}", text(&o));
}

#[test]
fn no_item_is_created_before_the_setup_holds_a_ceiling_and_a_working_mode() {
    for (field, missing) in [
        ("autonomy", "autonomy"),
        ("work", "work"),
        ("ceiling", "ceiling"),
    ] {
        let d = repo();
        init(d.path(), "spec", "recommend");
        let path = d.path().join("spec/spec.json");
        let mut spec = json(&path);
        if field == "autonomy" {
            spec.as_object_mut().unwrap().remove("autonomy");
        } else {
            spec["autonomy"].as_object_mut().unwrap().remove(field);
        }
        fs::write(&path, serde_json::to_string_pretty(&spec).unwrap()).unwrap();
        let o = new_group(d.path(), &[]);
        assert_eq!(o.status.code(), Some(2), "{}", text(&o));
        // Refused because the setup is missing, not for some other fault of the file.
        let o = spottor(d.path(), &["check"]);
        assert!(
            text(&o).contains(&format!("missing field `{missing}`")),
            "{}",
            text(&o)
        );
        assert!(!d.path().join("spec/groups").exists());
    }
}

#[test]
fn init_marks_the_activity_log_for_a_union_merge() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    assert_eq!(
        fs::read_to_string(d.path().join("spec/.gitattributes")).unwrap(),
        "activity.log merge=union\n"
    );
}

fn log_lines(root: &Path, spec: &str) -> Vec<serde_json::Value> {
    fs::read_to_string(root.join(spec).join("activity.log"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn toggling_on_starts_a_period_and_off_ends_it() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    ok(spottor(
        d.path(),
        &["active", "on", "--at", "2026-11-25T10:00:00Z"],
    ));
    let lines = log_lines(d.path(), "spec");
    assert_eq!(
        lines,
        [
            serde_json::json!({"period": {"owner": "tester", "start": "2026-11-25T10:00:00Z",
                                       "state": {"open": {"renewed": "2026-11-25T10:00:00Z"}}}})
        ]
    );
    ok(spottor(
        d.path(),
        &["active", "off", "--at", "2026-11-25T10:20:00Z"],
    ));
    let lines = log_lines(d.path(), "spec");
    assert_eq!(
        lines[0]["period"]["state"],
        serde_json::json!({"ended": {"at": "2026-11-25T10:20:00Z", "by": "toggle"}})
    );
    // The log is no part of the rendered spec: it checks clean.
    ok(spottor(d.path(), &["check", "--deny-warnings"]));
    // An agent does not toggle an owner's activity.
    let o = run(
        d.path(),
        &["active", "on", "--for", "tester"],
        Some("claude/m"),
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
}

#[test]
fn a_forgotten_period_ends_as_timed_out_at_the_next_toggle() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    ok(spottor(
        d.path(),
        &["active", "on", "--at", "2026-11-25T10:00:00Z"],
    ));
    ok(spottor(
        d.path(),
        &["active", "on", "--at", "2026-11-25T11:00:00Z"],
    ));
    let lines = log_lines(d.path(), "spec");
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0]["period"]["state"],
        serde_json::json!({"ended": {"at": "2026-11-25T10:30:00Z", "by": "timeout"}})
    );
    assert_eq!(lines[1]["period"]["start"], "2026-11-25T11:00:00Z");
    // The configured timeout holds.
    config(d.path(), "[activity]\ntimeout = \"2h\"\n");
    ok(spottor(
        d.path(),
        &["active", "on", "--at", "2026-11-25T12:30:00Z"],
    ));
    let lines = log_lines(d.path(), "spec");
    assert_eq!(lines.len(), 2, "renewed within two hours");
}

#[test]
fn overlapping_periods_are_reported_at_the_configured_level() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    let p = |start: &str, end: &str| {
        format!(
            "{{\"period\":{{\"owner\":\"tester\",\"start\":\"{start}\",\"state\":{{\"ended\":{{\"at\":\"{end}\",\"by\":\"toggle\"}}}}}}}}\n"
        )
    };
    let log = p("2026-11-25T10:00:00Z", "2026-11-25T11:00:00Z")
        + &p("2026-11-25T10:30:00Z", "2026-11-25T11:30:00Z");
    fs::write(d.path().join("spec/activity.log"), log).unwrap();
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(0), "a warning by default");
    assert!(text(&o).contains("A002"), "{}", text(&o));
    config(d.path(), "[lints]\noverlapping-periods = \"deny\"\n");
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
}

#[test]
fn a_write_needing_the_owner_is_refused_while_none_is_active_where_enforced() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    // Not enforced: the write goes ahead.
    ok(new_group(d.path(), ANSWERED));
    config(d.path(), "[activity]\nenforce = \"refuse\"\n");
    let o = new_group(d.path(), ANSWERED);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("no owner is active"), "{}", text(&o));
    assert!(!d.path().join("spec/groups/002.json").exists());
    // Autonomous writes need no owner.
    ok(new_group(d.path(), &["--mode", "autonomous"]));
    // Reads are never held back.
    ok(spottor(d.path(), &["check"]));
    ok(spottor(d.path(), &["active", "on"]));
    ok(new_group(d.path(), ANSWERED));
    assert!(d.path().join("spec/groups/003.json").exists());
}

#[test]
fn an_owner_whose_period_timed_out_is_not_active() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    // Still open in the log, but its timeout ran out long ago.
    let log = "{\"period\":{\"owner\":\"tester\",\"start\":\"2020-01-01T10:00:00Z\",\"state\":{\"open\":{\"renewed\":\"2020-01-01T10:00:00Z\"}}}}\n";
    fs::write(d.path().join("spec/activity.log"), log).unwrap();
    config(d.path(), "[activity]\nenforce = \"refuse\"\n");
    let o = new_group(d.path(), ANSWERED);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("no owner is active"), "{}", text(&o));
    assert!(!d.path().join("spec/groups/001.json").exists());
}

#[test]
fn a_write_while_no_owner_is_active_is_warned_where_configured() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    config(d.path(), "[activity]\nenforce = \"warn\"\n");
    let o = ok(new_group(d.path(), ANSWERED));
    assert!(
        String::from_utf8_lossy(&o.stderr).contains("warning: no owner is active"),
        "{}",
        text(&o)
    );
    assert!(d.path().join("spec/groups/001.json").exists());
}

#[test]
fn a_write_to_another_spec_is_refused_where_configured() {
    let d = repo();
    init(d.path(), "a", "autonomous");
    init(d.path(), "b", "autonomous");
    ok(spottor(d.path(), &["--spec", "a", "active", "on"]));
    assert_eq!(
        fs::read_to_string(d.path().join(".git/spottor/current-spec")).unwrap(),
        "a\n"
    );
    config(d.path(), "[activity]\nother_spec = \"refuse\"\n");
    let o = new_group(d.path(), &["--spec", "b"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("the current spec is a"), "{}", text(&o));
    assert!(!d.path().join("b/groups/001.json").exists());
    ok(new_group(d.path(), &["--spec", "a"]));
}

#[test]
fn a_write_to_another_spec_switches_to_it_by_default() {
    let d = repo();
    init(d.path(), "a", "autonomous");
    init(d.path(), "b", "autonomous");
    ok(spottor(d.path(), &["--spec", "a", "active", "on"]));
    ok(new_group(d.path(), &["--spec", "b"]));
    assert_eq!(
        fs::read_to_string(d.path().join(".git/spottor/current-spec")).unwrap(),
        "b\n"
    );
    let a = log_lines(d.path(), "a");
    assert_eq!(a[0]["period"]["state"]["ended"]["by"], "switch");
    let b = log_lines(d.path(), "b");
    assert!(b[0]["period"]["state"]["open"].is_object(), "{b:?}");
}

#[test]
fn a_checkin_is_recorded_in_the_log() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    ok(new_group(d.path(), &["--mode", "autonomous"]));
    ok(spottor(
        d.path(),
        &["checkin", "--at", "2026-11-25T10:00:00Z"],
    ));
    let lines = log_lines(d.path(), "spec");
    assert_eq!(
        lines,
        [
            serde_json::json!({"checkin": {"author": {"person": {"name": "tester"}},
                                        "at": "2026-11-25T10:00:00Z", "above_recommend": 1}})
        ]
    );
}

#[test]
fn a_reminder_comes_after_the_configured_writes_above_recommend() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    config(d.path(), "[activity]\ncheckin_after = 2\n");
    let reminded = |o: &Output| String::from_utf8_lossy(&o.stderr).contains("check in");
    let o = ok(new_group(d.path(), &["--mode", "autonomous"]));
    assert!(!reminded(&o), "{}", text(&o));
    let o = ok(new_group(
        d.path(),
        &["--mode", "recommend:agent_first:took"],
    ));
    assert!(!reminded(&o), "recommend is not above recommend");
    let o = ok(new_group(d.path(), &["--mode", "autonomous"]));
    assert!(reminded(&o), "{}", text(&o));
    ok(spottor(d.path(), &["checkin"]));
    let o = ok(new_group(d.path(), &["--mode", "autonomous"]));
    assert!(!reminded(&o), "counted from the check-in: {}", text(&o));
}

#[test]
fn the_reports_list_on_behalf_decisions_and_active_time() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    config(d.path(), "[activity]\ntimeout = \"2h\"\n");
    ok(spottor(
        d.path(),
        &["active", "on", "--at", "2026-11-25T10:00:00Z"],
    ));
    ok(spottor(
        d.path(),
        &["active", "off", "--at", "2026-11-25T11:15:00Z"],
    ));
    let o = ok(spottor(d.path(), &["stats", "active"]));
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("tester active 1h15m"),
        "{}",
        text(&o)
    );
    let o = ok(spottor(d.path(), &["stats", "on-behalf"]));
    assert!(String::from_utf8_lossy(&o.stdout).contains("0 decision(s)"));
}

#[test]
fn a_dry_run_toggle_shows_the_log_diff_and_writes_nothing() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    let o = ok(spottor(
        d.path(),
        &["--dry-run", "active", "on", "--at", "2026-11-25T10:00:00Z"],
    ));
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("+{\"period\""),
        "{}",
        text(&o)
    );
    assert!(!d.path().join("spec/activity.log").exists());
}

#[test]
fn a_delegated_decision_of_an_agent_names_whom_it_was_for() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    // About the record of a write, not the language.
    config(d.path(), "\n[lints]\nlang = \"allow\"\n");
    ok(spottor(
        d.path(),
        &[
            "new",
            "area",
            "CORE",
            "--name",
            "Core",
            "--purpose",
            "The core.",
            "--risk",
            "high",
        ],
    ));
    let decision = |extra: &[&str]| {
        let mut args = vec![
            "new",
            "decision",
            "--area",
            "CORE",
            "--title",
            "Format",
            "--ruling",
            "Use JSON.",
            "--chosen",
            "json",
            "--summary",
            "JSON.",
            "--because",
            "Any program reads it.",
            "--lock-in",
            "major",
            "--for",
            "nikessel",
        ];
        args.extend_from_slice(extra);
        run(d.path(), &args, Some("claude/claude-opus-5-5"))
    };
    // Taken for the owner without saying how sure: refused, so it is never missing from the list.
    // That holds for a choice handed over and for one the setup let the agent take (the default).
    for mode in [&["--mode", "delegated"][..], &["--mode", "autonomous"], &[]] {
        let o = decision(mode);
        assert_eq!(o.status.code(), Some(2), "{mode:?}: {}", text(&o));
        assert!(text(&o).contains("--on-behalf-of"), "{}", text(&o));
        assert!(!d.path().join("spec/areas/CORE/decisions/001.json").exists());
    }
    ok(decision(&[
        "--mode",
        "delegated",
        "--on-behalf-of",
        "nikessel",
        "--on-behalf-grade",
        "low",
        "--on-behalf-why",
        "JSON was named as a choice earlier.",
    ]));
    let o = ok(spottor(d.path(), &["stats", "on-behalf"]));
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(
        out.contains("1 decision(s)") && out.contains("CORE-D001"),
        "{out}"
    );
    // A decision the owner answered is theirs: no grade on their behalf.
    ok(decision(&["--mode", "recommend:agent_first:took"]));
}

/// Area CORE (risk medium) with requirement CORE-R001 (risk high) under a need and a group.
fn core_with_a_requirement(root: &Path) {
    for args in [
        &[
            "new",
            "area",
            "CORE",
            "--name",
            "Core",
            "--purpose",
            "The core.",
            "--risk",
            "medium",
        ][..],
        &[
            "new",
            "group",
            "--title",
            "Author",
            "--description",
            "The author.",
        ],
        &[
            "new",
            "need",
            "--title",
            "N",
            "--statement",
            "An author needs Demo to do it.",
            "--serves",
            "GROUP-001=high/likely@2027-01-25",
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
            "high",
            "--lock-in",
            "patch",
            "--enforcer",
            "construction",
        ],
    ] {
        let mut a = args.to_vec();
        a.extend(["--mode", "facts_only"]);
        ok(spottor(root, &a));
    }
}

fn acts(v: &serde_json::Value) -> Vec<String> {
    v["writes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["act"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn raising_a_ceiling_is_refused_without_loosen() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    let spec = d.path().join("spec/spec.json");
    let before = fs::read_to_string(&spec).unwrap();
    // The owner raises it: the mode is within the ceiling, yet the flag is still asked for.
    let raise = [
        "amend",
        "spec",
        "--ceiling",
        "autonomous",
        "--mode",
        "facts_only",
    ];
    let o = spottor(d.path(), &raise);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(
        text(&o).contains("the ceiling of the spec, recommend to autonomous"),
        "{}",
        text(&o)
    );
    assert!(text(&o).contains("--loosen"), "{}", text(&o));
    assert_eq!(fs::read_to_string(&spec).unwrap(), before);
    // A kind's ceiling raised, and a working mode raised within it, are refused alike.
    ok(spottor(
        d.path(),
        &[
            "amend",
            "spec",
            "--kind",
            "decision",
            "--ceiling",
            "options",
            "--work",
            "options:owner_first",
        ],
    ));
    for args in [
        &[
            "amend",
            "spec",
            "--kind",
            "decision",
            "--ceiling",
            "recommend",
        ][..],
        &["amend", "spec", "--kind", "decision", "--unset-ceiling"],
        &[
            "amend",
            "spec",
            "--kind",
            "decision",
            "--work",
            "options:agent_first",
        ],
    ] {
        let mut args = args.to_vec();
        args.extend(["--mode", "facts_only"]);
        let o = spottor(d.path(), &args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o));
        assert!(text(&o).contains("--loosen"), "{args:?}: {}", text(&o));
    }
    let mut args = raise.to_vec();
    args.push("--loosen");
    ok(spottor(d.path(), &args));
    assert_eq!(json(&spec)["autonomy"]["ceiling"], "autonomous");
}

#[test]
fn lowering_a_risk_is_refused_without_loosen() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    core_with_a_requirement(d.path());
    for args in [
        &["amend", "area", "CORE", "--risk", "low"][..],
        &["amend", "item", "CORE-R001", "--risk", "medium"],
    ] {
        let o = spottor(d.path(), args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o));
        assert!(text(&o).contains("the risk of"), "{args:?}: {}", text(&o));
        assert!(text(&o).contains("--loosen"), "{args:?}: {}", text(&o));
        let mut args = args.to_vec();
        args.push("--loosen");
        ok(spottor(d.path(), &args));
    }
    assert_eq!(
        json(&d.path().join("spec/areas/CORE/area.json"))["risk"],
        "low"
    );
    assert_eq!(
        json(&d.path().join("spec/areas/CORE/requirements/001.json"))["risk"],
        "medium"
    );
    // Raising a risk tightens, and needs no flag.
    ok(spottor(
        d.path(),
        &["amend", "area", "CORE", "--risk", "high"],
    ));
}

#[test]
fn a_loosening_is_recorded_in_the_write_and_not_printed() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    let o = ok(spottor(
        d.path(),
        &[
            "amend",
            "spec",
            "--ceiling",
            "autonomous",
            "--mode",
            "facts_only",
            "--loosen",
        ],
    ));
    assert!(!text(&o).contains("loosen"), "{}", text(&o));
    let spec = json(&d.path().join("spec/spec.json"));
    assert_eq!(acts(&spec), ["setup", "setup", "loosened"]);
    assert_eq!(spec["writes"][2]["mode"], "facts_only");
    // A write that loosens nothing records no loosening, flag or not.
    ok(spottor(
        d.path(),
        &["amend", "spec", "--title", "Demo 2", "--loosen"],
    ));
    assert_eq!(
        acts(&json(&d.path().join("spec/spec.json"))),
        ["setup", "setup", "loosened", "setup"]
    );
}

#[test]
fn an_autonomous_write_may_lower_a_ceiling() {
    let d = repo();
    init(d.path(), "spec", "recommend");
    core_with_a_requirement(d.path());
    // No mode: autonomous, above the ceiling recommend; but each write only tightens.
    for args in [
        &["amend", "spec", "--ceiling", "options"][..],
        &["amend", "spec", "--context", "--ceiling", "recommend"],
        &[
            "amend",
            "area",
            "CORE",
            "--kind",
            "decision",
            "--ceiling",
            "facts_only",
        ],
        &[
            "amend",
            "area",
            "CORE",
            "--risk",
            "high",
            "--work",
            "facts_only",
        ],
        &["amend", "item", "CORE-R001", "--risk", "critical"],
    ] {
        ok(spottor(d.path(), args));
    }
    let spec = json(&d.path().join("spec/spec.json"));
    assert_eq!(spec["autonomy"]["ceiling"], "options");
    assert_eq!(spec["writes"][1]["mode"], "autonomous");
    // A write that changes anything else is held to the ceiling as before.
    let o = spottor(
        d.path(),
        &[
            "amend",
            "spec",
            "--ceiling",
            "facts_only",
            "--title",
            "Other",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(
        text(&o).contains("above its ceiling options"),
        "{}",
        text(&o)
    );
}

#[test]
fn amend_spec_sets_a_kind_ceiling() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    ok(spottor(
        d.path(),
        &[
            "amend",
            "spec",
            "--kind",
            "non-goal",
            "--ceiling",
            "options",
            "--work",
            "options:owner_first",
        ],
    ));
    let spec = json(&d.path().join("spec/spec.json"));
    assert_eq!(
        spec["autonomy"]["kinds"],
        serde_json::json!({"non_goal": {"ceiling": "options", "work": "options:owner_first"}})
    );
    // The ceiling now holds: a non-goal written at autonomous is refused.
    let o = spottor(
        d.path(),
        &[
            "new",
            "non-goal",
            "--title",
            "No server",
            "--statement",
            "Demo SHALL NOT run a server.",
            "--guard",
            "A builder adds a server for the views.",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(
        text(&o).contains("above its ceiling options"),
        "{}",
        text(&o)
    );
}

#[test]
fn amend_area_unsets_a_ceiling_only_with_loosen() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    core_with_a_requirement(d.path());
    let area = d.path().join("spec/areas/CORE/area.json");
    ok(spottor(
        d.path(),
        &["amend", "area", "CORE", "--ceiling", "recommend"],
    ));
    assert_eq!(json(&area)["autonomy"]["ceiling"], "recommend");
    let unset = [
        "amend",
        "area",
        "CORE",
        "--unset-ceiling",
        "--mode",
        "facts_only",
    ];
    let o = spottor(d.path(), &unset);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(
        text(&o).contains("the ceiling of area CORE, recommend to unset"),
        "{}",
        text(&o)
    );
    let mut args = unset.to_vec();
    args.push("--loosen");
    ok(spottor(d.path(), &args));
    assert!(json(&area).get("autonomy").is_none(), "{}", json(&area));
    assert_eq!(acts(&json(&area)).last().unwrap(), "loosened");
}

#[test]
fn a_write_above_its_working_mode_gets_a_note() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    ok(spottor(
        d.path(),
        &[
            "amend",
            "spec",
            "--kind",
            "group",
            "--work",
            "options:owner_first",
        ],
    ));
    // Above the working mode: taken, with a note naming the scope, the working mode and the mode.
    let o = ok(new_group(d.path(), &[]));
    assert!(
        text(&o).contains(
            "note: the setup asks for work at options:owner_first in groups in the spec; this write to GROUP-001 is autonomous, above it"
        ),
        "{}",
        text(&o)
    );
    assert!(d.path().join("spec/groups/001.json").is_file());
    // Above it within the rung (agent first where the owner answers first): a note too.
    let o = ok(new_group(
        d.path(),
        &["--mode", "options:agent_first:picked"],
    ));
    assert!(
        text(&o).contains("this write to GROUP-002 is options:agent_first:picked, above it"),
        "{}",
        text(&o)
    );
    // At the working mode, or below it, no note.
    for mode in ["options:owner_first:kept", "facts_only"] {
        let o = ok(new_group(d.path(), &["--mode", mode]));
        assert!(!text(&o).contains("note: the setup asks"), "{}", text(&o));
    }
    // Where no working mode is set lower than the write, no note.
    let o = ok(spottor(d.path(), &["amend", "spec", "--title", "Demo two"]));
    assert!(!text(&o).contains("note: the setup asks"), "{}", text(&o));
}

#[test]
fn a_write_that_sets_a_working_mode_above_its_ceiling_is_refused() {
    let d = repo();
    // A spec set up with a working mode above its ceiling is refused.
    let o = spottor(
        d.path(),
        &[
            "new",
            "spec",
            "bad",
            "--title",
            "Demo",
            "--work",
            "autonomous",
            "--ceiling",
            "recommend",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(
        text(&o).contains("the working mode autonomous is above the ceiling recommend"),
        "{}",
        text(&o)
    );
    assert!(!d.path().join("bad/spec.json").exists());
    init(d.path(), "spec", "autonomous");
    core_with_a_requirement(d.path());
    // Lowering a ceiling alone is taken; it sets no working mode.
    ok(spottor(
        d.path(),
        &[
            "amend",
            "spec",
            "--kind",
            "decision",
            "--ceiling",
            "options",
        ],
    ));
    let spec = d.path().join("spec/spec.json");
    let area = d.path().join("spec/areas/CORE/area.json");
    let before = (
        fs::read_to_string(&spec).unwrap(),
        fs::read_to_string(&area).unwrap(),
    );
    let refused = |args: &[&str], why: &str| {
        let o = spottor(d.path(), args);
        assert!(!o.status.success(), "{}", text(&o));
        assert!(text(&o).contains(why), "{}", text(&o));
    };
    // Setting a working mode above the ceiling in force where it is set is refused, even with
    // --loosen, and at the scope of an area's kind that the spec's kind caps.
    refused(
        &[
            "amend",
            "spec",
            "--kind",
            "decision",
            "--work",
            "recommend:agent_first",
            "--loosen",
        ],
        "the working mode recommend:agent_first is above the ceiling options in force in decisions in the spec",
    );
    refused(
        &[
            "amend",
            "area",
            "CORE",
            "--kind",
            "decision",
            "--work",
            "recommend:owner_first",
        ],
        "above the ceiling options in force in decisions in area CORE",
    );
    // So is one set beside a lower ceiling in the same write.
    refused(
        &[
            "amend",
            "area",
            "CORE",
            "--ceiling",
            "recommend",
            "--work",
            "autonomous",
        ],
        "the working mode autonomous is above the ceiling recommend in force in area CORE",
    );
    refused(
        &[
            "new",
            "area",
            "VIEW",
            "--name",
            "View",
            "--purpose",
            "Shows it.",
            "--risk",
            "low",
            "--ceiling",
            "options",
            "--work",
            "recommend:owner_first",
        ],
        "above the ceiling options in force in area VIEW",
    );
    assert!(!d.path().join("spec/areas/VIEW").exists());
    assert_eq!(
        (
            fs::read_to_string(&spec).unwrap(),
            fs::read_to_string(&area).unwrap()
        ),
        before
    );
    // At or below the ceiling, it is taken.
    ok(spottor(
        d.path(),
        &[
            "amend",
            "spec",
            "--kind",
            "decision",
            "--work",
            "options:agent_first",
        ],
    ));
}

#[test]
fn a_ceiling_caps_the_working_mode() {
    let d = repo();
    init(d.path(), "spec", "autonomous");
    ok(spottor(
        d.path(),
        &[
            "amend",
            "spec",
            "--kind",
            "group",
            "--work",
            "recommend:owner_first",
        ],
    ));
    // Lowering ceilings under the working modes set is taken, with no working mode named.
    for args in [
        &["amend", "spec", "--kind", "group", "--ceiling", "options"][..],
        &["amend", "spec", "--ceiling", "recommend"],
    ] {
        ok(spottor(d.path(), args));
    }
    // The guide prints the working mode in force, capped, and what the ceiling caps.
    let o = ok(spottor(d.path(), &["guide"]));
    for line in [
        "- the spec: work at `recommend:agent_first` (`autonomous` capped by the ceiling), ceiling `recommend`",
        "- groups in the spec: work at `options:owner_first` (`recommend:owner_first` capped by the ceiling), ceiling `options`",
    ] {
        assert!(text(&o).contains(line), "{line}\n{}", text(&o));
    }
    // A write is noted against the capped working mode: at it, no note; above it, a note.
    let o = ok(new_group(d.path(), &["--mode", "options:owner_first:kept"]));
    assert!(!text(&o).contains("note: the setup asks"), "{}", text(&o));
    let o = ok(new_group(
        d.path(),
        &["--mode", "options:agent_first:picked"],
    ));
    assert!(
        text(&o).contains(
            "note: the setup asks for work at options:owner_first in groups in the spec; this write to GROUP-002 is options:agent_first:picked, above it"
        ),
        "{}",
        text(&o)
    );
}
