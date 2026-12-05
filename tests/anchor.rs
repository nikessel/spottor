//! Governed content: anchors of every kind, git's hashes, drift and its diff, moves and their fix,
//! governed directories, spec ids in content, `which`, and the built share.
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
mod support;

use std::fs;
use std::path::{Path, PathBuf};

use spottor::anchor::resolve::split_lines;
use spottor::anchor::{resolver, selector::Target};
use spottor::diag::{Code, Level};
use spottor::model::history::Mode;
use spottor::model::kinds::{Enforcer, EnforcerClass, Item};
use spottor::model::point::{Act, Deferral, Point};
use spottor::model::setup::ReasonKey;
use spottor::store::Config;
use support::{GUIDE, LIB, Lab, codes, git, text};

fn lab_with_content() -> Lab {
    let lab = Lab::new();
    lab.write("src/lib.rs", LIB);
    lab.write("src/util/mod.rs", "pub fn util() {}\n");
    lab.write("src/util/more.rs", "pub fn more() {}\n");
    lab.write("docs/guide.md", GUIDE);
    lab.commit();
    lab
}

#[test]
fn an_item_is_anchored_to_a_directory_a_file_lines_a_heading_and_a_symbol() {
    let lab = lab_with_content();
    let o = lab.anchor(&[
        "--impl",
        "src/util",
        "--impl",
        "src/lib.rs:4-7",
        "--impl",
        "docs/guide.md#From source",
        "--impl",
        "src/lib.rs::Foo::new",
        "--enforcer",
        "test:src/lib.rs::tests::grows",
        "--why",
        "The behaviour shows only when it runs.",
    ]);
    assert!(o.status.success(), "{}", text(&o));
    let req = lab.requirement();
    let sels: Vec<&str> = req
        .anchors
        .implementation
        .iter()
        .map(|a| a.as_str())
        .collect();
    assert_eq!(
        sels,
        [
            "src/util/",
            "src/lib.rs:4-7",
            "docs/guide.md#from-source",
            "src/lib.rs::<Foo>::new"
        ]
    );
    assert_eq!(req.anchors.enforcer[0].class, EnforcerClass::Test);
    assert!(req.enforcers.iter().any(
        |e| matches!(e, Enforcer::Test { why_not_stronger } if why_not_stronger.contains("runs"))
    ));
    assert_eq!(lab.content_diags(), vec![]);
    let o = lab.anchor(&["--impl", "src/lib.rs"]);
    assert!(o.status.success(), "{}", text(&o));
    let o = lab.anchor(&["--remove", "src/lib.rs"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.requirement().anchors.implementation.len(), 4);
}

#[test]
fn an_anchor_is_removed_by_the_selector_it_was_added_with() {
    let lab = lab_with_content();
    let written = [
        "./src/util",
        "docs/guide.md#From source",
        "src/lib.rs::Foo::new",
    ];
    for w in written {
        let o = lab.anchor(&["--impl", w]);
        assert!(o.status.success(), "{}", text(&o));
    }
    assert_eq!(lab.requirement().anchors.implementation.len(), 3);
    for w in written {
        let o = lab.anchor(&["--remove", w]);
        assert!(o.status.success(), "{w}: {}", text(&o));
    }
    assert_eq!(lab.requirement().anchors.implementation.len(), 0);
}

#[test]
fn a_file_is_hashed_as_gits_blob_and_a_directory_as_gits_tree() {
    let lab = lab_with_content();
    fs_exec(&lab, "src/util/run.sh");
    lab.commit();
    let repo = lab.fx.repo();
    let config = Config::load(&repo, &lab.fx.spec_dir()).unwrap();
    let res = resolver(&repo, &config).unwrap();
    let file = res.select(&Target::parse("src/lib.rs").unwrap()).unwrap();
    assert_eq!(
        file.id.hex(),
        git(&lab.root(), &["hash-object", "src/lib.rs"])
    );
    for dir in ["src/util", "src", "docs"] {
        let tree = res
            .select(&Target::parse(&format!("{dir}/")).unwrap())
            .unwrap();
        assert_eq!(
            tree.id.hex(),
            git(&lab.root(), &["rev-parse", &format!("HEAD:{dir}")]),
            "{dir}"
        );
    }
}

fn fs_exec(lab: &Lab, rel: &str) {
    lab.write(rel, "#!/bin/sh\necho hi\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let p = lab.root().join(rel);
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn unchanged_content_reports_no_drift() {
    let lab = lab_with_content();
    lab.anchor(&[
        "--impl",
        "src/lib.rs::pick",
        "--impl",
        "src/util/",
        "--impl",
        "docs/guide.md",
    ]);
    lab.write("src/other.rs", "pub fn other() {}\n");
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn changed_content_is_reported_as_drift_until_reviewed() {
    let lab = lab_with_content();
    let o = lab.anchor(&["--impl", "src/lib.rs::pick", "--impl", "src/util/"]);
    assert!(o.status.success(), "{}", text(&o));
    lab.write("src/lib.rs", &LIB.replace("None => 0,", "None => 7,"));
    lab.write("src/util/more.rs", "pub fn more() { more2() }\n");
    let drift = lab.with(&[Code::AnchorDrift]);
    assert_eq!(drift.len(), 2, "{drift:#?}");
    assert!(drift.iter().any(|d| d.message.contains("src/lib.rs::pick")));
    assert!(drift.iter().any(|d| d.message.contains("src/util/")));
    let o = lab.anchor(&["--review"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_drift_shows_the_diff_from_the_reviewed_content() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs:26-31", "--impl", "src/util/"]);
    lab.write("src/lib.rs", &LIB.replace("None => 0,", "None => 7,"));
    lab.write("src/util/more.rs", "pub fn more() { more2() }\n");
    let drift = lab.with(&[Code::AnchorDrift]);
    let help: Vec<&str> = drift.iter().filter_map(|d| d.help.as_deref()).collect();
    let lines = help
        .iter()
        .find(|h| h.contains("src/lib.rs:26-31"))
        .expect("range diff");
    assert!(lines.contains("-        None => 0,"), "{lines}");
    assert!(lines.contains("+        None => 7,"), "{lines}");
    let dir = help
        .iter()
        .find(|h| h.contains("src/util/more.rs"))
        .expect("dir diff");
    assert!(dir.contains("+pub fn more() { more2() }"), "{dir}");
}

#[test]
fn a_heading_section_ends_before_the_next_heading_of_its_level() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "docs/guide.md#install"]);
    // The subsection is part of the section; the next `##` is not.
    lab.write("docs/guide.md", &GUIDE.replace("Use it.", "Use it well."));
    assert_eq!(lab.content_diags(), vec![]);
    lab.write(
        "docs/guide.md",
        &GUIDE.replace("Build it.", "Build it twice."),
    );
    assert_eq!(codes(&lab.content_diags()), vec![Code::AnchorDrift]);
    let repo = lab.fx.repo();
    let res = resolver(&repo, &Config::load(&repo, &lab.root()).unwrap()).unwrap();
    let s = res
        .select(&Target::parse("docs/guide.md#install").unwrap())
        .unwrap();
    assert_eq!(s.lines, Some((5, 12)));
}

#[test]
fn a_range_found_once_elsewhere_is_moved_and_fix_records_the_new_place() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs:26-31"]);
    let moved = format!("// one\n// two\n{LIB}");
    lab.write("src/lib.rs", &moved);
    let d = lab.content_diags();
    assert_eq!(codes(&d), vec![Code::AnchorMoved], "{d:#?}");
    assert!(
        d[0].message.contains("src/lib.rs:28-33"),
        "{}",
        d[0].message
    );
    let o = lab.run(&["check", "--fix"]);
    assert!(
        text(&o).contains("moved to src/lib.rs:28-33"),
        "{}",
        text(&o)
    );
    assert_eq!(
        lab.requirement().anchors.implementation[0].as_str(),
        "src/lib.rs:28-33"
    );
    assert!(lab.record("src/lib.rs:28-33").is_some());
    assert!(lab.record("src/lib.rs:26-31").is_none());
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn fix_moves_the_anchors_of_one_spec_when_another_does_not_read() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs:26-31"]);
    lab.write("src/lib.rs", &format!("// one\n// two\n{LIB}"));
    // Found before the good spec, and does not read.
    lab.write("aaa/spec.json", "{ not json");
    let o = lab.run(&["check", "--fix"]);
    let out = text(&o);
    assert_ne!(o.status.code(), Some(0), "{out}");
    assert!(out.contains("moved to src/lib.rs:28-33"), "{out}");
    assert!(out.contains("no anchor fixed in aaa"), "{out}");
    assert_eq!(
        lab.requirement().anchors.implementation[0].as_str(),
        "src/lib.rs:28-33"
    );
}

#[test]
fn a_block_found_at_two_places_is_drift_not_a_guess() {
    let lab = lab_with_content();
    lab.write("src/twice.rs", "a\nb\nc\n");
    lab.anchor(&["--impl", "src/twice.rs:1-2"]);
    lab.write("src/twice.rs", "x\na\nb\na\nb\n");
    let d = lab.content_diags();
    assert_eq!(codes(&d), vec![Code::AnchorDrift]);
    assert!(d[0].help.as_deref().unwrap().contains("found at 2 places"));
}

#[test]
fn a_symbol_moved_into_another_block_and_a_renamed_file_are_moved() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs::pick", "--impl", "src/util/more.rs"]);
    let wrapped = LIB
        .replace("pub fn pick", "pub mod picks {\npub fn pick")
        .replace(
            "        None => 0,\n    }\n}\n",
            "        None => 0,\n    }\n}\n}\n",
        );
    lab.write("src/lib.rs", &wrapped);
    git(
        &lab.root(),
        &["mv", "src/util/more.rs", "src/util/extra.rs"],
    );
    let d = lab.content_diags();
    let moved: Vec<&str> = d
        .iter()
        .filter(|d| d.code == Code::AnchorMoved)
        .map(|d| d.message.as_str())
        .collect();
    assert_eq!(moved.len(), 2, "{d:#?}");
    assert!(moved.iter().any(|m| m.contains("src/lib.rs::picks::pick")));
    assert!(moved.iter().any(|m| m.contains("src/util/extra.rs")));
}

#[test]
fn an_anchor_whose_content_is_gone_is_lost() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs::pick"]);
    lab.write("src/lib.rs", "pub fn other() {}\n");
    assert_eq!(codes(&lab.content_diags()), vec![Code::AnchorLost]);
}

