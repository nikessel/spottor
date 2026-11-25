//! Storage: canonical form, malformed files, the version record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test helpers fail loudly

mod fixtures;

use fixtures::{Fixture, codes};
use spottor::diag::Code;
use spottor::model::link::ParentId;
use spottor::store::load::Outcome;
use spottor::store::render;

fn populated() -> Fixture {
    let mut f = Fixture::new();
    f.area("CORE", &[]);
    f.area("OTHER", &["CORE"]);
    let g = f.group(901);
    let need = f.need(901, &[g]);
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    let d = f.decision("CORE", 1);
    f.cite(&r, &d);
    f.save();
    f
}

#[test]
fn a_saved_spec_loads_back_equal_and_renders_to_the_same_bytes() {
    let f = populated();
    let loaded = f.loaded();
    assert_eq!(loaded.spec, f.spec);
    assert_eq!(render(&loaded.spec).unwrap(), render(&f.spec).unwrap());
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
}

#[test]
fn canonical_files_have_two_space_indent_and_a_final_newline() {
    let f = populated();
    let text = f.read("groups/901.json");
    assert!(text.ends_with("}\n"));
    assert!(text.starts_with("{\n  \"title\""), "{text}");
}

#[test]
fn a_non_canonical_file_is_reported_until_rewritten_canonically() {
    let f = populated();
    let text = f.read("needs/901.json");
    let compact: serde_json::Value = serde_json::from_str(&text).unwrap();
    f.write_raw("needs/901.json", &compact.to_string());
    let d = f.check();
    assert_eq!(codes(&d), vec![Code::NonCanonical]);
    // The item still loads: only its layout is off.
    assert!(
        f.loaded()
            .spec
            .needs
            .contains_key(&"NEED-901".parse().unwrap())
    );
    f.save();
    assert!(f.check().is_empty());
}

#[test]
fn a_malformed_file_is_reported_with_its_path_and_none_of_it_loads() {
    let f = populated();
    f.write_raw("groups/902.json", "{ \"title\": \"half");
    let loaded = f.loaded();
    let d: Vec<_> = loaded
        .diagnostics
        .iter()
        .filter(|d| d.code == Code::MalformedFile)
        .collect();
    assert_eq!(d.len(), 1);
    assert_eq!(
        d[0].path.as_deref(),
        Some(std::path::Path::new("spec/groups/902.json"))
    );
    assert_eq!(loaded.spec.groups.len(), 1);
    assert!(
        loaded
            .spec
            .unreadable
            .contains(&"GROUP-902".parse().unwrap())
    );
}

#[test]
fn a_file_with_an_unknown_field_is_malformed() {
    let f = populated();
    let text = f
        .read("groups/901.json")
        .replace("\"description\"", "\"colour\": \"red\",\n  \"description\"");
    f.write_raw("groups/901.json", &text);
    let loaded = f.loaded();
    assert!(
        codes(&loaded.diagnostics).contains(&Code::MalformedFile),
        "{:?}",
        loaded.diagnostics
    );
    assert!(loaded.spec.groups.is_empty());
}

#[test]
fn a_file_of_the_wrong_shape_is_malformed() {
    let f = populated();
    let text = f
        .read("areas/CORE/requirements/001.json")
        .replace("\"risk\": \"low\"", "\"risk\": \"huge\"");
    f.write_raw("areas/CORE/requirements/001.json", &text);
    let loaded = f.loaded();
    assert!(codes(&loaded.diagnostics).contains(&Code::MalformedFile));
    assert!(loaded.spec.requirements.is_empty());
}

#[test]
fn a_spec_in_a_newer_format_is_refused_with_a_clear_message() {
    let f = populated();
    let text = f
        .read("spec.json")
        .replace("\"version\": \"1.0\"", "\"version\": \"99.0\"");
    f.write_raw("spec.json", &text);
    match f.outcome() {
        Outcome::Unreadable(d) => {
            assert_eq!(codes(&d), vec![Code::NewerFormat]);
            assert!(
                d[0].message.contains("format version 99.0"),
                "{}",
                d[0].message
            );
        }
        Outcome::Loaded(_) => panic!("a newer format loaded"),
    }
}

#[test]
fn a_stray_file_is_a_warning() {
    let f = populated();
    f.write_raw("needs/notes.txt", "hello");
    assert_eq!(codes(&f.check()), vec![Code::StrayFile]);
}

#[test]
fn a_spec_in_a_newer_minor_format_is_read_skipping_unknown_fields() {
    let f = populated();
    let text = f
        .read("spec.json")
        .replace("\"version\": \"1.0\"", "\"version\": \"1.9\"");
    f.write_raw("spec.json", &text);
    let group = f
        .read("groups/901.json")
        .replace("\"description\"", "\"colour\": \"red\",\n  \"description\"");
    f.write_raw("groups/901.json", &group);
    let loaded = f.loaded();
    assert_eq!(codes(&loaded.diagnostics), vec![]);
    assert_eq!(loaded.spec.groups.len(), 1);
    assert_eq!(
        loaded.newer_minor.map(|v| v.to_string()),
        Some("1.9".into())
    );
}
