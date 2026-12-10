//! The controlled language: each check on a fixture spec that triggers it and one that does not,
//! and the commands `lint-text`, `term` and `word` through the binary.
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

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use fixtures::{Fixture, code};
use spottor::diag::{Code, Diagnostic, Group, Subject};
use spottor::model::dictionary::{Term, TermKind, TermStatus};
use spottor::model::id::{ItemId, NeedId, RequirementId};
use spottor::model::link::{ParentId, TermName};

fn base() -> (Fixture, NeedId) {
    let mut f = Fixture::new();
    f.area("CORE", &[]);
    f.area("OTHER", &[]);
    let g = f.group(901);
    let need = f.need(901, &[g]);
    (f, need)
}

fn requirement(f: &mut Fixture, need: NeedId, statement: &str) -> RequirementId {
    let r = f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.spec.requirements.get_mut(&r).unwrap().statement = statement.into();
    r
}

fn noun(plural: &str, definition: &str) -> Term {
    Term {
        kind: TermKind::Noun {
            plural: Some(plural.into()),
        },
        definition: definition.into(),
        status: TermStatus::Approved,
    }
}

/// The language diagnostics of the fixture, saved first.
fn lang(f: &Fixture) -> Vec<Diagnostic> {
    f.save();
    f.check()
        .into_iter()
        .filter(|d| d.code.groups().contains(&Group::Lang))
        .collect()
}

fn lang_codes(f: &Fixture) -> Vec<Code> {
    lang(f).iter().map(|d| d.code).collect()
}

/// Name a vocabulary file in the configuration and write these words to it.
fn vocabulary(f: &Fixture, words: &[&str]) {
    fs::write(
        f.root().join("spottor.toml"),
        "[spec]\nvocabulary = \"words.json\"\n",
    )
    .unwrap();
    let words: Vec<String> = words.iter().map(|w| format!("\"{w}\"")).collect();
    fs::write(
        f.root().join("words.json"),
        format!("{{\"words\": [{}]}}\n", words.join(", ")),
    )
    .unwrap();
}

#[test]
fn a_word_in_no_dictionary_and_no_vocabulary_is_an_error() {
    let (mut f, need) = base();
    let r = requirement(&mut f, need, "fixture SHALL frob each spike.");
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::UnknownWord]
    );
    assert!(found[0].message.contains("`frob`"), "{found:?}");
    assert_eq!(found[0].subject, Subject::Item(ItemId::Requirement(r)));
    // A plain word of the vocabulary, or a term with its inflections, is known.
    vocabulary(&f, &["frob"]);
    assert_eq!(lang_codes(&f), vec![]);
    vocabulary(&f, &[]);
    f.spec.dictionary.insert(
        TermName::parse("frob").unwrap(),
        Term {
            kind: TermKind::Verb {
                third: "frobs".into(),
                past: "frobbed".into(),
                past_participle: "frobbed".into(),
                gerund: "frobbing".into(),
            },
            definition: "To do it.".into(),
            status: TermStatus::Approved,
        },
    );
    let id = f.spec.requirements.keys().next().unwrap().clone();
    f.spec.requirements.get_mut(&id).unwrap().statement =
        "WHEN fixture frobs it, fixture SHALL do it.".into();
    f.spec.requirements.get_mut(&id).unwrap().cites.terms = [(
        TermName::parse("frob").unwrap(),
        f.spec.dictionary[&TermName::parse("frob").unwrap()].revision(),
    )]
    .into();
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn ids_numbers_code_and_quoted_literals_are_not_words() {
    let (mut f, need) = base();
    requirement(
        &mut f,
        need,
        "fixture SHALL do it in 1.5 or 10,000 of `frob` as \"zork\" per NEED-901.",
    );
    assert_eq!(
        lang_codes(&f),
        vec![Code::JoinedActs],
        "only the `or` is found"
    );
}

