# Session 1: the agent's suggested needs for spottor (v2)

nikessel asked for these on 2026-11-23. v2 splits the first draft by why and how (F15): a need says
why something matters to a user; the mechanisms that crept in are now requirement candidates
under the need they serve. Suggestions to go through together, in plain wording; each goes through
the controlled language when it becomes an item. `spottor SHALL` is a draft form (F13).

Sources in brackets: an old need by number, a finding (F), or the first draft's number (vN).

## A. Understanding and ownership

- **N1. A developer can explain the software and defend it.** spottor SHALL let a developer say,
  from the spec, what the software does, why, and why each decision went the way it did. [F4,
  purpose, v1, v10]
  - *Req:* each decision records each rejected option and why it lost.
- **N2. The human decides how far the agent goes.** spottor SHALL let the human set how much of
  the spec and the code the agent decides. [026, F1, F8, v2]
  - *Req:* a default for the spec and for each area or kind of item, recorded before the first
    item; either can change later.
  - *Req / guide:* the agent's options are recorded before the human answers (v6, F11), with the
    agent's recommendation (F25).
- **N3. Later, one can tell what the agent wrote.** spottor SHALL let an author see, for each item,
  how much of it the agent wrote, so the parts can be judged and compared later. [026, F6, v3]
  - *Req:* each item records its mode.
  - *Req:* a write that records a mode the autonomy setup does not allow is refused (F6).
- **N4. Care matches what is at stake.** spottor SHALL let an author put more care where an error
  costs more. [F6, v4]
  - *Req:* risk recorded per spec, per area relative to its spec, per requirement relative to its
    area.
- **N5. The human keeps knowing what was built.** spottor SHALL help the human keep knowing what
  was built and why, as the work goes on. [F5, v5]
  - *Req:* the tool tells the agent when the work since the last check-in calls for another.

## B. Decide before building

- **N6. Decisions come before the content that carries them out.** spottor SHALL let an author
  decide and specify before anything is built. [013, v7]
  - *Req:* a requirement may be in force before anything meets it, as the intended way of working.
- **N7. A reader can tell built from planned.** spottor SHALL let a reader tell which requirements
  something meets and which nothing meets yet. [013, 017, v8]
  - *Req:* each requirement in force that nothing meets is shown and counted.
- **N8. A reader knows how far to trust each item.** spottor SHALL let a reader see what each item
  rests on. [004, v9]
  - *Req:* evidence, assumptions with their likelihood, and decisions are shown per item.
- **N9. A commitment is never on unstated weak grounds.** spottor SHALL let an author commit to a
  decision only on a solid basis, or with the risk accepted on the record. [F24, v12a]
  - *Req:* a decision without solid grounds records that no better basis can be had, or that the
    risk is accepted.
- **N10. A claim that the world falsifies is checked again.** spottor SHALL bring a claim back for
  review when it may have stopped being true, though no file changed. [006, v11]
  - *Req:* a claim past its review date is reported.
- **N11. A builder adds nothing unwanted.** spottor SHALL let an author stop a builder from adding
  what it would likely add unasked. [005, F16, v12]
  - *Req:* non-goals are recorded.

## C. Spec and content in step

- **N12. The spec and the content it governs stay in step.** spottor SHALL make sure that the spec
  and the content it governs do not go apart unnoticed, and SHALL report a change only where the
  governed content changed. Both halves are one aim: reports match what actually changed. A report
  that fires when nothing changed gets acknowledged unread, and then a real change slips through.
  [001, F21, v13, v14, v15; N13 merged in, 2026-11-24]
  - *Req:* content changed since its item was reviewed is reported.
  - *Req:* an item changed since its content was reviewed is reported.
  - *Req:* a change to an item reports each item that rests on it.
  - *Req:* text added before an anchored range is not reported as a change (relocation, F21).
  - *Req:* a report names each anchor that changed (F28).
  - *Req:* spottor's hashes of content equal git's, filters included (F28).
  - *Req:* the author chooses what content is compared: the working tree (default), the index, or
    the last commit (F28).
  - *Req:* spottor's inputs are the local file system, the git repository, its configuration and
    the clock, and nothing else that could fail or vary for reasons outside the repository. Tests
    set the clock and use temporary file systems (F33, NG2).
- **N14. Nothing goes unspecified unnoticed.** spottor SHALL show an author the content that no
  item governs. [016, v16]
- **N15. Whoever changes content finds the spec about it.** spottor SHALL lead a person or an agent
  from a file to the items about it. [018, v17]
- **N16. Any content can be specified, not only code.** spottor SHALL let an author govern any
  content: code, documents, or any other file. [010, F14, v18]
  - *Req:* an anchor names a directory, a file, a range of lines, or a named part of a file in
    each supported language. No links for now (F21).
  - *Req:* an item's anchors compose: it governs the union of what they name (F28).

