# Other decisions the agent was least sure of

Seven decisions the agent took for nikessel on the night of 2026-11-25, apart from the automation
ones: one with low confidence that nikessel agrees, six with medium confidence and a lock-in that
is costly or one-way. Each brief gives the context, the question and the options first; what
spottor does, and why, is under Chosen.

## RV-LANG-D005. The shape of a need's sentence
- about: LANG-D005
- group: decision
- confidence: low
- lock-in: costly
- risk: medium

### Context
**Need and requirement.** A *need* is a spec-wide item (`NEED-017`) that says why something
matters to a *user group*, an item naming who uses the product (here GROUP-001, the author, and
GROUP-002, open-source users). A need serves one or more groups, with a confidence on each link
(F34, F39). A *requirement* belongs to an area (`LANG-R003`), refines a need, and says how the
product meets it; it is anchored to code and proven by tests. You drew the line in F15: a need says
why something matters to a user, a requirement says how the tool meets it. That came after the old
need 001 said only that the tool reports drift, which nobody could act on.

**EARS** (Easy Approach to Requirements Syntax, Rolls-Royce, 2009) is the template requirements
follow: optional opening clauses, then `<subject> SHALL <response>`. Its patterns, with
requirements from this spec:

- plain: "spottor SHALL hold each item in a file of its own."
- event: "WHEN a human toggles activity on, spottor SHALL start a period in the activity log."
- state: "WHILE an area is deferred, spottor SHALL hold each of its items deferred with it."
- unwanted: "IF a requirement does not follow the pattern of a requirement, THEN spottor SHALL
  report an error."
- option: "WHERE an author asks for JSON, spottor SHALL print one JSON object for each diagnostic."

A need would use only the plain pattern, with SHALL or SHALL NOT.

**Why it matters.** The *controlled language* checks every statement: known words only, at most
25 words, and no modal word except SHALL ("can", "should" and "would" are refused). The shape
decides which checks a need gets, what an agent writes the first time (NEED-016), and whether a
newcomer on the rendered needs page can tell a need from a requirement at a glance.

**History.** The 31 needs were first written with toulmin 0.6.0, whose check forced its `The tool
SHALL ...` form on them. Their titles were written freely and read from the user's side ("A reader
can tell built from planned"). Whichever shape is picked, the 31 statements must match it; a
rewording brings back each of the 138 requirements that refine them for a short review.

Each option shows two real needs: NEED-003 (what the agent wrote) and NEED-020 (a misread file).

### Question
In what shape should the statement of a need be written?

### Options
- **A. One free sentence.** Checked like a decision's ruling: known words, length, no modal; no
  pattern and no fixed subject. NEED-003: "How much of each item the agent wrote stays visible to
  an author, who judges and compares the parts later." NEED-020: "A check that passes has read
  every spec file whole and right." **Gain:** the author picks the clearest wording, the why fits
  in the sentence, and no new pattern is built. **Cost:** nothing checks that a need names a user
  or stays about why, so mechanism can creep back in (F15); needs read unlike each other.