#[test]
fn a_statement_over_the_word_limit_is_an_error() {
    let (mut f, need) = base();
    f.spec.file.settings.word_limit = 8;
    requirement(&mut f, need, "fixture SHALL do it.");
    assert_eq!(lang_codes(&f), vec![]);
    f.spec.file.settings.word_limit = 3;
    let found: Vec<_> = lang(&f)
        .into_iter()
        .filter(|d| matches!(d.subject, Subject::Item(ItemId::Requirement(_))))
        .collect();
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::TooManyWords]
    );
    assert!(found[0].message.contains("4 words"), "{found:?}");
}

#[test]
fn a_requirement_off_the_pattern_of_a_requirement_is_an_error() {
    let (mut f, need) = base();
    let r = requirement(&mut f, need, "IF it is so, fixture SHALL do it.");
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::NotRequirementPattern]
    );
    assert!(found[0].message.contains("IF goes with THEN"), "{found:?}");
    f.spec.requirements.get_mut(&r).unwrap().statement =
        "WHERE it is so, WHILE it is, IF it is not, THEN fixture SHALL NOT do it.".into();
    assert_eq!(lang_codes(&f), vec![]);
}

/// The fixture with its need's statement set.
fn need_says(statement: &str) -> (Fixture, NeedId) {
    let mut f = Fixture::new();
    let g = f.group(901);
    let need = f.need(901, &[g]);
    f.spec.needs.get_mut(&need).unwrap().statement = statement.into();
    (f, need)
}

#[test]
fn a_need_says_which_group_needs_its_subject_to_do_what() {
    for ok in [
        "A group 901 needs fixture to do it.",
        "The group 901 needs fixture never to do it.",
        "WHEN a need is so, group 901 need fixture not to do it.",
        "WHERE it is so, IF it is not, THEN a group 901 needs fixture to do it.",
    ] {
        let (f, _) = need_says(ok);
        assert_eq!(lang_codes(&f), vec![], "{ok}");
    }
    for (bad, why) in [
        ("It is so.", "`need` or `needs`"),
        ("fixture SHALL do it.", "no SHALL"),
        ("A group 901 needs fixture SHALL do it.", "no SHALL"),
        ("A group 901 needs fixture do it.", "`to`"),
        (
            "A group 901 needs fixture to do it WHEN it is so.",
            "before the user group",
        ),
    ] {
        let (f, _) = need_says(bad);
        let found = lang(&f);
        assert_eq!(
            found.iter().map(|d| d.code).collect::<Vec<_>>(),
            vec![Code::NotNeedPattern],
            "{bad}"
        );
        assert!(found[0].message.contains(why), "{bad}: {found:?}");
    }
}

#[test]
fn a_need_names_a_user_group_the_spec_declares() {
    let (mut f, need) = need_says("A spike needs fixture to do it.");
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::UndeclaredStakeholder]
    );
    assert!(found[0].message.contains("`A spike`"), "{found:?}");
    assert!(
        found[0].help.as_deref().unwrap().contains("group 901"),
        "{found:?}"
    );
    // A retired group is no longer declared.
    f.spec.needs.get_mut(&need).unwrap().statement = "A group 901 needs fixture to do it.".into();
    assert_eq!(lang_codes(&f), vec![]);
    let g = *f.spec.groups.keys().next().unwrap();
    f.spec.groups.get_mut(&g).unwrap().core.status =
        serde_json::from_str(r#"{"retired": {"since": "2026-12-01", "cause": "deleted"}}"#)
            .unwrap();
    f.save();
    // Saving writes the retired file; the live one is left to remove.
    fs::remove_file(f.root().join("spec/groups/901.json")).unwrap();
    let codes: Vec<Code> = f.check().iter().map(|d| d.code).collect();
    assert!(codes.contains(&Code::UndeclaredStakeholder), "{codes:?}");
}

