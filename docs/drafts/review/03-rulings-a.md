# Rulings the review pass left open (1 of 2)

Each brief below is a point where no decision or requirement said exactly what to do, but the code
had to do something. The four reviewers found each one and left the ruling to nikessel. Every
option is one spottor could take; the one it took is under `### Chosen`.

## RV-RULE-01. Where a write of unknown mode stands against a ceiling
- about: AUTO-D007
- group: ruling
- lock-in: costly

### Context
Every write to a spec (a new item, an amend, a link, a review, a deferral) records a **mode**: how
much the agent decided. The modes form a ladder of **rungs**, from least to most:
`facts_only`, `options`, `recommend`, `autonomous`. The setup gives a **ceiling**, the highest rung
a write may take: for the spec, an area, a kind of item, or through the risk of an area or a
requirement. A write above its ceiling is refused (AUTO-R005). nikessel asked for that refusal on
2026-11-24 (F6: "spottor refuses a write that records a mode the autonomy setup does not allow").

There is a fifth value, `unknown:WHY`: nobody can say how the write was made, and WHY gives the
real reason. The ruling on the rungs lists `unknown` but does not place it on the ladder. So a
ceiling check has no answer for it.

Where `unknown` comes from in practice:

- history from before modes existed (files from toulmin 0.6.0, which read as unknown "predates
  modes");
- a session nobody recorded, such as pair work at one keyboard;
- spottor itself, which gives a new requirement the code mode `unknown: not built yet`.

The scenario: area `STORE` has risk high, and the risk binding caps it at `recommend`. An agent
runs `spottor new requirement --area STORE ... --mode unknown:"pairing, not recorded"`. Is the
write recorded, recorded with a warning, or refused? If `unknown` counts as below every ceiling,
any agent can get past any ceiling by writing `unknown`. If it counts as above, nobody under a
ceiling can record an honest "I don't know".

This also touches the `above-ceiling` check (A001, a warning). When a ceiling is lowered, it
reports items whose last write is now above it. It also touches `init`, which refuses a default
mode above the ceiling, and the study of what autonomy later costs (F45). That study counts
`unknown` in its totals, so every unknown write is one the study cannot use.

toulmin 0.6.0 gave a warning (M02) for an unknown mode wherever a ceiling held. So
`--deny-warnings` failed until someone said how the item was written.

### Question
Where does a write of mode `unknown` stand against a ceiling?

### Options
- **A. Refused for new writes, kept for history.** No command takes `--mode unknown`. The value
  is only read: in old files, in imports, and for a requirement not yet built. **Gain:** no
  loophole, and every new write names a rung, which F45's study needs. **Cost:** someone who
  really does not know must pick a rung anyway, so a guess is recorded as fact. Imports need a way
  in that bypasses the write path. The model needs one type of mode for writes and another for
  history.
- **B. Allowed, with a warning under a ceiling (as in 0.6.0).** The write goes through and
  `check` warns until someone records the real mode. **Gain:** the record stays honest and
  nothing is blocked. **Cost:** a warning is the only guard. In a spec that lets warnings pass,
  an agent steps past its ceiling by writing `unknown`, which is not the refusal F6 asks for.
- **C. Above every ceiling below autonomous.** `unknown` is refused wherever the ceiling is
  `facts_only`, `options` or `recommend`, and accepted only where it is `autonomous`. A001
  reports an item last written as unknown once a lower ceiling covers it. **Gain:** one rule closes
  the loophole and keeps `unknown` usable in a fully autonomous spec and in history. **Cost:**
  under any lower ceiling, an honest "not known" cannot be written at all. The ladder also reads
  oddly: `unknown` counts as more than `recommend`, though nobody claims the agent decided more.

### Chosen
- chosen: C

The types review found that `unknown` was never above any ceiling, so `--mode unknown:x` got
past every one. The agent fixed this in code on 2026-11-25. Its reasoning: a write whose mode is
not known is not shown to stay within a lower ceiling. Below `autonomous`, `unknown` is now
refused on every write, refused as the default mode at `init`, and reported by A001. The agent
left the placement itself to nikessel and named A as the alternative. No confidence is recorded
for this choice. The rungs decision it fills in was taken for nikessel at medium confidence.
Moving to B means one comparison in `Mode::is_above` plus a new warning code. Moving to A means
splitting the mode type, which changes the CLI's `--mode` parser and the write path.
- code: `src/model/history.rs::<Mode>::is_above`, `src/auto/ceiling.rs::<Limits>::is_above`, `src/write/mod.rs::record`, `src/auto/checks.rs::above_ceiling`, `src/cli/commands/init.rs::run`, `src/auto/code_mode.rs::record_code_mode`
- tests: `tests/auto_cli.rs::a_write_of_unknown_mode_under_a_lower_ceiling_is_a_warning_the_levels_can_refuse`

## RV-RULE-02. Whether a delegated decision's grade and a need's group-link grade bring citers back
- about: REVIEW-R002, REVIEW-D004
- group: ruling
- lock-in: cheap
- risk: low

### Context
A **grade** says how sure the spec is of a claim about the world: an IPCC confidence, and
optionally a likelihood. Assumptions and reports hold one. When an item **cites** another, the
link **pins** the target's revision and, for a graded target, its grade. The item becomes **due**
(brought back for review) when a cited item changes, or when the grade of a cited item falls below
the pinned one. nikessel ruled this in session 2, batch 7: "a few false alarms cost less than one
review that is missed".

Two other grades exist, and nothing says whether they count as "the grade of an item":

- **A delegated decision's on-behalf grade.** A delegated decision is one the agent took for
  nikessel. Its on-behalf grade is the agent's confidence that nikessel would have chosen the
  same. F47 says the agent's least sure choices should "fall out of the method, as the
  decisions resting on low grades".
- **A need's grade on each link to a user group:** how sure the spec is that this group has the
  need (F39).

Scenario: CLI-D007 (long output goes to a file) was delegated at medium confidence. Later the
agent learns nikessel dislikes it and runs `spottor review CLI-D007 --grade low`. CLI-R004 rests
on CLI-D007. Should CLI-R004 come back for review? In the same way, if NEED-008's link to
GROUP-001 falls from high to low, should the requirements whose parent is NEED-008 come back?

Scale in this spec: 67 of 117 decisions are delegated, and 88 requirements hold 96 citations of
them. Each on-behalf grade has its own review point (2027-01-25 here). When that date comes, the
decision itself is due, whatever the answer here. The weak-grounds check, which flags items resting
on low-graded assumptions or reports, raises the same question for these two grades.

### Question
Does a fall in a delegated decision's on-behalf grade, or in a need's grade for a group, bring back
the items that rest on them?

### Options
- **A. Neither counts.** Only assumptions and reports bring citers back by a fall in grade. A
  delegated decision or a need comes back only itself, at its own review point. **Gain:** no
  format change. An agent re-grading its own guess does not ripple through the spec. **Cost:** a
  lower confidence in a delegated decision leaves the 88 requirements built on such decisions
  quiet. F47's "fall out of the method" then reaches the list of decisions, but not the code
  resting on them. A need whose user base turns out weak keeps its requirements quiet too.
- **B. Both count.** A citation of a delegated decision pins its on-behalf grade. A requirement's
  link to its parent need pins the need's group-link grades. A fall in either makes the citer due.
  **Gain:** one rule for every grade, and F47 holds all the way down to the code. **Cost:** a
  format change to those links, and a re-pin of 96 citations in 88 requirements plus every
  parent link to a need. A need with several groups needs a rule for which fall counts (any one?
  the highest?). A session of re-grading brings many items back at once.
- **C. Only the on-behalf grade counts.** Citations of a delegated decision pin it. Group-link
  grades stay with the need. **Gain:** covers the case F47 names, where the agent stood in for the
  human. A need's grade is about who has the need, not about whether a requirement serves it
  well. **Cost:** the same re-pin of 96 citations. Two kinds of grade now behave differently,
  which a reader must learn. The need question stays open.

### Chosen
- chosen: A

A decision has no grade of its own in spottor, and the on-behalf grade is not part of the
decision's revision. So a fall in it changes nothing that its citers pin. The fidelity review found
that this contradicts the requirement's "the grade of an item". The same holds for a need's
group-link grade, which REVIEW-D004 leaves as a question. The review left it unfixed because
counting the on-behalf grade would mean re-pinning the citers of all 67 delegated decisions. No
confidence is recorded. Changing it means: a decision returns its on-behalf grade as its
assessment, links to decisions (and parent links to needs) pin grades in the file format, `due.rs`
reads them, and every existing citation in this spec is re-pinned.
- code: `src/review/due.rs::link_cause`, `src/review/due.rs::pinned`, `src/review/due.rs::current`, `src/model/kinds.rs::<Decision as Item>::meaning`, `src/review/points.rs::grade_points`
- tests: `tests/review.rs::a_fallen_grade_makes_the_citing_item_due`

## RV-RULE-03. Which files spottor reads when it looks for spec ids outside the spec
- about: ANCHOR-D007, ANCHOR-R009
- group: ruling
- lock-in: costly

### Context
A **spec id** (`MODEL-R001`, `NEED-014`) written in a **content file** is an error. A content file
is any file in the repository other than the spec's own files (F14, F26). The reason: links run
from the spec to the code, and an id in a code comment goes stale with nobody seeing it. To go from
a file to its items, you run `spottor which FILE`. The decision says "a content file", without
limits. Which files the scan actually reads sets what the rule costs.

Terms used below:

- An **anchored file** is a file a requirement's anchor points at.
- A **governed directory** is one listed under `[govern] dirs` in `spottor.toml`. Every file in it
  must be anchored by some item, or excluded with a reason.
- `ids_allowed` lists path patterns, each with a reason, that may hold ids.

Only ids the spec has actually given count (live, retired or moved), and only as whole words.

Scenario, in spottor's own repository: no directory is governed, and `ids_allowed` lists
`tests/**`, `docs/format.md` and `guides/**`. These files outside the spec hold ids it has given:

- 18 drafts under `docs/drafts/`, with 65 ids in `least-confident.md` alone;
- two data files of the converter under `tools/`;
- `src/review/text.rs`, whose help messages show `MODEL-R001` as an example.

None of them is anchored. The other way round: a new Python file that nobody has anchored yet, with
`# implements STORE-R009` in it, is the case the rule exists for. A changelog line "fixes
STORE-R009" is the same case in a document.

toulmin 0.6.0 scanned every file its Rust profile read, anywhere in the repository, except folders
listed as holding id examples. It did not read Markdown.

### Question
Which files does the scan for spec ids read?

### Options
- **A. Every content file.** All files outside the spec, minus `ids_allowed`. **Gain:** the rule
  means what it says, and an id has no place to hide. **Cost:** every repository with notes,
  drafts or a changelog must list them with reasons before `check` passes. In this repository that
  is at least 21 files at once, and a changelog that names the requirement a fix restores is an
  error.
- **B. Governed directories and anchored files.** Only files the spec has claimed. **Gain:** no
  noise from notes and drafts. A team chooses how wide the rule reaches by governing directories.
  **Cost:** where nothing is governed, an unanchored file is never read, so an id in new code goes
  unseen until someone anchors the file. The requirement ("a content file") then claims more than
  holds and needs rewording.
- **C. Code files anywhere, plus anchored files.** Every file of a type a parser reads as code
  (`.rs`, and each extension with a custom parser), plus anything anchored. **Gain:** catches ids
  in code comments across the repository without touching prose files, as 0.6.0 did. **Cost:**
  shell scripts, YAML and SQL pass unless anchored. Adding a parser for a language suddenly
  widens the rule.

### Chosen
- chosen: B

The scan reads the files under each governed directory and every file a live anchor names. It skips
the spec's own directory and `ids_allowed`. The fidelity review saw that the decision says any
content file. It left the gap because scanning everything would make this repository's own drafts
and docs report ids at once. That would need `ids_allowed` entries only nikessel should choose. No
confidence is recorded. The decision itself was delegated at medium confidence. Changing to A or C
touches `scan` in `govern.rs` and one test, plus new `ids_allowed` entries in this repository's
`spottor.toml`.
- code: `src/anchor/govern.rs::scan`, `src/anchor/govern.rs::check`, `src/anchor/govern.rs::ids_in`, `src/anchor/govern.rs::given_ids`
- tests: `tests/anchor.rs::a_spec_id_in_a_content_file_is_an_error`

## RV-RULE-04. Which commands send long output to a file
- about: CLI-R004
- group: ruling
- lock-in: cheap
- risk: low

### Context
nikessel raised F22: "the tool does not force a lot of context on its caller. When the output would
be too long, it writes it to a file and says where, so the agent can search it." The configuration
has `[output] limit`, 200 lines by default. Over the limit, spottor writes the full output to a file
under the git directory (`.git/spottor/check-output.txt`, or `.jsonl` for JSON). It prints one line
instead, with the totals, the line count and the path. The requirement says "the output of a
command", any command.

Commands whose output can grow long:

- `check` and `lint-text`: diagnostics, which grow with the spec;
- `show ID...`: any number of items, each with its links both ways;
- `--dry-run` on any write, and `move --dry-run`: a diff of every file it would change;
- `which FILE`: the items that govern a file;
- `stats`: `stats on-behalf` gives one row per delegated decision (67 in this spec);
- `guide`: the method guide alone is 144 long lines.

Scenario: an agent runs `spottor show AUTO-R001 AUTO-R002 ... AUTO-R020` and gets several hundred
lines. Or it previews a move with `--dry-run` that would rewrite 40 files.
Does that land in its context, or in a file? In the other direction: a person runs
`spottor guide method` in a terminal. Do they get the guide, or a path to it?

A fact from F22: Claude Code already saves any tool output over its own limit to a file. So one
agent is partly covered either way, but other agents and people are not. toulmin 0.6.0 had no
limit.

### Question
Which commands' output does the line limit apply to?

### Options
- **A. Every command, through one writer.** All output goes through the limit. **Gain:** one rule,
  no surprises for an agent, and the requirement holds as written. **Cost:** a guide or help text
  over the limit turns into a summary and a path, so reading it takes a second step. A person
  piping `show` into a pager gets a path. Each command needs its own output file name.
- **B. Diagnostics only (`check`, `lint-text`).** Other commands print in full. **Gain:** covers
  the output that grows with the spec without the caller asking. Elsewhere, the caller's own
  arguments set the size (`show` of 20 items). **Cost:** `show` of many items, `stats`, and the
  diff of a dry-run can still flood an agent's context. The requirement must be narrowed, while
  F22 spoke of the tool as a whole.
- **C. Every command except text meant to be read whole.** Lists, reports and diffs are limited;
  `guide` and `--help` are not. **Gain:** covers what grows with the spec and keeps instructions
  whole. **Cost:** two rules to learn. Where the line falls (is `show` text to read whole?) is a
  judgement each new command repeats.

### Chosen
- chosen: B

Only `check` and `lint-text` print through the limited writer. `show`, `move --dry-run`, `which`,
`stats` and `guide` print in full. The fidelity review found the gap with the requirement and left
it as a ruling: either one limited writer for every command, or a narrower requirement. No
confidence is recorded. The decision it rests on was delegated at medium confidence. Changing to A
or C means routing each command's printing through `output.rs`, naming a file per command, and
adding tests.
- code: `src/cli/output.rs::print_diagnostics`, `src/cli/commands/check.rs::run`, `src/cli/commands/lint_text.rs::run`, `src/store/config.rs::OutputSection`
- tests: `tests/cli.rs::output_over_the_limit_goes_to_a_file`

## RV-RULE-05. How spottor tells that an anchored part is a test, in a language without the built-in parser
- about: PARSE-R007, PARSE-D006
- group: ruling
- lock-in: cheap
- risk: low

### Context
An **enforcer** is what keeps a requirement true. There are four classes: construction (the
types), analysis (a lint), test, and inspection (a person reads). An **anchor** points a
requirement at code through a **selector**:

- a whole file: `tests/test_move.py`;
- a range of lines: `tests/test_move.py:4-5`;
- a named part: `tests/test_move.py::test_move`.

For Rust, the rule is: a test enforcer that names a part must be a function with an attribute whose
last segment is `test` (`#[test]`, `#[tokio::test]`). Doctests do not count. spottor checks this
when the anchor is written, and again in `check` (P002, an error).

Other languages go through a **custom parser**: a program the user allows with
`spottor allow-parser py`. It reads a file and answers with its parts: a path, lines and tokens,
plus a `test` flag, true or false, that the protocol has carried since version 1. The rule names
Rust's attribute and says nothing about other languages.

In no language does spottor look inside a whole file or a line range.

Scenario: a Python project uses a parser that answers `test_move` with `"test": true` and `helper`
with `"test": false`. The author runs:

- `spottor anchor MOVE-R001 --enforcer test:tests/test_move.py::test_move`;
- `--enforcer test:tests/test_move.py::helper`;
- `--enforcer test:tests/test_move.py:4-5`, a range around `helper`.

Which of these does spottor accept as a test?

Why it matters: "enforced by a test" is what a reader trusts when deciding whether a requirement is
safe. If the check is too loose, a helper with no assertions counts as a test. If it is too strict,
a real test can only be anchored by file or by line range. Both hold more than the test, and an
edit nearby drifts them.

### Question
In a language read by a custom parser, what does spottor accept as a test enforcer?

### Options
- **A. Trust the parser's flag.** A named part counts as a test when the parser marks it
  `test: true`. Files and ranges are taken as they are, as in Rust. **Gain:** works in every
  language, and the parser knows its language's conventions (pytest's `test_` prefix, JUnit's
  `@Test`). **Cost:** the check is only as good as a program the user wrote. A parser that marks
  everything as a test passes everything, and the flag becomes load-bearing.
