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
- risk: medium
- confidence: low
- lock-in: costly

"Later" is a state for an item not wanted now (as a need's horizon), and a deferral is a wait on
one act (decide, build, review, refine) for an item in any state, so an accepted requirement whose
build is deferred stays accepted. The other options: one thing (deferring moves the item to
"later"), or no "later" state at all.

**Why you:** it shapes the lifecycle you ruled (MODEL-D003), and every later kind of wait.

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
- risk: medium
- confidence: low
- lock-in: costly

Events the tool sees in the spec (a date, an item reaching a state, a report written, a grade
reaching a level, an area built, a deferral coming back), plus named events an author declares and
fires by hand (such as "a second user starts using spottor"), each with a backstop since nobody
may ever fire it. Not yet: events from git (a tag, a release).

**Why you:** the catalogue fixes what a wait can name, in files and in the guide.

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
