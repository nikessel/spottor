# Format changes the review pass left open

After the overnight build, four reviewers read the code. In seven places they found that the file
format, or the code that reads it, does less than the spec says, or lets in values that nothing
guards. Each one needs a change to the file format, or a ruling on whether to make one. So the
review listed them for nikessel instead of deciding them.

## RV-FMT-01. Which kinds of item record the terms they use
- about: LANG-R009, LANG-D008
- group: format
- lock-in: cheap
- risk: low

### Context
A **term** is a word or phrase whose one meaning is fixed by a dictionary (`dictionary.json` of
the spec, or of an area). A term's **revision** is a short hash of its kind and its definition. An
item is **due** when something it rests on has changed, so it comes back for review. LANG-D008
(taken by the agent for nikessel, high confidence) rules that each item records the revision of
each term its text uses, and that a new definition makes those items due. LANG-R009 says the same
for "each item that uses it".

An item comes due this way only if its file has a place for those revisions. In format 1.0:

- a requirement keeps them in `cites.terms`;
- a decision keeps them in `grounds.terms`;
- a need or a non-goal keeps them in a `terms` map.

An assumption, a question, a spike, a dimension and a user group have no such field. Their text is
still linted against the dictionary. What is missing is a record of which definition the text was
read against.

**Scenario.** This spec defines `author` as "The person who writes the items of a spec and edits
them later." GROUP-001 reads "The author of a spec, who designs software with spottor". MODEL-A001
assumes "The only users of spottor are its author, on projects where a bug in spottor costs
little." Someone runs `spottor term define author --definition "A person or an agent who
writes…"`. Every requirement and decision that uses `author` comes due. GROUP-001 and MODEL-A001
do not, though the group now includes agents and the assumption now claims something else.
MODEL-D021 cites MODEL-A001 by revision, so it does not come back either, because the
assumption's own text did not change.

**Size.** This spec has 2 groups, 3 dimensions, 1 assumption, 2 questions and no spikes. It has
138 requirements and 117 decisions. A spec that leans more on assumptions would feel the gap more.

**Related.** 0.6.0 recorded term use on requirements only. F43 asks for defaults that lean strict:
"a few false positives over one missed review". F23: no compatibility with older files is owed
before the first release, so a new field costs a converter run, not a migration. The warning L013
`unrecorded-term` (a term is used but its revision is not recorded) would cover any kind that gets
the field.

### Question
Which kinds of item should record the revisions of the terms they use, so that a new definition
brings them back for review?

### Options
- **A. Every kind with text.** Assumptions, questions, spikes, dimensions and groups each get a
  `terms` map. It is filled from their statement, question, aim, meaning or description on each
  write and review. `term define author` then brings back GROUP-001 and MODEL-A001 along with the
  requirements and decisions. **Gain:** LANG-D008 holds as written. One rule covers every kind, so
  no reader has to wonder which kinds are covered. **Cost:** a field on five more kind types, plus
  the converter and a test for each kind. On the first `check` after the change, L013 warns on
  each such item until it is reviewed once (8 items here). Each redefinition brings back more
  items.
- **B. The four kinds that make demands and rulings.** Requirements, decisions, needs and
  non-goals record terms. The other five kinds do not, and LANG-D008 and LANG-R009 are reworded
  to name the four. **Gain:** no format change, and fewer items come due for each redefinition.
  In a typical spec, the four kinds hold nearly all the text. **Cost:** a redefinition can change
  an assumption's claim or a group's members without anyone seeing it, and the decisions that
  rest on that assumption change with it. The spec carries a rule with exceptions. A decision
  nikessel has not seen is narrowed.
- **C. A notice when a term is redefined.** No new field. `term define` and `term deprecate` list,
  in their output, the items of the five kinds whose text uses the term. **Gain:** no format
  change. Whoever redefines the term sees what else to reread, at the moment it matters.
  **Cost:** nothing is recorded, so the notice is gone once the output scrolls past. A hand edit
  of `dictionary.json`, or a merge that changes a definition, prints nothing. The items never
  show as due.