#[test]
fn a_need_names_the_product_or_a_declared_system_as_its_subject() {
    let (mut f, need) = need_says("A group 901 needs the spike to do it.");
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::UndeclaredSubject]
    );
    assert!(
        found[0].help.as_deref().unwrap().contains("fixture"),
        "{found:?}"
    );
    f.spec.file.subjects.systems = vec!["spike".into()];
    assert_eq!(lang_codes(&f), vec![]);
    f.spec.needs.get_mut(&need).unwrap().statement =
        "A group 901 needs the fixture to do it.".into();
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::UndeclaredSubject]
    );
    assert_eq!(
        found[0].help.as_deref(),
        Some("write `fixture`"),
        "{found:?}"
    );
}

#[test]
fn a_subject_the_spec_does_not_declare_is_an_error() {
    let (mut f, need) = base();
    let r = requirement(&mut f, need, "the spike SHALL do it.");
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::UndeclaredSubject]
    );
    assert!(
        found[0].help.as_deref().unwrap().contains("fixture"),
        "{found:?}"
    );
    f.spec.requirements.get_mut(&r).unwrap().statement = "the fixture SHALL do it.".into();
    assert_eq!(lang_codes(&f), vec![Code::UndeclaredSubject]);
    // A system is declared as a term of kind system, or in the setup's subjects.
    f.spec
        .areas
        .get_mut(&code("CORE"))
        .unwrap()
        .dictionary
        .insert(
            TermName::parse("index").unwrap(),
            Term {
                kind: TermKind::System,
                definition: "The one that does it.".into(),
                status: TermStatus::Approved,
            },
        );
    let pins = &mut f.spec.requirements.get_mut(&r).unwrap().cites.terms;
    pins.insert(
        TermName::parse("index").unwrap(),
        f.spec.areas[&code("CORE")].dictionary[&TermName::parse("index").unwrap()].revision(),
    );
    f.spec.requirements.get_mut(&r).unwrap().statement = "the index SHALL do it.".into();
    assert_eq!(lang_codes(&f), vec![]);
    f.spec.file.subjects.systems = vec!["spike".into()];
    f.spec.requirements.get_mut(&r).unwrap().statement = "The spike SHALL do it.".into();
    f.spec.requirements.get_mut(&r).unwrap().cites.terms.clear();
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn a_subject_an_area_declares_holds_in_that_area_alone() {
    let (mut f, need) = base();
    f.spec.areas.get_mut(&code("OTHER")).unwrap().area.subjects = vec!["ledger".into()];
    let r = requirement(&mut f, need, "the ledger SHALL do it.");
    // Declared by another area: an error, as if nothing declared it.
    assert!(lang_codes(&f).contains(&Code::UndeclaredSubject));
    // Declared by its own area, in `area.json`.
    f.spec.areas.get_mut(&code("CORE")).unwrap().area.subjects = vec!["ledger".into()];
    assert_eq!(lang_codes(&f), vec![]);
    // A subject the area does not declare is an error that lists the area's and the spec's.
    f.spec.file.subjects.systems = vec!["index".into()];
    f.spec.requirements.get_mut(&r).unwrap().statement = "the spike SHALL do it.".into();
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::UndeclaredSubject]
    );
    let help = found[0].help.as_deref().unwrap();
    for name in ["fixture", "the index", "the ledger", "area.json"] {
        assert!(help.contains(name), "{name}: {help}");
    }
}

#[test]
fn a_response_that_joins_two_acts_is_a_warning_unless_the_item_allows_it() {
    let (mut f, need) = base();
    let r = requirement(&mut f, need, "fixture SHALL do it and do it again.");
    assert_eq!(lang_codes(&f), vec![Code::JoinedActs]);
    // `and` in a clause is no second act.
    f.spec.requirements.get_mut(&r).unwrap().statement =
        "WHEN this and that, fixture SHALL do it.".into();
    assert_eq!(lang_codes(&f), vec![]);
    f.spec.requirements.get_mut(&r).unwrap().statement = "fixture SHALL do it or not.".into();
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .allow
        .insert(
            Code::JoinedActs,
            spottor::model::text::NonEmptyText::new("The two are one aim.").unwrap(),
        )
        .unwrap();
    assert_eq!(lang_codes(&f), vec![]);
    // A need's response, what follows `to`, is held to one act as well.
    f.spec.needs.get_mut(&need).unwrap().statement =
        "A group 901 needs fixture to do it and do it again.".into();
    assert_eq!(lang_codes(&f), vec![Code::JoinedActs]);
}

