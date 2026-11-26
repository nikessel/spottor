# Rulings the review pass left open (2 of 2)

Six more points where the spec gave no answer, found by the review pass after the build. In each,
the code had to do something, and the reviewers left the choice to nikessel because it needs a
ruling, a new surface or a narrower spec. Each brief asks the question as if it were open;
`### Chosen` says what spottor does and why it was left.

## RV-RULE-08. The exit code when a command refuses, or finds no spec
- about: CLI-D008, CLI-R007, CLI-R006
- group: ruling

### Context
Every spottor command ends with an exit code, which hooks, CI steps and scripts read. The decision
on exit codes gives three: 0 when nothing denies, 1 when something denies, and 2 when the command is
unable to run. "Denies" means a diagnostic at the deny level, an error that fails the check. The
decision's reason: a hook can then tell a failed check from a broken run. Bad arguments, a held
write lock and a git failure are clearly 2. `check` finding an error is clearly 1.

Three cases fall between, and the decision names none of them:

- **A write the rules refuse.** Every write is checked first and refused if it adds an error, or
  if its mode is above its ceiling (the highest autonomy the configuration allows). Example:
  `spottor new need --title Fast --statement "The user gets a report."` is refused with three
  errors (unknown words, no SHALL), and nothing is written. Is that "something denies" or "unable
  to run"?
- **An unreadable spec under `render` or `fmt`.** If `spec.json` does not parse, `check` reports
  `S001 malformed-file` at the deny level and exits 1. `render` (writes the markdown views) and
  `fmt` (rewrites files in canonical form) cannot do their job on that spec.
- **No spec at all** below the directory where `check`, `render` or `fmt` runs.

Why it matters: a script that retries on 2, expecting a held lock, retries forever if a refused
write also gives 2. A pre-commit hook that reads 1 as "the spec has errors, show them" and 2 as
"spottor is broken, check the install" gives the wrong advice when the two are mixed.

Comparable tools: ESLint uses the same 0/1/2 split (2 for a bad configuration or a crash). git
exits 1 when a push is rejected and 128 on a fatal error. toulmin 0.6.0 had two codes in practice:
a refused edit and a failed run both exited 1.

What nikessel said: the decision was delegated to the agent, at high confidence (F47). No session
answer speaks to refusals.

### Question
When a command refuses a write, meets an unreadable spec, or finds no spec, which exit code does it
give?

### Options
- **A. A refusal is a denial (1).** Any refusal by the rules exits 1: a write that adds errors, a
  write above its ceiling, `render` or `fmt` on an unreadable spec. 2 is kept for runs that could
  not start or finish: bad arguments, a held lock, a git failure, and no spec for every command.
  **Gain:** 1 always means "the spec or the change is wrong, read the errors"; 2 always means "fix
  the setup". It matches git's rejected push. **Cost:** a script cannot tell "check found errors"
  from "my write was refused"; the write path has to sort rule refusals from input and output
  failures.
- **B. A refusal is a failed run (2).** Any command that did not do what it was asked exits 2: a
  refused write, `render` or `fmt` on an unreadable spec, `fmt` with no spec. 1 is kept for the
  commands whose job is to judge: `check`, and the `--check` forms of `render` and `fmt`.
  **Gain:** 1 means only "a check ran and found something"; one rule for every command.
  **Cost:** a refused write, which needs the author to fix their text, looks like a broken install
  or a held lock, and a retry loop on 2 retries it.
- **C. By the kind of command.** Write commands (`new`, `amend`, `link`, `status`, ...) exit 2 on
  any refusal. `render` and `fmt` follow `check` on an unreadable spec and exit 1, since the same
  spec gives `check` a deny-level error. With no spec, `check` and `render` exit 2, and `fmt`
  exits 0, as there is nothing to format. **Gain:** each reading command agrees with what `check`
  says of the same spec; `fmt` with nothing to do is no error. **Cost:** no single rule: the same
  unreadable spec gives 1 under `render` and 2 under `new`, and a hook author has to learn the
  codes command by command.
