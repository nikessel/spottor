//! The guides: printed without a repository, one per kind, the method guide with the configured
//! way to disagree, and the rules at the end of the help of each command that writes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test helpers fail loudly

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use clap::CommandFactory;
use spottor::cli::Cli;
use spottor::guide::{Help, Topic, help_of, rules_of, with_rules};
use spottor::model::ItemKind;

fn spottor(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .current_dir(dir)
        .env_remove("SPOTTOR_AGENT")
        .env("NO_COLOR", "1")
        .output()
        .expect("run spottor")
}

fn stdout(o: &Output) -> String {
    assert!(
        o.status.success(),
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[test]
fn guides_print_without_a_repository() {
    let d = tempfile::tempdir().unwrap();
    assert!(!d.path().join(".git").exists());
    let method = stdout(&spottor(d.path(), &["guide"]));
    assert!(method.starts_with("# The spottor method"), "{method}");
    let req = stdout(&spottor(d.path(), &["guide", "requirement"]));
    assert!(req.starts_with("# Requirement"), "{req}");
    assert!(!d.path().join("spottor.toml").exists());
}

#[test]
fn there_is_a_guide_for_each_kind() {
    let d = tempfile::tempdir().unwrap();
    for kind in ItemKind::ALL {
        let out = stdout(&spottor(d.path(), &["guide", kind.name()]));
        assert_eq!(out, Topic::of_kind(kind).text(), "{kind}");
        assert!(out.contains("## What it is"), "{kind}: {out}");
        assert!(out.contains("## Rules for writing one"), "{kind}: {out}");
    }
}

#[test]
fn there_is_a_guide_on_writing_context() {
    let d = tempfile::tempdir().unwrap();
    let out = stdout(&spottor(d.path(), &["guide", "context"]));
    assert_eq!(out, Topic::Context.text());
    for part in [
        "## Principles",
        "## What each level holds, by kind",
        "`summary`",
        "`record`",
    ] {
        assert!(out.contains(part), "{part}: {out}");
    }
    let method = stdout(&spottor(d.path(), &["guide", "method"]));
    assert!(method.contains("`spottor guide context`"), "{method}");
}

#[test]
fn there_is_a_guide_for_a_finding() {
    let d = tempfile::tempdir().unwrap();
    let out = stdout(&spottor(d.path(), &["guide", "finding"]));
    assert_eq!(out, Topic::Finding.text());
    assert!(out.contains("## What it is"), "{out}");
    assert!(out.contains("## Rules for writing one"), "{out}");
}

#[test]
fn the_method_guide_prints_its_principles_and_how_agent_and_human_work() {
    let d = tempfile::tempdir().unwrap();
    let out = stdout(&spottor(d.path(), &["guide"]));
    for heading in [
        "## Principles of a spec",
        "## How an agent and a human work together",
        "## The way to disagree",
        "## Check-ins",
        "## How much to ask at once",
        "## Before building",
        "## When spottor pays off",
        "## Hooks and CI",
    ] {
        assert!(out.contains(heading), "no {heading} in the method guide");
    }
    assert!(!out.contains("<!-- the way to disagree -->"), "{out}");
}

#[test]
fn the_method_guide_prints_the_way_to_disagree_the_configuration_sets() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join(".git")).unwrap();
    let default = stdout(&spottor(d.path(), &["guide"]));
    assert!(
        default.contains("The way to disagree here is **direct**"),
        "{default}"
    );
    assert!(
        default.contains("No configuration sets the way to disagree"),
        "{default}"
    );
    fs::write(
        d.path().join("spottor.toml"),
        "[guide]\ndisagree = \"guided\"\n",
    )
    .unwrap();
    let guided = stdout(&spottor(d.path(), &["guide"]));
    assert!(
        guided.contains("The way to disagree here is **guided**"),
        "{guided}"
    );
    assert!(
        guided.contains("sets `[guide] disagree = \"guided\"`"),
        "{guided}"
    );
    assert!(!guided.contains("is **direct**"), "{guided}");
    fs::write(
        d.path().join("spottor.toml"),
        "[guide]\ndisagree = \"loud\"\n",
    )
    .unwrap();
    let o = spottor(d.path(), &["guide"]);
    assert_eq!(o.status.code(), Some(2));
}

/// Every command is classified, and each that writes ends its help with its rules.
#[test]
fn the_help_of_each_command_that_writes_ends_with_its_rules() {
    fn walk(cmd: &mut clap::Command, path: &mut Vec<String>, writes: &mut usize) {
        let names: Vec<&str> = path.iter().map(String::as_str).collect();
        if !names.is_empty() {
            match help_of(&names) {
                Help::Writes(rules) => {
                    let help = cmd.render_long_help().to_string();
                    assert!(
                        help.trim_end().ends_with(rules.trim_end()),
                        "the help of `{}` does not end with its rules",
                        names.join(" ")
                    );
                    *writes += 1;
                }
                Help::Reads => {}
                Help::Unknown => panic!(
                    "`spottor {}` is in no class: add it to spottor::guide::help_of, and its rules to guides/",
                    names.join(" ")
                ),
            }
        }
        for sub in cmd.get_subcommands_mut() {
            path.push(sub.get_name().to_owned());
            walk(sub, path, writes);
            path.pop();
        }
    }
    let mut cmd = with_rules(Cli::command());
    cmd.build();
    let mut writes = 0;
    walk(&mut cmd, &mut Vec::new(), &mut writes);
    assert!(writes > 20, "{writes} commands write");
}

#[test]
fn check_help_ends_with_the_rules_of_fix() {
    let d = tempfile::tempdir().unwrap();
    let help = stdout(&spottor(d.path(), &["check", "--help"]));
    assert!(matches!(help_of(&["check"]), Help::Writes(_)));
    assert!(help.contains("Rules for what it writes"), "{help}");
    assert!(help.trim_end().ends_with("could not place."), "{help}");
}

#[test]
fn new_requirement_help_ends_with_the_rules_of_a_requirement() {
    let d = tempfile::tempdir().unwrap();
    let help = stdout(&spottor(d.path(), &["new", "requirement", "--help"]));
    let rules = rules_of(Topic::Requirement).unwrap();
    assert!(help.trim_end().ends_with(rules), "{help}");
    assert!(help.contains("M005 parent-without-reason"), "{help}");
}

#[test]
fn the_guides_say_to_build_a_requirement_in_full() {
    let d = tempfile::tempdir().unwrap();
    let req = stdout(&spottor(d.path(), &["guide", "requirement"]));
    assert!(req.contains("## Building one"), "{req}");
    assert!(req.contains("Build a requirement in full"), "{req}");
    assert!(req.contains("--unbuilt TEXT"), "{req}");
    let method = stdout(&spottor(d.path(), &["guide"]));
    assert!(method.contains("Build each requirement in full."), "{method}");
    let commands = stdout(&spottor(d.path(), &["guide", "commands"]));
    assert!(commands.contains("`--unbuilt TEXT`"), "{commands}");
}
