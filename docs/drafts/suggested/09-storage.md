# 09. Storage and formats

Layout, file format, writes and configuration. Rulings so far: atomic writes and a write lock as
git does (F35, DIM-001, DIM-002), malformed files never loaded in part (DIM-003), configuration in
`spottor.toml` or `.config/spottor.toml`, cascading (F19), a version record and `check --fix`
migrations (F17, F29), no compatibility before the first release (WONT-001), several specs per
repository and runs that cover the specs at or below where they run (batch 11).

## SG-STOR-01. JSON, one file per item, canonical form
- kind: decision
- area: STORE
- triage: decide
- risk: high
- confidence: medium
- lock-in: one-way

Options:

- **A. JSON, one file per item** (as 0.6.0): serde maps the types one to one, any program reads it
  (NEED-021), one item per file keeps merges small. Long prose is one escaped line, which is poor to
  read raw and to diff.
- **B. TOML per item:** multi-line strings read well raw; nested enums (status, level, grades) are
  awkward in TOML and serde's TOML is slower.
- **C. Markdown with a front-matter block:** the statement and prose read naturally on GitHub; the
  parser is two formats in one, and a hand edit can break either.

Canonical form either way: fields in the order of the type, two-space indent, a final newline,
`fmt` rewrites, `check` reports a file not in canonical form.

**Suggested:** A. The rendered views (NEED-029) are what a person reads; the files are for the tool
and for other programs.
**Why you:** the format is public from the first release (one-way), and you read raw files too.

## SG-STOR-02. The layout of a spec
- kind: decision
- area: STORE
- triage: review
- risk: medium
- confidence: medium
- lock-in: costly
- findings: F10

```
<spec>/spec.json            title, settings, version record, dimensions, shared reasons
<spec>/dictionary.json      spec terms
<spec>/groups/NNN.json      user groups
<spec>/needs/NNN.json  non-goals/NNN.json  dimensions/NNN.json  reports/NNN.md(+json)
<spec>/areas/CODE/area.json  dictionary.json  requirements/ decisions/ questions/ assumptions/ spikes/ reports/
<spec>/findings.md          loose findings (no ids); areas/CODE/findings.md per area
<spec>/activity.log         the activity log (batch 11), merge=union
<spec>/.retired/<kind>.json retired items and tombstones, one file per kind (F10)
<spec>/generated/           rendered views (SG-VIEW-02)
```

A report is a markdown file with a small JSON sidecar for its id, status and grade.

## SG-STOR-03. The write lock and the index live in the git directory
- kind: decision
- area: STORE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F28, F35

`.git/spottor/` holds the index (keyed by spec), the lock (refused at once, naming the lock; a stale
one reported with how to remove it), the parse cache and the file naming the spec worked on. In a
linked worktree, its own git directory.

## SG-STOR-04. A parse cache keyed by content hash
- kind: decision
- area: STORE
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F12, F33

Each spec file and each parsed source file is cached by its blob hash, so a run reparses only what
changed. The cache can be deleted at any time. This is the main lever for NEED-025 and NEED-026, in
place of a daemon (F33).

## SG-STOR-05. Hand edits are allowed and checked
- kind: decision
- area: STORE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A spec file may be edited by hand. `check` reports a malformed file and loads none of it, and
reports a hand edit that skips what a command would record (such as a revision) as an error with
the command that does it right. The guide still says to write through spottor.

## SG-STOR-06. Configuration keys
- kind: decision
- area: STORE
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F19, F42

`spottor.toml` sections: `[spec]` (where specs live, defaults such as the word limit and the wait),
`[lints]` (levels, SG-CLI-04), `[govern]` (fenced directories and exclusions, SG-CONT-06),
`[activity]` (tracking on or off, timeout, enforcement), `[compare]` (working tree, index or
commit, F28). Nearer files win, key by key.
