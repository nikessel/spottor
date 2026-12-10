//! One type per kind of item. Shared parts live in [`Core`], flattened into each kind's file.

use std::collections::BTreeMap;
use std::fmt;

use jiff::civil::Date;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Value, json};

use crate::anchor::hash::ObjectId;
use crate::anchor::selector::Target;

use super::allow::Allows;
use super::context::{ChoiceOption, Context};
use super::grade::{Assessment, Grade};
use super::history::{Mode, WriteRecord};
use super::id::{GroupId, ItemId, QuestionId, ReportId};
use super::lifecycle::Lifecycle;
use super::link::{Citations, GroupLink, Parents, TermName};
use super::lock::Lock;
use super::point::{Deferral, Point};
use super::reviewlog::ReviewLog;
use super::revision::Revision;
use super::text::{EmptyText, NonEmptyText};

/// The parts every kind holds: title, lifecycle, context, deferrals and the write history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Core {
    /// A short title (not part of the revision).
    pub title: String,
    /// The lifecycle state.
    pub status: Lifecycle,
    /// What the item is and why, in levels of detail (not part of the revision).
    #[serde(default, skip_serializing_if = "Context::is_empty")]
    pub context: Context,
    /// Acts of this item put off to a point.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deferrals: Vec<Deferral>,
    /// Diagnostic codes the item allows on itself, each with its reason.
    #[serde(default, skip_serializing_if = "Allows::is_empty")]
    pub allow: Allows,
    /// Rephrases, review notes and reasons to go ahead on weak grounds.
    #[serde(default, skip_serializing_if = "ReviewLog::is_empty")]
    pub review: ReviewLog,
    /// Every write to the item, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub writes: Vec<WriteRecord>,
}

impl Core {
    /// A new proposed item with no history yet.
    pub fn proposed(title: String, today: Date) -> Core {
        Core {
            title,
            status: Lifecycle::Proposed { since: today },
            context: Context::default(),
            deferrals: Vec::new(),
            allow: Allows::default(),
            review: ReviewLog::default(),
            writes: Vec::new(),
        }
    }
}

/// The dictionary terms an item uses, each with the term's revision when last written or reviewed.
pub type TermPins = BTreeMap<TermName, Revision>;

/// How much a mistake costs.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    /// Low.
    Low,
    /// Medium.
    Medium,
    /// High.
    High,
    /// Critical.
    Critical,
}

/// The kind of release that can undo a choice, from the least: a rating that never changes with time.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum LockIn {
    /// A patch release can undo it: its users see no difference.
    Patch,
    /// A minor release can undo it, by adding, with the old way kept and deprecated.
    Minor,
    /// Only a major release can undo it: users' files, scripts or tools must change, with a migration.
    Major,
    /// No release can undo it.
    Never,
}

/// Behaviour shared by every kind with an id.
pub trait Item {
    /// The shared parts.
    fn core(&self) -> &Core;
    /// The shared parts, to change.
    fn core_mut(&mut self) -> &mut Core;
    /// The meaning-bearing fields, hashed into the revision.
    fn meaning(&self) -> Value;
    /// The item's grade, for graded kinds.
    fn assessment(&self) -> Option<Assessment> {
        None
    }
    /// Every item this one links to, with the revision pinned (term links excluded).
    fn links(&self) -> Vec<(ItemId, Revision)> {
        Vec::new()
    }
    /// Items the kind's own fields name without pinning a revision (an answer, a report).
    fn unpinned(&self) -> Vec<ItemId> {
        Vec::new()
    }
    /// The terms the item records as used, for kinds that record them.
    fn terms(&self) -> Option<&TermPins> {
        None
    }
    /// The recorded terms, to change.
    fn terms_mut(&mut self) -> Option<&mut TermPins> {
        None
    }
    /// The revision: a short hash of [`Item::meaning`].
    fn revision(&self) -> Revision {
        Revision::of(&self.meaning())
    }
}