#[test]
fn a_modal_word_in_a_statement_is_an_error() {
    let (mut f, need) = base();
    let r = requirement(&mut f, need, "fixture SHALL do what it can.");
    assert_eq!(lang_codes(&f), vec![Code::ModalWord]);
    f.spec.requirements.get_mut(&r).unwrap().statement = "fixture MUST do it.".into();
    assert!(lang_codes(&f).contains(&Code::ModalWord));
    // A ruling may hold a modal word.
    f.spec.requirements.get_mut(&r).unwrap().statement = "fixture SHALL do it.".into();
    let d = f.decision("CORE", 1);
    f.spec.decisions.get_mut(&d).unwrap().ruling = "It can do so.".into();
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn a_vague_word_in_a_statement_is_a_warning() {
    let (mut f, need) = base();
    vocabulary(&f, &["fast"]);
    let r = requirement(&mut f, need, "fixture SHALL do it fast.");
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::VagueWord]
    );
    assert!(found[0].message.contains("`fast`"));
    f.spec.requirements.get_mut(&r).unwrap().statement = "fixture SHALL do it.".into();
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn a_term_only_another_area_defines_is_an_error() {
    let (mut f, need) = base();
    f.spec
        .areas
        .get_mut(&code("OTHER"))
        .unwrap()
        .dictionary
        .insert(
            TermName::parse("ledger").unwrap(),
            noun("ledgers", "Where it is."),
        );
    let r = requirement(&mut f, need, "fixture SHALL do the ledgers.");
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::TermOfAnotherArea]
    );
    assert!(found[0].message.contains("OTHER"), "{found:?}");
    // Its own area may define it too, and then reads its own.
    let mine = noun("ledgers", "Where it is here.");
    let rev = mine.revision();
    f.spec
        .areas
        .get_mut(&code("CORE"))
        .unwrap()
        .dictionary
        .insert(TermName::parse("ledger").unwrap(), mine);
    f.spec.requirements.get_mut(&r).unwrap().cites.terms =
        [(TermName::parse("ledger").unwrap(), rev)].into();
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn a_normative_keyword_in_prose_is_a_warning() {
    let (mut f, need) = base();
    let r = requirement(&mut f, need, "fixture SHALL do it.");
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .summary = "It MUST be so, and nothing else is checked here: zork.".into();
    assert_eq!(lang_codes(&f), vec![Code::NormativeInProse]);
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .summary = "It must be so.".into();
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn a_spec_may_define_a_built_in_term_again() {
    let (mut f, need) = base();
    let r = requirement(&mut f, need, "fixture SHALL do each spike.");
    assert_eq!(lang_codes(&f), vec![]);
    // The spec's own definition is the one its statements read, and record.
    let own = noun("spikes", "It is its own.");
    let rev = own.revision();
    f.spec
        .dictionary
        .insert(TermName::parse("spike").unwrap(), own);
    assert_eq!(lang_codes(&f), vec![Code::UnrecordedTerm]);
    assert_eq!(
        spottor::lang::used_terms(&f.spec, &ItemId::Requirement(r.clone())),
        Some([(TermName::parse("spike").unwrap(), rev)].into())
    );
    spottor::lang::record_terms(&mut f.spec, &ItemId::Requirement(r));
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn a_new_definition_makes_each_item_using_the_term_due() {
    let (mut f, need) = base();
    f.spec.dictionary.insert(
        TermName::parse("ledger").unwrap(),
        noun("ledgers", "Where it is."),
    );
    let r = requirement(&mut f, need, "fixture SHALL do the ledger.");
    let id = ItemId::Requirement(r.clone());
    spottor::lang::record_terms(&mut f.spec, &id);
    assert_eq!(lang_codes(&f), vec![]);
    assert_eq!(spottor::lang::stale_terms(&f.spec, &id), vec![]);
    f.spec
        .dictionary
        .get_mut(&TermName::parse("ledger").unwrap())
        .unwrap()
        .definition = "Where it was.".into();
    let stale = spottor::lang::stale_terms(&f.spec, &id);
    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].name, TermName::parse("ledger").unwrap());
    let found = lang(&f);
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::TermRedefined]
    );
    assert_eq!(found[0].subject, Subject::Item(id.clone()));
    // A deferred review holds the warning back.
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .deferrals
        .push(spottor::model::point::Deferral {
            act: spottor::model::point::Act::Review,
            until: spottor::model::point::Point::Date("2099-01-01".parse().unwrap()),
            reason: "It waits for the first users.".parse().unwrap(),
        });
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn a_new_definition_leaves_a_retired_item_alone() {
    let (mut f, need) = base();
    f.spec.dictionary.insert(
        TermName::parse("ledger").unwrap(),
        noun("ledgers", "Where it is."),
    );
    let r = requirement(&mut f, need, "fixture SHALL do the ledger.");
    let id = ItemId::Requirement(r.clone());
    spottor::lang::record_terms(&mut f.spec, &id);
    f.spec.requirements.get_mut(&r).unwrap().core.status =
        spottor::model::lifecycle::Lifecycle::Retired {
            since: fixtures::today(),
            cause: spottor::model::lifecycle::RetireCause::Deleted,
        };
    f.spec
        .dictionary
        .get_mut(&TermName::parse("ledger").unwrap())
        .unwrap()
        .definition = "Where it was.".into();
    // No review can be recorded on a retired item, so nothing is due.
    assert_eq!(lang_codes(&f), vec![]);
}

