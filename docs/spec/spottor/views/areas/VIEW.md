# VIEW: Views

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The markdown views of a spec that a person reads, and how soon and how stable the output is.

- **Risk:** low
- **May depend on:** [ANCHOR](../areas/ANCHOR.md) Governed content, [AUTO](../areas/AUTO.md) Automation, [LANG](../areas/LANG.md) Controlled language, [MODEL](../areas/MODEL.md) Item model, [PARSE](../areas/PARSE.md) Parsers, [REVIEW](../areas/REVIEW.md) Review, [STORE](../areas/STORE.md) Storage
- **Autonomy:** default options:human_first, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area STORE handles this dimension for this area. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area STORE handles this dimension for this area. |
| [DIM-003](../needs.md#dim-003) Malformed files | excluded: The area STORE handles this dimension for this area. |

## Requirements

### <a id="view-r001"></a>VIEW-R001 A view of each area

> spottor SHALL write a markdown view of each area.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D002](../areas/VIEW.md#view-d002) Markdown only; [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::area`
- **Enforced in:** test: `tests/view.rs::a_page_is_written_for_each_area`
- **Code mode:** autonomous

### <a id="view-r002"></a>VIEW-R002 An index of each spec

> spottor SHALL write a markdown index of each spec with its counts.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/view/pages.rs::index`
- **Enforced in:** test: `tests/view.rs::the_index_counts_each_kind_by_state`
- **Code mode:** autonomous

### <a id="view-r003"></a>VIEW-R003 Views in step

> IF a committed view differs from the view that spottor writes for the same spec, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [VIEW-D003](../areas/VIEW.md#view-d003) The views are committed
- **Terms:** `spec`, `spottor`, `view`
- **Implemented in:** `src/view/step.rs::in_step`, `src/cli/commands/check.rs::run`, `src/write/mod.rs::<Transaction<'a,Changed>>::check`
- **Enforced in:** test: `tests/view.rs::a_committed_view_that_differs_is_an_error`, test: `tests/view.rs::a_missing_view_and_a_view_of_no_area_are_errors`, test: `tests/view.rs::a_write_keeps_the_views_in_step`, test: `tests/view.rs::views_in_step_are_no_error`
- **Code mode:** autonomous

### <a id="view-r004"></a>VIEW-R004 An id with its title

> spottor SHALL show each id in a view with the title of its item.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `id`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::<Page<'a>>::label`
- **Enforced in:** test: `tests/view.rs::each_id_in_a_view_is_shown_with_its_title`
- **Code mode:** autonomous

### <a id="view-r005"></a>VIEW-R005 The same views each time

> spottor SHALL write the same views from the same spec.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D005](../areas/VIEW.md#view-d005) The same input gives the same output
- **Terms:** `spec`, `spottor`, `view`
- **Implemented in:** `src/view/mod.rs::<Views>::of`
- **Enforced in:** test: `tests/view.rs::the_same_spec_gives_the_same_views`
- **Code mode:** autonomous

### <a id="view-r006"></a>VIEW-R006 A view of the dictionary

> spottor SHALL write a view of the dictionary of each spec.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `dictionary`, `spec`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::dictionary`
- **Enforced in:** test: `tests/view.rs::the_dictionary_view_lists_the_terms_of_the_spec_and_of_each_area`
- **Code mode:** autonomous

### <a id="view-r007"></a>VIEW-R007 A trace table

> spottor SHALL write a table of each requirement with its anchors.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/view/pages.rs::trace`
- **Enforced in:** test: `tests/view.rs::the_trace_table_lists_each_requirement_with_its_anchors`, test: `tests/view.rs::the_trace_table_names_a_stale_link`, test: `src/view/text.rs::tests::a_code_span_keeps_its_angle_brackets_and_a_lone_backtick_opens_none`
- **Code mode:** autonomous

### <a id="view-r008"></a>VIEW-R008 A warm check within a second

> WHEN a warm check runs on a spec of five hundred items, spottor SHALL finish within one second.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [VIEW-D001](../areas/VIEW.md#view-d001) Speed targets
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/cli/commands/check.rs::run`
- **Enforced in:** test: `tests/speed.rs::a_warm_check_of_a_spec_of_500_items_takes_under_a_second`
- **Code mode:** autonomous

### <a id="view-r009"></a>VIEW-R009 One second on a repository of ten thousand files

> WHEN a warm check runs in a repository of ten thousand files, spottor SHALL finish within one second.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (A speed is a property of a run, where the compiler does not reach.)
- **Refines:** [NEED-026](../needs.md#need-026) It stays fast on a very large repository
- **Cites:** [VIEW-D001](../areas/VIEW.md#view-d001) Speed targets; [VIEW-D006](../areas/VIEW.md#view-d006) The dependency budget
- **Terms:** `spottor`
- **Implemented in:** `src/cli/commands/check.rs::run`
- **Enforced in:** test: `tests/speed.rs::a_warm_check_in_a_repository_of_10000_files_takes_under_a_second`
- **Code mode:** autonomous

### <a id="view-r010"></a>VIEW-R010 The choice after the options

> WHILE no human has seen a decision, spottor SHALL fold its answer after its options.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 amended at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [VIEW-D007](../areas/VIEW.md#view-d007) What is shown first follows whether a human has seen the decision
- **Terms:** `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

The answer is the choice, its reasons and the reviews; the context, the question and the options come first.


### <a id="view-r011"></a>VIEW-R011 A decision shown blind

> WHEN asked to show a decision blind, spottor SHALL leave out its choice.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [VIEW-D007](../areas/VIEW.md#view-d007) What is shown first follows whether a human has seen the decision
- **Terms:** `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="view-r012"></a>VIEW-R012 Shown to a level

> WHEN asked to show an item to a level, spottor SHALL print its context up to that level.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 amended at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [VIEW-D008](../areas/VIEW.md#view-d008) spottor shows the depth it is asked for
- **Terms:** `context`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

The shapes of its options show up to that level too.


### <a id="view-r013"></a>VIEW-R013 Every level in the views

> spottor SHALL print every level of the context of an item in its view.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D008](../areas/VIEW.md#view-d008) spottor shows the depth it is asked for
- **Terms:** `context`, `spottor`, `view`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

## Decisions

### <a id="view-d001"></a>VIEW-D001 Speed targets

> A check of a spec of 500 items in a repository of 10,000 files finishes within one second warm and within ten when cold.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `loose`: One second warm, ten cold. Because: The agent is the main user and waits a little for a call.
- **Rejected:** `tight`: A tenth of a second warm. Because: It costs more caching than the agent needs.
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`

Ruled by nikessel on 2026-11-25. The agent set the same bar for a very large repository and for writes. Draft SG-VIEW-04.


### <a id="view-d002"></a>VIEW-D002 Markdown only

> The tool writes markdown views and nothing else, and a viewer in a browser is outside it.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `markdown`: Markdown only. Because: The old pages, server and lenses took a fifth of its requirements and needed a second runtime.
- **Rejected:** `html`: Pages and a server as before. Because: They cost much and few used them.
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `tool`, `view`
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-VIEW-01.


### <a id="view-d003"></a>VIEW-D003 The views are committed

> The views are committed beside the spec, and a check reports a view that is out of step.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `committed`: Committed views. Because: The spec then reads on GitHub without the tool.
- **Rejected:** `on-demand`: Views written on demand and never committed. Because: A reader would need the tool.
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `view`
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-VIEW-02.


### <a id="view-d004"></a>VIEW-D004 The views

> The views are an index, a page for each area, the needs, the decisions, the dictionary and a trace table, each id with its title.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `pages`: These pages. Because: A reader can then read the spec end to end.
- **Rejected:** `one`: One long page. Because: A large spec would be hard to read.
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `dictionary`, `id`, `view`
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-VIEW-03.


### <a id="view-d005"></a>VIEW-D005 The same input gives the same output

> The same spec and content give the same views and diagnostics, and the only outside input is the date.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `deterministic`: Output that depends on nothing else. Because: A committed view is then only changed by a change to the spec.
- **Rejected:** `free`: Output in any order. Because: Views would change with no change to the spec.
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `diagnostic`, `spec`, `view`
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-VIEW-05.


### <a id="view-d006"></a>VIEW-D006 The dependency budget

> The product depends on a short list of crates, with no async runtime, no network crate and no code in another language.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `budget`: A short list of crates. Because: Each crate is code that the author does not know.
- **Rejected:** `free`: Any crate. Because: The build would grow and slow down.
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `code`
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-VIEW-06.


### <a id="view-d007"></a>VIEW-D007 What is shown first follows whether a human has seen the decision

> A decision no human has seen shows its context, question and options first, with its choice, reasons and reviews folded after them.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Chosen:** `follow`: Blind first until a human has seen it. Because: The reader weighs the options before the choice where nobody checked it, and reads the answer first where someone did.
- **Rejected:** `answer`: Always the answer first. Because: A choice nobody checked would steer the reader before they weigh the options.
- **Rejected:** `blind`: Always blind first. Because: A decision the reader took part in would hide an answer they already know.
- **Lock-in:** cheap
- **Terms:** `context`, `review`

nikessel, 2026-11-26, after the blind brief of AUTO-D009 (code carries its mode). Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).


### <a id="view-d008"></a>VIEW-D008 spottor shows the depth it is asked for

> The views print every level, and show prints up to the level asked for, so the reader chooses the depth.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Chosen:** `asked`: Full views, and a level on show. Because: The views stay the same for the same spec, and the agent picks the depth by the guide.
- **Rejected:** `dated`: spottor picks the depth from the date. Because: The views would change with the date, against VIEW-D005.
- **Rejected:** `summary`: The summary only, the rest on request. Because: A reader of the committed views would never see the rest.
- **Lock-in:** cheap
- **Grounds:** [VIEW-D005](../areas/VIEW.md#view-d005) The same input gives the same output
- **Terms:** `view`

The depth by how long ago a human last saw the item (7, 30 and 90 days) lives in the viewer and in the guide, not in spottor's output, which holds no date. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).
