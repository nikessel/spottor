//! Load a spec from disk. A malformed file is reported with its path and reason and none of it is
//! loaded; every other file still loads.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::{DeserializeOwned, IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::layout::{
    self, AREA_JSON, AREAS_DIR, CODE_JSON, DICTIONARY_JSON, FINDINGS_MD, SPEC_JSON,
};
use super::save::{RetiredFile, render};
use crate::diag::{Code, Diagnostic, Subject};
use crate::model::activity::{ACTIVITY_LOG, Activity, ActivityLog, LogError};
use crate::model::grade::likelihoods_below_high;
use crate::model::id::{AreaCode, AreaId, ItemId, Number, ReportId, SpecId};
use crate::model::link::{group_links_without_grade, parents_without_reason};
use crate::model::revision::Revision;
use crate::model::setup::{Compatibility, FORMAT_VERSION, FormatVersion, SpecFile};
use crate::model::spec::AreaEntry;
use crate::model::{ItemKind, Spec};

/// A file system error that stops a load (unlike a malformed file, which is a diagnostic).
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// A file or directory could not be read.
    #[error("cannot read {}: {source}", path.display())]
    Io {
        /// The path.
        path: PathBuf,
        /// The cause.
        #[source]
        source: io::Error,
    },
    /// The spec could not be rendered to compare with the disk.
    #[error(transparent)]
    Render(#[from] super::canonical::CanonicalError),
}

/// A loaded spec.
#[derive(Debug, Clone)]
pub struct Loaded {
    /// The spec.
    pub spec: Spec,
    /// What loading found: malformed and non-canonical files, ids held twice.
    pub diagnostics: Vec<Diagnostic>,
    /// The bytes of every layout file read, by path relative to the spec directory.
    pub disk: BTreeMap<PathBuf, Vec<u8>>,
    /// Files that did not load; never rewritten or removed by spottor.
    pub unloaded: BTreeSet<PathBuf>,
    /// The spec's format version when it is newer than this build writes, within its caret
    /// range: it was read, skipping fields this build does not know, and must not be written.
    pub newer_in_range: Option<FormatVersion>,
}

/// The result of a load.
#[derive(Debug, Clone)]
pub enum Outcome {
    /// The spec loaded (perhaps with some files left out).
    Loaded(Box<Loaded>),
    /// `spec.json` itself cannot be read; nothing loaded.
    Unreadable(Vec<Diagnostic>),
}

struct Reader<'a> {
    dir: &'a Path,
    shown: &'a Path,
    diags: Vec<Diagnostic>,
    disk: BTreeMap<PathBuf, Vec<u8>>,
    unloaded: BTreeSet<PathBuf>,
    /// Fields this build does not know are skipped (a newer format within the caret range), not refused.
    skip_unknown: bool,
}

/// Which raw checks a file needs before it is typed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// One item of a kind.
    Item(ItemKind),
    /// A retired file of a kind: items under `/items`.
    Retired(ItemKind),
    /// Anything else.
    Other,
}

fn io_err(path: &Path) -> impl FnOnce(io::Error) -> LoadError + '_ {
    move |source| LoadError::Io {
        path: path.to_owned(),
        source,
    }
}