- **B. No check outside Rust.** Any named part, range or file is taken as a test. **Gain:**
  nothing is blocked, and there is no rule to explain. **Cost:** the test class means less in a
  custom language than in Rust, and `helper` passes as a test. The parser's flag goes unused.
- **C. Only Rust's parts are checked; a named part in a custom language is refused.** A whole
  file or a line range is taken as it is. **Gain:** spottor claims nothing it cannot back.
  **Cost:** a Python project can anchor a test only by file or range, which are coarse and drift
  with nearby edits. The refusal speaks of an attribute ending in `test` in a Python file. A range
  around a helper still passes, and the parser's flag goes unused.

### Chosen
- chosen: C

The check wants a part of kind "function" marked as a test. A custom parser's parts all have the
kind "other", so every named part from a custom parser is refused as a test enforcer, whatever its
`test` flag says. Run against the scenario, `anchor` refused both `::test_move` and `::helper`
("is not a test: a test is a function with an attribute whose last segment is `test`"). It accepted
the line range `:4-5` without a check. The fidelity review left this for a ruling on what a test is
in a custom language. Its note says test enforcers are "never checked" with a custom parser. That
is true of the parser's flag and of ranges, but a named part is in fact refused. No confidence is
recorded. Moving to A is a small change in `enforcer_kind` and `check_enforcer` to accept an
"other" part marked as a test, plus tests. Checking ranges too would be more work.
- code: `src/anchor/checks.rs::enforcer_kind`, `src/cli/commands/anchor.rs::check_enforcer`, `src/parse/custom.rs`, `src/parse/rust.rs::is_test`
- tests: `tests/parse.rs::only_a_function_with_a_test_attribute_is_a_test`, `src/parse/rust.rs::tests::a_test_is_a_function_whose_attribute_ends_in_test`

