# Session 1, batch 7: the agent's options and recommendations, committed before nikessel answers

Q1 is a joint brainstorm, so its list is shown openly in the conversation; the agent's pick of
which to keep is sealed here (F25). Q2 and Q3 are unranked in the conversation.

## Q1. Non-goals: what a builder would likely build unasked (F16)

Each candidate with the agent's estimate of how likely a builder is to build it unasked, and why.

1. **Enforcing the autonomy setup on the agent** (refusing an item written past the human's
   level). Very likely: the old tool did it with ceilings, and "track, don't enforce" (F6) runs
   against a builder's instinct to enforce what it records.
2. **A daemon, file watcher or language server, for speed.** Likely: N25 (fast enough to run on
   every edit) invites a resident process as the obvious way to be fast.
3. **Network access:** fetching linked pages, checking URLs, update checks. Likely: "any content"
   (N16) invites URLs, and links are deferred, not designed (F21).
4. **Running the tests or the build** to prove that something enforces a requirement. Likely once
   enforcers are designed (session 5): "is this test real?" is answered most simply by running it.
5. **Rename detection beyond git's** (similarity heuristics, tracking plain moves). Medium: F28
   says do no better than git.
6. **Asking an LLM** to judge a statement's meaning or quality. Medium-low: the tool serves agents,
   but nothing in the needs calls for a model.
7. **Generating code, tests or stubs from requirements.** Medium: spec-first tools invite it.
8. **Re-adding the old tool's dropped parts:** waivers, measurements, conditions, server, lenses,
   HTML. Medium, if the builder reads the old tool as prior art.
9. **Merging concurrent edits** to spec files beyond what git does. Medium-low.
10. **A minimum-version pin** in the config. Low-medium: decided against (F29).
11. **Syncing with issue trackers,** an editor or GUI, natural languages other than English, items
    shared across repositories. Low.

**Recommendation:** keep 1, 2, 3 and 4 as non-goals. They are likely, and each comes straight
from a need or design choice that invites it. 5 is better a requirement (renames are found as git
finds them). 8 and 10 are rejected options, which belong to decisions (F16). 6, 7, 9 and 11 are
not likely enough to need saying.

## Q2. N13 ("a report of change can be trusted")

- **A.** A need of its own.
- **B.** Folded into N12 (the spec and the content it governs stay in step), as a requirement
  that a shift or a rename is not reported as a change, with the reason in N12's rationale.
- **C.** Folded into N21 (a check never passes on a misread file).

**Recommendation:** B. The why is N12's: a report that fires when nothing changed gets
acknowledged unread, and then a real change slips through. N21 is about spec files, not content.

## Q3. `check --fix` on a working tree with uncommitted changes (F31)

- **A.** As clippy: refuse unless `--allow-dirty`.
- **B.** Never refuse; list each change made.
- **C.** Refuse only when a spec file the fix would write has uncommitted changes, unless
  `--allow-dirty`; list each change made.

**Recommendation:** C. The risk clippy guards against is a fix mixed into the user's own edits so
neither can be undone apart. Fixes write only spec files, and content is the part an agent
usually has dirty, so A would refuse most runs and teach `--allow-dirty` as a habit. C guards the
real case, a migration over half-edited spec files, and rarely gets in the way.

## Answers (2026-11-24)

- **Q1:** only network access, as NG2, widened to "nothing that is not deterministic". Enforcing
  the autonomy setup is wanted where possible (F6); a daemon is a deferred need; running tests or
  the build is out of scope but not written down; the rest are too unlikely (F33). Differs from the
  recommendation (1–4).
- **Q2:** A, a need of its own, unless the agent has a good reason against. Differs from the
  recommendation (B).
- **Q3:** A, as clippy, because agents know it. Differs from the recommendation (C).
