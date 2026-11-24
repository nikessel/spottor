# Session 1, batch 6: the agent's options and recommendations, committed before nikessel answers

Unranked in the conversation. The recommendation for each is written here first (F25), to be
revealed after nikessel answers.

## Q1. Where the reviewed hash lives, against spottor's own index (F28)

Two different hashes are in play: the hash of an anchor's content when it was last reviewed, and
the hash of that content now.

- **A.** The reviewed hash is in the spec files, committed. spottor's own index holds only current
  hashes and can be rebuilt from the content at any time.
- **B.** Both are in spottor's own index.

**Recommendation:** A. The index is not cloned (git's own is not either), so under B a clone, a
colleague or CI would have no record of what was reviewed, and every anchor would look unreviewed
or fail. Under A, losing the index costs one rehash. "Durable" then means kept between runs for
speed, not needed for correctness.

## Q2. Where spottor's own index lives

- **A.** In the git directory of the working tree: `.git/spottor/` in a normal clone, and the
  worktree's own git directory in a linked worktree.
- **B.** In the working tree, under a name git ignores by a rule spottor writes.
- **C.** Committed with the spec.

**Recommendation:** A. It meets nikessel's conditions (inside the repository, no ignore rule), it
is the pattern Git LFS, git-annex and rerere use, and size-and-time data belongs to one working
tree, as git's index does. C would commit data that is only true on one machine.

## Q3. A rename, once found (F28)

Found the way git finds an exact rename: a path gone and a new path with the same blob hash, once
staged or committed.

- **A.** `check` reports the anchor as moved, and `fix` rewrites the anchor's path.
- **B.** No rename handling: the old anchor reports missing content and the new file is unanchored.
- **C.** `check` follows the rename in its own index and says nothing, and the spec's path is
  updated at the next write.

**Recommendation:** A. It matches relocated ranges: `check` reports, `fix` writes. B makes every
`git mv` a broken anchor to repair by hand; C leaves a spec file naming a path that no longer
exists.

## Answers (2026-11-24)

- **Q1:** A. Same as the recommendation.
- **Q2:** A. Same as the recommendation.
- **Q3:** A. Same as the recommendation.
