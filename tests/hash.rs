//! Hashes as git would store them: in a SHA-256 repository, after git's filters, and kept in
//! spottor's own index in git's index format, so a file that looks unchanged is not read again.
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
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use spottor::anchor::hash::Format;
use spottor::anchor::index::Index;
use spottor::anchor::{resolver, selector::Target};
use spottor::diag::Code;
use spottor::store::Config;
use support::{Lab, git, text};

fn select_id(lab: &Lab, sel: &str) -> String {
    let repo = lab.fx.repo();
    let config = Config::load(&repo, &lab.fx.spec_dir()).unwrap();
    let res = resolver(&repo, &config).unwrap();
    res.select(&Target::parse(sel).unwrap()).unwrap().id.hex()
}

fn index_path(lab: &Lab) -> PathBuf {
    lab.root().join(".git/spottor/index")
}

/// The paths and ids git reads from spottor's index.
fn listed_by_git(lab: &Lab) -> Vec<(String, String)> {
    let o = Command::new("git")
        .args(["ls-files", "--stage"])
        .env("GIT_INDEX_FILE", index_path(lab))
        .current_dir(lab.root())
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(|l| {
            let (meta, path) = l.split_once('\t').unwrap();
            let id = meta.split_whitespace().nth(1).unwrap();
            (path.to_owned(), id.to_owned())
        })
        .collect()
}

/// Put another id in spottor's index for a file, the rest of its entry kept. The index's mtime is
/// set a second past the file's last change, so the entry is not one git would call racy.
fn plant(lab: &Lab, path: &str) {
    let mut index = Index::read(&index_path(lab), Format::Sha1)
        .unwrap()
        .expect("an index");
    index.entries.get_mut(path).expect("an entry").id = Format::Sha1.blob(b"planted\n");
    index.write(&index_path(lab)).unwrap();
    let changed = mtime(&lab.root().join(path));
    set_mtime(&index_path(lab), changed + Duration::from_secs(1));
}

fn mtime(path: &Path) -> SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}

fn set_mtime(path: &Path, to: SystemTime) {
    fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(to)
        .unwrap();
}

