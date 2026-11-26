# GUIDE: Guidance

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The guides that the binary prints, and what they tell an agent or a person to do.

- **Risk:** low
- **May depend on:** [ANCHOR](../areas/ANCHOR.md) Governed content, [AUTO](../areas/AUTO.md) Automation, [CLI](../areas/CLI.md) Command line, [LANG](../areas/LANG.md) Controlled language, [MODEL](../areas/MODEL.md) Item model, [PARSE](../areas/PARSE.md) Parsers, [REVIEW](../areas/REVIEW.md) Review, [STORE](../areas/STORE.md) Storage, [VIEW](../areas/VIEW.md) Views
- **Autonomy:** default options:human_first, ceiling autonomous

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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [GUIDE-D001](../areas/GUIDE.md#guide-d001) The guides are governed content
- **Terms:** `spottor`
- **Implemented in:** `src/cli/commands/guide.rs::run` (autonomous)
- **Enforced in:** test: `tests/guide.rs::guides_print_without_a_repository` (autonomous)

### <a id="guide-r002"></a>GUIDE-R002 A guide for each kind

> spottor SHALL print a guide for each kind of item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [GUIDE-D003](../areas/GUIDE.md#guide-d003) A guide for each kind; [MODEL-D001](../areas/MODEL.md#model-d001) The kinds of item
- **Terms:** `kind`, `spottor`
- **Implemented in:** `src/guide/mod.rs::<Topic>::text` (autonomous), `guides/` (autonomous)
- **Enforced in:** test: `tests/guide.rs::there_is_a_guide_for_each_kind` (autonomous), test: `tests/guide.rs::there_is_a_guide_for_a_finding` (autonomous)

### <a id="guide-r003"></a>GUIDE-R003 The method guide

> spottor SHALL print the method guide.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [CLI-D013](../areas/CLI.md#cli-d013) Hooks are documented, not installed; [GUIDE-D002](../areas/GUIDE.md#guide-d002) The method guide; [GUIDE-D005](../areas/GUIDE.md#guide-d005) How much to ask at once is guidance; [REVIEW-D007](../areas/REVIEW.md#review-d007) Code can start before the spec is settled
- **Terms:** `spottor`
- **Implemented in:** `src/guide/mod.rs::method` (autonomous), `guides/method.md` (autonomous)
- **Enforced in:** test: `tests/guide.rs::the_method_guide_prints_its_principles_and_how_agent_and_human_work` (autonomous)

### <a id="guide-r004"></a>GUIDE-R004 The rules at the end of help

> spottor SHALL end the help of each command that writes with the rules for what it writes.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [GUIDE-D003](../areas/GUIDE.md#guide-d003) A guide for each kind
- **Terms:** `spottor`
- **Implemented in:** `src/guide/help.rs::with_rules` (autonomous), `src/guide/help.rs::help_of` (autonomous)
- **Enforced in:** test: `tests/guide.rs::the_help_of_each_command_that_writes_ends_with_its_rules` (autonomous), test: `tests/guide.rs::new_requirement_help_ends_with_the_rules_of_a_requirement` (autonomous), test: `tests/guide.rs::check_help_ends_with_the_rules_of_fix` (autonomous)

### <a id="guide-r005"></a>GUIDE-R005 The way to disagree

> spottor SHALL print in the method guide the way to disagree that the configuration sets.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [AUTO-D019](../areas/AUTO.md#auto-d019) How the way to disagree is kept
- **Terms:** `spottor`
- **Implemented in:** `src/guide/mod.rs::disagree_of` (autonomous), `src/guide/mod.rs::method` (autonomous), `src/guide/mod.rs::GuideSection` (autonomous)
- **Enforced in:** test: `tests/guide.rs::the_method_guide_prints_the_way_to_disagree_the_configuration_sets` (autonomous)

### <a id="guide-r006"></a>GUIDE-R006 A guide on context

> spottor SHALL print a guide on writing context.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [GUIDE-D006](../areas/GUIDE.md#guide-d006) A guide on writing context
- **Terms:** `context`, `spottor`
- **Implemented in:** `guides/context.md` (autonomous), `src/guide/mod.rs::Topic` (autonomous)
- **Enforced in:** test: `tests/guide.rs::there_is_a_guide_on_writing_context` (autonomous)

## Decisions

### <a id="guide-d001"></a>GUIDE-D001 The guides are governed content

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-GUID-01.

- **Option** `files`: Markdown files built in and anchored.
- **Option** `strings`: Strings in the code.

<details><summary>The choice, which no human has seen yet</summary>

> The guides are markdown files in the repository, built into the binary, and each section is anchored by the requirement it carries out.

- **Chosen:** `files`. Because: spottor then governs its own documents as it governs those of a user.
- **Rejected:** `strings`. Because: They could not be anchored by section.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="guide-d002"></a>GUIDE-D002 The method guide

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

F9, F15, F16, F25, F30, F32. Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-GUID-02.

- **Option** `cases`: A list of cases.
- **Option** `principles`: Principles.

<details><summary>The choice, which no human has seen yet</summary>

> The method guide gives principles, not lists of cases, and holds the rules of how an agent and a human work together.

- **Chosen:** `principles`. Because: A list of cases misses the next case.
- **Rejected:** `cases`. Because: It misses the next case.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="guide-d003"></a>GUIDE-D003 A guide for each kind

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `kind`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-GUID-03.

- **Option** `one`: One guide for every kind.
- **Option** `per-kind`: A guide for each kind.

<details><summary>The choice, which no human has seen yet</summary>

> Each kind has a guide that says what it is and the rules for writing one, read before writing one.

- **Chosen:** `per-kind`. Because: An agent then writes each item right the first time.
- **Rejected:** `one`. Because: It is long, and most of it is about other kinds.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="guide-d004"></a>GUIDE-D004 When spottor pays off

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spottor`

**Overview.**

F30. Decided by the agent for nikessel on 2026-11-25, confidence very-high; draft SG-GUID-04.

- **Option** `none`: Say nothing.
- **Option** `readme`: A section of the readme.

<details><summary>The choice, which no human has seen yet</summary>

> The readme says when spottor pays off, and on a demo the agent says once that it may not, then does what the user asks.

- **Chosen:** `readme`. Because: A user deciding to adopt it needs to know.
- **Rejected:** `none`. Because: A user would learn it late.
- **Taken on behalf of:** nikessel (very_high/very_likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with very-high confidence that nikessel agrees (F47).

</details>

### <a id="guide-d005"></a>GUIDE-D005 How much to ask at once is guidance

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

F7. Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-GUID-05.

- **Option** `guidance`: Guidance only.
- **Option** `setting`: A setting.

<details><summary>The choice, which no human has seen yet</summary>

> How many questions to ask at once is guidance with things to weigh, which the human overrides.

- **Chosen:** `guidance`. Because: It depends on the person and the day.
- **Rejected:** `setting`. Because: No one number fits a person on each day.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="guide-d006"></a>GUIDE-D006 A guide on writing context

> spottor prints a guide on writing context, and the method guide points to it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `context`, `spottor`

**Overview.**

It holds the principles, what each level holds by kind, how deep to show an item by when a human last saw it, recording the reviews a person gives, and keeping context current. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `docs`: A document in the repository that spottor does not print.
- **Option** `guide`: A guide of its own.
- **Option** `kinds`: A part of the guide of each kind.

- **Chosen:** `guide`. Because: The principles hold for every kind, so one guide says them once.
- **Rejected:** `docs`. Because: An agent in another repository would not find it.
- **Rejected:** `kinds`. Because: The same principles would be repeated in every guide of a kind.
