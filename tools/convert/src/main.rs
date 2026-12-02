//! `spottor-convert`: moves a spec from toulmin 0.6.0's format to spottor's, once.
//!
//! It reads the old files strictly (a field it does not know is an error), builds spottor's own
//! model types, pins every link to the new revision of its target, and writes the spec with
//! spottor's own renderer, so the output is canonical. What spottor has no place for goes to a
//! notes file; what the old spec does not record comes from `data/extra.json`.
//!
//! Usage: spottor-convert --input DIR --output DIR --data DIR --notes FILE --config FILE
//!        --core-terms FILE (the old tool's built-in terms, read for those this spec uses)

mod git;
mod old;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use spottor::model::Spec;
use spottor::model::context::{ChoiceOption, Context};
use spottor::model::dictionary::{Dictionary, Term, TermKind, TermStatus, Vocabulary};
use spottor::model::grade::{Assessment, Confidence, Grade, Likelihood};
use spottor::model::history::{Author, Ladder, Mode, Order, Rung, WriteAct, WriteRecord};
use spottor::model::id::{
    AreaCode, AssumptionId, DecisionId, DimensionId, GroupId, ItemId, NeedId, NonGoalId, Number,
    QuestionId, ReportId, RequirementId, SpecId,
};
use spottor::model::kinds::{
    Assumption, Chosen, Core, Decision, Dimension, Enforcer, Group, LockIn, Need, NonGoal,
    OnBehalf, OptionKey, Question, Report, Requirement, Risk, Verdict,
};
use spottor::model::lifecycle::Lifecycle;
use spottor::model::link::{Citations, FirstParent, GroupLink, ParentId, Parents, Pin, TermName};
use spottor::model::point::{Act, Deferral, Point};
use spottor::model::revision::Revision;
use spottor::model::setup::{
    Area, AreaAutonomy, AutonomySetup, DefaultMode, Condition, CoreAnswer, CoreDimension, Criticality,
    FORMAT_VERSION, FormatRecord, Reason, ReasonKey, Settings, SpecFile, Subjects,
};
use spottor::model::spec::AreaEntry;
use spottor::store::layout::parse_number_file;

use git::History;

/// Everything that stops a conversion.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The command line is wrong.
    #[error(
        "{0}\nusage: spottor-convert --input DIR --output DIR --data DIR --notes FILE --config FILE --core-terms FILE"
    )]
    Usage(String),
    /// git failed or said something unexpected.
    #[error("{0}")]
    Git(String),
    /// A file cannot be read or written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        source: io::Error,
    },
    /// A file is not what the converter expects.
    #[error("{}: {source}", path.display())]
    Json {
        /// The file.
        path: PathBuf,
        /// Why.
        #[source]
        source: serde_json::Error,
    },
    /// The input holds something the converter has no mapping for.
    #[error("{0}")]
    Input(String),
    /// The output cannot be rendered.
    #[error(transparent)]
    Render(#[from] spottor::store::canonical::CanonicalError),
}