macro_rules! core_access {
    () => {
        fn core(&self) -> &Core {
            &self.core
        }
        fn core_mut(&mut self) -> &mut Core {
            &mut self.core
        }
    };
}

fn cited(c: &Citations) -> Vec<(ItemId, Revision)> {
    c.items().map(|(id, p)| (id, p.revision.clone())).collect()
}

/// A need: what a user group needs, spec-wide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Need {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// The statement.
    pub statement: String,
    /// The groups served, each link graded.
    pub serves: BTreeMap<GroupId, GroupLink>,
    /// The dictionary terms the statement uses, with their revisions.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub terms: TermPins,
}

impl Item for Need {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "statement": self.statement })
    }
    fn links(&self) -> Vec<(ItemId, Revision)> {
        self.serves
            .iter()
            .map(|(g, l)| (ItemId::Group(*g), l.revision.clone()))
            .collect()
    }
    fn terms(&self) -> Option<&TermPins> {
        Some(&self.terms)
    }
    fn terms_mut(&mut self) -> Option<&mut TermPins> {
        Some(&mut self.terms)
    }
}

/// A non-goal: what the product will not do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonGoal {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// The statement.
    pub statement: String,
    /// Guards: each a sentence naming what a builder would likely add unasked, which this
    /// non-goal blocks, with what catches it (not part of the revision).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guards: Vec<Guard>,
    /// The dictionary terms the statement uses, with their revisions.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub terms: TermPins,
}

impl Item for NonGoal {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "statement": self.statement })
    }
    fn terms(&self) -> Option<&TermPins> {
        Some(&self.terms)
    }
    fn terms_mut(&mut self) -> Option<&mut TermPins> {
        Some(&mut self.terms)
    }
}

/// A guard of a non-goal: a sentence naming what a builder would likely add unasked, and the
/// anchors of what catches it, such as a lint. Written as its sentence alone when nothing is
/// anchored, as before format 0.2.0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guard {
    /// The sentence.
    pub text: crate::model::text::NonEmptyText,
    /// The anchors of what catches the breach, each with its class.
    pub enforcer: Vec<EnforcerAnchor>,
}

impl Guard {
    /// A guard with nothing anchored.
    pub fn new(text: crate::model::text::NonEmptyText) -> Guard {
        Guard {
            text,
            enforcer: Vec::new(),
        }
    }

    /// Every anchor, with its role.
    pub fn all(&self) -> impl Iterator<Item = (Role, &Selector)> {
        self.enforcer
            .iter()
            .map(|e| (Role::Enforcer(e.class), &e.selector))
    }
}

/// The two forms a guard is written in.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum GuardForm {
    Text(crate::model::text::NonEmptyText),
    Anchored(AnchoredGuard),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnchoredGuard {
    text: crate::model::text::NonEmptyText,
    #[serde(default)]
    enforcer: Vec<EnforcerAnchor>,
}

impl Serialize for Guard {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.enforcer.is_empty() {
            self.text.serialize(s)
        } else {
            AnchoredGuard {
                text: self.text.clone(),
                enforcer: self.enforcer.clone(),
            }
            .serialize(s)
        }
    }
}

impl<'de> Deserialize<'de> for Guard {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match GuardForm::deserialize(d)? {
            GuardForm::Text(text) => Guard::new(text),
            GuardForm::Anchored(g) => Guard {
                text: g.text,
                enforcer: g.enforcer,
            },
        })
    }
}

/// A user group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// Who the group is.
    pub description: String,
}

impl Item for Group {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "description": self.description })
    }
}

/// What kind of condition a dimension is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimensionKind {
    /// It changes how well the system works.
    Load,
    /// A part of the system fails.
    Fault,
}

/// A dimension: a condition the product runs under, with its degrees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dimension {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// Load or fault.
    pub kind: DimensionKind,
    /// What it means.
    pub meaning: String,
    /// Its degrees, mildest first.
    pub degrees: Vec<String>,
}