impl Reader<'_> {
    fn shown(&self, rel: &Path) -> PathBuf {
        self.shown.join(rel)
    }

    fn malformed(&mut self, rel: &Path, subject: Subject, why: String) {
        let d = Diagnostic::new(
            Code::MalformedFile,
            subject,
            format!("{} is malformed: {why}", self.shown(rel).display()),
        )
        .at(self.shown(rel))
        .help("fix the file by hand; none of it is loaded until it reads");
        self.diags.push(d);
        self.unloaded.insert(rel.to_owned());
    }

    fn bytes(&mut self, rel: &Path) -> Result<Option<Vec<u8>>, LoadError> {
        let path = self.dir.join(rel);
        match fs::read(&path) {
            Ok(b) => {
                self.disk.insert(rel.to_owned(), b.clone());
                Ok(Some(b))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_err(&path)(e)),
        }
    }

    fn text(&mut self, rel: &Path, subject: Subject) -> Result<Option<String>, LoadError> {
        let Some(b) = self.bytes(rel)? else {
            return Ok(None);
        };
        match String::from_utf8(b) {
            Ok(s) => Ok(Some(s)),
            Err(e) => {
                self.malformed(rel, subject, format!("not UTF-8: {e}"));
                Ok(None)
            }
        }
    }

    /// Read one JSON file as `T`; `None` (with a diagnostic) when it does not read.
    fn json<T: DeserializeOwned + Serialize>(
        &mut self,
        rel: &Path,
        subject: Subject,
        shape: Shape,
    ) -> Result<Option<T>, LoadError> {
        let Some(bytes) = self.bytes(rel)? else {
            return Ok(None);
        };
        self.parse(rel, &bytes, subject, shape)
    }

    fn parse<T: DeserializeOwned + Serialize>(
        &mut self,
        rel: &Path,
        bytes: &[u8],
        subject: Subject,
        shape: Shape,
    ) -> Result<Option<T>, LoadError> {
        let raw: Value = match serde_json::from_slice(bytes) {
            Ok(v) => v,
            Err(e) => {
                self.malformed(rel, subject, e.to_string());
                return Ok(None);
            }
        };
        if self.raw_checks(rel, bytes, &raw, &subject, shape) {
            // A fixed error as well: lowering the rule's own code must not let the file drop
            // out of the spec unseen.
            self.malformed(
                rel,
                subject,
                "it breaks the rule reported with it".to_owned(),
            );
            return Ok(None);
        }
        let typed: T = match serde_json::from_slice(bytes) {
            Ok(t) => t,
            Err(e) => {
                self.malformed(rel, subject, e.to_string());
                return Ok(None);
            }
        };
        let back = serde_json::to_value(&typed).map_err(super::canonical::CanonicalError::from)?;
        let mut unknown = Vec::new();
        unknown_fields(&raw, &back, String::new(), &mut unknown);
        if !unknown.is_empty() && !self.skip_unknown {
            self.malformed(
                rel,
                subject,
                format!("unknown field {}", unknown.join(", ")),
            );
            return Ok(None);
        }
        Ok(Some(typed))
    }

    /// Checks on the raw JSON that name a rule more precisely than a parse error would.
    fn raw_checks(
        &mut self,
        rel: &Path,
        bytes: &[u8],
        raw: &Value,
        subject: &Subject,
        shape: Shape,
    ) -> bool {
        let at = self.shown(rel);
        let mut found = Vec::new();
        if let Shape::Retired(_) = shape {
            for (section, key) in retired_keys_twice(bytes) {
                let s = ItemId::parse(&key).map_or_else(|_| subject.clone(), Subject::Item);
                found.push(
                    Diagnostic::new(
                        Code::IdHeldTwice,
                        s,
                        format!("{key} is written twice under /{section}; a reader keeps only the last copy, so the file is not loaded"),
                    )
                    .help("keep one; an id names one item, and a retired id is never given again"),
                );
            }
        }
        for ptr in likelihoods_below_high(raw) {
            found.push(
                Diagnostic::new(
                    Code::LikelihoodBelowHigh,
                    subject.clone(),
                    format!("a grade gives a likelihood below high confidence (at {ptr}); the file is not loaded"),
                )
                .help("raise the confidence to high, or remove the likelihood"),
            );
        }
        let items: Vec<(Subject, &Value, String)> = match shape {
            Shape::Item(_) => vec![(subject.clone(), raw, String::new())],
            Shape::Retired(_) => raw
                .get("items")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .map(|(k, v)| {
                    let s = ItemId::parse(k).map_or_else(|_| subject.clone(), Subject::Item);
                    (s, v, format!("/items/{k}"))
                })
                .collect(),
            Shape::Other => Vec::new(),
        };
        let kind = match shape {
            Shape::Item(k) | Shape::Retired(k) => Some(k),
            Shape::Other => None,
        };
        for (s, v, prefix) in items {
            if kind == Some(ItemKind::Requirement) {
                for ptr in parents_without_reason(v) {
                    found.push(
                        Diagnostic::new(Code::ParentWithoutReason, s.clone(), format!("the parent at {prefix}{ptr} has no reason; each parent after the first holds its own"))
                            .help("add a `reason` to the link: why the requirement also refines this parent"),
                    );
                }
            }
            if kind == Some(ItemKind::Need) {
                for g in group_links_without_grade(v) {
                    found.push(
                        Diagnostic::new(Code::UngradedGroupLink, s.clone(), format!("the link to {g} has no grade; each link from a need to a group holds one"))
                            .help("add a `grade` with confidence and review point to the link"),
                    );
                }
            }
        }
        let any = !found.is_empty();
        self.diags
            .extend(found.into_iter().map(|d| d.at(at.clone())));
        any
    }
}

