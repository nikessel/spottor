# A suggested spec for the rest of spottor

A quick pass over everything the spec still needs, written by the agent on 2026-11-25 with little
research, as a draft and not as spec items (change of plan, "again", in `old-tool-findings.md`).
99 suggestions in 16 files. Read this page first: it says which ones need you.

## What is decided and what is not

Nothing in this draft is decided unless it says **Ruled**. Everything else is a proposal by the
agent:

- **decide:** a question for you. Each one states the question, gives lettered options with what
  each costs, and says which the agent suggests and why it is yours to settle. Answer with a letter
  or in your own words.
- **session:** settled in the automation session you lead.
- **review:** a proposal stated as the agent would write it. Read the one-liner; strike or amend
  what reads wrong. Silence lets it stand.
- **later:** put off, with what brings it back.
- **auto:** a proposal that follows from a ruling you already made (cited in it). The agent writes
  it unless a title reads wrong to you.

Each suggestion is also marked with **risk** (what a mistake costs, F6), **confidence** (how sure
the agent is that you would have chosen this; low means "ask") and **lock-in** (`one-way`: public
once released or once cited; `costly`: a format or code rewrite; `cheap`: a setting or policy).
Questions are ranked by risk, then by how unsure the agent is, then by lock-in.

## Decided by you (7)

- **SG-IDEN-02 Ids that collide across branches.** The main branch (by default the repository's
  default branch: `main`, else `master`) is the source of truth; ids made elsewhere are provisional
  and renumbered on merge; a collision stops the merge; `init` says so and offers a hook where git
  does not catch it. The agent added details to review: git already reports the common case as a
  conflict, and `origin/HEAD` is read first.
- **SG-STOR-01 The file format.** JSON, one file per item.
- **SG-RUST-03 Drift on a Rust symbol.** A change to its tokens, as 0.6.0: formatting, comments,
  doc comments and lint levels do not drift.
- **SG-RUST-01 Any language.** Rust ships; the configuration picks the profile per set of files
  (`.rs` reads as Rust by default); a user can add a profile for another language (how: SG-RUST-06).
- **SG-RUST-06 Parsers per file type.** A map of file types to parsers: bytes, built in (Rust only,
  ignoring what rustfmt changes) or a custom program over stdin and stdout. `.rs` defaults to Rust,
  the rest to bytes. Proposals to review in the item: extensions as keys, no daemon, a trust step,
  a cut-off.
- **SG-GRND-07 Deferral and "later" are two things.** "Later" is a state; a deferral waits on one
  act for an item in any state.
- **SG-GRND-09 Events.** What spottor sees in the spec, and named events fired by hand, each with a
  backstop. Your concern (who remembers to fire one) has the agent's answer to review in the item.

## Decide now (5)

1. **SG-RUST-07** Does spottor run a formatter before it hashes: as a filter per file type (never
   writing files), in place on the anchored files, over the whole repository, or not at all? (new,
   from your idea; costly, low confidence)
2. **SG-COND-01** How much of 0.6.0's conditions spottor keeps: all, a checklist per spec and area,
   the spec level only, or none? (costly, low confidence)
3. **SG-BOOT-02** How this spec moves from 0.6.0 to spottor: a one-off converter, by hand, or an
   `import` command? (one-way)
4. **SG-RUST-02** How spottor tells test code from product code: from each file alone, from the
   crate's module tree (as 0.6.0), or by asking the compiler? (costly)
5. **SG-VIEW-04** Which speed spottor promises: tight targets now, looser ones now, or none until
   measured? (low confidence)

## The automation session (8, led by you)

No suggestions are shown for these: the agent's options go into the batch files before you answer
(F11). SG-AREA-02 (is automation an area), SG-AUTO-01 (the rungs), SG-AUTO-02 (what carries a mode,
who wrote it), SG-AUTO-03 (the setup, first and over time), SG-AUTO-04 (the agent's own choices,
graded), SG-AUTO-05 (risk, nested), SG-AUTO-06 (autonomy against cost), SG-AUTO-07 (disagreement
and check-ins).

## Quick review (35)

Worth a closer look, in this order:

1. **SG-IDEN-01 The id grammar**, with ids for user groups and reports. (one-way)
2. **SG-LANG-05 Statement shapes by kind:** needs written as "A developer can…", not "The tool
   SHALL let…". Rewrites the 30 needs. The agent is least sure of this one among the reviews.
3. **SG-LANG-04 The subject of a statement:** the product by its proper name, systems declared.
4. **SG-CLI-01 The commands:** about twenty, down from forty; what merges and what goes.
5. **SG-CLI-04 Lint levels in the configuration** (F42), as Cargo's `[lints]`.
6. **SG-STOR-02 The layout of a spec.**

The rest, by file: areas (01), language (03), grounds and deferral (04), content (05), identity
(08), storage (09), CLI (10), views (11), verification (12), bootstrapping (13), guidance (15),
model (16).

## Later (3)

SG-CLI-08 (a command that installs hooks; the collision hook of SG-IDEN-02 comes forward),
SG-CLI-09 (adopting existing code), SG-ACTV-06 (opening a view as activity, back by 2027-01-25).

## Written by the agent without asking (42)

Each follows from a ruling already made (cited in it). Skim the titles in the viewer; open one only
if a title reads wrong.

## What happens next

You decide the seven, lead the automation session, and skim the reviews. The agent then writes
everything as spec items, in the build order of SG-BOOT-01, marking each with the mode it was
written at, and the `auto` ones as the agent's own choices.
