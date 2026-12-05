# Session 1, batch 4: the agent's options and recommendations, committed before nikessel answers

Unranked in the conversation. The recommendation for each is written here first (F25), to be
revealed after nikessel answers. Batch 3's questions 2, 3 and 5 were not answered and carry over
as Q3–Q5.

## Q1. What an anchor compares against when edits are not committed (F28)

- **A.** The working tree: what is on disk now, staged or not.
- **B.** The index: staged content only; unstaged edits are not seen.
- **C.** The last commit only.

**Recommendation:** A. An agent edits files without staging them, and N12 has to catch that edit
while the agent is still working, not at the next commit. B and C need only git's stored hashes,
but they let an edit go unreported until it is staged or committed. The cost of A: unchanged files
are found by the index's stat data, and changed ones are read and hashed. That is `git status`
work, done in gix by `gix-status` on top of `gix-index`, so "low-level crates only" grows by those
crates and the ones they pull in for ignore rules.

## Q2. The union of an item's anchors: one hash or one per anchor (F28)

- **A.** One hash over the union, in a fixed order (nikessel's answer, 2026-11-24).
- **B.** One hash per anchor; the item fires if any of them differs.
- **C.** Both: one per anchor, plus one over the union.

**Recommendation:** B. A and B fire on exactly the same changes, but with B:

- the report can say which anchor changed;
- relocating a range updates one record and leaves the rest alone;
- adding or removing an anchor does not change the record of the others.

Overlap (a file and a range in it) needs no union under B: each anchor fires on its own content.

## Q3. A binary older than the spec's version record (batch 3 Q3, F29)

- **A.** Warn and read on.
- **B.** Refuse.
- **C.** Refuse only when a breaking format change lies between the two versions; otherwise warn
  and read on.

**Recommendation:** C. A newer compatible format reads correctly in an older binary; a breaking one
may be misread, which N21 forbids. C needs the record to say which format version wrote the spec,
or a table in the binary of which versions broke the format. Before 1.0, every 0.x minor bump may
break, so C behaves like B until 1.0 unless format versions are kept apart from tool versions.

## Q4. Where `options` stops paying off (batch 3 Q2, F25)

A talk-through, not a choice. The draft boundary is in the batch 3 conversation: `options` pays off
for judgements of purpose or trade-off that the human will have to explain; it does not for answers
found by search or recall, where picking teaches as much as producing, and a wrong pick is cheap.

**The agent's view:** a name that carries design (retire against delete) is a design question
wearing a name, so it stays at `options`. A name with no design in it (spottor's crate name once
the meaning was settled) goes options-first.

## Q5. Where the audience advice lives (batch 3 Q4, F30)

Already revealed: the agent recommends both a README section and guide text read at `init`.

## Answers (2026-11-24)

- **Q1:** A by default, and configurable among A, B and C. Same as the recommendation.
- **Q2:** nikessel meant a git tree, not one hash over the union. With per-anchor entries this is
  C: one hash per anchor, plus the tree's hash over them.
- **Q3:** C. Same as the recommendation.
- **Q4:** left to the agent; recorded in F25.
- **Q5:** nikessel asked for more detail before answering.
