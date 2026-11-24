# Session 1, batch 5: the agent's options and recommendations, committed before nikessel answers

Unranked in the conversation. The recommendation for each is written here first (F25), to be
revealed after nikessel answers.

## Q1. Where spottor's own index lives (F28)

- **A.** In the git directory, for example `.git/spottor/index`.
- **B.** In the user's cache directory, keyed by repository.
- **C.** In the working tree, ignored by git, for example `.spottor/`.

**Recommendation:** A. It sits beside git's own index, belongs to one clone, never shows in a diff
and goes when the clone goes. A linked worktree has its own git directory, and gix finds it. B
outlives the clone and needs cleaning up; C needs an ignore rule in every repository.

## Q2. Whether `check` may write spottor's own index

- **A.** Yes: it is a cache, not a spec file or a content file, and nothing a diff shows changes.
- **B.** No: only write commands update it, and `check` hashes from scratch where it has no entry.

**Recommendation:** A. `git status` refreshes git's index in the same way when it can take the
lock. Under B, every `check` in a hook rehashes every edited file. "`check` is read-only" should
then say: read-only for spec files and content files.

## Q3. Git's filters (F28)

Git hashes a file after its clean filters: line-ending conversion, `ident`, working-tree encoding,
and filter drivers such as Git LFS. The bytes on disk can then hash differently from git's blob.

- **A.** Apply the filters git would, through gix-filter, so spottor's hashes equal git's.
- **B.** Hash the bytes on disk, and never compare them with git's hashes.
- **C.** Apply the built-in filters only, and report a file with a filter driver as not supported.

**Recommendation:** C for now. Reusing git's hashes is only correct if spottor hashes the same
bytes, so B gives up the reuse. Filter drivers run programs that the repository's config names,
which `check` should not do unasked. LFS support can come later, as an option.

## Q4. What the version record holds (F29)

- **A.** The tool version only, plus a table in each binary of which versions broke the format.
- **B.** The tool version and a format version (major.minor), kept apart.

**Recommendation:** B. An older binary cannot know about breaks released after it, so only the
record can tell it. With a separate format version, two 0.x releases that did not change the
format still read each other's specs, even though NG1 means no compatibility is promised.

## Answers (2026-11-24)

- **Q1:** inside the repository, no ignore rule to maintain, never the user's cache directory.
  nikessel leans to the git directory but asked for facts (how git's index behaves on clone, and
  whether other tools do this) before settling.
- **Q2:** A, and writes are typed: a write that changes the working tree is a different type from
  one that does not, and a check command cannot write a file git tracks. Same as the
  recommendation.
- **Q3:** A: every filter git applies, so the hash is byte-identical to git's. Differs from the
  recommendation (C); the agent withdraws its objection, since `git status` runs the same filter
  drivers.
- **Q4:** neither for now: refuse. Proper compatibility comes later with nikessel's type schema
  crate, recorded as a deferred need.
