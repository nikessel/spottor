//! The diagnostic codes. Each area adds its codes to the table in [`codes!`], and a fixture that
//! triggers each one to `tests/diagnostics.rs`.

use std::fmt;

use super::Level;

/// A group a code belongs to; `[lints]` can set a level for a whole group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// The item model.
    Model,
    /// Storage.
    Store,
    /// Review.
    Review,
    /// The language.
    Lang,
    /// Anchors and governed content.
    Anchor,
    /// Automation.
    Auto,
    /// Parsers.
    Parse,
    /// Releases.
    Release,
    /// Checks a strict project turns on.
    Strict,
    /// Checks only the pedantic want.
    Pedantic,
}

impl Group {
    /// The name used in `[lints]`.
    pub fn name(self) -> &'static str {
        match self {
            Group::Model => "model",
            Group::Store => "store",
            Group::Review => "review",
            Group::Lang => "lang",
            Group::Anchor => "anchor",
            Group::Auto => "auto",
            Group::Parse => "parse",
            Group::Release => "release",
            Group::Strict => "strict",
            Group::Pedantic => "pedantic",
        }
    }

    /// Every group.
    pub const ALL: [Group; 10] = [
        Group::Model,
        Group::Store,
        Group::Review,
        Group::Lang,
        Group::Anchor,
        Group::Auto,
        Group::Parse,
        Group::Release,
        Group::Strict,
        Group::Pedantic,
    ];
}

/// Whether the configuration may lower a code's level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Floor {
    /// Any level may be set.
    Free,
    /// Always deny: the spec cannot be read right otherwise.
    Fixed,
}

macro_rules! codes {
    ($( $(#[$m:meta])* $variant:ident = ($id:literal, $name:literal, $level:ident, $floor:ident, [$($group:ident),*]); )*) => {
        /// A diagnostic code.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Code {
            $( $(#[$m])* $variant, )*
        }

        impl Code {
            /// Every code.
            pub const ALL: &'static [Code] = &[$(Code::$variant),*];

            /// The stable id, as `S001`.
            pub fn id(self) -> &'static str {
                match self { $(Code::$variant => $id,)* }
            }

            /// The kebab-case name.
            pub fn name(self) -> &'static str {
                match self { $(Code::$variant => $name,)* }
            }

            /// The level when the configuration sets none.
            pub fn default_level(self) -> Level {
                match self { $(Code::$variant => Level::$level,)* }
            }

            /// Whether the level can be lowered.
            pub fn floor(self) -> Floor {
                match self { $(Code::$variant => Floor::$floor,)* }
            }

            /// The groups it belongs to.
            pub fn groups(self) -> &'static [Group] {
                match self { $(Code::$variant => &[$(Group::$group),*],)* }
            }
        }
    };
}

