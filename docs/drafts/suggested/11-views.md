# 11. Views, speed and footprint

What spottor shows a reader, how fast it runs, and what it depends on. Needs: NEED-021 (usable
without the tool), NEED-025 and NEED-026 (fast on every edit, fast on a large repository), NEED-027
(does not flood its caller), NEED-029 (a person reads the whole spec).

## SG-VIEW-01. Markdown only; no HTML, server or lenses in spottor
- kind: decision
- area: VIEW
- triage: review
- risk: medium
- confidence: high
- lock-in: cheap

spottor renders markdown and nothing else. 0.6.0's HTML, `serve` and TypeScript lenses (51
requirements, 10 of 17 non-goals, Node at run time) are dropped. A browser viewer lives outside
spottor, unspecced, reading the spec files (as `/root/spec-viewer` does now); one may be added to
spottor later.

## SG-VIEW-02. The rendered views are committed
- kind: decision
- area: VIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

`generated/` is committed, so the spec reads on GitHub without the tool, and `render --check` keeps
it in step. The cost: every write touches the views, and two branches conflict there; `render`
after a merge resolves it, since the views are derived. The other option: render on demand into
`target/`, never committed.

## SG-VIEW-03. The views
- kind: decision
- area: VIEW
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

An index (counts, what is due), one page per area with its items in full, the needs, non-goals,
decisions and questions, the dictionary, the refinement tree, the trace table (requirement,
standing, enforcers, stale links), and modes and time once AUTO exists. Every id is shown with its
title (F32) and linked.

## SG-VIEW-04. Speed targets
- kind: decision
- area: VIEW
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: cheap
- findings: F12

**Ruled:** A, with looser numbers (nikessel, 2026-11-25). The agent is the main
user, and is used to waiting a little for a tool call: `check` on a spec of 500 items in a
repository of 10,000 files finishes in under 1 s with a warm cache, and in under 10 s cold. Faster
is welcome; there is no reason to be slow. The very large repository and the write commands were
decided by the agent on your behalf (below).

You raised speed as a need (F12). Each target becomes a measured requirement with a benchmark in
CI, run on a release build on an ordinary laptop. F12's slow case in 0.6.0 is still to be found and
measured.

**The question was:** which speed does spottor promise?

- **A. Tight targets now.** `check` on a spec of 500 items in a repository of 10,000 files, with
  a warm cache: under 100 ms. The same in a repository of 1,000,000 files with 2,000 anchors: under
  1 s. A cold run (no cache, no index): at most ten times the warm one. A write command: under
  100 ms on top of its check.
- **B. Looser targets now,** tightened once measured: 500 ms warm, 5 s on the very large
  repository.
- **C. No numbers yet.** Measure F12's slow case and a first build of spottor, then set targets
  from what was measured.

**Suggested:** A. 100 ms is about where a command stops feeling instant, and it decides early how
much caching to build (SG-STOR-04).

**Why you:** the numbers decide how much caching is built, and how much work goes into speed.

**Decided by the agent** (2026-11-25, as nikessel asked, from their ruling above; confidence
medium): the same bar everywhere, since the agent waits on every call whatever the repository's
size. On the repository of 1,000,000 files with 2,000 anchors, `check` finishes in under 1 s warm
and under 10 s cold; spottor hashes only anchored files and reads git's index for the rest, so the
file count should cost little once warm. A write command finishes in under 1 s, its check
included. If the very large case misses 1 s once measured, it comes back to you rather than being
loosened quietly.

## SG-VIEW-05. Deterministic output
- kind: decision
- area: VIEW
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

The same spec and content give byte-identical views and diagnostics, in a fixed order. The only
input from outside is today's date, which `--date` sets.

## SG-VIEW-06. The dependency budget
- kind: decision
- area: VIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

serde and serde_json, toml, clap, petgraph (MODEL-D010), low-level gix crates (gix-hash,
gix-object, gix-index, gix-status), syn, blake3 for revisions, thiserror. No async runtime, no
network crates (WONT-002), no C dependencies. A new dependency is a decision.
