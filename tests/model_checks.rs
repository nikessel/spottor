//! Each check of the item model: one case that triggers it, one that does not.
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

use fixtures::{Fixture, code, codes};
use spottor::diag::{Code, Level, Subject};
use spottor::model::context::ContextRef;
use spottor::model::id::{ItemId, NeedId, RequirementId, SpikeId};
use spottor::model::kinds::{Answer, Core, LockIn, OptionKey, Spike};
use spottor::model::lifecycle::{Lifecycle, RetireCause};
use spottor::model::link::ParentId;
use spottor::model::point::Point;
use spottor::model::revision::Revision;
use spottor::model::spec::{Fate, Tombstone};
use spottor::store::Config;

fn base() -> (Fixture, NeedId) {
    let mut f = Fixture::new();
    f.area("CORE", &[]);
    let g = f.group(901);
    let need = f.need(901, &[g]);
    (f, need)
}

#[test]
fn a_clean_spec_has_no_diagnostics() {
    let (mut f, need) = base();
    f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.save();
    assert_eq!(f.check(), vec![]);
}

const BAD_GRADE_NEED: &str = r#"{
  "title": "need",
  "status": {"proposed": {"since": "2026-11-25"}},
  "statement": "A developer can do it.",
  "serves": {"GROUP-901": {"revision": "000000000000", "grade": {"confidence": "medium", "likelihood": "likely", "review": {"date": "2027-01-01"}}}}
}"#;

#[test]
fn a_likelihood_below_high_confidence_is_an_error_and_the_file_is_not_loaded() {
    let (f, _) = base();
    f.save();
    f.write_raw("needs/902.json", BAD_GRADE_NEED);
    let d = f.check();
    assert!(codes(&d).contains(&Code::LikelihoodBelowHigh), "{d:?}");
    let need2: NeedId = "NEED-902".parse().unwrap();
    assert!(!f.loaded().spec.needs.contains_key(&need2));
}

#[test]
fn a_file_a_raw_check_stops_is_also_malformed_so_allowing_the_check_cannot_hide_it() {
    let (f, _) = base();
    f.save();
    f.write_raw("needs/902.json", BAD_GRADE_NEED);
    let d = f.check();
    let malformed: Vec<_> = d.iter().filter(|d| d.code == Code::MalformedFile).collect();
    assert_eq!(malformed.len(), 1, "{d:?}");
    assert!(
        malformed[0].message.contains("needs/902.json"),
        "{}",
        malformed[0].message
    );
}

#[test]
fn an_item_that_allows_a_code_that_always_stays_an_error_does_not_read() {
    let (f, _) = base();
    f.save();
    let need = BAD_GRADE_NEED
        .replace("medium", "high")
        .replace("GROUP-901", "GROUP-999")
        .replace(
            "\"serves\"",
            "\"allow\": {\"M001\": \"It is fine.\"},\n  \"serves\"",
        );
    f.write_raw("needs/902.json", &need);
    let d = f.check();
    let malformed: Vec<_> = d.iter().filter(|d| d.code == Code::MalformedFile).collect();
    assert_eq!(malformed.len(), 1, "{d:?}");
    assert!(
        malformed[0].message.contains("M001"),
        "{}",
        malformed[0].message
    );
}

#[test]
fn a_likelihood_at_high_confidence_is_no_error() {
    let (f, _) = base();
    f.save();
    f.write_raw("needs/902.json", &BAD_GRADE_NEED.replace("medium", "high"));
    assert!(!codes(&f.check()).contains(&Code::LikelihoodBelowHigh));
}

#[test]
fn a_cycle_of_parents_is_an_error_naming_each_item() {
    let (mut f, need) = base();
    let r1: RequirementId = "CORE-R001".parse().unwrap();
    let r3: RequirementId = "CORE-R003".parse().unwrap();
    f.requirement("CORE", 1, ParentId::Requirement(r3.clone()), &[]);
    let r2 = f.requirement("CORE", 2, ParentId::Requirement(r1.clone()), &[]);
    f.requirement(
        "CORE",
        3,
        ParentId::Requirement(r2),
        &[ParentId::Need(need)],
    );
    f.save();
    let d: Vec<_> = f
        .check()
        .into_iter()
        .filter(|d| d.code == Code::ParentCycle)
        .collect();
    assert_eq!(d.len(), 1, "{d:?}");
    for id in ["CORE-R001", "CORE-R002", "CORE-R003"] {
        assert!(d[0].message.contains(id), "{}", d[0].message);
    }
}