### Chosen
- chosen: B
Requirements (`cites.terms`), decisions (`grounds.terms`), needs and non-goals (`terms`) record
terms. `recorded_text` gives no text for the other five kinds, so they record nothing and never
come due for a term. Needs and non-goals were added during the review (fidelity finding 17, batch
F), because a field on those two kinds fit inside the pass. The review left the other five
because a `terms` field on each of them is a format change. LANG-D008 and LANG-R009 still say
"each item". The spec therefore claims more than the code does until one of them changes.
Changing to A: a field on five types in `src/model/kinds.rs`, `recorded_text` and `pinned`
extended, the converter, and a test per kind. Existing files get the field on their next write
or review.
- code: `src/lang/terms.rs::recorded_text`, `src/review/due.rs::pinned`, `src/lang/terms.rs::record_terms`, `src/lang/terms.rs::stale_terms`, `src/lang/check.rs::term_records`, `src/model/kinds.rs::Need`
- tests: `tests/lang.rs::a_new_definition_makes_each_item_using_the_term_due`, `tests/lang.rs::a_new_definition_makes_a_need_using_the_term_due`, `tests/review.rs::a_changed_term_makes_each_item_using_it_due`

## RV-FMT-02. The mode record and writes to the shared vocabulary
- about: AUTO-R001
- group: format
- lock-in: cheap
- risk: low

### Context
The **vocabulary** is the list of plain words, outside any dictionary, that statements may use.
It is one JSON file, `{"words": [...]}`, at the path that `[spec] vocabulary` names in
`spottor.toml`. Here that is `docs/spec/words.json`, with 1,168 words. The dictionary defines the
vocabulary as the common words "that all specs use", so several specs in one repository may read
the same file. A word in a statement that is in no dictionary and not in the vocabulary is an
error (L001 `unknown-word`, LANG-D002).

A **mode** says how much the agent decided in a write: facts only, options, recommend, autonomous,
or unknown. AUTO-R001: spottor records the mode in each write. A write record (`writes` in an
item, in `spec.json` or in `area.json`) holds the date, the act, the mode and the author. A
**ceiling** is the highest mode the setup allows for a write, set per spec, area and kind. A write
above it is refused. `spottor term add` and `term define` are such writes, recorded in `spec.json`
or `area.json`.

`spottor word add` and `word remove` change `words.json`. That file has no field for a write
record. It also belongs to no single spec, so it has no single ceiling.

**Scenario.** An agent works under a ceiling of `options` (the human chooses). It writes "IF the
lock is stale, THEN spottor SHALL reclaim it." L001 reports that `reclaim` is unknown. One way out
is `spottor term add reclaim --definition …`, which is a write held to the ceiling and recorded.
The other is `spottor word add reclaim reclaims`, after which the statement lints clean. Nothing
in format 1.0 says who added the word or at what mode. Only git's history of `words.json` does,
one commit at a time.

**What nikessel said.** F47: decisions carry a mode, "and so does everything else". F45 wants an
honest record of how much the agent decided. Adding a word to the vocabulary is a small decision
about meaning: it says the word needs no definition.

**Why it is awkward.** When two specs read one file, a record needs a home and a ceiling: the
strictest of the readers' ceilings, that of the spec the command ran in, or none. `word remove`
already checks every spec that reads the file. 0.6.0 recorded modes on requirements only, and its
vocabulary had no history. F23: no compatibility is owed before the first release.

### Question
Should a change to the shared vocabulary be recorded with a mode and an author and held to a
ceiling, and if so, where is it recorded?

### Options
- **A. A history inside the vocabulary file.** Each word carries its own write records, for
  example `{"words": {"reclaim": {"writes": [{"date", "act", "mode", "author"}]}}}`. A removed word
  keeps a record of its removal. The ceiling is the strictest one of all the specs that read the
  file. **Gain:** the record stays with the word, whichever spec reads it. Later cost reports can
  count the words the agent added. **Cost:** a format change to the vocabulary file. The file grows
  (the converter writes 1,168 entries, each with a record of mode unknown). Removals need
  tombstones for their record to survive. A ceiling rule across specs has to be defined and
  tested.
- **B. A write in each spec that reads the file.** `words.json` stays a plain list. `word add`
  runs as a write in every spec that reads the file. Each spec records it in its `spec.json` as a
  setup write (act `amended`) with mode and author, held to that spec's ceiling. If any spec
  refuses, nothing is written. **Gain:** no new file format. It reuses the record and the ceilings
  that already exist. The human sees the write where they already look. **Cost:** the record says
  that a setup write happened, not which words it added (unless the write record gets a note
  field). One command writes several specs' files. A spec that starts reading the file later sees
  no history.
