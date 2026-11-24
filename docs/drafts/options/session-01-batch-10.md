# Session 1, batch 10: the agent's options and recommendation, committed before nikessel answers

About working around toulmin 0.6.0, so the recommendation is given with the options (F25).

## Q1. The rendered view is blocked by the unanswered core dimensions

`toulmin render` and `toulmin html` refuse while the spec has errors. Its only errors are the
eight core dimensions 0.6.0 asks every spec to answer (clock jump, contention, CPU load, disk
full, malformed input, memory pressure, power loss, process crash). Conditions were dropped as a
feature of spottor (old need 011), but that is a different question from whether spottor itself
must survive, say, a crash mid-write. Session 7 settles what is left of dimensions.

- **A.** Answer all eight as open, with one shared reason: "Not decided: session 7 settles
  conditions and dimensions." Nothing is decided, the answers say so, and each comes due after
  the spec's wait (4 weeks) as a reminder.
- **B.** Exclude all eight, citing the dropped need. This decides that spottor ignores power loss,
  crashes and malformed input, which contradicts the need that a check never passes on a misread
  spec file.
- **C.** Answer none; the agent writes a plain markdown copy of the items for reading instead of
  the rendered view.

**Recommendation:** A. It records the true state (undecided) and unblocks the view nikessel reads
to activate items. B decides a robustness question by accident; C reads a view toulmin does not
check.

## Answers (2026-11-24)

- **Q1:** none of the options as put. spottor must survive a crash or power loss mid-write. The bar
  for every core dimension is what git does, unless that is very complex and out of scope, weighed
  by risk: spottor is not a database or a service, and a failed write is seen by the agent, which
  corrects it. Where spottor cuts a corner, the spec says so and why (F35). The recommendation (A,
  all open) changes: nikessel's answer decides now what A would have put off, and the agent agrees.
  **Done:** DIM-001 "Runs cut short" (process crash, power loss, disk full), DIM-002 "Concurrent
  runs" (contention), DIM-003 "Malformed files" (malformed input); clock jump, CPU load and memory
  pressure excluded with reasons. New need NEED-030: a run cut short never breaks a spec file.
