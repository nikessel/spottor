# Session 2, batch 1: the agent's options and recommendations, committed before nikessel answers

Topic: the item model. The facts are in `../../spec/spottor/evidence/briefing-02-item-model.md`.
These are judgements about purpose and trade-offs, so nikessel answers first (F25), and the
options below are revealed afterwards.

## Q1. Which kinds of item exist

0.6.0 has need, non-goal, requirement, decision, assumption, question, spike, measurement, waiver
and dimension, plus areas. Waivers were dropped in session 1.

- **A. The old set, minus waivers:** nine kinds plus areas, each as in 0.6.0.
- **B. Fold the overlaps:** need, non-goal, requirement, decision, assumption, and one kind for
  evidence. A question is a decision not yet made. Spikes and measurements become evidence (a
  report, with a number where it measures one). Areas group items and are not items. Dimensions
  wait for session 7.
- **C. Fewer still:** need, requirement, decision and grounds. A non-goal is a need stated in the
  negative; assumptions and evidence are one kind, told apart by a confidence grade.
- **D. Kinds the spec declares:** spottor ships a default set, and a spec may add its own kinds
  (as sphinx-needs and StrictDoc do).

**Recommendation:** B. Each fold removes a kind that 0.6.0's own use shows overlapping or unused:
an open question and a proposed decision are both "a choice not yet ruled", and this project
already works question → options → recommendation → ruling as one thread; spikes and measurements
both end in a report others cite. C goes too far: a non-goal guards against a builder's inference
(F16), which is not a need's job, and an assumption (believed, with a likelihood and a signpost)
is a different claim from evidence (found). D is a large feature no need asks for. Dimensions are
left out of this answer on purpose, since session 7 decides them.

## Q2. Statuses: one lifecycle for every kind, or one per kind

- **A. Per kind, as 0.6.0:** each kind its own statuses (held, valid, accepted, concluded, …), with
  a standing (pending, live, retired) derived over them.
- **B. One lifecycle:** every kind is proposed, then active, then retired. What differs by kind is
  data beside the status: a requirement planned or built, an assumption's verdict, evidence
  planned or found.
- **C. One lifecycle with a later state:** as B, plus "deferred": known to be wanted, not now, and
  not in force. It replaces 0.6.0's separate horizon (now, anticipated, promoted).
- **D. One lifecycle plus a separate horizon:** as B, and a need (only a need) also says now or
  later. A later need is in force as a constraint ("leave room for it") while nothing under it is
  built.

**Recommendation:** D. B gives one word per state across kinds, which is what a reader learns
once. Deferral is a different axis from the lifecycle: a deferred need can still be proposed or
active (agreed as wanted later), so making it a status (C) loses whether it was agreed. 0.6.0's
"anticipated" carries a useful rule, that a later need still shapes the foundation, but its third
value "promoted" is history git already keeps.

## Q3. Retirement: what it covers, and what it records

Settled already (F10): delete leaves a tombstone, supersede names the replacement, withdraw is
gone, every retirement records a reason, retired items move to hidden files that spottor still
reads, and "retired" is one concept.

- **A. Every ending is a retirement:** a refuted or confirmed assumption, a dropped question, an
  abandoned spike and a lifted non-goal all retire the same way, as deleted or superseded, with a
  typed cause saying which ending it was.
- **B. Only delete and supersede retire:** endings that others still learn from (an assumption
  refuted, a spike's findings) stay live as statuses, in the main files.
- **C. Every ending retires, with free text only:** as A, with no typed cause; the reason says
  what happened.

**Recommendation:** A. The hidden files are still read, so moving a refuted assumption there loses
nothing that rests on it, and the main files stay to what is live, which is the need. A typed
cause keeps the statistics F6 asks for (did agent-written parts need more corrections?), which
free text (C) cannot total. B brings back kind-by-kind endings in the main files.

## Q4. What a parent is, and what levels are for

0.6.0: a requirement refines exactly one parent; levels are named system and component.

- **A. As 0.6.0:** one parent, two named levels.
- **B. One parent, any depth:** a requirement refines a need, a non-goal or another requirement;
  the level is how deep it sits, with no names. What a requirement is about (spottor as a whole, a
  subsystem, an area) is its subject, settled in session 1, not its level.
- **C. Several parents:** a requirement may refine more than one need, since one behaviour can
  serve two.
- **D. One parent, plus links that are not refinement:** as B, and a requirement may also say which
  other needs it serves, without being counted under them.

**Recommendation:** B. One parent makes "what covers this need" a clean split, so a need's
coverage can be read off the tree; several parents (C) blur who answers for what. The subject
already says which part a requirement is about, so named levels repeat it. D adds a second
kind of link that a reader must tell from the first, for a case `depends-on` or two requirements
already handle.

## Q5. One generic record, or a type per kind

- **A. A type per kind, as 0.6.0:** each kind its own struct and its own status type; views over
  "any item" match on every kind.
- **B. One generic record:** id, title, text, status, grounds and links shared, a kind tag, and the
  kind's own fields checked by rules at run time.
- **C. A shared core in each kind's type:** the lifecycle, retirement, grounds and links are one
  type that every kind's type contains; the kind's own fields stay typed; views over any item use
  the shared core, and only kind-specific views match on the kind.
- **D. Generic and declared:** as B, with the kinds and their fields declared in data (goes with
  Q1 D).

**Recommendation:** C. It keeps the rules a compiler can check in the types (F7) while ending the
ten-armed matches, since most "any item" views only need the shared part. B moves those rules to
run time, where 0.6.0's `edit` already shows the cost (flags refused while running, not when
building). D only pays off if specs declare their own kinds.

