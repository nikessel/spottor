# Session 2, batch 7: grades in the type system

nikessel asked the agent to work out how grades are represented (batch 6 Q3), so this batch is the
agent's design, shown before the questions, not hidden options.

## The grade type: likelihood inside confidence

```rust
/// IPCC confidence in a statement, judged from its evidence and how far the sources agree. Not a
/// probability. Only high confidence and above may carry a likelihood.
pub enum Grade {
    VeryLow,
    Low,
    Medium,
    High(Option<Likelihood>),
    VeryHigh(Option<Likelihood>),
}

/// IPCC likelihood that a statement holds, weakest first.
pub enum Likelihood {
    ExceptionallyUnlikely,
    ExtremelyUnlikely,
    VeryUnlikely,
    Unlikely,
    AboutAsLikelyAsNot,
    MoreLikelyThanNot,
    Likely,
    VeryLikely,
    ExtremelyLikely,
    VirtuallyCertain,
}
```

"Medium, likely" has no value of `Grade`, so no code can build it. On disk the same shape holds
(`"medium"`, or `{"high": "likely"}`), so a hand edit that writes a likelihood under medium fails
to load and is reported as a malformed file (F35), not caught later by `check`.

## Required where needed, absent where not

Batch 1 gave each kind its own type, not one generic record. That is what makes this possible: a
generic record would need `grade: Option<Grade>` on everything, and "not needed" and "missing"
would look the same. With a type per kind and per link, each type either has a `Grade` field or
has none:

```rust
pub struct Assumption { statement: Text, grade: Grade, /* … */ }
pub struct Serves { group: GroupId, revision: Revision, grade: Grade }        // need → group
pub struct Cites<T> { target: T, revision: Revision, reason: Option<Text> } // no grade

pub enum ReportStatus {
    Proposed,                                 // named, not written: nothing to grade
    Active { content: Hash, grade: Grade },   // written and reviewed: always graded
    Retired { cause: RetireCause },
}
```

The rule behind which types carry a grade: **a statement about the world that the spec relies on,
and that could be wrong, is graded. Choices, definitions and plans are not.**

| Thing | Grade | Why |
| --- | --- | --- |
| Assumption | required | a claim the spec rests on |
| Report, once active | required | its findings may be wrong (the spike's bug) |
| Need → group link | required | "this group needs this" is the claim |
| Need itself | none | its grades are on its links to groups |
| Requirement, decision, non-goal | none | choices; their grounds carry the grades |
| Question, spike, area, user group, finding | none | open, a plan, a definition, temporary |
| Citation | none | the target holds the grade; relevance goes in the reason |

## Questions

1. Does the rule hold: statements about the world are graded, choices, definitions and plans are
   not? In particular, a decision carries no grade of its own, only its grounds do.
2. At high confidence, is the likelihood optional (as the IPCC allows), or required?
3. Is there a "not graded yet" state? The agent's view: no. Knowing nothing is "very low"
   confidence, an honest grade, so a graded type is always graded. A report has no grade only
   while proposed.
4. Is a grade part of an item's revision? Then lowering R1's grade brings everything that cites
   it back for review, as a change to its text does.

**Recommendations:** 1 yes; 2 optional; 3 no such state; 4 yes, since a lowered grade is exactly
the change the citing items need to see.