#[test]
fn a_chain_of_parents_is_no_cycle() {
    let (mut f, need) = base();
    let r1 = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    let r2 = f.requirement("CORE", 2, ParentId::Requirement(r1.clone()), &[]);
    f.requirement(
        "CORE",
        3,
        ParentId::Requirement(r2),
        &[ParentId::Requirement(r1)],
    );
    f.save();
    assert!(!codes(&f.check()).contains(&Code::ParentCycle));
}

#[test]
fn a_later_parent_without_a_reason_is_an_error() {
    let (mut f, need) = base();
    let g2 = f.group(902);
    let need2 = f.need(902, &[g2]);
    f.requirement("CORE", 1, ParentId::Need(need), &[ParentId::Need(need2)]);
    f.save();
    assert!(!codes(&f.check()).contains(&Code::ParentWithoutReason));
    let text = f
        .read("areas/CORE/requirements/001.json")
        .replace(",\n      \"reason\": \"It also serves this.\"", "");
    f.write_raw("areas/CORE/requirements/001.json", &text);
    let d = f.check();
    assert!(codes(&d).contains(&Code::ParentWithoutReason), "{d:?}");
    assert!(f.loaded().spec.requirements.is_empty());
}

#[test]
fn a_later_parent_with_an_empty_or_blank_reason_is_an_error() {
    let (mut f, need) = base();
    let g2 = f.group(902);
    let need2 = f.need(902, &[g2]);
    f.requirement("CORE", 1, ParentId::Need(need), &[ParentId::Need(need2)]);
    f.save();
    let good = f.read("areas/CORE/requirements/001.json");
    for blank in ["", " \n "] {
        let text = good.replace(
            "\"It also serves this.\"",
            &format!("\"{}\"", blank.replace('\n', "\\n")),
        );
        f.write_raw("areas/CORE/requirements/001.json", &text);
        let d = f.check();
        assert!(
            codes(&d).contains(&Code::ParentWithoutReason),
            "{blank:?}: {d:?}"
        );
        assert!(f.loaded().spec.requirements.is_empty(), "{blank:?}");
    }
}

#[test]
fn a_retired_item_whose_cause_in_words_is_empty_does_not_load() {
    let (mut f, need) = base();
    f.spec.needs.get_mut(&need).unwrap().core.status = Lifecycle::Retired {
        since: fixtures::today(),
        cause: RetireCause::Other("It moved to another product.".parse().unwrap()),
    };
    f.save();
    let rel = ".retired/need.json";
    let good = f.read(rel);
    let malformed = |f: &Fixture| {
        f.check().iter().any(|d| {
            d.code == Code::MalformedFile
                && d.path.as_deref() == Some(std::path::Path::new("spec").join(rel).as_path())
        })
    };
    assert!(!malformed(&f));
    for blank in ["", "  "] {
        f.write_raw(rel, &good.replace("It moved to another product.", blank));
        assert!(malformed(&f), "{blank:?}");
        let unread = f.loaded().spec.unreadable_retired;
        assert!(
            unread.contains(&spottor::model::ItemKind::Need),
            "{blank:?}"
        );
    }
}

#[test]
fn a_requirement_with_no_area_is_an_error_saying_how_to_add_one() {
    let mut f = Fixture::new();
    let g = f.group(901);
    let need = f.need(901, &[g]);
    f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.save();
    let d: Vec<_> = f
        .check()
        .into_iter()
        .filter(|d| d.code == Code::RequirementWithoutArea)
        .collect();
    assert_eq!(d.len(), 1);
    assert!(
        d[0].help
            .as_deref()
            .unwrap_or("")
            .contains("spottor new area CORE"),
        "{:?}",
        d[0].help
    );
}

#[test]
fn a_requirement_in_an_existing_area_is_no_error() {
    let (mut f, need) = base();
    f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.save();
    assert!(!codes(&f.check()).contains(&Code::RequirementWithoutArea));
}

#[test]
fn a_citation_outside_the_area_dependencies_is_an_error() {
    let (mut f, need) = base();
    f.area("OTHER", &[]);
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    let d = f.decision("OTHER", 1);
    f.cite(&r, &d);
    f.save();
    let diags = f.check();
    let hit: Vec<_> = diags
        .iter()
        .filter(|d| d.code == Code::CitationAcrossAreas)
        .collect();
    assert_eq!(hit.len(), 1, "{diags:?}");
    assert_eq!(hit[0].subject, Subject::Item(ItemId::Requirement(r)));
}

#[test]
fn a_citation_along_the_area_dependencies_is_no_error() {
    let (mut f, need) = base();
    f.area("OTHER", &[]);
    f.spec
        .areas
        .get_mut(&code("CORE"))
        .unwrap()
        .area
        .may_depend_on
        .insert(code("OTHER"));
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    let d = f.decision("OTHER", 1);
    f.cite(&r, &d);
    f.save();
    assert!(!codes(&f.check()).contains(&Code::CitationAcrossAreas));
}

