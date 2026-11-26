# Decision context, batch 1: what a decision taken without a human must carry

Topic: nikessel, 2026-11-26, after reading the blind brief RV-AUTO-D009: "If something has been
decided without a human, then we should enforce that a lot of context is added in order to bring
the human up to speed when reviewing that decision ... we should figure out a way to put that into
the spec itself." The viewer should follow (blind first, then the choice and why). nikessel answers
first (F11, F25); these options are committed before the questions are asked.

Facts:

- A decision today holds `ruling`, `chosen {key, summary, because}`, `rejected {KEY: {summary,
  because}}`, `lock_in`, `grounds`, `context` (a list of strings), `answers` and `on_behalf {of,
  grade, why}` (docs/format.md, Decision). No field has a minimum size.
- 67 of spottor's 117 decisions carry `on_behalf` (the agent took them for nikessel overnight).
- AUTO-D009 is typical: `context` is one line naming the session and draft; one rejected option,
  whose `because` is one clause; `on_behalf.why` is one sentence. Nothing says what a mode is, how
  the data looks under each option, or what else the choice touches.
- The only size-like check: a decision with no rejected option is a warning.
- The 33 blind briefs (docs/drafts/review/) hold 150 to 400 words of context each, a question,
  three or four options with gain and cost, and the answer last. They live outside the spec, so
  `check` does not see them and they go stale silently.
- The viewer's item page shows the answer first, with a banner pointing to the blind brief.

## Q1. What counts as "decided without a human"?

- **A.** A decision with `on_behalf` (the agent took it for a named human). 67 items today.
- **B.** Any decision whose `created` write is at `autonomous` or `recommend`, whoever it was for.
- **C.** Any decision whose author is an agent, at any rung.
- **D.** A, and the same rule for requirements and the other kinds an agent writes alone.

## Q2. What must the context hold?

- **A.** Fixed sections: background (terms, the problem, why it matters), the question, every
  option weighed with the shape of its data or command, gain and cost, a worked hard case, and the
  items it touches.
- **B.** Free text with a minimum length; the guide says what to cover.
- **C.** A fixed core (background, question, options with gain and cost), with more sections
  required as risk and lock-in rise.

## Q3. How does spottor know there is enough, and what happens when there is not?

- **A.** Required fields; a missing one is an error, so the decision does not load.
- **B.** Required fields plus a minimum word count per field; below it is a warning.
- **C.** Scaled: high risk or costly lock-in needs more and errors; low risk warns.
- **D.** No check at write time; `spottor review` lists thin decisions first.

## Q4. After a human has reviewed it, what happens to the context?

- **A.** It stays as written; the human's ruling is added beside it.
- **B.** It stays, and the decision's author becomes the human, the agent's version kept in the
  write history.
- **C.** It may be cut back once a human owns the decision.

## Q5. Should the item keep the question and options apart from the answer?

- **A.** Yes: a `brief` block (background, question, options) separate from `chosen`, so
  `spottor show`, the views and the viewer can present it blind and reveal the choice on request.
- **B.** No format change; the viewer hides `chosen` and `ruling` until asked.

## Q6. What happens to the 33 briefs already written?

- **A.** Their text moves into the items; the drafts are deleted.
- **B.** They stay drafts; the items link to them.
- **C.** Decision briefs move into the items; rulings and format changes (not yet items) stay
  drafts until they become items.

## Answers (nikessel, 2026-11-26)

- **Q1.** Decided without a human means not decided together with a human: everything the agent
  decided overnight. Once nikessel has reviewed it (agreed or changed it), it is decided with a
  human. (None of A to D: it is a state that review ends, not a property of the first write.)
- **Q2.** What the context holds is the agent's judgment, and it grows with the autonomy: the less
  oversight, the more the agent explains, as a developer would explain an implementation to another
  developer: the rationale, the alternatives considered, why each was rejected. It may reference
  grounds (a spike report, say) rather than repeat them. Context is written down for decisions made
  with nikessel too, for the record and so a wrong decision can be traced later. (Closest to C,
  scaled by autonomy rather than risk.)
- **Q3.** Not answered directly; see Q4 for the upper bound.
- **Q4.** What the human decided on review is added to the context. Context no longer relevant
  (after a decision is revised and the code with it) is removed; git keeps the history. Context must
  not grow without bound: a configured upper limit on its length. The UI shows less context by
  default when the human was there from the start, more the more autonomous the work was; all of
  it stays viewable.
- **Q5.** A: store context, question and options apart from the answer. Context may become a general
  concept that other kinds reuse.
- **Q6.** Rewrite the 33 briefs to the new principles. The spec rewordings get context too.

Also ruled in the same message:
- AUTO-D009: the code mode belongs to the implementation (the code), not the requirement, since two
  requirements can anchor the same code. The requirement keeps its own mode for how it was written.
  Not a commit trailer (it would need a walk through history, and would grow with each requirement
  linked to the same code).
- Paths: handled as Cargo does, wherever spottor is invoked (to be specced).
- The viewer keeps no state of its own for now.
- Add the missing `[guide] disagree` and `[activity] checkin_after` settings, with the requirement
  and anchors to the code that reads them (done on code/spottor, ea89c8c).