/// Keys written more than once under `/items` or `/tombstones` of a retired file, with the
/// section. A JSON object keeps the last of two equal keys, so the first copy is otherwise lost
/// without a word.
fn retired_keys_twice(bytes: &[u8]) -> Vec<(&'static str, String)> {
    #[derive(Default)]
    struct Keys(Vec<String>);
    impl<'de> Deserialize<'de> for Keys {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct V;
            impl<'de> Visitor<'de> for V {
                type Value = Keys;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("an object")
                }
                fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Keys, A::Error> {
                    let mut keys = Vec::new();
                    while let Some(k) = map.next_key::<String>()? {
                        map.next_value::<IgnoredAny>()?;
                        keys.push(k);
                    }
                    Ok(Keys(keys))
                }
            }
            d.deserialize_map(V)
        }
    }
    #[derive(Deserialize)]
    struct Raw {
        #[serde(default)]
        items: Keys,
        #[serde(default)]
        tombstones: Keys,
    }
    // A file of another shape fails the typed parse later, with its own message.
    let Ok(raw) = serde_json::from_slice::<Raw>(bytes) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (section, Keys(keys)) in [("items", raw.items), ("tombstones", raw.tombstones)] {
        let mut seen = BTreeSet::new();
        let mut twice = BTreeSet::new();
        for k in keys {
            if !seen.insert(k.clone()) {
                twice.insert(k);
            }
        }
        out.extend(twice.into_iter().map(|k| (section, k)));
    }
    out
}

