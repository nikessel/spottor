# 02. Automation (led by you)

Automation stays led by nikessel in full (change of plan, 2026-11-25 evening). So this file lists
only the questions the automation session settles, with no suggestions: the agent's options are
committed in that session's batch files before you answer (F11), as in sessions 1 and 2. What was
already ruled is in F1, F3 to F8, F45 to F47 and batch 11.

## SG-AUTO-01. The rungs of the ladder
- kind: question
- area: AUTO
- triage: session
- risk: high
- confidence: very low
- lock-in: costly
- findings: F3, F25

Which rungs exist (0.6.0: `facts_only`, `options:ORDER`, `recommend:ORDER`, `autonomous`,
`unknown:WHY`), what each one lets the agent do, and F3's new meaning of `facts_only`. Whether the
point where `options` stops paying off (F25) is a rung, a setting or guidance.

## SG-AUTO-02. What carries a mode, and who wrote it
- kind: question
- area: AUTO
- triage: session
- risk: high
- confidence: very low
- lock-in: costly
- findings: F1, F45, F47

Every kind carries a mode (F47, ruled in principle). Open: one mode per item, or per field (the
statement written by the human, the rationale by the agent); the mode of a link, a review, a
deferral and a status change; whether attribution (which person or agent) is recorded beside the
mode; and how code carries its mode (per anchor, per requirement).

## SG-AUTO-03. The autonomy setup, first and over time
- kind: question
- area: AUTO
- triage: session
- risk: high
- confidence: very low
- lock-in: cheap
- findings: F1, F6, F8

A spec-wide default and the areas or kinds that differ, settled before the first item (F1), and
changed over time (F8). What the ceiling refuses (F6: a write that records a mode the setup does
not allow) and how `init` leads with it.

## SG-AUTO-04. The agent's own choices, graded
- kind: question
- area: AUTO
- triage: session
- risk: medium
- confidence: very low
- lock-in: cheap
- findings: F47

How a choice the agent makes for the human rests on the graded claim "the human would have chosen
X" (F47): an assumption per decision, a field on the decision, or a grade on the link. How the
least sure choices are listed for review.

## SG-AUTO-05. Risk, nested
- kind: question
- area: AUTO
- triage: session
- risk: medium
- confidence: very low
- lock-in: cheap
- findings: F6

Risk relative to the spec, the area and the item (F6), and what risk changes: the ceiling, how
often review points come, how strict the checks are.

## SG-AUTO-06. Autonomy against what it later costs
- kind: question
- area: AUTO
- triage: session
- risk: medium
- confidence: very low
- lock-in: costly
- findings: F45, F46

What spottor records and computes so that autonomy can be compared by later cost (F45): revisions,
retirements and their causes tied to the mode an item was written at, time from the activity log
(F46), and which report shows it.

## SG-AUTO-07. Disagreement and check-ins
- kind: question
- area: AUTO
- triage: session
- risk: low
- confidence: very low
- lock-in: cheap
- findings: F4, F5, F7

Whether guided or direct disagreement (F4) and check-ins (F5) are settings in the types, with the
tool reminding the agent (for example, work done since the last check-in), or guidance only (F7).