## RV-RULE-06. What a move does to the old id where other items mention it in their prose
- about: CLI-R010, CLI-D010
- group: ruling
- lock-in: cheap
- risk: low

### Context
`spottor move ID --to AREA` gives an item a new id: `MOVE-R002` becomes `FILE-R002`. The old id is
kept as a **tombstone**, a record that leads to the new one. So `spottor show MOVE-R002` still shows
the item, a link from outside the spec still works, and the old id is never given out again. Link
fields in other items that name the old id are rewritten: citations, parents, the answer to a
question. The ruling says the move "rewrites each mention".

Ids also appear in **prose**: a decision's context, a rationale, a review note, and sometimes a
statement. This spec uses many, since an id alone says nothing to a reader and prose explains it
(F32). Scenario: decision `MOVE-D001` has the context "This decision serves MOVE-R002 and its
test." Then someone runs `spottor move MOVE-R002 --to FILE`. What does that sentence say afterwards?

Why the choice is not free:

- An item's **revision** is a hash of what it means: a requirement's statement, a decision's
  ruling and chosen option. A change to it makes every item that cites it due for review.
- An edit can be marked as wording only (`amend --wording-only`). Citers still come back, but
  marked "rephrased".
- Every write is recorded in the item's history with a mode and an author.
- Some prose mentions an old id on purpose, such as a note saying "was MOVE-R002 until the area
  split".
