# 07. Conditions and dimensions

0.6.0 has core dimensions (eight conditions a system meets, such as a run cut short or a malformed
file), answered once per spec (included as a dimension item, or excluded with a reason), then per
area and per requirement (holds, within, covered-by, not-applicable), with load goals and
measurements. In 0.6.0's own spec only 37 of 246 requirements answer them. This spec answered the
eight at spec level (DIM-001 to DIM-003 included) and every area so far excludes all three.

## SG-COND-01. Keep the checklist, drop the per-requirement answers
- kind: decision
- area: MODEL
- triage: decide
- risk: medium
- confidence: low
- lock-in: costly
- findings: F35

Keep: the core dimensions as a spec-level checklist (each included as a dimension item that says
what the system does, or excluded with a reason), and each area answering the included ones
(applies, or excluded with a reason). Drop: per-requirement answers (holds, within, covered-by),
degrees, fallbacks, load goals and measurements. Where a dimension applies to an area, the area
writes requirements for it like any other, refining the dimension item.

The cost: no check that each requirement of an applying area considered the dimension. In 0.6.0
that check produced most of the ceremony and was answered mostly by rote.

**Why you:** it removes a whole mechanism 0.6.0 had, and changes the shape of DIM items and areas.

## SG-COND-02. The core dimensions
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

The eight of 0.6.0 (power loss, process crash, disk full, contention, malformed input, clock jump,
CPU load, memory pressure), and a spec may add its own.
