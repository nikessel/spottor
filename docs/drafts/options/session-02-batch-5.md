# Session 2, batch 5: the agent's options and recommendations, committed before nikessel answers

Topic: what batch 4 left open: which IPCC measure a need carries (F34), the user groups of this
spec (F39), deferral (F40), and loose findings and ideas (F41). The facts are in
`../../spec/spottor/evidence/briefing-02-item-model.md` ("Likelihood, and what areas check").
These are judgements about purpose, so nikessel answers first (F25).

Scope, the agent's call (nikessel left it open): what can be deferred and what a deferral holds
are item model, so they are asked here. Which events can bring a deferral back goes to session 4,
with due and waiting items.

## Q1. Which IPCC measure a need carries

Batch 4: the IPCC scale. The IPCC has two measures: confidence (very low to very high, judged from
evidence and agreement, not a probability) and likelihood (a probability, ten words). Batch 3 set
this spec's needs to "low", a confidence word. 0.6.0 gives assumptions four likelihood words.

- **A. Likelihood for both, as 0.6.0:** four words; this spec's needs go to "about as likely as
  not".
- **B. Likelihood for both, the IPCC's full scale:** all ten words with the IPCC's ranges; this
  spec's needs go to "unlikely" or "about as likely as not".
- **C. As the IPCC uses them:** a need carries a confidence (very low to very high), from its
  evidence and how far the sources agree; an assumption carries a likelihood, and with it a
  confidence where that is below high.
- **D. Confidence for both,** and no likelihood anywhere.

**Recommendation:** C. A need on one author's word is not unlikely; it is weakly evidenced. That is
the difference the IPCC keeps two measures for, and "low" in batch 3 was already a confidence
judgement. A and B put a probability on it, and B's "unlikely" says users probably do not need it,
which nobody believes. D loses the probability, which is what an assumption states ("agents run
commands in parallel" is likely). Against C: it goes back on batch 3's "the same scale as an
assumption's likelihood", and a reader learns two scales, both from one source.

## Q2. The user groups of this spec

Batch 4: groups are a kind, a need links to one or more. nikessel named the author's use as an
internal design tool, and anyone using spottor as an open-source tool.

- **A. One group** that covers both uses; one confidence per need.
- **B. Two groups;** the confidence is held on each link from a need to a group.
- **C. Two groups,** one confidence per need, judged against the widest group it links to.

**Recommendation:** B. F39's own example gives one need two confidences: near certain for the
author, low for open-source users. On the link, both are written down, as an extra parent link
holds its reason (F37). A merges the two and is back at F39's problem. C drops the high one, and
with it the reason the author's group exists.

## Q3. What can be deferred, and code before the spec

- **A. Any item:** a proposed item of any kind can be deferred. A part of the design is deferred by
  deferring the question or decision that holds it.
- **B. As A, and whole areas:** a deferred area defers what is in it, and its requirements are not
  expected to be built.
- **C. Only questions and spikes:** what waits is always a question; an item waits on it.

For this project: may code start on an area before the whole spec is reviewed (the plan's phase 2
is one review of the whole spec before any code)?

**Recommendation:** B. The case nikessel gave defers an area's design until another area is
implemented, and an area is the unit that is built and reviewed. A covers that only item by item,
and C makes an author write a question for every deferral. For this project: code may start on an
area once it and the areas it depends on are reviewed, and the other areas wait on deferrals. The
whole-spec review then covers what is not deferred.

## Q4. What a deferral holds

F36 for a claim: an event where one can settle it, a time only where none can.

- **A. An event or a time,** at least one, as F36.
- **B. Always a time, and an event where one exists;** whichever comes first brings it back.
- **C. An event, or a time where no event exists,** and check refuses an event that can no longer
  happen (its item retired).

When it comes back, the deferred item is due, as a claim is due, until someone reviews it again
or defers it once more.

**Recommendation:** B. "Nothing forgotten" needs a backstop: an event can fail to come (an area
never built, a report never written), and the time catches that. A and C trust the event alone;
C catches a retired target but not one that stays proposed for good.

## Q5. Loose findings and ideas (F41)

- **A. A kind in the one lifecycle:** written active at once, with no grounds or review; retired
  when taken up (linking the items it became) or dropped, and hidden once retired. Nothing may rest
  on it.
- **B. A plain markdown file in the spec,** ids by hand, as this list is kept now; spottor does not
  check it.
- **C. As A, with all findings in one file** instead of one file per item.

**Recommendation:** A. It keeps a record (git and the retired item) and removing it is one retire
command, which is the fuss nikessel wants to avoid. Linking what it became shows where an idea
went. B is what this project does now, and the ids, links and statuses are kept by hand. C is a
second storage rule for one kind.

## Answers (2026-11-25)

- **Q1 (which IPCC measure):** both. Confidence and likelihood are different, and both are kept as
  central types reused wherever something is graded: needs, research, and possibly spikes (how
  confident are we that the spike tested the right thing, and how likely is it that its results
  are right, since the spike may have had a bug). The definitions of both IPCC measures are
  written down, made types, and explained in the `guide` command so an agent knows how to use
  them. **Recommendation C changes:** the answer is both measures on a need, and on more than
  needs. Where the measures sit is a data-modelling question, asked in batch 6, together with one
  point in the answer that goes against the IPCC guidance (the agent's flag, F4).
- **Q2 (user groups):** two groups. The confidence, and the likelihood with it, goes on the link
  from a need to a group: one need can be high confidence and high likelihood for the author, and
  low on both for open-source users. **Recommendation B, unchanged.**
- **Q3 (what can be deferred):** not answered; asked again in batch 6.
- **Q4 (what a deferral holds):** an event is enough, with no time. But the event must eventually
  fire. Events may form a chain (one waits on the next), with no cycles, and the chain must end in
  a backstop: something that is sure to bring it back, such as a deadline for writing a report or
  for deciding not to write it. Deciding not to is an explicit decision that fires the event, and
  then everything that waited on it needs a decision. What must not happen: a deferral waits on a
  report, nothing says the report must be written, and it sits there for good. **Recommendation B
  changes:** the agent agrees with the answer. One deadline at the end of a chain backs every
  deferral that waits on it, where B puts a time on each deferral.
- **Q5 (findings and ideas):** an item kind. It is not hidden but deleted outright, with git as the
  record. Findings share a file: maybe one per area and one for the spec. **Recommendation A
  changes:** the answer is A's kind, deleted instead of retired, stored as C. Storage goes to
  session 10. What deletion means for ids is asked in batch 6.
- **Aside, on one area naming another's word (F38):** as an engineer on one part would, the area
  names the other's word in a way that tells them apart, such as "Postgres commit", and may rename
  its own to "git commit", so the vocabulary is clear about both. Ideally one word has one meaning
  in the spec. Where it cannot, a word might have a base meaning and refinements for its contexts,
  and that may belong in the type system. For session 3.
