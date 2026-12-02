# GUIDE: Guidance

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The guides that the binary prints, and what they tell an agent or a person to do.

- **Risk:** low
- **May depend on:** [ANCHOR](../areas/ANCHOR.md) Governed content, [AUTO](../areas/AUTO.md) Automation, [CLI](../areas/CLI.md) Command line, [LANG](../areas/LANG.md) Controlled language, [MODEL](../areas/MODEL.md) Item model, [PARSE](../areas/PARSE.md) Parsers, [REVIEW](../areas/REVIEW.md) Review, [STORE](../areas/STORE.md) Storage, [VIEW](../areas/VIEW.md) Views
- **Autonomy:** default autonomous, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |
| [DIM-003](../needs.md#dim-003) Malformed files | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |

## Requirements

### <a id="guide-r001"></a>GUIDE-R001 Guides need no repository

> spottor SHALL print each guide without a repository.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [GUIDE-D001](../areas/GUIDE.md#guide-d001) Where the text of the guides is kept
- **Terms:** `spottor`
- **Implemented in:** `src/cli/commands/guide.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/guide.rs::guides_print_without_a_repository` (before:autonomous)

**Summary.**

An agent reads the guides before any spec or repository exists, such as before `init`, so they print anywhere (F2).

**Overview.**

It covers every topic of `spottor guide`. The method guide still reads a `spottor.toml` for the way to disagree (GUIDE-R005): with no repository, the directory where it runs stands in for the root, so a configuration there is read, and an invalid `[guide] disagree` makes `spottor guide` exit 2. The other guides read nothing at run time.

**Record.**

F2 (2026-11-23): toulmin 0.6.0's `guide method` failed outside a repository, though its text is static.

- **Refers to:** [GUIDE-D001](../areas/GUIDE.md#guide-d001) Where the text of the guides is kept; [GUIDE-R005](../areas/GUIDE.md#guide-r005) The way to disagree

### <a id="guide-r002"></a>GUIDE-R002 A guide for each kind

> spottor SHALL print a guide for each kind of item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [GUIDE-D003](../areas/GUIDE.md#guide-d003) How the rules for each kind of item are given; [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds
- **Terms:** `kind`, `spottor`
- **Implemented in:** `src/guide/mod.rs::<Topic>::text` (before:autonomous), `guides/need.md` (before:autonomous), `guides/non-goal.md` (before:autonomous), `guides/group.md` (before:autonomous), `guides/dimension.md` (before:autonomous), `guides/report.md` (before:autonomous), `guides/decision.md` (before:autonomous), `guides/question.md` (before:autonomous), `guides/assumption.md` (before:autonomous), `guides/spike.md` (before:autonomous), `guides/area.md` (before:autonomous), `guides/finding.md` (before:autonomous), `guides/requirement.md#what-it-is` (before:autonomous), `guides/requirement.md#rules-for-writing-one` (before:autonomous)
- **Enforced in:** test: `tests/guide.rs::there_is_a_guide_for_each_kind` (before:autonomous), test: `tests/guide.rs::there_is_a_guide_for_a_finding` (before:autonomous)

**Summary.**

An agent reads the rules of a kind just before writing one, so that it writes the item right the first time (NEED-016).

**Overview.**

It covers the kinds of MODEL-D001. An area and a finding have guides too, though neither is a kind. Each guide has a section on what the kind is and one on the rules for writing it; the second is what `new <kind> --help` ends with (GUIDE-R004).

It leaves out whether the rules are right or complete. The tests check that each guide prints with both sections, not what they say.

**Detail.**

The anchor is the whole `guides/` directory, so a change to any guide, the method guide included, brings this requirement back.

The need guide and the check of a need's pattern (LANG-R015) teach the same form, `<user group> needs <subject> to <response>` (LANG-D011).

- **Refers to:** [GUIDE-D003](../areas/GUIDE.md#guide-d003) How the rules for each kind of item are given; [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds; [GUIDE-R004](../areas/GUIDE.md#guide-r004) The rules at the end of help; [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement; [LANG-R015](../areas/LANG.md#lang-r015) The pattern of a need

### <a id="guide-r003"></a>GUIDE-R003 The method guide

> spottor SHALL print the method guide.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [CLI-D013](../areas/CLI.md#cli-d013) Whether spottor installs git hooks; [GUIDE-D005](../areas/GUIDE.md#guide-d005) How the amount the agent asks at once is set; [GUIDE-D007](../areas/GUIDE.md#guide-d007) What form the method guide takes; [GUIDE-D008](../areas/GUIDE.md#guide-d008) Where the rules of working with a human are kept; [REVIEW-D007](../areas/REVIEW.md#review-d007) Whether code can start before the spec is reviewed
- **Terms:** `spottor`
- **Implemented in:** `src/guide/mod.rs::method` (before:autonomous), `guides/method.md:3-7` (before:autonomous), `guides/method.md#principles-of-a-spec` (before:autonomous), `guides/method.md#how-an-agent-and-a-human-work-together` (before:autonomous), `guides/method.md#check-ins` (before:autonomous), `guides/method.md#how-much-to-ask-at-once` (before:autonomous), `guides/method.md#review-points-and-deferrals` (before:autonomous), `guides/method.md#when-spottor-pays-off` (before:autonomous), `guides/method.md#hooks-and-ci` (before:autonomous), `guides/method.md#reading-the-spec` (autonomous)
- **Enforced in:** test: `tests/guide.rs::the_method_guide_prints_its_principles_and_how_agent_and_human_work` (before:autonomous)

**Summary.**

The method guide is what an agent reads before it works on a spec with a human: the principles of a spec, and how the two work together.

**Overview.**

`spottor guide` with no topic prints it. Its sections carry several decisions: how much to ask at once (GUIDE-D005), the way to disagree and check-ins (AUTO-D019, AUTO-D020), what ends a deferral that came back (REVIEW-D015), code before the spec is settled (REVIEW-D007), hooks and CI (CLI-D013), when spottor pays off (GUIDE-D004), and reading a spec through any viewer (GUIDE-D010). It points to the guide on context.

The test checks that each section heading is there, not what the section says; whether the text matches its decisions is checked by reading.

- **Refers to:** [GUIDE-D007](../areas/GUIDE.md#guide-d007) What form the method guide takes; [GUIDE-D008](../areas/GUIDE.md#guide-d008) Where the rules of working with a human are kept; [GUIDE-D004](../areas/GUIDE.md#guide-d004) Where spottor says when it pays off; [AUTO-D020](../areas/AUTO.md#auto-d020) How check-ins are kept; [GUIDE-R006](../areas/GUIDE.md#guide-r006) A guide on context; [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back; [GUIDE-D010](../areas/GUIDE.md#guide-d010) A spec is read through any viewer

### <a id="guide-r004"></a>GUIDE-R004 The rules at the end of help

> spottor SHALL end the help of each command that writes with the rules for what it writes.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [GUIDE-D003](../areas/GUIDE.md#guide-d003) How the rules for each kind of item are given
- **Terms:** `spottor`
- **Implemented in:** `src/guide/help.rs::with_rules` (before:autonomous), `src/guide/help.rs::help_of` (before:autonomous), `guides/commands.md` (before:autonomous)
- **Enforced in:** test: `tests/guide.rs::the_help_of_each_command_that_writes_ends_with_its_rules` (before:autonomous), test: `tests/guide.rs::new_requirement_help_ends_with_the_rules_of_a_requirement` (before:autonomous), test: `tests/guide.rs::check_help_ends_with_the_rules_of_fix` (before:autonomous)

**Summary.**

An agent often reads a command's `--help` rather than a guide, so the help of each command that writes ends with the rules for what it writes.

**Overview.**

`new <kind>` ends with the rules section of the kind's guide; every other command that writes ends with its section of `guides/commands.md`, and the subcommands of `term` and `word` with their command's. A command that only reads ends with nothing. `allow-parser` counts as reading: it writes the user's trust list, not the spec.

Each command is sorted by hand into writes or reads; a test fails on a command left unsorted, so a new one cannot slip past.

**Detail.**

```text
$ spottor context --help
...
Rules for what it writes:

- Write an item's context in levels: `summary` (what it is and why it exists, in two or three
  sentences), `overview`, `detail`, `record`. ...
```

**Record.**

Draft SG-GUID-03 (2026-11-25) asked for `new <kind> --help` to end with the kind's rules, as toulmin 0.6.0 did for the commands that created items. The statement widens it to every command that writes.

- **Refers to:** [GUIDE-D003](../areas/GUIDE.md#guide-d003) How the rules for each kind of item are given; [GUIDE-R002](../areas/GUIDE.md#guide-r002) A guide for each kind

### <a id="guide-r005"></a>GUIDE-R005 The way to disagree

> spottor SHALL print in the method guide the way to disagree that the configuration sets.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [AUTO-D019](../areas/AUTO.md#auto-d019) How the way to disagree is kept
- **Terms:** `spottor`
- **Implemented in:** `src/guide/mod.rs::disagree_of` (before:autonomous), `src/guide/mod.rs::method` (before:autonomous), `src/guide/mod.rs::GuideSection` (before:autonomous), `guides/method.md#the-way-to-disagree` (before:autonomous), `guides/disagree-direct.md` (before:autonomous), `guides/disagree-guided.md` (before:autonomous)
- **Enforced in:** test: `tests/guide.rs::the_method_guide_prints_the_way_to_disagree_the_configuration_sets` (before:autonomous)

**Summary.**

The agent learns from the method guide how to tell the human that something is wrong, so the guide prints the way the human set (F4).

**Overview.**

`[guide] disagree` takes `direct`, the default, or `guided`. The method guide prints the matching text in its section on disagreeing, and says whether a configuration set it or the default applies. An unknown value is an error, and `spottor guide` exits 2.

It leaves out whether the agent follows the text, which nothing can check.

**Detail.**

```toml
[guide]
disagree = "guided"     # or "direct", the default
```

**Record.**

This repository's `spottor.toml` set no way to disagree until commit ea89c8c (2026-11-26), so its method guide printed `direct` although F4 set the project to guided.

- **Refers to:** [AUTO-D019](../areas/AUTO.md#auto-d019) How the way to disagree is kept; [GUIDE-R003](../areas/GUIDE.md#guide-r003) The method guide

### <a id="guide-r006"></a>GUIDE-R006 A guide on context

> spottor SHALL print a guide on writing context.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [GUIDE-D006](../areas/GUIDE.md#guide-d006) Where the rules for writing context are given
- **Terms:** `context`, `spottor`
- **Implemented in:** `guides/context.md` (before:autonomous), `src/guide/mod.rs::Topic` (before:autonomous)
- **Enforced in:** test: `tests/guide.rs::there_is_a_guide_on_writing_context` (before:autonomous)

**Summary.**

The rules for writing context hold for every kind, so they are one guide, `spottor guide context`, which the method guide points to.

**Overview.**

It holds the principles, what each level holds by kind, how deep to show an item by when a human last saw it, recording a person's reviews, and keeping context current.

The test checks that the guide prints with its main sections, and that the method guide names it; whether its text matches the decisions on context (MODEL-D024, D025, D027 and D035 to D038; REVIEW-D020, D022 and D029 to D032) is checked by reading.

**Record.**

Written from parts 1 and 2 of the draft `docs/drafts/context-writing.md`, which nikessel agreed to in round 3 on 2026-11-26.

- **Refers to:** [GUIDE-D006](../areas/GUIDE.md#guide-d006) Where the rules for writing context are given; [MODEL-D035](../areas/MODEL.md#model-d035) Which items carry a context; [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept; [REVIEW-D030](../areas/REVIEW.md#review-d030) How a person's review of an item is held

### <a id="guide-r007"></a>GUIDE-R007 Build a requirement in full

> spottor SHALL print in the requirement guide the rule to build each requirement in full.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D012](../areas/ANCHOR.md#anchor-d012) How a requirement built in part is marked
- **Terms:** `spottor`
- **Implemented in:** `guides/requirement.md#building-one` (before:autonomous), `guides/method.md#before-building` (before:autonomous), `guides/commands.md#anchor` (before:autonomous)
- **Enforced in:** test: `tests/guide.rs::the_guides_say_to_build_a_requirement_in_full` (before:autonomous)

**Summary.**

An agent reads the guides before it builds, so the rule to build a requirement in full, or to mark what is missing, is where it reads.

**Overview.**

The requirement guide has a section on building one; the method guide and the rules of `anchor` say the same in a sentence each.

### <a id="guide-r008"></a>GUIDE-R008 Each section of a guide is anchored

> spottor SHALL keep each guide in a markdown file whose every section a live requirement anchors.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [GUIDE-D001](../areas/GUIDE.md#guide-d001) Where the text of the guides is kept
- **Terms:** `anchor`, `live`, `spottor`
- **Implemented in:** `src/guide/mod.rs::<Topic>::text` (before:autonomous)
- **Enforced in:** test: `tests/guide.rs::each_section_of_the_guides_is_anchored_by_a_live_requirement` (before:autonomous)

**Summary.**

GUIDE-D001 keeps the guides as markdown files so that spottor's spec governs them by section: a change to one rule brings back only the requirement anchored to it.

**Overview.**

The guides are the files in `guides/`, built in with `include_str!`. A requirement anchors a whole file when it carries all of it, and a heading when a file's sections belong to different requirements, as in the method guide; the method guide's opening text is anchored by its lines. A section is a `##` heading and what follows it; the text before the first `##` is one more. The test reads spottor's own spec and fails on a section no active requirement anchors; it does not check that the requirement is the right one.

### <a id="guide-r009"></a>GUIDE-R009 The guide recommends a formatter for files read as bytes

> spottor SHALL print in the method guide that the user runs a formatter before spottor reads a file as bytes.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D003](../areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes
- **Terms:** `spottor`
- **Implemented in:** `guides/method.md#files-read-as-bytes` (before:autonomous)
- **Enforced in:** test: `tests/guide.rs::the_method_guide_recommends_a_formatter_for_files_read_as_bytes` (before:autonomous)

**Summary.**

A file read as bytes drifts on a change of layout alone; spottor runs no formatter, so the guide tells the user to run one first (PARSE-D003).

**Overview.**

The method guide's section on files read as bytes says that spottor runs no formatter, and recommends a deterministic one, which always writes the same text for the same content, in the same hook or CI step, before `spottor check`. It names the cost: every author and CI need the same formatter at the same version. Where none fits, it points to a parser in `[parsers]`.

The test checks that the section says this, not that anyone follows it.

- **Refers to:** [PARSE-D003](../areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes; [PARSE-R002](../areas/PARSE.md#parse-r002) Bytes by default

### <a id="guide-r010"></a>GUIDE-R010 The method guide says an agent runs spottor

> spottor SHALL print in the method guide that an agent runs spottor.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [GUIDE-D009](../areas/GUIDE.md#guide-d009) An agent runs spottor
- **Terms:** `spottor`
- **Implemented in:** `guides/method.md#who-runs-spottor` (autonomous)
- **Enforced in:** test: `tests/guide.rs::the_method_guide_says_an_agent_runs_spottor_and_a_person_names_the_mode` (autonomous)

**Summary.**

A write by hand can leave a wrong record, so the method guide says an agent runs spottor and a person writing by hand names the mode (GUIDE-D009).

**Overview.**

The method guide's section "Who runs spottor" says that an agent runs spottor, and gives three ways a write by hand goes wrong: no `--mode` records `autonomous`; a command an agent proposed and a person ran names the person alone; and git's `user.name` can name the wrong person. It tells a person who writes by hand to name the mode of every write with `--mode`, `facts_only` when the idea was theirs alone. The readme says the same in short.

The test checks that the section says this, not that anyone follows it.

- **Refers to:** [GUIDE-D009](../areas/GUIDE.md#guide-d009) An agent runs spottor; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records; [AUTO-R029](../areas/AUTO.md#auto-r029) The default mode is autonomous

### <a id="guide-r011"></a>GUIDE-R011 The method guide says an agent can write a viewer

> spottor SHALL print in the method guide that an agent is able to write a viewer of a spec.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [GUIDE-D010](../areas/GUIDE.md#guide-d010) A spec is read through any viewer
- **Terms:** `spec`, `spottor`
- **Implemented in:** `guides/method.md#reading-the-spec` (autonomous)
- **Enforced in:** test: `tests/guide.rs::the_method_guide_says_any_program_or_a_viewer_an_agent_writes_can_read_a_spec` (autonomous)

**Summary.**

A spec is JSON so that any program can read it, and the method guide says an agent can write a viewer of it for a person on request (GUIDE-D010).

**Overview.**

The method guide's section "Reading the spec" says that a spec is JSON, one file per item, so that any program can read it without spottor, and so can a viewer an agent writes. It tells a person to ask their agent for the view they want, from the spec's files and from `spottor show ID --format json`. The readme says the same in "Read it your way", and holds a place for the link to a spec viewer once one is published.

The test checks that the section says this, not that any viewer works.

- **Refers to:** [GUIDE-D010](../areas/GUIDE.md#guide-d010) A spec is read through any viewer; [STORE-D001](../areas/STORE.md#store-d001) The format each item is written in; [NEED-021](../needs.md#need-021) A spec is usable without the tool

## Decisions

### <a id="guide-d001"></a>GUIDE-D001 Where the text of the guides is kept

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`

**Summary.**

Where the text of spottor's guides is kept: as strings in the source code, or as markdown files built into the binary. The guides are how the rules reach the agent, so a change to them is a change to the product, and this decides whether spottor's own spec can govern them as it governs any other content (F14).

**Overview.**

A **guide** is a text that `spottor guide` prints for an agent or a person: the method guide, one per kind of item, one for the commands, one on context. The rules section of a kind's guide also ends the help of the command that writes that kind (GUIDE-R004).

An **anchor** ties a requirement to the content that carries it out, by a selector and a hash of that content. When the content changes, the requirement comes back for review. F14 widened anchors from code to any file, documents included, and a selector can name one markdown heading and its section.

It touches:
- printing a guide with no repository (GUIDE-R001), which needs the text inside the binary whatever its source;
- the method guide's part that depends on the configuration (GUIDE-R005);
- the rule that spec ids appear in no content file (ANCHOR-D007), from which the guides need an exception, since they show ids as examples.

**Detail.**

**Scenario.** Someone rewords the rule in the need guide on how to phrase a statement.
- Kept as a file, the diff is a few lines of `guides/need.md`, and an anchor on its heading brings back only the requirement that names that section.
- Kept as a string, the diff is inside a Rust constant. An anchor names the constant or the function that holds it, so any change to any rule in it brings back every requirement anchored there.

**Hard cases.**
- **Text the compiler does not see.** A file pulled in with `include_str!` fails the build when it is missing, but a missing section or a renamed heading is found only by a test.
- **Text that depends on the configuration.** The way to disagree is filled into the method guide at run time. A string is built with `format!` beside the code that reads the setting; a file needs a marker that the code replaces.
- **Reading without the tool.** Markdown files read on GitHub or in an editor; text inside Rust strings carries escapes and line joins.

**Comparable tools.** toulmin 0.6.0 kept its guides as string constants in one Rust file of about 800 lines, joined with `concat!`. rustc keeps the long explanations that `rustc --explain` prints as markdown files built into the compiler (from memory, not checked).

**Record.**

F14 (nikessel, 2026-11-23): an anchor could point to any file, documents included, and the same day it was widened: an item references content, not code. F2 (2026-11-23) found that toulmin 0.6.0's `guide` failed outside a repository, though its text is static.

Draft SG-GUID-01 (2026-11-25) set the question out, citing F14 and the anchoring of a markdown heading (SG-CONT-03). In the report of that day (EV-006), it was in the group of proposals for nikessel to skim and strike where wrong. No session batch asked it.

Built in full on 2026-11-27, when nikessel asked for each ruling to be built (batch 1). Until then GUIDE-R002 anchored the whole `guides/` directory and GUIDE-R003 the whole method guide, so a change to any rule brought both back; now each section is anchored by the requirement it carries out, and GUIDE-R008 holds every section to one.

- **Refers to:** [NEED-016](../needs.md#need-016) Items are written right the first time; [GUIDE-R001](../areas/GUIDE.md#guide-r001) Guides need no repository; [GUIDE-R005](../areas/GUIDE.md#guide-r005) The way to disagree; [ANCHOR-D007](../areas/ANCHOR.md#anchor-d007) Whether content files may name spec items by id; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings; [GUIDE-R008](../areas/GUIDE.md#guide-r008) Each section of a guide is anchored
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Silence lets it stand."

**Question.** Where should the text of the guides that spottor prints be kept?

- **Option** `files`: Markdown files in the repository, built into the binary, each section anchored by the requirement it carries out.
  - **Gains:** spottor's spec governs its guides as it asks users to govern their documents; a change to one section brings back only the requirement on it; the guides read on GitHub without the tool.
  - **Costs:** The compiler sees the files but not their sections, so a lost heading is found only by tests; text that depends on the configuration is spliced in at a marker; the text and the code that prints it sit in two places.
  - **Shape** (summary):

    ```rust
    Topic::Need => include_str!("../../guides/need.md"),
    ```

  - **Shape** (detail):

    ```json
    "anchors": {"implementation": ["guides/need.md#rules-for-writing-one"]}
    ```

- **Option** `strings`: String constants in the Rust source, beside the code that prints them, as toulmin 0.6.0 kept them.
  - **Gains:** One place for the text and the code; the compiler checks that every piece exists; text that depends on a setting is built in place; no files to keep in step.
  - **Costs:** An anchor names a constant or a function, not a section, so one change brings back every requirement on it; escapes and line joins make the text hard to read and review; spottor would not govern its own documents as it asks of users.
  - **Shape** (summary):

    ```rust
    const NEED_RULES: &str = concat!("- Name the group and what it can do ...\n", "- Say why, not how ...\n");
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The guides are markdown files in the repository, built into the binary, and each section is anchored by the requirement it carries out.

- **Chosen:** `files`. Because: spottor then governs its own documents as it governs those of a user, as the finding on anchors to any file asks.
- **Rejected:** `strings`. Because: They could not be anchored by section, so a change to one rule would bring back every requirement on the same string.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="guide-d003"></a>GUIDE-D003 How the rules for each kind of item are given

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `kind`

**Summary.**

An agent writes items of many kinds, each with rules of its own. This decides whether those rules come as one guide for every kind or as a guide per kind, read before writing one. It sets how much the agent reads before each write, and where it finds the rule that a check holds it to.

**Overview.**

The **kinds** of item are need, non-goal, group, dimension, report, requirement, decision, question, assumption and spike (MODEL-D001); an area has rules too. Each has its own: a need serves a group, a decision rejects every option but one, a requirement names its enforcer. `spottor check` reports a broken rule with a code, such as `M005 parent-without-reason`.

NEED-016 asks that the agent writes each item right the first time, so the rules have to reach it before it writes, not through a refused write after.

It touches the help of each command that writes (GUIDE-R004), which can end with the rules, the method guide (GUIDE-D007), and the list of kinds.

**Detail.**

**Scenario.** An agent is about to write its first decision.
- With a guide per kind, `spottor guide decision` prints about twenty lines: what a decision is and the rules for writing one, each rule with the check that holds it. `spottor new decision --help` can end with the same rules.
- With one guide, it prints every kind, about ten times as long; the agent reads all of it, or looks for its section.

**Hard cases.**
- **Rules shared by many kinds**, such as the controlled language or context. In guides per kind they repeat, or live in another guide the agent must also read.
- **A new kind** needs a guide of its own, or a section in the one guide.
- **Long output** costs an agent's context; a short guide read just before the write is more likely to be read whole.

**Comparable.** toulmin 0.6.0 printed a guide per kind and ended the help of each command that created an item with that kind's rules.

**Record.**

Draft SG-GUID-03 (2026-11-25) set it out, with each rule that a check enforces naming the check's code. In the report of that day (EV-006), it was among the proposals that follow from a ruling already made, which the agent writes unless a title reads wrong. No session batch asked it. In session 1 (2026-11-23), the agent's review of toulmin 0.6.0's needs proposed keeping and widening the old need that the rules are shown before writing.

- **Refers to:** [NEED-016](../needs.md#need-016) Items are written right the first time; [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds; [GUIDE-R004](../areas/GUIDE.md#guide-r004) The rules at the end of help; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Should each kind of item have a guide of its own, or should one guide hold the rules of every kind?

- **Option** `one`: One guide that holds the rules of every kind, a section for each.
  - **Gains:** One place to read and to keep; rules shared by kinds are said once; the whole set reads end to end.
  - **Costs:** Long, and most of it is about other kinds; the agent reads it all or searches it; the help of a command cannot end with one kind's part without cutting it out.
  - **Shape** (summary):

    ```text
    spottor guide items         # every kind, one section each
    ```

- **Option** `per-kind`: One guide per kind: what the kind is and the rules for writing one, each rule naming the check that holds it.
  - **Gains:** The agent reads only what applies, just before it writes; the help of the command that writes the kind can end with the same rules.
  - **Costs:** Rules shared by many kinds repeat or live in a further guide; one more file to keep for each kind.
  - **Shape** (summary):

    ```text
    spottor guide decision      # What it is; Rules for writing one
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Each kind has a guide that says what it is and the rules for writing one, read before writing one.

- **Chosen:** `per-kind`. Because: An agent then reads the rules of a kind just before it writes one, and writes it right the first time.
- **Rejected:** `one`. Because: It is long, and most of it is about other kinds.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="guide-d004"></a>GUIDE-D004 Where spottor says when it pays off

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spottor`

**Summary.**

spottor costs time on every change and pays off only on some projects (F30). This decides where that is said, and so who hears it: a person deciding whether to adopt spottor, an agent asked to set it up on a demo, or a reader of the spec.

**Overview.**

F30 says what the bet is. spottor pays off where the code must be explained, its reasons and decisions with it, and where the software will be used and maintained. It does not pay off for a demo that must work fast, or for an experiment where nobody knows yet what is wanted. Small projects are not excluded: there it is mostly a way to understand the code.

Three readers could need it:
- a person choosing whether to adopt spottor, before it is installed;
- an agent asked to set spottor up on a project that looks like a demo;
- a reader of the spec, among its needs and non-goals.

F16's test for a **non-goal** (an item naming what the product leaves out): it names something a builder would likely add unasked.

It touches the README, the method guide (GUIDE-D007), and the non-goals (NEED-011).

**Detail.**

**Scenario.** A user asks an agent to set spottor up on a weekend prototype.
- If the agent's guide says what to do, it can say once that spottor may not pay off for an experiment, and then do as asked.
- If only the README says it, the agent has nothing that tells it to speak, and a user who never read the README learns it after paying the cost.
- A person who reads the README before installing decides with the facts; no agent is involved yet.

**Hard cases.**
- **Telling a demo from an early product.** The agent can only judge by how the project looks, and may be wrong either way.
- **Nagging.** A warning repeated on every command, or a refusal, takes the choice from the user.
- **Spec or prose.** A non-goal or a need sits in the spec with grounds and comes back for review; a README or a guide does not. Yet a non-goal guards against work a builder would do, and who uses the tool is not such work.

**Comparable.** toulmin 0.6.0 ended its method guide with a short section on when not to use it: throwaway code, where running it shows whether it is right.

**Record.**

Session 1 (2026-11-23): nikessel's first answers named where it pays (a project whose scale, or whose author's wish to understand it, warrants the overhead) and where it does not: "very low risk, personal, or small projects".

Batch 2, question 5 (2026-11-23) asked whether the audience is a non-goal, with three options: a non-goal, guide prose only, or a need phrased positively. Batch 3, question 4 (2026-11-23) asked who should not use spottor, with four: a non-goal item, README advice, guide advice the agent reads at `init`, or both of the last two. nikessel's answer became F30: small projects are not excluded, using spottor is a bet, and it is not for demos or experiments. Batch 4, question 5 (2026-11-24) asked again where the advice lives; nikessel asked for more detail first. Draft SG-GUID-04 (2026-11-25).

- **Refers to:** [NEED-011](../needs.md#need-011) A builder adds nothing unwanted; [GUIDE-D007](../areas/GUIDE.md#guide-d007) What form the method guide takes

**Question.** Where should spottor say for which projects it pays off, and to whom?

- **Option** `guide`: Only a line in the guide the agent reads, so the agent tells the user when a project looks like a demo.
  - **Gains:** It reaches the user at the moment of setup, through the agent; one text to keep.
  - **Costs:** A person who decides before any agent runs never sees it; it depends on the agent's judgment of the project.
  - **Shape** (summary):

    ```markdown
    guides/method.md: On a demo or an experiment, say once that spottor may not pay off yet.
    ```

- **Option** `need`: A need phrased positively, naming the projects spottor serves, with a project's scale and risk as its grounds, and no non-goal.
  - **Gains:** It states who spottor is for as part of the spec's reasons; requirements can refine it, and its grounds can be graded and reviewed.
  - **Costs:** It tells neither the person deciding nor the agent at setup; a need asks something of the product, and an audience asks nothing of it.
- **Option** `non-goal`: A non-goal item in the spec: spottor is not for demos or experiments.
  - **Gains:** It sits in the spec with grounds and a review point, shows in the views, and comes back when its grounds change.
  - **Costs:** It guards against no work a builder would do, so it fails F16's test; a reader of the spec has already adopted spottor, and a person deciding never reads it.
  - **Shape** (summary):

    ```text
    spottor new non-goal --title "Not for demos" --guard "a builder adds ..."
    ```

- **Option** `none`: Say nothing, and leave each user to judge whether spottor fits.
  - **Gains:** Nothing to write or keep in step; no advice that is wrong for a given project; no agent second-guessing what the user asked for.
  - **Costs:** A user learns it late, after paying the cost on a demo; the bet that F30 describes is never stated to anyone.
- **Option** `readme`: A README section for a person deciding whether to adopt spottor, and a line in the method guide: on what looks like a demo, the agent says once that spottor may not pay off yet, then does as asked.
  - **Gains:** Each reader hears it where they are: the person before adopting, the agent when it starts on a demo; the agent never refuses and does not repeat itself.
  - **Costs:** Two texts to keep in step; the agent must judge what looks like a demo; nothing checks that it speaks, or that it speaks only once.
  - **Shape** (summary):

    ```markdown
    README.md: ## When spottor pays off     guides/method.md: ## When spottor pays off
    ```

  - **Shape** (detail):

    ```markdown
    ## When spottor pays off

    ... On a demo or an experiment it may not pay off yet: say so once, then do what the user asks.
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The readme says when spottor pays off, and on a demo the agent says once that it may not, then does what the user asks.

- **Chosen:** `readme`. Because: A user deciding to adopt it needs to know before the cost. The line for the agent reaches a user who never reads the first page of the repository.
- **Rejected:** `guide`. Because: A person who decides whether to adopt spottor before any agent runs would not see it.
- **Rejected:** `need`. Because: It says who spottor serves, but reaches neither the person deciding nor the agent at setup.
- **Rejected:** `non-goal`. Because: Who uses a tool is not something a builder would build, so it fails the test of a non-goal.
- **Rejected:** `none`. Because: A user would learn it late, after the cost.
- **Taken on behalf of:** nikessel (very_high/very_likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with very-high confidence that nikessel agrees (F47).

</details>

### <a id="guide-d005"></a>GUIDE-D005 How the amount the agent asks at once is set

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

An agent working with a human puts questions to them in batches, asks them to review items, and gives options with trade-offs. This decides whether how much it asks at once is a setting spottor holds or guidance the agent weighs. Too much at once wastes the human's attention; too little stalls the work.

**Overview.**

F7 states a principle: a rule goes into the tool's types where it can be enforced or where the record is wanted, and into the guide as prose otherwise. It names what is at stake here:
- how many questions in a batch;
- how many items to review at once;
- how many options to give, and how much detail on their trade-offs.

These depend on the person, the question and the time of day. Things to weigh: attention fades on a task, other sessions may be waiting on the same human, and switching between sessions has a cost of its own.

It touches the method guide (GUIDE-R003), the configuration, and the `options` rung, where the human answers before the agent shows its view (F25).

**Detail.**

**Scenario.** The agent has fourteen questions ready.
- With a setting of five per batch, it sends three batches. A human fresh in the morning would have taken all fourteen at once, and three other sessions wait on each round.
- With guidance, the agent judges from the questions and from what the human said earlier. It may judge wrong, and the human corrects it.

**Hard cases.**
- **Nothing to check.** spottor sees the writes, not the conversation, so it cannot tell how many questions were asked.
- **Questions differ.** Ten questions on names take less than two on the shape of a file format.
- **The research gives no number.** Studies of sustained attention find a fall in vigilance within 10 to 30 minutes on one task, but they measure watchfulness, not deliberate decisions, and studies of decision fatigue are contested (F7).

**Record.**

nikessel raised F7 in session 0 (2026-11-23), together with the research above. Draft SG-GUID-05 (2026-11-25) set it out. In the report of that day (EV-006), it was among the proposals that follow from a ruling already made, which the agent writes unless a title reads wrong. No session batch asked it.

- **Refers to:** [GUIDE-R003](../areas/GUIDE.md#guide-r003) The method guide; [AUTO-D019](../areas/AUTO.md#auto-d019) How the way to disagree is kept; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Should how much the agent asks of the human at once be a setting, or guidance that the agent weighs?

- **Option** `guidance`: The method guide gives the things to weigh, and the human's word overrides them.
  - **Gains:** It fits the person, the question and the day; nothing to configure; the human changes it by saying so.
  - **Costs:** Nothing holds the agent to it; its judgment varies, and a human who wants a fixed number has to say it again in each session.
  - **Shape** (summary):

    ```markdown
    ## How much to ask at once
    - Attention fades. - Others wait. - Switching costs. - The human decides.
    ```

- **Option** `setting`: A number in the configuration, such as questions per batch, that the method guide prints and the agent keeps to.
  - **Gains:** The human states it once, and every session reads it; the agent's own judgment cannot drift.
  - **Costs:** One number fits no person on every day or every kind of question; spottor cannot check it, since it sees writes, not the conversation.
  - **Shape** (summary):

    ```toml
    [guide]
    batch = 5      # questions per batch
    ```


<details><summary>The choice, which no human has seen yet</summary>

> How many questions to ask at once is guidance with things to weigh, which the human overrides.

- **Chosen:** `guidance`. Because: It depends on the person and the day, and nothing could check a number.
- **Rejected:** `setting`. Because: No one number fits a person on each day.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="guide-d006"></a>GUIDE-D006 Where the rules for writing context are given

> spottor prints a guide on writing context, and the method guide points to it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `context`, `spottor`

**Summary.**

Every item holds a **context**: an explanation in levels for a developer who was not there, written mostly by an agent. The rules for writing it have to reach that agent in any repository. This decides where those rules are given.

**Overview.**

A context (MODEL-D036) is written in four levels, `summary`, `overview`, `detail` and `record` (MODEL-D025), and is no part of what the item means. The rules for writing one hold:
- principles that apply to every kind, such as writing for a reader who was not there, and keeping a decision's context blind to its answer;
- what each level holds for each kind;
- how deep to show an item, by when a human last saw it (REVIEW-D031, VIEW-D008);
- recording the reviews a person gives (REVIEW-D020);
- keeping a context current.

An agent reads the method guide at the start and a kind's guide before writing an item of that kind (GUIDE-D007, GUIDE-D003).

**Detail.**

**Scenario.** An agent in another repository is asked to write the context of a decision. It has the spottor binary and nothing else.
- With a guide of its own, the method guide names it, and the agent reads it once, about 120 lines.
- With a part in each kind's guide, `spottor guide decision` holds what a decision's context needs, next to the other rules for a decision.
- With a document in spottor's repository, the agent finds nothing, unless someone gives it the file.

**Hard cases.**
- **Most of the rules are shared.** Twelve principles hold for every kind; what each level holds differs by kind in a few lines.
- **Samples are long.** The worked sample of a decision in the draft is over 60 long lines of JSON. It fits a document better than a printed guide.
- **Revising the rules.** In the binary, a change waits for a release; in a document, it is read at once by anyone who has the repository.

**Record.**

The design of context began on 2026-11-26, when nikessel found the spec of AUTO-D009 too thin to review. The plan for that work first put how to write context into the guides of decision and question. The draft `docs/drafts/context-writing.md` (2026-11-26) set out the principles and levels; in round 1 nikessel answered: "The principles go into the guide." Part 3 of the draft then listed this decision with three options.

- **Refers to:** [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept; [MODEL-D025](../areas/MODEL.md#model-d025) How the text of a context is divided; [REVIEW-D020](../areas/REVIEW.md#review-d020) Who records the review a person gives; [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [VIEW-D008](../areas/VIEW.md#view-d008) How deep a context is shown, and who picks; [GUIDE-D007](../areas/GUIDE.md#guide-d007) What form the method guide takes; [GUIDE-D003](../areas/GUIDE.md#guide-d003) How the rules for each kind of item are given

**Question.** Where should spottor give the rules for writing the context of an item?

- **Option** `docs`: A document in spottor's repository, which the binary does not print.
  - **Gains:** Room for long samples and the reasons behind each rule; it reads on GitHub; a revision needs no release.
  - **Costs:** An agent in another repository, with only the binary, never sees it; nothing ties the document to the version of spottor in use.
  - **Shape** (summary):

    ```text
    docs/context.md      # read on GitHub, not printed
    ```

- **Option** `guide`: A guide of its own, `spottor guide context`, which the method guide points to.
  - **Gains:** The rules shared by every kind are said once; it is in the binary, so any repository has it; the guides of the kinds stay short.
  - **Costs:** One more guide the agent must know to read; what a kind's context holds sits away from the kind's own rules, so the agent reads two guides.
  - **Shape** (summary):

    ```text
    spottor guide context      # guides/context.md, built in
    ```

- **Option** `kinds`: A part of the guide of each kind, read before writing an item of that kind.
  - **Gains:** The agent finds the rules where it already reads, just before writing; each kind says only what its own context holds.
  - **Costs:** The shared principles repeat in every kind's guide, or move to yet another place; a change to one principle edits every guide.
  - **Shape** (summary):

    ```markdown
    guides/decision.md: ## Context   (and the same section in each kind's guide)
    ```


- **Chosen:** `guide`. Because: The principles hold for every kind, so one guide says them once. The agent put this option first, before the human answered.
- **Rejected:** `docs`. Because: An agent in another repository would not find it.
- **Rejected:** `kinds`. Because: The same principles would be repeated in every guide of a kind.

### <a id="guide-d007"></a>GUIDE-D007 What form the method guide takes

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

The method guide is what an agent reads before it works on a spec with a human. This decides its form: principles the agent reasons from, or a list of cases with the right act for each. The agent meets cases nobody wrote down, so the form decides what it does then.

**Overview.**

`spottor guide` with no topic prints the method guide. Most of its content comes from what nikessel found wrong while writing this spec with toulmin 0.6.0:
- needs say why, requirements say how (F15);
- a non-goal names what a builder would likely do unasked (F16);
- the existing approach is one of the options (F9);
- after the human answers, the agent says what its own advice would have been (F25);
- an id is never given alone (F32);
- when spottor pays off (F30).

Each of these can be written as a principle with its reason, or as the cases it rules on.

It touches the guide of each kind (GUIDE-D003), how much the agent asks at once (GUIDE-D005), the way to disagree (AUTO-D019), and NEED-005, the human's need to keep knowing what was built.

**Detail.**

**Scenario.** The spec of toulmin 0.6.0 held non-goals that guarded against nothing a builder would try, and one that stated a permission (F16).
- A list of cases would name each of these after the fact: "do not write a non-goal saying the tool lets two requirements share code".
- A principle states the test once: would a capable builder, reading the needs, add this unasked? The next bad non-goal fails the same test.

**Hard cases.**
- **A principle can be read too widely or too narrowly**, and two agents may read it differently.
- **A case can be checked.** "Write an id with its title: `MODEL-R003 (no cycle of parents)`" is plain to follow and to verify; the principle behind it ("a reader does not remember an id") is not.
- **Lists grow.** Each surprise adds a case, and a long list is read less carefully than a short one.
- **Mixed.** A principle with one example, as the need guide gives, sits between the two.

**Comparable.** toulmin 0.6.0 split its method into several guides (method, modes, adopting code). Much of it was rules for particular acts, such as how to rename an item or what to do after a merge, under short headings.

**Record.**

The findings it draws on were raised by nikessel between 2026-11-23 and 2026-11-24 (F9, F15, F16, F25, F30, F32). F16 came from reading the old non-goals, and asked for the guidance to state the test rather than examples to copy.

Draft SG-GUID-02 (2026-11-25) gathered them, together with where the rules of how an agent and a human work together are kept, as one decision. In the report of that day (EV-006), it was among the proposals that follow from a ruling already made, which the agent writes unless a title reads wrong. No session batch asked it. On 2026-11-26, writing its context showed it answered two questions; it was split, and this is the first.

- **Refers to:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built; [GUIDE-D003](../areas/GUIDE.md#guide-d003) How the rules for each kind of item are given; [GUIDE-D005](../areas/GUIDE.md#guide-d005) How the amount the agent asks at once is set; [AUTO-D019](../areas/AUTO.md#auto-d019) How the way to disagree is kept; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Should the method guide give principles to reason from, or a list of cases to follow?

- **Option** `cases`: A list of cases, each with the act the agent takes, added to as new cases come up.
  - **Gains:** Each entry is concrete and easy to follow and to check; the agent has less to interpret, so two agents act alike.
  - **Costs:** It misses the case nobody wrote down, which is where guidance matters most; it grows with each surprise, and a long list is read less carefully.
  - **Shape** (summary):

    ```markdown
    - Do not write a non-goal that states a permission, such as "two requirements may anchor the same code".
    ```

- **Option** `principles`: Principles, each with its reason, from which the agent works out what to do in a case the guide does not name.
  - **Gains:** Short, and it does not go stale: the next case falls under a principle already stated; the agent learns why, so it can explain a choice to the human.
  - **Costs:** A principle can be read in more than one way, and the agent may apply it too widely or too narrowly; nothing checks how it was applied.
  - **Shape** (summary):

    ```markdown
    - **A non-goal is what a builder would likely do unasked.** List what a capable builder would add, and say that it is out.
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The method guide gives principles, not lists of cases.

- **Chosen:** `principles`. Because: A list of cases misses the next case, and a principle covers it.
- **Rejected:** `cases`. Because: It misses the next case, which is where guidance matters most.
- **Taken on behalf of:** nikessel (high, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47), as half of GUIDE-D002; it split GUIDE-D002 on 2026-11-26.

</details>

### <a id="guide-d008"></a>GUIDE-D008 Where the rules of working with a human are kept

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

An agent that works on a spec with a human follows rules about how the two work together: when it asks, how it gives options, what it says after the human answers. This decides where those rules are kept, so that the agent has them whenever it works.

**Overview.**

The rules are about the method, not about one item. Among them:
- at the `options` rung the agent gives options without its advice; after the human answers, it says what its advice would have been and whether the answer changed it (F25);
- how much the agent asks at once (GUIDE-D005);
- the way the agent disagrees with the human (AUTO-D019).

They act on the agent, and an agent has two places it reads from. One is spottor itself: its guides, printed by `spottor guide`. The other is the agent's own setup: an instructions file or a memory it loads in every session, which a human writes or the agent keeps.

It touches the form of the method guide (GUIDE-D007), the requirement that prints it (GUIDE-R003), and NEED-005, the human's need to keep knowing what was built.

**Detail.**

**Scenario.** A human works on one spec with an agent, then sets up a second agent for another part, or the first one again in a fresh setup.
- With the rules in spottor, the new agent reads them on its first `spottor guide`, at the version of spottor in use.
- With the rules in the agent's setup, the new agent has them only if the human copies them over; until then it acts by its own defaults.

**Hard cases.**
- **Rules of taste.** Some rules are one human's preference, such as asking every question in one long list because the human answers by voice. These fit the agent's setup, whatever holds for the method.
- **Who may change them.** In spottor, a change to a rule is a change to the tool, reviewed and released. In the agent's setup, the human or the agent changes it at once.
- **What a reviewer can see.** Rules in spottor are in the repository and the guide; rules in an agent's memory are visible only where that agent runs.
- **Settings.** A rule can be fixed in the guide and tuned by a setting the guide reads, as the way to disagree is.

**Comparable.** Many coding agents read a project instructions file at the root of a repository, and keep per-user memory beside it. Tools that ship with agent guidance carry it in their own documentation.

**Record.**

F25 was raised by nikessel on 2026-11-23: after the human answers at the `options` rung, the agent says what it would have advised, and says plainly if it thinks the human is wrong. The same finding set down where that rule should live. This project's agent kept its working notes in its own memory at the time.

Draft SG-GUID-02 (2026-11-25) gathered the rule with the form of the method guide, as one decision. In the report of that day (EV-006) it was among the proposals the agent writes unless a title reads wrong. No session batch asked it. On 2026-11-26, writing its context showed it answered two questions; it was split, and this is the second.

- **Refers to:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built; [GUIDE-D007](../areas/GUIDE.md#guide-d007) What form the method guide takes; [GUIDE-D005](../areas/GUIDE.md#guide-d005) How the amount the agent asks at once is set; [AUTO-D019](../areas/AUTO.md#auto-d019) How the way to disagree is kept; [GUIDE-R003](../areas/GUIDE.md#guide-r003) The method guide; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Where should the rules of how an agent and a human work together on a spec be kept?

- **Option** `guide`: In spottor's method guide, shipped with the tool and printed by `spottor guide`.
  - **Gains:** Every agent that runs spottor reads the same rules, at the version it runs; a change to them is reviewed like any change to spottor, and a human can read what the agent was told.
  - **Costs:** One set of rules for every team and human; one who wants the agent to act otherwise has only the settings the guide reads, and the guide grows with each rule.
  - **Shape** (summary):

    ```markdown
    guides/method.md: ## How an agent and a human work together
    ```

- **Option** `memory`: In the agent's own setup: an instructions file or a memory that it loads in every session.
  - **Gains:** Each human tunes how their own agent works, with no release of spottor; the rules sit where the agent already looks, and can cover work beyond spottor.
  - **Costs:** Another agent, or the same one set up again, lacks them; the rules drift between agents, and nothing in the repository shows a reviewer what the agent was told.
  - **Shape** (summary):

    ```markdown
    the agent's instructions file: - After the human answers, say what you would have advised.
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The method guide holds the rules of how an agent and a human work together.

- **Chosen:** `guide`. Because: The rules are part of how spottor is used, so every agent that uses it reads them from the tool, whatever its own setup. nikessel put these rules in the guide, not in the agent's own memory, in the finding that first asked for them.
- **Rejected:** `memory`. Because: Another agent, or the same one set up again, would lack the rules, so two of them on one spec would act in two ways.
- **Taken on behalf of:** nikessel (high, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47), as half of GUIDE-D002; it split GUIDE-D002 on 2026-11-26. nikessel had put these rules in the guide on 2026-11-23 (F25).

</details>

### <a id="guide-d009"></a>GUIDE-D009 An agent runs spottor

> spottor is run by an agent. The guides say that a write by hand can leave a wrong record, and that a person who writes by hand names its mode.

- **Status:** active since 2026-12-02
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `mode`, `spottor`

**Summary.**

Who is meant to type spottor's commands, and what a person who types them by hand must add so that the record of each write stays true.

**Overview.**

Each write records a **mode**: what the human saw and how they answered (AUTO-D023). A setup's default mode can only be `autonomous`, which says the setup let the agent choose and no human saw it (AUTO-R029). A write names no mode unless `--mode` is given, and then takes the default.

The author of a write is an agent when `SPOTTOR_AGENT` is set, else a person named by `--author` or git's `user.name`.

So a person who writes with no `--mode` is recorded as an agent's unseen choice, and a command an agent proposed that a person ran is recorded as the person's alone.

**Detail.**

**Where the wrong record comes from.** Only a write that a human answered can name an outcome, and no setup knows it ahead, so the default cannot be a seen mode (AUTO-D023). The old ladder had the same gap, hidden while this spec's default was `options:human_first`.

**What a person alone would honestly name.** With no agent in the work, every idea with an effect was the person's, which is what `facts_only` says.

**What changes with each answer.** A default that depends on the author changes the setup and the file format. Saying in the guides who runs spottor changes no code, and leaves the default as AUTO-R029 has it.

**Record.**

After building AUTO-D023, the agent told nikessel that a person writing with no `--mode` records `autonomous`, and listed two fixes without a pick: a person's default of `facts_only`, or a default that depends on the author. nikessel answered in chat on 2026-12-02 in their own way: the documentation says that spottor is meant to be run through an agent, that using it by hand can lead to wrong records, with examples, and that a person who uses it by hand sets the mode explicitly.

- **Refers to:** [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records; [AUTO-R029](../areas/AUTO.md#auto-r029) The default mode is autonomous; [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode; [GUIDE-D008](../areas/GUIDE.md#guide-d008) Where the rules of working with a human are kept; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote

**Question.** How should a write by a person, made with no mode named, keep from being recorded as the agent's choice?

- **Option** `author-default`: The setup holds one default for an agent's writes and another for a person's.
  - **Gains:** Each team sets what a person's write records, in one place.
  - **Costs:** A change to the setup and its file format, and a default for a person that is still a guess.
- **Option** `person-default`: A write by a person, with no `--mode`, records `facts_only` instead of the setup's default.
  - **Gains:** A write by hand records the person's own idea without them naming a mode.
  - **Costs:** A person who ran a command an agent proposed is recorded as having had the idea alone; the default depends on who writes, which the setup does not show.
- **Option** `say-agent-runs-it`: The readme and the method guide say that an agent runs spottor, show how a write by hand goes wrong, and tell a person who writes by hand to name the mode of each write with `--mode`.
  - **Gains:** No change to the code, the setup or the format; the default stays `autonomous`, and the reader learns why a write by hand needs a mode.
  - **Costs:** Nothing stops a person who has not read it: a write by hand with no `--mode` still records `autonomous`.

- **Chosen:** `say-agent-runs-it`. Because: spottor is built to be run by an agent. The fix belongs where a person learns to use it, with no new rule in the setup.
- **Rejected:** `author-default`. Because: It adds a setting to the format for a case the guides can stop.
- **Rejected:** `person-default`. Because: It records a mode no one named, and is wrong whenever an agent took part.

### <a id="guide-d010"></a>GUIDE-D010 A spec is read through any viewer

> A spec stays JSON. The guides say that any program can read it, and that an agent can write a viewer for a person on request.

- **Status:** active since 2026-12-02
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 status at options:agent_first:own by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `spec`

**Summary.**

How a person reads a spec whose items are JSON files, and what the guides tell them about it.

**Overview.**

Each item is a JSON file of its own (STORE-D001). Its prose is one escaped line, hard to read in a file or a diff. `spottor render` writes markdown views of the whole spec, and `spottor show` prints one item.

The views were the way to read the spec on GitHub, which meant keeping them in the repository. Markdown item files would let GitHub show each item, at the cost of two formats in one file.

nikessel kept JSON, and asked that the guides say a viewer for a spec is a program an agent writes on request.

**Detail.**

**Why JSON helps here.** Any language reads JSON with no parser of spottor's, so a viewer needs only the files and `spottor show ID --format json` for the links both ways (NEED-021).

**What a person without an agent has.** `spottor render` and `spottor show` still print the spec, so no reader is left without a way in.

**Where the link goes.** A spec viewer is to be published; the readme holds a place for its link, which stays empty until it is.

**Record.**

On seeing the directory of a spec, nikessel raised that the spec ought to read well on GitHub, and that markdown would do it. The agent laid out four formats of an item's file in batch 3 of the queue and first chose JSON with the views; after nikessel remarked that this means committing generated files, it chose markdown with a JSON block and no committed views. nikessel answered in chat on 2026-12-02 in their own way: keep JSON, since rendering the markdown is not a perfect solution either; the spec viewer will be open-sourced; and the documentation says that an agent can live-code ways to see a spec.

- **Refers to:** [STORE-D001](../areas/STORE.md#store-d001) The format each item is written in; [NEED-021](../needs.md#need-021) A spec is usable without the tool; [VIEW-R003](../areas/VIEW.md#view-r003) Views in step; [GUIDE-D009](../areas/GUIDE.md#guide-d009) An agent runs spottor

**Question.** How does a person read a spec in the form they want, when the items are JSON files?

- **Option** `agent-viewer`: The items stay JSON, and the readme and the method guide say that any program can read a spec and that an agent can write a viewer of it on request.
  - **Gains:** No change to the format or the code; each person sees the spec in the way that suits them, and nothing generated is kept in the repository for reading.
  - **Costs:** A person reading on GitHub with no agent and no spottor sees raw JSON.
- **Option** `markdown-items`: Each item is a markdown file, its prose under fixed headings and its fields in one JSON block, so that GitHub shows each item.
  - **Gains:** A single item reads well in a file and in a diff on GitHub.
  - **Costs:** Two formats in one file, a splitter for every program that reads it, and a rewrite of every item file; a folder still lists items by number, not by title.
- **Option** `views`: The items stay JSON, and the markdown views are kept in the repository as the way to read the spec on GitHub.
  - **Gains:** A person reads the whole spec on GitHub, one page per area, with no tool at all.
  - **Costs:** Generated files in the repository: each change shows twice in a pull request, and two branches that touch one area clash in its view.

- **Chosen:** `agent-viewer`. Because: It keeps one format that every program reads, and leaves how a spec is shown to whoever reads it.
- **Rejected:** `markdown-items`. Because: Markdown items do not fix the reading of a spec either, and they cost every read and write.
- **Rejected:** `views`. Because: It keeps files that spottor writes in the repository, which nikessel ruled out.

## Retired

- <a id="guide-d002"></a>GUIDE-D002 The method guide: retired 2026-11-26 (split into GUIDE-D007 and GUIDE-D008)