fn io_err(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
    move |source| Error::Io {
        path: path.to_owned(),
        source,
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, Error> {
    let text = fs::read_to_string(path).map_err(io_err(path))?;
    serde_json::from_str(&text).map_err(|source| Error::Json {
        path: path.to_owned(),
        source,
    })
}

fn from_value<T: DeserializeOwned>(what: &str, v: Value) -> Result<T, Error> {
    let shown = v.to_string();
    serde_json::from_value(v).map_err(|e| Error::Input(format!("{what} `{shown}`: {e}")))
}

fn id_err(e: impl std::fmt::Display) -> Error {
    Error::Input(e.to_string())
}

// ---------------------------------------------------------------- data/

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentName {
    name: String,
    model: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SubjectRewrite {
    from: Vec<String>,
    to: String,
    old_term: String,
    new_term: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupGrade {
    confidence: Confidence,
    review: Date,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupDef {
    title: String,
    description: String,
    #[serde(default)]
    every_need: Option<GroupGrade>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportDefs {
    review: Date,
    confidence: BTreeMap<String, Confidence>,
}

/// `data/extra.json`: what the old spec does not record.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Extra {
    #[allow(dead_code)]
    comment: String,
    human: String,
    agent: AgentName,
    baseline: String,
    overnight_date: Date,
    product: String,
    subject_rewrite: SubjectRewrite,
    old_subject_term_kind: TermKind,
    groups: Vec<GroupDef>,
    groups_ruled_by: String,
    #[serde(default)]
    ruled_by_human: Vec<String>,
    area_risk: Risk,
    requirement_risk: Risk,
    assumption_confidence: Confidence,
    reports: ReportDefs,
    non_goal_recheck_reason: String,
    handled_by_reason: String,
    deferrals: BTreeMap<String, Vec<Deferral>>,
    criticality: Criticality,
    autonomy: AutonomySetup,
    vocabulary_path: String,
    builtin_terms: BTreeSet<String>,
    term_overrides: BTreeMap<String, String>,
    /// 0.6.0's allow codes that have a spottor counterpart, mapped to its code id.
    allow_codes: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "ruled_by", rename_all = "snake_case", deny_unknown_fields)]
enum Ruled {
    Human,
    Agent {
        confidence: Confidence,
        assumption: String,
    },
}

/// `data/overnight.json`: who ruled each decision written on the night.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Overnight {
    decisions: BTreeMap<String, Ruled>,
}

// ---------------------------------------------------------------- writes

/// Who wrote an item, and so its mode and author.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    /// In the spec before the night: the human, with options.
    Baseline,
    /// Ruled by the human on the night, written by the agent.
    Human,
    /// Decided and written by the agent alone on the night.
    Agent,
}

struct Ctx {
    extra: Extra,
    overnight: Overnight,
    hist: History,
    notes: Notes,
}

#[derive(Debug, Default)]
struct Notes {
    allows: BTreeMap<String, BTreeMap<String, String>>,
    dropped: BTreeMap<String, Vec<String>>,
    mode_mismatches: Vec<String>,
    on_behalf: BTreeMap<String, String>,
    counts_in: BTreeMap<&'static str, usize>,
}

impl Notes {
    fn drop(&mut self, what: &str, detail: String) {
        self.dropped
            .entry(what.to_owned())
            .or_default()
            .push(detail);
    }
    fn count(&mut self, kind: &'static str) {
        *self.counts_in.entry(kind).or_default() += 1;
    }
}

impl Ctx {
    fn origin(&self, id: &str, rel: &Path) -> Origin {
        match self.overnight.decisions.get(id) {
            Some(Ruled::Human) => return Origin::Human,
            Some(Ruled::Agent { .. }) => return Origin::Agent,
            None => {}
        }
        if self.extra.ruled_by_human.iter().any(|h| h == id) {
            Origin::Human
        } else if self.hist.at_baseline(rel) {
            Origin::Baseline
        } else {
            Origin::Agent
        }
    }

    /// The value on the old ladder, which a converted record keeps as `before:OLD`.
    fn ladder(&self, origin: Origin) -> Ladder {
        match origin {
            Origin::Baseline => Ladder::Options(Order::HumanFirst),
            Origin::Human => Ladder::Recommend(Order::AgentFirst),
            Origin::Agent => Ladder::Autonomous,
        }
    }

    fn mode(&self, origin: Origin) -> Mode {
        Mode::Before {
            old: self.ladder(origin),
            delegated: matches!(origin, Origin::Agent),
        }
    }

    fn write(&self, origin: Origin, date: Date, act: WriteAct) -> WriteRecord {
        let author = match origin {
            Origin::Baseline => Author::Person {
                name: self.extra.human.clone(),
            },
            Origin::Human | Origin::Agent => Author::Agent {
                name: self.extra.agent.name.clone(),
                model: self.extra.agent.model.clone(),
                acting_for: self.extra.human.clone(),
            },
        };
        WriteRecord {
            date,
            act,
            mode: self.mode(origin),
            author,
        }
    }

    fn created(&self, id: &str, rel: &Path) -> Result<WriteRecord, Error> {
        Ok(self.write(
            self.origin(id, rel),
            self.hist.added(rel)?,
            WriteAct::Created,
        ))
    }

    /// Rewrite the old subject ("the tool") to the product's name.
    fn rewrite(&self, s: &str) -> String {
        let r = &self.extra.subject_rewrite;
        let mut out = s.to_owned();
        for from in &r.from {
            out = replace_words(&out, from, &r.to);
        }
        out
    }
}

/// Replace whole-word occurrences of `from`.
fn replace_words(s: &str, from: &str, to: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(from) {
        let before = rest[..i].chars().next_back();
        let after = rest[i + from.len()..].chars().next();
        let boundary = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '-');
        out.push_str(&rest[..i]);
        if boundary(before) && boundary(after) {
            out.push_str(to);
        } else {
            out.push_str(from);
        }
        rest = &rest[i + from.len()..];
    }
    out.push_str(rest);
    out
}

/// A text lower-cased, with each mark but `-` made a space, and a space at each end.
fn pad(s: &str) -> String {
    let inner: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect();
    format!(" {inner} ")
}

/// A term kind: 0.6.0 writes a kind with no forms as a bare string (`"adjective"`).
fn term_kind(what: &str, v: Value) -> Result<TermKind, Error> {
    let v = match v {
        Value::String(k) if k == "adjective" || k == "noun" => json!({ k: {} }),
        other => other,
    };
    from_value(what, v)
}

/// A term's name and each inflection it records.
fn term_forms(name: &str, kind: &TermKind) -> Vec<String> {
    let mut out = vec![name.to_owned()];
    match kind {
        TermKind::Noun { plural } => out.extend(plural.clone()),
        TermKind::Verb {
            third,
            past,
            past_participle,
            gerund,
        } => out.extend([third, past, past_participle, gerund].map(Clone::clone)),
        TermKind::Adjective {
            comparative,
            superlative,
        } => out.extend(comparative.iter().chain(superlative).cloned()),
        TermKind::ProperNoun | TermKind::System => {}
    }
    out
}

fn has_word(s: &str, word: &str) -> bool {
    let plural = format!("{word}s");
    s.split(|c: char| !c.is_alphanumeric() && c != '-')
        .any(|w| w.eq_ignore_ascii_case(word) || w.eq_ignore_ascii_case(&plural))
}

fn placeholder() -> Revision {
    Revision::of(&Value::Null)
}

fn core(
    title: String,
    status: Lifecycle,
    rationale: Vec<String>,
    writes: Vec<WriteRecord>,
) -> Core {
    Core {
        title,
        status,
        // The old rationale reads as an overview; the summary is written by hand afterwards.
        context: Context {
            overview: rationale.join("\n\n"),
            ..Context::default()
        },
        deferrals: Vec::new(),
        allow: Default::default(),
        review: Default::default(),
        writes,
    }
}

fn reason(s: &str) -> Result<Reason, Error> {
    from_value("reason", json!(s))
}

fn likelihood(old: &str) -> Result<Likelihood, Error> {
    match old {
        "about_even" => Ok(Likelihood::AboutAsLikelyAsNot),
        other => Likelihood::parse(other)
            .ok_or_else(|| Error::Input(format!("`{other}` is not a 0.6.0 likelihood"))),
    }
}

fn assessment(c: Confidence, l: Option<Likelihood>) -> Result<Assessment, Error> {
    Assessment::new(c, l).ok_or_else(|| {
        Error::Input(format!(
            "a likelihood at {} confidence does not read",
            c.as_str()
        ))
    })
}

/// The numbered JSON files of a directory, in order. Anything else in it is an error.
fn numbered(dir: &Path) -> Result<Vec<(Number, PathBuf)>, Error> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for e in fs::read_dir(dir).map_err(io_err(dir))? {
        let e = e.map_err(io_err(dir))?;
        let name = e.file_name().to_string_lossy().into_owned();
        let n = parse_number_file(&name).ok_or_else(|| {
            Error::Input(format!(
                "{} is not a numbered item file",
                e.path().display()
            ))
        })?;
        out.push((n, e.path()));
    }
    out.sort();
    Ok(out)
}

fn entries(dir: &Path) -> Result<BTreeSet<String>, Error> {
    let mut out = BTreeSet::new();
    for e in fs::read_dir(dir).map_err(io_err(dir))? {
        let e = e.map_err(io_err(dir))?;
        out.insert(e.file_name().to_string_lossy().into_owned());
    }
    Ok(out)
}

// ---------------------------------------------------------------- the conversion

struct Converter {
    ctx: Ctx,
    /// The spec directory of the input.
    dir: PathBuf,
    /// Its path relative to the input root (for git).
    rel_root: PathBuf,
    spec: Spec,
    /// Report id of each evidence file.
    reports: BTreeMap<String, ReportId>,
    /// The markdown of each report, by file name.
    markdown: BTreeMap<String, Vec<u8>>,
    /// Interim assumptions ("the human agrees"), read but not carried over.
    interim: BTreeMap<AssumptionId, old::Assumption>,
}

impl Converter {
    fn rel(&self, path: &Path) -> Result<PathBuf, Error> {
        let inner = path
            .strip_prefix(&self.dir)
            .map_err(|_| Error::Input(format!("{} is outside the spec", path.display())))?;
        Ok(self.rel_root.join(inner))
    }

    fn status_since(&self, path: &Path, needle: &str) -> Result<Date, Error> {
        self.ctx.hist.first_with(&self.rel(path)?, needle)
    }

    fn created(&self, id: &str, path: &Path) -> Result<WriteRecord, Error> {
        self.ctx.created(id, &self.rel(path)?)
    }

    fn origin(&self, id: &str, path: &Path) -> Result<Origin, Error> {
        Ok(self.ctx.origin(id, &self.rel(path)?))
    }

