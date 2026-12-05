//! Speed: a warm `check` of a spec of 500 items, alone and in a git repository of 10,000 files
//! that the spec governs, so the check reads every one of them.
//!
//! Each test times the binary the test run built: a debug build under `cargo test`, a release
//! build under `cargo test --release`. A warm run is the best of three after one run that warms
//! the file system cache. The time is the CPU time of spottor and of the git it runs, read from
//! `/proc` (so these tests run on Linux only), not wall-clock time: on a shared build machine,
//! other builds stretched a 0.6 s check past the limit, so a wall-clock limit made the tests
//! flaky. Run with `--nocapture` to see the times.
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
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use fixtures::Fixture;
use spottor::model::link::ParentId;
use support::git;

const LIMIT: Duration = Duration::from_secs(1);

/// A spec of exactly 500 items: 5 groups, 45 needs, 300 requirements and 150 decisions in ten
/// areas, each requirement citing a decision; with its views rendered.
fn five_hundred_items() -> Fixture {
    let mut f = Fixture::new();
    let groups: Vec<_> = (1..=5).map(|i| f.group(i)).collect();
    // Need `i` serves group `i % 5`; requirement `i` of area `a` refines need `(a * 30 + i) % 45`
    // and cites decision `i % 15`: each list taken in turn from its second entry.
    let needs: Vec<_> = (1..=45)
        .zip(groups.iter().cycle().skip(1))
        .map(|(i, g)| f.need(i, &[*g]))
        .collect();
    let mut needs_in_turn = needs.iter().cycle().skip(1);
    for a in 0..10u32 {
        let code = format!("AREA{a}");
        f.area(&code, &[]);
        let decisions: Vec<_> = (1..=15).map(|i| f.decision(&code, i)).collect();
        let cited = (1..=30u32).zip(decisions.iter().cycle().skip(1));
        for ((i, d), need) in cited.zip(needs_in_turn.by_ref()) {
            let r = f.requirement(&code, i, ParentId::Need(*need), &[]);
            f.cite(&r, d);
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

/// Make the fixture a real git repository whose `src` the spec governs: one requirement is
/// anchored to each of the 100 directories, another to one function in each, all committed.
fn governed(root: &Path) {
    fs::remove_dir_all(root.join(".git")).unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.name", "tester"]);
    git(root, &["config", "user.email", "tester@example.com"]);
    git(root, &["config", "commit.gpgsign", "false"]);
    fs::write(root.join("spottor.toml"), "[govern]\ndirs = [\"src\"]\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "content"]);
    let (mut dirs, mut symbols) = (vec!["AREA0-R001".to_owned()], vec!["AREA0-R002".to_owned()]);
    for d in 0..100 {
        dirs.extend(["--impl".into(), format!("src/m{d:02}/")]);
        symbols.extend(["--impl".into(), format!("src/m{d:02}/f00.rs::f0")]);
    }
    for args in [dirs, symbols] {
        let mut all = vec!["anchor"];
        all.extend(args.iter().map(String::as_str));
        all.extend(["--author", "tester"]);
        run(root, &all);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "anchors"]);
}

/// Run spottor in `dir` and return its exit status and the CPU time it used: its own and that of
/// the processes it waited for (git). Its output goes to files, so a full pipe never stops it.
fn run(dir: &Path, args: &[&str]) -> (std::process::ExitStatus, Duration) {
    let (out, err) = (tempfile::tempfile().unwrap(), tempfile::tempfile().unwrap());
    let mut child = Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .args(["--date", "2026-11-25"])
        .current_dir(dir)
        .env_remove("SPOTTOR_AGENT")
        .env("NO_COLOR", "1")
        .stdout(out.try_clone().unwrap())
        .stderr(err.try_clone().unwrap())
        .spawn()
        .expect("run spottor");
    let took = cpu_time_at_exit(child.id());
    let status = child.wait().unwrap();
    assert!(status.success(), "{}{}", read(out), read(err));
    (status, took)
}

fn read(mut f: fs::File) -> String {
    let mut s = String::new();
    f.seek(SeekFrom::Start(0)).unwrap();
    f.read_to_string(&mut s).unwrap();
    s
}

/// Wait until process `pid` has exited, without reaping it, and read the CPU time it used from
/// `/proc/<pid>/stat`: user and system time, its own and its waited-for children's. A process
/// that has exited but is not yet reaped keeps these counts. CPU time, not wall-clock time, so
/// that other work on a shared machine does not count against the check.
fn cpu_time_at_exit(pid: u32) -> Duration {
    let path = format!("/proc/{pid}/stat");
    loop {
        let stat = fs::read_to_string(&path).unwrap();
        // The command name is in parentheses and may hold spaces; the fields follow the last ')'.
        let fields: Vec<&str> = stat[stat.rfind(')').unwrap() + 1..]
            .split_whitespace()
            .collect();
        if fields.first() == Some(&"Z") {
            // utime, stime, cutime and cstime: fields 14 to 17 of the file, 11 to 14 here.
            let ticks: u64 = fields
                .get(11..15)
                .expect("the CPU times")
                .iter()
                .map(|f| f.parse::<u64>().unwrap())
                .sum();
            return Duration::from_secs_f64(ticks as f64 / clock_ticks_per_second() as f64);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn clock_ticks_per_second() -> u64 {
    static TICKS: OnceLock<u64> = OnceLock::new();
    *TICKS.get_or_init(|| {
        let o = Command::new("getconf").arg("CLK_TCK").output().unwrap();
        String::from_utf8(o.stdout).unwrap().trim().parse().unwrap()
    })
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
    assert!(took < LIMIT, "{took:?}");
}

/// On demand only: run it by name with `cargo test --test speed
/// a_warm_check_in_a_repository_of_10000_files -- --ignored` (in the ai-dev containers,
/// `cargo remote --local test …`). Its CPU time (0.73 to 0.94 s in a debug build) varies from run
/// to run and sits close to the limit, as git works alongside spottor, so in every test run it
/// would be a flaky test.
#[test]
#[ignore = "on demand: CPU time near the limit varies between runs; run by name"]
#[expect(
    clippy::print_stderr,
    reason = "this test is run on demand, to see the time it measured"
)]
fn a_warm_check_in_a_repository_of_10000_files_takes_under_a_second() {
    let f = five_hundred_items();
    ten_thousand_files(&f.root());
    governed(&f.root());
    let o = Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args([
            "check",
            "--deny-warnings",
            "--date",
            "2026-11-25",
            "--format",
            "json",
        ])
        .current_dir(f.root())
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(o.status.success() && !out.contains("\"level\""), "{out}");
    let took = warm_check(&f.root());
    eprintln!("warm check, 500 items and 10,000 files: {took:?} of CPU time");
    assert!(took < LIMIT, "{took:?}");
}