impl Item for Dimension {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "kind": self.kind, "meaning": self.meaning, "degrees": self.degrees })
    }
}

/// A report: a markdown file with this sidecar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// The markdown file, beside the sidecar.
    pub file: String,
    /// How sure its findings are.
    pub grade: Grade,
    /// The hash of the markdown when last reviewed.
    pub content: Revision,
}

impl Item for Report {
    core_access!();
    fn meaning(&self) -> Value {
        // The grade is pinned apart: a fall brings citers back, a rise does not.
        json!({ "content": self.content })
    }
    fn assessment(&self) -> Option<Assessment> {
        Some(self.grade.assessment)
    }
}

/// How a requirement is enforced, strongest first. Each weaker class says why a stronger cannot,
/// in a sentence or as `@key`, naming a shared reason of the spec.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Enforcer {
    /// By the type system or the build.
    Construction,
    /// By static analysis.
    Analysis {
        /// Why construction cannot.
        why_not_stronger: String,
    },
    /// By a test.
    Test {
        /// Why construction or analysis cannot.
        why_not_stronger: String,
    },
    /// By a person reading.
    Inspection {
        /// Why no stronger class can.
        why_not_stronger: String,
    },
}

/// The class of an enforcer, strongest first, without its reason.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum EnforcerClass {
    /// By the type system or the build.
    Construction,
    /// By static analysis.
    Analysis,
    /// By a test.
    Test,
    /// By a person reading.
    Inspection,
}

impl EnforcerClass {
    /// The word as written.
    pub fn as_str(self) -> &'static str {
        match self {
            EnforcerClass::Construction => "construction",
            EnforcerClass::Analysis => "analysis",
            EnforcerClass::Test => "test",
            EnforcerClass::Inspection => "inspection",
        }
    }

    /// Parse the word.
    pub fn parse(s: &str) -> Option<EnforcerClass> {
        [
            EnforcerClass::Construction,
            EnforcerClass::Analysis,
            EnforcerClass::Test,
            EnforcerClass::Inspection,
        ]
        .into_iter()
        .find(|c| c.as_str() == s)
    }
}

impl fmt::Display for EnforcerClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Enforcer {
    /// Its class.
    pub fn class(&self) -> EnforcerClass {
        match self {
            Enforcer::Construction => EnforcerClass::Construction,
            Enforcer::Analysis { .. } => EnforcerClass::Analysis,
            Enforcer::Test { .. } => EnforcerClass::Test,
            Enforcer::Inspection { .. } => EnforcerClass::Inspection,
        }
    }

    /// Why no stronger class can enforce it (`None` for construction).
    pub fn why_not_stronger(&self) -> Option<&str> {
        match self {
            Enforcer::Construction => None,
            Enforcer::Analysis { why_not_stronger }
            | Enforcer::Test { why_not_stronger }
            | Enforcer::Inspection { why_not_stronger } => Some(why_not_stronger),
        }
    }

    /// The reason, read as written: a sentence, or a shared reason by its key (`None` for
    /// construction), or the error when it starts with `@` and names no key.
    pub fn reason(
        &self,
    ) -> Option<Result<crate::model::setup::Reason, crate::model::setup::ReasonKeyError>> {
        self.why_not_stronger()
            .map(crate::model::setup::Reason::read)
    }

    /// An enforcer of a class, with the reason a weaker class gives.
    pub fn of(class: EnforcerClass, why_not_stronger: String) -> Enforcer {
        match class {
            EnforcerClass::Construction => Enforcer::Construction,
            EnforcerClass::Analysis => Enforcer::Analysis { why_not_stronger },
            EnforcerClass::Test => Enforcer::Test { why_not_stronger },
            EnforcerClass::Inspection => Enforcer::Inspection { why_not_stronger },
        }
    }
}

/// A selector naming content (the content area defines its grammar): never empty.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Selector(String);