- **D. A fourth code for a refusal (3).** 0, 1 and 2 keep their meaning; 3 means "the write was
  refused, nothing was written". **Gain:** a script tells all four cases apart. **Cost:** a fourth
  code to document and test, on top of a decision that chose three; most tools stop at two or
  three.

### Chosen
- chosen: C
Every error a command returns goes through `report_error`, which exits 2; that includes a write
refused for adding errors (`TxError::Refused`) and a write above its ceiling. `render` and `fmt`
print "cannot be read" and exit 1 on an unreadable spec. `check` and `render` treat no spec as a
usage error (2); `fmt` has no case for it, loops over nothing and exits 0. All of this was confirmed
by running the binary. The agent applied the three codes as "a command that returns an error could
not run" and let the reading commands mirror `check`. The fidelity review (finding 34) noted that
the decision does not say which code a refused write gives, and that `fmt` and `render` differ with
no spec; no confidence was recorded for the gap. Changing it is cheap (the decision's lock-in is
cheap): the mapping in `report_error` and two commands, and some of the 34 assertions of exit 2 in
9 test files. No guide states the codes.
- code: `src/cli/mod.rs::report_error`, `src/main.rs::main`, `src/cli/commands/fmt.rs::run`, `src/cli/commands/render.rs::run`, `src/cli/commands/check.rs::run`, `src/diag/mod.rs`
- tests: `tests/cli.rs::init_refuses_without_the_autonomy_setup`, `tests/cli.rs::a_requirement_before_any_area_is_refused_with_how_to_add_one`

## RV-RULE-09. How an id written inside prose is shown in the views
- about: VIEW-R004, VIEW-D004
- group: ruling

### Context
The views are markdown pages spottor writes from the spec: an index, a page per area, the needs,
the decisions, the dictionary and a trace table. They are committed beside the spec and read on
GitHub or in an editor. The decision on the views says each id is shown with its title, and the
requirement states it: "spottor SHALL show each id in a view with the title of its item."

Ids appear in two places. In link fields (a requirement's parents, a decision's grounds, the
citations), a view writes the id as a link followed by its title:
`[MODEL-D015](../areas/MODEL.md#model-d015) User groups`. Ids also appear inside prose: rationale,
context, notes, reasons. Examples from this spec:

- MODEL-D022's context: "Follows MODEL-D015 and batch 5. Decided by the agent ..."
- NEED-031's rationale: "It rests on the report EV-005 (research-02-time.md)."
- STORE-D002's context: "Ruled by nikessel (F35, DIM-001, DIM-002)."

Nothing checks prose ids: `spottor lint-text --as prose "It follows NEED-999."` reports nothing,
though NEED-999 does not exist. `move` rewrites ids in link fields and leaves prose as written (a
separate open ruling), so a prose id may name an item that moved (its old id leads on through a
tombstone, the record of what became of an id), one that was erased, or one that never existed.
Text that only looks like an id is there too: ids inside code spans in examples, and near misses
such as the draft name `SG-VIEW-03`.

What nikessel said (F32): "an id alone says nothing to a reader"; an agent that mentions an item by
its id also says what it is. That was about the agent's messages, but it is the reason the views
show titles.

Comparable tools: rustdoc turns `[Foo]` in doc prose into a link and warns when it resolves to
nothing. GitHub turns `#123` into a link to the issue and leaves it plain when there is no such
issue. toulmin 0.6.0 printed prose in its markdown as written, but its check reported any id
mentioned in prose that the spec did not have as an error.

### Question
How should an id written inside prose be shown in the views?

### Options
- **A. As written.** Prose is printed as the author wrote it; only link fields carry links and
  titles. The wording of the views requirement (or decision) is narrowed to link fields.
  **Gain:** the view reads exactly as the file; no false links; a view does not change when a
  mentioned item's title changes. **Cost:** a reader of "Follows MODEL-D015" has to look it up,
  against F32; a prose id that names nothing goes unnoticed.
