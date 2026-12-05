//! The write transaction: refusing a new error, dry runs, write records, ceilings, the lock.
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

use fixtures::{Fixture, code, n, now, today};
use spottor::diag::{Code, Registry};
use spottor::model::history::{Author, Mode, Rung, WriteAct};
use spottor::model::id::{AreaId, ItemId};
use spottor::model::link::ParentId;
use spottor::model::setup::FORMAT_VERSION;
use spottor::store::{Config, LockGuard};
use spottor::write::{Touch, Transaction, TxError, Writer};

fn writer(mode: Option<Mode>) -> Writer {
    Writer {
        date: today(),
        mode,
        author: Author::Agent {
            name: "claude".into(),
            model: "test".into(),
            acting_for: "nikessel".into(),
        },
        loosen: false,
        why: None,
        release: None,
    }
}

fn fixture() -> Fixture {
    let mut f = Fixture::new();
    f.area("CORE", &[]);
    f.area("OTHER", &[]);
    let g = f.group(901);
    let need = f.need(901, &[g]);
    f.requirement("CORE", 1, ParentId::Need(need), &[]);
    f.decision("OTHER", 1);
    f.save();
    f
}

/// A change that makes CORE-R001 cite OTHER-D001, which CORE may not depend on.
fn cite_across(spec: &mut spottor::model::Spec) -> Result<Vec<Touch>, spottor::write::ChangeError> {
    let r = AreaId::new(code("CORE"), n(1));
    let d = AreaId::new(code("OTHER"), n(1));
    let decision = spec
        .decisions
        .get(&d)
        .ok_or_else(|| spottor::write::ChangeError::NoSuchItem(ItemId::Decision(d.clone())))?;
    let pin = spottor::model::link::Pin::at(spottor::model::kinds::Item::revision(decision));
    spec.requirements
        .get_mut(&r)
        .unwrap()
        .cites
        .decisions
        .insert(d, pin);
    Ok(vec![Touch::Item(ItemId::Requirement(r), WriteAct::Linked)])
}

#[test]
fn a_write_that_adds_an_error_is_refused_and_nothing_is_written() {
    let f = fixture();
    let before = f.read("areas/CORE/requirements/001.json");
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap();
    let err = tx
        .apply(&writer(None), cite_across)
        .unwrap()
        .check(today())
        .unwrap_err();
    match err {
        TxError::Refused(new) => {
            assert_eq!(new.len(), 1);
            assert_eq!(new[0].diagnostic.code, Code::CitationAcrossAreas);
        }
        other => panic!("not refused: {other}"),
    }
    assert_eq!(f.read("areas/CORE/requirements/001.json"), before);
    assert!(!f.repo().lock_path().exists(), "the lock is released");
}

#[test]
fn an_error_already_there_does_not_block_another_write() {
    let mut f = fixture();
    let missing: spottor::model::id::NeedId = "NEED-909".parse().unwrap();
    f.requirement("CORE", 2, ParentId::Need(missing), &[]);
    f.save();
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap();
    let id = spottor::model::id::GroupId::new(n(902));
    let written = tx
        .apply(&writer(None), |spec| {
            spec.groups.insert(
                id,
                spottor::model::kinds::Group {
                    core: spottor::model::kinds::Core::proposed("Two".into(), today()),
                    description: "Others.".into(),
                },
            );
            Ok(vec![Touch::Item(id.into(), WriteAct::Created)])
        })
        .unwrap()
        .check(today())
        .unwrap()
        .commit()
        .unwrap();
    assert_eq!(
        written.files,
        vec![std::path::PathBuf::from("spec/groups/902.json")]
    );
}

#[test]
fn a_second_error_with_the_code_and_subject_of_one_already_there_is_refused() {
    let mut f = fixture();
    f.decision("OTHER", 2);
    // CORE-R001 already cites across areas once.
    cite_across(&mut f.spec).unwrap();
    f.save();
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap();
    let err = tx
        .apply(&writer(None), |spec| {
            let r = AreaId::new(code("CORE"), n(1));
            let d = AreaId::new(code("OTHER"), n(2));
            let pin = spottor::model::link::Pin::at(spottor::model::kinds::Item::revision(
                &spec.decisions[&d],
            ));
            spec.requirements
                .get_mut(&r)
                .unwrap()
                .cites
                .decisions
                .insert(d, pin);
            Ok(vec![Touch::Item(ItemId::Requirement(r), WriteAct::Linked)])
        })
        .unwrap()
        .check(today())
        .unwrap_err();
    match err {
        TxError::Refused(new) => {
            assert_eq!(new.len(), 1);
            assert_eq!(new[0].diagnostic.code, Code::CitationAcrossAreas);
        }
        other => panic!("not refused: {other}"),
    }
}

