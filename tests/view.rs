//! The markdown views, `render`, the check that keeps committed views in step, and `show`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test helpers fail loudly

mod fixtures;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use fixtures::{Fixture, code, mode, n, today};
use spottor::model::dictionary::{Term, TermKind, TermStatus};
use spottor::model::history::Mode;
use spottor::model::id::{AreaId, ItemId};
use spottor::model::kinds::{
    CodeRecord, ContentHash, Enforcer, EnforcerAnchor, EnforcerClass, Selector,
};
use spottor::model::lifecycle::Lifecycle;
use spottor::model::link::{ParentId, TermName};
use spottor::model::setup::ReasonKey;
use spottor::model::spec::{Fate, Tombstone};
use spottor::view::Views;

fn spottor(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .args(["--author", "tester"])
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

/// A spec with two areas, a group, a need, requirements and a decision.
fn sample() -> Fixture {
    let mut f = Fixture::new();
    f.area("CORE", &[]).area("AUX", &["CORE"]);
    let g = f.group(1);
    let need = f.need(1, &[g]);
    let r1 = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.requirement("AUX", 1, ParentId::Requirement(r1.clone()), &[]);
    let d = f.decision("CORE", 1);
    f.cite(&r1, &d);
    f
}

fn views(f: &Fixture) -> BTreeMap<PathBuf, String> {
    Views::of(&f.spec)
        .files()
        .iter()
        .map(|(p, b)| (p.clone(), String::from_utf8(b.clone()).unwrap()))
        .collect()
}

fn view(f: &Fixture, rel: &str) -> String {
    views(f)
        .remove(Path::new(rel))
        .unwrap_or_else(|| panic!("no view {rel}"))
}

#[test]
fn a_page_is_written_for_each_area() {
    let f = sample();
    let core = view(&f, "views/areas/CORE.md");
    let aux = view(&f, "views/areas/AUX.md");
    assert!(core.starts_with("# CORE: core\n"), "{core}");
    assert!(core.contains("CORE-R001 requirement 1"), "{core}");
    assert!(core.contains("CORE-D001 decision 1"), "{core}");
    assert!(aux.contains("AUX-R001 requirement 1"), "{aux}");
    assert!(!aux.contains("<a id=\"core-r001\">"), "{aux}");
}

#[test]
fn the_index_counts_each_kind_by_state() {
    let mut f = sample();
    let id = AreaId::new(code("CORE"), n(1));
    f.spec.requirements.get_mut(&id).unwrap().core.status = Lifecycle::Active { since: today() };
    let index = view(&f, "views/index.md");
    assert!(
        index.contains("| requirement | 1 | 1 | 0 | 0 | 2 |"),
        "{index}"
    );
    assert!(index.contains("| need | 1 | 0 | 0 | 0 | 1 |"), "{index}");
    assert!(
        index.contains("| decision | 1 | 0 | 0 | 0 | 1 |"),
        "{index}"
    );
}

#[test]
fn the_index_lists_what_comes_back_and_on_behalf_decisions_least_sure_first() {
    let mut f = sample();
    f.decision("CORE", 2);
    for (i, grade) in [(1, "high@2027-03-01"), (2, "low@2027-02-01")] {
        let id = AreaId::new(code("CORE"), n(i));
        f.spec.decisions.get_mut(&id).unwrap().on_behalf = Some(spottor::model::kinds::OnBehalf {
            of: "nikessel".into(),
            grade: grade.parse().unwrap(),
            why: "As they ruled before.".into(),
        });
    }
    let index = view(&f, "views/index.md");
    let low = index.find("CORE-D002").unwrap();
    let high = index.find("CORE-D001").unwrap();
    assert!(low < high, "the least sure decision comes first:\n{index}");
    let feb = index.find("| 2027-02-01 |").unwrap();
    let mar = index.find("| 2027-03-01 |").unwrap();
    assert!(feb < mar, "earliest first:\n{index}");
}

/// Each place an id of the spec appears in a view, it is followed by its item's title.
#[test]
fn each_id_in_a_view_is_shown_with_its_title() {
    let f = sample();
    let titles: Vec<(String, String)> = f
        .spec
        .items()
        .map(|(id, item)| (id.to_string(), item.core().title.clone()))
        .collect();
    let mut seen = 0;
    for (path, page) in views(&f) {
        for (id, title) in &titles {
            for (at, _) in page.match_indices(id.as_str()) {
                let rest = &page[at + id.len()..];
                // Skip the link target `](…)` written after a linked id.
                let rest = match rest.strip_prefix("](") {
                    Some(r) => &r[r.find(')').unwrap() + 1..],
                    None => rest,
                };
                assert!(
                    rest.starts_with(&format!(" {title}")),
                    "{id} in {} is not followed by its title: {:?}",
                    path.display(),
                    &rest[..rest.len().min(40)]
                );
                seen += 1;
            }
        }
    }
    assert!(seen > 10, "the views show ids ({seen} seen)");
}

#[test]
fn the_same_spec_gives_the_same_views() {
    let f = sample();
    f.save();
    let a = Views::of(&f.loaded().spec);
    let b = Views::of(&f.loaded().spec);
    assert_eq!(a, b);
    // Through the binary, on two different dates: the views do not depend on the date.
    let o = spottor(&f.root(), &["render", "--date", "2026-11-25"]);
    assert!(o.status.success(), "{}", text(&o));
    let first: BTreeMap<_, _> = spottor::view::committed(&f.spec_dir()).unwrap().unwrap();
    let o = spottor(&f.root(), &["render", "--check", "--date", "2031-01-01"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let again = spottor::view::committed(&f.spec_dir()).unwrap().unwrap();
    assert_eq!(first, again);
}

#[test]
fn the_dictionary_view_lists_the_terms_of_the_spec_and_of_each_area() {
    let mut f = sample();
    let term = |def: &str| Term {
        kind: TermKind::Noun { plural: None },
        definition: def.into(),
        status: TermStatus::Approved,
    };
    f.spec.dictionary.insert(
        TermName("backstop".into()),
        term("A date an event fires by itself."),
    );
    f.spec
        .areas
        .get_mut(&code("CORE"))
        .unwrap()
        .dictionary
        .insert(
            TermName("anchor".into()),
            term("A pointer from an item to content."),
        );
    let dict = view(&f, "views/dictionary.md");
    assert!(
        dict.contains("`backstop` | noun | A date an event fires by itself."),
        "{dict}"
    );
    assert!(
        dict.contains("## Terms of [CORE](areas/CORE.md) core"),
        "{dict}"
    );
    assert!(
        dict.contains("`anchor` | noun | A pointer from an item to content."),
        "{dict}"
    );
}

#[test]
fn an_enforcer_naming_a_shared_reason_shows_its_text() {
    let mut f = sample();
    let id = AreaId::new(code("CORE"), n(1));
    f.spec.file.reasons.insert(
        ReasonKey("runs".into()),
        "It shows only when it runs.".into(),
    );
    f.spec.requirements.get_mut(&id).unwrap().enforcers = vec![Enforcer::Test {
        why_not_stronger: "@runs".into(),
    }];
    let page = view(&f, "views/areas/CORE.md");
    assert!(
        page.contains("**Enforced by:** test (It shows only when it runs.)"),
        "{page}"
    );
}

#[test]
fn the_trace_table_lists_each_requirement_with_its_anchors() {
    let mut f = sample();
    let id = AreaId::new(code("CORE"), n(1));
    for (s, mode) in [
        ("src/model/checks.rs", Mode::Autonomous),
        ("tests/model.rs::a_cycle", mode("facts_only")),
    ] {
        let record = CodeRecord {
            hash: ContentHash::parse("0123456789ab").unwrap(),
            mode,
        };
        f.spec.code.insert(Selector(s.into()), record);
    }
    let r = f.spec.requirements.get_mut(&id).unwrap();
    r.anchors
        .implementation
        .push(Selector("src/model/checks.rs".into()));
    r.anchors.enforcer.push(EnforcerAnchor {
        class: EnforcerClass::Test,
        selector: Selector("tests/model.rs::a_cycle".into()),
    });
    let trace = view(&f, "views/trace.md");
    let row = trace
        .lines()
        .find(|l| l.starts_with("| [CORE-R001]"))
        .expect("a row for CORE-R001");
    assert!(row.contains("`src/model/checks.rs`"), "{row}");
    assert!(row.contains("test: `tests/model.rs::a_cycle`"), "{row}");
    // The modes of its code, each once.
    assert!(row.contains("| autonomous, facts_only |"), "{row}");
    assert!(
        trace.lines().any(|l| l.starts_with("| [AUX-R001]")),
        "{trace}"
    );
}

#[test]
fn the_trace_table_names_a_stale_link() {
    let mut f = sample();
    let d = AreaId::new(code("CORE"), n(1));
    f.spec.decisions.get_mut(&d).unwrap().ruling = "We do it otherwise.".into();
    let trace = view(&f, "views/trace.md");
    let row = trace
        .lines()
        .find(|l| l.starts_with("| [CORE-R001]"))
        .unwrap();
    assert!(
        row.ends_with("[CORE-D001](areas/CORE.md#core-d001) decision 1 |"),
        "{row}"
    );
}

fn rendered() -> Fixture {
    let f = sample();
    f.save();
    // The fixture's words are not the language area's to judge here.
    fs::write(f.root().join("spottor.toml"), "[lints]\nlang = \"allow\"\n").unwrap();
    let o = spottor(&f.root(), &["render"]);
    assert!(o.status.success(), "{}", text(&o));
    f
}

#[test]
fn views_in_step_are_no_error() {
    let f = rendered();
    let o = spottor(&f.root(), &["check", "--deny-warnings"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
}

#[test]
fn a_committed_view_that_differs_is_an_error() {
    let f = rendered();
    let index = f.spec_dir().join("views/index.md");
    let edited = fs::read_to_string(&index).unwrap() + "\nedited by hand\n";
    fs::write(&index, edited).unwrap();
    let o = spottor(&f.root(), &["check"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("V001"), "{}", text(&o));
    assert!(text(&o).contains("spec/views/index.md"), "{}", text(&o));
}

#[test]
fn a_missing_view_and_a_view_of_no_area_are_errors() {
    let f = rendered();
    fs::remove_file(f.spec_dir().join("views/trace.md")).unwrap();
    fs::write(f.spec_dir().join("views/areas/GONE.md"), "# GONE\n").unwrap();
    let o = spottor(&f.root(), &["check"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    let t = text(&o);
    assert!(t.contains("spec/views/trace.md is missing"), "{t}");
    assert!(
        t.contains("spec/views/areas/GONE.md is no view of this spec"),
        "{t}"
    );
    let o = spottor(&f.root(), &["render"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(!f.spec_dir().join("views/areas/GONE.md").exists());
    let o = spottor(&f.root(), &["check"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
}

#[test]
fn a_spec_without_views_is_not_reported_unless_asked() {
    let f = sample();
    f.save();
    let o = spottor(&f.root(), &["check", "--deny-warnings"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    fs::write(
        f.root().join("spottor.toml"),
        "[lints]\nlang = \"allow\"\nviews-not-rendered = \"deny\"\n",
    )
    .unwrap();
    let o = spottor(&f.root(), &["check"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("V002"), "{}", text(&o));
}

#[test]
fn a_write_keeps_the_views_in_step() {
    let f = rendered();
    let o = spottor(
        &f.root(),
        &[
            "new",
            "requirement",
            "--area",
            "AUX",
            "--title",
            "Another",
            "--statement",
            "The tool SHALL do more.",
            "--parent",
            "NEED-001",
            "--risk",
            "low",
            "--lock-in",
            "cheap",
            "--enforcer",
            "construction",
            "--date",
            "2026-11-25",
        ],
    );
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("spec/views/areas/AUX.md"), "{}", text(&o));
    let aux = fs::read_to_string(f.spec_dir().join("views/areas/AUX.md")).unwrap();
    assert!(aux.contains("AUX-R002 Another"), "{aux}");
    let o = spottor(&f.root(), &["check"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
}

#[test]
fn render_dry_run_shows_the_diff_and_writes_nothing() {
    let f = sample();
    f.save();
    let o = spottor(&f.root(), &["render", "--dry-run"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        text(&o).contains("+++ b/spec/views/index.md"),
        "{}",
        text(&o)
    );
    assert!(!f.spec_dir().join("views").exists());
    let o = spottor(&f.root(), &["render", "--check"]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
}

#[test]
fn show_prints_an_item_with_its_links_both_ways_and_its_writes() {
    let f = rendered();
    let o = spottor(&f.root(), &["show", "CORE-R001", "--date", "2026-11-25"]);
    assert!(o.status.success(), "{}", text(&o));
    let t = text(&o);
    assert!(t.starts_with("CORE-R001 requirement 1\n"), "{t}");
    assert!(t.contains("refines NEED-001 need 1 (current)"), "{t}");
    assert!(t.contains("cites CORE-D001 decision 1 (current)"), "{t}");
    assert!(t.contains("AUX-R001 requirement 1 (refines this)"), "{t}");
    assert!(t.contains("Writes:\n  none recorded"), "{t}");
}

#[test]
fn show_says_what_is_due_today() {
    let f = rendered();
    let before = text(&spottor(
        &f.root(),
        &["show", "NEED-001", "--date", "2027-01-24"],
    ));
    assert!(before.contains("waiting until 2027-01-25"), "{before}");
    let after = text(&spottor(
        &f.root(),
        &["show", "NEED-001", "--date", "2027-01-25"],
    ));
    assert!(after.contains("due since 2027-01-25"), "{after}");
}

#[test]
fn show_in_json_is_one_object_per_item() {
    let f = rendered();
    let o = spottor(
        &f.root(),
        &[
            "show",
            "CORE-R001",
            "CORE-D001",
            "--format",
            "json",
            "--date",
            "2026-11-25",
        ],
    );
    assert!(o.status.success(), "{}", text(&o));
    let out = String::from_utf8(o.stdout).unwrap();
    let lines: Vec<serde_json::Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["id"], "CORE-R001");
    assert_eq!(lines[0]["links"][0]["state"], "current");
    assert_eq!(lines[1]["item"]["ruling"], "We do it so.");
}

#[test]
fn an_old_id_leads_to_the_item_it_moved_to() {
    let mut f = sample();
    let old = ItemId::parse("CORE-R007").unwrap();
    f.spec.tombstones.insert(
        old,
        Tombstone {
            since: today(),
            fate: Fate::MovedTo(ItemId::parse("AUX-R001").unwrap()),
        },
    );
    f.save();
    let o = spottor(&f.root(), &["show", "CORE-R007", "--date", "2026-11-25"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        text(&o).starts_with("AUX-R001 requirement 1\n"),
        "{}",
        text(&o)
    );
    assert!(text(&o).contains("moved from CORE-R007"), "{}", text(&o));
    let o = spottor(&f.root(), &["show", "CORE-R009", "--date", "2026-11-25"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("CORE-R009 names no item"), "{}", text(&o));
}