- **B. Linked where it resolves.** The view finds ids in prose (outside code spans) and links each
  one that names an item, with its title: "Follows [MODEL-D015](...) (User groups) and batch 5."
  An id that names nothing stays plain. **Gain:** meets F32 for readers; an old id leads to the
  moved item. **Cost:** the view's prose differs from the file and its sentences grow; a title
  change re-renders every view that mentions the item; an id that names nothing passes silently.
- **C. Linked and checked.** As B, and `check` reports a prose id that names no item, as 0.6.0
  did, with a level set in the configuration. **Gain:** no prose id dangles; a typo is caught when
  it is written. **Cost:** a new diagnostic code; text that looks like an id but is not needs a
  way out, such as a code span; this spec's own prose may need edits before it checks clean.

### Chosen
- chosen: A
A view writes link fields through `label` (a link with the title, or "moved to", "missing",
"erased"), and prose through `inline`, which only makes text safe for one markdown line (line
breaks, table bars, HTML). Ids in prose are shown bare. The fidelity review (finding 39) noted it;
the agent left it because linking ids in prose needs a ruling on the prose ids that do not resolve,
or a narrower decision on the views. The test of the requirement checks that every id a view shows
is followed by its title, and passes because its sample spec has no ids in prose. Changing to B or
C means an id scanner over prose in the view code, a re-render of this spec's views, and for C a new
diagnostic; the views decision's lock-in is cheap.
- code: `src/view/pages.rs::<Page<'a>>::label`, `src/view/text.rs::inline`, `src/view/pages.rs::area`, `src/cli/rename.rs`
- tests: `tests/view.rs::each_id_in_a_view_is_shown_with_its_title`

## RV-RULE-10. How an item records why it goes ahead on weak grounds, and which kinds the check covers
- about: REVIEW-R006, REVIEW-D006
- group: ruling

### Context
Grounds are what an item rests on: a decision's `grounds` and a requirement's `cites` name
assumptions and reports, each with a grade (a confidence from very low to very high). A ground is
weak when its confidence is below `[review] weak_below` (medium by default, so low and very low are
weak). nikessel's ruling (session 2, batch 7, Q6): an item that rests on weak grounds waits for them
to grow surer, or records why it goes ahead. The wait is a deferral until the event "the grade of X
reaches L", written `CORE-A002:medium`. The reason is one sentence per weak ground, held in the
item's review record, `review.weak_grounds`, keyed by the ground's id. Otherwise `check` reports
`R003 weak-grounds`, a warning by default that `[lints]` can raise to an error.

Scenario: CORE-D003 chose SQLite over Postgres and rests on assumption CORE-A002, "one machine
holds the whole load", graded low. The author goes ahead anyway: "SQLite ships now; a move to
Postgres costs a week." How does that sentence reach the file, and is it recorded with a mode, an
author and a ceiling, as other writes are?

Two points are open:

1. **The way in.** A hand edit of the JSON file (hand edits are allowed and checked after), or a
   command flag. A hand edit records no mode and no author, and no autonomy ceiling applies to it.
   toulmin 0.6.0 justified a warning with a flag on its change commands (`CODE=WHY`); rustc's
   `#[allow(lint, reason = "...")]` is written by hand in the source.
2. **The reach.** Requirements and decisions are the only kinds that cite assumptions or reports.
   nikessel's answer to Q6: "its reach is configured, not fixed to decisions; the default is left
   to session 11", in one scheme for all such checks (F42). The case for decisions only:
   a decision that rejected an option for lack of confidence can flip when its grounds grow surer,
   while a requirement under a weak ground does not change. F43 leans the defaults strict, since an
   agent absorbs much of the churn.

F7 bears on both: "a rule goes into the tool's types when it can be enforced, or when the audit
trail is wanted." In this spec no ground is below medium, so the check fires nowhere yet.

### Question
How does an author record why an item goes ahead on weak grounds, and is the set of kinds the
check covers fixed or configured?

