# Session 2, batch 6: the agent's options and recommendations, committed before nikessel answers

Topic: what batch 5 left open: where the IPCC grades sit (F34), the end of a chain of events and
what can be deferred (F40), and the ids of deleted findings (F41). The IPCC facts are in
`../../spec/spottor/evidence/briefing-02-item-model.md` ("Likelihood, and what areas check").
These are judgements about purpose, so nikessel answers first (F25).

## Q1. What can be deferred, and code before the spec (batch 5 Q3, asked again)

- **A. Any item:** a proposed item of any kind can be deferred. A part of the design is deferred by
  deferring the question or decision that holds it.
- **B. As A, and whole areas:** a deferred area defers what is in it, and its requirements are not
  expected to be built.
- **C. Only questions and spikes:** what waits is always a question; an item waits on it.

For this project: may code start on an area before the whole spec is reviewed (the plan's phase 2
is one review of the whole spec before any code)?

**Recommendation:** B, as in batch 5. nikessel's own case defers an area's design until another
area is implemented, and an area is the unit that is built and reviewed. For this project: code
may start on an area once it and the areas it depends on are reviewed, and the other areas wait on
deferrals whose chains end in a deadline.

## Q2. A likelihood when the evidence is thin

The IPCC gives a likelihood only where the evidence allows it, and a finding given a likelihood is
taken to have high or very high confidence. With limited evidence and low agreement it gives
neither, only the evidence and agreement words. Batch 5 gave the open-source group "low confidence
and low likelihood" on a need.

- **A. Both, always:** every graded link holds a confidence and a likelihood.
- **B. Confidence always, likelihood only from medium confidence up:** check refuses a likelihood
  under low or very low confidence.
- **C. As the IPCC:** evidence (limited, medium, robust) and agreement (low, medium, high) are
  recorded too; confidence where they allow it, likelihood only at high confidence.
- **D. Confidence always, likelihood optional** at any confidence, the author's call.

**Recommendation:** B. A likelihood on one person's word claims a probability nobody has, and "low
likelihood" says open-source users probably do not need it, when nothing is known either way. B
keeps that out with one rule. C is the IPCC in full, two more scales for an author to set on every
link. A and D allow exactly the claim the IPCC rules out.

## Q3. Where the grades sit

Batch 5: a need's grades sit on its link to a user group; the measures may grade research and
spikes too.

- **A. On items:** an assumption, a report and a spike's result carry their own grade.
- **B. On links:** a grade always says how far one item supports another (a need for a group, a
  report for a decision, an assumption for a requirement).
- **C. Both:** an item carries a grade of its own soundness (a report whose spike may have had a
  bug, an assumption's likelihood), and a link carries how far it supports the item that cites it
  (a need for a group). One grade type serves both.

**Recommendation:** C. A spike's bug makes its report less sound for every item that cites it,
which is a property of the report; how much a sound report bears on one decision differs from
decision to decision, which is a property of the link. A puts the need's grade back on the need,
against batch 5. B copies a report's soundness onto every link that cites it.

## Q4. What ends a chain of events

Batch 5: a deferral may wait on an event alone; events chain, with no cycles, and every chain ends
in a backstop sure to fire.

- **A. Only a deadline:** each chain reaches an item with a date (write the report, or decide not
  to, by then). At the date that item is due, and closing it either way fires the chain.
- **B. A deadline or a fixed point in the project:** such as a release, itself an item with a
  date.
- **C. A deadline, or a list of open work** that every `check` shows until it is done.

And when a chain has no backstop: refused as an error, or a warning?

**Recommendation:** A, refused as an error. A deadline is the one thing sure to fire. B's release
is a deadline under another name, and works as A. C is shown and still ignored, which is what F40
rules out. As an error, a write that leaves a chain open is refused, so the gap never lands.

## Q5. The id of a deleted finding

0.6.0 gives the next id after the highest taken (and after ids a rename took away). It never
deletes an item, so an id is never given out twice. A finding deleted outright breaks that: if it
had the highest id, the next finding gets the same id.

- **A. Ids never given out twice:** spottor records the highest id given per file, so a deleted id
  stays taken.
- **B. No ids:** a finding is a titled entry, and nothing may link to it.
- **C. Ids given out again:** git history tells the two apart.

**Recommendation:** A. Ids are what people and commits name findings by (this project says "F38"
all the time), and a reused id makes an old mention point at the wrong one. B loses the name to
cite. C leaves every old mention ambiguous.
