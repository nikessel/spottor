# Session 2, batch 11: the activity log

Topic: nikessel ruled a manual toggle for when the human is active, configurable and optionally
enforced, with the log in git but not as one file growing on every commit (F46). This batch asks
what the rulings left open. nikessel answers first (F25). The facts are in F46 and
`evidence/research-02-time.md`.

Facts on storing a log in git:

- Every commit that changes a file stores the whole new file as a loose object; `git gc` later
  packs the versions as deltas. A test with one file appended 1000 times: 68 KB of file, 12.2 MiB
  loose, 282 KiB packed (F46).
- The same holds for a directory: a commit that adds a file to a directory writes a new tree
  object listing every entry in it, so one flat directory of many small files grows the same way.
  Nesting by date keeps each tree small.
- Two branches that both append to the end of one file conflict on merge, unless the file has the
  `merge=union` attribute, which keeps both sides' lines.
- git also holds data outside the working tree: notes (`refs/notes/…`, attached to commits) and
  any other ref (such as `refs/spottor/activity`). Neither is pushed or fetched unless configured.

## Q1. Where the log lives in git

- **A. One small file per period,** under a directory nested by date (`activity/2026/11/25/…`).
  Each commit adds files and never rewrites one; no merge conflicts.
- **B. One file per day (or per person and day),** appended within the day, with `merge=union`.
  The rewriting is bounded by a day's length.
- **C. Its own ref,** outside the branch's tree, with its own commits. Never in a diff of the spec;
  needs push and fetch configured, and is easy to lose on a fresh clone.
- **D. Kept out of git until a cut-off, then committed in batches,** e.g. one file per week.

**Recommendation:** A. No file is ever rewritten, branches never conflict, and the date nesting
keeps trees small. The cost is many small files, which a log of a few periods a day can bear.

## Q2. Whether active is one state or one per spec

nikessel works in several sessions at once, on different repositories.

- **A. One state per spec (or repository):** toggling on in one does nothing to another.
- **B. One state per human, across everything;** each period names what it was spent on.
- **C. Per spec, and turning one on turns the others off,** so periods never overlap.

**Recommendation:** C. Overlapping periods would count the same minutes twice, which breaks the
statistics F46 wants. But the toggle then runs on nikessel's machine, while each spec is in a
container, so turning the others off needs something that reaches every container.

## Q3. What a period records

- **A. Only start, end and who.**
- **B. Also what it was spent on:** an area or items, given with the toggle or inferred from what
  was changed during the period.
- **C. Also how it was measured:** toggled, corrected afterwards, or inferred, so statistics can
  weigh them (F45).

**Recommendation:** A with C. The research found that what is touched says little about what the
time was spent on (6 of 49 commits touched item files); attribution can be added once the log
exists.

## Q4. A period left open

A toggle forgotten "on" overnight would count hours never worked.

- **A. A period longer than a set limit is cut** at the limit and marked as cut.
- **B. It is flagged** for the human to correct, with the transcripts as a guide.
- **C. Nothing;** the human corrects it by hand.

**Recommendation:** A with B: cut at a configurable limit, and reported for correction.

## Q5. What enforcement refuses

When enforced, a change at a mode other than autonomous needs the human to be active.

- **A. Only writes of items and their links;** reads and checks are never refused.
- **B. Writes, and `ack` and `review`,** since they record that a human looked.
- **C. Everything but the toggle,** when no one is active.

**Recommendation:** B. `ack` and `review` are exactly the records that claim a human was there.

## Answers (2026-11-25)

- **Q1:** the log is part of the spec, in its git history. One file appended to is the clean way,
  and is kept unless it proves to be a problem; if it does, the agent finds another layout.
- **Q2:** active is one global state for the human. A period does not say what it was spent on;
  that is inferred from git history, from what was written during it.
- **Q3:** a period is only a time window: active or not. Who it was may be added later. What it was
  spent on and how it was measured are wanted, but cannot be had automatically, and asking for them
  would add churn.
- **Q4:** a configurable timeout, 30 minutes by default (a dictation over half an hour is rare),
  and it may be turned off. Toggling on while already active resets the timer; that is how a
  period is extended. The guidance says that thinking counts as active (looking at the spec,
  thinking without saying anything), and that toggling off explicitly is always better than
  waiting for the timeout.
- **Q5:** reads and writes alike: reading is as much an activity as writing. Anything the tool
  does, or says is done, with a human's cooperation is warned about or refused while that human
  is not active; warn or refuse is configuration.
- **Against the recommendations:** Q1 differs (one file, not one per period); Q2 is close to C in
  effect (no overlap), but global, not per spec; Q3 drops C; Q4 replaces cut-and-flag with a timer
  that a toggle resets; Q5 goes past B to reads.

## Follow-up (2026-11-25)

"Global" meant not tied to an area. nikessel, on the facts given after the answers:

- **One repository, several specs.** The repository may hold several specs. A file in the git
  directory, beside spottor's index, says which spec is being worked on. The index is keyed by
  spec, since one repository can hold several.
- **Working on a spec not marked as the one worked on** is refused, or marks it automatically, by
  configuration.
- **Several branches or containers on one spec** are expected (different areas, or the same area
  in two containers), so activity logs are merged. Periods that overlap say the human was in two
  places at once: ideally a merge conflict; if git cannot do that, spottor reports it as a warning
  or refuses, and it is fixed there.
- **Q5 revised:** writes only, for now. A read cannot be told apart from the agent's, and the agent
  must be able to work while the human is away in autonomous mode. Reads come back if there is a
  good way to tell a human's read.
- **Q3 revised:** a period records whether it was switched off explicitly or ended by the timeout.
  This is crucial.

## Follow-up 2 (2026-11-25)

- **Which specs a run covers works like cargo:** inside a spec's directory, only that spec; at the
  root of the repository, every spec found below. A run covers the specs at or below where it is
  run. The agent's reading, to confirm: inside a subdirectory of a spec (such as its `needs/`),
  the run covers the spec that holds it, as cargo finds the manifest above it.
- The file naming the spec being worked on stays in the git directory.
- A check is a read, so the spec worked on and the activity rules do not hold it back (the agent's
  reading of "writes only").
- **Deferred:** the rendered views (`serve`, the generated pages). Noted for then: opening a view
  could count as the human's activity, or be refused while the human is not active. Comes back
  with the views topic (plan session 12), and at the latest on 2027-01-25, as F44.
