# 08. Identity and change over time

Ids, renames, deletion and comparing against a base. Rulings so far: ids never reused, tombstones
and retired items in hidden files (F10, MODEL-D004, D005), a change in meaning gets a new id (F18),
`rephrase` replaces `edit` (F18), ids final only on the main branch (SG-IDEN-02).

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
- status: ruled 2026-11-25
- risk: high
- confidence: low
- lock-in: one-way

**Ruled:** one branch is the source of truth for ids, by default the repository's default branch.
An id made on any other branch is provisional until the branch is merged into it, and if it
collides there, the branch's item takes the next free number. A collision stops the merge, as a
merge conflict does.

**The question was:** two branches each add a requirement to MODEL, and both get `MODEL-R007`.
What happens when they meet?

The ruling in full (nikessel, 2026-11-25):

- **The main branch** is set in the configuration. Its default is the repository's default branch,
  found locally: `main` if it exists, otherwise `master`. Asking GitHub (or any remote) is out of
  scope.
- **A spec can be written on any branch.** An item made there (a need, a requirement, any kind) is
  not final until it is merged into the main branch, since its id may still change.
- **On a collision,** the item from the branch being merged gets the next free number; the one
  already on the main branch keeps its id.
- **`init` says so** when it sets up a spec, and asks which branch is the main one, showing the
  default it found.
- **A merge with colliding ids is refused,** ideally by git itself as a merge conflict. If git does
  not catch a case, `init` asks the user whether to install a git hook that does.

**Added by the agent** (proposals, for you to review):

- **Git catches the common case by itself.** Tested with git 2.56: since each item is its own file
  named by its id (SG-STOR-02), two branches that add `R007.json` give `CONFLICT (add/add)`, in a
  merge and in a rebase alike, and GitHub marks the pull request as conflicting. Both versions sit
  in git's index during the conflict, so spottor can read them.
- **A command resolves the conflict** (name open, e.g. `spottor renumber --collisions`): run during
  the conflicted merge or rebase, it keeps the main branch's item at the id, gives the branch's
  item the next free number, and rewrites every mention of it on the branch's side.
- **Where git does not catch it:** an id that is a file on one branch but appears only inside a
  shared file on the other (a retired item or a tombstone in `.retired/`, the old id of a moved
  item). `check` reports any id held twice as an error, whatever the layout. The hook is for
  these: `pre-merge-commit` (runs when git finishes a merge with no conflict) and `pre-push`, both
  running `spottor check`.
- **A merge made on GitHub runs no local hook,** so `init` also prints the CI step that runs
  `spottor check` on a pull request (GitHub checks out the merged result for it).
- **The main branch, found locally, first from `origin/HEAD`:** `git clone` records the remote's
  default branch there, with no network call. Then `main`, then `master`. (This repository has
  `origin/HEAD` pointing at `origin/main`.)
- **The next id is computed, never stored:** the highest id ever given in the area (live, retired
  or moved) plus one. A stored counter would conflict on every merge, collision or not.
- **SG-CLI-08** (installing hooks, put off until later) comes forward for this one hook.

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
