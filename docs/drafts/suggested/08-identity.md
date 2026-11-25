# 08. Identity and change over time

Ids, renames, deletion and comparing against a base. Rulings so far: ids never reused, tombstones
and retired items in hidden files (F10, MODEL-D004, D005), a change in meaning gets a new id (F18),
`rephrase` replaces `edit` (F18).

## SG-IDEN-01. The id grammar
- kind: decision
- area: MODEL
- triage: review
- risk: medium
- confidence: medium
- lock-in: one-way

As 0.6.0 for the kinds it has: spec-wide `NEED-001`, `WONT-001`, `DIM-001`; in an area
`AREA-R001` (requirement), `-D` (decision), `-Q` (question), `-A` (assumption), `-S` (spike). New
kinds: user groups `GROUP-001` (spec-wide), reports `AREA-E001` or `EV-001` for a spec-wide one
(today's report names like `briefing-02-item-model.md` stay as their file names, and the id is what
items cite). Findings have no id (MODEL-D020).

## SG-IDEN-02. Ids collide across branches
- kind: decision
- area: STORE
- triage: decide
- risk: high
- confidence: low
- lock-in: one-way

`new` takes the next free number, so two branches (or two containers, which batch 11 expects)
that each add a requirement to MODEL both create `MODEL-R007`. Git merges the two files as one path
and conflicts, or, if the layouts differ, keeps both and the spec holds one id twice. Options:

- **A.** Keep sequential ids. `check` reports a duplicate after a merge, and `check --fix`
  renumbers the newer one, rewriting every mention and recording the old id. Ids stay short and
  ordered; an id cited outside the spec (a commit message) can be wrong for the branch that lost.
- **B.** Ids with a short random part (`MODEL-R7f3a`). No collision, no renumbering; ids lose order
  and are harder to say aloud (you dictate).
- **C.** Sequential ids allocated per branch from a range (a branch claims `MODEL-R100..199`).
  Orderly, but ranges are bookkeeping.

**Suggested:** A, since most work is on one branch per area and a renumber is mechanical.
**Why you:** the id is the one thing that cannot change once cited outside the spec.

## SG-IDEN-03. The name of the command that rephrases
- kind: decision
- area: CLI
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F18, F25

`rephrase` (working name) changes the wording or adds information without changing what the item
is for. Options first, as F25 asks for a name with little design in it: `rephrase`, `amend`,
`reword`, `revise`. Suggested: `amend`, since it also covers adding a rationale or a link, which is
not rephrasing.

## SG-IDEN-04. Move and renumber
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

`move ITEM AREA` gives the item a new id in the other area, rewrites every mention, and records the
old id so it still leads to the item and is never given out again. A plain renumber is the same
with the same area (it also serves SG-IDEN-02).

## SG-IDEN-05. Comparing against a base
- kind: decision
- area: CLI
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F20

`check --base REF` reports only what is new against the base revision. An error is matched across
the two by its code and its item, with renames and moves followed, so an error that only moved is
not new (F20).

## SG-IDEN-06. git is needed for history, not for checking
- kind: decision
- area: CONTENT
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

spottor runs in a directory with no git repository: it hashes content itself, with git's
algorithm. What needs history (`--base`, renames, the drift diff) needs git and says so when it is
absent.
