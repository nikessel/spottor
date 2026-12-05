//! A real git repository with a spec and some content, for the anchor and parser tests.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::fixtures::{Fixture, today};
use spottor::diag::{Code, Diagnostic};
use spottor::model::id::{NonGoalId, RequirementId, SpecId};
use spottor::model::kinds::{CodeRecord, Guard, NonGoal, Requirement, Selector};
use spottor::model::lifecycle::Lifecycle;
use spottor::model::link::ParentId;

/// A fixture spec in a real git repository, with one active requirement `ZZ-R001`.
pub struct Lab {
    pub fx: Fixture,
    pub req: RequirementId,
    pub home: tempfile::TempDir,
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run git");
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

impl Lab {
    pub fn new() -> Lab {
        let mut fx = Fixture::new();
        let root = fx.root();
        fs::remove_dir(root.join(".git")).expect("remove the stand-in .git");
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "user.name", "tester"]);
        git(&root, &["config", "user.email", "tester@example.com"]);
        git(&root, &["config", "commit.gpgsign", "false"]);
        fx.area("ZZ", &[]);
        let g = fx.group(901);
        let need = fx.need(901, &[g]);
        let req = fx.requirement("ZZ", 1, ParentId::Need(need), &[]);
        fx.spec.requirements.get_mut(&req).expect("req").core.status =
            Lifecycle::Active { since: today() };
        fx.save();
        Lab {
            fx,
            req,
            home: tempfile::tempdir().expect("home"),
        }
    }

    pub fn root(&self) -> PathBuf {
        self.fx.root()
    }

    pub fn write(&self, rel: &str, text: &str) {
        let p = self.root().join(rel);
        fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        fs::write(p, text).expect("write");
    }

    pub fn commit(&self) {
        git(&self.root(), &["add", "-A"]);
        git(
            &self.root(),
            &["commit", "-q", "-m", "work", "--allow-empty"],
        );
    }

    /// Run the binary in the repository root.
    pub fn run(&self, args: &[&str]) -> Output {
        self.run_env(args, &[])
    }

    pub fn run_env(&self, args: &[&str], env: &[(&str, &str)]) -> Output {
        self.run_at(&self.root(), args, env)
    }

    /// Run the binary in a directory of the repository (created if missing).
    pub fn run_in(&self, dir: &str, args: &[&str]) -> Output {
        let at = self.root().join(dir);
        fs::create_dir_all(&at).expect("mkdir");
        self.run_at(&at, args, &[])
    }

    fn run_at(&self, at: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_spottor"));
        c.args(args)
            .args(["--date", "2026-11-25", "--author", "tester"])
            .current_dir(at)
            .env_remove("SPOTTOR_AGENT")
            .env("NO_COLOR", "1")
            .env("XDG_CONFIG_HOME", self.home.path());
        for (k, v) in env {
            c.env(k, v);
        }
        c.output().expect("run spottor")
    }

    /// Run the binary and insist it succeeds.
    pub fn ok(&self, args: &[&str]) -> String {
        let o = self.run(args);
        let t = text(&o);
        assert!(o.status.success(), "spottor {args:?} failed:\n{t}");
        t
    }

    /// Add another active requirement under the same need, before any command has run.
    pub fn another(&mut self, i: u32) -> RequirementId {
        let need = self
            .fx
            .spec
            .requirements
            .get(&self.req)
            .expect("the lab's requirement")
            .parents
            .first
            .parent
            .clone();
        let id = self.fx.requirement("ZZ", i, need, &[]);
        self.fx
            .spec
            .requirements
            .get_mut(&id)
            .expect("req")
            .core
            .status = Lifecycle::Active { since: today() };
        self.fx.save();
        id
    }

    /// Add an active non-goal with one guard, before any command has run.
    pub fn non_goal(&mut self, i: u32) -> NonGoalId {
        let id = SpecId::new(crate::fixtures::n(i));
        let mut core = crate::fixtures::core(format!("non-goal {i}"));
        core.status = Lifecycle::Active { since: today() };
        self.fx.spec.non_goals.insert(
            id,
            NonGoal {
                core,
                // Words the fixture's vocabulary knows, so the check stays clean.
                statement: "fixture needs to do it.".into(),
                guards: vec![Guard::new(
                    "A builder adds a server.".parse().expect("text"),
                )],
                terms: std::collections::BTreeMap::new(),
            },
        );
        self.fx.save();
        id
    }

    /// The non-goal as on disk.
    pub fn non_goal_of(&self, id: &NonGoalId) -> NonGoal {
        self.fx
            .loaded()
            .spec
            .non_goals
            .get(id)
            .expect("non-goal")
            .clone()
    }

    /// Run `anchor` on a requirement.
    pub fn anchor_of(&self, id: &RequirementId, args: &[&str]) -> Output {
        let id = id.to_string();
        let mut all = vec!["anchor", id.as_str()];
        all.extend_from_slice(args);
        self.run(&all)
    }

    /// Run `anchor` on the requirement.
    pub fn anchor(&self, args: &[&str]) -> Output {
        let id = self.req.to_string();
        let mut all = vec!["anchor", id.as_str()];
        all.extend_from_slice(args);
        self.run(&all)
    }

    /// The requirement as on disk.
    /// The record of a piece of code, by selector.
    pub fn record(&self, sel: &str) -> Option<CodeRecord> {
        self.fx
            .loaded()
            .spec
            .code
            .get(&Selector(sel.to_owned()))
            .cloned()
    }

    pub fn requirement(&self) -> Requirement {
        self.fx
            .loaded()
            .spec
            .requirements
            .get(&self.req)
            .expect("requirement")
            .clone()
    }

    /// Every diagnostic of a check, from the library.
    pub fn check(&self) -> Vec<Diagnostic> {
        self.fx.check()
    }

    /// The diagnostics of a check with one of these codes.
    pub fn with(&self, codes: &[Code]) -> Vec<Diagnostic> {
        self.check()
            .into_iter()
            .filter(|d| codes.contains(&d.code))
            .collect()
    }

    /// Every diagnostic of the anchor and parse groups.
    pub fn content_diags(&self) -> Vec<Diagnostic> {
        self.check()
            .into_iter()
            .filter(|d| d.code.id().starts_with('C') || d.code.id().starts_with('P'))
            .collect()
    }
}

pub fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

pub fn codes(d: &[Diagnostic]) -> Vec<Code> {
    d.iter().map(|d| d.code).collect()
}

pub const LIB: &str = r#"//! A small library.
use std::fmt;

/// A thing.
pub struct Foo {
    pub size: u8,
}

impl Foo {
    /// A new one.
    pub fn new() -> Foo {
        Foo { size: 0 }
    }

    pub fn grow(&mut self) {
        self.size += 1;
    }
}

impl fmt::Display for Foo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "foo {}", self.size)
    }
}

pub fn pick(x: Option<u8>) -> u8 {
    match x {
        Some(v) => v,
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows() {
        let mut f = Foo::new();
        f.grow();
        assert_eq!(f.size, 1);
    }

    fn helper() {}
}
"#;

pub const GUIDE: &str = "# Guide\n\nIntro.\n\n## Install\n\nRun it.\n\n### From source\n\nBuild it.\n\n## Use\n\nUse it.\n";