- **C. No record in the spec.** `word add` and `word remove` stay outside the write record. Git's
  history of `words.json` is the record, and AUTO-R001 is reworded to cover writes to a spec.
  **Gain:** nothing to build, and no ceiling rule across specs. The vocabulary stays the plain
  shared list its definition describes. **Cost:** an agent under a low ceiling can widen what
  statements may say, with no mode on record. F47's "everything else" gets an exception. Cost
  reports cannot count vocabulary changes by mode.

### Chosen
- chosen: C
`word add` and `word remove` write `words.json` directly, outside the write transaction. They take
the lock, refuse a removal that adds an error to any spec that reads the file, and print a diff
under `--dry-run`. They record no mode and no author, and they check no ceiling. The fidelity
review (finding 21) left this open because a record needs somewhere to live. The vocabulary is
shared and has no history field, so either the file format changes or each reading spec records
the write, and either way someone has to rule which ceiling governs a shared file. AUTO-R001 still
says "each write". Changing to A or B touches `word.rs` and `write/mod.rs` and needs a test for
the ceiling across specs. A also changes the vocabulary format and the converter.
- code: `src/cli/commands/word.rs::run`, `src/write/mod.rs::record`, `src/auto/ceiling.rs::<Limits>::mode_of`, `src/cli/commands/term.rs`
- tests: `tests/lang.rs::word_adds_and_removes_plain_words_and_refuses_a_removal_still_in_use`, `tests/auto_cli.rs::a_write_records_its_mode_and_its_author`

## RV-FMT-03. Whether an area has a lifecycle
- about: MODEL-R010, MODEL-D001
- group: format
- lock-in: cheap
- risk: low

### Context
An **area** splits a spec into parts (MODEL, LANG, VIEW, ...). Its file `areas/CODE/area.json`
holds the area's name, its purpose, the areas it may depend on, its risk, its autonomy setup, its
dimension checklist, its deferrals and its write records. A requirement always belongs to an area.
A decision, question, assumption, spike or report may belong to one.

The **lifecycle** is the set of states every item goes through: proposed, active, later (wanted,
but not now), and retired with a cause. MODEL-D003 gives every kind one shared lifecycle.
MODEL-R010: "spottor SHALL hold each item in one state of the one lifecycle." MODEL-D001 lists
twelve kinds of item, and area is one of them. In format 1.0, `area.json` has no `status`. So the
spec and the format disagree about areas.

**Scenario, an area that goes.** The spec viewer lives in a separate repository for now. Suppose
nikessel decides that spottor renders no views, so the VIEW area goes. Each of its requirements
and decisions is retired with a cause. `areas/VIEW/area.json` stays, with nothing in it that says
the area itself is done. The views keep a page for it. Other areas may still list it in
`may_depend_on`. The event `VIEW:built`, which fires once every active requirement of the area has
an implementation anchor, never fires, because the area has no active requirements left.

**Scenario, an area that comes.** An agent runs `spottor new area`. An item it created would stay
`proposed` until a human accepts it. An area has no such state, so it is in force at once.

**What exists without a status.** An area can be deferred as a whole (`deferrals` in `area.json`,
for one act: decide, build, review or refine). That covers "not now" for one act. Retired items
live in `.retired/<kind>.json` for the whole spec, not in the area's directory.

**History.** In session 2, batch 1, the agent offered "areas group items and are not items".
nikessel's answers listed the kinds without areas. In batch 3 nikessel ruled separately that areas
stay, to split a complex spec and to give each part its own words (F38). The written ruling of
MODEL-D001 counts the area among its twelve kinds, and its lock-in is `costly`. In 0.6.0, areas
had no status either.

### Question
Is an area an item that goes through the lifecycle, or a container whose items do?

### Options
- **A. A container, not an item.** `area.json` has no status. MODEL-D001 is reworded to eleven kinds
  of item, plus areas that group them, and MODEL-R010 then covers every item. "Not now" for an
  area is a deferral, and dropping an area means retiring its items. **Gain:** no format change.
  It matches 0.6.0 and keeps an area what F38 asked for: a way to split the spec and own its
  words, not a claim to review. **Cost:** a ruling marked `costly` is reworded. An area an agent
  creates is in force at once, with no `proposed` state. An emptied area stays in the views until
  someone removes it, and whether its directory may be deleted needs a rule of its own.
