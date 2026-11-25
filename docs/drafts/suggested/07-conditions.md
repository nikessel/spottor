# 07. Conditions and dimensions

0.6.0 has core dimensions (eight conditions a system meets, such as a run cut short or a malformed
file), answered once per spec (included as a dimension item, or excluded with a reason), then per
area and per requirement (holds, within, covered-by, not-applicable), with load goals and
measurements. In 0.6.0's own spec only 37 of 246 requirements answer them. This spec answered the
eight at spec level (DIM-001 to DIM-003 included) and every area so far excludes all three.

## SG-COND-01. What stays of conditions
- kind: decision
- area: MODEL
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly
- findings: F35

**Ruled:** B, a checklist for the spec and each area (nikessel, 2026-11-25). The spec
includes or excludes each core dimension; each area says whether each included one applies, or
excludes it with a reason. No per-requirement answers, degrees, load goals or measurements.

0.6.0 has eight core dimensions (conditions a system meets, such as a crash in the middle of a
write or a malformed file). A spec answers each once (included as a dimension item, or excluded
with a reason), each area answers them again, and each requirement can answer them too (holds,
within, covered-by, not-applicable), with degrees, fallbacks, load goals and measurements. In
0.6.0's own spec, 37 of 246 requirements answer them, mostly by rote. This spec answered the eight
at spec level (DIM-001 to DIM-003 included), and both areas so far exclude all three.

**The question was:** how much of this does spottor keep?

- **A. All of it,** as 0.6.0.
- **B. A checklist for the spec and each area.** The spec includes or excludes each core
  dimension; each area says whether each included one applies, or excludes it with a reason. No
  per-requirement answers, degrees, load goals or measurements. Where a dimension applies, the area
  writes ordinary requirements that refine the dimension item.
- **C. The spec level only.** The spec answers once; areas say nothing.
- **D. None.** The core dimensions become a list in the guide, with no items and no checks.

**Suggested:** B. It keeps the prompt to think about each condition, area by area, and drops the
per-requirement answers that were mostly ceremony. The cost: no check that each requirement of an
area considered a dimension that applies to it.

**Why you:** it removes mechanism 0.6.0 had, and changes the shape of DIM items and of areas.

## SG-COND-02. The core dimensions
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

The eight of 0.6.0 (power loss, process crash, disk full, contention, malformed input, clock jump,
CPU load, memory pressure), and a spec may add its own.