#[test]
fn a_deprecated_term_in_use_is_a_warning_that_names_its_replacement() {
    let (mut f, need) = base();
    f.spec.dictionary.insert(
        TermName::parse("ledger").unwrap(),
        noun("ledgers", "Where it is."),
    );
    f.spec.dictionary.insert(
        TermName::parse("book").unwrap(),
        noun("books", "Where it is."),
    );
    let r = requirement(&mut f, need, "fixture SHALL do the ledgers.");
    spottor::lang::record_terms(&mut f.spec, &ItemId::Requirement(r.clone()));
    f.spec
        .requirements
        .get_mut(&r)
        .unwrap()
        .core
        .context
        .summary = "The ledger is it.".into();
    assert_eq!(lang_codes(&f), vec![]);
    f.spec
        .dictionary
        .get_mut(&TermName::parse("ledger").unwrap())
        .unwrap()
        .status = TermStatus::Deprecated {
        replacement: TermName::parse("book").unwrap(),
    };
    let found = lang(&f);
    // In the statement and in the prose; the definition did not change, so nothing is due.
    assert_eq!(
        found.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![Code::DeprecatedTerm, Code::DeprecatedTerm]
    );
    assert!(found[0].message.contains("use `book` instead"), "{found:?}");
    // A replacement that is no term is an error of the dictionary.
    f.spec
        .dictionary
        .get_mut(&TermName::parse("ledger").unwrap())
        .unwrap()
        .status = TermStatus::Deprecated {
        replacement: TermName::parse("tome").unwrap(),
    };
    assert!(lang_codes(&f).contains(&Code::UnknownReplacement));
}

#[test]
fn an_unreadable_vocabulary_is_an_error() {
    let (f, _) = base();
    vocabulary(&f, &[]);
    fs::write(f.root().join("words.json"), "{\"words\": 3}").unwrap();
    assert_eq!(lang_codes(&f), vec![Code::VocabularyUnreadable]);
}

#[test]
fn an_unreadable_vocabulary_holds_back_only_unknown_words() {
    let (mut f, need) = base();
    requirement(&mut f, need, "fixture SHALL do what it can with zorblat.");
    vocabulary(&f, &[]);
    fs::write(f.root().join("words.json"), "{\"words\": 3}").unwrap();
    assert_eq!(
        lang_codes(&f),
        vec![Code::VocabularyUnreadable, Code::ModalWord]
    );
}