#[test]
fn a_sha256_repository_hashes_files_and_directories_as_git_does() {
    let lab = Lab::new();
    let root = lab.root();
    fs::remove_dir_all(root.join(".git")).unwrap();
    git(
        &root,
        &["init", "-q", "-b", "main", "--object-format=sha256"],
    );
    git(&root, &["config", "user.name", "tester"]);
    git(&root, &["config", "user.email", "tester@example.com"]);
    git(&root, &["config", "commit.gpgsign", "false"]);
    lab.write("src/lib.rs", "pub fn a() {}\n");
    lab.write("src/util/mod.rs", "pub fn util() {}\n");
    lab.commit();
    let file = select_id(&lab, "src/lib.rs");
    assert_eq!(file.len(), 64);
    assert_eq!(file, git(&root, &["hash-object", "src/lib.rs"]));
    for dir in ["src", "src/util"] {
        assert_eq!(
            select_id(&lab, &format!("{dir}/")),
            git(&root, &["rev-parse", &format!("HEAD:{dir}")]),
            "{dir}"
        );
    }
    let o = lab.anchor(&["--impl", "src/", "--impl", "src/lib.rs::a"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
    lab.write("src/util/mod.rs", "pub fn util() { 1; }\n");
    assert_eq!(lab.with(&[Code::AnchorDrift]).len(), 1);
}

#[test]
fn a_file_is_hashed_as_git_stores_it_after_its_filters() {
    let lab = Lab::new();
    let root = lab.root();
    lab.write(".gitattributes", "*.txt text eol=crlf\n*.id ident\n");
    lab.write("notes.txt", "one\r\ntwo\r\n");
    lab.write("v.id", "$Id: anything $\n");
    lab.commit();
    for f in ["notes.txt", "v.id"] {
        let raw = fs::read(root.join(f)).unwrap();
        let id = select_id(&lab, f);
        assert_eq!(id, git(&root, &["hash-object", f]), "{f}");
        assert_ne!(id, Format::Sha1.blob(&raw).hex(), "{f}");
    }
    // A part of a filtered file is cut from what git stores: its lines end in LF alone.
    assert_eq!(
        select_id(&lab, "notes.txt:2"),
        Format::Sha1.blob(b"two\n").hex()
    );
    // A change not staged is hashed the same way.
    lab.write("notes.txt", "one\r\ntwo\r\nthree\r\n");
    assert_eq!(
        select_id(&lab, "notes.txt"),
        git(&root, &["hash-object", "notes.txt"])
    );
    let o = lab.anchor(&["--impl", "notes.txt:1-2", "--impl", "notes.txt"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn spottors_index_holds_what_it_hashed_and_git_reads_it() {
    let lab = Lab::new();
    lab.write("src/util/mod.rs", "pub fn util() {}\n");
    lab.commit();
    // Not added to git: git's index has no hash of it.
    lab.write("src/new.rs", "pub fn new() {}\n");
    let o = lab.anchor(&["--impl", "src/new.rs", "--impl", "src/util/"]);
    assert!(o.status.success(), "{}", text(&o));
    let o = lab.run(&["check"]);
    assert!(o.status.success(), "{}", text(&o));
    let listed = listed_by_git(&lab);
    let new_id = git(&lab.root(), &["hash-object", "src/new.rs"]);
    assert!(
        listed.contains(&("src/new.rs".to_owned(), new_id)),
        "{listed:?}"
    );
    // A file git's index already has is taken from there, and not kept twice.
    assert!(
        !listed.iter().any(|(p, _)| p == "src/util/mod.rs"),
        "{listed:?}"
    );
}

#[test]
fn a_file_that_looks_unchanged_is_not_read_again() {
    let lab = Lab::new();
    lab.write("src/new.rs", "pub fn new() {}\n");
    let o = lab.anchor(&["--impl", "src/new.rs"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
    // The index is trusted: a planted id is what the next check compares.
    plant(&lab, "src/new.rs");
    assert_eq!(lab.with(&[Code::AnchorDrift]).len(), 1);
    // Written again, even with the same bytes, the file is read and hashed again. Its mtime is
    // moved on outright: two writes may fall in one tick of the file system's clock.
    let before = mtime(&lab.root().join("src/new.rs"));
    lab.write("src/new.rs", "pub fn new() {}\n");
    set_mtime(
        &lab.root().join("src/new.rs"),
        before + Duration::from_secs(2),
    );
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_change_to_gits_attributes_hashes_every_file_again() {
    let lab = Lab::new();
    lab.write("src/new.rs", "pub fn new() {}\n");
    let o = lab.anchor(&["--impl", "src/new.rs"]);
    assert!(o.status.success(), "{}", text(&o));
    plant(&lab, "src/new.rs");
    assert_eq!(lab.with(&[Code::AnchorDrift]).len(), 1);
    lab.write(".gitattributes", "*.md text\n");
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn an_unreadable_index_is_built_again_with_a_warning() {
    let lab = Lab::new();
    lab.write("src/new.rs", "pub fn new() {}\n");
    let o = lab.anchor(&["--impl", "src/new.rs"]);
    assert!(o.status.success(), "{}", text(&o));
    fs::write(index_path(&lab), b"DIRC not an index").unwrap();
    let warned = lab.with(&[Code::IndexProblem]);
    assert_eq!(warned.len(), 1, "{warned:?}");
    assert!(warned[0].message.contains("built again"), "{warned:?}");
    assert_eq!(lab.with(&[Code::AnchorDrift]), vec![]);
    let rebuilt = Index::read(&index_path(&lab), Format::Sha1)
        .unwrap()
        .expect("an index");
    assert!(rebuilt.entries.contains_key("src/new.rs"));
    assert_eq!(lab.with(&[Code::IndexProblem]), vec![]);
}

#[test]
fn gits_own_index_reads_in_versions_three_and_four() {
    let lab = Lab::new();
    let root = lab.root();
    for f in [
        "src/anchor/content.rs",
        "src/anchor/hash.rs",
        "src/lib.rs",
        "a.md",
    ] {
        lab.write(f, &format!("{f}\n"));
    }
    lab.commit();
    lab.write("later.rs", "intended\n");
    git(&root, &["add", "-N", "later.rs"]);
    git(&root, &["update-index", "--assume-unchanged", "a.md"]);
    for version in ["3", "4"] {
        git(&root, &["update-index", "--index-version", version]);
        let index = Index::read(&root.join(".git/index"), Format::Sha1)
            .unwrap()
            .expect("git's index");
        for f in ["src/anchor/content.rs", "src/anchor/hash.rs", "src/lib.rs"] {
            assert_eq!(
                index.entries[f].id.hex(),
                git(&root, &["rev-parse", &format!(":{f}")]),
                "{f} in version {version}"
            );
        }
        // Git does not vouch for a file only intended to be added, or assumed unchanged.
        assert!(!index.entries.contains_key("later.rs"), "{version}");
        assert!(!index.entries.contains_key("a.md"), "{version}");
    }
}