## D. Precise text

- **N17. Items are written right the first time.** spottor SHALL make sure the agent writes each
  item by the spec's rules. [007, v19]
  - *Req:* the rules and the way of working are shown before the agent writes an item, starting
    with the autonomy setup (F1).
- **N18. Each statement reads one way.** spottor SHALL let a reader read each statement in one way
  only. [008, v20]
  - *Req:* each word keeps one meaning in a spec.

## E. Identity and change

- **N19. A citation stays correct.** spottor SHALL keep each citation of an item pointing at what
  it meant when it was made. [002, v21, v22, v23]
  - *Req:* an id is never given twice, even after deletion.
  - *Req:* `rephrase` changes the wording, never the purpose.
  - *Req:* a change of purpose is a new item under a new id, with a reason.
- **N20. The spec holds what matters now, without losing what came before.** spottor SHALL keep
  the main spec to what is live, and keep what was retired. [F10, v24, v25]
  - *Req:* an item can be deleted with a reason, leaving a tombstone.
  - *Req:* retired items (one concept: tombstones, superseded, later others) leave the main files
    and are still read.

## F. Files and versions

- **N21. A check never passes on a misread file.** spottor SHALL never pass a check because it
  read a spec file wrong or in part. [012, v26]
  - *Req:* a malformed spec file, for example a half-finished merge, is reported, not partly
    loaded.
- **N22. A spec is usable without spottor.** spottor SHALL let other programs and people read a
  spec without spottor. [019, v27]
  - *Req:* files that common parsers read and that read clearly in a diff.
- **N23. It fits any repository's layout.** spottor SHALL fit the layout of any repository, large
  ones included. [015, F19, v28, v29]
  - *Req:* works in any directory; several specs in one repository.
  - *Req:* configuration cascades from the current directory to the top of the repository.
  - *Req:* a directory holds its config as `spottor.toml` or `.config/spottor.toml`, not both
    (F19).
- **N24. An upgrade never silently breaks a spec.** spottor SHALL let an author upgrade spottor
  without breaking or losing a spec unnoticed. Applies from the first release (NG1). [020, F17,
  v30–v34]
  - *Req:* semantic versioning from 0.1; each format change marked compatible or breaking.
  - *Req:* the spec records the version that last wrote it.
  - *Req:* a binary older than the version that last wrote the spec refuses (F29).
  - *Req:* a version gap the tool cannot read across is reported before the spec is read.
  - *Req:* automatic migration where possible; guided steps with the human where not.
- **N24a *(deferred)*. A newer spec is read when nothing breaks.** spottor SHALL let a binary read
  a spec written by a newer version when no breaking format change lies between them. Deferred
  until nikessel's type schema crate is available (F29).

## G. Use

- **N25. It is fast enough to run on every edit.** spottor SHALL run fast enough that an author
  runs it on every edit, push and hook. [021, F12, v35]
  - *Req:* a time on a spec of a set size (session 12).
  - *Req:* each file is read from disk at most once per run, apart from what it writes (v35a).
- **N25a *(deferred)*. It stays fast on a very large repository.** spottor SHALL keep its answers
  fast on a repository with very many files, for example by a resident process that watches them,
  as git's optional file-system monitor does. Deferred: likely wanted later, and a lean binary with
  git-style caching comes first (F33).
- **N26. It does not flood its caller.** spottor SHALL give its caller no more output than it can
  use. [F22]
  - *Req:* output past a set length goes to a file, and the path is printed (v35b).
- **N27. Existing content can be specified.** spottor SHALL let an author write a spec for content
  that already exists. [027, v36]
  - *Req:* each item read from existing content says where from.
- **N28. A person reads the whole spec.** spottor SHALL let a person read a spec end to end as
  documents. [022, v37]

- **N29. A run cut short never breaks a spec.** spottor SHALL NOT leave a spec file broken or in
  part when a run stops before it finishes. [batch 10, F35; NEED-030]
  - *Req:* each file is written beside the old one, synced, and renamed over it.
  - *Req:* a run that writes takes a lock file, and refuses at once when another run holds it,
    naming the lock; a stale lock is reported with how to remove it.
  - *Req:* a broken entry in spottor's own index is dropped and hashed again.
  - *Req:* a run can be told to hash every file, ignoring file times (the clock-jump blind spot).

## Non-goals so far

- **NG1. No compatibility on disk before the first release.** Until spottor is published on
  crates.io, it reads only files that its own build writes. [F23]
- **NG2. No network access.** spottor does not reach the network, for links, updates or anything
  else: nothing whose result could fail or vary for reasons outside the repository. The inputs it
  does use are a requirement under N12. [F21, F33]

## Dropped

003 (one reason per requirement), 009 (waivers), 011 (conditions), 014 (measurements), 023–025
(server, lenses, password).
