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

## SG-BOOT-02. How this spec moves from 0.6.0 to spottor
- kind: decision
- area: CLI
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: medium
- lock-in: one-way

**Ruled:** A, a one-off converter in `tools/`, outside the product (nikessel,
2026-11-25).

Once spottor can read and check a spec (SG-BOOT-01), this spec moves from toulmin 0.6.0's format
to spottor's, and 0.6.0 stops being the gate.

**The question was:** how is the spec moved?

- **A. A one-off converter** in `tools/`, outside the product. It maps each item, rewrites "The
  tool SHALL" to "spottor SHALL", carries the modes and dates, renames `toulmin.toml` to
  `spottor.toml` (F27), and drops what has no place in spottor (such as per-area condition
  answers, if SG-COND-01 is B). The result is reviewed as one commit.
- **B. By hand:** the agent writes each item again through spottor's commands. No converter to
  write, but slow, and it is easy to lose a date or a link.
- **C. An `import` command in spottor** that reads any 0.6.0 spec. Others could move too, but it
  is a compatibility promise, against WONT-001 (no compatibility before the first release).

**Suggested:** A.

**Why you:** it is the one-way step at which 0.6.0 stops being the gate.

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