/// Keys present in `raw` but not in `back` (the typed value written back), other than empty ones:
/// a field left out when it holds its default (`false`, nothing) asks nothing if misspelled.
fn unknown_fields(raw: &Value, back: &Value, at: String, out: &mut Vec<String>) {
    match (raw, back) {
        (Value::Object(r), Value::Object(b)) => {
            for (k, v) in r {
                let path = format!("{at}/{k}");
                match b.get(k) {
                    Some(bv) => unknown_fields(v, bv, path, out),
                    None if is_empty(v) => {}
                    None => out.push(format!("`{path}`")),
                }
            }
        }
        (Value::Array(r), Value::Array(b)) if r.len() == b.len() => {
            for (i, (rv, bv)) in r.iter().zip(b).enumerate() {
                unknown_fields(rv, bv, format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

fn is_empty(v: &Value) -> bool {
    match v {
        Value::Null | Value::Bool(false) => true,
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    }
}

/// Load the spec in `dir` (absolute); `shown` is its path relative to the repository, for messages.
///
/// # Errors
///
/// Fails with `LoadError::Io` when `spec.json` is missing or a file or directory of the spec cannot
/// be read, and `LoadError::Render` when the spec cannot be rendered to compare with the disk. A
/// malformed file is a diagnostic in the outcome, not an error.
pub fn load(dir: &Path, shown: &Path) -> Result<Outcome, LoadError> {
    let mut r = Reader {
        dir,
        shown,
        diags: Vec::new(),
        disk: BTreeMap::new(),
        unloaded: BTreeSet::new(),
        skip_unknown: false,
    };
    let spec_rel = Path::new(SPEC_JSON);
    let Some(bytes) = r.bytes(spec_rel)? else {
        return Err(io_err(&dir.join(SPEC_JSON))(io::Error::new(
            io::ErrorKind::NotFound,
            "no spec.json",
        )));
    };
    let newer_in_range = match written_version(&bytes) {
        Some(v) => match v.compatibility() {
            Compatibility::Same => None,
            Compatibility::NewerInRange => Some(v),
            Compatibility::NewerOutOfRange => {
                let d = Diagnostic::new(
                    Code::NewerFormat,
                    Subject::Spec,
                    format!(
                        "the spec is written in format version {v}; this spottor reads format {} and older",
                        FORMAT_VERSION.caret_range()
                    ),
                )
                .at(r.shown(spec_rel))
                .help("install a newer spottor to read this spec");
                return Ok(Outcome::Unreadable(vec![d]));
            }
        },
        None => None,
    };
    r.skip_unknown = newer_in_range.is_some();
    let Some(file) = r.parse::<SpecFile>(
        spec_rel,
        &bytes,
        Subject::File(r.shown(spec_rel)),
        Shape::Other,
    )?
    else {
        return Ok(Outcome::Unreadable(r.diags));
    };
    let mut spec = Spec::new(file);
    if let Some(d) = r.json(Path::new(DICTIONARY_JSON), Subject::Spec, Shape::Other)? {
        spec.dictionary = d;
    }
    spec.findings = r.text(Path::new(FINDINGS_MD), Subject::Spec)?;
    let code_rel = Path::new(CODE_JSON);
    if let Some(c) = r.json(code_rel, Subject::File(r.shown(code_rel)), Shape::Other)? {
        spec.code = c;
    }
    spec.activity = activity_log(&mut r)?;

    spec_kind(
        &mut r,
        &mut spec,
        ItemKind::Need,
        |s| &mut s.needs,
        SpecId::new,
    )?;
    spec_kind(
        &mut r,
        &mut spec,
        ItemKind::NonGoal,
        |s| &mut s.non_goals,
        SpecId::new,
    )?;
    spec_kind(
        &mut r,
        &mut spec,
        ItemKind::Group,
        |s| &mut s.groups,
        SpecId::new,
    )?;
    spec_kind(
        &mut r,
        &mut spec,
        ItemKind::Dimension,
        |s| &mut s.dimensions,
        SpecId::new,
    )?;
    spec_kind(
        &mut r,
        &mut spec,
        ItemKind::Report,
        |s| &mut s.reports,
        |n| ReportId::Spec(SpecId::new(n)),
    )?;
    spec_kind(
        &mut r,
        &mut spec,
        ItemKind::CheckIn,
        |s| &mut s.check_ins,
        SpecId::new,
    )?;

    let areas_dir = dir.join(AREAS_DIR);
    if areas_dir.is_dir() {
        for (name, path) in entries(&areas_dir)? {
            let rel = PathBuf::from(AREAS_DIR).join(&name);
            let Ok(code) = AreaCode::parse(&name) else {
                stray(
                    &mut r,
                    &rel,
                    "is not an area: an area directory is named by its code, as CORE",
                );
                continue;
            };
            if !path.is_dir() {
                stray(&mut r, &rel, "is not part of the layout");
                continue;
            }
            load_area(&mut r, &mut spec, &code)?;
        }
    }

    retired(&mut r, &mut spec, ItemKind::Need, |s| &mut s.needs)?;
    retired(&mut r, &mut spec, ItemKind::NonGoal, |s| &mut s.non_goals)?;
    retired(&mut r, &mut spec, ItemKind::Group, |s| &mut s.groups)?;
    retired(&mut r, &mut spec, ItemKind::Dimension, |s| {
        &mut s.dimensions
    })?;
    retired(&mut r, &mut spec, ItemKind::Report, |s| &mut s.reports)?;
    retired(&mut r, &mut spec, ItemKind::Requirement, |s| {
        &mut s.requirements
    })?;
    retired(&mut r, &mut spec, ItemKind::Decision, |s| &mut s.decisions)?;
    retired(&mut r, &mut spec, ItemKind::Question, |s| &mut s.questions)?;
    retired(&mut r, &mut spec, ItemKind::Assumption, |s| {
        &mut s.assumptions
    })?;
    retired(&mut r, &mut spec, ItemKind::Spike, |s| &mut s.spikes)?;
    retired(&mut r, &mut spec, ItemKind::CheckIn, |s| &mut s.check_ins)?;

    spec.report_markdown = report_markdown(dir, &spec);

    if newer_in_range.is_none() {
        let canonical = canonical_diagnostics(&r, &spec)?;
        r.diags.extend(canonical);
    }
    Ok(Outcome::Loaded(Box::new(Loaded {
        spec,
        diagnostics: r.diags,
        disk: r.disk,
        unloaded: r.unloaded,
        newer_in_range,
    })))
}

/// The hash of each live report's markdown, beside its sidecar. A file that does not read has
/// none: the report is then neither due for an edit nor re-hashed by a review.
fn report_markdown(dir: &Path, spec: &Spec) -> BTreeMap<ReportId, Revision> {
    spec.reports
        .iter()
        .filter(|(_, r)| !r.core.status.is_retired())
        .filter_map(|(id, r)| {
            let sidecar = layout::item_path(&ItemId::Report(id.clone()));
            let path = dir.join(sidecar.parent()?).join(&r.file);
            let bytes = fs::read(path).ok()?;
            Some((id.clone(), Revision::of_bytes(&bytes)))
        })
        .collect()
}

/// The activity log: absent is empty; a line that does not read makes the whole log malformed.
/// It is no rendered file of the spec, so it is read past the reader's record of rendered files.
fn activity_log(r: &mut Reader<'_>) -> Result<Activity, LoadError> {
    let rel = Path::new(ACTIVITY_LOG);
    let path = r.dir.join(rel);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Activity::default()),
        Err(e) => return Err(io_err(&path)(e)),
    };
    let parsed = String::from_utf8(bytes)
        .map_err(|e| LogError {
            line: 0,
            message: format!("not UTF-8: {e}"),
        })
        .and_then(|text| ActivityLog::parse(&text));
    Ok(match parsed {
        Ok(log) => Activity::Read(log),
        Err(e) => {
            let subject = Subject::File(r.shown(rel));
            r.malformed(rel, subject, e.to_string());
            Activity::Malformed(e)
        }
    })
}

/// The format version `spec.json` names, read before anything else in it.
///
/// Text that is not JSON, or has no readable version, gives `None` here and is reported as
/// malformed by the typed read that follows.
fn written_version(bytes: &[u8]) -> Option<FormatVersion> {
    let v: Value = serde_json::from_slice(bytes).ok()?;
    v.get("format")?.get("version")?.as_str()?.parse().ok()
}

fn entries(dir: &Path) -> Result<Vec<(String, PathBuf)>, LoadError> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).map_err(io_err(dir))? {
        let e = e.map_err(io_err(dir))?;
        out.push((e.file_name().to_string_lossy().into_owned(), e.path()));
    }
    out.sort();
    Ok(out)
}

fn stray(r: &mut Reader<'_>, rel: &Path, why: &str) {
    let shown = r.shown(rel);
    r.diags.push(
        Diagnostic::new(
            Code::StrayFile,
            Subject::File(shown.clone()),
            format!("{} {why}", shown.display()),
        )
        .at(shown)
        .help("move or remove it; spottor ignores it"),
    );
}

fn spec_kind<I, T>(
    r: &mut Reader<'_>,
    spec: &mut Spec,
    kind: ItemKind,
    map: fn(&mut Spec) -> &mut BTreeMap<I, T>,
    make: fn(Number) -> I,
) -> Result<(), LoadError>
where
    I: Ord + Clone + Into<ItemId>,
    T: DeserializeOwned + Serialize,
{
    let Some(dir_name) = layout::spec_dir(kind) else {
        return Ok(());
    };
    items_in(r, spec, kind, PathBuf::from(dir_name), map, make)
}

fn items_in<I, T>(
    r: &mut Reader<'_>,
    spec: &mut Spec,
    kind: ItemKind,
    rel_dir: PathBuf,
    map: fn(&mut Spec) -> &mut BTreeMap<I, T>,
    make: impl Fn(Number) -> I,
) -> Result<(), LoadError>
where
    I: Ord + Clone + Into<ItemId>,
    T: DeserializeOwned + Serialize,
{
    let abs = r.dir.join(&rel_dir);
    if !abs.is_dir() {
        return Ok(());
    }
    for (name, path) in entries(&abs)? {
        let rel = rel_dir.join(&name);
        if kind == ItemKind::Report && name.ends_with(".md") {
            continue;
        }
        let Some(n) = layout::parse_number_file(&name).filter(|_| path.is_file()) else {
            stray(
                r,
                &rel,
                "is not part of the layout: an item file is named NNN.json",
            );
            continue;
        };
        let id = make(n);
        let item_id: ItemId = id.clone().into();
        match r.json::<T>(&rel, Subject::Item(item_id.clone()), Shape::Item(kind))? {
            Some(item) => {
                map(spec).insert(id, item);
            }
            None => {
                spec.unreadable.insert(item_id);
            }
        }
    }
    Ok(())
}

fn load_area(r: &mut Reader<'_>, spec: &mut Spec, code: &AreaCode) -> Result<(), LoadError> {
    let dir = layout::area_path(code);
    let area_json = dir.join(AREA_JSON);
    let subject = Subject::Area(code.clone());
    let area = r.json(&area_json, subject.clone(), Shape::Other)?;
    if area.is_none() && !r.unloaded.contains(&area_json) {
        let shown = r.shown(&area_json);
        r.malformed(
            &area_json,
            subject.clone(),
            format!("area {code} has no {}", shown.display()),
        );
    }
    let dictionary = r
        .json(&dir.join(DICTIONARY_JSON), subject.clone(), Shape::Other)?
        .unwrap_or_else(BTreeMap::new);
    let findings = r.text(&dir.join(FINDINGS_MD), subject)?;
    if area.is_none() {
        // Without its area the dictionary and findings have no place in the spec: keep them as
        // they are on disk until area.json reads.
        r.unloaded.insert(dir.join(DICTIONARY_JSON));
        r.unloaded.insert(dir.join(FINDINGS_MD));
    }
    if let Some(area) = area {
        spec.areas.insert(
            code.clone(),
            AreaEntry {
                area,
                dictionary,
                findings,
            },
        );
    }
    let c = code.clone();
    items_in(
        r,
        spec,
        ItemKind::Requirement,
        dir.join("requirements"),
        |s| &mut s.requirements,
        |n| AreaId::new(c.clone(), n),
    )?;
    items_in(
        r,
        spec,
        ItemKind::Decision,
        dir.join("decisions"),
        |s| &mut s.decisions,
        |n| AreaId::new(c.clone(), n),
    )?;
    items_in(
        r,
        spec,
        ItemKind::Question,
        dir.join("questions"),
        |s| &mut s.questions,
        |n| AreaId::new(c.clone(), n),
    )?;
    items_in(
        r,
        spec,
        ItemKind::Assumption,
        dir.join("assumptions"),
        |s| &mut s.assumptions,
        |n| AreaId::new(c.clone(), n),
    )?;
    items_in(
        r,
        spec,
        ItemKind::Spike,
        dir.join("spikes"),
        |s| &mut s.spikes,
        |n| AreaId::new(c.clone(), n),
    )?;
    items_in(
        r,
        spec,
        ItemKind::Report,
        dir.join("reports"),
        |s| &mut s.reports,
        |n| ReportId::Area(AreaId::new(c.clone(), n)),
    )?;
    Ok(())
}

fn retired<I, T>(
    r: &mut Reader<'_>,
    spec: &mut Spec,
    kind: ItemKind,
    map: fn(&mut Spec) -> &mut BTreeMap<I, T>,
) -> Result<(), LoadError>
where
    I: Ord + Clone + Into<ItemId> + DeserializeOwned + Serialize,
    T: DeserializeOwned + Serialize,
{
    let rel = layout::retired_path(kind);
    let shown = r.shown(&rel);
    let Some(file) =
        r.json::<RetiredFile<I, T>>(&rel, Subject::File(shown.clone()), Shape::Retired(kind))?
    else {
        if r.unloaded.contains(&rel) {
            spec.unreadable_retired.insert(kind);
        }
        return Ok(());
    };
    let twice = |id: &ItemId| {
        Diagnostic::new(
            Code::IdHeldTwice,
            Subject::Item(id.clone()),
            format!("{id} is held twice: live and in {}", shown.display()),
        )
        .at(shown.clone())
        .help("keep one; an id names one item, and a retired id is never given again")
    };
    for (id, item) in file.items {
        let item_id: ItemId = id.clone().into();
        match map(spec).entry(id) {
            std::collections::btree_map::Entry::Occupied(_) => {
                // The retired copy is not in memory, so a rewrite would drop it: the file is
                // left as it is until the id is held once.
                r.diags.push(twice(&item_id));
                r.unloaded.insert(rel.clone());
            }
            std::collections::btree_map::Entry::Vacant(v) => {
                v.insert(item);
            }
        }
    }
    for (id, t) in file.tombstones {
        if spec.item(&id).is_some() || spec.tombstones.contains_key(&id) {
            r.diags.push(twice(&id));
            r.unloaded.insert(rel.clone());
        } else {
            spec.tombstones.insert(id, t);
        }
    }
    Ok(())
}

/// Compare the canonical rendering with the files on disk.
fn canonical_diagnostics(r: &Reader<'_>, spec: &Spec) -> Result<Vec<Diagnostic>, LoadError> {
    let rendered = render(spec)?;
    let mut out = Vec::new();
    let mut flag = |rel: &Path, why: &str| {
        let shown = r.shown(rel);
        out.push(
            Diagnostic::new(
                Code::NonCanonical,
                Subject::File(shown.clone()),
                format!("{} {why}", shown.display()),
            )
            .at(shown)
            .help("run `spottor fmt` to rewrite it"),
        );
    };
    for (rel, bytes) in &rendered {
        if r.unloaded.contains(rel) {
            continue;
        }
        match r.disk.get(rel) {
            Some(b) if b == bytes => {}
            Some(_) => flag(rel, "is not in canonical form"),
            None => flag(rel, "is missing"),
        }
    }
    for rel in r.disk.keys() {
        if !rendered.contains_key(rel) && !r.unloaded.contains(rel) {
            flag(
                rel,
                "holds an item that belongs in another file (a retired item lives in .retired/)",
            );
        }
    }
    Ok(out)
}