codes! {
    /// A spec file that is not valid for its kind; none of it is loaded.
    MalformedFile = ("S001", "malformed-file", Deny, Fixed, [Store]);
    /// A spec file not in canonical form.
    NonCanonical = ("S002", "non-canonical", Warn, Free, [Store]);
    /// A spec written in a newer format than this build reads.
    NewerFormat = ("S003", "newer-format", Deny, Fixed, [Store]);
    /// A `[lints]` entry tried to lower a code that cannot be lowered.
    LevelFloor = ("S004", "level-cannot-be-lowered", Warn, Free, [Store]);
    /// A file in the spec directory that is no part of the layout.
    StrayFile = ("S005", "stray-file", Warn, Free, [Store]);
    /// spottor's index of content hashes did not read and was built again, or was not written.
    IndexProblem = ("S006", "index-problem", Warn, Free, [Store]);
    /// A link to an item that does not exist.
    BrokenLink = ("M001", "broken-link", Deny, Fixed, [Model]);
    /// One id held by two items.
    IdHeldTwice = ("M002", "id-held-twice", Deny, Fixed, [Model]);
    /// A likelihood given below high confidence.
    LikelihoodBelowHigh = ("M003", "likelihood-below-high", Deny, Free, [Model]);
    /// Parent links that form a cycle.
    ParentCycle = ("M004", "parent-cycle", Deny, Free, [Model]);
    /// A later parent with no reason.
    ParentWithoutReason = ("M005", "parent-without-reason", Deny, Free, [Model]);
    /// A requirement in a spec with no area, or in an area that does not exist.
    RequirementWithoutArea = ("M006", "requirement-without-area", Deny, Free, [Model]);
    /// A citation of an area its own area may not depend on.
    CitationAcrossAreas = ("M007", "citation-across-areas", Deny, Free, [Model]);
    /// A need's link to a group with no grade.
    UngradedGroupLink = ("M008", "ungraded-group-link", Deny, Free, [Model]);
    /// A need that serves no group.
    NeedWithoutGroup = ("M009", "need-without-group", Warn, Free, [Model]);
    /// An area that may depend on an area that does not exist, or on itself.
    UnknownAreaDependency = ("M010", "unknown-area-dependency", Deny, Free, [Model]);
    /// A requirement rated `never` that cites no accepted decision.
    NeverWithoutDecision = ("M012", "never-without-decision", Deny, Free, [Model]);
    /// A non-goal that names no guard.
    NonGoalWithoutGuard = ("M013", "non-goal-without-guard", Warn, Free, [Model]);
    /// A decision's answer to a question that only one of the two holds.
    OneSidedAnswer = ("M014", "one-sided-answer", Deny, Free, [Model]);
    /// An item that lacks a part of the context its kind needs (for a decision: the question, the
    /// options with gain and cost, every option chosen or rejected).
    MissingContext = ("M015", "missing-context", Warn, Free, [Model]);
    /// A level of a context with more words than its maximum, or fewer than its minimum.
    ContextLength = ("M016", "context-length", Warn, Free, [Model]);
    /// A reference of a context that names no item.
    ContextRefUnknown = ("M017", "context-ref-unknown", Deny, Free, [Model]);
    /// A quote of a reference that no longer appears in the report it names.
    QuoteNotFound = ("M018", "quote-not-found", Deny, Free, [Model]);
    /// An item last written above the ceiling in force now (a ceiling lowered later), not reviewed since.
    AboveCeiling = ("A001", "above-ceiling", Warn, Free, [Auto]);
    /// Two periods of one owner in the activity log overlap.
    OverlappingPeriods = ("A002", "overlapping-periods", Warn, Free, [Auto]);
    /// The `[activity]` configuration does not read.
    ActivityConfig = ("A003", "activity-config", Deny, Free, [Auto]);
    /// An item last written, or code anchored, at an unknown mode under a ceiling below autonomous.
    UnknownModeUnderCeiling = ("A004", "unknown-mode-under-ceiling", Warn, Free, [Auto]);
    /// A decision resting on an assumption or a report graded below the confidence its risk
    /// policy asks for. (A005 is retired: it is not used again.)
    GroundsBelowPolicy = ("A006", "grounds-below-policy", Deny, Free, [Auto]);
    /// A decision taken on the owner's behalf where its risk policy asks the owner to decide.
    DecidedForOwner = ("A007", "decided-for-owner", Deny, Free, [Auto]);
    /// A covered area due a check-in, where the spec's setting says a due check-in warns.
    CheckinDue = ("A008", "checkin-due", Warn, Free, [Auto]);

    /// A locked item changed since its lock that no planned release can carry.
    LockedChangeUnplanned = ("V001", "locked-change-unplanned", Warn, Free, [Release]);

    /// A word of a statement that is in no dictionary, no vocabulary and no built-in list.
    UnknownWord = ("L001", "unknown-word", Deny, Free, [Lang]);
    /// A statement or sentence longer than the spec's word limit.
    TooManyWords = ("L002", "too-many-words", Deny, Free, [Lang]);
    /// A requirement that does not follow the pattern of a requirement.
    NotRequirementPattern = ("L003", "not-a-requirement-pattern", Deny, Free, [Lang]);
    /// A requirement whose subject is not a subject the spec declares.
    UndeclaredSubject = ("L004", "undeclared-subject", Deny, Free, [Lang]);
    /// A response that joins two acts with `and` or `or`.
    JoinedActs = ("L005", "joined-acts", Warn, Free, [Lang]);
    /// A modal word in a statement other than the keyword SHALL.
    ModalWord = ("L006", "modal-word", Deny, Free, [Lang]);
    /// A vague word in a statement.
    VagueWord = ("L007", "vague-word", Warn, Free, [Lang]);
    /// A deprecated term in use.
    DeprecatedTerm = ("L008", "deprecated-term", Warn, Free, [Lang]);
    /// An item whose recorded revision of a term is not the term's revision now.
    TermRedefined = ("L009", "term-redefined", Warn, Free, [Lang]);
    /// A word that only another area defines.
    TermOfAnotherArea = ("L010", "term-of-another-area", Deny, Free, [Lang]);
    /// A normative keyword in a text that is not a statement.
    NormativeInProse = ("L011", "normative-keyword-in-prose", Warn, Free, [Lang]);
    /// A need whose user group is not a user group the spec declares.
    UndeclaredStakeholder = ("L012", "undeclared-stakeholder", Deny, Free, [Lang]);
    /// A dictionary term a statement uses that its item does not record.
    UnrecordedTerm = ("L013", "unrecorded-term", Warn, Free, [Lang]);
    /// The vocabulary file named in the configuration cannot be read.
    VocabularyUnreadable = ("L014", "vocabulary-unreadable", Deny, Free, [Lang]);
    /// A deprecated term whose replacement is no term the dictionary's readers know.
    UnknownReplacement = ("L015", "unknown-replacement", Deny, Free, [Lang]);
    /// A need that does not follow the pattern of a need.
    NotNeedPattern = ("L016", "not-a-need-pattern", Deny, Free, [Lang]);
    /// An item due for review: a citation changed, a grade fell, or a point came back.
    DueForReview = ("R001", "due-for-review", Warn, Free, [Review]);
    /// A wait whose chain of events ends in no backstop date.
    ChainWithoutBackstop = ("R002", "chain-without-backstop", Warn, Free, [Review]);
    /// An item resting on weak grounds that neither waits for them nor says why.
    WeakGrounds = ("R003", "weak-grounds", Warn, Free, [Review]);
    /// A deferral whose reason is empty or longer than one sentence.
    DeferralReason = ("R004", "deferral-reason", Warn, Free, [Review]);
    /// A context whose item was rephrased, whose anchored code changed, or whose references
    /// changed since it was last written or checked.
    ContextDue = ("R005", "context-due", Warn, Free, [Review]);
    /// A deferral that came back longer ago than `[review] escalate_after`, not acted on.
    DeferralOverdue = ("R006", "deferral-overdue", Deny, Free, [Review]);
    /// Anchored content that changed since it was reviewed.
    AnchorDrift = ("C001", "anchor-drift", Warn, Free, [Anchor]);
    /// Anchored content found once at another place.
    AnchorMoved = ("C002", "anchor-moved", Warn, Free, [Anchor]);
    /// An anchor that selects nothing, its content found nowhere.
    AnchorLost = ("C003", "anchor-lost", Deny, Free, [Anchor]);
    /// A selector that does not parse.
    BadSelector = ("C004", "bad-selector", Deny, Free, [Anchor]);
    /// An enforcer weaker than construction with no reason.
    EnforcerWithoutReason = ("C005", "enforcer-without-reason", Deny, Free, [Anchor]);
    /// A file in a governed directory that no item governs and no rule excludes.
    UngovernedFile = ("C006", "ungoverned-file", Warn, Free, [Anchor]);
    /// A spec id written in a content file.
    SpecIdInContent = ("C007", "spec-id-in-content", Deny, Free, [Anchor]);
    /// An active requirement with no anchor and no deferral of its build.
    RequirementNotBuilt = ("C008", "requirement-not-built", Warn, Free, [Anchor]);
    /// A `[govern]` or `[parsers]` configuration that is wrong.
    BadContentConfig = ("C009", "bad-content-configuration", Deny, Free, [Anchor]);
    /// Content that could not be read from the working tree or from git.
    ContentUnreadable = ("C010", "content-unreadable", Deny, Free, [Anchor]);
    /// A requirement that names code with no record in `code.json`.
    CodeRecordMissing = ("C011", "code-record-missing", Deny, Fixed, [Anchor]);
    /// A record in `code.json` that no requirement names.
    CodeRecordOrphan = ("C012", "code-record-orphan", Deny, Free, [Anchor]);
    /// An active requirement built in part, whose build is not deferred.
    RequirementPartlyBuilt = ("C013", "requirement-partly-built", Warn, Free, [Anchor]);
    /// An anchor in a file that cannot be parsed.
    UnreadableAnchor = ("P001", "unreadable-anchor", Deny, Free, [Parse]);
    /// A test enforcer that is not a test function.
    NotATest = ("P002", "not-a-test", Deny, Free, [Parse]);
    /// A lint enforcer the manifest does not deny.
    LintNotDenied = ("P003", "lint-not-denied", Deny, Free, [Parse]);
    /// A custom parser the user has not allowed.
    ParserNotAllowed = ("P004", "parser-not-allowed", Deny, Free, [Parse]);
    /// A parse cache entry that was unreadable or unwritable.
    ParseCacheProblem = ("P005", "parse-cache-problem", Warn, Free, [Parse]);
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

impl Code {
    /// Find a code by its id or its name.
    pub fn find(key: &str) -> Option<Code> {
        Code::ALL
            .iter()
            .copied()
            .find(|c| c.id() == key || c.name() == key)
    }

    /// The code id or name (and group name, with `groups`) nearest a key that names none, when
    /// one is close enough to be what was meant: at most a third of the key's length of edits
    /// away, and at least one.
    pub fn nearest(key: &str, groups: bool) -> Option<&'static str> {
        let codes = Code::ALL.iter().flat_map(|c| [c.id(), c.name()]);
        let groups = Group::ALL.iter().filter(|_| groups).map(|g| g.name());
        let most = (key.chars().count() / 3).max(1);
        codes
            .chain(groups)
            .map(|n| (edits(key, n), n))
            .filter(|(d, _)| *d <= most)
            .min()
            .map(|(_, n)| n)
    }
}