- The views show ids in prose as plain text, not as links (VIEW-R004). So a reader looks a stale id
  up by hand.

toulmin 0.6.0 rewrote the old id in fields and prose alike, as whole words inside strings. It also
recorded every old id it took away.

### Question
When an item gets a new id, what happens to its old id where it appears in other items' prose?

### Options
- **A. Links only; prose is left as written.** The tombstone leads a reader from the old id to the
  item. **Gain:** a move never changes another item's words or revision, and never makes anything
  due. A deliberate mention of the old id stays true. **Cost:** the prose drifts from the ids, so a
  reader meets old ids and must look each up. The requirement's "each mention" holds only for
  links and needs rewording.
- **B. Rewrite whole-word ids in prose too, marked as wording only.** As 0.6.0 did. **Gain:** the
  spec reads with current ids everywhere. **Cost:** a move writes to every item whose prose names
  the id, each with its own history entry. A change inside a statement or ruling makes their
  citers due, marked rephrased. A note that meant the old id is changed as well.
- **C. Leave prose, and report it.** A check (a warning) lists each prose mention of a moved id,
  with the new id in its help. The author fixes the mention or marks it as meant. **Gain:**
  nothing changes behind the author's back, and nothing stale goes unseen. **Cost:** a new check,
  and a way to mark a deliberate mention. Every move adds warnings until someone acts.

