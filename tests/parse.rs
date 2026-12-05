//! Parsers: the parser for each extension, bytes by default, Rust symbols by path, what never
//! drifts, unparsable files, tests and lints, and custom parsers (trust, once per run, cut-off,
//! protocol).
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

use std::fs;

use spottor::diag::Code;
use support::{LIB, Lab, codes, text};

fn lab() -> Lab {
    let lab = Lab::new();
    lab.write("src/lib.rs", LIB);
    lab.write(
        "Cargo.toml",
        "[package]\nname = \"x\"\n\n[lints.rust]\nunsafe_code = \"forbid\"\n\n[lints.clippy]\nunwrap_used = \"deny\"\ntodo = \"warn\"\n",
    );
    lab.commit();
    lab
}

#[test]
fn a_file_is_read_with_the_parser_its_extension_maps_to() {
    let lab = lab();
    lab.write("src/inc.txt", "fn included() -> u8 { 1 }\n");
    let o = lab.anchor(&["--impl", "src/inc.txt::included"]);
    assert_eq!(o.status.code(), Some(2), "a .txt file is bytes by default");
    lab.write("spottor.toml", "[parsers]\ntxt = { builtin = \"rust\" }\n");
    let o = lab.anchor(&["--impl", "src/inc.txt::included"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_file_with_no_parser_is_read_as_bytes() {
    let lab = lab();
    lab.write("notes.txt", "fn a() {}\n");
    let o = lab.anchor(&["--impl", "notes.txt::a"]);
    assert!(text(&o).contains("read as bytes"), "{}", text(&o));
    lab.anchor(&["--impl", "notes.txt"]);
    // Bytes drift on any change, even one that is only layout.
    lab.write("notes.txt", "fn a() { }\n");
    assert_eq!(codes(&lab.content_diags()), vec![Code::AnchorDrift]);
}

#[test]
fn a_rust_symbol_is_found_by_its_path_within_the_file() {
    let lab = lab();
    for (written, stored) in [
        ("src/lib.rs::Foo", "src/lib.rs::Foo"),
        ("src/lib.rs::Foo::size", "src/lib.rs::Foo::size"),
        ("src/lib.rs::Foo::grow", "src/lib.rs::<Foo>::grow"),
        (
            "src/lib.rs::<Foo as Display>::fmt",
            "src/lib.rs::<Foo as fmt::Display>::fmt",
        ),
        ("src/lib.rs::tests", "src/lib.rs::tests"),
    ] {
        let o = lab.anchor(&["--impl", written]);
        assert!(o.status.success(), "{written}: {}", text(&o));
        let req = lab.requirement();
        assert_eq!(req.anchors.implementation.last().unwrap().as_str(), stored);
    }
    let o = lab.anchor(&["--impl", "src/lib.rs::Foo::shrink"]);
    assert!(
        text(&o).contains("has no part `Foo::shrink`"),
        "{}",
        text(&o)
    );
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_formatter_run_is_never_drift() {
    let lab = lab();
    lab.anchor(&[
        "--impl",
        "src/lib.rs::pick",
        "--impl",
        "src/lib.rs::<Foo>::new",
    ]);
    let squashed = squashed_lib();
    lab.write("src/lib.rs", &squashed);
    assert_eq!(lab.content_diags(), vec![]);
}

/// `LIB` written the way no formatter leaves it.
fn squashed_lib() -> String {
    LIB.replace(
        "    match x {\n        Some(v) => v,\n        None => 0,\n    }",
        "    match x { Some(v) => { v } None => 0 }",
    )
    .replace(
        "        Foo { size: 0 }\n",
        "        Foo {\n            size: 0,\n        }\n",
    )
}

/// A real rustfmt run: rustfmt comes with the toolchain this repository is formatted with.
#[test]
fn a_rustfmt_run_is_never_drift() {
    let lab = lab();
    lab.anchor(&[
        "--impl",
        "src/lib.rs::pick",
        "--impl",
        "src/lib.rs::<Foo>::new",
    ]);
    let squashed = squashed_lib();
    lab.write("src/lib.rs", &squashed);
    let status = std::process::Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(lab.root().join("src/lib.rs"))
        .status()
        .expect("rustfmt runs (`rustup component add rustfmt`)");
    assert!(status.success(), "{status}");
    assert_ne!(
        fs::read_to_string(lab.root().join("src/lib.rs")).unwrap(),
        squashed
    );
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_comment_change_is_never_drift() {
    let lab = lab();
    lab.anchor(&["--impl", "src/lib.rs::<Foo>::new"]);
    lab.write(
        "src/lib.rs",
        &LIB.replace(
            "    /// A new one.\n",
            "    /// A fresh one, empty.\n    // (and small)\n",
        ),
    );
    assert_eq!(lab.content_diags(), vec![]);
    lab.write(
        "src/lib.rs",
        &LIB.replace("Foo { size: 0 }", "Foo { size: 1 }"),
    );
    assert_eq!(codes(&lab.content_diags()), vec![Code::AnchorDrift]);
}

#[test]
fn a_lint_level_change_on_a_symbol_is_never_drift() {
    let lab = lab();
    lab.anchor(&["--impl", "src/lib.rs::pick"]);
    lab.write(
        "src/lib.rs",
        &LIB.replace("pub fn pick", "#[allow(dead_code)]\npub fn pick"),
    );
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_rust_file_that_does_not_parse_makes_its_anchors_unreadable() {
    let lab = lab();
    lab.anchor(&["--impl", "src/lib.rs::pick"]);
    lab.write("src/lib.rs", &LIB.replace("pub fn pick(", "pub fn pick(("));
    let d = lab.content_diags();
    assert_eq!(codes(&d), vec![Code::UnreadableAnchor], "{d:#?}");
    assert!(d[0].message.contains("does not parse"), "{}", d[0].message);
}

#[test]
fn only_a_function_with_a_test_attribute_is_a_test() {
    let lab = lab();
    let why = "It shows only when it runs.";
    let o = lab.anchor(&["--enforcer", "test:src/lib.rs::tests::helper", "--why", why]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("is not a test"), "{}", text(&o));
    let o = lab.anchor(&["--enforcer", "test:src/lib.rs::tests::grows", "--why", why]);
    assert!(o.status.success(), "{}", text(&o));
    // The attribute goes away: the enforcer is no test any more.
    lab.write("src/lib.rs", &LIB.replace("    #[test]\n", ""));
    let d = lab.content_diags();
    assert!(codes(&d).contains(&Code::NotATest), "{d:#?}");
}

#[test]
fn a_lint_enforcer_the_manifest_does_not_deny_is_an_error() {
    let lab = lab();
    let why = "A lint is analysis.";
    let o = lab.anchor(&["--enforcer", "analysis:lint:clippy::todo", "--why", why]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("must be denied"), "{}", text(&o));
    let o = lab.anchor(&[
        "--enforcer",
        "analysis:lint:clippy::unwrap_used",
        "--why",
        why,
    ]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
    let manifest = fs::read_to_string(lab.root().join("Cargo.toml")).unwrap();
    lab.write(
        "Cargo.toml",
        &manifest.replace("unwrap_used = \"deny\"", "unwrap_used = \"warn\""),
    );
    assert!(codes(&lab.content_diags()).contains(&Code::LintNotDenied));
}

/// A custom parser in shell: logs each start and each line it reads, answers every read with
/// one part `main`, or with an error when its mode file says `fail`, or exits saying why on
/// standard error when it says `die`.
const PARSER: &str = r#"#!/bin/sh
echo start >> "$PARSER_LOG"
while IFS= read -r line; do
  printf '%s\n' "$line" >> "$PARSER_LOG.in"
  case "$line" in
    *'"hello"'*) echo '{"hello":{"protocol":1}}' ;;
    *)
      id=$(printf '%s' "$line" | sed 's/.*"id":\([0-9]*\).*/\1/')
      mode=$(cat "$PARSER_LOG.mode" 2>/dev/null)
      if [ "$mode" = die ]; then
        echo "parser broke on purpose" >&2
        exit 3
      elif [ "$mode" = fail ]; then
        echo "{\"id\":$id,\"error\":\"cannot read\"}"
      else
        echo "{\"id\":$id,\"parts\":[{\"path\":[\"main\"],\"first_line\":1,\"last_line\":2,\"test\":false,\"tokens\":[\"def\",\"main\"]}]}"
      fi
      ;;
  esac
done
"#;

fn custom_lab() -> (Lab, String) {
    let lab = lab();
    lab.write("tools/parser.sh", PARSER);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            lab.root().join("tools/parser.sh"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    lab.write(
        "spottor.toml",
        "[parsers]\npy = { custom = \"tools/parser.sh\" }\n",
    );
    for f in ["a", "b", "c", "d", "e"] {
        lab.write(
            &format!("py/{f}.py"),
            &format!("def main():\n    return '{f}'\n"),
        );
    }
    let log = lab
        .home
        .path()
        .join("parser.log")
        .to_string_lossy()
        .into_owned();
    (lab, log)
}

fn starts(log: &str) -> usize {
    fs::read_to_string(log).map_or(0, |s| s.lines().count())
}

#[test]
fn a_custom_parser_runs_only_once_the_user_allowed_it() {
    let (lab, log) = custom_lab();
    let o = lab.run_env(
        &["anchor", "ZZ-R001", "--impl", "py/a.py::main"],
        &[("PARSER_LOG", &log)],
    );
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("allow-parser py"), "{}", text(&o));
    assert_eq!(starts(&log), 0, "a parser not allowed never starts");
    // A dry run says what it would allow and allows nothing.
    let o = lab.run(&["allow-parser", "py", "--dry-run"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("(dry run) allowed"), "{}", text(&o));
    let o = lab.run_env(
        &["anchor", "ZZ-R001", "--impl", "py/a.py::main"],
        &[("PARSER_LOG", &log)],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    lab.ok(&["allow-parser", "py"]);
    let o = lab.run_env(
        &["anchor", "ZZ-R001", "--impl", "py/a.py::main"],
        &[("PARSER_LOG", &log)],
    );
    assert!(o.status.success(), "{}", text(&o));
    // A changed program must be allowed again.
    lab.write("tools/parser.sh", &format!("{PARSER}\n# changed\n"));
    let o = lab.run_env(&["check"], &[("PARSER_LOG", &log)]);
    assert!(text(&o).contains("P004"), "{}", text(&o));
}

#[test]
fn a_changed_parser_program_parses_each_file_again() {
    let (lab, log) = custom_lab();
    lab.ok(&["allow-parser", "py"]);
    let o = lab.run_env(
        &["anchor", "ZZ-R001", "--impl", "py/a.py::main"],
        &[("PARSER_LOG", &log)],
    );
    assert!(o.status.success(), "{}", text(&o));
    let first = starts(&log);
    // Unchanged, the parts come from the cache.
    let o = lab.run_env(&["check"], &[("PARSER_LOG", &log)]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(starts(&log), first, "{}", text(&o));
    lab.write("tools/parser.sh", &format!("{PARSER}\n# changed\n"));
    lab.ok(&["allow-parser", "py"]);
    let o = lab.run_env(&["check"], &[("PARSER_LOG", &log)]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(starts(&log), first + 1, "{}", text(&o));
}

#[test]
fn a_custom_parser_that_exits_is_reported_with_what_it_said_on_standard_error() {
    let (lab, log) = custom_lab();
    lab.ok(&["allow-parser", "py"]);
    fs::write(format!("{log}.mode"), "die").unwrap();
    let o = lab.run_env(
        &["anchor", "ZZ-R001", "--impl", "py/a.py::main"],
        &[("PARSER_LOG", &log)],
    );
    assert!(!o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("parser broke on purpose"), "{}", text(&o));
}

#[test]
fn a_custom_parser_is_started_at_most_once_in_a_run() {
    let (lab, log) = custom_lab();
    lab.ok(&["allow-parser", "py"]);
    let o = lab.run_env(
        &[
            "anchor",
            "ZZ-R001",
            "--impl",
            "py/a.py::main",
            "--impl",
            "py/b.py::main",
            "--impl",
            "py/c.py::main",
        ],
        &[("PARSER_LOG", &log)],
    );
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(starts(&log), 1);
}

#[test]
fn a_custom_parser_that_fails_on_several_files_in_a_row_is_stopped() {
    let (lab, log) = custom_lab();
    lab.ok(&["allow-parser", "py"]);
    let o = lab.run_env(
        &[
            "anchor",
            "ZZ-R001",
            "--impl",
            "py/a.py::main",
            "--impl",
            "py/b.py::main",
            "--impl",
            "py/c.py::main",
            "--impl",
            "py/d.py::main",
            "--impl",
            "py/e.py::main",
        ],
        &[("PARSER_LOG", &log)],
    );
    assert!(o.status.success(), "{}", text(&o));
    fs::write(format!("{log}.mode"), "fail").unwrap();
    for f in ["a", "b", "c", "d", "e"] {
        lab.write(
            &format!("py/{f}.py"),
            &format!("def main():\n    return '{f}2'\n"),
        );
    }
    fs::write(format!("{log}.in"), "").unwrap();
    let o = lab.run_env(&["check"], &[("PARSER_LOG", &log)]);
    let out = text(&o);
    assert!(
        out.contains("was stopped after failing on 3 files in a row"),
        "{out}"
    );
    let reads = fs::read_to_string(format!("{log}.in"))
        .unwrap()
        .lines()
        .filter(|l| l.contains("\"read\""))
        .count();
    assert_eq!(reads, 3, "{out}");
}

#[test]
fn a_custom_parser_is_spoken_to_in_lines_of_json() {
    let (lab, log) = custom_lab();
    lab.ok(&["allow-parser", "py"]);
    let o = lab.run_env(
        &["anchor", "ZZ-R001", "--impl", "py/a.py::main"],
        &[("PARSER_LOG", &log)],
    );
    assert!(o.status.success(), "{}", text(&o));
    let lines: Vec<serde_json::Value> = fs::read_to_string(format!("{log}.in"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).expect("each line is one JSON object"))
        .collect();
    assert_eq!(lines[0]["hello"]["protocol"], 1);
    assert_eq!(lines[1]["read"]["path"], "py/a.py");
    assert_eq!(lines[1]["read"]["text"], "def main():\n    return 'a'\n");
    let req = lab.requirement();
    assert_eq!(req.anchors.implementation[0].as_str(), "py/a.py::main");
    // The part's hash is the blob of its tokens, one per line.
    assert!(
        lab.record("py/a.py::main")
            .expect("record")
            .hash
            .as_str()
            .starts_with(
                &spottor::anchor::hash::Format::Sha1
                    .blob(b"def\nmain\n")
                    .hex()[..12]
            )
    );
}

/// A crate root that sets the levels of two lints of a dylint library.
const MAIN: &str = r#"//! A binary.
#![cfg_attr(dylint_lib = "dev_lints", deny(string_error))]
#![cfg_attr(dylint_lib = "dev_lints", warn(branch_in_test))]

fn main() {}
"#;

#[test]
fn a_dylint_lint_enforcer_the_crate_root_does_not_deny_is_an_error() {
    let lab = lab();
    lab.write("src/main.rs", MAIN);
    lab.commit();
    let why = "A lint is analysis.";
    let o = lab.anchor(&[
        "--enforcer",
        "analysis:src/main.rs::lints::dev_lints::branch_in_test",
        "--why",
        why,
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        text(&o).contains("is set to warn in src/main.rs"),
        "{}",
        text(&o)
    );
    let o = lab.anchor(&[
        "--enforcer",
        "analysis:src/main.rs::lints::dev_lints::string_error",
        "--why",
        why,
    ]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
    assert!(
        lab.record("src/main.rs::lints::dev_lints::string_error")
            .is_some()
    );

    // Lowered to a warning: not an enforcer any more, and the help says how to deny it.
    lab.write(
        "src/main.rs",
        &MAIN.replace("deny(string_error)", "warn(string_error)"),
    );
    let d = lab.content_diags();
    assert!(codes(&d).contains(&Code::LintNotDenied), "{d:#?}");
    let denied = d.iter().find(|x| x.code == Code::LintNotDenied).unwrap();
    assert!(
        denied.help.as_deref().is_some_and(
            |h| h.contains("#![cfg_attr(dylint_lib = \"dev_lints\", deny(string_error))]")
        ),
        "{denied:#?}"
    );

    // Gone from the crate root: no level, so no enforcer.
    lab.write(
        "src/main.rs",
        &MAIN.replace("deny(string_error)", "deny(other)"),
    );
    let d = lab.content_diags();
    assert!(codes(&d).contains(&Code::LintNotDenied), "{d:#?}");
}

#[test]
fn an_item_at_a_lint_path_is_the_item_not_the_lint() {
    let lab = lab();
    let with_mod = |root: &str| {
        format!(
            "{root}\nmod lints {{\n    mod dev_lints {{\n        fn string_error() {{}}\n    }}\n}}\n"
        )
    };
    lab.write("src/main.rs", &with_mod(MAIN));
    lab.commit();
    let o = lab.anchor(&["--impl", "src/main.rs::lints::dev_lints::string_error"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        lab.record("src/main.rs::lints::dev_lints::string_error")
            .is_some()
    );
    // The function's tokens are hashed, not the lint's level, so lowering the level is no drift.
    lab.write(
        "src/main.rs",
        &with_mod(&MAIN.replace("deny(string_error)", "warn(string_error)")),
    );
    assert_eq!(lab.content_diags(), vec![]);
}