#[test]
fn a_link_from_a_need_to_a_group_without_a_grade_is_an_error() {
    let (f, _) = base();
    f.save();
    assert!(!codes(&f.check()).contains(&Code::UngradedGroupLink));
    let mut need: serde_json::Value = serde_json::from_str(&f.read("needs/901.json")).unwrap();
    need["serves"]["GROUP-901"]
        .as_object_mut()
        .unwrap()
        .remove("grade");
    f.write_raw(
        "needs/901.json",
        &serde_json::to_string_pretty(&need).unwrap(),
    );
    let d = f.check();
    assert!(codes(&d).contains(&Code::UngradedGroupLink), "{d:?}");
}

#[test]
fn a_link_to_a_missing_item_is_an_error() {
    let (mut f, _) = base();
    let missing: NeedId = "NEED-909".parse().unwrap();
    f.requirement("CORE", 1, ParentId::Need(missing), &[]);
    f.save();
    let d: Vec<_> = f
        .check()
        .into_iter()
        .filter(|d| d.code == Code::BrokenLink)
        .collect();
    assert_eq!(d.len(), 1);
    assert!(d[0].message.contains("NEED-909"));
}

#[test]
fn a_link_to_a_retired_item_is_not_broken() {
    let (mut f, need) = base();
    f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.spec.needs.get_mut(&need).unwrap().core.status =
        spottor::model::lifecycle::Lifecycle::Retired {
            since: fixtures::today(),
            cause: spottor::model::lifecycle::RetireCause::Deleted,
        };
    f.save();
    assert!(f.spec_dir().join(".retired/need.json").is_file());
    assert!(!f.spec_dir().join("needs/901.json").exists());
    assert!(!codes(&f.check()).contains(&Code::BrokenLink));
}

#[test]
fn an_id_held_twice_is_an_error() {
    let (f, _) = base();
    f.save();
    assert!(!codes(&f.check()).contains(&Code::IdHeldTwice));
    f.write_raw(
        ".retired/need.json",
        "{\n  \"items\": {},\n  \"tombstones\": {\n    \"NEED-901\": {\n      \"since\": \"2026-11-25\",\n      \"fate\": \"erased\"\n    }\n  }\n}\n",
    );
    let d = f.check();
    assert!(codes(&d).contains(&Code::IdHeldTwice), "{d:?}");
}

#[test]
fn the_next_number_counts_retired_moved_and_unreadable_ids() {
    let (mut f, _) = base();
    let kind = spottor::model::ItemKind::Need;
    assert_eq!(f.spec.next_number(kind, None).unwrap().get(), 902);
    f.spec.tombstones.insert(
        "NEED-904".parse().unwrap(),
        Tombstone {
            since: fixtures::today(),
            fate: Fate::Erased,
        },
    );
    assert_eq!(f.spec.next_number(kind, None).unwrap().get(), 905);
    f.spec.unreadable.insert("NEED-907".parse().unwrap());
    assert_eq!(f.spec.next_number(kind, None).unwrap().get(), 908);
    let area_kind = spottor::model::ItemKind::Requirement;
    assert_eq!(
        f.spec
            .next_number(area_kind, Some(&code("CORE")))
            .unwrap()
            .get(),
        1
    );
}

#[test]
fn a_need_without_a_group_is_a_warning() {
    let mut f = Fixture::new();
    // The group is declared, so the need's statement may name it, and the need does not serve it.
    f.group(901);
    f.need(901, &[]);
    f.save();
    let d = f.check();
    assert_eq!(codes(&d), vec![Code::NeedWithoutGroup]);
}

#[test]
fn a_decision_without_a_reason_to_reject_an_option_lacks_context() {
    let (mut f, _) = base();
    let d = f.decision("CORE", 1);
    f.save();
    assert_eq!(codes(&f.check()), vec![]);
    f.spec.decisions.get_mut(&d).unwrap().rejected.clear();
    f.save();
    let found = f.check();
    assert_eq!(codes(&found), vec![Code::MissingContext]);
    assert_eq!(found[0].subject, Subject::Item(ItemId::Decision(d)));
    assert!(
        found[0]
            .message
            .contains("why option `otherwise` was rejected")
    );
}