    fn evidence_lines(&self, evidence: &BTreeMap<String, String>) -> Result<Vec<String>, Error> {
        evidence
            .keys()
            .map(|f| {
                let id = self
                    .reports
                    .get(f)
                    .ok_or_else(|| Error::Input(format!("evidence {f} is not in evidence/")))?;
                Ok(format!("It rests on the report {id} ({f})."))
            })
            .collect()
    }

    fn check_layout(&self) -> Result<(), Error> {
        let known: BTreeSet<&str> = [
            "spec.json",
            "dictionary.json",
            "needs",
            "non-goals",
            "dimensions",
            "evidence",
            "areas",
            "generated",
        ]
        .into();
        for name in entries(&self.dir)? {
            if !known.contains(name.as_str()) {
                return Err(Error::Input(format!(
                    "{}: the converter has no mapping for {name}",
                    self.dir.display()
                )));
            }
        }
        Ok(())
    }

    fn setup(&mut self, words: u32, wait: &str, old: &old::SpecFile) -> Result<SpecFile, Error> {
        let path = self.dir.join("spec.json");
        let mut dimensions = BTreeMap::new();
        for (k, a) in &old.dimensions {
            let dim: CoreDimension = from_value("core dimension", json!(k))?;
            let answer = match a {
                old::CoreAnswer::Included(id) => {
                    CoreAnswer::Included(DimensionId::parse(id).map_err(id_err)?)
                }
                old::CoreAnswer::Excluded(r) => CoreAnswer::Excluded(reason(r)?),
            };
            dimensions.insert(dim, answer);
        }
        let reasons = old
            .reasons
            .iter()
            .map(|(k, v)| (ReasonKey(k.clone()), v.clone()))
            .collect();
        if !old.profiles.is_empty() {
            self.ctx
                .notes
                .drop("spec profiles", format!("{:?}", old.profiles));
        }
        if !old.allow.is_empty() {
            self.ctx
                .notes
                .allows
                .insert("spec".to_owned(), old.allow.clone());
        }
        let created = self.ctx.write(
            self.origin("spec", &path)?,
            self.ctx.hist.added(&self.rel(&path)?)?,
            WriteAct::Created,
        );
        let setup = self.ctx.write(
            Origin::Agent,
            self.ctx.extra.overnight_date,
            WriteAct::Setup,
        );
        Ok(SpecFile {
            format: FormatRecord {
                version: FORMAT_VERSION,
            },
            title: old.title.clone(),
            settings: Settings {
                word_limit: words,
                wait: wait
                    .parse()
                    .map_err(|e| Error::Input(format!("spec wait: {e}")))?,
            },
            subjects: Subjects {
                product: self.ctx.extra.product.clone(),
                systems: Vec::new(),
            },
            dimensions,
            reasons,
            events: BTreeMap::new(),
            autonomy: self.ctx.extra.autonomy.clone(),
            risk_binding: BTreeMap::new(),
            criticality: Some(self.ctx.extra.criticality.clone()),
            writes: vec![created, setup],
        })
    }

    fn dictionary(&mut self) -> Result<Dictionary, Error> {
        let path = self.dir.join("dictionary.json");
        let old: BTreeMap<String, old::Term> = read_json(&path)?;
        let mut out = Dictionary::new();
        for (name, t) in old {
            self.ctx.notes.count("term");
            let kind = match t.kind.get("system") {
                Some(_) if name == self.ctx.extra.subject_rewrite.old_term => {
                    self.ctx.notes.drop(
                        "term kind",
                        format!("{name}: system, now a noun (statements name the product)"),
                    );
                    self.ctx.extra.old_subject_term_kind.clone()
                }
                Some(extra) => {
                    self.ctx
                        .notes
                        .drop("term kind", format!("{name}: system inflections {extra}"));
                    TermKind::System
                }
                None => term_kind(&format!("term kind of {name}"), t.kind)?,
            };
            let status: TermStatus = from_value(&format!("term status of {name}"), t.status)?;
            out.insert(
                TermName(name),
                Term {
                    kind,
                    definition: t.definition,
                    status,
                },
            );
        }
        Ok(out)
    }

    fn evidence(&mut self) -> Result<(), Error> {
        let dir = self.dir.join("evidence");
        let mut n = Number::FIRST;
        for name in entries(&dir)? {
            self.ctx.notes.count("evidence");
            let path = dir.join(&name);
            if !name.ends_with(".md") {
                return Err(Error::Input(format!("{}: not markdown", path.display())));
            }
            let bytes = fs::read(&path).map_err(io_err(&path))?;
            let text = String::from_utf8_lossy(&bytes);
            let title = text
                .lines()
                .find_map(|l| l.strip_prefix("# "))
                .ok_or_else(|| Error::Input(format!("{}: no `# ` title", path.display())))?
                .trim()
                .to_owned();
            let confidence = *self
                .ctx
                .extra
                .reports
                .confidence
                .get(&name)
                .ok_or_else(|| Error::Input(format!("data has no confidence for {name}")))?;
            let id = ReportId::Spec(SpecId::new(n));
            let ids = id.to_string();
            let report = Report {
                core: core(
                    title,
                    Lifecycle::Active {
                        since: self.ctx.hist.added(&self.rel(&path)?)?,
                    },
                    Vec::new(),
                    vec![self.created(&ids, &path)?],
                ),
                file: name.clone(),
                grade: Grade {
                    assessment: assessment(confidence, None)?,
                    review: Point::Date(self.ctx.extra.reports.review),
                },
                content: Revision::of_bytes(&bytes),
            };
            self.spec.reports.insert(id.clone(), report);
            self.reports.insert(name.clone(), id);
            self.markdown.insert(name, bytes);
            n = n.next();
        }
        Ok(())
    }

    fn groups(&mut self) -> Result<(), Error> {
        let origin = match self
            .ctx
            .overnight
            .decisions
            .get(&self.ctx.extra.groups_ruled_by)
        {
            Some(Ruled::Human) => Origin::Human,
            Some(Ruled::Agent { .. }) => Origin::Agent,
            None => Origin::Baseline,
        };
        let date = self.ctx.extra.overnight_date;
        let mut n = Number::FIRST;
        for g in &self.ctx.extra.groups {
            let group = Group {
                core: core(
                    g.title.clone(),
                    Lifecycle::Active { since: date },
                    Vec::new(),
                    vec![self.ctx.write(origin, date, WriteAct::Created)],
                ),
                description: g.description.clone(),
            };
            self.spec.groups.insert(GroupId::new(n), group);
            n = n.next();
        }
        Ok(())
    }