#[test]
fn check_against_a_base_reports_an_anchor_lost_since_the_base() {
    let lab = lab_with_content();
    let o = lab.anchor(&["--impl", "src/lib.rs::pick"]);
    assert!(o.status.success(), "{}", text(&o));
    lab.commit();
    // Nothing changed since the base: nothing is new, views included.
    let o = lab.run(&["check", "--base", "HEAD"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    // The anchored function is gone in the next commit: the lost anchor is new against the
    // base, whose content still held it.
    lab.write("src/lib.rs", "pub fn other() {}\n");
    lab.commit();
    let o = lab.run(&["check", "--base", "HEAD~1"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("C003"), "{}", text(&o));
}

#[test]
fn an_ungoverned_file_in_a_governed_directory_is_a_warning() {
    let lab = lab_with_content();
    lab.write(
        "spottor.toml",
        "[govern]\ndirs = [\"src\"]\nexclude = { \"src/util/more.rs\" = \"Generated.\" }\n",
    );
    lab.anchor(&["--impl", "src/lib.rs"]);
    let d = lab.with(&[Code::UngovernedFile]);
    let files: Vec<String> = d.iter().map(|d| d.subject.to_string()).collect();
    assert_eq!(files, ["src/util/mod.rs"]);
    lab.anchor(&["--impl", "src/util/"]);
    assert_eq!(lab.with(&[Code::UngovernedFile]), vec![]);
}

#[test]
fn a_governed_directory_named_from_the_root_with_a_dot_governs_its_files() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs"]);
    lab.write("spottor.toml", "[govern]\ndirs = [\"./src/\"]\n");
    let files = |lab: &Lab| -> Vec<String> {
        lab.with(&[Code::UngovernedFile])
            .iter()
            .map(|d| d.subject.to_string())
            .collect()
    };
    assert_eq!(files(&lab), ["src/util/mod.rs", "src/util/more.rs"]);
    lab.write("spottor.toml", "[govern]\ndirs = [\".\"]\n");
    let all = files(&lab);
    assert!(all.contains(&"docs/guide.md".to_owned()), "{all:?}");
    assert!(all.contains(&"src/util/mod.rs".to_owned()), "{all:?}");
}

#[test]
fn an_exclusion_without_a_reason_is_an_error() {
    let lab = lab_with_content();
    lab.write(
        "spottor.toml",
        "[govern]\ndirs = [\"src\"]\nexclude = { \"src/util\" = \" \" }\n",
    );
    assert_eq!(
        codes(&lab.with(&[Code::BadContentConfig])),
        vec![Code::BadContentConfig]
    );
}

#[test]
fn a_spec_id_in_a_content_file_is_an_error() {
    let lab = lab_with_content();
    lab.write("spottor.toml", "[govern]\ndirs = [\"src\", \"docs\"]\nids_allowed = { \"docs\" = \"The guide cites ids.\" }\n");
    lab.write(
        "src/util/more.rs",
        "// Implements ZZ-R001.\npub fn more() {}\n// Not ZZ-R009.\n",
    );
    lab.write("docs/guide.md", "See ZZ-R001.\n");
    let d = lab.with(&[Code::SpecIdInContent]);
    assert_eq!(d.len(), 1, "{d:#?}");
    assert!(
        d[0].message
            .contains("src/util/more.rs holds the spec id ZZ-R001 (first on line 1)")
    );
}

#[test]
fn a_content_file_that_does_not_read_is_reported_and_the_rest_still_scanned() {
    let lab = lab_with_content();
    lab.write(
        "spottor.toml",
        "[govern]\ndirs = [\"src\"]\nexclude = { \"src/util\" = \"Helpers.\" }\n",
    );
    lab.anchor(&["--impl", "src/lib.rs"]);
    lab.write("src/util/z.rs", "// Implements ZZ-R001.\n");
    // Without git the walk lists a socket as a file; reading a socket fails, even as root.
    fs::remove_dir_all(lab.root().join(".git")).unwrap();
    let _sock = std::os::unix::net::UnixListener::bind(lab.root().join("src/util/sock")).unwrap();
    let d = lab.content_diags();
    let unreadable: Vec<String> = d
        .iter()
        .filter(|d| d.code == Code::ContentUnreadable)
        .map(|d| d.subject.to_string())
        .collect();
    assert_eq!(unreadable, ["src/util/sock"], "{d:#?}");
    assert!(
        d.iter()
            .any(|d| d.code == Code::SpecIdInContent && d.subject.to_string() == "src/util/z.rs"),
        "{d:#?}"
    );
}

#[test]
fn which_lists_the_items_that_govern_a_file_or_a_line() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs::pick", "--impl", "src/util/"]);
    let out = lab.ok(&["which", "src/lib.rs:27"]);
    assert!(
        out.contains("ZZ-R001  implements  src/lib.rs::pick (lines 26-31)"),
        "{out}"
    );
    let out = lab.ok(&["which", "src/util/more.rs"]);
    assert!(out.contains("src/util/more.rs is governed by"), "{out}");
    let out = lab.ok(&["which", "src/lib.rs:3"]);
    assert!(!out.contains("is governed by"), "{out}");
}

#[test]
fn which_lists_the_items_beside_a_file_none_governs() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/util/more.rs"]);
    let out = lab.ok(&["which", "src/util/mod.rs"]);
    assert!(
        out.contains("no item governs src/util/mod.rs; the items that govern files in src/util/"),
        "{out}"
    );
    assert!(out.contains("ZZ-R001"), "{out}");
}