impl Selector {
    /// A selector, unless the text is empty or only white space.
    ///
    /// # Errors
    ///
    /// Fails when the text is empty or only white space.
    pub fn new(s: impl Into<String>) -> Result<Selector, EmptyText> {
        NonEmptyText::new(s).map(|t| Selector(t.into()))
    }

    /// The selector as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A parsed target prints a selector that is never empty: its path is not.
impl From<&Target> for Selector {
    fn from(t: &Target) -> Selector {
        Selector(t.to_string())
    }
}

impl TryFrom<String> for Selector {
    type Error = EmptyText;
    fn try_from(s: String) -> Result<Self, EmptyText> {
        Selector::new(s)
    }
}

impl From<Selector> for String {
    fn from(s: Selector) -> String {
        s.0
    }
}

impl fmt::Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A hash of anchored content, as reviewed: lower-case hex.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentHash(String);

/// Why a text is not a content hash.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a content hash: lower-case hex digits, 12 to 64 of them")]
pub struct ContentHashError(String);

impl ContentHash {
    /// The hash as hex text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The hash of a git object: the lower-case hex digits of its id, 40 for SHA-1 and 64 for
    /// SHA-256, which are always a content hash.
    pub fn of_object(id: &ObjectId) -> ContentHash {
        ContentHash(id.hex())
    }

    /// Parse a hash.
    ///
    /// # Errors
    ///
    /// Fails when the text is not 12 to 64 lower-case hex digits.
    pub fn parse(s: &str) -> Result<ContentHash, ContentHashError> {
        let ok = (12..=64).contains(&s.len())
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if ok {
            Ok(ContentHash(s.to_owned()))
        } else {
            Err(ContentHashError(s.to_owned()))
        }
    }
}

impl Serialize for ContentHash {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ContentHash {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        ContentHash::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// What a spec records of one piece of anchored code: the hash of its content as reviewed, and
/// the mode it was written at. Requirements name it by its selector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeRecord {
    /// The reviewed hash.
    pub hash: ContentHash,
    /// The mode the code was written at.
    pub mode: Mode,
}

/// The code records of a spec, by selector (`code.json`).
pub type CodeRecords = BTreeMap<Selector, CodeRecord>;

/// An anchor of what enforces a requirement, with the class of enforcer it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnforcerAnchor {
    /// The class: a test, a lint (analysis), a type (construction) or a checklist (inspection).
    pub class: EnforcerClass,
    /// The code record it names.
    pub selector: Selector,
}

/// The anchors of a requirement: the code records of what implements it, and of what enforces it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchors {
    /// Implementation anchors.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implementation: Vec<Selector>,
    /// Enforcer anchors (tests, lints), each with its class.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enforcer: Vec<EnforcerAnchor>,
    /// What of the statement the anchored code does not do yet, when it is built in part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unbuilt: Option<String>,
}

impl Anchors {
    /// Whether there is no anchor.
    pub fn is_empty(&self) -> bool {
        self.implementation.is_empty() && self.enforcer.is_empty()
    }

    /// Whether there is nothing to write: no anchor and no note of what is not built.
    pub fn is_unset(&self) -> bool {
        self.is_empty() && self.unbuilt.is_none()
    }

    /// Every anchor, with its role.
    pub fn all(&self) -> impl Iterator<Item = (Role, &Selector)> {
        self.implementation
            .iter()
            .map(|s| (Role::Implementation, s))
            .chain(
                self.enforcer
                    .iter()
                    .map(|e| (Role::Enforcer(e.class), &e.selector)),
            )
    }

    /// Every anchor, with its role, to change.
    pub fn all_mut(&mut self) -> impl Iterator<Item = (Role, &mut Selector)> {
        self.implementation
            .iter_mut()
            .map(|s| (Role::Implementation, s))
            .chain(
                self.enforcer
                    .iter_mut()
                    .map(|e| (Role::Enforcer(e.class), &mut e.selector)),
            )
    }

