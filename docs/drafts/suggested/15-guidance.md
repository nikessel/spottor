# 15. Guidance

The texts `guide` prints, and the README. Most of their content was ruled across the findings; the
items here say where each rule goes.

## SG-GUID-01. The guides are governed content
- kind: decision
- area: GUIDE
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F14

The guide texts are markdown files in the repository, compiled into the binary, and each section is
anchored (by heading, SG-CONT-03) by the requirement it carries out. spottor governs its own
documents as it would any user's (dogfooding F14).

## SG-GUID-02. The method guide
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F9, F15, F16, F25, F30, F32

Principles, not lists of cases (F16): needs say why, requirements say how (F15); a non-goal is what
a builder would likely do unasked (F16); the existing approach is one of the options by default
(F9); after the human answers, the agent says what it would have recommended (F25); an id is always
given with what it is (F32); where `options` stops paying off (F25); when spottor pays off (F30).

## SG-GUID-03. A guide per kind, read before writing one
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

`guide <kind>` gives what the kind is and the rules for writing one, and `new <kind> --help` ends
with them, as 0.6.0. Each rule the check enforces names its diagnostic code.

## SG-GUID-04. "When spottor pays off" in the README
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap
- findings: F30

A README section for a person deciding whether to adopt spottor, and a line in the `init` guide: on
a project that looks like a demo or an experiment, the agent says once that spottor may not pay off
yet, then does what the user asks (F30, settled).

## SG-GUID-05. How much to ask at once is guidance, not a type
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F7

Batch size, how many items to review at once, how many options and how much detail: guidance with
things to weigh (attention fades, other sessions wait, switching costs), which the human overrides
(F7).