    fn serves(&self) -> Result<BTreeMap<GroupId, GroupLink>, Error> {
        let mut out = BTreeMap::new();
        let mut n = Number::FIRST;
        for g in &self.ctx.extra.groups {
            if let Some(grade) = &g.every_need {
                out.insert(
                    GroupId::new(n),
                    GroupLink {
                        revision: placeholder(),
                        grade: Grade {
                            assessment: assessment(grade.confidence, None)?,
                            review: Point::Date(grade.review),
                        },
                    },
                );
            }
            n = n.next();
        }
        Ok(out)
    }

    fn needs(&mut self) -> Result<(), Error> {
        let serves = self.serves()?;
        for (n, path) in numbered(&self.dir.join("needs"))? {
            self.ctx.notes.count("need");
            let old: old::Need = read_json(&path)?;
            let id = NeedId::new(n);
            let ids = id.to_string();
            let old::PlainStatus::Active = old.status;
            let old::Horizon::Now = old.horizon;
            if !old.allow.is_empty() {
                self.ctx.notes.allows.insert(ids.clone(), old.allow.clone());
            }
            let mut rationale = old.rationale;
            rationale.extend(self.evidence_lines(&old.evidence)?);
            let need = Need {
                core: core(
                    old.title,
                    Lifecycle::Active {
                        since: self.status_since(&path, "\"status\": \"active\"")?,
                    },
                    rationale,
                    vec![self.created(&ids, &path)?],
                ),
                statement: self.ctx.rewrite(&old.statement),
                serves: serves.clone(),
                terms: BTreeMap::new(),
            };
            self.spec.needs.insert(id, need);
        }
        Ok(())
    }

    fn non_goals(&mut self) -> Result<(), Error> {
        for (n, path) in numbered(&self.dir.join("non-goals"))? {
            self.ctx.notes.count("non-goal");
            let old: old::NonGoal = read_json(&path)?;
            let id = NonGoalId::new(n);
            let ids = id.to_string();
            let old::PlainStatus::Active = old.status;
            let guards = vec![
                self.ctx
                    .rewrite(&old.inference)
                    .parse()
                    .map_err(|_| Error::Input("a non-goal's inference is empty".into()))?,
            ];
            let old::Recheck::Every { every, next } = old.recheck;
            let mut c = core(
                old.title,
                Lifecycle::Active {
                    since: self.status_since(&path, "\"status\": \"active\"")?,
                },
                vec![old.because],
                vec![self.created(&ids, &path)?],
            );
            c.deferrals.push(Deferral {
                act: Act::Review,
                until: Point::Date(next),
                reason: self
                    .ctx
                    .extra
                    .non_goal_recheck_reason
                    .replace("{every}", &every_words(&every)?)
                    .parse()
                    .map_err(|_| Error::Input("the non-goal recheck reason is empty".into()))?,
            });
            self.spec.non_goals.insert(
                id,
                NonGoal {
                    core: c,
                    statement: self.ctx.rewrite(&old.statement),
                    guards,
                    terms: BTreeMap::new(),
                },
            );
        }
        Ok(())
    }

    fn dimensions(&mut self) -> Result<(), Error> {
        for (n, path) in numbered(&self.dir.join("dimensions"))? {
            self.ctx.notes.count("dimension");
            let old: old::Dimension = read_json(&path)?;
            let id = DimensionId::new(n);
            let old::PlainStatus::Active = old.status;
            let dim = Dimension {
                core: core(
                    old.title,
                    Lifecycle::Active {
                        since: self.status_since(&path, "\"status\": \"active\"")?,
                    },
                    old.rationale,
                    vec![self.created(&id.to_string(), &path)?],
                ),
                kind: from_value("dimension kind", json!(old.kind))?,
                meaning: old.meaning,
                degrees: old.degrees,
            };
            self.spec.dimensions.insert(id, dim);
        }
        Ok(())
    }

    fn areas(&mut self) -> Result<Vec<AreaCode>, Error> {
        let dir = self.dir.join("areas");
        let mut codes = Vec::new();
        for name in entries(&dir)? {
            let code = AreaCode::parse(&name).map_err(id_err)?;
            let adir = dir.join(&name);
            for e in entries(&adir)? {
                let known = [
                    "area.json",
                    "requirements",
                    "decisions",
                    "questions",
                    "assumptions",
                ];
                if !known.contains(&e.as_str()) {
                    return Err(Error::Input(format!(
                        "{}: the converter has no mapping for {e}",
                        adir.display()
                    )));
                }
            }
            self.ctx.notes.count("area");
            let path = adir.join("area.json");
            let old: old::Area = read_json(&path)?;
            let mut may_depend_on = BTreeSet::new();
            for d in &old.may_depend_on {
                may_depend_on.insert(AreaCode::parse(d).map_err(id_err)?);
            }
            let mut conditions = BTreeMap::new();
            for (dim, c) in &old.conditions {
                let c = match c {
                    old::AreaCondition::Applies => Condition::Applies,
                    old::AreaCondition::Excluded(r) => Condition::Excluded(reason(r)?),
                    old::AreaCondition::HandledBy(area) => {
                        let key = format!("handled-by-{}", area.to_lowercase());
                        self.spec
                            .file
                            .reasons
                            .entry(ReasonKey(key.clone()))
                            .or_insert_with(|| {
                                self.ctx.extra.handled_by_reason.replace("{area}", area)
                            });
                        Condition::Excluded(Reason::Shared(ReasonKey(key)))
                    }
                };
                conditions.insert(DimensionId::parse(dim).map_err(id_err)?, c);
            }
            let (risk, ceiling) = match &old.bounds {
                Some(b) => {
                    if let Some(cc) = &b.code_ceiling {
                        self.ctx
                            .notes
                            .drop("area code ceiling", format!("{name}: {cc}"));
                    }
                    let risk = match &b.risk {
                        Some(r) => from_value("risk", json!(r))?,
                        None => self.ctx.extra.area_risk,
                    };
                    let ceiling: Option<Rung> = match &b.spec_ceiling {
                        Some(r) => Some(from_value("ceiling", json!(r))?),
                        None => None,
                    };
                    (risk, ceiling)
                }
                None => (self.ctx.extra.area_risk, None),
            };
            if !old.reasons.is_empty() {
                self.ctx.notes.drop(
                    "area reasons (cited only by requirement conditions)",
                    format!(
                        "{name}: {}",
                        old.reasons.keys().cloned().collect::<Vec<_>>().join(", ")
                    ),
                );
            }
            let area = Area {
                name: old.name,
                purpose: old.purpose,
                may_depend_on,
                risk,
                autonomy: AreaAutonomy {
                    default: None,
                    ceiling,
                    kinds: BTreeMap::new(),
                    context: Default::default(),
                },
                conditions,
                deferrals: Vec::new(),
                writes: vec![self.created(&name, &path)?],
            };
            self.spec.areas.insert(
                code.clone(),
                AreaEntry {
                    area,
                    dictionary: Dictionary::new(),
                    findings: None,
                },
            );
            codes.push(code);
        }
        Ok(codes)
    }