    /// Whether an anchor names this selector, in any role.
    pub fn names(&self, sel: &Selector) -> bool {
        self.all().any(|(_, s)| s == sel)
    }
}

/// What an anchor does for its requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// It implements the requirement.
    Implementation,
    /// It enforces the requirement, in this class.
    Enforcer(EnforcerClass),
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Role::Implementation => f.write_str("implements"),
            Role::Enforcer(c) => write!(f, "enforces ({c})"),
        }
    }
}

/// A requirement, always in an area.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirement {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// The statement.
    pub statement: String,
    /// What it refines.
    pub parents: Parents,
    /// What a mistake costs, relative to the area.
    pub risk: Risk,
    /// The kind of release that can undo it.
    pub lock_in: LockIn,
    /// Set once the owner records that users rely on it as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<Lock>,
    /// How it is enforced.
    pub enforcers: Vec<Enforcer>,
    /// Where it lives in the content.
    #[serde(default, skip_serializing_if = "Anchors::is_unset")]
    pub anchors: Anchors,
    /// What it rests on.
    #[serde(default, skip_serializing_if = "Citations::is_empty")]
    pub cites: Citations,
}

impl Item for Requirement {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "statement": self.statement, "enforcers": self.enforcers })
    }
    fn links(&self) -> Vec<(ItemId, Revision)> {
        let mut out: Vec<_> = self
            .parents
            .pins()
            .map(|(p, pin)| (ItemId::from(p.clone()), pin.revision.clone()))
            .collect();
        out.extend(cited(&self.cites));
        out
    }
    fn terms(&self) -> Option<&TermPins> {
        Some(&self.cites.terms)
    }
    fn terms_mut(&mut self) -> Option<&mut TermPins> {
        Some(&mut self.cites.terms)
    }
}

/// A key naming an option of a decision or question: lower-case words joined by `-` or `_`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct OptionKey(String);

/// Why an option key does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not an option key: words of lower-case letters and digits joined by single `-` or `_`, as `one-lock`"
)]
pub struct OptionKeyError(String);

impl OptionKey {
    /// Parse a key.
    ///
    /// # Errors
    ///
    /// Fails when the key is not words of lower-case letters and digits joined by single `-` or
    /// `_`.
    pub fn parse(s: &str) -> Result<OptionKey, OptionKeyError> {
        if crate::model::text::is_key(s, &['-', '_']) {
            Ok(OptionKey(s.to_owned()))
        } else {
            Err(OptionKeyError(s.to_owned()))
        }
    }

    /// The key as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for OptionKey {
    type Error = OptionKeyError;
    fn try_from(s: String) -> Result<Self, OptionKeyError> {
        OptionKey::parse(&s)
    }
}

impl From<OptionKey> for String {
    fn from(k: OptionKey) -> String {
        k.0
    }
}

impl fmt::Display for OptionKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The options of a decision or a question, by key.
pub type Options = BTreeMap<OptionKey, ChoiceOption>;

/// The chosen option of a decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chosen {
    /// Its key, among the options.
    pub key: OptionKey,
    /// Why it was chosen.
    pub because: String,
}

/// The claim that the owner would have chosen this, when the agent decided for them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnBehalf {
    /// The owner it was taken for.
    pub of: String,
    /// How sure the agent is that the owner would have chosen this.
    pub grade: Grade,
    /// One sentence on why.
    pub why: String,
}

/// A decision. The question and the options are kept apart from the answer (the ruling, the
/// choice and the reasons), so they can be read before it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// The question it answers, in plain words.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub question: String,
    /// The options weighed, by key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: Options,
    /// The ruling, one sentence.
    pub ruling: String,
    /// The chosen option.
    pub chosen: Chosen,
    /// Why each other option was rejected, by key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rejected: BTreeMap<OptionKey, String>,
    /// The kind of release that can undo it.
    pub lock_in: LockIn,
    /// Set once the owner records that users rely on it as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<Lock>,
    /// What it rests on.
    #[serde(default, skip_serializing_if = "Citations::is_empty")]
    pub grounds: Citations,
    /// The question it answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<QuestionId>,
    /// Set when the agent decided for an owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_behalf: Option<OnBehalf>,
}

