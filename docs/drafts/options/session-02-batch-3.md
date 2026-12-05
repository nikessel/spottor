# Session 2, batch 3: the agent's options and recommendations, committed before nikessel answers

Topic: what is left of the item model: a need's grounds (F34), what an area holds, and evidence.
The facts are in `../../spec/spottor/evidence/briefing-02-item-model.md`. These are judgements
about purpose, so nikessel answers first (F25).

## Q1. A need's grounds, and an author's word

F34: a need is evidenced by users (research, or real users asking). An author's wish is not
evidence; spottor lets an author defer the evidence or accept on the record that there is none,
and such a need rests on low confidence until more is known. 0.6.0 warns (H25) when a need cites
no evidence and no assumption; every need in this spec silences it with one shared reason.

- **A. As 0.6.0:** a warning on a need with no grounds, silenced by a stated reason.
- **B. A confidence grade on the need:** each need has a grade (low, medium, high) set by its
  author, and its evidence may be marked as deferred until a point.
- **C. The author's word is an assumption:** "users need this" is an assumption with a likelihood
  and a point at which it is checked again (an event, such as a spike with users, or a date).
  Evidence that users need it (a report) is cited beside it or replaces it. A need that cites
  neither is refused.
- **D. Needs carry no grounds:** a need is the author's call, and spottor asks nothing.

**Recommendation:** C. It uses what exists: the likelihood is the confidence grade, the recheck
point is the deferral, and "low confidence until more data" is what an assumption is, as against
evidence. B puts a second confidence scale beside the likelihood, for the same thing. A is what
made every need here cite one shared reason, which records nothing per need. D goes against F34.

## Q2. What an area holds, and where an assumption lives

0.6.0: requirements, decisions, assumptions, questions and spikes each belong to one area; needs,
non-goals and dimensions belong to the spec as a whole. An area lists the areas its requirements
may depend on. F34: the assumption under a need need not sit in an area, and a requirement's
assumption probably sits in the requirement's area.

- **A. As 0.6.0.**
- **B. Areas hold requirements only;** every other kind belongs to the spec as a whole.
- **C. Area or spec-wide, by the author, with one rule:** requirements belong to an area; a
  decision, assumption, question or spike belongs to an area or to the spec as a whole. An item in
  an area may be cited only from its own area and the areas that may depend on it; a spec-wide
  item may be cited from anywhere. So an assumption under a need is spec-wide, and one under a
  requirement sits in its area unless others share it.
- **D. No areas:** the subject (session 1) says which part an item is about, and filters group
  them.

**Recommendation:** C. It gives F34 both halves, and the dependency rule areas already have extends
to what they may cite, so an area's own grounds stay its own. A forces a need's assumption into an
area it does not belong to. B scatters a part's decisions away from the requirements they shape.
D loses the dependency rule between parts, which is the one check areas give that subjects do not.

## Q3. Evidence: spikes and reports

0.6.0: evidence is a spike (an item: planned, running, then concluded with a report, or abandoned)
or a markdown report in the evidence folder, cited by name. A report can be named before it is
written, and weighs nothing until a review seals it by its content hash.

- **A. As 0.6.0, without measurements:** a spike is an item; a report is a file, cited by name and
  checked by its content hash.
- **B. Reports become items:** each report has an id and a status; a spike is a report not yet
  written.
- **C. Reports only:** spike is dropped as a kind; an experiment is a question that awaits a report.

**Recommendation:** A. A spike holds what a report cannot: the plan, and that it is running or was
abandoned. A report is content, so it is checked as content (F36), and needs no status of its own.
B adds a kind and a lifecycle to a file that a hash already watches. C goes back on keeping spikes
(batch 1).

## Answers (2026-11-24)

- **Q1 (a need's grounds):** a need's grounds have a confidence level and a reason in plain text,
  with no typed reasons. For this spec: low, because the author is the only user and there is no
  hard evidence yet. Where online research backs a need, the need cites that report. Little
  research is done now: the needs are set to low and revised later, and the grades show where.
  Confidence only means something against a stated user base: if the users were the author
  alone, the author's word would make it very high; if they are anyone in the open-source
  community, one person's word makes it low. So the spec defines its user base (F39).
  **Recommendation C changes:** the answer is B with a stated reason, and the agent agrees it is
  better. Under C every need would get its own assumption saying "users need this", near copies
  of each other. Kept from C: the confidence uses the same scale as an assumption's likelihood, not
  a second one, and a need's confidence comes back for review at a point (F36), since no content
  can show it false. Both are asked in batch 4.
- **Q2 (areas):** areas stay. Besides splitting a complex spec, each area has its own words. In
  db2, "commit" means a transaction commit in the Postgres part and creating and hashing objects
  in the git part, and two areas held the two definitions (F38). Needs belong to the whole spec,
  since a user does not care which area meets a need. Requirements always belong to an area.
  Decisions and questions may be spec-wide (for example, deciding which areas to create).
  nikessel's framing: anything specific belongs to an area; anything vague or open-ended may sit
  in an area or at the spec level. **Recommendation C, unchanged:** the answer is C. The agent
  agrees with the framing as the authors' rule. spottor checks only what is fixed (needs and
  non-goals spec-wide, requirements in an area); the rest is the author's call. A spike goes where
  the question it answers goes. C's rule on citing across areas was not answered and is asked in
  batch 4.
- **Q3 (evidence):** reports become items with an id and a status. Spikes stay their own kind,
  and an abandoned spike is hidden. **Recommendation A changes:** the agent agrees with B as
  answered. Batch 2 made every link a typed link holding its target's revision, and a report as
  an item fits that: its revision is its content hash, it can sit in an area or be spec-wide, and
  it retires by the same rules as the other kinds. A report named but not yet written then shows
  in its status, not as a missing file. Hiding an abandoned spike agrees with the retirement test
  (batch 1 Q3). The cause of abandonment is kept with it. The report's statuses are asked in
  batch 4.
