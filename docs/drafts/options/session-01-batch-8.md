# Session 1, batch 8: the agent's options and recommendations, committed before nikessel answers

Unranked in the conversation. The recommendation is written here first (F25).

## Q1. "Nothing that is not deterministic" against claims that fall due (NG2, F33)

The need "claims are checked again" reports a claim once its review date passes. That report
depends on today's date, so the same spec and content give a different report tomorrow.

- **A.** Today's date is an input to a check, like the files: read from the clock by default, and
  settable (`--today`) so a run can be repeated exactly. Determinism means: the same files and the
  same date give the same report.
- **B.** The date comes from git (the last commit's date), so a report depends only on the
  repository.
- **C.** Due claims are left out of `check` and reported only by a command of their own.

**Recommendation:** A. B stops a claim from falling due in a repository nobody commits to, which
is exactly when a claim goes stale unnoticed; C hides due claims from the one command everyone
runs. The size-and-time data in spottor's own index is not an input in this sense: it only
decides what is hashed again, never what is reported.

## Q2. Where determinism is stated

- **A.** In the non-goal, as nikessel worded it ("nothing that is not deterministic").
- **B.** Split: the non-goal says no network access; a requirement says the same inputs (files,
  configuration, date) give the same report.

**Recommendation:** B. By F16 a non-goal names something not built. Determinism is something
spottor must do and a test can check, so it is a requirement; the non-goal keeps the network, the
part a builder could reach for.

## Answers (2026-11-24)

- **Q1:** times and triggers are fine; the rule is "nothing potentially unreliable", not
  "nothing non-deterministic". The clock is an input; tests set it. Same as the recommendation (A)
  in substance; no `--today` flag was asked for.
- **Q2:** B. Same as the recommendation.

Also changed in the same answer: N13 merges into N12 (on the agent's batch 7 reason), and
`check --fix` has no `--allow-dirty` flag at all (F31).