#[test]
fn check_reports_the_share_of_built_requirements() {
    let lab = lab_with_content();
    let out = text(&lab.run(&["check"]));
    assert!(
        out.contains("0 of 1 active requirements built (0%), 1 planned"),
        "{out}"
    );
    lab.anchor(&["--impl", "src/lib.rs"]);
    let out = text(&lab.run(&["check"]));
    assert!(
        out.contains("1 of 1 active requirements built (100%), 0 planned"),
        "{out}"
    );
    // In JSON, the share is one object of its own.
    let o = lab.run(&["--format", "json", "check"]);
    let out = String::from_utf8_lossy(&o.stdout);
    let share: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|v| v.get("built").is_some())
        .collect();
    assert_eq!(share.len(), 1, "{out}");
    assert_eq!(share[0]["built"], 1);
    assert_eq!(share[0]["active"], 1);
    assert_eq!(share[0]["planned"], 0);
}

#[test]
fn a_type_may_implement_and_enforce_by_construction_but_holds_each_role_once() {
    let lab = lab_with_content();
    let o = lab.anchor(&[
        "--impl",
        "src/lib.rs::Foo",
        "--enforcer",
        "construction:src/lib.rs::Foo",
    ]);
    assert!(o.status.success(), "{}", text(&o));
    let req = lab.requirement();
    assert_eq!(req.anchors.implementation.len(), 1);
    assert_eq!(req.anchors.enforcer[0].class, EnforcerClass::Construction);
    let o = lab.anchor(&["--impl", "src/lib.rs::Foo"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("already anchored"), "{}", text(&o));
}

#[test]
fn a_weaker_enforcer_without_a_reason_is_an_error() {
    let lab = lab_with_content();
    let o = lab.anchor(&["--enforcer", "test:src/lib.rs::tests::grows"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("--why"), "{}", text(&o));
    let mut fx_req = lab.requirement();
    fx_req.enforcers = vec![Enforcer::Inspection {
        why_not_stronger: String::new(),
    }];
    let mut fx = lab.fx.loaded().spec;
    fx.requirements.insert(lab.req.clone(), fx_req);
    let mut lab = lab;
    lab.fx.spec = fx;
    lab.fx.save();
    assert_eq!(
        codes(&lab.with(&[Code::EnforcerWithoutReason])),
        vec![Code::EnforcerWithoutReason]
    );
}

#[test]
fn a_weaker_enforcer_may_name_a_shared_reason_the_spec_holds() {
    let mut lab = lab_with_content();
    let mut fx_req = lab.requirement();
    fx_req.enforcers = vec![Enforcer::Test {
        why_not_stronger: "@runs".into(),
    }];
    let mut fx = lab.fx.loaded().spec;
    fx.requirements.insert(lab.req.clone(), fx_req);
    lab.fx.spec = fx;
    lab.fx.save();
    // The spec holds no reason `runs`, so the enforcer gives none.
    let found = lab.with(&[Code::EnforcerWithoutReason]);
    assert_eq!(codes(&found), vec![Code::EnforcerWithoutReason]);
    assert!(found[0].message.contains("`@runs`"), "{}", found[0].message);
    let mut fx = lab.fx.loaded().spec;
    fx.file.reasons.insert(
        ReasonKey::parse("runs").unwrap(),
        "It shows only when it runs.".into(),
    );
    lab.fx.spec = fx;
    lab.fx.save();
    assert!(lab.with(&[Code::EnforcerWithoutReason]).is_empty());
}

#[test]
fn amend_rewords_an_enforcers_reason_and_adds_the_shared_reason_it_names() {
    let mut lab = lab_with_content();
    let mut fx_req = lab.requirement();
    fx_req.enforcers = vec![Enforcer::Test {
        why_not_stronger: "It shows only when it runs.".into(),
    }];
    let mut fx = lab.fx.loaded().spec;
    fx.requirements.insert(lab.req.clone(), fx_req);
    lab.fx.spec = fx;
    lab.fx.save();
    let id = lab.req.to_string();
    let before = lab.requirement().revision();
    // A key the spec does not hold leaves the enforcer without a reason: the write is refused.
    let o = lab.run(&["amend", "item", &id, "--why", "test:@runs"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("--shared"), "{}", text(&o));
    // A class the requirement does not list, construction, and a bare --shared are refused too.
    for args in [
        &["--why", "inspection:A person reads it."][..],
        &["--why", "construction:@runs"],
        &["--why", "test:Written out.", "--shared", "It shows."],
    ] {
        let mut all = vec!["amend", "item", id.as_str()];
        all.extend_from_slice(args);
        let o = lab.run(&all);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o));
    }
    lab.ok(&[
        "amend",
        "item",
        &id,
        "--why",
        "test:@runs",
        "--shared",
        "It shows only when it runs.",
        "--wording-only",
    ]);
    let loaded = lab.fx.loaded().spec;
    assert_eq!(
        loaded
            .file
            .reasons
            .get(&ReasonKey::parse("runs").unwrap())
            .map(String::as_str),
        Some("It shows only when it runs.")
    );
    let req = lab.requirement();
    assert!(
        matches!(&req.enforcers[..], [Enforcer::Test { why_not_stronger }] if why_not_stronger == "@runs")
    );
    assert_ne!(req.revision(), before);
    assert!(lab.with(&[Code::EnforcerWithoutReason]).is_empty());
    // The shared reason is written once; another text for the same key is refused.
    let o = lab.run(&[
        "amend",
        "item",
        &id,
        "--why",
        "test:@runs",
        "--shared",
        "Other.",
    ]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    lab.ok(&[
        "amend",
        "item",
        &id,
        "--why",
        "test:@runs",
        "--shared",
        "It shows only when it runs.",
    ]);
}

#[test]
fn an_enforcer_anchor_of_a_class_the_requirement_does_not_list_is_an_error() {
    let lab = lab_with_content();
    let o = lab.anchor(&[
        "--enforcer",
        "test:src/lib.rs::tests::grows",
        "--why",
        "It reads the counter at run time.",
    ]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(lab.with(&[Code::EnforcerWithoutReason]).is_empty());
    // The requirement lists only construction, so the test anchor gives no reason.
    let mut fx_req = lab.requirement();
    fx_req.enforcers = vec![Enforcer::Construction];
    let mut fx = lab.fx.loaded().spec;
    fx.requirements.insert(lab.req.clone(), fx_req);
    let mut lab = lab;
    lab.fx.spec = fx;
    lab.fx.save();
    assert_eq!(
        codes(&lab.with(&[Code::EnforcerWithoutReason])),
        vec![Code::EnforcerWithoutReason]
    );
}

#[test]
fn an_active_requirement_neither_built_nor_deferred_is_a_warning() {
    let mut lab = lab_with_content();
    assert_eq!(
        codes(&lab.with(&[Code::RequirementNotBuilt])),
        vec![Code::RequirementNotBuilt]
    );
    let mut spec = lab.fx.loaded().spec;
    spec.requirements
        .get_mut(&lab.req)
        .unwrap()
        .core
        .deferrals
        .push(Deferral {
            act: Act::Build,
            until: Point::Date(jiff::civil::date(2027, 1, 25)),
            reason: "The parser comes first.".parse().unwrap(),
        });
    lab.fx.spec = spec;
    lab.fx.save();
    assert_eq!(lab.with(&[Code::RequirementNotBuilt]), vec![]);
}

#[test]
fn building_a_requirement_in_full_clears_the_build_deferral_that_came_back() {
    let mut lab = lab_with_content();
    let mut spec = lab.fx.loaded().spec;
    let back = || Deferral {
        act: Act::Build,
        until: Point::Date(jiff::civil::date(2026, 11, 20)),
        reason: "The parser comes first.".parse().unwrap(),
    };
    spec.requirements
        .get_mut(&lab.req)
        .unwrap()
        .core
        .deferrals
        .push(back());
    let area = lab.req.area().clone();
    spec.areas
        .get_mut(&area)
        .unwrap()
        .area
        .deferrals
        .push(back());
    lab.fx.spec = spec;
    lab.fx.save();
    // Built in part, the build is not done.
    lab.ok(&[
        "anchor",
        &lab.req.to_string(),
        "--impl",
        "src/lib.rs",
        "--unbuilt",
        "The rest.",
    ]);
    assert_eq!(lab.requirement().core.deferrals.len(), 1);
    lab.ok(&["anchor", &lab.req.to_string(), "--built"]);
    assert_eq!(lab.requirement().core.deferrals, vec![]);
    // The area's only requirement is built, so the area's build is done as well.
    assert_eq!(lab.fx.loaded().spec.areas[&area].area.deferrals, vec![]);
}

#[test]
fn content_that_existed_before_the_item_can_be_anchored() {
    let lab = Lab::new();
    lab.write("src/lib.rs", LIB);
    // The content is committed first, alone; the requirement comes in a later commit.
    git(&lab.root(), &["add", "src"]);
    git(&lab.root(), &["commit", "-q", "-m", "content"]);
    lab.commit();
    let o = lab.anchor(&["--impl", "src/lib.rs::<Foo as fmt::Display>::fmt"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
    assert_eq!(split_lines(b"a\nb").len(), 2);
}

#[test]
fn anchoring_an_implementation_records_the_code_mode() {
    let lab = lab_with_content();
    let o = lab.anchor(&["--impl", "src/util/more.rs", "--code-mode", "facts_only"]);
    assert!(o.status.success(), "{}", text(&o));
    let mode = |sel: &str| lab.record(sel).expect("record").mode;
    assert_eq!(
        mode("src/util/more.rs"),
        "facts_only".parse::<Mode>().unwrap()
    );
    let o = lab.anchor(&["--code-mode", "unknown:written before spottor"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(
        mode("src/util/more.rs"),
        Mode::Unknown("written before spottor".into())
    );
}

#[test]
fn code_that_two_requirements_anchor_has_one_record() {
    let mut lab = lab_with_content();
    let other = lab.another(2);
    lab.ok(&["anchor", &lab.req.to_string(), "--impl", "src/util/more.rs"]);
    lab.ok(&["anchor", &other.to_string(), "--impl", "src/util/more.rs"]);
    let code: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(lab.fx.spec_dir().join("code.json")).unwrap())
            .unwrap();
    assert_eq!(code.as_object().unwrap().len(), 1, "{code}");
    assert!(code["src/util/more.rs"]["hash"].is_string(), "{code}");
    // The requirements name the code by its selector alone.
    assert_eq!(
        lab.requirement().anchors.implementation[0].as_str(),
        "src/util/more.rs"
    );
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn linking_code_that_has_a_record_keeps_its_mode() {
    let mut lab = lab_with_content();
    let other = lab.another(2);
    let o = lab.anchor(&["--impl", "src/util/more.rs", "--code-mode", "facts_only"]);
    assert!(o.status.success(), "{}", text(&o));
    // The bug of 2026-11-26: anchoring without a mode overwrote the mode of the code.
    let o = lab.anchor_of(&other, &["--impl", "src/util/more.rs"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        text(&o).contains("keeps its mode facts_only"),
        "{}",
        text(&o)
    );
    assert_eq!(
        lab.record("src/util/more.rs").unwrap().mode,
        "facts_only".parse::<Mode>().unwrap()
    );
    // Declared, it changes, for every requirement that names the code.
    let o = lab.anchor_of(&other, &["--code-mode", "autonomous"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(
        lab.record("src/util/more.rs").unwrap().mode,
        Mode::Autonomous
    );
}

#[test]
fn a_record_is_dropped_once_no_requirement_names_it() {
    let mut lab = lab_with_content();
    let other = lab.another(2);
    lab.anchor(&["--impl", "src/util/more.rs"]);
    lab.anchor_of(&other, &["--impl", "src/util/more.rs"]);
    lab.ok(&["anchor", &other.to_string(), "--remove", "src/util/more.rs"]);
    assert!(lab.record("src/util/more.rs").is_some());
    let out = lab.ok(&[
        "anchor",
        &lab.req.to_string(),
        "--remove",
        "src/util/more.rs",
    ]);
    assert!(
        out.contains("dropped the record of src/util/more.rs"),
        "{out}"
    );
    assert!(lab.record("src/util/more.rs").is_none());
}

#[test]
fn code_with_no_record_is_an_error() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/util/more.rs"]);
    lab.fx.write_raw("code.json", "{}\n");
    let found = lab.with(&[Code::CodeRecordMissing]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("src/util/more.rs"), "{found:?}");
    assert_eq!(Code::CodeRecordMissing.default_level(), Level::Deny);
}

#[test]
fn a_record_no_requirement_names_is_an_error() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/util/more.rs"]);
    let path = lab.fx.spec_dir().join("code.json");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace("src/util/more.rs", "src/util/mod.rs")).unwrap();
    let found = lab.with(&[Code::CodeRecordOrphan]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("src/util/mod.rs"), "{found:?}");
    assert_eq!(Code::CodeRecordOrphan.default_level(), Level::Deny);
}

/// Replace `from` with `to` in every spec file that holds it.
fn edit_spec(lab: &Lab, from: &str, to: &str) {
    fn walk(dir: &std::path::Path, from: &str, to: &str, n: &mut usize) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().is_some_and(|f| f == ".git") {
                continue;
            }
            if p.is_dir() {
                walk(&p, from, to, n);
            } else if p.extension().is_some_and(|x| x == "json") {
                let s = fs::read_to_string(&p).unwrap();
                if s.contains(from) {
                    fs::write(&p, s.replace(from, to)).unwrap();
                    *n += 1;
                }
            }
        }
    }
    let mut n = 0;
    walk(&lab.root(), from, to, &mut n);
    assert!(n > 0, "no spec file holds {from}");
}

#[test]
fn a_stored_selector_that_does_not_parse_is_an_error() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs:26-31"]);
    edit_spec(&lab, "\"src/lib.rs:26-31\"", "\"src/lib.rs:31-26\"");
    assert_eq!(codes(&lab.content_diags()), vec![Code::BadSelector]);
}

#[test]
fn a_content_configuration_that_does_not_read_is_an_error() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs"]);
    lab.write(
        "spottor.toml",
        "[parsers]\ntxt = 3\n\n[govern]\ndirs = \"src\"\n",
    );
    assert_eq!(
        codes(&lab.content_diags()),
        vec![Code::BadContentConfig, Code::BadContentConfig]
    );
}

#[test]
fn content_git_cannot_list_is_an_error_not_an_absence() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs"]);
    fs::write(lab.root().join(".git/index"), "not an index").unwrap();
    let d = lab.content_diags();
    assert!(codes(&d).contains(&Code::ContentUnreadable), "{d:#?}");
    assert!(!codes(&d).contains(&Code::AnchorLost), "{d:#?}");
}

#[test]
fn content_of_a_repository_git_fails_on_is_an_error_not_a_walk() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs"]);
    // git refuses every command in a repository whose configuration does not parse; the walk
    // would still read src/lib.rs unchanged and report nothing.
    fs::write(lab.root().join(".git/config"), "[core\n").unwrap();
    let d = lab.content_diags();
    assert!(codes(&d).contains(&Code::ContentUnreadable), "{d:#?}");
}

/// The files at any depth under `dir`.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                dirs.push(p);
            } else {
                files.push(p);
            }
        }
    }
    files
}