impl Item for Decision {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "ruling": self.ruling, "chosen": self.chosen.key })
    }
    fn links(&self) -> Vec<(ItemId, Revision)> {
        cited(&self.grounds)
    }
    fn unpinned(&self) -> Vec<ItemId> {
        self.answers.iter().cloned().map(ItemId::Question).collect()
    }
    fn terms(&self) -> Option<&TermPins> {
        Some(&self.grounds.terms)
    }
    fn terms_mut(&mut self) -> Option<&mut TermPins> {
        Some(&mut self.grounds.terms)
    }
}

/// A question's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// Answered by a decision.
    Decision(super::id::DecisionId),
    /// Answered in words.
    Text(String),
}

/// A question: open until answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// The question.
    pub question: String,
    /// Its options.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: Options,
    /// The answer, once given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
}

impl Item for Question {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "question": self.question, "answer": self.answer })
    }
    fn unpinned(&self) -> Vec<ItemId> {
        match &self.answer {
            Some(Answer::Decision(d)) => vec![ItemId::Decision(d.clone())],
            _ => Vec::new(),
        }
    }
}

/// Whether an assumption held up.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Not settled.
    #[default]
    Open,
    /// Shown true.
    Confirmed {
        /// When.
        on: Date,
    },
    /// Shown false.
    Refuted {
        /// When.
        on: Date,
    },
}

impl Verdict {
    fn is_open(&self) -> bool {
        matches!(self, Verdict::Open)
    }
}

/// An assumption: a graded claim about the world.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assumption {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// The claim.
    pub statement: String,
    /// How sure.
    pub grade: Grade,
    /// What would show it wrong.
    pub signpost: String,
    /// Whether it held up.
    #[serde(default, skip_serializing_if = "Verdict::is_open")]
    pub verdict: Verdict,
}

impl Item for Assumption {
    core_access!();
    fn meaning(&self) -> Value {
        // The grade is pinned apart: a fall brings citers back, a rise does not.
        json!({ "statement": self.statement, "verdict": self.verdict })
    }
    fn assessment(&self) -> Option<Assessment> {
        Some(self.grade.assessment)
    }
}

/// A spike: time-boxed work that ends at a point and yields a report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spike {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// What it aims to learn.
    pub aim: String,
    /// The point that ends it.
    pub ends: Point,
    /// The report it produced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report: Option<ReportId>,
}

impl Item for Spike {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "aim": self.aim })
    }
    fn unpinned(&self) -> Vec<ItemId> {
        self.report.iter().cloned().map(ItemId::Report).collect()
    }
}

/// What the owner was asked in a check-in, what they answered from memory, and how it went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Understanding {
    /// What the owner was asked.
    pub asked: String,
    /// The owner's answer, from memory.
    pub answered: String,
    /// How it went: what the owner knew, and what they did not.
    pub outcome: String,
}

/// The answer a release review records for one item it covers: whether it is locked now, and a
/// rating or risk the review corrected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseVerdict {
    /// Whether the item is locked from this release on.
    pub locked: bool,
    /// The lock-in rating the review set, where it corrected it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_in: Option<LockIn>,
    /// The risk the review set, where it corrected it (a requirement's own).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<Risk>,
}

/// The review a release starts: the release, and the answer for each item it covers so far.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseReview {
    /// The release that started it.
    pub version: semver::Version,
    /// The answer for each covered item answered so far.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub verdicts: BTreeMap<ItemId, ReleaseVerdict>,
}