- **B. The user as the subject.** `<a user> <does something>`, in the present tense, since "can"
  is a refused modal; the subject is checked against declared users. NEED-003: "An author sees how
  much of each item the agent wrote, to judge and compare the parts later." NEED-020: "An author
  never sees a check pass on a spec file that spottor read wrong or only in part." **Gain:** reads
  from the user's side, as the titles do, and cannot be taken for a requirement; it puts F15's line
  into the grammar. **Cost:** a second pattern to build and teach; the users the needs name ("a
  reader", "a builder", "a developer") are not the two declared groups, so they must be declared
  or the check loosened; a need with no natural actor (NEED-020) reads strained.
- **C. The shape of a requirement.** EARS with the product as subject, and "let <a user> <act>"
  where a user acts. NEED-003: "spottor SHALL let an author see how much of each item the agent
  wrote, to judge and compare the parts later." NEED-020: "spottor SHALL NOT pass a check on a
  spec file that it read wrong or only in part." **Gain:** one grammar and one parser for needs and
  requirements, with every language check; product-side needs fit as easily as user-side ones.
  **Cost:** a need looks like a requirement, so the why/how line rests on the reader and the guide;
  a vague product-side need ("spottor SHALL report drift") stays writable.
- **D. A user story.** "As a <group>, I want <goal>, so that <reason>", the agile form. NEED-003:
  "As an author, I want to see how much of each item the agent wrote, so that I judge and compare
  the parts later." NEED-020: "As an author, I want no check to pass on a misread spec file, so
  that a passing check means the spec was read whole." **Gain:** the why is part of the sentence,
  and the group is named and checkable against the GROUP- items; most developers know the form.
  **Cost:** longer, so the 25-word limit bites; a third pattern, in the first person; "want" states
  a wish, which is harder to judge as met.

### Chosen
- chosen: C
A need's statement goes through the same EARS parser as a requirement's (off the pattern is error
L003). Its subject must be a declared subject (L004), and warning L012 asks for the product rather
than a system ("write `spottor SHALL let <a user> <act>`"). A need written as in B ("An author
sees ...") fails L004 as an undeclared subject. The agent's reasons: no ruling asked for a change,
and a new shape rewrites every need. It was the least sure of all its language choices: its own
draft (SG-LANG-05) had proposed B, with "A developer can explain ..." as the example, which the
modal check would refuse. Note that `guides/need.md` still tells authors to write B and not
"The tool SHALL ...", which contradicts the check; one of the two must change whatever you pick.
Changing to B or D costs a new pattern beside `src/lang/ears.rs`, a new subject rule in
`src/lang/text.rs`, the guide, 31 needs reworded with `amend --wording-only`, and a short review of
the 138 requirements under them.
- code: `src/lang/ears.rs::parse`, `src/lang/text.rs::<Scan<'_,'a,'_>>::statement`, `src/lang/text.rs::<Scan<'_,'a,'_>>::subject`, `guides/need.md`
- tests: `tests/lang.rs::a_requirement_off_the_pattern_of_a_requirement_is_an_error`, `src/lang/ears.rs::tests::each_legal_pattern_parses_with_its_subject`, `src/lang/ears.rs::tests::a_statement_off_the_pattern_is_refused_with_why`

## RV-LANG-D004. Which subjects a requirement may name
- about: LANG-D004
- group: decision
- confidence: medium
- lock-in: costly
- risk: medium

### Context
The *subject* of a requirement is the noun phrase before SHALL: who does the act. In "spottor
SHALL hold each item in a file of its own", the subject is spottor, the *product*. A larger spec
may want to name a part instead: "the index SHALL ...". Such a named part is a *system*. The
question is which subjects spottor accepts, how a spec names them, and whether spottor checks them.

**Why it matters.** The subject tells a reader which part answers for the behaviour. Scenario: one
author writes "the cache SHALL drop an entry whose file changed", another writes "the parse cache
SHALL ..." about the same part. With no check, the two names go unseen, and a reader thinks there
are two parts. The other way round, a rule too strict forces "spottor SHALL" onto a statement
that is really about one part, so a spec at component level reads less precisely.

**Research** (briefing 1b, for session 1):
- EARS wants one explicit system name in each statement, not a vague "the system".
- The INCOSE guide to writing requirements (rule R3) says the subject is the entity at the
  requirement's level (system, subsystem, component); a requirement at the wrong level moves.
  Ivy Hooks calls a system spec full of subsystem subjects the "subject trap".
- GEARS (2025, for specs that drive AI coding) accepts any noun: service, agent, function.

**toulmin 0.6.0** accepted only `the <system>`, where the system is a dictionary term of kind
system. Its spec said "the tool" everywhere, and a proper name such as `toulmin SHALL` was refused.

**What you said.** F13: "the" should not be forced, and one system or one per area is perhaps a
setting. Session 1, Q4, you first asked "what promotes the most understanding?", then answered
(2026-11-24): a requirement's subject is "either the product, by its proper name with no 'the', or
a system, subsystem or area, as fits the requirement"; how subjects are declared and checked was
left to the language session.

**What it touches.** The shape of a need (a need's subject), the dictionary (a system is a term),
and all 138 requirements of this spec, which name spottor and so stay valid under every option.

### Question
Which subjects may a requirement name, and does spottor check them?

### Options
- **A. The product only.** Every requirement says `spottor SHALL`; there are no systems to
  declare. **Gain:** nothing to set up, one reading everywhere, and EARS's explicit name.
  **Cost:** a requirement about one part cannot name it, so a large product reads as one block;
  it narrows your Q4 answer, which allowed a system.
- **B. Declared subjects, checked.** `spec.json` names the product; each system is declared, as a
  term of kind system ("the index"). Any requirement in any area may name any of them; anything
  else is an error that lists what is declared. **Gain:** a second name for a part is caught; a
  spec with one product needs no setup beyond its name. **Cost:** nothing checks that the subject
  fits the level, so a requirement under a need may name "the index"; declaring a part is one more
  step, and renaming one rewrites its statements.
- **C. Any noun phrase.** As GEARS: the subject is free, and only the usual word check applies.
  **Gain:** no setup; write "the parser SHALL" the moment it helps. **Cost:** synonyms and
  near-duplicates go unseen; a reader cannot list the parts the spec talks about.
- **D. Declared per area, level checked.** Each area lists its subjects, and a check applies
  INCOSE R3: a requirement that refines a need names the product, one that refines a requirement
  names a part from its area's list. **Gain:** the strictest reading, and it catches the subject
  trap. **Cost:** the most setup and rules to learn; a part that several areas use is declared in
  several places; this spec, with one subject, gains nothing from it yet.

### Chosen
- chosen: B
`spec.json` holds `subjects`: the product (`"spottor"`) and an optional list of systems; a
dictionary term of kind system is a system too. The product is named alone ("the spottor" is
refused with a hint); a system takes "the". Any other subject is error L004, which lists the
declared ones. This spec declares no systems. The agent's reason: a reader then knows which part
does the act; it rejected C because two names for one part could go unseen. Its draft also
proposed that an area may name its own subjects and that "one subject" be a setting; neither was
built. Confidence medium. Changing it costs little in this spec (every requirement names
spottor) but touches the `subjects` field of the format: D adds a field to `area.json` and a
level check; A drops `systems`; C drops L004.
- code: `src/lang/text.rs::<Scan<'_,'a,'_>>::subject`, `src/lang/lexicon.rs::<Lexicon<'a>>::is_system`, `src/model/setup.rs::Subjects`
- tests: `tests/lang.rs::a_subject_the_spec_does_not_declare_is_an_error`

## RV-STORE-D005. How a spec's files are laid out on disk
- about: STORE-D005
- group: decision
- confidence: medium
- lock-in: one-way
- risk: medium

### Context
A spec is a directory of JSON files, one for each *item*; you ruled that (JSON, one file per item,
2026-11-25). An item's id holds its *kind*, the type of item (need, requirement, decision, ...), and
for most kinds its *area*, a part of the product with a short code: `NEED-017`, `LANG-R003` (R for
requirement, D decision, Q question, A assumption, S spike, E report). Beside the items a spec holds
`spec.json` (title, settings, subjects, autonomy), `dictionary.json` (its terms), an `area.json`
and a dictionary for each area, and its retired items. You ruled in F10 that retired items
(deleted or superseded) leave the main files for a hidden dot file that spottor still reads. Left
open: where each file goes.

**Why it matters.** The layout is what a person browses on GitHub or in an editor, what other
programs read without spottor (NEED-021), and what git diffs and merges. Changing it later moves
every file: git then needs `--follow` to show an item's history, and every outside reader or link
breaks. This spec has 302 item files, the largest group being 31 needs. Three readers to keep in
mind: one holds "LANG-D005" and wants its file; an agent wants every decision of one area; a
reviewer wants a pull request's diff to show what changed at a glance.

**A git detail.** Two branches that add the same id create the same path, so git reports an
add/add conflict by itself, and spottor's handling of colliding ids relies on that. This holds in
any layout where the path follows from the id.

**toulmin 0.6.0** put spec-wide kinds in their own top-level directories and each area's items in
`areas/CODE/<kind>/NNN.json`; retired items stayed in place, marked by status. Comparable tools:
Doorstop keeps one directory per document with a file per item named by its full id; tools for
architecture decision records keep one flat directory of numbered files.

**What it touches.** The format (every path), the converter from 0.6.0, the id-collision handling,
and STORE-R011 (each item in a file of its own). Before the first release no compatibility on disk
is owed (WONT-001), so a change now needs no migration for other users.

### Question
Where in a spec's directory should each item's file go?

### Options
- **A. A directory for each kind and each area.** `needs/017.json`,
  `areas/LANG/requirements/003.json`, `areas/LANG/decisions/005.json`, retired items in
  `.retired/decision.json`. **Gain:** the path follows from the id by rule; an area's items sit
  together, sorted by kind; directories stay small. **Cost:** deep paths; the file name alone
  (`003.json`) says nothing in an editor tab, a search hit or a diff header; moving an item to
  another area is a file move.
- **B. One flat directory.** `items/NEED-017.json`, `items/LANG-R003.json`,
  `items/LANG-D005.json`. **Gain:** the file name is the id, so every tab, grep hit and diff line
  names the item; `ls items/LANG-*` lists an area; the least code. **Cost:** 302 files in one
  listing, and growing; browsing by kind or area needs a pattern; a very large spec is hard to
  browse in a web view.
- **C. A directory for each area, kinds mixed.** `areas/LANG/R003.json`, `areas/LANG/D005.json`,
  spec-wide items in `spec/NEED-017.json`. **Gain:** an area is one directory, its decisions
  beside the requirements that rest on them; file names carry kind and number; shallower than A.
  **Cost:** kinds interleave, sorted only by letter; the file name still lacks the area code; a
  reader wanting all decisions crosses every area, as in A.

### Chosen
- chosen: A
spottor uses A, as 0.6.0 did, with retired items and tombstones in one hidden file for each kind
(`.retired/<kind>.json`) and an area's reports in `areas/CODE/reports/`. The agent's reason: a
reader gets to an item from its id alone; it rejected B because a large spec would be hard to
browse. Confidence medium; its draft recorded the lock-in as costly, the decision as one-way. Two
loose ends from the review: STORE-R011 says each item is in a file of its own, but retired items
share a file; and a misspelled kind directory in a spec is never reported. The paths live in one
module, so the code change is small; the cost is moving all 302 files (and those of any other
spec), the converter, and the tests that build specs on disk.
- code: `src/store/layout.rs::item_path`, `src/store/layout.rs::retired_path`, `src/store/save.rs::render`
- tests: `src/store/layout.rs::tests::items_live_where_the_layout_says`

## RV-ANCHOR-D007. Spec ids written in content files
- about: ANCHOR-D007
- group: decision
- confidence: medium
- lock-in: costly
- risk: low

### Context
A *content file* is a file that items govern, such as code or a document; a *spec file* is a file
of the spec itself (F26). An *anchor* is a link stored in a requirement that points at content,
such as `src/lang/ears.rs::parse`, with a hash, so spottor reports *drift* when that content
changes. Links therefore run from the spec to the content. The question is whether content may
also name items: a comment `// LANG-R003: an off-pattern statement is an error`, or a test named
after a requirement.

**Why it matters.** Someone editing `ears.rs` wants to know which items govern it (NEED-014). There
are two ways: the file says so in a comment, or a command answers (`spottor which
src/lang/ears.rs:120` lists the items that govern that line). Scenario one: LANG-R003 is retired
and replaced by LANG-R020, or its anchor moves to another function, while the comment keeps
saying LANG-R003 and nothing tells the reader. Scenario two: a reviewer on GitHub, without spottor
installed, reads a function and sees no hint that it is specified at all.

**Facts that bear on it.** An id never changes meaning (F18: a change in meaning gets a new id),
and a retired id is kept as a tombstone, so spottor can tell whether an id written somewhere is
live, retired or unknown. Any rule that reads files for ids needs exceptions: tests build small
specs of their own whose ids match by chance, and guides and format documents show ids as
examples.

**toulmin 0.6.0** made a spec id in any file its language profiles read an error, except in an
examples directory. Other tools go the other way: OpenFastTrack and StrictDoc put requirement ids
into source comments as markers, and check that each marker names a real requirement; regulated
projects often name tests after requirement ids.

**What you said.** You widened anchors to any file (F14, F21) and asked that whoever changes content
finds the spec about it (NEED-014). You have not ruled on ids in content.

### Question
May a content file name spec items by their ids?

### Options
- **A. Allow ids freely.** Content may name any id; spottor ignores them. **Gain:** a reader without
  spottor sees the link; nothing to configure or build. **Cost:** a stale id goes unseen; the link
  lives in two places that can disagree; an agent may scatter ids through the code.
- **B. Allow ids, checked.** Content may name ids; spottor reports one that is retired or unknown,
  and could report one whose item does not anchor that file. **Gain:** readable in plain code and
  kept honest; follows OpenFastTrack and StrictDoc. **Cost:** still two places for one link; a new
  check to build and tune (an id inside a string or a log message); a live id whose requirement was
  reworded passes.
- **C. Refuse ids.** A spec id in a content file is an error; the way from a file to its items is
  `which`. Paths that need ids are listed in the configuration, each with a reason. **Gain:** one
  place for links, so nothing in the code goes stale; code stays free of ids. **Cost:** a reader
  without spottor sees nothing; exceptions to keep (tests, guides, docs); which files the scan reads
  is a choice of its own.

### Chosen
- chosen: C
A spec id in a content file is error-level, as in 0.6.0. Only ids the spec has given (live,
tombstoned or unreadable items) count, so `R003` alone or `NEED-999` passes. `spottor.toml`'s
`[govern] ids_allowed` exempts `tests/**`, `guides/**` and `docs/format.md`, each with a reason.
The agent's reasons: links run from the spec to the content, and an id in code goes stale unseen;
it rejected A because a comment naming a requirement goes stale without a check. B was not
weighed. Confidence medium; the draft recorded the lock-in as cheap, the decision as costly. The
review left a ruling open: the scan reads only governed directories and anchored files, not every
content file as the decision says; reading every file reports the ids in this repository's README
and drafts unless `ids_allowed` lists them. Moving to A drops the scan, ANCHOR-R009 and three
tests; moving to B reuses the scan and reports only retired or unknown ids. Tightening later
costs removing every id written in the meantime.
- code: `src/anchor/govern.rs::ids_in`, `src/anchor/govern.rs::given_ids`, `src/anchor/govern.rs::scan`, `spottor.toml`, `src/cli/commands/which.rs::run`
- tests: `tests/anchor.rs::a_spec_id_in_a_content_file_is_an_error`, `src/anchor/govern.rs::tests::only_ids_the_spec_has_given_count_as_spec_ids`

## RV-PARSE-D007. When a custom parser runs and when it stops
- about: PARSE-D007
- group: decision
- confidence: medium
- lock-in: costly
- risk: medium

### Context
To anchor part of a file (a function, a class), spottor must know where the part is and which
tokens it holds, so that a formatting change is not drift. Rust is built in. For other languages
you ruled (2026-11-25) that a user names a *custom parser* for a file extension: any executable,
for example `py = { custom = "tools/spottor-python" }`. spottor sends it a file's text as a line of
JSON on standard input and reads the file's parts (line range, whether it is a test, its tokens)
from standard output. Left open: when the program starts, whether spottor must be allowed to run
it, and what happens when it misbehaves.

**Why it matters.**
- *Safety:* you clone a stranger's repository and run `spottor check`. Its `spottor.toml` names
  `tools/parse.py`. If spottor runs it, a read-only check runs the stranger's code.
- *Robustness:* the parser has a bug and fails or hangs on every file. With 2,000 Python files and
  a 10-second timeout each, one check takes hours.
- *Speed:* needs NEED-025 and NEED-026 ask for a check fast enough for every edit, on large
  repositories too. The spike of the protocol (2026-11-25) measured about 0.3 ms per file over an
  open process; starting a process for each file cost about five times as much. Answers are cached
  by the file's git hash, so a warm run sends only the files that changed.

**Precedents.** git's filters come in both forms: a command started for each file, and a
long-running filter process started once per git command. Language servers and Bazel's persistent
workers stay up across many requests, the workers across builds. direnv runs a directory's
`.envrc` only after `direnv allow`, and asks again after each change to it.

**What you said.** F33: git is fast without a daemon because it skips work, and "a daemon or file
watcher is likely wanted later: a deferred need, not a non-goal".

**What it touches.** The protocol is a public promise to everyone who writes a parser, and its
version is fixed once parsers exist. A cut-off decides what an author sees when a parser breaks.

### Question
When should spottor start a custom parser, when must the user allow it, and when should spottor
give up on it?

### Options
- **A. A process for each file.** Run the program once per file: text in, parts out, exit. A trust
  step as in B. **Gain:** the simplest contract for a parser author (a script that reads standard
  input); a crash affects one file; no state is carried between files. **Cost:** about five times
  the cost per file on a cold run, more for a slow-starting language (Python, the JVM); a parser
  that hangs still costs one timeout per file unless failures are counted.
- **B. Once per run, allowed first, stopped on failures.** Start the parser when first needed and
  keep it open for the run. The user allows each parser per repository, the record kept outside the
  repository and asked again when the program changes. After several failures in a row the parser
  is stopped and its remaining files are reported unreadable. **Gain:** the start cost is paid once;
  a cloned repository never runs code unasked; a broken parser costs a few timeouts, not thousands.
  **Cost:** the protocol needs a handshake and request ids; one more command, and a step in CI and on
  each new clone; a parser with state can carry a bug from one file to the next.
- **C. Once per run, trusted like a build script.** As B, with no allow step: the configuration is
  trusted as Cargo trusts `build.rs`. **Gain:** no extra step in CI or on a fresh clone. **Cost:**
  `spottor check` on an unknown repository runs its code, so a check is no longer safe to run
  anywhere.
- **D. A daemon that outlives the run.** Started on first use, left running, and reused by later
  runs over a socket, with a trust step. **Gain:** no start cost on any run; the parser keeps its
  own index in memory; suits very large repositories. **Cost:** a process lifetime to manage, stale
  daemons after an upgrade, sockets that differ by operating system, harder debugging; the deferred
  need of F33, which no parser shows yet.

### Chosen
- chosen: B
spottor starts each custom parser at most once per run and keeps it open, speaking protocol
version 1 (a `hello` handshake, then one `read` per file). It refuses a parser the user has not
allowed with `spottor allow-parser`; the allow list lives in the user's configuration directory,
keyed by repository, extension, command and a hash of the program files, so a changed program
must be allowed again. After 3 failures in a row (an error, a malformed answer, no answer within
the timeout of 10 seconds by default, set by `timeout_ms`, or an exit) the parser is stopped for the
run. The agent's reason: the spike showed a process per file costs five times as much; it
rejected D because no parser yet shows the need. Confidence medium. A limit found in review: the
allow record is per repository root, so `check --base` cannot run a custom parser on the base
commit, and its anchors fail there. Moving to A or D means protocol version 2; dropping the trust
step removes `allow-parser` and the trust module.
- code: `src/parse/custom.rs::parts`, `src/parse/custom.rs::FAILURES_TO_STOP`, `src/parse/trust.rs::is_allowed`, `src/parse/custom.rs::start`, `src/cli/commands/allow_parser.rs::run`
- tests: `tests/parse.rs::a_custom_parser_is_started_at_most_once_in_a_run`, `tests/parse.rs::a_custom_parser_runs_only_once_the_user_allowed_it`, `tests/parse.rs::a_custom_parser_that_fails_on_several_files_in_a_row_is_stopped`, `tests/parse.rs::a_custom_parser_is_spoken_to_in_lines_of_json`

## RV-CLI-D003. How many commands spottor has
- about: CLI-D003
- group: decision
- confidence: medium
- lock-in: costly
- risk: medium

### Context
The command line is the only way an *author* (a human or an agent) writes a spec. Every write is a
command that checks the whole spec as it would be and refuses a write that adds an error. So the
set of commands is the interface an agent learns from `--help` and the guides, and what hooks and
CI scripts call. An *author act* here means one thing an author does to a spec: create an item,
reword it, link it, move it through its lifecycle, record a review.

**toulmin 0.6.0** had 40 top-level commands, and several did one thing in two or three ways: three
commands showed items (a list, a trace, and the items for a file); three added a kind of link
(a dependency, a refinement, an anchor); modes and causes each had a command to set and another to
total; several recorded kinds of review. Some go anyway: the server and lenses (the views are
markdown only), a separate fix command (F31: it is `check --fix`), and the old edit command (F18:
a command whose name says the purpose does not change).

**Why it matters.** Scenario: an agent wants to record that LANG-R003 rests on LANG-D005. With
one-purpose commands it must first pick the right link command; with one merged command it names
both items and the kind of link follows from them or from a flag. Too few commands push many flags
into each: 0.6.0's edit command accepted flags it then rejected at run time for some kinds. Too
many make `--help` a wall and repeat work. Most calls come from agents (F43: an agent absorbs churn
a human would not), but you read and run them too.

**Comparables.** `git help` lists 24 common commands out of more than a hundred. `gh` and
`kubectl` group commands by noun, as in `gh pr create`.

**What it touches.** `new` has a subcommand for each of the 11 kinds, each with only its kind's
flags; one command rewords an item; fixes are a flag of `check` (F31). These hold under every
option.

### Question
How many commands should spottor have, and how should they be cut?

### Options
- **A. About twenty, one for each author act.** Merge the overlaps: `link` and `unlink` for every
  kind of link, `show` for listing and tracing, `stats` for totals of modes and causes, `status`
  for the lifecycle, `review` for every re-check. **Gain:** one command for each thing an author
  does, about half of 0.6.0's count; short, flat names. **Cost:** merged commands carry more
  flags; the count creeps up as new acts are added; a middle ground that neither keeps 0.6.0's
  habits nor gives a tree.
- **B. Keep the forty, one purpose each.** As 0.6.0: a command per kind of link, separate commands
  to list, trace and look up a file, a pair for each of modes and causes. **Gain:** each command
  is small with few flags, and its name says exactly what it does; 0.6.0's guides and habits carry
  over. **Cost:** overlap; a long `--help`; an agent learns three ways to link and three ways to
  show.
- **C. Grouped by noun, few at the top.** About six groups with verbs under them: `spottor item
  new`, `spottor item link`, `spottor spec check`, `spottor term add`, `spottor anchor review`.
  **Gain:** a short top-level help and a tree that is easy to explore; a new verb does not grow
  the top level. **Cost:** longer commands to type and for an agent to emit; a cross-cutting act
  must be placed in one group; it breaks every habit from 0.6.0.

### Chosen
- chosen: A
spottor has 24 top-level commands: `init`, `new`, `amend`, `link`, `unlink`, `status`, `review`,
`defer`, `fire`, `move`, `term`, `word`, `check`, `show`, `render`, `fmt`, `lint-text`, `guide`,
`active`, `anchor`, `which`, `allow-parser`, `stats`, `checkin`. The draft listed 19 and folded
`which` into `show`; the build kept `which` apart and added `anchor`, `allow-parser` and `checkin`.
The agent's reason: forty commands were hard to learn and many did one thing twice. Confidence
medium. No requirement carries the decision, and spottor's check does not ask for one. Changing the
cut means renaming commands that the guides, the tests, hooks and CI scripts call.
- code: `src/cli/mod.rs::Command`, `src/cli/commands/link.rs`, `src/cli/commands/show.rs`, `guides/commands.md`
- tests: `tests/cli.rs`, `tests/commands.rs`

## RV-VIEW-D006. Which crates spottor may depend on
- about: VIEW-D006
- group: decision
- confidence: medium
- lock-in: costly
- risk: low

### Context
A *crate* is a Rust library, usually from crates.io. Each crate spottor uses, and each crate that
one pulls in, is code compiled into spottor that its author neither wrote nor reviewed. A
*dependency budget* is a rule on which crates spottor may take.

**Why it matters.** Each crate adds build time, binary size, licences to check, upgrade churn and
supply-chain risk (a compromised release reaches every user). Too strict a rule, and spottor writes
its own versions of hard things (reading git's objects, parallel hashing, a TOML parser) with bugs
of its own. Speed pulls the other way: VIEW-R009 asks for a warm check of a repository of ten
thousand files in under one second, and parallel work or a git library are the usual levers.
Scenario: a builder wants a faster cold check and adds rayon (parallel hashing) and gix (reading
git's index in-process instead of running the `git` program). Does that need a decision, a review,
or nothing?

**toulmin 0.6.0** used gix (a full git library), tokio and hyper for its web server, rayon for
parallel work, and a crate from a private git repository for its TypeScript lenses; its lockfile
lists 263 packages. Briefing 1 named the server and lenses, which also needed Node and npm, as the
main strain of 0.6.0.

**Constraints already set.** No network access (WONT-002, from F33). Markdown views only, with no
server, so nothing needs an async runtime. Rust is parsed with syn; tree-sitter was set aside partly
because it is written in C. petgraph was accepted in session 2 with the note that the dependency
budget counts it.

**What it touches.** The speed requirements, how spottor talks to git, and every later feature that
a crate would make cheap.

### Question
What rule should govern which crates spottor depends on?

### Options
- **A. Any crate that does the job well.** Check licences and security advisories (for example with
  cargo-deny), nothing more. **Gain:** fastest to build features; the best tools (rayon, gix, a diff
  crate, a file walker) are at hand. **Cost:** the tree grows (0.6.0 reached 263 packages); slower
  builds; more code nobody on the project knows; C code can arrive through a crate's own
  dependencies.
- **B. The fewest possible.** serde, serde_json and clap; write the rest by hand (a TOML subset,
  git's hashes, dates). **Gain:** the smallest tree, easy to audit, a fast build. **Cost:** a
  hand-written TOML or date parser is a source of bugs; syn cannot be avoided for Rust; time goes
  to plumbing instead of the product.
- **C. A written allowlist, enforced.** The allowed crates are listed in a file, and a check (a test
  over `Cargo.lock`, or cargo-deny's list of allowed crates) fails when any other crate appears,
  even deep in the tree. **Gain:** the rule cannot drift unseen; each new crate is a visible
  choice. **Cost:** crates deep in the tree change on routine updates and must be listed each time;
  friction on every upgrade; one more file to keep.
- **D. A short list with three bans, kept by review.** A small set of direct crates; no async
  runtime, no network crate, no code in another language (such as C); a new crate is a decision,
  judged in review rather than by a check. **Gain:** light, and the bans catch the costly cases
  while leaving room inside them. **Cost:** nothing enforces it, so drift shows only when someone
  looks; "short" is not defined.

### Chosen
- chosen: D
`Cargo.toml` has 11 direct crates: blake3 (built in its pure-Rust form, with no C or assembly),
clap, jiff, petgraph, proc-macro2, serde, serde_json, sha1, syn, thiserror and toml; tempfile only
for tests. 54 crates are built into the binary; the lockfile lists 77. spottor talks to git by
running the `git` program (for example one `git cat-file --batch` for many objects) and computes
git's hashes itself with sha1, where the draft had budgeted gix crates; so spottor needs git
installed for anything that reads history. No check enforces the list. The agent's reason: each
crate is code the author does not know; it rejected A because the build would grow and slow down.
Confidence medium. Loosening the rule is a line of `Cargo.toml` per crate; the lock-in is costly in
the other direction, since code built around a crate is hard to take it out of later.
- code: `Cargo.toml`, `src/cli/git.rs`, `src/anchor/hash.rs`
- tests: `tests/speed.rs::a_warm_check_in_a_repository_of_10000_files_takes_under_a_second`