### Options
- **A. A command, and the reach in the configuration.** A flag on `review` (say
  `spottor review CORE-D003 --weak-ground CORE-A002 --why "..."`) writes the sentence through the
  checked write, and a key such as `[review] weak_kinds = ["decision"]` sets the kinds, with a
  default. **Gain:** follows the ruling and the Q6 answer as worded; the reason gets a mode, an
  author and a ceiling. **Cost:** a new flag and a new key to build, test and document, and a
  default to choose before session 11 has set one.
- **B. A command, the reach fixed.** The flag as in A; the check covers requirements and
  decisions, with no key. **Gain:** an audit trail for the reason, and one setting fewer.
  **Cost:** departs from the ruling on reach; a spec that wants only decisions checked has to
  lower R003 as a whole, or write a reason on every requirement.
- **C. A hand edit, the reach fixed.** The author types the sentence into `review.weak_grounds` in
  the item's file; the check covers requirements and decisions.
  **Gain:** no new surface; the format already holds the reason; weak grounds are rare (none in
  this spec). **Cost:** departs from the ruling on reach; the reason carries no mode or author and
  passes no ceiling, so an agent can explain a weak ground away with no record of who did; the
  author has to know the JSON shape.

### Chosen
- chosen: C
No command writes `review.weak_grounds`; R003's help says to "record why it goes ahead in
`review.weak_grounds`". An item's `allow` (a code it allows on itself, with a reason) is likewise
set only by hand. The reach is fixed in `unexplained`: a requirement's `cites` and a decision's
`grounds`. The configuration sets the threshold (`weak_below`) and the level (`[lints]`), which is
the "weight" part of the ruling. The fidelity review (finding 41) listed both points as lead choices
left for the human: a new flag and a new configuration key. A broken key in `weak_grounds` is
reported as a broken link since the review. Changing to A or B adds a flag to `review` and, for A, a
field on the review section of the configuration and a filter in `unexplained`; the file format
stays. The ruling's lock-in is cheap.
- code: `src/review/weak.rs::unexplained`, `src/review/checks.rs::weak_grounds`, `src/review/config.rs::ReviewSection`, `src/model/reviewlog.rs`, `src/cli/commands/review.rs`
- tests: `tests/review.rs::weak_grounds_wait_or_say_why`, `tests/review.rs::the_configuration_sets_where_grounds_turn_weak_and_their_level`

## RV-RULE-11. What else may sit in a spec directory
- about: STORE-D005, STORE-D008
- group: ruling

### Context
A spec is a directory with a fixed layout: `spec.json`, `dictionary.json`, optional `findings.md`
and `activity.log`, `.gitattributes`, a directory per spec-wide kind (`needs/`, `non-goals/`,
`groups/`, `dimensions/`, `reports/`), `areas/CODE/` holding `area.json`, `dictionary.json` and a
directory per area kind (`requirements/`, `decisions/`, `questions/`, `assumptions/`, `spikes/`,
`reports/`), `.retired/` for retired items, and `views/` for the rendered markdown. Inside a kind
directory, any file not named `NNN.json` is reported as `S005 stray-file`, a warning. Inside
`areas/`, a name that is not an area code is reported the same way.

The open part is everything else: an unknown file or directory at the top of a spec, or at the top
of an area. Scenario: an agent writing by hand (hand edits are allowed and checked) creates
`spec/non_goals/004.json` for `spec/non-goals/004.json`, or `spec/areas/CORE/requirment/012.json`.
If nothing reports it, the item does not exist for spottor: it is not loaded, not checked, not in
the views, and `spottor check` passes. Its number can even go to the next new item, since only
loaded, retired and moved ids count.

Some extra files belong there by right:

- a `README.md` that tells a GitHub visitor what the directory is;
- a nearer `spottor.toml` or `.config/spottor.toml`: configuration cascades from any directory
  (F19), so a spec directory may hold one;
- files other tools leave, such as an editor's.

