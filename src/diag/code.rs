//! The diagnostic codes. Each area adds its codes to the table in [`codes!`].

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
            Group::Strict => "strict",
            Group::Pedantic => "pedantic",
        }
    }

    /// Every group.
    pub const ALL: [Group; 9] = [
        Group::Model,
        Group::Store,
        Group::Review,
        Group::Lang,
        Group::Anchor,
        Group::Auto,
        Group::Parse,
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
    /// A decision with no rejected option.
    DecisionWithoutRejected = ("M011", "decision-without-rejected-option", Warn, Free, [Model]);
    /// A one-way requirement that cites no accepted decision.
    OneWayWithoutDecision = ("M012", "one-way-without-decision", Deny, Free, [Model]);
    /// A write above the ceiling of its kind and area.
    AboveCeiling = ("A001", "above-ceiling", Deny, Free, [Auto]);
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