- **B. Areas share the lifecycle.** `area.json` gets a `status`, like any item: proposed, active,
  later, or retired with a cause. `spottor status` moves it. A retired area needs all its items
  retired, and its code is never given out again. **Gain:** MODEL-D001 and MODEL-R010 hold as
  written, with one set of states to learn (MODEL-D003). A human sees and accepts the areas an
  agent proposes. Views can hide retired areas. **Cost:** a format change to every `area.json`
  (10 here). Rules have to be written and tested for how an area's state bounds its items' states
  (an active requirement in a retired area, for example). The `later` state overlaps the area
  deferrals that already exist.
- **C. A state derived from the items.** No field. spottor shows an area as retired when every
  item in it is retired, and as proposed while every item in it is proposed. Views and the
  `built` event read that state. **Gain:** no format change and no new command. The state shown
  can never disagree with the items. **Cost:** an empty new area has no state at all. A human
  cannot retire an area on purpose while one item in it is still live. MODEL-D001 still needs
  rewording, since the area holds no lifecycle of its own.

### Chosen
- chosen: A
In substance, the format and the code follow A. `Area` has no lifecycle field. An area is created
with `new area` and is never retired. "Not now" is an area deferral. The rewording that A needs has
not been made: MODEL-D001 still counts the area as a kind, and MODEL-R010, enforced by the type
`Lifecycle`, holds for the other kinds only. The fidelity review (finding 25) left this open,
because exempting the area changes a ruling nikessel made (lock-in `costly`), and adding a
lifecycle changes the format. Both are nikessel's call. Keeping A costs a rewording of MODEL-D001.
B costs a `status` field on `Area`, a converter change, the `status` command extended to areas,
and checks that tie an area's state to its items.
- code: `src/model/setup.rs::Area`, `src/model/lifecycle.rs::Lifecycle`, `src/review/points.rs::area_built`, `src/cli/commands/new.rs`

## RV-FMT-04. Keeping the reviewed content behind a directory anchor's diff
- about: ANCHOR-R012
- group: format
- lock-in: cheap
- risk: low

### Context
An **anchor** points a requirement at code: a whole file, a range of lines, a Rust symbol, or a
directory such as `guides/` with everything in it. Each anchor holds the hash of the content as it
was last reviewed. For a directory, that hash is git's tree id. **Drift** is any change since that
review. ANCHOR-D009 (taken by the agent for nikessel, medium confidence) and ANCHOR-R012 say that
where git holds the reviewed content, the drift report shows the diff from it. ANCHOR-D009
rejected "show only that the hash moved", because the reviewer then has to find the change alone.

To make the diff possible, `spottor anchor` writes the reviewed content into git's object store
(`git hash-object -w`) when it anchors or reviews. For a file or a part of a file, it writes the
bytes. For a directory, it writes the tree objects: the lists of names and blob ids, not the
contents of the files. To diff a changed file in the directory, spottor then needs the file's old
blob, which git has only if that version was staged or committed at some point.

**There are two ways to lose the diff.**

- The review happened while the edits were not yet staged. Months later, `guides/commands.md`
  changes. The report can say "changed guides/commands.md" and nothing more.
- The objects spottor writes are not reachable from any commit or ref. `git gc`, which git also
  runs by itself now and then, deletes unreachable loose objects older than two weeks by default.
  After that, git holds neither the tree nor its blobs, and the drift report shows no diff at all.
  A fresh clone never had them.

The second way also hits part anchors (a Rust symbol, a range of lines), because such a part's
text is never an object in a commit.

**What breaks.** Nothing breaks: drift is still found by the hash. What is lost is the reviewer's
view of what changed. This spec has one directory anchor (GUIDE-R002 on `guides/`) and many part
anchors.

**Related.** 0.6.0 looked for the reviewed content in the project's history. F28 settled that
spottor keeps its own state in the git directory (`.git/spottor/`, never pushed or cloned), and
that the reviewed hashes live in the committed spec files. F28 also names tools that keep state in
the git directory: Git LFS, git-annex, rerere.

### Question
How should spottor keep the reviewed content of an anchor, so that a later drift report can still
show the diff?

