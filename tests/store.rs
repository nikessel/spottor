//! Storage: canonical form, malformed files, the version record, the spec a run uses.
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

use fixtures::{Fixture, codes};
use spottor::diag::Code;
use spottor::model::link::ParentId;
use spottor::model::setup::FORMAT_VERSION;
use spottor::store::load::Outcome;
use spottor::store::render;
use support::{Lab, text};

/// The format version as the fixtures write it in `spec.json`.
fn written_version() -> String {
    format!("\"version\": \"{FORMAT_VERSION}\"")
}

/// The populated fixture with `spec.json` naming format version `v`.
fn populated_in(v: &str) -> Fixture {
    let f = populated();
    let written = written_version();
    let spec = f.read("spec.json");
    assert!(spec.contains(&written), "{spec}");
    f.write_raw(
        "spec.json",
        &spec.replace(&written, &format!("\"version\": \"{v}\"")),
    );
    f
}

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
    let f = populated_in("99.0.0");
    match f.outcome() {
        Outcome::Unreadable(d) => {
            assert_eq!(codes(&d), vec![Code::NewerFormat]);
            assert!(
                d[0].message.contains("format version 99.0.0"),
                "{}",
                d[0].message
            );
        }
        Outcome::Loaded(_) => panic!("a newer format loaded"),
    }
}

#[test]
fn a_spec_in_format_0_3_is_refused_by_a_build_of_format_0_2() {
    for v in ["0.3.0", "0.3.0-rc.1", "1.0.0"] {
        match populated_in(v).outcome() {
            Outcome::Unreadable(d) => {
                assert_eq!(codes(&d), vec![Code::NewerFormat], "{v}");
                assert!(d[0].message.contains("0.2.x"), "{}", d[0].message);
            }
            Outcome::Loaded(_) => panic!("format version {v} loaded"),
        }
    }
}

#[test]
fn a_format_version_with_a_patch_pre_release_or_build_part_is_read() {
    for v in ["0.1.0-rc.1", "0.1.0+build.5", "0.1.4", "0.1.4-rc.1+build.5"] {
        let loaded = populated_in(v).loaded();
        assert_eq!(codes(&loaded.diagnostics), vec![], "{v}");
        assert_eq!(loaded.spec.groups.len(), 1, "{v}");
    }
}

#[test]
fn a_stray_file_is_a_warning() {
    let f = populated();
    f.write_raw("needs/notes.txt", "hello");
    assert_eq!(codes(&f.check()), vec![Code::StrayFile]);
}

#[test]
fn a_spec_in_a_newer_compatible_format_is_read_skipping_unknown_fields() {
    let f = populated_in("0.2.9");
    let group = f
        .read("groups/901.json")
        .replace("\"description\"", "\"colour\": \"red\",\n  \"description\"");
    f.write_raw("groups/901.json", &group);
    let loaded = f.loaded();
    assert_eq!(codes(&loaded.diagnostics), vec![]);
    assert_eq!(loaded.spec.groups.len(), 1);
    assert_eq!(
        loaded.newer_in_range.map(|v| v.to_string()),
        Some("0.2.9".into())
    );
}