toulmin 0.6.0 reported any file or directory outside its layout as an error, with a help that
listed what a spec and an area hold; a README in a spec directory was an error there too.

What nikessel said: defaults lean strict, "a few false positives over one missed review" (F43,
batch 7 Q5), and each check's level is set in the configuration (F42). A diagnostic added here gets
a level like any other, so a user who keeps other files there can lower it.

### Question
Which unknown files and directories in a spec, outside the kind directories, does spottor report?

### Options
- **A. Everything outside the layout.** Any file or directory the layout does not name, at the top
  of a spec or an area, is reported as a stray file (a warning). A user who keeps a README there
  allows it in the configuration. **Gain:** no item is ever lost in silence; one rule, as in 0.6.0.
  **Cost:** a README or a nearer `spottor.toml` warns until allowed; the layout list must stay
  complete as the format grows.
- **B. Everything outside the layout and a short list of extras.** As A, but a fixed list is always
  accepted: `README.md` in any case, `spottor.toml`, `.config/` and dot files. **Gain:** a
  misspelled directory is caught, and the common extras stay quiet. **Cost:** a fixed list to keep
  and document; a file not on it, say `NOTES.md`, still warns.
- **C. Only near misses.** An unknown name is reported only when it is close to a layout name
  (`non_goals`, `requirment`, `Needs`), with "did you mean `non-goals/`?"; anything else is left
  alone. **Gain:** catches the likely mistake and never bothers a README. **Cost:** a distance rule
  to choose and test; a name that is not close but holds item files (`old-needs/001.json`) passes.
- **D. Nothing outside the kind directories.** Only what sits inside a kind directory or `areas/`
  is reported; the rest of a spec directory is the user's. **Gain:** no false positives; a spec
  directory can hold anything. **Cost:** a misspelled kind directory loses its items without a
  word, and `check` passes.

### Chosen
- chosen: D
The loader reads each name the layout knows and reports stray files only inside kind directories
and in `areas/`; any other name at the top of a spec or an area is never read. Running the binary
confirmed it: `spec/need/001.json`, `spec/areas/CORE/requirments/001.json` and `spec/README.md` give
nothing, and `check` exits 0, while `spec/needs/notes.txt` gives S005. The error-handling review
(finding 14) found it; the agent left it because reporting the rest needs a ruling on what else may
live in a spec (a README, the views, a nearer `spottor.toml`). Changing it is a directory listing at
two levels in the loader, a list of extras for B, and a test; no format change.
- code: `src/store/load.rs::load`, `src/store/load.rs`, `src/store/layout.rs`, `src/model/spec.rs::<Spec>::next_number`
- tests: `tests/store.rs::a_stray_file_is_a_warning`

## RV-RULE-12. When a listed enforcer class with no anchor is reported
- about: ANCHOR-D005, ANCHOR-R015, ANCHOR-R014
- group: ruling

### Context
A requirement says how it is enforced, in classes from strongest to weakest: construction (a type
makes the wrong state unwritable), analysis (a lint), test, and inspection (a person reads). It
lists its classes in `enforcers`, each class weaker than construction with a `why_not_stronger`
reason. Apart from that it holds anchors: `anchors.implementation` (the code that does it) and
`anchors.enforcer` (the type, lint or test that enforces it, each tagged with its class). An anchor
is a selector such as `tests/cli.rs::init_refuses_without_the_autonomy_setup`, with a hash of its
content. A requirement counts as built once it has an implementation anchor.

Two checks surround this. `C008 requirement-not-built` warns about an active requirement with no
anchor of either kind and no deferral of its build. `C005 enforcer-without-reason` is an error for
a weaker class with no reason, and for an enforcer anchor of a class the requirement does not list.

The open part is the other direction. Scenario:

1. `spottor new requirement --area CORE ... --enforcer "test:Files are read at run time."` lists
   `test`. The requirement is then made active.
2. `spottor anchor CORE-R004 --impl src/parse.rs::parse` anchors the code. C008 is satisfied.
3. No test is ever anchored. Does `check` say so?

