# 14. The activity log

Ruled in batch 11 and its follow-ups (F46). Listed so nothing is lost; the agent writes these as
items once the automation session settles where they live (SG-AREA-02). Nothing here needs you
unless something reads wrong.

## SG-ACTV-01. One toggle for the human's activity
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap
- findings: F46

`active on` and `active off`; one global state per human, not per area. Toggling on while active
resets the timeout.

## SG-ACTV-02. A timeout ends a forgotten period
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap

30 minutes by default, set in the configuration, may be turned off. A period records whether it
ended by the toggle or by the timeout.

## SG-ACTV-03. The log is one file in the spec, merged by union
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: high
- lock-in: costly

`activity.log`, one line per period, appended; `init` adds `merge=union` for it to `.gitattributes`.
Overlapping periods after a merge are a warning or an error by configuration. Another layout only
if this one proves a problem.

## SG-ACTV-04. Writes need the human while enforced
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

When enforcement is on, a write at a mode other than autonomous is warned about or refused (by
configuration) while no human is active. Reads, checks included, are never held back.

## SG-ACTV-05. The spec worked on
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A file in `.git/spottor/` names the spec being worked on. A write to another spec is refused or
switches it, by configuration.

## SG-ACTV-06. Opening a view as activity
- kind: question
- area: AUTO
- triage: later
- risk: low
- confidence: medium
- lock-in: cheap

Deferred with the views: comes back on 2027-01-25 at the latest (batch 11 follow-up 2).