### Options
- **A. A git ref per anchor.** On anchor and on review, spottor writes a ref (for example
  `refs/spottor/anchors/GUIDE-R002/1`) that points at the reviewed content, files included. It
  moves the ref on each review and deletes it with the anchor. **Gain:** `git gc` keeps everything
  a ref points at, so the diff lasts as long as the anchor. It also covers part anchors. **Cost:**
  a new piece of spottor state to keep in step. Refs are local unless pushed, so a clone still
  has no diff. A large spec means thousands of refs. It is a design choice no decision covers.
- **B. Tree objects only, while git keeps them.** spottor writes the tree objects (and the bytes
  of a file or part anchor) as loose objects, and diffs when git still has them. Otherwise it
  names the changed files, or shows no diff. ANCHOR-R012's "where git holds it" covers the rest.
  **Gain:** nothing to build. No refs to maintain, and nothing new in the repository. **Cost:** a
  review of unstaged work never yields a file diff, and after two weeks plus a `gc`, or in a
  clone, no diff at all. The reviewer goes back to searching, which is what ANCHOR-D009 rejected.
- **C. Also write each file's blob.** At anchor and review time, spottor writes the blob of every
  file in the directory, not only the trees, still as loose objects. **Gain:** a small change with
  no format change. The diff then works for reviews of unstaged work. **Cost:** the objects are
  still unreachable, so `gc` and clones lose them as before. A large directory writes many objects
  on each review.
- **D. Search the history, as 0.6.0 did.** spottor finds the commit in which the path had the
  reviewed tree or blob id (`git log` over the path) and diffs against it. **Gain:** works in any
  clone for content that was committed, with no state of spottor's own. **Cost:** slow on long
  histories. It finds nothing for reviews of uncommitted work, or once a squash merge and a
  deleted branch have dropped the reviewed commit. It does not cover part anchors, whose text is
  no file in any commit.

### Chosen
- chosen: B
`keep` in `anchor.rs` writes each selection with `git hash-object -w`: a file's or a part's bytes,
or a directory's tree objects, never the blobs of its files. `reviewed_diff` diffs when git still
holds the objects. Otherwise a directory's changed files are named as "changed PATH", and when
the tree itself is gone there is no diff. The fidelity review (finding 31) left this open because
keeping the objects safe from `gc` needs a design choice (a ref per anchor was the reviewer's
suggestion), and no decision covers spottor writing refs. The enforcer test commits its files
before anchoring, so it covers neither way of losing the diff. C is a few lines in `keep`. A also
needs ref cleanup on anchor removal and on `move`. D replaces `held_tree` and `held_blob` with a
history search.
- code: `src/cli/commands/anchor.rs::keep`, `src/anchor/content.rs::<Worktree<'a>>::store`, `src/anchor/drift.rs::reviewed_diff`, `src/anchor/content.rs::<Worktree<'a>>::held_tree`, `src/anchor/content.rs::<Worktree<'a>>::held_blob`
- tests: `tests/anchor.rs::a_drift_shows_the_diff_from_the_reviewed_content`

## RV-FMT-05. The rustfmt rewrites that the Rust normal form does not undo
- about: PARSE-R004
- group: format
- lock-in: cheap
- risk: low

