//! Speed: a warm `check` of a spec of 500 items, alone and in a repository of 10,000 files.
//!
//! Each test times the binary the test run built: a debug build under `cargo test`, a release
//! build under `cargo test --release`. A warm run is the best of three after one run that warms
//! the file system cache. Run with `--nocapture` to see the times.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test helpers fail loudly

mod fixtures;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use fixtures::Fixture;
use spottor::model::link::ParentId;

const LIMIT: Duration = Duration::from_secs(1);

/// A spec of exactly 500 items: 5 groups, 45 needs, 300 requirements and 150 decisions in ten
/// areas, each requirement citing a decision; with its views rendered.
fn five_hundred_items() -> Fixture {
    let mut f = Fixture::new();
    let groups: Vec<_> = (1..=5).map(|i| f.group(i)).collect();
    let needs: Vec<_> = (1..=45)
        .map(|i| f.need(i, &[groups[(i as usize) % groups.len()]]))
        .collect();
    for a in 0..10u32 {
        let code = format!("AREA{a}");
        f.area(&code, &[]);
        let decisions: Vec<_> = (1..=15).map(|i| f.decision(&code, i)).collect();
        for i in 1..=30u32 {
            let need = needs[((a * 30 + i) as usize) % needs.len()];
            let r = f.requirement(&code, i, ParentId::Need(need), &[]);
            f.cite(&r, &decisions[(i as usize) % decisions.len()]);
        }
    }
    assert_eq!(f.spec.items().count(), 500);
    f.save();
    let o = run(&f.root(), &["render"]);
    assert!(o.0.success(), "render failed");
    f
}

/// 10,000 content files in 100 directories beside the spec.
fn ten_thousand_files(root: &Path) {
    for d in 0..100 {
        let dir = root.join("src").join(format!("m{d:02}"));
        fs::create_dir_all(&dir).unwrap();
        for i in 0..100 {
            fs::write(
                dir.join(format!("f{i:02}.rs")),
                format!("pub fn f{i}() {{}}\n"),
            )
            .unwrap();
        }
    }
}

fn run(dir: &Path, args: &[&str]) -> (std::process::ExitStatus, Duration) {
    let start = Instant::now();
    let o = Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .args(["--date", "2026-11-25"])
        .current_dir(dir)
        .env_remove("SPOTTOR_AGENT")
        .env("NO_COLOR", "1")
        .output()
        .expect("run spottor");
    let took = start.elapsed();
    assert!(
        o.status.success(),
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    (o.status, took)
}

/// The best of three warm runs of `check --deny-warnings`.
fn warm_check(root: &Path) -> Duration {
    run(root, &["check", "--deny-warnings"]);
    (0..3)
        .map(|_| run(root, &["check", "--deny-warnings"]).1)
        .min()
        .unwrap()
}

#[test]
fn a_warm_check_of_a_spec_of_500_items_takes_under_a_second() {
    let f = five_hundred_items();
    let took = warm_check(&f.root());
    eprintln!("warm check, 500 items: {took:?}");
    assert!(took < LIMIT, "{took:?}");
}

#[test]
fn a_warm_check_in_a_repository_of_10000_files_takes_under_a_second() {
    let f = five_hundred_items();
    ten_thousand_files(&f.root());
    let took = warm_check(&f.root());
    eprintln!("warm check, 500 items and 10,000 files: {took:?}");
    assert!(took < LIMIT, "{took:?}");
}
