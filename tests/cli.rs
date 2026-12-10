//! The binary: init's autonomy setup, new items end to end, check's exit codes, fmt, --dry-run.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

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

/// The id the tool gives the first item of a spec-wide kind in a fresh spec.
fn first(prefix: &str) -> String {
    format!("{prefix}-{:03}", 1)
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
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

fn init(dir: &Path) {
    let o = spottor(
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
    assert!(o.status.success(), "{}", text(&o));
}

#[test]
fn init_refuses_without_the_autonomy_setup() {
    let d = repo();
    let o = spottor(d.path(), &["new", "spec", "spec", "--title", "Demo"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("--work"), "{}", text(&o));
    assert!(!d.path().join("spec/spec.json").exists());
}

#[test]
fn init_needs_a_ceiling_and_a_working_mode() {
    let d = repo();
    let o = spottor(
        d.path(),
        &[
            "new",
            "spec",
            "spec",
            "--title",
            "Demo",
            "--ceiling",
            "autonomous",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("--work"), "{}", text(&o));
    assert!(!d.path().join("spec/spec.json").exists());
    let o = spottor(
        d.path(),
        &[
            "new",
            "spec",
            "spec",
            "--title",
            "Demo",
            "--ceiling",
            "autonomous",
            "--work",
            "recommend:agent_first",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let spec: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(d.path().join("spec/spec.json")).unwrap())
            .unwrap();
    assert_eq!(
        spec["autonomy"],
        serde_json::json!({"ceiling": "autonomous", "work": "recommend:agent_first"})
    );
    assert_eq!(spec["format"]["version"], "0.2.0");
}

#[test]
fn init_creates_the_config_and_a_spec_that_checks_clean() {
    let d = repo();
    init(d.path());
    assert!(d.path().join("spottor.toml").is_file());
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
}

#[test]
fn a_requirement_before_any_area_is_refused_with_how_to_add_one() {
    let d = repo();
    init(d.path());
    let o = spottor(
        d.path(),
        &[
            "new",
            "requirement",
            "--area",
            "CORE",
            "--title",
            "T",
            "--statement",
            "S",
            "--parent",
            &first("NEED"),
            "--risk",
            "low",
            "--lock-in",
            "patch",
            "--enforcer",
            "construction",
        ],
    );
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("spottor new area CORE"), "{}", text(&o));
}

#[test]
fn need_requirement_and_decision_are_created_through_the_transaction() {
    let d = repo();
    init(d.path());
    for args in [
        vec![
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
        vec![
            "new",
            "group",
            "--title",
            "Author",
            "--description",
            "The author.",
        ],
        vec![
            "new",
            "need",
            "--title",
            "N",
            "--statement",
            "An author needs Demo to do it.",
            "--serves",
            &format!("{}=high/likely@2027-01-25", first("GROUP")),
        ],
        vec![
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
        vec![
            "new",
            "requirement",
            "--area",
            "CORE",
            "--title",
            "R",
            "--statement",
            "Demo SHALL do it.",
            "--parent",
            &first("NEED"),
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
        let o = spottor(d.path(), &args);
        assert!(o.status.success(), "{args:?}: {}", text(&o));
    }
    let req = fs::read_to_string(d.path().join("spec/areas/CORE/requirements/001.json")).unwrap();
    assert!(req.contains("\"CORE-D001\""), "{req}");
    assert!(req.contains("\"name\": \"tester\""), "{req}");
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
}

#[test]
fn dry_run_prints_the_diff_and_writes_nothing() {
    let d = repo();
    init(d.path());
    let o = spottor(
        d.path(),
        &[
            "--dry-run",
            "new",
            "group",
            "--title",
            "Author",
            "--description",
            "The author.",
        ],
    );
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        text(&o).contains("+++ b/spec/groups/001.json"),
        "{}",
        text(&o)
    );
    assert!(!d.path().join("spec/groups").exists());
}

#[test]
fn a_non_canonical_file_is_a_warning_and_fmt_rewrites_it() {
    let d = repo();
    init(d.path());
    let spec_json = d.path().join("spec/spec.json");
    let compact: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&spec_json).unwrap()).unwrap();
    fs::write(&spec_json, compact.to_string()).unwrap();
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(text(&o).contains("warning[S002]"), "{}", text(&o));
    assert!(text(&o).contains("--> spec/spec.json"), "{}", text(&o));
    assert_eq!(
        spottor(d.path(), &["fmt", "--check"]).status.code(),
        Some(1)
    );
    assert!(spottor(d.path(), &["fmt"]).status.success());
    let o = spottor(d.path(), &["check"]);
    assert!(!text(&o).contains("S002"), "{}", text(&o));
}

#[test]
fn a_spec_outside_any_git_repository_is_checked() {
    let d = tempfile::tempdir().unwrap();
    init(d.path());
    fs::create_dir_all(d.path().join("spec/needs")).unwrap();
    fs::write(d.path().join("spec/needs/notes.txt"), "x").unwrap();
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(text(&o).contains("warning[S005]"), "{}", text(&o));
}

#[test]
fn json_output_is_one_object_per_line() {
    let d = repo();
    init(d.path());
    fs::write(d.path().join("spec/groups.txt"), "x").unwrap();
    fs::create_dir_all(d.path().join("spec/needs")).unwrap();
    fs::write(d.path().join("spec/needs/001.json"), "{").unwrap();
    fs::write(d.path().join("spec/needs/x.txt"), "").unwrap();
    let o = spottor(d.path(), &["--format", "json", "check"]);
    let out = String::from_utf8_lossy(&o.stdout);
    let lines: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(
        lines
            .iter()
            .any(|l| l["code"] == "S001" && l["level"] == "deny")
    );
}

#[test]
fn output_over_the_limit_goes_to_a_file() {
    let d = repo();
    init(d.path());
    fs::write(d.path().join("spottor.toml"), "[output]\nlimit = 2\n").unwrap();
    fs::create_dir_all(d.path().join("spec/needs")).unwrap();
    for i in 1..=3 {
        fs::write(d.path().join(format!("spec/needs/00{i}.json")), "{").unwrap();
    }
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(1));
    let out = text(&o);
    assert!(out.contains("3 errors, 0 warnings"), "{out}");
    let file = fs::read_to_string(d.path().join(".git/spottor/check-output.txt")).unwrap();
    assert_eq!(file.matches("error[S001]").count(), 3, "{file}");
    assert!(!out.contains("error[S001]"), "{out}");
    // In JSON, the summary is a JSON object too.
    let o = spottor(d.path(), &["--format", "json", "check"]);
    let out = String::from_utf8_lossy(&o.stdout);
    let lines: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 1, "{out}");
    assert_eq!(lines[0]["errors"], 3, "{out}");
    let file = fs::read_to_string(d.path().join(".git/spottor/check-output.jsonl")).unwrap();
    assert_eq!(file.lines().count(), 3, "{file}");
}

#[test]
fn deny_warnings_fails_on_a_warning() {
    let d = repo();
    init(d.path());
    fs::write(d.path().join("spec/stray.txt"), "x").unwrap();
    fs::create_dir_all(d.path().join("spec/needs")).unwrap();
    fs::write(d.path().join("spec/needs/notes.txt"), "x").unwrap();
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(text(&o).contains("warning[S005]"), "{}", text(&o));
    assert_eq!(
        spottor(d.path(), &["check", "--deny-warnings"])
            .status
            .code(),
        Some(1)
    );
}

#[test]
fn a_lint_level_from_the_configuration_applies() {
    let d = repo();
    init(d.path());
    fs::create_dir_all(d.path().join("spec/needs")).unwrap();
    fs::write(d.path().join("spec/needs/notes.txt"), "x").unwrap();
    fs::write(
        d.path().join("spottor.toml"),
        "[lints]\nstray-file = \"deny\"\n",
    )
    .unwrap();
    assert_eq!(spottor(d.path(), &["check"]).status.code(), Some(1));
    fs::write(d.path().join("spottor.toml"), "[lints]\nS005 = \"allow\"\n").unwrap();
    let o = spottor(d.path(), &["check"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(!text(&o).contains("S005"), "{}", text(&o));
}

#[test]
fn the_nearer_configuration_applies_whatever_path_names_the_spec() {
    let d = repo();
    init(d.path());
    fs::create_dir_all(d.path().join("spec/needs")).unwrap();
    fs::write(d.path().join("spec/needs/notes.txt"), "x").unwrap();
    fs::write(
        d.path().join("spec/spottor.toml"),
        "[lints]\nstray-file = \"deny\"\n",
    )
    .unwrap();
    let outside = tempfile::tempdir().unwrap();
    let alias = outside.path().join("alias");
    std::os::unix::fs::symlink(d.path(), &alias).unwrap();
    for spec in [
        "spec".to_owned(),
        "spec/needs/../../spec".to_owned(),
        alias.join("spec").display().to_string(),
    ] {
        let o = spottor(d.path(), &["--spec", &spec, "check"]);
        assert_eq!(o.status.code(), Some(1), "--spec {spec}: {}", text(&o));
    }
    let o = spottor(d.path(), &["--spec", "nowhere", "check"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("nowhere"), "{}", text(&o));
}

#[test]
fn a_flag_the_kind_does_not_have_is_refused_before_anything_runs() {
    let d = repo();
    init(d.path());
    let o = spottor(
        d.path(),
        &[
            "new",
            "group",
            "--title",
            "Author",
            "--description",
            "The author.",
            "--lock-in",
            "patch",
        ],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("--lock-in"), "{}", text(&o));
    assert!(!d.path().join("spec/groups").exists());
}

#[test]
fn init_sets_up_the_spec_where_it_runs() {
    let d = repo();
    let here = d.path().join("docs/spec");
    fs::create_dir_all(&here).unwrap();
    let setup = [
        "init",
        "--title",
        "Demo",
        "--ceiling",
        "autonomous",
        "--work",
        "autonomous",
    ];
    let o = spottor(&here, &setup);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(here.join("spec.json").is_file());
    assert!(d.path().join("spottor.toml").is_file());
    // A second spec where one is, or inside one, is refused.
    let o = spottor(&here, &setup);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("already holds a spec"), "{}", text(&o));
    let inner = here.join("notes");
    fs::create_dir_all(&inner).unwrap();
    let o = spottor(&inner, &setup);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(
        text(&o).contains("inside the spec in docs/spec"),
        "{}",
        text(&o)
    );
    assert!(!inner.join("spec.json").exists());
}

#[test]
fn new_spec_sets_up_the_spec_in_the_named_directory() {
    let d = repo();
    let o = spottor(
        d.path(),
        &[
            "new",
            "spec",
            "docs/spec",
            "--title",
            "Demo",
            "--ceiling",
            "recommend",
            "--work",
            "options:owner_first",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(
        text(&o).contains("created the spec in docs/spec"),
        "{}",
        text(&o)
    );
    assert!(!d.path().join("spec.json").exists());
    let spec: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(d.path().join("docs/spec/spec.json")).unwrap())
            .unwrap();
    assert_eq!(
        spec["autonomy"],
        serde_json::json!({"ceiling": "recommend", "work": "options:owner_first"})
    );
}

#[test]
fn a_new_area_starts_with_its_setup() {
    let d = repo();
    init(d.path());
    let o = spottor(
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
            "--ceiling",
            "options",
            "--work",
            "options:owner_first",
        ],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let area: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(d.path().join("spec/areas/CORE/area.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        area["autonomy"],
        serde_json::json!({"ceiling": "options", "work": "options:owner_first"})
    );
    // The write that creates it is held to the spec's ceiling, not to the one it sets.
    assert_eq!(area["writes"][0]["mode"], "autonomous");
}

#[test]
fn output_to_a_closed_pipe_ends_quietly() {
    let d = repo();
    let mut child = Command::new(env!("CARGO_BIN_EXE_spottor"))
        .arg("guide")
        .current_dir(d.path())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("run spottor");
    // The reader closes the pipe before spottor writes, as `spottor guide | head -0` does.
    drop(child.stdout.take());
    let o = child.wait_with_output().unwrap();
    assert!(o.stderr.is_empty(), "{}", text(&o));
}
