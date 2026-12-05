# 02. Automation (delegated to the agent overnight)

Automation was led by nikessel until the overnight change of plan (2026-11-25, 20:00 CET), when
nikessel delegated it. Session 8 batch 1 was asked (`../options/session-08-batch-1.md`) but not
answered; the agent ruled every item below as it believes nikessel would have, and says how sure
it is of that (**confidence**, F47). Nothing here was tested against nikessel's own view, so each
ruling comes back for review (2027-01-25).

## SG-AUTO-01. The rungs of the ladder
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: high
- confidence: medium
- lock-in: costly
- findings: F3, F25

**Ruled (agent, for nikessel):** 0.6.0's five rungs and two orders: `facts_only`,
`options:ORDER`, `recommend:ORDER`, `autonomous`, `unknown:WHY`, with ORDER `agent_first` or
`human_first`. `facts_only` takes F3's meaning for spec and code alike: every idea with an effect
is the human's, the agent may clean up the wording, and it raises any suspected error (F4). A
human reading autonomous work after is a review (REVIEW), not a rung. Delegation is recorded as
attribution (SG-AUTO-02), not as a rung. Where `options` stops paying off is guidance (F25).

**Least sure:** whether nikessel wants `delegated` as its own rung.

## SG-AUTO-02. What carries a mode, and who wrote it
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: high
- confidence: medium
- lock-in: costly
- findings: F1, F45, F47

**Ruled (agent, for nikessel):** each write records its mode: a new item, an edit, a status
change, a link, a review, a deferral, a change to the setup. Beside the mode, the author (a
person, or an agent by name and model) and, for an agent, the human it acted for and whether
that human delegated this choice. spottor fills in the person from git and the agent from the
environment (`SPOTTOR_AGENT`). The item's mode is the mode of the last write to its statement.

Code carries its mode per commit, in a git trailer (`Spottor-Mode:`); a requirement's code mode
is computed from the commits that last touched the lines its anchors cover.

**Least sure:** the per-commit trailer for code (confidence low); 0.6.0's per-requirement mode is
simpler and may be what nikessel would pick.

## SG-AUTO-03. The autonomy setup, first and over time
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: high
- confidence: medium
- lock-in: cheap
- findings: F1, F6, F8

**Ruled (agent, for nikessel):** the setup has a default rung and a ceiling for the spec, and
either may differ per area and per kind; the strictest ceiling holds. A write that names no mode
records the default. A write above its ceiling is refused (F6). `init` asks for the setup before
the first item, and refuses to create an item until it is set. A change to the setup is a write
with a reason and a mode like any other, so its history is kept (F8). Items written above a
ceiling that is later lowered are reported, not refused: they come back for review.

## SG-AUTO-04. The agent's own choices, graded
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: medium
- confidence: medium
- lock-in: cheap
- findings: F47

**Ruled (agent, for nikessel):** a decision the agent takes for a human carries the claim "the
human would have chosen this", as a field of the decision: whom it was taken for, a grade on the
MODEL scale (confidence, and likelihood at high confidence) and a one-sentence reason. Not an
assumption item per decision: there would be one for every decision the agent takes, each with
one citer. A report (`spottor attention`) lists the decisions taken for a human, least sure first,
with their risk, so that review starts where it matters.

While this spec is held by 0.6.0, each such decision cites an assumption instead (F47's interim
rule); the converter turns each into the field.

## SG-AUTO-05. Risk, nested
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: medium
- confidence: low
- lock-in: cheap
- findings: F6

**Ruled (agent, for nikessel):** the spec names its criticality in its setup (one sentence on what
a failure costs, and a level from `low` to `critical`); an area's risk is relative to its spec and
an item's to its area, as 0.6.0's four words. Risk changes two things: the ceiling, through the
spec's risk binding (as 0.6.0), and how soon an item written by the agent comes back for review
(a shorter wait at higher risk). It does not change how strict the checks are.

**Least sure:** whether the spec-level criticality should change anything mechanically. The agent
made it a recorded statement only.

## SG-AUTO-06. Autonomy against what it later costs
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: medium
- confidence: medium
- lock-in: costly
- findings: F45, F46

**Ruled (agent, for nikessel):** from the write history (SG-AUTO-02), `spottor costs` totals per
rung: items written, how many had their statement later changed, how many were retired and by
which cause, and the human's active time in the periods in which they were written (F46). For code,
the same per commit trailer: lines written at each rung and how many were later changed. It is a
report only, with its denominators.

## SG-AUTO-07. Disagreement and check-ins
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: low
- confidence: low
- lock-in: cheap
- findings: F4, F5, F7

**Ruled (agent, for nikessel):** disagreement (direct or guided, with F4's exception) is a setting
in the configuration that `guide` reads, so the agent is told which applies; it is not recorded
per write. Check-ins are recorded: `spottor checkin` logs one, and `check` reminds (a note, not a
warning) when the writes above `recommend` since the last check-in pass a number the
configuration sets (off by default).

**Least sure:** whether nikessel wants the check-in reminder to warn, which would block pushes
under `--deny-warnings`.
