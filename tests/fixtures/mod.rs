//! Fixture specs for the integration tests, built by small helpers in a temporary repository.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use spottor::diag::{Ctx, Diagnostic, Registry};
use spottor::model::Spec;
use spottor::model::context::ChoiceOption;
use spottor::model::grade::Grade;
use spottor::model::history::{Mode, Rung, WorkMode};
use spottor::model::id::{
    AreaCode, AreaId, DecisionId, GroupId, ItemId, NeedId, Number, QuestionId, RequirementId,
    SpecId,
};
use spottor::model::kinds::{
    Chosen, Core, Decision, Enforcer, Group, Item, LockIn, Need, OptionKey, Question, Requirement,
    Risk,
};
use spottor::model::link::{
    Citations, FirstParent, GroupLink, LaterParent, ParentId, Parents, Pin,
};
use spottor::model::setup::{
    Area, AutonomySetup, FORMAT_VERSION, FormatRecord, Settings, SpecFile, Subjects,
};
use spottor::model::spec::AreaEntry;
use spottor::store::load::{Loaded, Outcome, load};
use spottor::store::{Config, Repo, render};

/// A proposed item's core, with the summary of context `check` asks for.
pub fn core(title: String) -> Core {
    let mut c = Core::proposed(title, today());
    c.context.summary = "The fixture holds it so a test can.".into();
    c
}

/// An option argued as `check` asks: what it is, gains and costs.
pub fn option(summary: &str) -> ChoiceOption {
    ChoiceOption {
        gain: "It gains.".into(),
        cost: "It costs.".into(),
        ..ChoiceOption::summary(summary)
    }
}

/// The date every fixture uses.
/// A mode from its text.
pub fn mode(s: &str) -> Mode {
    s.parse().unwrap()
}

pub fn today() -> Date {
    Date::constant(2026, 11, 25)
}

/// The time a write in a test happens at: noon of [`today`], UTC.
pub fn now() -> jiff::Timestamp {
    "2026-11-25T12:00:00Z".parse().expect("a valid timestamp")
}

/// A repository in a temporary directory with one spec at `spec/`.
pub struct Fixture {
    pub dir: tempfile::TempDir,
    pub spec: Spec,
}

pub fn n(i: u32) -> Number {
    Number::new(i).expect("fixture numbers start at 1")
}

pub fn code(s: &str) -> AreaCode {
    AreaCode::parse(s).expect("fixture area code")
}

pub fn spec_file() -> SpecFile {
    SpecFile {
        format: FormatRecord {
            version: FORMAT_VERSION,
        },
        title: "Fixture".into(),
        settings: Settings::default(),
        subjects: Subjects {
            product: "fixture".into(),
            systems: Vec::new(),
        },
        dimensions: BTreeMap::new(),
        reasons: BTreeMap::new(),
        events: BTreeMap::new(),
        autonomy: AutonomySetup {
            ceiling: Rung::Autonomous,
            work: WorkMode::Autonomous,
            kinds: BTreeMap::new(),
            context: Default::default(),
        },
        policies: BTreeMap::new(),
        checkins: None,
        releases: Default::default(),
        criticality: None,
        writes: Vec::new(),
    }
}

impl Fixture {
    /// An empty spec in a fresh git-like repository.
    pub fn new() -> Fixture {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::create_dir(dir.path().join(".git")).expect(".git");
        Fixture {
            dir,
            spec: Spec::new(spec_file()),
        }
    }

    pub fn root(&self) -> PathBuf {
        fs::canonicalize(self.dir.path()).expect("canonical root")
    }

    pub fn spec_dir(&self) -> PathBuf {
        self.root().join("spec")
    }

    pub fn repo(&self) -> Repo {
        Repo::discover(&self.root()).expect("repo")
    }

    pub fn area(&mut self, c: &str, deps: &[&str]) -> &mut Self {
        let area = Area {
            name: c.to_lowercase(),
            purpose: "A fixture area.".into(),
            may_depend_on: deps.iter().map(|d| code(d)).collect::<BTreeSet<_>>(),
            subjects: Vec::new(),
            risk: Risk::Low,
            autonomy: Default::default(),
            conditions: BTreeMap::new(),
            deferrals: Vec::new(),
            writes: Vec::new(),
        };
        self.spec.areas.insert(
            code(c),
            AreaEntry {
                area,
                dictionary: BTreeMap::new(),
                findings: None,
            },
        );
        self
    }

    pub fn group(&mut self, i: u32) -> GroupId {
        let id = SpecId::new(n(i));
        self.spec.groups.insert(
            id,
            Group {
                core: core(format!("group {i}")),
                description: "Users.".into(),
            },
        );
        id
    }

    pub fn need(&mut self, i: u32, groups: &[GroupId]) -> NeedId {
        let id = SpecId::new(n(i));
        let grade: Grade = "high/likely@2027-01-25".parse().expect("grade");
        let serves = groups
            .iter()
            .map(|g| {
                let revision = self
                    .spec
                    .groups
                    .get(g)
                    .expect("a declared group")
                    .revision();
                (
                    *g,
                    GroupLink {
                        revision,
                        grade: grade.clone(),
                    },
                )
            })
            .collect();
        // The statement names the first group the need serves, or else any the spec declares.
        let group = groups
            .first()
            .or(self.spec.groups.keys().next())
            .and_then(|g| self.spec.groups.get(g))
            .map_or_else(|| "group 901".to_owned(), |g| g.core.title.clone());
        self.spec.needs.insert(
            id,
            Need {
                core: core(format!("need {i}")),
                statement: format!("A {group} needs fixture to do it."),
                serves,
                terms: BTreeMap::new(),
            },
        );
        id
    }

