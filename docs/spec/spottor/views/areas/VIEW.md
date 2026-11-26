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
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D002](../areas/VIEW.md#view-d002) Markdown only; [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::area` (autonomous)
- **Enforced in:** test: `tests/view.rs::a_page_is_written_for_each_area` (autonomous)

### <a id="view-r002"></a>VIEW-R002 An index of each spec

> spottor SHALL write a markdown index of each spec with its counts.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/view/pages.rs::index` (autonomous)
- **Enforced in:** test: `tests/view.rs::the_index_counts_each_kind_by_state` (autonomous)

### <a id="view-r003"></a>VIEW-R003 Views in step

> IF a committed view differs from the view that spottor writes for the same spec, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [VIEW-D003](../areas/VIEW.md#view-d003) The views are committed
- **Terms:** `spec`, `spottor`, `view`
- **Implemented in:** `src/view/step.rs::in_step` (autonomous), `src/cli/commands/check.rs::run` (autonomous), `src/write/mod.rs::<Transaction<'a,Changed>>::check` (autonomous)
- **Enforced in:** test: `tests/view.rs::a_committed_view_that_differs_is_an_error` (autonomous), test: `tests/view.rs::a_missing_view_and_a_view_of_no_area_are_errors` (autonomous), test: `tests/view.rs::a_write_keeps_the_views_in_step` (autonomous), test: `tests/view.rs::views_in_step_are_no_error` (autonomous)

### <a id="view-r004"></a>VIEW-R004 An id with its title

> spottor SHALL show each id in a view with the title of its item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `id`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::<Page<'a>>::label` (autonomous)
- **Enforced in:** test: `tests/view.rs::each_id_in_a_view_is_shown_with_its_title` (autonomous)

### <a id="view-r005"></a>VIEW-R005 The same views each time

> spottor SHALL write the same views from the same spec.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D005](../areas/VIEW.md#view-d005) The same input gives the same output
- **Terms:** `spec`, `spottor`, `view`
- **Implemented in:** `src/view/mod.rs::<Views>::of` (autonomous)
- **Enforced in:** test: `tests/view.rs::the_same_spec_gives_the_same_views` (autonomous)

### <a id="view-r006"></a>VIEW-R006 A view of the dictionary

> spottor SHALL write a view of the dictionary of each spec.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `dictionary`, `spec`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::dictionary` (autonomous)
- **Enforced in:** test: `tests/view.rs::the_dictionary_view_lists_the_terms_of_the_spec_and_of_each_area` (autonomous)

### <a id="view-r007"></a>VIEW-R007 A trace table

> spottor SHALL write a table of each requirement with its anchors.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) The views
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/view/pages.rs::trace` (autonomous)
- **Enforced in:** test: `tests/view.rs::the_trace_table_lists_each_requirement_with_its_anchors` (autonomous), test: `tests/view.rs::the_trace_table_names_a_stale_link` (autonomous), test: `src/view/text.rs::tests::a_code_span_keeps_its_angle_brackets_and_a_lone_backtick_opens_none` (autonomous)

### <a id="view-r008"></a>VIEW-R008 A warm check within a second

> WHEN a warm check runs on a spec of five hundred items, spottor SHALL finish within one second.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [VIEW-D001](../areas/VIEW.md#view-d001) Speed targets
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/cli/commands/check.rs::run` (autonomous)
- **Enforced in:** test: `tests/speed.rs::a_warm_check_of_a_spec_of_500_items_takes_under_a_second` (autonomous)

### <a id="view-r009"></a>VIEW-R009 One second on a repository of ten thousand files

> WHEN a warm check runs in a repository of ten thousand files, spottor SHALL finish within one second.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (A speed is a property of a run, where the compiler does not reach.)
- **Refines:** [NEED-026](../needs.md#need-026) It stays fast on a very large repository
- **Cites:** [VIEW-D001](../areas/VIEW.md#view-d001) Speed targets; [VIEW-D006](../areas/VIEW.md#view-d006) The dependency budget
- **Terms:** `spottor`
- **Implemented in:** `src/cli/commands/check.rs::run` (autonomous)
- **Enforced in:** test: `tests/speed.rs::a_warm_check_in_a_repository_of_10000_files_takes_under_a_second` (autonomous)

### <a id="view-r010"></a>VIEW-R010 The choice after the options

> WHILE no human has seen a decision, spottor SHALL fold its answer after its options.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [VIEW-D007](../areas/VIEW.md#view-d007) What is shown first follows whether a human has seen the decision
- **Terms:** `spottor`
- **Implemented in:** `src/view/pages.rs::decision` (autonomous)
- **Enforced in:** test: `tests/context.rs::a_decision_no_human_saw_shows_its_answer_after_its_options` (autonomous)

**Overview.**

The answer is the choice, its reasons and the reviews; the context, the question and the options come first.

### <a id="view-r011"></a>VIEW-R011 A decision shown blind

> WHEN asked to show a decision blind, spottor SHALL leave out its choice.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [VIEW-D007](../areas/VIEW.md#view-d007) What is shown first follows whether a human has seen the decision
- **Terms:** `spottor`
- **Implemented in:** `src/view/show.rs::show` (autonomous), `src/view/show.rs::cut` (autonomous)
- **Enforced in:** test: `tests/context.rs::a_decision_shown_blind_leaves_out_its_choice` (autonomous)

### <a id="view-r012"></a>VIEW-R012 Shown to a level

> WHEN asked to show an item to a level, spottor SHALL print its context up to that level.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [VIEW-D008](../areas/VIEW.md#view-d008) spottor shows the depth it is asked for
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/view/show.rs::context_to` (autonomous), `src/view/show.rs::options_to` (autonomous)
- **Enforced in:** test: `tests/context.rs::an_item_is_shown_to_the_level_asked_for` (autonomous)

**Overview.**

The shapes of its options show up to that level too.

### <a id="view-r013"></a>VIEW-R013 Every level in the views

> spottor SHALL print every level of the context of an item in its view.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D008](../areas/VIEW.md#view-d008) spottor shows the depth it is asked for
- **Terms:** `context`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::<Page<'a>>::context` (autonomous)
- **Enforced in:** test: `tests/context.rs::the_views_print_every_level_of_a_context` (autonomous)

## Decisions

### <a id="view-d001"></a>VIEW-D001 Speed targets

> A check of a spec of 500 items in a repository of 10,000 files finishes within one second warm and within ten when cold.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`

**Overview.**

Ruled by nikessel on 2026-11-25. The agent set the same bar for a very large repository and for writes. Draft SG-VIEW-04.

- **Option** `loose`: One second warm, ten cold.
- **Option** `tight`: A tenth of a second warm.

- **Chosen:** `loose`. Because: The agent is the main user and waits a little for a call.
- **Rejected:** `tight`. Because: It costs more caching than the agent needs.

### <a id="view-d002"></a>VIEW-D002 Markdown only

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `tool`, `view`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-VIEW-01.

- **Option** `html`: Pages and a server as before.
- **Option** `markdown`: Markdown only.

<details><summary>The choice, which no human has seen yet</summary>

> The tool writes markdown views and nothing else, and a viewer in a browser is outside it.

- **Chosen:** `markdown`. Because: The old pages, server and lenses took a fifth of its requirements and needed a second runtime.
- **Rejected:** `html`. Because: They cost much and few used them.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="view-d003"></a>VIEW-D003 The views are committed

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `view`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-VIEW-02.

- **Option** `committed`: Committed views.
- **Option** `on-demand`: Views written on demand and never committed.

<details><summary>The choice, which no human has seen yet</summary>

> The views are committed beside the spec, and a check reports a view that is out of step.

- **Chosen:** `committed`. Because: The spec then reads on GitHub without the tool.
- **Rejected:** `on-demand`. Because: A reader would need the tool.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="view-d004"></a>VIEW-D004 The views

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `dictionary`, `id`, `view`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-VIEW-03.

- **Option** `one`: One long page.
- **Option** `pages`: These pages.

<details><summary>The choice, which no human has seen yet</summary>

> The views are an index, a page for each area, the needs, the decisions, the dictionary and a trace table, each id with its title.

- **Chosen:** `pages`. Because: A reader can then read the spec end to end.
- **Rejected:** `one`. Because: A large spec would be hard to read.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="view-d005"></a>VIEW-D005 The same input gives the same output

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `diagnostic`, `spec`, `view`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-VIEW-05.

- **Option** `deterministic`: Output that depends on nothing else.
- **Option** `free`: Output in any order.

<details><summary>The choice, which no human has seen yet</summary>

> The same spec and content give the same views and diagnostics, and the only outside input is the date.

- **Chosen:** `deterministic`. Because: A committed view is then only changed by a change to the spec.
- **Rejected:** `free`. Because: Views would change with no change to the spec.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="view-d006"></a>VIEW-D006 The dependency budget

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `code`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-VIEW-06.

- **Option** `budget`: A short list of crates.
- **Option** `free`: Any crate.

<details><summary>The choice, which no human has seen yet</summary>

> The product depends on a short list of crates, with no async runtime, no network crate and no code in another language.

- **Chosen:** `budget`. Because: Each crate is code that the author does not know.
- **Rejected:** `free`. Because: The build would grow and slow down.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="view-d007"></a>VIEW-D007 What is shown first follows whether a human has seen the decision

> A decision no human has seen shows its context, question and options first, with its choice, reasons and reviews folded after them.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `context`, `review`

**Overview.**

nikessel, 2026-11-26, after the blind brief of AUTO-D009 (code carries its mode). Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `answer`: Always the answer first.
- **Option** `blind`: Always blind first.
- **Option** `follow`: Blind first until a human has seen it.

- **Chosen:** `follow`. Because: The reader weighs the options before the choice where nobody checked it, and reads the answer first where someone did.
- **Rejected:** `answer`. Because: A choice nobody checked would steer the reader before they weigh the options.
- **Rejected:** `blind`. Because: A decision the reader took part in would hide an answer they already know.

### <a id="view-d008"></a>VIEW-D008 spottor shows the depth it is asked for

> The views print every level, and show prints up to the level asked for, so the reader chooses the depth.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [VIEW-D005](../areas/VIEW.md#view-d005) The same input gives the same output
- **Terms:** `view`

**Overview.**

The depth by how long ago a human last saw the item (7, 30 and 90 days) lives in the viewer and in the guide, not in spottor's output, which holds no date. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `asked`: Full views, and a level on show.
- **Option** `dated`: spottor picks the depth from the date.
- **Option** `summary`: The summary only, the rest on request.

- **Chosen:** `asked`. Because: The views stay the same for the same spec, and the agent picks the depth by the guide.
- **Rejected:** `dated`. Because: The views would change with the date, against VIEW-D005.
- **Rejected:** `summary`. Because: A reader of the committed views would never see the rest.