    fn assumptions(&mut self, code: &AreaCode) -> Result<(), Error> {
        let interim: BTreeSet<String> = self
            .ctx
            .overnight
            .decisions
            .values()
            .filter_map(|r| match r {
                Ruled::Agent { assumption, .. } => Some(assumption.clone()),
                Ruled::Human => None,
            })
            .collect();
        let dir = self
            .dir
            .join("areas")
            .join(code.as_str())
            .join("assumptions");
        for (n, path) in numbered(&dir)? {
            self.ctx.notes.count("assumption");
            let old: old::Assumption = read_json(&path)?;
            let id = AssumptionId::new(code.clone(), n);
            let ids = id.to_string();
            if interim.contains(&ids) {
                self.interim.insert(id, old);
                continue;
            }
            let old::AssumptionStatus::Held = old.status;
            let old::AssumptionRecheck::By(by) = &old.recheck;
            let mut rationale = old.basis.clone();
            rationale.extend(self.evidence_lines(&old.evidence)?);
            let a = Assumption {
                core: core(
                    old.title.clone(),
                    Lifecycle::Active {
                        since: self.ctx.hist.added(&self.rel(&path)?)?,
                    },
                    rationale,
                    vec![self.created(&ids, &path)?],
                ),
                statement: self.ctx.rewrite(&old.statement),
                grade: Grade {
                    assessment: assessment(
                        self.ctx.extra.assumption_confidence,
                        Some(likelihood(&old.likelihood)?),
                    )?,
                    review: Point::Date(by.date),
                },
                signpost: old.signpost.clone(),
                verdict: Verdict::Open,
            };
            self.spec.assumptions.insert(id, a);
        }
        Ok(())
    }

    fn questions(&mut self, code: &AreaCode) -> Result<(), Error> {
        let dir = self.dir.join("areas").join(code.as_str()).join("questions");
        for (n, path) in numbered(&dir)? {
            self.ctx.notes.count("question");
            let old: old::Question = read_json(&path)?;
            let id = QuestionId::new(code.clone(), n);
            let ids = id.to_string();
            let old::QuestionStatus::Open(w) = old.status;
            self.ctx.notes.drop(
                "question next review (the spec's wait brings it back)",
                format!("{ids}: {}", w.next),
            );
            let mut c = core(
                old.title,
                Lifecycle::Proposed { since: w.since },
                old.context,
                vec![self.created(&ids, &path)?],
            );
            if let Some(d) = self.ctx.extra.deferrals.get(&ids) {
                c.deferrals = d.clone();
            }
            self.spec.questions.insert(
                id,
                Question {
                    core: c,
                    question: old.question,
                    options: BTreeMap::new(),
                    answer: None,
                },
            );
        }
        Ok(())
    }

    fn decisions(&mut self, code: &AreaCode) -> Result<(), Error> {
        let dir = self.dir.join("areas").join(code.as_str()).join("decisions");
        for (n, path) in numbered(&dir)? {
            self.ctx.notes.count("decision");
            let old: old::Decision = read_json(&path)?;
            let id = DecisionId::new(code.clone(), n);
            let ids = id.to_string();
            let old::DecisionStatus::Accepted(on) = old.status;
            if !old.allow.is_empty() {
                self.ctx.notes.allows.insert(ids.clone(), old.allow.clone());
            }
            let mut grounds = Citations::default();
            let mut on_behalf = None;
            let ruled = self.ctx.overnight.decisions.get(&ids);
            for a in old.assumes.keys() {
                let aid = AssumptionId::parse(a).map_err(id_err)?;
                match (self.interim.get(&aid), ruled) {
                    (
                        Some(asm),
                        Some(Ruled::Agent {
                            confidence,
                            assumption,
                        }),
                    ) if assumption == a => {
                        let old::AssumptionRecheck::By(by) = &asm.recheck;
                        let l = if *confidence >= Confidence::High {
                            Some(likelihood(&asm.likelihood)?)
                        } else {
                            None
                        };
                        on_behalf = Some(OnBehalf {
                            of: self.ctx.extra.human.clone(),
                            grade: Grade {
                                assessment: assessment(*confidence, l)?,
                                review: Point::Date(by.date),
                            },
                            why: asm.basis.join(" "),
                        });
                        self.ctx.notes.on_behalf.insert(a.clone(), ids.clone());
                    }
                    (Some(_), _) => {
                        return Err(Error::Input(format!(
                            "{ids} cites the interim assumption {a}, which is not its own"
                        )));
                    }
                    (None, _) => {
                        grounds.assumptions.insert(aid, Pin::at(placeholder()));
                    }
                }
            }
            if let (Some(Ruled::Agent { assumption, .. }), None) = (ruled, &on_behalf) {
                return Err(Error::Input(format!(
                    "{ids} was decided by the agent but does not cite {assumption}"
                )));
            }
            for f in old.evidence.keys() {
                let r = self.reports.get(f).ok_or_else(|| {
                    Error::Input(format!("{ids}: evidence {f} is not in evidence/"))
                })?;
                grounds.reports.insert(r.clone(), Pin::at(placeholder()));
            }
            let origin = self.origin(&ids, &path)?;
            let created = self.created(&ids, &path)?;
            let status = self.ctx.write(origin, on.on, WriteAct::Status);
            let mut options = BTreeMap::from([(
                OptionKey(old.chosen.key.clone()),
                ChoiceOption::summary(old.chosen.summary),
            )]);
            let mut rejected = BTreeMap::new();
            for (k, r) in old.rejected {
                options.insert(OptionKey(k.clone()), ChoiceOption::summary(r.summary));
                rejected.insert(OptionKey(k), r.because);
            }
            let d = Decision {
                core: core(
                    old.title,
                    Lifecycle::Active { since: on.on },
                    old.context,
                    vec![created, status],
                ),
                question: String::new(),
                options,
                ruling: old.ruling,
                chosen: Chosen {
                    key: OptionKey(old.chosen.key),
                    because: old.chosen.because,
                },
                rejected,
                lock_in: from_value::<LockIn>("lock-in", json!(old.lock_in))?,
                grounds,
                answers: None,
                on_behalf,
            };
            self.spec.decisions.insert(id, d);
        }
        Ok(())
    }