### Context
A Rust anchor names a symbol, such as `src/model/lifecycle.rs::Lifecycle`. Its hash is taken over
the symbol's tokens laid out in one fixed way, the **normal form**. That way, a change made by
rustfmt (Rust's standard formatter) is not drift. PARSE-D002, ruled by nikessel: "a change by
rustfmt, to a comment or to a lint level is no drift". PARSE-R004 states it as a requirement.
`docs/format.md` lists what the normal form undoes: trailing commas, the braces around a single
match-arm or closure expression, a final `;` after `return`, `break` or `continue`, and the order
of `use` and `mod x;` declarations. It concludes: "So a formatter run … [is] never drift."

The review found two rewrites that stable rustfmt makes by default and that the normal form does
not undo:

- `remove_nested_parens`: `((a + b))` becomes `(a + b)`.
- `merge_derives`: `#[derive(Debug)]` followed by `#[derive(Clone)]` on one type becomes
  `#[derive(Debug, Clone)]`.

A third looks missed too, though no reviewer tested it: rustfmt writes `extern "C"` where
`extern` stands alone (`force_explicit_abi`, also on by default).

**Scenario.** An agent writes a struct with `#[derive(Debug)]` above `#[derive(Clone,
PartialEq)]`, and anchors a requirement's construction enforcer to it. Before committing, the human
runs `cargo fmt`, which merges the two lines. `spottor check` reports drift on that requirement.
Someone has to look at it and run `spottor anchor ID --review`, though the struct behaves as
before. Each false drift costs a review, and it trains readers to wave drift through.

**How often.** Rarely. Hand-written code seldom has stacked derives or doubled parentheses, and
spottor's own `src/` has neither.

**What a new form costs.** The normal form has a version (`rust-1`). It is the key of spottor's
parse cache in the git directory, so a new version parses every Rust file once more. A stored
anchor hash changes only for symbols whose text holds a pattern the new form rewrites. Those
anchors drift once after the upgrade, unless the change also re-hashes them. F23: no compatibility
is owed before the first release.

**Related.** 0.6.0 hashed the tokens without whitespace, comments, docs and lint levels, and it
undid no rustfmt rewrite at all. F43: churn is cheaper when an agent runs the tool, and "a few
false positives over one missed review".

### Question
What should spottor do about the rustfmt rewrites that its Rust normal form does not undo?

### Options
- **A. Extend the normal form.** Undo nested parentheses, merge adjacent derive attributes, and
  add `"C"` to a bare `extern`. Move to version `rust-2`, and in the same change re-hash the
  anchors whose text these rules alter. **Gain:** nikessel's ruling holds for every default
  rustfmt rewrite known so far. **Cost:** more code that imitates rustfmt, and every rustfmt
  release may add a rewrite to chase. A one-off re-hash, or one round of false drift, for the
  affected anchors.
- **B. Run rustfmt itself before hashing.** Feed each symbol's text through `rustfmt` and hash
  what comes out, so the normal form is whatever rustfmt makes of it. **Gain:** an exact match
  with rustfmt, with no list of rewrites to maintain. **Cost:** rustfmt must be installed, at the
  same version, everywhere the spec is checked. A rustfmt upgrade that changes its output drifts
  every Rust anchor at once. A repository's `rustfmt.toml` changes the hashes. It runs one process
  per file. Code rustfmt cannot parse cannot be anchored.
- **C. Keep the form, and name the gap.** The normal form stays `rust-1`. `format.md` and the
  guide list the rewrites that do count as drift, and PARSE-R004 is narrowed to the listed ones.
  **Gain:** nothing to build or migrate, for a case that rarely occurs. The spec stops promising
  more than the code does. **Cost:** an occasional false drift after `cargo fmt`. nikessel's
  ruling holds with exceptions, and users have to learn which rewrites count.

### Chosen
- chosen: C
The normal form is unchanged at `rust-1`, and nested parentheses, stacked derives and a bare
`extern` all count as drift. Neither PARSE-R004 nor `format.md` has been narrowed, so both still
promise that a formatter run is never drift. The fidelity review (finding 42) left this open
because the fix needs a new form version. Its note says a new form "re-hashes every Rust anchor".
In the code, the version keys only the parse cache, so every Rust file is parsed once more, and
stored hashes change only where the new rules apply. A is a few rules in `normalize`, a test case
each in `what_rustfmt_adds_does_not_count`, and the version bump. C is a rewording of PARSE-R004
and two documents.
- code: `src/parse/tokens.rs::normalize`, `src/parse/tokens.rs::fixed_text`, `src/parse/cache.rs::RUST_FORM`, `src/parse/rust.rs`
- tests: `tests/parse.rs::a_formatter_run_is_never_drift`, `src/parse/tokens.rs::tests::what_rustfmt_adds_does_not_count`

## RV-FMT-06. The code mode of a requirement that has no code
- about: AUTO-R011, AUTO-D009
- group: format
- lock-in: cheap
- risk: low

### Context
A **mode** records how much the agent decided in a piece of work: `facts_only`, `options`,
`recommend`, `autonomous`, or `unknown` with a reason, for work whose mode nobody can tell. Each
write to a requirement's text has a mode. Separately, a requirement holds a `code_mode`: the mode
its code was written at. AUTO-D009 (taken by the agent for nikessel, low confidence): "The code of
a requirement carries one mode, declared when it is built." AUTO-R011: spottor records the code
mode of each **built** requirement, which means one with an implementation anchor. F45 wants this
so that, over time, one can compare what code written at each mode later cost (the cost report
SG-AUTO-06 sketches).

In format 1.0, `code_mode` is a required field in every requirement file. A requirement with no
code must still hold something, so `spottor new requirement` writes `{"unknown": "not built yet"}`.
The first `spottor anchor ID --impl …` replaces that with the mode of the anchoring write, or with
`--code-mode`, held to the ceiling.

**Two consequences.**

- `unknown` is meant for "nobody can say how this was made". Here it means "nothing has been made
  yet". `trace.md` shows "Code mode: unknown:not built yet". A cost report, or any check that reads
  code modes, has to recognise the text "not built yet" to tell an empty requirement from code of
  unknown origin. The review ranked `unknown` above every ceiling below autonomous, so a check
  that applied ceilings to code modes would need to skip these on purpose.
- Removing the last implementation anchor (`spottor anchor ID --remove …`) keeps the old mode.
  **Scenario:** an agent builds a CLI requirement at `autonomous`. The human deletes that code and
  removes the anchor, meaning to write the code by hand. The requirement says its code is
  `autonomous`, with no code behind it, until it is anchored again.

There is a counterweight to clearing the mode on removal. F45 counts autonomous code that was
later deleted as a cost. If the mode vanishes when the anchor goes, that fact survives only in the
write history (the removal write records its own mode, not the mode of the code it removed).

**Related.** 0.6.0 held a code mode on each requirement too, defaulting to unknown, and its checks
skipped the code mode while the requirement had no anchors. All 138 requirements in this spec are
built, so none of them holds the placeholder.

### Question
What should a requirement's code mode hold before the requirement is built, and after its last
implementation anchor is removed?

### Options
- **A. A placeholder mode.** `code_mode` stays required. A new requirement gets `{"unknown": "not
  built yet"}`, the first implementation anchor replaces it, and removing the last anchor leaves
  the mode as it was. **Gain:** no format change, and every requirement file has the same shape.
  The mode of deleted code stays visible on the requirement, which F45's cost count can use.
  **Cost:** one value means two things ("unknown" and "nothing yet"), and readers of code modes
  must match on the reason text. A requirement whose code was removed shows a mode for code that
  is gone.
- **B. An optional code mode.** `code_mode` is absent until the first implementation anchor and is
  cleared when the last one goes. Views show "not built". **Gain:** the file says what is true,
  with no special text. A cost report reads absence as "no code". **Cost:** a format change to the
  requirement file, and the converter and `new` change with it. Clearing on removal loses the mode
  of deleted code from the requirement. Whether to clear is itself an automation ruling.
- **C. A placeholder kept in step.** `code_mode` stays required, as in A. Removing the last
  implementation anchor resets it to `unknown: not built yet`, and a check reports a requirement
  whose code mode and anchors disagree (the placeholder on a built requirement, or a real mode on
  an unbuilt one). **Gain:** no format change. The shown mode always matches whether code exists.
  **Cost:** the special text stays and is now part of a rule. A new diagnostic code and a
  requirement for it. The mode of deleted code is lost, as in B.

### Chosen
- chosen: A
`new requirement` writes `unknown: not built yet`. `record_code_mode` sets the mode only when an
implementation anchor is added or `--code-mode` is given. Removing anchors never touches it. The
only readers of `code_mode` are the views. The invalid-states review (finding 10) left this open
because making the field optional is a format change to every requirement file, and whether
removing the last anchor clears the mode is an automation decision (AUTO-D009 is held at low
confidence). B costs `Option<Mode>` on `Requirement`, the converter, `new`, the anchor-removal
path and the two view pages. C costs the reset in `anchor.rs`, one check and a test.
- code: `src/cli/commands/new.rs`, `src/auto/code_mode.rs::record_code_mode`, `src/cli/commands/anchor.rs::run`, `src/model/kinds.rs::Requirement`, `src/view/pages.rs`
- tests: `tests/anchor.rs::anchoring_an_implementation_records_the_code_mode`, `tests/auto.rs::the_code_mode_is_recorded_and_held_to_the_ceiling`

## RV-FMT-07. Load checks for values that no requirement mentions
- about: MODEL-D002
- group: format

### Context
When spottor loads a spec, it reads each JSON file into typed values. A file of the wrong shape
(bad JSON, an unknown field, a value of the wrong type) does not load at all. That is `S001
malformed-file`, always an error that configuration cannot lower, and the rest of the spec still
loads. After loading, model checks report problems between items, each under a code of its own
(M001 broken link, M011 decision without a rejected option, M014 one-sided answer). MODEL-D002
gives each kind its own type "so the code has no way to build a wrong state".

The invalid-states review found values that load although they carry no valid meaning, and that
no requirement mentions:

- An **option key**, the name of a decision's chosen option or of a rejected one (`twelve`,
  `fold-questions`), may be any text: `"Twelve Kinds!"` loads. A decision's chosen key may also
  appear among its rejected keys. `spottor new decision --chosen one-record --rejected
  "one-record::…::…"` writes such a file.