A second, smaller point: `enforcers` can list one class twice (`--enforcer test:A --enforcer
test:B`, or by hand).

The hard part is timing. A requirement that is active and not built has no anchors, so a check on
"a listed class with no anchor" fires on each of them, beside C008. A write that adds an error is
refused, so at the error level such a check would refuse making a requirement active before its
test exists, or anchoring code in one command and its test in the next. A deferral of the build
holds back the warnings about building (REVIEW-R008).

As this spec stands, all 138 requirements are built and each listed class has an anchor, so such a
check would fire nowhere here.

toulmin 0.6.0 had a warning for an implemented requirement whose code enforcer was still planned:
the code is built, and what should enforce it is not. nikessel's F43 leans the defaults strict.

### Question
When should spottor report a class that a requirement lists but has no enforcer anchor for?

### Options
- **A. Never.** `enforcers` states the plan and its reasons; the anchors show what exists. C008
  covers a requirement with nothing anchored, and the trace table shows each anchor. A class listed
  twice is harmless. **Gain:** no new check and no noise while building; nothing to refuse.
  **Cost:** a requirement can be built, pass every check and never get the test its spec promised;
  the trace table shows the gap only to a reader who looks; duplicates load as written.
- **B. Once built.** When a requirement has an implementation anchor, each listed class with no
  anchor of that class is reported (a new warning code, about the build, so a deferral holds it
  back). A class listed twice does not load, or is reported. **Gain:** catches the scenario above
  when it matters, as 0.6.0 did; silent while a requirement is only planned. **Cost:** a new code;
  a requirement built in two steps (code first, test in the next commit) warns in between.
- **C. Folded into C008.** C008 grows: an active requirement whose build is not deferred is
  reported for each listed class with no anchor, as well as for having no anchor at all. **Gain:**
  one code for "not fully built"; one deferral silences both. **Cost:** C008 then fires until the
  last enforcer is anchored, which is noisier during a build; its requirement says "no anchor"
  and needs rewording.

### Chosen
- chosen: A
No check compares the listed classes with the anchored ones. `reasons` checks the reasons and
anchors of unlisted classes (C005); `anchors` reports C008 only when a requirement has no anchor of
either kind. `Requirement.enforcers` is a plain list, so a class may appear twice, from the command
line or by hand. The invalid-states review (finding 11) found both; the agent left them because a
check for the missing anchor fires on every requirement not yet built, and needs a ruling on when it
fires (built requirements only, or with C008). Changing to B or C is one function in the anchor
checks and a test; refusing duplicates is a load check or a set type, with no change to the file
format.
- code: `src/anchor/checks.rs::reasons`, `src/anchor/checks.rs::anchors`, `src/anchor/mod.rs::build_deferred`, `src/anchor/mod.rs`, `src/cli/commands/new.rs`
- tests: `tests/anchor.rs::an_active_requirement_neither_built_nor_deferred_is_a_warning`, `tests/anchor.rs::an_enforcer_anchor_of_a_class_the_requirement_does_not_list_is_an_error`

## RV-RULE-13. What reports a wait on an item that does not exist
- about: MODEL-R009, REVIEW-R005, REVIEW-D009
- group: ruling

