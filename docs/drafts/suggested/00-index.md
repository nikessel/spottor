# A suggested spec for the rest of spottor

A quick pass over everything the spec still needs, written by the agent on 2026-11-25 with little
research, as a draft and not as spec items (change of plan, "again", in `old-tool-findings.md`).
98 suggestions in 16 files. Read this page first: it says which ones need you.

## How each suggestion is marked

- **triage:** `decide` (your call, the ones below), `session` (settled in the automation session
  you lead), `review` (read the one-liner, strike or amend
  what reads wrong), `later` (deferred, with what brings it back), `auto` (follows from a ruling
  already made; the agent writes it).
- **risk:** what a mistake costs, relative to spottor (F6).
- **confidence:** how sure the agent is that you would have chosen this. Low means "ask".
- **lock-in:** how hard it is to undo: `one-way` (public once released or once cited), `costly`
  (a format or code rewrite), `cheap` (a setting or policy).

Ranked by risk, then by how unsure the agent is, then by lock-in.

## Decide now (9)

These carry the most risk or lock-in, and the agent is least sure of your choice.

1. **SG-IDEN-02 Ids collide across branches.** Two branches both create `MODEL-R007`. Renumber on
   merge, random ids, or ranges? (high risk, one-way)
2. **SG-STOR-01 The file format.** JSON per item (as now), TOML, or markdown with front matter.
   (high risk, one-way)
3. **SG-RUST-03 Symbols compared by tokens, not bytes.** Amends F28: with byte hashes, `rustfmt`
   makes every anchor in a file drift. (costly, low confidence)
4. **SG-COND-01 Conditions cut to a checklist.** Keep the core dimensions per spec and per area;
   drop per-requirement answers, degrees and load goals. (costly, low confidence)
5. **SG-GRND-07 Deferral beside the "later" state.** Batch 12 Q1. (costly, low confidence)
6. **SG-GRND-09 Which events exist.** Batch 12 Q3, with named events fired by hand. (costly, low
   confidence)
7. **SG-BOOT-02 A one-off converter moves this spec to spottor.** The step where 0.6.0 stops being
   the gate. (one-way)
8. **SG-RUST-02 A Rust symbol named within its file, with no module or cfg logic.** Drops what
   0.6.0 rebuilt of rustc. (costly)
9. **SG-VIEW-04 Speed targets.** Numbers for warm, cold and very large runs. (low confidence)

## The automation session (8, led by you)

No suggestions are shown for these: the agent's options go into the batch files before you answer
(F11). SG-AREA-02 (is automation an area), SG-AUTO-01 (the rungs), SG-AUTO-02 (what carries a mode,
who wrote it), SG-AUTO-03 (the setup, first and over time), SG-AUTO-04 (the agent's own choices,
graded), SG-AUTO-05 (risk, nested), SG-AUTO-06 (autonomy against cost), SG-AUTO-07 (disagreement
and check-ins).

## Quick review (36)

Worth a closer look, in this order:

1. **SG-IDEN-01 The id grammar**, with ids for user groups and reports. (one-way)
2. **SG-LANG-05 Statement shapes by kind:** needs written as "A developer can…", not "The tool
   SHALL let…". Rewrites the 30 needs. The agent is least sure of this one among the reviews.
3. **SG-LANG-04 The subject of a statement:** the product by its proper name, systems declared.
4. **SG-CLI-01 The commands:** about twenty, down from forty; what merges and what goes.
5. **SG-CLI-04 Lint levels in the configuration** (F42), as Cargo's `[lints]`.
6. **SG-STOR-02 The layout of a spec.**
7. **SG-RUST-01 A narrow profile boundary:** Rust and plain text.

The rest, by file: areas (01), language (03), grounds and deferral (04), content (05), identity
(08), storage (09), CLI (10), views (11), verification (12), bootstrapping (13), guidance (15),
model (16).

## Later (3)

SG-CLI-08 (installing hooks), SG-CLI-09 (adopting existing code), SG-ACTV-06 (opening a view as
activity, back by 2027-01-25).

## Written by the agent without asking (42)

Each follows from a ruling already made (cited in it). Skim the titles in the viewer; open one only
if a title reads wrong.

## What happens next

You decide the nine, lead the automation session, and skim the reviews. The agent then writes
everything as spec items, in the build order of SG-BOOT-01, marking each with the mode it was
written at, and the `auto` ones as the agent's own choices.
