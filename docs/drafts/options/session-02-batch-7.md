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

## Answers (2026-11-25)

1. The rule holds: statements about the world are graded; choices, definitions and plans are not.
2. At high confidence and above, the likelihood is optional.
3. No "not graded yet" state: knowing nothing is very low confidence.
4. Lowering a grade brings everything that cites it back for review. Raising it does not: growing
   more confident in something, or finding it more likely, gives what builds on it no reason to be
   reviewed. nikessel invited disagreement. **The agent agrees, with one case:** an item may have
   been written as it was because its grounds were weak (a decision that rejected an option for
   lack of confidence, a deferral until a report is surer). That case is met without a general
   rule: "a grade rises to a level" is an event (F40) such an item can wait on.

**What it means for the model (agent):** a link records its target's revision. If the grade were
part of the revision, any change, up or down, would bring the citing item back. So the grade sits
outside the revision, and each link also records the grade it was reviewed at; the citing item is
due when the revision changed, or the grade now stands below the recorded one. "Below" needs an
order for mixed changes (confidence up and likelihood down, or a likelihood removed): asked next.

## Q5. What counts as lowering (options, committed before nikessel answers)

A grade has two measures, and a change can raise one and lower the other: high and likely to very
high and about as likely as not; or high and likely to high with no likelihood.

- **A. Either falls:** due when the confidence falls, the likelihood falls, or the likelihood is
  removed.
- **B. Confidence first:** grades are ordered by confidence, then by likelihood; due only when the
  grade as a whole falls in that order.
- **C. Any change but a clean rise:** due unless neither measure fell (the same as A, stated the
  other way).

**Recommendation:** A. Each measure is its own claim, and a citing item may lean on either. Under B,
more confidence hides a drop in likelihood, though "very high confidence that it is about as likely
as not" says more firmly that the statement may not hold. Removing a likelihood takes back a claim,
so it counts as a fall.