### Context
A point is when something comes back: a date, or an event. Points sit in deferrals (an act of an
item or an area waits until the point) and in grades (each grade's review point). An event can name
an item: `CORE-S003:finished` (the spike is finished), `CORE-A002:medium` (the assumption's grade
reaches medium), `EV-007:written` (the report is written), `NEED-004:active`. Events chain: an event
on X is bounded by X's own review points and deferrals. nikessel's rule (F40, batches 5 and 6):
nothing deferred may be forgotten, so every chain ends in a backstop, something sure to fire at a
date. `R002 chain-without-backstop` reports a chain that does not, as a warning by default; the
configuration sets its level. R002 already names one cause: a named event not declared in
`spec.json`.

Links are checked apart from that. `M001 broken-link` is an error, at a level the configuration
cannot lower, when a link names an item that does not exist (MODEL-R009).

The open case is an event that names an item that does not exist. Scenario, in a spec with area
CORE and spike CORE-S003:

```
spottor defer CORE --act build --until CORE-S007:finished --reason "The spike decides the parser."
```

CORE-S007 is a typo. The event can never happen, and the missing item has no review point to bound
it. The same comes from a hand edit, from an old id typed after a `move`, or from an item erased
later.

Which diagnostic names it? M001 (the event names an item; is that a link?), R002 (the chain has no
backstop, which is true but not why), or both. Two diagnostics for one wait is noise; one at a low
level can be missed. And at the error level, the `defer` above is refused before anything is
written, since a write that adds an error writes nothing.

Comparable tools: make stops with "No rule to make target" when a prerequisite names nothing; a
GitHub Actions job whose `needs:` names a missing job fails when the workflow loads. toulmin 0.6.0
reported a reference to an item that does not exist as an error, wherever it was written.

### Question
Which diagnostic reports an event that names an item that does not exist?

### Options
- **A. M001, as a broken link.** Items named in points count as links: a missing one is an error
  that cannot be lowered, and the write that names it is refused. R002 skips a chain whose break
  M001 reports. **Gain:** the typo is caught at `defer`; one rule for every id in a file; the help
  can name what replaced a moved id. **Cost:** R002 must know what M001 reported; an item erased
  later turns the spec red until each wait on it is fixed; an area's deferrals live in `area.json`,
  outside the item checks, and need their own pass.
- **B. R002 alone.** A chain through a missing item is one more chain with no backstop; R002
  reports it at its configured level with its general message, "no event in it is bounded by a
  date". **Gain:** no new code and no second diagnostic; the level stays the user's (F42).
  **Cost:** the message does not say the item is missing, so the author looks for a missing date;
  at the default warning, the `defer` is written and `check` passes, a wait that never comes back.
- **C. R002, naming the cause.** As B, but R002 adds "CORE-S007 does not exist" to its reasons, as
  it does for an undeclared named event. **Gain:** the author sees the real cause in one
  diagnostic, with no new code. **Cost:** still at R002's level, a warning by default, so the write
  goes through and `check` passes; a broken reference is filed under a timing check.
- **D. A code of its own.** A new model check, such as "event names a missing item", an error by
  default with a configurable level; R002 skips such chains. **Gain:** names the problem exactly,
  and the user chooses its level. **Cost:** one more code, close to M001; a requirement to state
  it.

### Chosen
- chosen: B
The items named in points are not among the ids M001 checks (`refs`), so M001 never sees them.
`bounds` gives nothing for a missing item, the chain is open, and R002 reports it. Running the
scenario: `defer` writes and exits 0; `check` shows one warning, "a deferral of the area of area
CORE waits on CORE-S007 reaching finished, a chain of events that ends in no backstop: no event in
it is bounded by a date", and exits 0. The invalid-states review (finding 6) widened M001 to a
decision's answer, a question's answering decision, a spike's report, a successor and weak-ground
keys, and left points and a tombstone's `moved_to` out: a second diagnostic for the same wait, which
needs a ruling on which code names it. A related limit: an old id typed inside a point (`--until
X:word`, `--next`) is not followed to its new id. Changing to A means adding point items to `refs`,
a pass over area deferrals and a filter in R002; C is a message change; D a new code. None changes
the file format.
- code: `src/model/spec.rs::<ItemRef<'a>>::refs`, `src/model/checks.rs::broken_links`, `src/review/points.rs::<Clock<'a>>::bounds`, `src/review/points.rs::<Clock<'a>>::ending`, `src/review/checks.rs::chains_end_in_backstops`, `src/review/text.rs`
- tests: `tests/review.rs::a_chain_without_a_backstop_is_reported`, `tests/model_checks.rs::weak_grounds_on_a_missing_item_are_a_broken_link`