#[test]
fn an_unreadable_parse_cache_entry_is_built_again() {
    let lab = lab_with_content();
    lab.anchor(&["--impl", "src/lib.rs::pick"]);
    let entries: Vec<PathBuf> = files_under(&lab.root().join(".git"))
        .into_iter()
        .filter(|p| p.to_string_lossy().contains("cache/parse/"))
        .collect();
    assert!(!entries.is_empty(), "the anchor left a cache entry");
    for p in &entries {
        fs::write(p, "{ broken").unwrap();
    }
    assert_eq!(codes(&lab.content_diags()), vec![Code::ParseCacheProblem]);
    // The entry was written again: the next check reads it.
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_selector_typed_in_a_subdirectory_is_read_from_there() {
    let lab = lab_with_content();
    let id = lab.req.to_string();
    let o = lab.run_in(
        "src/util",
        &[
            "anchor",
            &id,
            "--impl",
            "../lib.rs::pick",
            "--impl",
            "./more.rs",
        ],
    );
    assert!(o.status.success(), "{}", text(&o));
    let sels: Vec<String> = lab
        .requirement()
        .anchors
        .implementation
        .iter()
        .map(|a| a.as_str().to_owned())
        .collect();
    assert_eq!(sels, ["src/lib.rs::pick", "src/util/more.rs"]);
    // Removing reads the path by its text alone, so content that is gone is still named.
    fs::remove_file(lab.root().join("src/util/more.rs")).unwrap();
    let o = lab.run_in("src/util", &["anchor", &id, "--remove", "more.rs"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.requirement().anchors.implementation.len(), 1);
    let o = lab.run_in("src", &["anchor", &id, "--impl", "../../x.rs"]);
    assert!(!o.status.success());
    assert!(
        text(&o).contains("leads outside the repository root"),
        "{}",
        text(&o)
    );
}

#[test]
fn a_requirement_built_in_part_is_a_warning_until_finished_or_deferred() {
    let lab = lab_with_content();
    let o = lab.anchor(&[
        "--impl",
        "src/lib.rs",
        "--unbuilt",
        "The lock is not taken yet.",
    ]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("not built yet: The lock is not taken yet."));
    assert_eq!(
        lab.requirement().anchors.unbuilt.as_deref(),
        Some("The lock is not taken yet.")
    );
    let found = lab.with(&[Code::RequirementPartlyBuilt, Code::RequirementNotBuilt]);
    assert_eq!(codes(&found), vec![Code::RequirementPartlyBuilt]);
    assert!(found[0].message.contains("The lock is not taken yet."));
    // A deferral of the build holds it back.
    let id = lab.req.to_string();
    lab.ok(&[
        "defer",
        &id,
        "--act",
        "build",
        "--until",
        "2099-01-01",
        "--reason",
        "The lock waits on the store.",
    ]);
    assert_eq!(lab.with(&[Code::RequirementPartlyBuilt]), vec![]);
    // Built in full, the note is gone.
    let o = lab.anchor(&["--built"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.requirement().anchors.unbuilt, None);
}

#[test]
fn the_note_of_what_is_not_built_stands_beside_an_implementation_anchor() {
    let lab = lab_with_content();
    let o = lab.anchor(&["--unbuilt", "All of it."]);
    assert!(!o.status.success());
    assert!(
        text(&o).contains("no implementation anchor"),
        "{}",
        text(&o)
    );
    let o = lab.anchor(&["--impl", "src/lib.rs", "--unbuilt", "  "]);
    assert!(!o.status.success());
    let o = lab.anchor(&["--built"]);
    assert!(!o.status.success());
    assert!(text(&o).contains("nothing to clear"), "{}", text(&o));
    lab.ok(&[
        "anchor",
        &lab.req.to_string(),
        "--impl",
        "src/lib.rs",
        "--unbuilt",
        "The rest.",
    ]);
    // Removing the last implementation anchor would leave the note on nothing.
    let o = lab.anchor(&["--remove", "src/lib.rs"]);
    assert!(!o.status.success());
    assert_eq!(lab.requirement().anchors.implementation.len(), 1);
    let o = lab.anchor(&["--remove", "src/lib.rs", "--built"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(lab.requirement().anchors.is_unset());
}

#[test]
fn the_share_counts_a_requirement_built_in_part_apart() {
    let lab = lab_with_content();
    lab.ok(&[
        "anchor",
        &lab.req.to_string(),
        "--impl",
        "src/lib.rs",
        "--unbuilt",
        "The rest.",
    ]);
    let out = text(&lab.run(&["check"]));
    assert!(
        out.contains("0 of 1 active requirements built (0%), 1 partly built, 0 planned"),
        "{out}"
    );
    let o = lab.run(&["--format", "json", "check"]);
    let out = String::from_utf8_lossy(&o.stdout);
    let share: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|v| v.get("built").is_some())
        .collect();
    assert_eq!(share[0]["partly_built"], 1, "{out}");
    assert_eq!(share[0]["planned"], 0, "{out}");
}

#[test]
fn show_and_the_views_say_what_is_not_built() {
    let lab = lab_with_content();
    let id = lab.req.to_string();
    let out = lab.ok(&["show", &id]);
    assert!(out.contains("Built: no, planned"), "{out}");
    lab.ok(&[
        "anchor",
        &id,
        "--impl",
        "src/lib.rs",
        "--unbuilt",
        "The rest.",
    ]);
    let out = lab.ok(&["show", &id]);
    assert!(
        out.contains("Built: in part; not built yet: The rest."),
        "{out}"
    );
    let json: serde_json::Value =
        serde_json::from_str(&lab.ok(&["--format", "json", "show", &id])).unwrap();
    assert_eq!(json["build"]["state"], "partly", "{json}");
    assert_eq!(json["build"]["unbuilt"], "The rest.", "{json}");
    lab.ok(&["render"]);
    let views = lab.fx.spec_dir().join("views");
    let trace = fs::read_to_string(views.join("trace.md")).unwrap();
    assert!(trace.contains("not built yet: The rest."), "{trace}");
    lab.ok(&["anchor", &id, "--built"]);
    let out = lab.ok(&["show", &id]);
    assert!(out.contains("Built: yes"), "{out}");
}

#[test]
fn a_guard_holds_enforcer_anchors_that_check_reads_as_a_requirements() {
    let mut lab = lab_with_content();
    // A spec written before guards held anchors.
    lab.fx.spec.file.format.version = "0.1.0".parse().unwrap();
    let ng = lab.non_goal(1);
    let guard = format!("{ng}/g1");
    lab.anchor(&["--impl", "src/lib.rs::pick"]);
    // A write that 0.1.0 can hold keeps the version.
    assert!(lab.fx.read("spec.json").contains("\"version\": \"0.1.0\""));
    let out = lab.ok(&[
        "anchor",
        &guard,
        "--enforcer",
        "test:src/lib.rs::tests::grows",
    ]);
    assert!(
        out.contains(&format!(
            "{guard}: enforced (test) by src/lib.rs::tests::grows"
        )),
        "{out}"
    );
    let g = &lab.non_goal_of(&ng).guards[0];
    assert_eq!(g.enforcer.len(), 1);
    assert_eq!(g.enforcer[0].class, EnforcerClass::Test);
    assert!(lab.record("src/lib.rs::tests::grows").is_some());
    // The record is named, by the guard; nothing else is wrong.
    assert_eq!(lab.content_diags(), vec![]);
    // A guard with an anchor needs format 0.2.0, which the write recorded.
    let spec_json = lab.fx.read("spec.json");
    assert!(spec_json.contains("\"version\": \"0.2.0\""), "{spec_json}");

    // Its anchor drifts, and is reported against the guard.
    lab.write(
        "src/lib.rs",
        &LIB.replace(
            "assert_eq!(f.size, 1);",
            "assert_eq!(f.size, 1);\n        f.grow();",
        ),
    );
    let d = lab.with(&[Code::AnchorDrift]);
    assert_eq!(d.len(), 1, "{d:#?}");
    assert!(
        d[0].message.starts_with(&format!("{guard}: ")),
        "{}",
        d[0].message
    );
    lab.ok(&["anchor", &guard, "--review"]);
    assert_eq!(lab.with(&[Code::AnchorDrift]), vec![]);

    // `which` names the guard among what governs the file.
    let out = lab.ok(&["which", "src/lib.rs"]);
    assert!(out.contains(&guard), "{out}");

    // Removing its last anchor drops the record and writes the guard as a sentence again.
    let out = lab.ok(&["anchor", &guard, "--remove", "src/lib.rs::tests::grows"]);
    assert!(
        out.contains("dropped the record of src/lib.rs::tests::grows"),
        "{out}"
    );
    let file = lab.fx.read(&format!("non-goals/{:03}.json", 1));
    assert!(
        file.contains("\"guards\": [\n    \"A builder adds a server.\"\n  ]"),
        "{file}"
    );
}

#[test]
fn a_guard_takes_only_what_enforces_it() {
    let mut lab = lab_with_content();
    let ng = lab.non_goal(1);
    let guard = format!("{ng}/g1");
    for args in [
        vec!["--impl", "src/lib.rs::pick"],
        vec!["--enforcer", "test:src/lib.rs::tests::grows", "--why", "w"],
        vec!["--unbuilt", "all of it"],
    ] {
        let mut all = vec!["anchor", guard.as_str()];
        all.extend(args);
        let o = lab.run(&all);
        assert_eq!(o.status.code(), Some(2), "{all:?}: {}", text(&o));
        assert!(text(&o).contains("for a requirement"), "{}", text(&o));
    }
    let o = lab.run(&[
        "anchor",
        &format!("{ng}/g2"),
        "--enforcer",
        "test:src/lib.rs::tests::grows",
    ]);
    assert!(!o.status.success());
    assert!(text(&o).contains("has 1 guards"), "{}", text(&o));
    let o = lab.run(&[
        "anchor",
        &ng.to_string(),
        "--enforcer",
        "test:src/lib.rs::tests::grows",
    ]);
    assert!(!o.status.success());
    assert!(
        text(&o).contains("only a requirement, or a guard"),
        "{}",
        text(&o)
    );
}

#[test]
fn check_fix_moves_a_guards_anchor() {
    let mut lab = lab_with_content();
    let ng = lab.non_goal(1);
    let guard = format!("{ng}/g1");
    lab.anchor(&["--impl", "src/lib.rs::pick"]);
    lab.ok(&["anchor", &guard, "--enforcer", "analysis:src/util/more.rs"]);
    lab.commit();
    git(
        &lab.root(),
        &["mv", "src/util/more.rs", "src/util/moved.rs"],
    );
    lab.commit();
    let out = lab.ok(&["check", "--fix"]);
    assert!(
        out.contains(&format!(
            "{guard}: the anchor src/util/more.rs moved to src/util/moved.rs"
        )),
        "{out}"
    );
    let g = &lab.non_goal_of(&ng).guards[0];
    assert_eq!(g.enforcer[0].selector.as_str(), "src/util/moved.rs");
}

#[test]
fn show_and_the_views_list_each_guard_with_its_enforcers() {
    let mut lab = lab_with_content();
    let ng = lab.non_goal(1);
    let guard = format!("{ng}/g1");
    let out = lab.ok(&["show", &ng.to_string()]);
    assert!(
        out.contains(&format!(
            "Guards:\n  {guard} A builder adds a server.\n    enforced by nothing anchored"
        )),
        "{out}"
    );
    lab.ok(&["render"]);
    let views = lab.fx.spec_dir().join("views");
    let needs = fs::read_to_string(views.join("needs.md")).unwrap();
    assert!(
        needs.contains(&format!("- **{guard}:** A builder adds a server.\n")),
        "{needs}"
    );
    lab.ok(&[
        "anchor",
        &guard,
        "--enforcer",
        "test:src/lib.rs::tests::grows",
    ]);
    let out = lab.ok(&["show", &ng.to_string()]);
    assert!(
        out.contains(&format!(
            "  {guard} A builder adds a server.\n    enforced by test: src/lib.rs::tests::grows"
        )),
        "{out}"
    );
    let json: serde_json::Value =
        serde_json::from_str(&lab.ok(&["--format", "json", "show", &ng.to_string()])).unwrap();
    assert_eq!(json["guards"][0]["id"], guard.as_str(), "{json}");
    assert_eq!(
        json["guards"][0]["enforcers"][0], "test: src/lib.rs::tests::grows",
        "{json}"
    );
    lab.ok(&["render"]);
    let needs = fs::read_to_string(views.join("needs.md")).unwrap();
    assert!(
        needs.contains(&format!(
            "- **{guard}:** A builder adds a server. Enforced by: test: "
        )),
        "{needs}"
    );
}