/// The names of the fields a section takes, from the error of reading a key it does not know.
fn fields_of<T: serde::de::DeserializeOwned>() -> Vec<String> {
    let mut probe = toml::Table::new();
    probe.insert("\u{1}".into(), toml::Value::Integer(0));
    let err = toml::Value::Table(probe)
        .try_into::<T>()
        .err()
        .expect("a section refuses a key it does not know");
    let message = err.to_string();
    let expected = message
        .split_once("expected")
        .expect("the error names the known fields")
        .1;
    expected
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// The example read with its commented-out options, to see that it names every option.
fn every_option_named(text: &str) -> toml::Table {
    let open: String = text
        .lines()
        .map(|l| match l.strip_prefix("# ") {
            Some(rest)
                if rest
                    .split_once(" = ")
                    .is_some_and(|(k, _)| !k.contains(' ')) =>
            {
                rest
            }
            _ => l,
        })
        .collect::<Vec<_>>()
        .join("\n");
    toml::from_str(&open).expect("the example parses with its options uncommented")
}

#[test]
fn the_example_configuration_sets_every_option_to_its_default() {
    use spottor::anchor::govern::GovernSection;
    use spottor::auto::config::ActivitySection;
    use spottor::guide::{GuideSection, disagree_of};
    use spottor::model::ItemKind;
    use spottor::model::context::ContextLevel;
    use spottor::model::context_config::ContextSection;
    use spottor::model::grade::Confidence;
    use spottor::parse::ParserMap;
    use spottor::review::config::ReviewSection;
    use spottor::store::config::{OutputSection, SpecSection};
    use spottor::store::{Config, Repo};

    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("spottor.example.toml"),
    )
    .unwrap();
    let load = |config: Option<&str>| {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".git")).unwrap();
        if let Some(c) = config {
            std::fs::write(dir.path().join("spottor.toml"), c).unwrap();
        }
        let repo = Repo::discover(dir.path()).unwrap();
        let config = Config::load(&repo, &repo.root).unwrap();
        (dir, config)
    };
    let (_a, example) = load(Some(&text));
    let (_b, none) = load(None);

    // The example, read as the configuration, does what no configuration does.
    assert_eq!(example.spec, none.spec);
    assert_eq!(example.output, none.output);
    for code in Code::ALL {
        assert_eq!(
            example.lints.level(*code),
            none.lints.level(*code),
            "{code}"
        );
    }
    assert!(example.lints.floor_warnings().is_empty());
    let confidences = [
        Confidence::VeryLow,
        Confidence::Low,
        Confidence::Medium,
        Confidence::High,
        Confidence::VeryHigh,
    ];
    assert_eq!(example.review.weak_below, none.review.weak_below);
    for kind in ItemKind::ALL {
        for c in confidences {
            assert_eq!(example.review.wait(kind, c), none.review.wait(kind, c));
        }
        for level in ContextLevel::ALL {
            assert_eq!(
                example.context.bounds(kind, level),
                none.context.bounds(kind, level),
                "{kind} {level}"
            );
        }
    }
    assert_eq!(
        GovernSection::from_config(&example).unwrap(),
        GovernSection::from_config(&none).unwrap()
    );
    assert_eq!(
        ParserMap::from_config(&example).unwrap(),
        ParserMap::from_config(&none).unwrap()
    );
    assert_eq!(
        ActivitySection::of(&example).unwrap(),
        ActivitySection::of(&none).unwrap()
    );
    let (example_ways, no_ways) = (disagree_of(&example).unwrap(), disagree_of(&none).unwrap());
    assert_eq!(example_ways.spec, no_ways.spec);
    assert_eq!(example_ways.areas, no_ways.areas);

    // And it names every option the code reads.
    let named = every_option_named(&text);
    let section = |name: &str| named[name].as_table().unwrap().clone();
    for (name, fields) in [
        ("spec", fields_of::<SpecSection>()),
        ("output", fields_of::<OutputSection>()),
        ("govern", fields_of::<GovernSection>()),
        ("activity", fields_of::<ActivitySection>()),
        ("review", fields_of::<ReviewSection>()),
        ("guide", fields_of::<GuideSection>()),
        ("context", fields_of::<ContextSection>()),
    ] {
        assert!(!fields.is_empty(), "[{name}]");
        for f in fields {
            assert!(section(name).contains_key(&f), "[{name}] {f}");
        }
    }
    for code in Code::ALL {
        assert!(section("lints").contains_key(code.name()), "{code}");
    }
    let points = section("review")["points"].as_table().unwrap().clone();
    for c in confidences {
        let key = serde_json::to_value(c).unwrap();
        assert!(points.contains_key(key.as_str().unwrap()), "{key}");
    }
    let kinds = section("context")["kinds"].as_table().unwrap().clone();
    for kind in ItemKind::ALL {
        let key = serde_json::to_value(kind).unwrap();
        let levels = kinds[key.as_str().unwrap()].as_table().unwrap();
        for level in ContextLevel::ALL {
            assert!(levels.contains_key(level.as_str()), "{kind} {level}");
        }
    }
}

#[test]
fn a_run_inside_a_spec_uses_that_spec_though_the_repository_holds_two() {
    let lab = Lab::new();
    lab.write("other/spec/spec.json", "{}");
    let id = lab.req.to_string();
    let o = lab.run(&["show", &id]);
    assert!(!o.status.success());
    assert!(text(&o).contains("2 specs below"), "{}", text(&o));
    for dir in ["spec", "spec/areas"] {
        let o = lab.run_in(dir, &["show", &id]);
        assert!(o.status.success(), "in {dir}: {}", text(&o));
        assert!(text(&o).starts_with(&id), "{}", text(&o));
    }
}

#[test]
fn a_run_with_no_spec_around_or_below_uses_the_only_spec() {
    let lab = Lab::new();
    lab.write("src/lib.rs", "pub fn f() {}\n");
    let id = lab.req.to_string();
    let from_root = lab.run(&["check"]);
    let from_src = lab.run_in("src", &["check"]);
    assert_eq!(text(&from_src), text(&from_root));
    assert_eq!(from_src.status.code(), from_root.status.code());
    let o = lab.run_in("src", &["show", &id]);
    assert!(o.status.success(), "{}", text(&o));
    lab.write("other/spec/spec.json", "{}");
    let o = lab.run_in("src", &["show", &id]);
    assert!(!o.status.success());
    assert!(
        text(&o).contains("no spec around or below this directory, and the repository holds 2"),
        "{}",
        text(&o)
    );
}