    pub fn pin(&self, id: &ItemId) -> Pin {
        let item = self.spec.item(id).map(|i| (i.revision(), i.assessment()));
        match item {
            Some((revision, grade)) => Pin { revision, grade },
            None => Pin::at(spottor::model::revision::Revision::of_bytes(b"missing")),
        }
    }

    /// A requirement with a first parent and later parents (each with a reason).
    pub fn requirement(
        &mut self,
        area: &str,
        i: u32,
        first: ParentId,
        later: &[ParentId],
    ) -> RequirementId {
        let id = AreaId::new(code(area), n(i));
        let first = FirstParent {
            pin: self.pin(&first.clone().into()),
            parent: first,
        };
        let later = later
            .iter()
            .map(|p| LaterParent {
                pin: self.pin(&p.clone().into()),
                parent: p.clone(),
                reason: "It also serves this.".parse().unwrap(),
            })
            .collect();
        let req = Requirement {
            core: core(format!("requirement {i}")),
            statement: "fixture SHALL do it.".into(),
            parents: Parents { first, later },
            risk: Risk::Low,
            lock_in: LockIn::Patch,
            locked: None,
            enforcers: vec![Enforcer::Construction],
            anchors: Default::default(),
            cites: Citations::default(),
        };
        self.spec.requirements.insert(id.clone(), req);
        id
    }

    pub fn decision(&mut self, area: &str, i: u32) -> DecisionId {
        let id = AreaId::new(code(area), n(i));
        let d = Decision {
            core: core(format!("decision {i}")),
            question: "Do we do it?".into(),
            options: BTreeMap::from([
                (OptionKey::parse("so").unwrap(), option("So.")),
                (OptionKey::parse("otherwise").unwrap(), option("Otherwise.")),
            ]),
            ruling: "We do it so.".into(),
            chosen: Chosen {
                key: OptionKey::parse("so").unwrap(),
                because: "It does.".into(),
            },
            rejected: BTreeMap::from([(
                OptionKey::parse("otherwise").unwrap(),
                "It does not.".into(),
            )]),
            lock_in: LockIn::Patch,
            locked: None,
            grounds: Citations::default(),
            answers: None,
            on_behalf: None,
        };
        self.spec.decisions.insert(id.clone(), d);
        id
    }

    pub fn question(&mut self, area: &str, i: u32) -> QuestionId {
        let id = AreaId::new(code(area), n(i));
        let q = Question {
            core: core(format!("question {i}")),
            question: "Which way?".into(),
            options: BTreeMap::from([
                (OptionKey::parse("this").unwrap(), option("This way.")),
                (OptionKey::parse("that").unwrap(), option("That way.")),
            ]),
            answer: None,
        };
        self.spec.questions.insert(id.clone(), q);
        id
    }

    /// Make a requirement cite a decision.
    pub fn cite(&mut self, req: &RequirementId, d: &DecisionId) {
        let pin = self.pin(&ItemId::Decision(d.clone()));
        self.spec
            .requirements
            .get_mut(req)
            .expect("requirement")
            .cites
            .decisions
            .insert(d.clone(), pin);
    }

    /// Write every file of the spec in canonical form.
    pub fn save(&self) -> &Self {
        for (rel, bytes) in render(&self.spec).expect("render") {
            let p = self.spec_dir().join(rel);
            fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
            fs::write(p, bytes).expect("write");
        }
        self
    }

    /// Write a file by hand, relative to the spec directory.
    pub fn write_raw(&self, rel: &str, text: &str) {
        let p = self.spec_dir().join(rel);
        fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
        fs::write(p, text).expect("write");
    }

    pub fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.spec_dir().join(rel)).expect("read")
    }

    pub fn outcome(&self) -> Outcome {
        load(&self.spec_dir(), Path::new("spec")).expect("load")
    }

    pub fn loaded(&self) -> Loaded {
        match self.outcome() {
            Outcome::Loaded(l) => *l,
            Outcome::Unreadable(d) => panic!("spec unreadable: {d:?}"),
        }
    }

    /// Load and run every check: load diagnostics plus the registry.
    pub fn check(&self) -> Vec<Diagnostic> {
        let loaded = self.loaded();
        let config = Config::load(&self.repo(), &self.spec_dir()).expect("config");
        let repo = self.repo();
        let ctx = Ctx {
            today: today(),
            spec_dir: Path::new("spec"),
            config: &config,
            repo: &repo,
        };
        let mut d = loaded.diagnostics;
        d.extend(Registry::standard().run(&loaded.spec, &ctx));
        d
    }
}

/// The codes in a list of diagnostics.
pub fn codes(d: &[Diagnostic]) -> Vec<spottor::diag::Code> {
    d.iter().map(|d| d.code).collect()
}