    fn requirements(&mut self, code: &AreaCode) -> Result<(), Error> {
        let dir = self
            .dir
            .join("areas")
            .join(code.as_str())
            .join("requirements");
        let sr = &self.ctx.extra.subject_rewrite;
        let (old_term, new_term) = (sr.old_term.clone(), sr.new_term.clone());
        for (n, path) in numbered(&dir)? {
            self.ctx.notes.count("requirement");
            let old: old::Requirement = read_json(&path)?;
            let id = RequirementId::new(code.clone(), n);
            let ids = id.to_string();
            let old::RequirementStatus::Active(active) = old.status;
            let old::Implementation::Planned(planned) = active.implementation;
            self.ctx.notes.drop(
                "requirement planned next review",
                format!("{ids}: {}", planned.next),
            );
            if !old.conditions.is_empty() {
                self.ctx.notes.drop(
                    "requirement conditions",
                    format!(
                        "{ids}: {}",
                        serde_json::to_string(&old.conditions).map_err(|source| Error::Json {
                            path: path.clone(),
                            source
                        })?
                    ),
                );
            }
            let statement = self.ctx.rewrite(&old.statement);
            let old::Level::System { refines } = old.level;
            let parents = Parents {
                first: FirstParent {
                    parent: ParentId::parse(&refines.parent).map_err(id_err)?,
                    pin: Pin::at(placeholder()),
                },
                later: Vec::new(),
            };
            let enforcers = old
                .enforced_by
                .into_iter()
                .map(|e| match e {
                    old::Enforcer::Construction { by } => {
                        self.ctx
                            .notes
                            .drop("construction enforcer `by`", format!("{ids}: {by}"));
                        Enforcer::Construction
                    }
                    old::Enforcer::Test {
                        why_not_construction,
                    } => Enforcer::Test {
                        why_not_stronger: why_not_construction,
                    },
                })
                .collect();
            let mut cites = Citations::default();
            for d in old.decisions.keys() {
                cites.decisions.insert(
                    DecisionId::parse(d).map_err(id_err)?,
                    Pin::at(placeholder()),
                );
            }
            for t in old.terms.keys() {
                if *t == old_term && statement != old.statement {
                    cites
                        .terms
                        .insert(TermName(new_term.clone()), placeholder());
                    if !has_word(&statement, &old_term) {
                        continue;
                    }
                }
                cites.terms.insert(TermName(t.clone()), placeholder());
            }
            let origin = self.origin(&ids, &path)?;
            let want = self.ctx.ladder(origin);
            let had = match &old.spec_mode {
                old::Mode::Options(o) => Ok(Ladder::Options(from_value("order", json!(o))?)),
                old::Mode::Autonomous => Ok(Ladder::Autonomous),
                old::Mode::Unknown { reason } => Err(format!("unknown:{reason}")),
            };
            if had != Ok(want) {
                let had = had.map_or_else(|u| u, |l| l.to_string());
                self.ctx
                    .notes
                    .mode_mismatches
                    .push(format!("{ids}: 0.6.0 spec_mode {had}, written as {want}"));
            }
            let code_mode = match old.code_mode {
                old::Mode::Unknown { reason } => Mode::Unknown(reason),
                other => {
                    return Err(Error::Input(format!(
                        "{ids}: code mode {other:?} has no mapping"
                    )));
                }
            };
            let created = self.created(&ids, &path)?;
            let status = self.ctx.write(origin, planned.since, WriteAct::Status);
            let r = Requirement {
                core: core(
                    old.title,
                    Lifecycle::Active {
                        since: planned.since,
                    },
                    old.rationale,
                    vec![created, status],
                ),
                statement,
                parents,
                risk: self.ctx.extra.requirement_risk,
                lock_in: from_value("lock-in", json!(old.lock_in))?,
                enforcers,
                anchors: Default::default(),
                cites,
                code_mode,
            };
            self.spec.requirements.insert(id, r);
        }
        Ok(())
    }

    /// Bring in the old tool's built-in terms that the converted statements use or cite, since
    /// spottor's built-in terms are fewer. A citation of one of spottor's own built-ins is
    /// dropped: spottor records those itself.
    fn core_terms(&mut self, path: &Path) -> Result<(), Error> {
        let old: BTreeMap<String, old::Term> = read_json(path)?;
        let extra = &self.ctx.extra;
        let mut statements: Vec<&str> = Vec::new();
        statements.extend(self.spec.needs.values().map(|n| n.statement.as_str()));
        statements.extend(self.spec.non_goals.values().map(|n| n.statement.as_str()));
        statements.extend(
            self.spec
                .requirements
                .values()
                .map(|r| r.statement.as_str()),
        );
        statements.extend(self.spec.assumptions.values().map(|a| a.statement.as_str()));
        let padded: Vec<String> = statements.iter().map(|s| pad(s)).collect();
        let cited: BTreeSet<String> = self
            .spec
            .requirements
            .values()
            .flat_map(|r| r.cites.terms.keys().map(|t| t.0.clone()))
            .collect();
        let mut added = Vec::new();
        for (name, t) in old {
            if self.spec.dictionary.contains_key(&TermName(name.clone()))
                || extra.builtin_terms.contains(&name)
            {
                continue;
            }
            let kind = term_kind(&format!("core term kind of {name}"), t.kind)?;
            let used = cited.contains(&name)
                || term_forms(&name, &kind)
                    .iter()
                    .any(|f| padded.iter().any(|p| p.contains(&pad(f))));
            if !used {
                continue;
            }
            let definition = extra
                .term_overrides
                .get(&name)
                .cloned()
                .unwrap_or(t.definition);
            let status: TermStatus = from_value(&format!("core term status of {name}"), t.status)?;
            added.push(name.clone());
            self.spec.dictionary.insert(
                TermName(name),
                Term {
                    kind,
                    definition,
                    status,
                },
            );
        }
        self.ctx.notes.dropped.insert(
            "core terms brought into the spec dictionary".to_owned(),
            added,
        );
        // A built-in term the spec defines itself stays cited: the spec's definition holds.
        let builtin: Vec<String> = extra
            .builtin_terms
            .iter()
            .filter(|b| !self.spec.dictionary.contains_key(&TermName((*b).clone())))
            .cloned()
            .collect();
        for (id, r) in &mut self.spec.requirements {
            for b in &builtin {
                if r.cites.terms.remove(&TermName(b.clone())).is_some() {
                    self.ctx.notes.drop(
                        "citations of spottor's built-in terms",
                        format!("{id}: {b}"),
                    );
                }
            }
        }
        Ok(())
    }

    /// Carry each allow whose code spottor has into the item's own allows; list the rest as dropped.
    fn allows(&mut self) -> Result<(), Error> {
        for (ids, codes) in &self.ctx.notes.allows {
            for (old_code, why) in codes {
                let Some(code) = self.ctx.extra.allow_codes.get(old_code) else {
                    self.ctx
                        .notes
                        .dropped
                        .entry("allows with no spottor counterpart".to_owned())
                        .or_default()
                        .push(format!("{ids} {old_code}"));
                    continue;
                };
                let code = spottor::diag::Code::find(code)
                    .ok_or_else(|| Error::Input(format!("no spottor code {code}")))?;
                let id = ItemId::parse(ids).map_err(|e| Error::Input(format!("{ids}: {e}")))?;
                self.spec
                    .core_mut(&id)
                    .ok_or_else(|| Error::Input(format!("allow on a missing item {ids}")))?
                    .allow
                    .insert(code, why.clone())
                    .map_err(|e| Error::Input(format!("{ids} {old_code}: {e}")))?;
            }
        }
        Ok(())
    }