- An unknown mode with an empty reason, `{"unknown": ""}`, loads, though the command line refuses
  `--mode unknown:`.
- Term names (keys of `cites.terms` and `terms`) and reason keys (keys of `reasons` in
  `spec.json`, cited as `@key`) are not checked for shape.
- A period in `activity.log` may have its last renewal before its start. Active time per human is
  counted from such periods.

(A report's hash, also listed, was settled later in the review: an edited report is due.)

**Scenario.** A merge leaves MODEL-D001 with the chosen key `twelve` and also a rejected option
keyed `twelve`. The decision page shows the same option as both chosen and rejected. The
requirements that cite the decision pin its revision, which covers the chosen key, so they see
nothing wrong. `spottor check` passes. An agent that edits files by hand, or resolves merges, has
no other guard.

**What is at stake** is a policy more than code, since each check is a few lines and a test:
whether spottor guards values that no requirement names, and how. A file that does not load drops
all of its content until fixed; a check reports and keeps the item loaded. The review held itself
to fixes that prove a requirement, so each new check wants one too. 0.6.0 read names such as terms and reasons through types that refuse a
bad value on load.

### Question
Should spottor check the shape of these values when it loads a spec, and if so, should a bad
value stop its file from loading or be reported by a check?

### Options
- **A. Shape rules at load.** Option keys, term names and reason keys get types that refuse a bad
  value. An unknown mode needs a reason. A decision's chosen key may not be one of its rejected
  keys, and a period may not be renewed before it starts. A violation makes its file malformed
  (S001). One requirement covers "a value outside its shape does not load". **Gain:** the types
  hold the rule everywhere, in line with MODEL-D002 and with 0.6.0. No reader of these values has
  to cope with a bad one. **Cost:** one bad key drops a whole item from the spec until it is fixed,
  so its citers show broken links (M001). For `activity.log`, one bad line makes the whole log
  unreadable.
- **B. Checks after load.** Each rule becomes a model or activity check with a code of its own
  (for example "chosen option also rejected"), at a level the configuration may set, each with a
  requirement. **Gain:** the file keeps loading, the message names the exact value, and a team can
  lower a rule it does not care about. **Cost:** four or five new codes and requirements. The
  types still allow the bad state, so every reader of these values must handle it.
- **C. Load them as written.** No new rule. Commands validate what they take where they already do
  (the command line refuses `unknown:`), and hand edits and merges are trusted. **Gain:** no new
  codes or requirements for cases nobody has hit, and the spec stays the list of what spottor
  promises. **Cost:** a decision may name one key as both chosen and rejected, an empty unknown
  reason or a malformed key passes `check`, and active-time totals take a bad period at face
  value.

### Chosen
- chosen: C
These values load as written. `OptionKey`, `TermName` and `ReasonKey` are plain strings, `Mode`
accepts `{"unknown": ""}` from a file, nothing compares a decision's chosen key with its rejected
keys (not even `new decision`), and a `Period` is not checked for order. The invalid-states review
(findings 12 and 13) left these open: each is a small load check, but none is in a requirement,
and adding them means either new diagnostic codes or files that stop loading. Both are policy
choices for nikessel. A or B means types or checks in `src/model` and `src/auto`, a requirement,
and a test per rule.
- code: `src/model/kinds.rs::OptionKey`, `src/model/history.rs::Mode`, `src/model/link.rs::TermName`, `src/model/setup.rs::ReasonKey`, `src/model/activity.rs::Period`, `src/cli/commands/new.rs`