### Chosen
- chosen: A

The rename walks each item's JSON and replaces only strings and map keys that are exactly the old
id. Prose that names it inside a sentence stays as written. Run against the scenario: the move
printed "moved MOVE-R002 to FILE-R002; 0 other file(s) now name FILE-R002; MOVE-R002 still leads to
it". The decision's context still said `MOVE-R002`, and `check` reported nothing. The fidelity
review left this for a ruling: rewriting prose changes other items' wording. It named narrowing the
decision as the other way out. No confidence is recorded. The move decision was delegated at high
confidence. Moving to B means a whole-word rewrite in `rename.rs` and a choice of how such writes
are recorded. Moving to C means a new check code.
- code: `src/cli/rename.rs::rewrite`, `src/cli/rename.rs::rename`, `src/cli/rename.rs::replace`, `src/write/mod.rs::moved_with`
- tests: `tests/commands.rs::a_move_rewrites_each_mention_of_the_old_id`

## RV-RULE-07. Which directories spottor walks to find the specs below it
- about: STORE-R009
- group: ruling
- lock-in: cheap
- risk: low

### Context
A repository may hold several **specs**. A spec is a directory holding `spec.json`. nikessel ruled
that a run covers each spec at or below the directory it runs in, as cargo does (session 2,
batch 11, follow-up 2). To find the specs, spottor walks down the directory tree from where it
runs. What the walk skips decides three things.