    /// Point every link at the current revision (and grade) of its target.
    fn pin(&mut self) -> Result<(), Error> {
        let spec = &self.spec;
        let pin = |id: ItemId| -> Result<Pin, Error> {
            let item = spec
                .item(&id)
                .ok_or_else(|| Error::Input(format!("a link names {id}, which does not exist")))?;
            Ok(Pin {
                revision: item.revision(),
                grade: item.assessment(),
            })
        };
        let term = |t: &TermName| -> Result<Revision, Error> {
            spec.dictionary.get(t).map(Term::revision).ok_or_else(|| {
                Error::Input(format!(
                    "a citation names the term `{t}`, which no dictionary holds"
                ))
            })
        };
        let cite = |c: &Citations| -> Result<Citations, Error> {
            let mut out = Citations::default();
            for k in c.decisions.keys() {
                out.decisions.insert(k.clone(), pin(k.clone().into())?);
            }
            for k in c.assumptions.keys() {
                out.assumptions.insert(k.clone(), pin(k.clone().into())?);
            }
            for k in c.reports.keys() {
                out.reports.insert(k.clone(), pin(k.clone().into())?);
            }
            for k in c.terms.keys() {
                out.terms.insert(k.clone(), term(k)?);
            }
            Ok(out)
        };
        let mut reqs = BTreeMap::new();
        for (id, r) in &spec.requirements {
            let mut p = r.parents.clone();
            p.first.pin = pin(p.first.parent.clone().into())?;
            for l in &mut p.later {
                l.pin = pin(l.parent.clone().into())?;
            }
            reqs.insert(id.clone(), (p, cite(&r.cites)?));
        }
        let mut decs = BTreeMap::new();
        for (id, d) in &spec.decisions {
            decs.insert(id.clone(), cite(&d.grounds)?);
        }
        let mut needs = BTreeMap::new();
        for (id, n) in &spec.needs {
            let mut s = n.serves.clone();
            for (g, l) in &mut s {
                l.revision = pin(ItemId::Group(*g))?.revision;
            }
            needs.insert(*id, s);
        }
        for (id, (p, c)) in reqs {
            if let Some(r) = self.spec.requirements.get_mut(&id) {
                r.parents = p;
                r.cites = c;
            }
        }
        for (id, c) in decs {
            if let Some(d) = self.spec.decisions.get_mut(&id) {
                d.grounds = c;
            }
        }
        for (id, s) in needs {
            if let Some(n) = self.spec.needs.get_mut(&id) {
                n.serves = s;
            }
        }
        Ok(())
    }
}

/// `6mo` as words, for the recheck reason.
fn every_words(s: &str) -> Result<String, Error> {
    let (n, unit) = s.split_at(s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()));
    let n: u32 = n
        .parse()
        .map_err(|e| Error::Input(format!("recheck `{s}`: {e}")))?;
    let words = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    let number = words
        .get(n as usize)
        .map_or_else(|| n.to_string(), |w| (*w).to_owned());
    let unit = match unit {
        "mo" => "month",
        "w" => "week",
        "d" => "day",
        "y" => "year",
        other => return Err(Error::Input(format!("recheck unit `{other}`"))),
    };
    Ok(if n == 1 {
        unit.to_owned()
    } else {
        format!("{number} {unit}s")
    })
}

/// The plain vocabulary, flattened: each word with every inflection 0.6.0 recorded.
/// Words added to the vocabulary as they are, beyond 0.6.0's.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExtraWords {
    #[allow(dead_code)]
    comment: String,
    words: Vec<String>,
}

fn vocabulary(path: &Path, notes: &mut Notes) -> Result<Vocabulary, Error> {
    let old: BTreeMap<String, Value> = read_json(path)?;
    let mut words = BTreeSet::new();
    fn inflections(v: &Value, out: &mut BTreeSet<String>) {
        if let Value::Object(m) = v {
            for inner in m.values() {
                match inner {
                    Value::Object(f) => {
                        for form in f.values() {
                            if let Value::String(s) = form {
                                out.insert(s.clone());
                            }
                        }
                    }
                    Value::String(s) => {
                        out.insert(s.clone());
                    }
                    _ => {}
                }
            }
        }
    }
    for (w, v) in &old {
        notes.count("vocabulary word");
        words.insert(w.clone());
        inflections(v, &mut words);
    }
    Ok(Vocabulary { words })
}

/// Load the written spec back with spottor's own loader: it must load whole, with no diagnostic,
/// equal to what was built, and every link must pin its target's current revision and grade.
fn verify(dir: &Path, built: &Spec) -> Result<(), Error> {
    let fail = |m: String| Error::Input(format!("verification of {}: {m}", dir.display()));
    let loaded =
        match spottor::store::load(dir, Path::new("spec")).map_err(|e| fail(e.to_string()))? {
            spottor::store::load::Outcome::Loaded(l) => l,
            spottor::store::load::Outcome::Unreadable(d) => {
                return Err(fail(format!("spec.json does not load: {d:?}")));
            }
        };
    if !loaded.diagnostics.is_empty() || !loaded.unloaded.is_empty() {
        return Err(fail(format!(
            "{:?} {:?}",
            loaded.diagnostics, loaded.unloaded
        )));
    }
    if loaded.spec != *built {
        return Err(fail(
            "the loaded spec differs from the one built".to_owned(),
        ));
    }
    let spec = &loaded.spec;
    let mut stale = Vec::new();
    for (id, item) in spec.items() {
        for (target, revision) in item.links() {
            match spec.item(&target) {
                Some(t) if t.revision() == revision => {}
                _ => stale.push(format!("{id} -> {target}")),
            }
        }
    }
    let cites = spec
        .requirements
        .iter()
        .map(|(id, r)| (ItemId::from(id.clone()), &r.cites))
        .chain(
            spec.decisions
                .iter()
                .map(|(id, d)| (ItemId::from(id.clone()), &d.grounds)),
        );
    for (id, c) in cites {
        for (target, pin) in c.items() {
            let grade = spec.item(&target).and_then(|t| t.assessment());
            if pin.grade != grade {
                stale.push(format!("{id} -> {target} (grade)"));
            }
        }
        for (term, revision) in &c.terms {
            if spec.dictionary.get(term).map(Term::revision).as_ref() != Some(revision) {
                stale.push(format!("{id} -> term {term}"));
            }
        }
    }
    if !stale.is_empty() {
        return Err(fail(format!(
            "links not at their target's revision: {stale:?}"
        )));
    }
    Ok(())
}

struct Args {
    input: PathBuf,
    output: PathBuf,
    data: PathBuf,
    notes: PathBuf,
    config: PathBuf,
    core_terms: PathBuf,
}

