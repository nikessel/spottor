# Session 2, batch 10: setting up `MODEL` and `REVIEW`

Topic: the two areas agreed in batch 9 need, before their first item, their autonomy (batch 9 Q3,
F1), a risk, and an answer to each of the spec's three dimensions. nikessel answers first (F25).

Facts about 0.6.0 that bear on the answers:

- **Ceilings** are set per area (`area edit --spec-ceiling --code-ceiling`), one of `facts_only`,
  `options`, `recommend`, `autonomous`. A requirement written past its area's ceiling is an error
  (M01). Only requirements carry a mode; decisions, questions and assumptions do not (F1), so the
  ceilings bind none of the decisions session 2 writes.
- **Risk** is `low` (cheap to find and undo), `medium` (some rework), `high` (costs users or data)
  or `critical` (costs users or data, and may not be found in time). The spec's risk binding is
  off, so risk is recorded and reported and caps nothing.
- **Dimensions:** every area must answer DIM-001 (runs cut short), DIM-002 (concurrent runs) and
  DIM-003 (malformed files), each `applies`, `excluded:WHY` or `handled-by:AREA`. An area left
  unanswered is an error. `applies` with no requirement answering it is a warning (C29).
  `handled-by` names an area this one may depend on, which must already exist.
- Neither area reads or writes a file in what batches 1 to 9 settled: storage is session 10.

## Q1. The ceilings of `MODEL` and `REVIEW`

- **A. `options` for spec and code in both,** as the plan sets every area.
- **B. As A, with the code ceiling at `recommend`:** the types follow from the spec once it is
  settled.
- **C. `MODEL` as A; `REVIEW` at `recommend` for code,** since its logic is tested against the
  spec's rules.

**Recommendation:** A for both. Both are all judgement, and nikessel wants to understand the tool
end to end. A ceiling can be relaxed when an area's code starts (F40 lets code start before the
whole spec is reviewed).

## Q2. The risk of each area

- **A. `medium` for both:** before the first release, a mistake costs rework and no one's data
  (non-goal: no on-disk compatibility before then).
- **B. `MODEL` medium, `REVIEW` high or critical:** a review that never fires is silent; the item
  stays in force on grounds that fell, and nothing shows it.
- **C. None yet;** set when the code starts.

**Recommendation:** A, with B's point kept in mind: `REVIEW`'s requirements that decide whether
something comes back can name `high` on their own, as a requirement may override its area's risk.

## Q3. The three dimensions in each area

- **A. All three excluded in both, with one shared reason:** the area reads and writes no files;
  the area that stores the spec answers them.
- **B. DIM-003 applies in `MODEL`:** what a well-formed item is (its fields, its links) is the
  model's rule, and storage only parses.
- **C. DIM-002 applies in `REVIEW`:** recording a review changes an item, and two runs recording
  at once is the concurrent case.
- `handled-by` a storage area is not open: it does not exist yet, and storage will depend on
  `MODEL`, so `MODEL` depending on it would make a loop.

**Recommendation:** A. Writes, locks and parses are storage's, in session 10; B and C both name
something the area does not do itself. If storage later shows a part that belongs here, the answer
changes then.

## Q4. How session 2's rulings become items

- **A. The agent drafts every item in plain wording in one file,** as session 1's needs draft;
  nikessel goes through it, then the items are written as proposed.
- **B. The agent writes the items straight away as proposed;** nikessel reads the rendered view.
- **C. In small groups,** one topic at a time (kinds, lifecycle, links, grades, review), each
  drafted, read and written before the next.

Fact: each ruling is nikessel's answer, given before the agent's options were shown, so a text that
records only the ruling is `options:human_first`. A text that adds anything nikessel did not rule
is the agent's, and is marked as such.

**Recommendation:** C. Batches 1 to 9 hold over forty answers; one file of all of them is long to
read in one go, and the first group shows the form before the rest is written.

## Answers (2026-11-25)

- **Q1:** `autonomous` for spec and code in both areas, for now, as discussed (the change of plan);
  it goes into the spec and can be lowered later. (Differs from the recommendation, A.)
- **Q2:** `low` for both, for now, reviewed on 2026-12-25. nikessel's reasons: a development
  tool's risk is relative to its use. A bug matters as much as the spec it serves and how far the
  user depends on the tool: high for an aircraft's firmware, low for a personal app or this spec.
  Whether to set risk by current or by expected use is a judgement: a database is set by how it
  will be used, as its data must be kept safe, but where spottor is going is not yet known. With no
  users yet, low; it rises as users come and say what they use it for. (Differs from A, medium.)
- **Q3:** the dimensions belong to storage, which is another area. Since 0.6.0 cannot hand them to
  an area that does not exist yet, they are kept out of these two areas (the agent: excluded, with
  storage named as where they are answered; as A). nikessel adds: there should be a place for
  things whose area is not known yet (see F41).
- **Q4:** nikessel reads the spec as it is so far. Items may be activated before nikessel reads
  them; if proposed items are readable, they need not be activated first. nikessel asks for a
  viewer to click through the spec, with diagrams; the coordinator is asked to expose it.
