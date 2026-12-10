# The commands that write

Every command that writes goes through one transaction: it loads the spec, makes the change in
memory, checks it, and refuses the write if it adds an error. Each write records its date, its act,
its mode and its author. `--dry-run` shows the diff and writes nothing. This page gives the rules
of each such command; `spottor guide <kind>` gives the rules of each kind.

## init

- `init` sets a spec up in the directory where it runs; `new spec DIR` in the directory named.
  Neither sets one up inside another spec.
- Set the autonomy setup first: a ceiling and a working mode (`--ceiling`, `--work`). No item can
  be written before it. A write that names no mode records `autonomous`.
- Commit what `init` writes.

## new

- Read `spottor guide <kind>` before writing an item of a kind; `new <kind> --help` ends with its
  rules.
- `new check-in` records a check-in once the owner has answered, not before: `--asked`,
  `--answered` (their words, from memory), `--outcome`, and `--covers` with the ids it covers, or
  an area code for every live item of the area.

## amend

- `amend item ID` rewords or adds to an item, `amend area CODE` changes an area, and `amend spec`
  the spec's own settings. `new area` gives an area its first setup; after that it is amended.
- A write that loosens a limit on the agent (raises or unsets a ceiling, raises a working mode,
  lowers the risk of an area or a requirement, eases or drops a risk policy, eases the check-ins or
  turns them off, unlocks an item outside a release review) is refused unless it passes `--loosen`. Check with the owner first, and name the
  mode of their answer. Tightening needs no flag, at any mode.
- `amend item ID --locked WHY` records that users rely on a decision or a requirement as it is: a
  change to it then needs a release of the kind its lock-in names. Lock what the owner says is
  locked, each with its reason; `--unlocked WHY` takes a lock off (a loosening). `--lock-in RATING`
  corrects a rating; it never changes with time.
- `amend spec --policy LEVEL` sets the risk policy of a level: `--ceiling` and `--work` then apply
  to it, with `--lint KEY=warn|deny`, `--grounds`, `--owner-decides`, `--full-context`,
  `--checkins`, `--review-every` and `--release-review none|agent|owner`; `--unset FIELD` and
  `--unset-lint KEY` remove one, and
  `--drop-policy LEVEL` drops it.
- `amend spec --checkins-due-after N` turns check-ins on, or changes after how many uncovered
  items an area is due one; `--checkins-area CODE` names an area they cover, `--checkins-drop-area
  CODE` stops naming it, `--checkins-due nothing|note|warning` sets what due does, and
  `--checkins-off` turns them off.
- `--kind KIND` or `--context` puts a ceiling or a working mode on one kind of item, or on writes
  of context, rather than on the whole spec or area.
- Amend to reword or add to an item; the change of meaning shows in its revision, and the items
  that cite it come back for review.
- A rewording that changes the meaning is a new decision or a new requirement, not an amendment.
- Give `--wording-only` with `--text` or `--why` when the meaning stays: the citing items still come
  back, marked as rephrased, so their review is short.
- `--why CLASS:REASON` rewords why no stronger class can enforce a requirement. A reason many
  requirements share is written once: `--why test:@key --shared TEXT` adds it to the spec as `key`,
  and other requirements name it with `--why test:@key`.

## context

- Write an item's context in levels: `summary` (what it is and why it exists, in two or three
  sentences), `overview`, `detail`, `record`. Each level reads on from the one before; stop where
  the item needs no more. `spottor guide context` says what each level holds.
- Reference, don't repeat: never restate what the spec holds in a better form (the item's own
  fields, its writes and `on_behalf`, another item, a report). Give `--ref ID` for an item that
  explains something already, and `--quote ID=TEXT` when one sentence of a report is what matters;
  `check` holds the quote to it.
- When the context is due and still right, mark it current with `--reviewed` instead of rewriting
  it.
- A context is no part of the item's meaning: writing it changes no revision and brings nothing
  back for review.

## options

- Argue every option of a decision or a question at its best, at a similar length, each with its
  real gain and its real cost, and a shape where it changes data, a file, a command or code.
- The question and the options are shown before the answer while no owner has seen a decision:
  they must not reveal or hint at the choice. Why an option was chosen or rejected goes in
  `because`, specific to that option; who decided and when are in the writes, not in `because`.
- Every option that was weighed is an option, so the options are the record of what was weighed.

## link

- A link pins the revision of its target as it is now: link only what you have read.
- A later parent holds its own reason; a citation stays within the areas the item's area may depend
  on.

