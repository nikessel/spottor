# 12. Verification

How each kind of requirement is shown to hold.

## SG-VERI-01. A fixture per diagnostic
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

Each diagnostic code has a fixture spec that triggers it and one that does not, run by a test that
compares the output with a snapshot (insta). A code with no fixture fails the build.

## SG-VERI-02. Hashes are compared with git's
- kind: decision
- area: CONTENT
- triage: auto
- risk: medium
- confidence: high
- lock-in: cheap

Tests build repositories with the git CLI (both SHA-1 and SHA-256, filters, LFS-like drivers) and
compare spottor's hashes with git's own.

## SG-VERI-03. Property tests where there is a law
- kind: decision
- area: STORE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

`fmt` is idempotent and keeps meaning; a write then a read gives the same item; renders are
deterministic. Checked with proptest over generated specs.

## SG-VERI-04. Runs cut short are tested by injected faults
- kind: decision
- area: STORE
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

The writer has a test-only fault point between each step (write, sync, rename); a test stops at
each one and checks that every spec file is the old or the new version, never a mix (DIM-001).

## SG-VERI-05. spottor checks its own spec
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap

From the bootstrap point (SG-BOOT-01), CI runs spottor's own `check`, `render --check` and
`fmt --check` on this spec, and the requirements of each built area are anchored and enforced.