#[test]
fn a_requirement_rated_never_rests_on_a_decision() {
    let (mut f, need) = base();
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    let d = f.decision("CORE", 1);
    // A major release can undo it, so it needs no decision.
    f.spec.requirements.get_mut(&r).unwrap().lock_in = LockIn::Major;
    f.save();
    assert_eq!(codes(&f.check()), vec![]);
    f.spec.requirements.get_mut(&r).unwrap().lock_in = LockIn::Never;
    f.save();
    assert_eq!(codes(&f.check()), vec![Code::NeverWithoutDecision]);
    // A proposed decision is not yet accepted.
    f.cite(&r, &d);
    f.save();
    assert_eq!(codes(&f.check()), vec![Code::NeverWithoutDecision]);
    f.spec.decisions.get_mut(&d).unwrap().core.status = Lifecycle::Active {
        since: fixtures::today(),
    };
    f.save();
    assert_eq!(codes(&f.check()), vec![]);
}

#[test]
fn an_answer_only_one_side_holds_is_an_error() {
    let (mut f, need) = base();
    f.requirement("CORE", 1, ParentId::Need(need), &[]);
    let d = f.decision("CORE", 1);
    let q = f.question("CORE", 1);
    f.spec.decisions.get_mut(&d).unwrap().answers = Some(q.clone());
    f.save();
    let diags = f.check();
    let one_sided: Vec<String> = diags
        .iter()
        .filter(|x| x.code == Code::OneSidedAnswer)
        .map(|x| x.subject.to_string())
        .collect();
    assert_eq!(one_sided, [d.to_string()], "{diags:#?}");

    f.spec.decisions.get_mut(&d).unwrap().answers = None;
    f.spec.questions.get_mut(&q).unwrap().answer = Some(Answer::Decision(d.clone()));
    f.save();
    let one_sided: Vec<Code> = codes(&f.check())
        .into_iter()
        .filter(|c| *c == Code::OneSidedAnswer)
        .collect();
    assert_eq!(one_sided, [Code::OneSidedAnswer]);

    f.spec.decisions.get_mut(&d).unwrap().answers = Some(q.clone());
    f.save();
    assert!(!codes(&f.check()).contains(&Code::OneSidedAnswer));
}

/// The targets of every broken-link error, as text.
fn broken(f: &Fixture) -> Vec<String> {
    let diags = f.check();
    diags
        .iter()
        .filter(|d| d.code == Code::BrokenLink)
        .map(|d| {
            assert!(d.message.contains("does not exist"), "{d:?}");
            d.message.clone()
        })
        .collect()
}

#[test]
fn a_decision_answering_a_missing_question_is_a_broken_link() {
    let (mut f, _) = base();
    let d = f.decision("CORE", 1);
    f.spec.decisions.get_mut(&d).unwrap().answers = Some("CORE-Q909".parse().unwrap());
    f.save();
    assert_eq!(
        broken(&f),
        ["CORE-D001 names CORE-Q909, which does not exist"]
    );
}

#[test]
fn a_question_answered_by_a_missing_decision_is_a_broken_link() {
    let (mut f, _) = base();
    let q = f.question("CORE", 1);
    f.spec.questions.get_mut(&q).unwrap().answer =
        Some(Answer::Decision("CORE-D909".parse().unwrap()));
    f.save();
    assert_eq!(
        broken(&f),
        ["CORE-Q001 names CORE-D909, which does not exist"]
    );
}

#[test]
fn a_spike_whose_report_is_missing_is_a_broken_link() {
    let (mut f, _) = base();
    let id: SpikeId = "CORE-S901".parse().unwrap();
    f.spec.spikes.insert(
        id,
        Spike {
            core: Core::proposed("spike".into(), fixtures::today()),
            aim: "Learn which way.".into(),
            ends: Point::Date(fixtures::today()),
            report: Some("EV-909".parse().unwrap()),
        },
    );
    f.save();
    assert_eq!(broken(&f), ["CORE-S901 names EV-909, which does not exist"]);
}

#[test]
fn an_item_superseded_by_a_missing_item_is_a_broken_link() {
    let (mut f, need) = base();
    f.spec.needs.get_mut(&need).unwrap().core.status = Lifecycle::Retired {
        since: fixtures::today(),
        cause: RetireCause::SupersededBy("NEED-909".parse().unwrap()),
    };
    f.save();
    assert_eq!(
        broken(&f),
        ["NEED-901 names NEED-909, which does not exist"]
    );
}

#[test]
fn weak_grounds_on_a_missing_item_are_a_broken_link() {
    let (mut f, need) = base();
    f.spec
        .needs
        .get_mut(&need)
        .unwrap()
        .core
        .review
        .weak_grounds
        .insert("NEED-909".parse().unwrap(), "It goes ahead anyway.".into());
    f.save();
    assert_eq!(
        broken(&f),
        ["NEED-901 names NEED-909, which does not exist"]
    );
}