/// What a check-in records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckInOf {
    /// The owner's understanding of the items it covers.
    Understanding(Understanding),
    /// The review a release started of the items it shipped that were not locked.
    Release(ReleaseReview),
}

/// A check-in: a record of what the owner understood of some items at the time, which stays true
/// after they forget. The items it covers are not citations: a covered item that changes makes the
/// check-in stale for that item, and never makes it due.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckIn {
    /// Shared parts.
    #[serde(flatten)]
    pub core: Core,
    /// What it records.
    #[serde(flatten)]
    pub of: CheckInOf,
    /// The items it covers, each at its revision at the check-in.
    pub covers: BTreeMap<ItemId, Revision>,
}

impl CheckIn {
    /// The covered items whose revision is no longer the one it covers (an item no longer held is
    /// left to the check of links).
    pub fn stale<'a>(&'a self, spec: &'a super::Spec) -> impl Iterator<Item = &'a ItemId> + 'a {
        self.covers.iter().filter_map(move |(id, at)| {
            spec.item(id)
                .is_some_and(|i| i.revision() != *at)
                .then_some(id)
        })
    }
}

impl Item for CheckIn {
    core_access!();
    fn meaning(&self) -> Value {
        json!({ "of": self.of, "covers": self.covers })
    }
    fn unpinned(&self) -> Vec<ItemId> {
        self.covers.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_key_is_lower_case_words_joined_by_a_dash_or_an_underscore() {
        for good in ["so", "one-lock", "in_preset", "v2"] {
            assert_eq!(OptionKey::parse(good).unwrap().as_str(), good);
        }
        for bad in ["", "One", "a--b", "a-", "_a", "a b"] {
            assert!(OptionKey::parse(bad).is_err(), "{bad:?} parsed");
        }
        assert!(serde_json::from_str::<OptionKey>("\"Bad\"").is_err());
    }

    #[test]
    fn a_selector_is_never_blank() {
        assert!(Selector::new(" ").is_err());
        assert!(serde_json::from_str::<Selector>("\"\"").is_err());
        assert_eq!(Selector::new("src/a.rs").unwrap().as_str(), "src/a.rs");
    }

    #[test]
    fn a_lock_in_rating_reads_patch_minor_major_or_never() {
        let read = |s: &str| serde_json::from_str::<LockIn>(&format!("\"{s}\""));
        let ratings: Vec<LockIn> = ["patch", "minor", "major", "never"]
            .into_iter()
            .map(|s| read(s).unwrap())
            .collect();
        assert!(ratings.windows(2).all(|w| w[0] < w[1]), "{ratings:?}");
        for old in ["cheap", "costly", "one_way"] {
            assert!(read(old).is_err(), "{old}");
        }
    }

    #[test]
    fn a_guard_is_written_as_its_sentence_until_it_holds_an_anchor() {
        let plain: Guard = serde_json::from_str(r#""A builder adds a server.""#).unwrap();
        assert!(plain.enforcer.is_empty());
        assert_eq!(
            serde_json::to_string(&plain).unwrap(),
            r#""A builder adds a server.""#
        );
        let object = r#"{"text":"A builder adds a server.","enforcer":[{"class":"analysis","selector":"src/main.rs::lints::dev_lints::no_server"}]}"#;
        let anchored: Guard = serde_json::from_str(object).unwrap();
        assert_eq!(anchored.text, plain.text);
        assert_eq!(anchored.enforcer.len(), 1);
        assert_eq!(serde_json::to_string(&anchored).unwrap(), object);
        // An object with no anchor reads, and is written as the sentence.
        let bare: Guard = serde_json::from_str(r#"{"text":"A builder adds a server."}"#).unwrap();
        assert_eq!(bare, plain);
        for bad in [
            r#""""#,
            r#"{"text":"x","why":"y"}"#,
            r#"{"enforcer":[]}"#,
            "3",
        ] {
            assert!(serde_json::from_str::<Guard>(bad).is_err(), "{bad}");
        }
    }
}
