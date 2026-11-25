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
- risk: medium
- confidence: low
- lock-in: cheap
- findings: F12

Measured on a release build on an ordinary laptop, with a warm cache:

- `check` on a spec of 500 items in a repository of 10,000 files: under 100 ms.
- The same on a repository of 1,000,000 files with 2,000 anchors: under 1 s.
- A cold run (no cache, no index): at most ten times the warm one.
- A write command: under 100 ms on top of its check.

Each becomes a measured requirement with a benchmark in CI. F12's slow case in 0.6.0 is still to be
found and measured first.

**Why you:** speed is a need you raised (F12), and the numbers decide how much caching is built.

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
