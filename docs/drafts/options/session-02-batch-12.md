# Session 2, batch 12: deferral

Topic: nikessel ruled that most items can be deferred, for as long as the author says, and that
each deferral comes back at a date or on an event (REVIEW-D001); that an event is one concept
(REVIEW-D002); that chains of events end in a backstop (REVIEW-D003); and that "wanted later, not
now" is one of the states of the one lifecycle (MODEL-D003). This batch asks what those rulings
left open. nikessel answers first (F25). The facts are in F36 and F40.

Facts:

- toulmin 0.6.0 brings an assumption back at a date, when a named spike concludes, or when a named
  need comes into force. A question can wait on a spike. Nothing else waits, and there is no
  deferral of an item or an area as such.
- Every proposed item in 0.6.0 already carries a date it comes back at (`next`, four weeks after
  `since`, from the spec's `wait`). In effect, every proposal is deferred by default.
- Needs carry a horizon (`now` today); a need with horizon `later` is not expected to be met yet.
- Today `check` gives 30 warnings that nothing refines a need. Each is true and each is planned
  work for later areas, so the warnings say nothing a reader does not know.
- Different things wait: an answer to a question, a decision to be taken, a requirement to be
  built, a review that is due, the spec of a whole area.

## Q1. What a deferral is, beside the "later" state

- **A. One thing:** deferring an item moves it to the "later" state, and the date or event that
  brings it back is held beside the state.
- **B. Two things:** "later" is a state for an item not wanted now (as a need's horizon), and a
  deferral is a wait on one act for an item in any state: to decide, to build, to review, to
  refine. An accepted requirement whose build is deferred stays accepted.
- **C. Only deferral:** no "later" state; an item not wanted now is a proposal deferred to a point.

**Recommendation:** B. "Not wanted now" and "wanted, but not done yet" are different claims, and
the second must not take an accepted item out of force.

## Q2. What can be deferred

- **A. Any item,** each one on its own.
- **B. Any item, and an area as a whole:** the area's spec, or its build, waits on a point, and so
  everything in it waits with it.
- **C. Also a due review** (a snooze): an item that came back is deferred again, and the deferral
  is recorded, so that a review put off again and again shows up.

**Recommendation:** B with C. F40 names "when one area is implemented, the design of another comes
due", which is a deferral of an area. A snooze is the commonest deferral there is, and recording it
shows what putting things off costs.

## Q3. Which events exist

REVIEW-D002 left this to the topic of grounds and staleness, which is now.

- **A. Only what the tool can see in the spec:** a date; an item comes to a state (accepted,
  answered, built, retired); a report is written; a grade comes to a level; an area is built (each
  requirement in force is built); a deferral comes back.
- **B. A also, with named events an author declares and fires by hand** (such as "a second user
  starts using spottor"), each one with a backstop, since nobody may ever fire it.
- **C. B also, with events from outside the spec:** a git tag, a release, a branch merged.

**Recommendation:** B. Many real triggers are things only a human knows of (MODEL-A001 waits on
another user), and the backstop keeps a forgotten one from waiting for ever. C needs git refs read
in each run and can be added later.

## Q4. What happens when a deferral comes back

- **A. The item is due,** in the tally like a waiting item today, until someone acts on it or
  defers it again.
- **B. A, and a due item turns from warning to error** after a time the configuration sets (F42).
- **C. It is reported once,** and then the deferral is gone.

**Recommendation:** A, with B available in the configuration but off by default. Turning due into
error blocks pushes, which in autonomous mode means blocking the agent on the human.

## Q5. What a deferred item does while it waits

- **A. It is shown, marked as deferred with its point,** and the warnings about the act that waits
  (such as "nothing refines this need" while its refinement is deferred) are held back until it
  comes back. Every other check holds.
- **B. It is hidden from the main files** until it comes back (as MODEL-D004 hides what a reader
  no longer needs).
- **C. Nothing changes** but the mark; every warning stays.

**Recommendation:** A. It turns the 30 warnings above into 30 recorded plans with a point each,
and a reader still sees the item. B hides work that is still wanted.

## Q6. What a deferral records

- **A. Only the point** (the date or the event).
- **B. The point and a reason,** one sentence, linted like a ruling.
- **C. B, and who deferred it and at which mode** (F47), as any write does.

**Recommendation:** C. A deferral is a choice, and the agent will make most of them in the
autonomous part; F47 needs the mode on it to tell them apart later.

## Answers

(pending) Folded into the suggested spec on 2026-11-25: Q1 to Q6 are SG-GRND-07 to SG-GRND-12
in `../suggested/04-grounds-review.md`.