## unlink

- Unlink what the item no longer rests on, and say why in the context when the reason is not
  obvious.

## status

- Move an item through its lifecycle: proposed, active, later, retired. Retire with a cause:
  superseded by another item, deleted, answered, finished, abandoned or refuted.
- Accept an item only when its links are reviewed and its checks pass.

## review

- Review an item when it comes back: read what it rests on, then record the revisions it now rests
  on and its next review point.
- A review that only re-pins without reading is not a review.
- When the person you act for gives feedback on an item, record it for them with `--outcome agreed`
  or `--outcome changed` and a note of what was said; it joins the item's context. Record a review
  only for that person.

## defer

- Defer one act (decide, build, review, refine) to a point, with one sentence on why. To say an item
  is not wanted now, move it to `later` instead.
- Doing the act ends a deferral of it that came back: a move with `status`, or an edit of a decision
  or question, decides; anchoring a requirement as built in full builds it, and its area once every
  requirement in force there is built; a requirement created or linked under a parent refines that
  parent.

## fire

- Fire a named event when what it waits for has happened; whatever waits on it comes back.

## release

- `release VERSION` records a release, before it is tagged: the first takes the version the
  product is at; a later one must be the next patch, minor or major. It is refused while a locked
  item changed that it cannot carry, or whose change waits for a later planned release.
  `--dry-run` runs the check alone, and `--format json` prints one object for CI.
- `release plan VERSION` plans a next release; several may be planned. A write that changes a
  locked item aims the change at the smallest planned release that can carry it, or at the one
  `--release VERSION` names.
- Each release starts a review (`CHK-NNN`) of the items it ships that are not locked. Answer it
  with `release answer CHK-NNN --locked ID --unlocked ID --rerate ID=RATING|RISK`, and settle the
  rest with `--rest locked|unlocked`; `--rest unlocked` alone settles it in one write. Where a
  policy asks the owner to answer, record their answer at the mode they answered.

## move

- Move an item to another area or number; its old id keeps leading to it.

## term

- Define a term once, in the spec's dictionary or an area's, with its kind and inflections.
- A changed definition brings the items that use the term back for review; deprecate a term with
  its replacement rather than deleting it.

## word

- Add a plain word to the vocabulary only when it carries no meaning special to this spec; a word
  with a special meaning is a term.

## check

- `check` only reads, except with `--fix`: then it moves the anchors whose content moved to where
  it went, and writes nothing else. Read what `--fix` reports it moved, and review the anchors it
  could not place.

## fmt

- `fmt` rewrites spec files in canonical form and changes no meaning; run it after editing a file
  by hand.

## render

- `render` writes the markdown views from the spec, with a `.gitignore` that keeps them out of git;
  never commit them. Never edit a view by hand: the next render overwrites it.

## active

- Turn activity on when the owner starts working with the agent and off when they stop, so the time
  spent at each mode can be counted.

## anchor

- Anchor a requirement to the code that implements it once that code exists, and to the strongest
  enforcer there is: construction, then analysis, then a test, then inspection. A weaker class
  names why no stronger one can enforce this requirement in particular (`--why`).
- Anchor a requirement as built only once the code does all its statement says. When it does part,
  anchor what exists and add `--unbuilt TEXT`, saying what is missing; clear it with `--built` once
  the rest is built.
- After reading a drifted anchor's diff and finding the requirement still met, record it with
  `--review`; if the requirement is no longer met, fix the code instead.
- `--code-mode` names the mode the code was written at, when it differs from the mode of the write.
  The mode belongs to the code, once for all the requirements that name it: anchoring code that
  already has a record keeps its mode, so declare one only when you know how that code was
  written. Alone, `--code-mode` sets the mode of all the code the requirement names.
- Anchor a guard of a non-goal as `WONT-NNN/gN` (`N` counting from 1) to what fails when a builder
  adds what it names; it takes `--enforcer`, `--remove`, `--review` and `--code-mode` only.
- A lint enforcer holds only while its lint is denied or forbidden: in the manifest's `[lints]`
  (`lint:clippy::NAME`), or, for a dylint lint, by a deny line in the crate root,
  `#![cfg_attr(dylint_lib = "LIB", deny(NAME))]`, anchored as `FILE::lints::LIB::NAME`.
- Type a selector as the shell sees it: a path is read from the directory where spottor runs, so
  a path the shell completed names the same file.
