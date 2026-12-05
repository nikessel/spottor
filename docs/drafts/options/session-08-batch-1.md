# Session 8, batch 1: the rungs, what carries a mode, and the setup

Topic: automation, led by nikessel in full (change of plan, 2026-11-25 evening). This batch asks
what a mode is and where it sits: the rungs (SG-AUTO-01), what carries a mode and who is recorded
beside it (SG-AUTO-02), the autonomy setup and its ceiling (SG-AUTO-03), and whether automation is
an area of its own (SG-AREA-02). nikessel answers first (F25). Later batches: the agent's own
choices (SG-AUTO-04), nested risk (SG-AUTO-05), autonomy against later cost (SG-AUTO-06), and
disagreement and check-ins (SG-AUTO-07). The facts are in F1, F3, F6, F8, F45 and F47.

Facts:

- toulmin 0.6.0 has five rungs: `facts_only`, `options:ORDER`, `recommend:ORDER`, `autonomous`,
  `unknown:WHY`, with ORDER `agent_first` or `human_first`. `autonomous` is read by a human after
  with `ack`; `unknown` carries its real reason.
- 0.6.0's `facts_only` means word for word, and for code a literal translator that says nothing
  when the code will not work. F3 (ruled) gives it a new meaning: every idea with an effect is the
  human's, the agent may clean up the wording, and it still raises a suspected error (F4).
- Where `options` stops paying off is settled and goes into the guide (F25), so it is not asked
  here.
- 0.6.0 puts modes on requirements only: `spec_mode` for the text and `code_mode` for the code,
  each the latest declaration, every report saying "declared". History is in git, without the
  mode a past version was written at.
- 0.6.0 caps the agent per area (`--spec-ceiling`, `--code-ceiling`) and per risk (the spec's
  risk binding); the stricter holds. A mode above its ceiling is an error (M01); an unknown mode
  under a ceiling is a warning (M02). There is no spec-wide default (F1, F8), and nothing on any
  kind other than a requirement (F47, ruled in principle: every kind carries a mode).
- Ruled so far: spottor refuses a write that records a mode the setup does not allow, and tracks
  what it cannot check (F6). A deferral records its mode and author "as any write" (SG-GRND-12).
  When activity tracking is enforced, a write at any mode but autonomous needs the human active
  (batch 11).
- In this project, several kinds of authorship have already happened: items nikessel answered
  first (sessions 1 and 2), suggestions the agent drafted and nikessel ruled, items triaged `auto`
  that the agent will write alone, and SG-VIEW-04's targets, which the agent decided because
  nikessel asked it to.
- MODEL-R005: citations follow the area dependencies, and the draft map has AUTO depending on
  MODEL, not the other way round.

## Q1. The rungs

- **A. 0.6.0's five rungs and its two orders,** with `facts_only` given F3's meaning for both spec
  and code: the human's ideas, the agent's wording, errors raised.
- **B. A, with a rung `delegated` between `recommend` and `autonomous`:** the human saw the
  question and asked the agent to decide it (as SG-VIEW-04), against `autonomous`, where the human
  may never have seen it.
- **C. Two axes in place of a ladder:** who had the idea (the human, the agent offering, the agent
  choosing) and when the human saw it (before it was written, after, not yet). The 0.6.0 rungs are
  names for points on the grid.
- **D. Fewer rungs:** decided by the human, decided by the agent, or unknown. How the human was
  asked (facts, options, a recommendation) is the guide's business and is not recorded.

**Recommendation:** A. The ladder has carried two sessions without strain, and the cost study
(F45) needs few, stable categories. A human reading an autonomous item after is a review, which
REVIEW records, not a rung. Delegation (B) is real but is about who asked, so it belongs to
attribution (Q3), where it does not split the counts.

## Q2. What carries a mode

- **A. The item:** one mode for the item as it stands, the latest declaration, as 0.6.0 has it
  for requirements, now on every kind.
- **B. Each part of the item:** the statement, the rationale, the options of a decision, each
  link, each with its own mode, since the human may write the statement and the agent the
  rationale.
- **C. Each write:** every change (a new item, an edit, a status change, a link, a review, a
  deferral, a change to the setup) records its mode, and spottor keeps that history. The mode of
  an item, or of one part, is computed from it.

