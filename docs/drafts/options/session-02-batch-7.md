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

**Q5 answer (2026-11-25):** A. An item comes back for review when either measure falls: the
confidence falls, the likelihood falls, or a likelihood is set to none. Better a few false
positives than one review missed. **Recommendation A, unchanged.**

nikessel then asked how an item that waits on "a grade rises" is kept from being forgotten: the
event must be defined, guidance must say which kinds should wait on it, and something down the
chain must end in a time. The agent's answer, and two questions on it, follow.

## How a wait on a rising grade is kept

- **The event:** "the grade of X reaches level L" is one of the generic events of F40; the list of
  events is session 4's.
- **The backstop sits on X, not on the waiting item.** A grade is a claim no content can show
  false, so by F36 it comes back for review at a point its author sets, an event or a time, and
  that chain ends in a time. X is looked at again; if its grade rises, the event fires. If it does
  not, the waiting item rightly goes on waiting, and nothing is forgotten, since X itself keeps
  coming back.
- **Remembering to wait at all:** `guide` says which items should wait on a rise: a choice shaped
  by weak grounds, such as a decision that rejected an option for lack of confidence. Whether
  spottor also checks it is Q6.

## Q6. A check that a choice on weak grounds waits on them (options, committed before asking)

- **A. Guidance only.**
- **B. Every item that cites a ground below a set confidence** waits on its rise or records why
  not; refused or warned by configuration.
- **C. As B, for decisions only.**

**Recommendation:** C. A decision is the kind whose choice can flip when its grounds grow surer: an
option rejected for lack of confidence may then win. A requirement under a low need does not
change when the need grows surer (a fall is caught already), so B would ask every requirement in
this spec, all under low needs, for a wait or a reason. A forgets the one case that matters.

## Q7. Does every grade have a review point (options, committed before asking)

- **A. Every grade:** an assumption, an active report and each need-to-group link has a review
  point whose chain ends in a time.
- **B. Only grades below high.**
- **C. Only where the author sets one.**

**Recommendation:** A. It is F36's rule for any claim that content cannot show false, and it is the
backstop the wait above relies on. A virtually certain claim gets a long interval from its author,
which costs little. B leaves a high grade that turned wrong unseen; C is the forgetting F40 rules
out.

## Answers to Q6 and Q7 (2026-11-25)

- **Q6 (a check on waits):** spottor enforces it: an item resting on weak grounds either waits on
  them rising or gives an explicit reason why not. Whether it is refused or warned about is
  configuration, and so is which kinds it applies to, with a default. The configuration is one
  scheme for all such checks: something like warn-on and deny-on lists, with presets of what is
  refused or warned about, perhaps grouped by event or kind (F42). On the balance of correctness
  and churn: an agent running the tool absorbs much of the churn, so spottor can accept more than
  tools tuned on human habits would (F43). **Recommendation C changes:** the check is the same,
  but its reach is configured, not fixed to decisions; the default is left to session 11.
- **Q7 (a review point for every grade):** yes, a backstop for everything. Even a report or spike
  of high confidence and high likelihood goes stale and too old to keep in time. A review is not
  only for changing an item: it asks whether it is still relevant, and if not it is removed. So
  reviews also maintain the spec. **Recommendation A, unchanged,** with nikessel's wider reason.
