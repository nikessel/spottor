# 16. The rest of the item model and review

What follows from the 28 MODEL and REVIEW decisions already written, and has no new choice in it.

## SG-MODL-01. The two user groups as items
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap
- findings: F39

GROUP-001, the author using spottor as an internal design tool; GROUP-002, anyone using it as an
open-source tool (batch 5). Each need links to the groups it serves, with a grade per link: high
confidence for the author where the author asked for it, low for open-source users until research
or users back it (F34).

## SG-MODL-02. The remaining MODEL and REVIEW requirements
- kind: requirement
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

About thirty more requirements carry out the decisions already written (kinds and their types, the
lifecycle, what is hidden, retirement causes, reports and findings, review points), written as the
first twelve were. You read them in the viewer; none needs a choice.

## SG-MODL-03. The needs that wait
- kind: decision
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

NEED-024 (a newer spec is read when nothing breaks) and NEED-026 (fast on a very large repository)
stay proposed. Each gets a deferral (SG-GRND-07): NEED-024 until the type schema crate is published
(F29), NEED-026 until the first release, with 2027-06-01 as backstop for both.