fn args() -> Result<Args, Error> {
    let mut map = BTreeMap::new();
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let value = it
            .next()
            .ok_or_else(|| Error::Usage(format!("{flag} needs a value")))?;
        map.insert(flag, PathBuf::from(value));
    }
    let mut take = |k: &str| {
        map.remove(k)
            .ok_or_else(|| Error::Usage(format!("{k} is missing")))
    };
    let a = Args {
        input: take("--input")?,
        output: take("--output")?,
        data: take("--data")?,
        notes: take("--notes")?,
        config: take("--config")?,
        core_terms: take("--core-terms")?,
    };
    if let Some(k) = map.keys().next() {
        return Err(Error::Usage(format!("unknown flag {k}")));
    }
    Ok(a)
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_err(parent))?;
    }
    fs::write(path, bytes).map_err(io_err(path))
}

fn run() -> Result<(), Error> {
    let a = args()?;
    let extra: Extra = read_json(&a.data.join("extra.json"))?;
    let overnight: Overnight = read_json(&a.data.join("overnight.json"))?;
    let hist = History::read(&a.input, &extra.baseline)?;

    // The input: one spec directory and the vocabulary.
    let mut spec_dirs = Vec::new();
    for name in entries(&a.input)? {
        let p = a.input.join(&name);
        if name == "words.json" {
            continue;
        }
        if p.join("spec.json").is_file() {
            spec_dirs.push(name);
        } else {
            return Err(Error::Input(format!(
                "{}: the converter has no mapping for it",
                p.display()
            )));
        }
    }
    let [spec_name] = spec_dirs.as_slice() else {
        return Err(Error::Input(format!(
            "expected one spec in {}, found {spec_dirs:?}",
            a.input.display()
        )));
    };
    let dir = a.input.join(spec_name);
    let old_spec: old::SpecFile = read_json(&dir.join("spec.json"))?;

    let mut c = Converter {
        ctx: Ctx {
            extra,
            overnight,
            hist,
            notes: Notes::default(),
        },
        rel_root: PathBuf::from(spec_name),
        dir: dir.clone(),
        spec: Spec::new(SpecFile {
            format: FormatRecord {
                version: FORMAT_VERSION,
            },
            title: String::new(),
            settings: Settings::default(),
            subjects: Subjects::default(),
            dimensions: BTreeMap::new(),
            reasons: BTreeMap::new(),
            events: BTreeMap::new(),
            autonomy: AutonomySetup {
                default: DefaultMode::Autonomous,
                ceiling: Rung::Autonomous,
                kinds: BTreeMap::new(),
                context: Default::default(),
            },
            risk_binding: BTreeMap::new(),
            criticality: None,
            writes: Vec::new(),
        }),
        reports: BTreeMap::new(),
        markdown: BTreeMap::new(),
        interim: BTreeMap::new(),
    };
    c.check_layout()?;
    c.ctx.notes.drop(
        "generated views (spottor renders its own)",
        format!("{spec_name}/generated"),
    );
    c.spec.file = c.setup(old_spec.max_words, &old_spec.wait, &old_spec)?;
    c.spec.dictionary = c.dictionary()?;
    c.evidence()?;
    c.groups()?;
    c.needs()?;
    c.non_goals()?;
    c.dimensions()?;
    let codes = c.areas()?;
    for code in &codes {
        c.assumptions(code)?;
    }
    for code in &codes {
        c.questions(code)?;
        c.decisions(code)?;
        c.requirements(code)?;
    }
    for aid in c.interim.keys() {
        let a = aid.to_string();
        if !c.ctx.notes.on_behalf.contains_key(&a) {
            return Err(Error::Input(format!(
                "the interim assumption {a} is cited by no decision"
            )));
        }
    }
    for r in c.spec.requirements.values() {
        for a in r.cites.assumptions.keys() {
            if c.interim.contains_key(a) {
                return Err(Error::Input(format!(
                    "a requirement cites the interim assumption {a}"
                )));
            }
        }
    }
    c.core_terms(&a.core_terms)?;
    c.pin()?;
    c.allows()?;
    let ids: Vec<ItemId> = c.spec.items().map(|(id, _)| id).collect();
    for id in &ids {
        spottor::lang::record_terms(&mut c.spec, id);
    }

    // Write: the output must be new, or a previous output of this converter.
    if a.output.exists() {
        let names = entries(&a.output)?;
        let ours = names
            .iter()
            .all(|n| n == "words.json" || a.output.join(n).join("spec.json").is_file());
        if !ours {
            return Err(Error::Input(format!(
                "{} exists and is not an earlier output; remove it first",
                a.output.display()
            )));
        }
        fs::remove_dir_all(&a.output).map_err(io_err(&a.output))?;
    }
    let out_spec = a.output.join(spec_name);
    for (rel, bytes) in spottor::store::render(&c.spec)? {
        write_file(&out_spec.join(rel), &bytes)?;
    }
    for (name, bytes) in &c.markdown {
        let id = &c.reports[name];
        let sidecar = spottor::store::layout::item_path(&ItemId::Report(id.clone()));
        let dir = sidecar
            .parent()
            .ok_or_else(|| Error::Input(format!("{} has no directory", sidecar.display())))?;
        write_file(&out_spec.join(dir).join(name), bytes)?;
    }
    verify(&out_spec, &c.spec)?;
    let mut vocab = vocabulary(&a.input.join("words.json"), &mut c.ctx.notes)?;
    let extra: ExtraWords = read_json(&a.data.join("extra-words.json"))?;
    vocab.words.extend(extra.words);
    write_file(
        &a.output.join("words.json"),
        spottor::store::canonical::to_canonical(&vocab)?.as_bytes(),
    )?;
    let config = format!(
        "# spottor's configuration. Written by the converter from toulmin.toml.\n[spec]\nvocabulary = \"{}\"\n",
        c.ctx.extra.vocabulary_path
    );
    write_file(&a.config, config.as_bytes())?;

    // Notes: what spottor has no place for, and the counts.
    let mut counts_out = BTreeMap::new();
    for (id, _) in c.spec.items() {
        *counts_out.entry(id.kind().name()).or_insert(0usize) += 1;
    }
    counts_out.insert("area", c.spec.areas.len());
    counts_out.insert("term", c.spec.dictionary.len());
    counts_out.insert("vocabulary word", vocab.words.len());
    let n = &c.ctx.notes;
    let notes = json!({
        "counts_in": n.counts_in,
        "counts_out": counts_out,
        "allows": n.allows,
        "on_behalf": n.on_behalf,
        "mode_mismatches": n.mode_mismatches,
        "dropped": n.dropped,
    });
    let text = serde_json::to_string_pretty(&notes).map_err(|source| Error::Json {
        path: a.notes.clone(),
        source,
    })?;
    write_file(&a.notes, format!("{text}\n").as_bytes())?;
    for (k, v) in &n.counts_in {
        println!("in  {k}: {v}");
    }
    for (k, v) in &counts_out {
        println!("out {k}: {v}");
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("spottor-convert: {e}");
            std::process::ExitCode::from(2)
        }
    }
}