// The binary.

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

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let o = spottor(dir, args);
    assert!(o.status.success(), "{args:?}: {}", text(&o));
    text(&o)
}

/// A repository with a spec `Demo`, area CORE, a group, a need, and a vocabulary file.
fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let o = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(d.path())
        .output()
        .expect("run git init");
    assert!(o.status.success(), "{}", text(&o));
    ok(
        d.path(),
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
    let toml = fs::read_to_string(d.path().join("spottor.toml")).unwrap();
    let toml = toml.replace("[spec]\n", "[spec]\nvocabulary = \"words.json\"\n");
    fs::write(d.path().join("spottor.toml"), toml).unwrap();
    fs::write(d.path().join("words.json"), "{\"words\": [\"ledger\"]}\n").unwrap();
    ok(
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
            "low",
        ],
    );
    ok(
        d.path(),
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
    ok(
        d.path(),
        &[
            "new",
            "need",
            "--context",
            "It is here for the test.",
            "--title",
            "N",
            "--statement",
            "An author needs Demo to do it.",
            "--serves",
            "GROUP-001=high/likely@2027-01-25",
        ],
    );
    d
}

fn new_requirement(dir: &Path, statement: &str) -> Output {
    spottor(
        dir,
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
            statement,
            "--parent",
            "NEED-001",
            "--risk",
            "low",
            "--lock-in",
            "patch",
            "--enforcer",
            "construction",
        ],
    )
}