- **Speed.** A JavaScript project's `node_modules` can hold tens of thousands of directories, and
  every `spottor check` at the root would walk them.
- **Specs that are not specs.** A docs site that copies `docs/spec/` into `public/` or `dist/`; a
  vendored library that ships its own spottor spec; a test fixture under `tests/fixtures/`. Each
  one found is checked, and its errors are reported.
- **Specs silently missed.** A real spec under a skipped directory is never checked, and nothing
  says so. An example is a spec kept under `.config/`, the directory F19 already allows for
  `spottor.toml`.

There is also the question of a spec inside another spec's directory: is it looked for at all?
No requirement says.

For the content of anchors, spottor lists files through git. Finding specs is a separate walk of
the file system.

toulmin 0.6.0 had one spec per repository and found it by walking up. It never walked down. For
comparison: ripgrep and fd skip hidden directories and honour `.gitignore` by default. cargo walks
up to find a manifest, and lists workspace members by name or pattern rather than by searching.

### Question
Which directories does the walk for specs skip?

### Options
- **A. Follow git.** Walk only what git would list: tracked files, plus untracked files not
  ignored. Outside a git repository, fall back to a fixed list. **Gain:** `node_modules`, build
  output and anything else the project ignores are skipped with no setup. A spec copied into
  ignored output is not found. **Cost:** a spec someone ignored is invisible. A tracked vendored
  spec is still found. Each run asks git, and there are two rules, one inside git and one outside.
- **B. A default list the configuration extends.** Skip dot directories, `target` and
  `node_modules` by default, and read a skip list from `spottor.toml`. **Gain:** explicit, and a
  team adds `vendor` or `dist` once. **Cost:** one more setting. A repository with an unusual build
  directory walks it until someone configures it. Configuration files nearer the specs cannot
  change a walk that has to start before they are found.
- **C. Fixed names.** Skip every directory whose name starts with a dot and every `target`, at any
  depth. Never look inside a spec once found. **Gain:** no setting, no git call, fast, and it
  matches Rust's layout. **Cost:** `node_modules`, `dist` and `vendor` are walked and searched. A
  spec under `.config/` or under any directory named `target` is never found, and nothing says so.
  A nested spec is skipped by a rule no requirement states.

### Chosen
- chosen: C

`find_specs` stops at the first `spec.json` on each path and does not look below it. It skips any
entry whose name starts with `.` or equals `target`, at any depth. The fidelity review called the
choice of directories a ruling. It noted that the rule for a nested spec is not stated anywhere. No
confidence is recorded. Changing to A or B touches only `find_specs` and its test. B also adds a
key to the `[spec]` section of the configuration.
- code: `src/store/repo.rs::<Repo>::find_specs`
- tests: `src/store/repo.rs::tests::specs_are_found_at_or_below_the_start`
