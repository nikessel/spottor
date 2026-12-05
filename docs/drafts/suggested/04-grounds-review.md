# 04. Grounds, review and deferral

What an item rests on, how a change to it is noticed, and how work is put off without being
forgotten. Rulings so far: MODEL-D011 to D015 (grades), REVIEW-D001 to D007 (events, backstops,
what brings an item back), F36 (content before time). Batch 12 (deferral) folds in here: its six
questions are SG-GRND-07 to SG-GRND-12, with the same suggestions as its options file.

## SG-GRND-01. The kinds of ground
- kind: decision
- area: MODEL
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

An item rests on reports (evidence, research, spike results; MODEL-D019), assumptions (graded
claims), decisions and other items. 0.6.0's measurements and waivers are dropped: no item of the
old spec used them. A requirement that is knowingly not met is a deferral of its build
(SG-GRND-07), not a waiver. Either can come back when a real case needs it.

## SG-GRND-02. Each link holds the revision it was reviewed at
- kind: decision
- area: REVIEW
- triage: auto
- risk: medium
- confidence: very high
- lock-in: costly

As 0.6.0 and MODEL-D009: a revision is a short hash of the cited item's meaning-bearing fields
(statement or ruling, grade, kind-specific fields), not of its title, rationale or layout. A
citation whose target's revision moved is due.

## SG-GRND-03. A rephrase still brings citations back, marked as such
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F18

F18 left open whether the items citing a rephrased item are told. Suggested: yes, since the tool
cannot tell a rephrase from a change of meaning, but the due item says "rephrased", so a review is
quick. A rephrase that changes meaning is the author's error, which the review exists to catch.

## SG-GRND-04. One review command
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

0.6.0 has `ack` (record the current revisions of what an item cites) and `review` (a claim checked
again, next point set). One command, `review ITEM`, does both: it records the revisions it now
rests on, the new review point if it has one, and an optional note. `--only LINK` limits it to one
citation.

## SG-GRND-05. Where review points come from
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F36

The author sets each review point (an event, or a date where no event can settle the claim; F36).
Where none is given, a default per kind and grade comes from the configuration: the lower the
confidence, the sooner. The guide tells the agent to choose from how likely the claim is to change
and what it costs if it does.

## SG-GRND-06. Decisions and questions
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A decision holds its ruling, the options (chosen and rejected, each with why), lock-in and grounds,
as today. A question holds options and an answer; once answered it becomes a decision or is
deleted (MODEL-D004 hides answered questions). A spike holds its aim and the event that ends it,
and produces a report.

## SG-GRND-07. Deferral beside the "later" state (batch 12 Q1)
- kind: decision
- area: REVIEW
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly

**Ruled:** B, two things (nikessel, 2026-11-25). "Later" is a state: the item is not wanted now.
A deferral is a wait on one act (decide, build, review, refine) for an item in any state, so an
accepted requirement whose build is put off stays accepted.

You ruled that "wanted later, not now" is one of the states of the lifecycle (MODEL-D003), and
that most items can be deferred to a date or an event (REVIEW-D001).

**The question was:** are a deferral and the "later" state one thing or two?

- **A. One thing.** Deferring an item moves it to "later", and the date or event that brings it
  back is held beside the state. An accepted requirement whose build is put off leaves "accepted"
  while it waits.
- **B. Two things.** "Later" is a state: the item is not wanted now (as a need's horizon). A
  deferral is a wait on one act (decide, build, review, refine) for an item in any state, so an
  accepted requirement whose build is put off stays accepted.
- **C. Only deferral.** No "later" state: an item not wanted now is a proposal deferred to a point.

**Suggested:** B. "Not wanted now" and "wanted, but not done yet" are different claims, and the
second does not take an accepted item out of force.

**Why you:** it shapes the lifecycle you ruled (MODEL-D003), and every kind of wait after it.

## SG-GRND-08. What can be deferred (batch 12 Q2)
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

Any item, an area as a whole (its spec or its build), and a due review (a snooze, recorded, so a
review put off again and again shows).

## SG-GRND-09. Which events exist (batch 12 Q3)
- kind: decision
- area: REVIEW
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly

**Ruled:** B (nikessel, 2026-11-25): what spottor sees in the spec, and named events an author
declares and fires by hand, each with a backstop.

You ruled that a deferral or a review comes back at a date or on an event (REVIEW-D001), that an
event is one concept (REVIEW-D002), and that every chain of events ends in a backstop
(REVIEW-D003).

**The question was:** which events can a wait name?

- **A. Only what spottor sees in the spec:** a date; an item reaches a state (accepted, answered,
  built, retired); a report is written; a grade reaches a level; an area is built (each
  requirement in force is built); a deferral comes back.
- **B. A, and named events an author declares and fires by hand,** such as "a second user starts
  using spottor". Each needs a backstop, since nobody may ever fire it.
- **C. B, and events from outside the spec:** a git tag, a release, a branch merged.

**Suggested:** B. Many real triggers are things only a person knows of (MODEL-A001 waits on a
second user), and the backstop keeps a forgotten one from waiting for ever. C means reading git
refs on every run, and can be added later.

**Why you:** the list fixes what a wait can name, in the files and in the guide.

**Your concern** (nikessel, 2026-11-25): a hand-fired event kicks the can down the road, since
nothing reminds the user to fire it. The agent's answer, proposals for you to review:

- **The backstop bounds the cost.** Every named event already needs one (REVIEW-D003): a date by
  which whatever waits on it comes back for review anyway. Forgetting to fire an event costs at
  most the time until its backstop, never for ever.
- **Each named event says how you will know.** Declaring one takes a line saying where to look
  ("the second user opens an issue"), shown wherever the event is listed.
- **Unfired events are shown, oldest first,** with what waits on each, in `status` and the
  attention view. An agent working on the spec asks about them at the start of a session; how
  often is for the automation session.
- **An event spottor can see is better than one fired by hand.** Where a trigger becomes visible to
  spottor (a git tag, if C is added later), the named event is replaced by it.

## SG-GRND-10. When a deferral comes back (batch 12 Q4)
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

The item is due, in the tally, until someone acts on it or defers it again. A due item turning into
an error after a time is a setting, off by default (F42), so an autonomous agent is not blocked on
the human.

## SG-GRND-11. A deferred item holds back its own warnings (batch 12 Q5)
- kind: decision
- area: REVIEW
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

The item is shown, marked deferred with its point, and the warnings about the act that waits (such
as "nothing refines this need") are held back until it comes back. Every other check holds. Today's
30 such warnings become 30 recorded plans.

## SG-GRND-12. What a deferral records (batch 12 Q6)
- kind: decision
- area: REVIEW
- triage: auto
- risk: low
- confidence: medium
- lock-in: cheap

The point, a one-sentence reason, and the mode and author, as any write (F47).

## SG-GRND-13. Due items and the gate
- kind: decision
- area: REVIEW
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F44

`check` lists due items as warnings and in its tally; `check --due` lists only them. Whether due
items fail a gate follows the levels configuration (SG-CLI-04). Focus on one area (F44) stays
deferred to 2027-01-25.