#[test]
fn lint_text_checks_one_text_and_writes_nothing() {
    let d = repo();
    let before = fs::read_dir(d.path().join("spec")).unwrap().count();
    let o = spottor(d.path(), &["lint-text", "Demo SHALL zork the ledger."]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(
        text(&o).contains("L001") && text(&o).contains("`zork`"),
        "{}",
        text(&o)
    );
    let o = spottor(
        d.path(),
        &["lint-text", "--area", "CORE", "Demo SHALL do the ledger."],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    let o = spottor(
        d.path(),
        &["lint-text", "--as", "prose", "It zorks, as it MUST."],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(text(&o).contains("L011"), "{}", text(&o));
    assert_eq!(fs::read_dir(d.path().join("spec")).unwrap().count(), before);
}

#[test]
fn a_write_that_adds_a_language_error_is_refused() {
    let d = repo();
    let o = new_requirement(d.path(), "Demo SHALL zork it.");
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("L001"), "{}", text(&o));
    assert!(
        !d.path()
            .join("spec/areas/CORE/requirements/001.json")
            .exists()
    );
}

#[test]
fn a_term_redefined_through_the_command_makes_its_users_due() {
    let d = repo();
    ok(
        d.path(),
        &[
            "term",
            "add",
            "spool",
            "--kind",
            "noun",
            "--plural",
            "spools",
            "--definition",
            "Where it is.",
            "--area",
            "CORE",
        ],
    );
    let area = fs::read_to_string(d.path().join("spec/areas/CORE/dictionary.json")).unwrap();
    assert!(area.contains("\"spools\""), "{area}");
    // The write is recorded on the area with its mode and author.
    let setup = fs::read_to_string(d.path().join("spec/areas/CORE/area.json")).unwrap();
    assert!(
        setup.contains("\"amended\"") && setup.contains("tester"),
        "{setup}"
    );
    // A new requirement records the revision of the term it uses.
    let o = new_requirement(d.path(), "Demo SHALL do the spools.");
    assert!(o.status.success(), "{}", text(&o));
    let req = fs::read_to_string(d.path().join("spec/areas/CORE/requirements/001.json")).unwrap();
    assert!(
        req.contains("\"terms\"") && req.contains("\"spool\""),
        "{req}"
    );
    assert_eq!(
        spottor(d.path(), &["check", "--deny-warnings"])
            .status
            .code(),
        Some(0)
    );
    ok(
        d.path(),
        &[
            "term",
            "define",
            "spool",
            "--definition",
            "Where it was.",
            "--area",
            "CORE",
        ],
    );
    let o = spottor(d.path(), &["check"]);
    assert!(
        text(&o).contains("L009") && text(&o).contains("CORE-R001"),
        "{}",
        text(&o)
    );
}

#[test]
fn a_term_deprecated_through_the_command_warns_with_its_replacement() {
    let d = repo();
    for name in ["spool", "reel"] {
        let plural = format!("{name}s");
        ok(
            d.path(),
            &[
                "term",
                "add",
                name,
                "--kind",
                "noun",
                "--plural",
                &plural,
                "--definition",
                "Where it is.",
            ],
        );
    }
    assert!(
        new_requirement(d.path(), "Demo SHALL do the spool.")
            .status
            .success()
    );
    let o = spottor(
        d.path(),
        &["term", "deprecate", "spool", "--replacement", "zork"],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    ok(
        d.path(),
        &["term", "deprecate", "spool", "--replacement", "reel"],
    );
    let o = spottor(d.path(), &["check"]);
    assert!(
        text(&o).contains("L008") && text(&o).contains("use `reel` instead"),
        "{}",
        text(&o)
    );
}

#[test]
fn term_add_refuses_a_flag_its_kind_does_not_have() {
    let d = repo();
    let o = spottor(
        d.path(),
        &[
            "term",
            "add",
            "spool",
            "--kind",
            "noun",
            "--gerund",
            "spooling",
            "--definition",
            "It.",
        ],
    );
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("--gerund"), "{}", text(&o));
    let o = spottor(
        d.path(),
        &[
            "--dry-run",
            "term",
            "add",
            "requirement",
            "--kind",
            "noun",
            "--definition",
            "Its own.",
        ],
    );
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("+  \"requirement\""), "{}", text(&o));
}

#[test]
fn word_adds_and_removes_plain_words_and_refuses_a_removal_still_in_use() {
    let d = repo();
    let o = spottor(d.path(), &["lint-text", "Demo SHALL zork it."]);
    assert_eq!(o.status.code(), Some(1));
    ok(d.path(), &["word", "add", "zork", "zorks"]);
    let o = spottor(d.path(), &["lint-text", "Demo SHALL zork it."]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(
        new_requirement(d.path(), "Demo SHALL zork it.")
            .status
            .success()
    );
    let o = spottor(d.path(), &["word", "remove", "zork"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("L001"), "{}", text(&o));
    ok(d.path(), &["word", "remove", "zorks"]);
    let words = fs::read_to_string(d.path().join("words.json")).unwrap();
    assert!(
        words.contains("\"zork\"") && !words.contains("\"zorks\""),
        "{words}"
    );
    let o = spottor(d.path(), &["word", "add", "two words"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn a_new_definition_makes_a_need_using_the_term_due() {
    use spottor::review::due::{Cause, Cited, Dueable, due};
    let (mut f, need) = base();
    f.spec.dictionary.insert(
        TermName::parse("ledger").unwrap(),
        noun("ledgers", "Where it is."),
    );
    f.spec.needs.get_mut(&need).unwrap().statement = "Each user keeps a ledger.".into();
    let id = ItemId::Need(need);
    spottor::lang::record_terms(&mut f.spec, &id);
    let today: jiff::civil::Date = "2026-11-26".parse().unwrap();
    let due_now = |f: &Fixture| -> Vec<Vec<Cause>> {
        due(&f.spec, today)
            .into_iter()
            .filter(|d| d.what == Dueable::Item(id.clone()))
            .map(|d| d.causes)
            .collect()
    };
    assert_eq!(due_now(&f), Vec::<Vec<Cause>>::new());
    f.spec
        .dictionary
        .get_mut(&TermName::parse("ledger").unwrap())
        .unwrap()
        .definition = "Where it was.".into();
    assert_eq!(
        due_now(&f),
        vec![vec![Cause::Changed {
            target: Cited::Term(TermName::parse("ledger").unwrap()),
            rephrased: false,
        }]]
    );
}
