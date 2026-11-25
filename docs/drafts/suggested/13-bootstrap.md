# 13. Bootstrapping

When spottor takes over its own spec, and how. nikessel asked for this first in the built part, so
the work moves to spottor as soon as it can and its issues show early.

## SG-BOOT-01. The first milestone is spottor reading its own spec
- kind: decision
- area: CLI
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

Build order: MODEL (types), STORE (read, write, lock), LANG (lint), REVIEW (revisions, due), the
CLI for `new`, `amend`, `link`, `status`, `review`, `check`, `render`, `fmt`. At that point spottor
holds and checks this spec, and toulmin 0.6.0 retires from it. CONTENT and RUST come next, since
there is no code to anchor before them; then AUTO, VIEW polish, GUIDE.

## SG-BOOT-02. A one-off converter, not a command
- kind: decision
- area: CLI
- triage: decide
- risk: medium
- confidence: medium
- lock-in: one-way

The spec moves from 0.6.0's format to spottor's once, by a converter in `tools/` (outside the
product, since spottor keeps no compatibility before its first release, WONT-001). It maps each
item, rewrites "The tool SHALL" to "spottor SHALL", carries the modes and dates, renames
`toulmin.toml` to `spottor.toml` (F27), and drops what has no place (conditions on areas if
SG-COND-01 holds). The diff is reviewed as one commit. Other options: by hand, or an `import`
command in spottor, which would be a compatibility promise.

**Why you:** it is the one-way step where 0.6.0 stops being the gate.

## SG-BOOT-03. One gate at a time
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

Until the switch, 0.6.0 is the gate and spottor runs read-only on a converted copy in CI, to compare.
At the switch, the pre-push hook and CI move to spottor in one commit, and 0.6.0 never writes the
spec again.