**Recommendation:** C. F45 compares what each mode later cost, so it needs the mode each version
was written at, not only the latest one; and acts like a review or a deferral are choices of their
own, which an item-level mode cannot hold. Per-part modes then come for free (the last write to the
statement). Where the history is stored is a storage question for later.

## Q3. Who is recorded beside the mode

- **A. The mode only.**
- **B. The mode and an author:** a person, or an agent by name and model.
- **C. B, and on whose behalf:** for an agent, the human it worked for, and whether that human
  asked for this one to be decided by the agent (delegation, Q1 B).

**Recommendation:** C. One human will run several agents and models over time, and F45's
comparison is only fair if it can tell them apart, and tell a choice the human handed over from
one the setup allowed. spottor fills in what it can (the git identity; the agent from the
environment), so the cost to the writer is small.

## Q4. How code carries its mode

- **A. Per requirement,** as 0.6.0's `code_mode`: one mode for all the code that builds it.
- **B. Per anchor:** each place in the code that cites a requirement carries its own mode.
- **C. Per commit:** each commit records its mode and author (a git trailer, say), and spottor
  reads the mode of any line from git blame. A requirement's code mode is computed from the lines
  its anchors cover.

**Recommendation:** C. Code changes in commits, and blame already ties every line to one; a mode
per requirement mixes code written at several rungs, and a mode per anchor puts provenance into the
source. The cost: a squash merge must keep the trailers, and a commit mixing rungs has to be split.

## Q5. The autonomy setup

- **A. A ceiling per scope** (the spec, each area): the highest rung an item may be written at.
  Each write declares its mode; spottor refuses one above the ceiling.
- **B. A default and a ceiling per scope:** the rung the agent works at unless told otherwise, and
  the highest it may go. A write that names no mode records the default.
- **C. B, with kinds as scopes too** (decisions at `options`, the rest at `recommend`), the
  strictest ceiling holding. `init` asks for the setup before the first item, and a change to it is
  a write with a reason and a mode like any other (F8).

**Recommendation:** C. F1 asks for a spec-wide default and the areas or kinds that differ, set
first; a default alone cannot refuse anything (F6) and a ceiling alone does not say how the agent
should work. Risk as a scope is SG-AUTO-05, in a later batch.

## Q6. Whether automation is an area

- **A. AUTO as its own area:** rungs, setup, ceilings, risk, the activity log and check-ins.
  MODEL holds only the slot for a mode and author on each write.
- **B. Modes in MODEL;** the activity log and check-ins in a small area of their own.
- **C. All of it in MODEL.**

**Recommendation:** A. It is one subject (how far the agent goes and what that costs, F45), with
its own words (rung, ceiling, active), and a user with no agent could switch it off as a whole.
MODEL needs only the slot, which keeps MODEL-R005's direction: AUTO cites MODEL, not the reverse.

## Answers

nikessel did not answer: before answering, they delegated the automation session to the agent
(change of plan, overnight, 2026-11-25). The agent answered each question as it believes nikessel
would have, with how sure it is of that (F47). Each is ruled in `../suggested/02-automation.md`.

1. **The rungs:** A, with delegation recorded as attribution (Q3). *Confidence: medium.* nikessel
   has used 0.6.0's ladder for two days without objecting to its shape; what they changed was
   the meaning of one rung (F3). The agent is less sure that nikessel would not want `delegated`
   as a rung of its own, since this whole night is delegated.
2. **What carries a mode:** C, each write. *Confidence: medium-high.* F45 asks for revisions tied
   to the mode an item was written at, which needs the mode of each version.
3. **Who is recorded:** C. *Confidence: high.* F47 asks for attribution "too, or the mode alone".
4. **Code:** C, per commit, with a requirement's mode computed. *Confidence: low.* It follows F45
   best, but it puts a git trailer on every commit; nikessel may prefer 0.6.0's per-requirement
   mode for its simplicity.
5. **The setup:** C. *Confidence: medium-high.* F1 and F8 ask for exactly this.
6. **An area:** A. *Confidence: medium.*

The agent's recommendations above were A, C, C, C, C, A; the answers equal them. That is expected
when the agent answers for nikessel, and it is the case F45 is meant to watch: nothing here was
tested against nikessel's own view.