#[test]
fn an_item_without_a_summary_lacks_context_at_the_configured_level() {
    let (mut f, need) = base();
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .summary = " ".into();
    f.save();
    let found = f.check();
    assert_eq!(codes(&found), vec![Code::MissingContext]);
    assert_eq!(found[0].subject, Subject::Item(ItemId::Requirement(r)));
    assert!(
        found[0].message.contains("a summary"),
        "{}",
        found[0].message
    );
    let level = |f: &Fixture| {
        Config::load(&f.repo(), &f.spec_dir())
            .unwrap()
            .lints
            .level(Code::MissingContext)
    };
    assert_eq!(level(&f), Level::Warn);
    std::fs::write(
        f.root().join("spottor.toml"),
        "[lints]\nmissing-context = \"deny\"\n",
    )
    .unwrap();
    assert_eq!(level(&f), Level::Deny);
}

#[test]
fn a_decision_option_neither_chosen_nor_rejected_lacks_context() {
    let (mut f, _) = base();
    let d = f.decision("CORE", 1);
    f.spec
        .decisions
        .get_mut(&d)
        .unwrap()
        .options
        .insert(OptionKey("third".into()), fixtures::option("A third way."));
    f.save();
    let found = f.check();
    assert_eq!(codes(&found), vec![Code::MissingContext]);
    assert!(
        found[0].message.contains("why option `third` was rejected"),
        "{}",
        found[0].message
    );
}

#[test]
fn a_level_longer_than_its_maximum_or_shorter_than_its_minimum_is_a_warning() {
    let (mut f, need) = base();
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    // A requirement takes half the built-in 60 words of a summary.
    let words = |n: usize| vec!["word"; n].join(" ");
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .summary = words(30);
    f.save();
    assert_eq!(codes(&f.check()), vec![]);
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .summary = words(31);
    f.save();
    let found = f.check();
    assert_eq!(codes(&found), vec![Code::ContextLength]);
    assert!(
        found[0]
            .message
            .contains("31 words, more than its maximum of 30")
    );
    std::fs::write(
        f.root().join("spottor.toml"),
        "[context.kinds.requirement]\nsummary = { min = 40, max = 50 }\n",
    )
    .unwrap();
    let found = f.check();
    assert_eq!(codes(&found), vec![Code::ContextLength]);
    assert!(
        found[0]
            .message
            .contains("31 words, fewer than its minimum of 40")
    );
}

#[test]
fn code_blocks_do_not_count_toward_a_level() {
    let (mut f, need) = base();
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    let block = format!("```toml\n{}\n```", vec!["key = 1"; 40].join("\n"));
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .summary = format!("A short summary.\n\n{block}\n\n- a list item");
    f.save();
    assert_eq!(codes(&f.check()), vec![]);
}

#[test]
fn a_reference_to_no_item_is_an_error() {
    let (mut f, need) = base();
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .refs
        .push(ContextRef {
            item: "CORE-D009".parse().unwrap(),
            revision: Revision::of(&serde_json::json!("x")),
            quote: None,
        });
    f.save();
    let found = f.check();
    assert_eq!(codes(&found), vec![Code::ContextRefUnknown]);
    assert_eq!(Code::ContextRefUnknown.default_level(), Level::Deny);
    assert!(found[0].message.contains("CORE-D009"));
}

const REPORT: &str = r#"{
  "title": "A report",
  "status": {"proposed": {"since": "2026-11-25"}},
  "context": {"summary": "What was measured."},
  "file": "finding.md",
  "grade": {"confidence": "medium", "review": {"date": "2027-01-01"}},
  "content": "000000000000"
}"#;

#[test]
fn a_quote_the_report_no_longer_holds_is_an_error() {
    let (mut f, need) = base();
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .refs
        .push(ContextRef {
            item: "EV-001".parse().unwrap(),
            revision: Revision::of(&serde_json::json!("x")),
            quote: Some("The check took 40 ms\non a warm cache.".into()),
        });
    f.save();
    f.write_raw("reports/001.json", REPORT);
    f.write_raw(
        "reports/finding.md",
        "# Finding\n\nThe check took 40   ms on a warm\ncache. It was slower cold.\n",
    );
    let quoted = |f: &Fixture| codes(&f.check()).contains(&Code::QuoteNotFound);
    assert!(!quoted(&f));
    f.write_raw("reports/finding.md", "# Finding\n\nThe check took 90 ms.\n");
    let found = f.check();
    assert!(quoted(&f), "{found:?}");
    assert_eq!(Code::QuoteNotFound.default_level(), Level::Deny);
}