#[test]
fn a_write_records_date_act_mode_and_author() {
    let f = fixture();
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap();
    let r: ItemId = "CORE-R001".parse().unwrap();
    let rr = r.clone();
    tx.apply(&writer(None), move |spec| {
        spec.core_mut(&rr).unwrap().context.overview = "Because.".into();
        Ok(vec![Touch::Item(rr, WriteAct::Amended)])
    })
    .unwrap()
    .check(today())
    .unwrap()
    .commit()
    .unwrap();
    let spec = f.loaded().spec;
    let writes = &spec.item(&r).unwrap().core().writes;
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].act, WriteAct::Amended);
    assert_eq!(
        writes[0].mode,
        Mode::Autonomous,
        "no mode named: the setup's default"
    );
    assert!(
        matches!(&writes[0].author, Author::Agent { acting_for, .. } if acting_for == "nikessel")
    );
}

#[test]
fn a_write_naming_the_mode_of_an_old_record_is_refused() {
    let f = fixture();
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap();
    let r: ItemId = "CORE-R001".parse().unwrap();
    let old: Mode = "before:recommend:agent_first".parse().unwrap();
    let err = tx
        .apply(&writer(Some(old)), |_| {
            Ok(vec![Touch::Item(r, WriteAct::Amended)])
        })
        .unwrap_err();
    assert!(matches!(err, TxError::OldMode { .. }), "{err}");
}

#[test]
fn a_write_above_its_ceiling_is_refused() {
    let mut f = fixture();
    f.spec
        .areas
        .get_mut(&code("CORE"))
        .unwrap()
        .area
        .autonomy
        .ceiling = Some(Rung::Recommend);
    f.save();
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap();
    let r: ItemId = "CORE-R001".parse().unwrap();
    let err = tx
        .apply(&writer(Some(Mode::Autonomous)), |_| {
            Ok(vec![Touch::Item(r, WriteAct::Amended)])
        })
        .unwrap_err();
    assert!(
        matches!(
            err,
            TxError::AboveCeiling {
                ceiling: Rung::Recommend,
                ..
            }
        ),
        "{err}"
    );
}

#[test]
fn a_dry_run_shows_the_diff_and_writes_nothing() {
    let f = fixture();
    let before = f.read("areas/CORE/requirements/001.json");
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    let _held = LockGuard::acquire(&f.repo().lock_path()).unwrap();
    // A dry run takes no lock, so it runs while another run holds it.
    let tx = Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, true, now()).unwrap();
    let r: ItemId = "CORE-R001".parse().unwrap();
    let written = tx
        .apply(&writer(None), move |spec| {
            spec.core_mut(&r).unwrap().title = "Renamed".into();
            Ok(vec![Touch::Item(r, WriteAct::Amended)])
        })
        .unwrap()
        .check(today())
        .unwrap()
        .commit()
        .unwrap();
    assert!(
        written
            .diff
            .contains("--- a/spec/areas/CORE/requirements/001.json"),
        "{}",
        written.diff
    );
    assert!(
        written.diff.contains("+  \"title\": \"Renamed\","),
        "{}",
        written.diff
    );
    assert_eq!(f.read("areas/CORE/requirements/001.json"), before);
}

#[test]
fn a_write_while_the_lock_is_held_is_refused_at_once() {
    let f = fixture();
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    let _held = LockGuard::acquire(&f.repo().lock_path()).unwrap();
    let err =
        Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()).unwrap_err();
    assert!(matches!(err, TxError::Lock(_)), "{err}");
}

#[test]
fn a_spec_in_a_newer_compatible_format_is_not_written() {
    let f = fixture();
    let text = f.read("spec.json").replace(
        &format!("\"version\": \"{FORMAT_VERSION}\""),
        "\"version\": \"0.2.9\"",
    );
    f.write_raw("spec.json", &text);
    let config = Config::load(&f.repo(), &f.spec_dir()).unwrap();
    let registry = Registry::standard();
    match Transaction::open(&f.repo(), &f.spec_dir(), &config, &registry, false, now()) {
        Err(TxError::NewerFormat(v)) => assert_eq!(v.to_string(), "0.2.9"),
        Err(other) => panic!("refused for another reason: {other}"),
        Ok(_) => panic!("opened a newer minor format for writing"),
    }
    assert_eq!(f.read("spec.json"), text);
}