## Answers (2026-11-24, first round)

- **Q1 (kinds):** first answer: need, non-goal, requirement, decision, assumption, question, spike,
  measurement, and dimension (waiting for session 7). nikessel asked how the kinds relate and how a
  spike differs from a measurement before settling. The recommendation stays hidden until then.
- **Q2 (statuses):** unify the lifecycle as far as it makes sense, with no statuses that are other
  words for the same state; a kind keeps a status of its own only where it really differs.
  "Wanted later, not now" is anticipated. **Recommendation D, unchanged:** the answer agrees with
  it. Left to settle in the item design: kind-specific states as data beside the one lifecycle, and
  0.6.0's third horizon value "promoted" dropped.
- **Q3 (retirement):** the test is whether a reader needs to see the item again and again as the
  project moves on. Superseded and deleted items leave the main files; so may an answered
  question, and a decision once it has led to a need or requirement being written. Where it is
  unclear what a user wants, a setting decides what is hidden by default. Causes: likely variants
  as an enum, with free text as a fallback. **Recommendation A changes in part:** the typed cause
  with a free-text fallback is better than A's fixed list. nikessel's test also reaches items that
  are live but consumed (an answered question), which A did not cover, and the agent agrees for
  questions. **The agent believes hiding accepted decisions is wrong**, and gave nikessel the facts
  (guided, F4): the need that a developer can explain why each decision went the way it did; a
  requirement cites the decisions it rests on and is reviewed when one changes; only the decision
  holds the rejected options and why they lost.
- **Q4 (parents):** open. nikessel asks how a broad parent requirement fits with requirements being
  specific and actionable: is only a leaf specific, or does the definition change? The agent gave
  the facts on how levels are used elsewhere.
- **Q5 (record shape):** nikessel asked for more detail before answering.

## Answers (2026-11-24, second round)

- **Q1 (kinds):** keep need, non-goal, requirement, decision, assumption, question, spike and
  dimension (session 7). Measurement probably goes: a requirement resting on a bare number is a
  thin reference, and a spike's report holds the numbers with their context. Event-triggered
  rechecks go into the needs (done: the review-date need, F36). **Recommendation B, in part
  unchanged:** spikes and measurements as one evidence kind agrees with dropping measurement;
  the agent adds that a measurement's main use in 0.6.0 is a load goal, which session 7 decides.
  B also folded questions into decisions; nikessel keeps them apart. The agent does not think
  that is wrong, only a trade-off, and gave the reason.
- **Q3 (retirement), decisions:** nikessel agrees: an accepted decision is not hidden once it has
  led to a requirement.
- **Q4 (parents):** requirements are specific and verifiable at every level; a higher one is about
  a larger part, not vaguer. A parent is a precise statement of a broader part of the spec.
  **Recommendation B (one parent, any depth, the subject says which part) agrees;** whether one
  parent or several is asked again.
- **Q5 (record shape):** nikessel asked for both approaches in code, with how views and checks run.

## Answers (2026-11-24, third round)

- **Q1 (kinds), measurement:** dropped. Load goals stay, but how spottor behaves under load is a
  spike, and its report holds the numbers with their context; a bare number is rarely useful.
  Agrees with recommendation B's fold of spikes and measurements.
- **Q1 (kinds), questions and decisions:** kept apart (answered in round 2). nikessel asked what
  the trade-off is; the agent spelled it out.
- **Q4 (parents):** nikessel asked for the pros and cons of one parent against several, and for
  online research as a report in the evidence directory, to be the grounds of the decision.
- **Q5 (record shape):** a type per kind (A). Fixing a compiler cascade is cheap now that agents
  do it, and the code is more specific and less error prone; it would strain at around 30 kinds,
  not at eight. **Recommendation C agrees on what matters:** C (a shared core inside each kind's
  type) is A with the shared fields grouped. Whether they are grouped is a code question for
  later.

## Answers (2026-11-24, fourth round)

- **Q4 (parents):** several parents. A requirement may refine more than one need, non-goal or
  requirement, so the parent links form a graph, not a tree. Grounds: the research report
  (`../../spec/spottor/evidence/research-02-parents.md`). nikessel also wants:
  - a way to review the requirements that have several parents;
  - a reason recorded for each extra parent link, held on the link itself, since in a graph the
    link is a thing of its own;
  - the links treated as types too, so the item types are reconsidered with the links in them;
  - petgraph considered for holding the graph.
  **Recommendation B (one parent) changes.** The agent agrees with several: the standards' wording
  moved to "one or more", every tool checked allows it, and the cost the practitioners name
  (a child that is not atomic, or parents that overlap) is what the recorded reason and the
  review are for. Coverage counts distinct items, and the parent links must not form a cycle.
  How the reason, the review and the link types work is batch 2 (`session-02-batch-2.md`).