/// `; did you mean `NEAREST`?` when there is a nearest key, else nothing.
pub(crate) fn did_you_mean(nearest: Option<&str>) -> String {
    nearest.map_or_else(String::new, |n| format!("; did you mean `{n}`?"))
}

/// The edits (insert, delete or replace one character) that turn `a` into `b`.
fn edits(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = i;
        let mut left = i + 1;
        let mut next = Vec::with_capacity(row.len());
        next.push(left);
        for (cb, up) in b.iter().zip(row.iter().skip(1)) {
            left = (diagonal + usize::from(ca != *cb))
                .min(up + 1)
                .min(left + 1);
            diagonal = *up;
            next.push(left);
        }
        row = next;
    }
    row.last().copied().unwrap_or(b.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_count_inserts_deletes_and_replacements() {
        assert_eq!(edits("", ""), 0);
        assert_eq!(edits("abc", ""), 3);
        assert_eq!(edits("", "abc"), 3);
        assert_eq!(edits("kitten", "sitting"), 3);
        assert_eq!(edits("flaw", "lawn"), 2);
    }

    #[test]
    fn a_near_miss_names_the_key_meant() {
        assert_eq!(
            Code::nearest("malformed-fiel", false),
            Some(Code::MalformedFile.name())
        );
        assert_eq!(Code::nearest("strickt", true), Some("strict"));
        assert_eq!(Code::nearest("strickt", false), None);
        assert_eq!(Code::nearest("nope", true), None);
    }

    #[test]
    fn ids_and_names_are_unique() {
        let mut ids: Vec<_> = Code::ALL.iter().map(|c| c.id()).collect();
        let mut names: Vec<_> = Code::ALL.iter().map(|c| c.name()).collect();
        ids.sort();
        names.sort();
        let n = ids.len();
        ids.dedup();
        names.dedup();
        assert_eq!((ids.len(), names.len()), (n, n));
    }

    #[test]
    fn fixed_codes_default_to_deny() {
        for c in Code::ALL.iter().filter(|c| c.floor() == Floor::Fixed) {
            assert_eq!(c.default_level(), Level::Deny, "{}", c.name());
        }
    }
}
