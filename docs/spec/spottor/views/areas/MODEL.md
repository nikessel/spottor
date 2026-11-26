# MODEL: Item model

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The kinds of item and their types, the links between them, the one lifecycle, user groups, and the grades of the statements the spec relies on.

- **Risk:** low
- **Autonomy:** default options:human_first, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |
| [DIM-003](../needs.md#dim-003) Malformed files | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |

## Requirements

### <a id="model-r001"></a>MODEL-R001 No likelihood below high confidence

> IF a grade gives a likelihood at a confidence below high, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The grade is read from a spec file at run time, where the compiler does not reach.)
- **Refines:** [NEED-008](../needs.md#need-008) A reader knows how far to trust each item
- **Cites:** [MODEL-D011](../areas/MODEL.md#model-d011) The IPCC measures; [MODEL-D012](../areas/MODEL.md#model-d012) A likelihood only at high confidence; [MODEL-D013](../areas/MODEL.md#model-d013) What carries a grade; [MODEL-D014](../areas/MODEL.md#model-d014) No state of not graded yet
- **Terms:** `confidence`, `grade`, `spottor`
- **Implemented in:** `src/model/grade.rs::RawAssessment`, `src/model/grade.rs::likelihoods_below_high`, `src/store/load.rs::<Reader<'_>>::raw_checks`
- **Enforced in:** test: `src/model/grade.rs::tests::a_likelihood_below_high_confidence_does_not_read`, test: `src/model/grade.rs::tests::raw_scan_finds_a_nested_bad_grade`, test: `tests/model_checks.rs::a_likelihood_below_high_confidence_is_an_error_and_the_file_is_not_loaded`, test: `tests/model_checks.rs::a_likelihood_at_high_confidence_is_no_error`
- **Code mode:** autonomous

At high confidence or above, a likelihood is optional. Below it, the evidence allows none.


### <a id="model-r002"></a>MODEL-R002 A reason on each later parent

> spottor SHALL hold a reason in each parent link of a requirement after the first.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D007](../areas/MODEL.md#model-d007) A reason for each extra parent
- **Terms:** `parent`, `spottor`
- **Implemented in:** `src/model/link.rs::Parents`, `src/model/link.rs::parents_without_reason`
- **Enforced in:** construction: `src/model/link.rs::Parents`, construction: `src/model/text.rs::NonEmptyText`, construction: `src/model/link.rs::LaterParent`, test: `tests/model_checks.rs::a_later_parent_without_a_reason_is_an_error`, test: `tests/model_checks.rs::a_later_parent_with_an_empty_or_blank_reason_is_an_error`
- **Code mode:** autonomous

### <a id="model-r003"></a>MODEL-R003 No cycle of parents

> IF the parent links of requirements form a cycle, THEN spottor SHALL report an error that names each item of the cycle.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (A cycle is a property of the whole graph, which no type can rule out.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [MODEL-D006](../areas/MODEL.md#model-d006) Several parents; [MODEL-D010](../areas/MODEL.md#model-d010) petgraph for the graph
- **Terms:** `parent`, `spottor`
- **Implemented in:** `src/model/checks.rs::parent_cycles`
- **Enforced in:** test: `tests/model_checks.rs::a_cycle_of_parents_is_an_error_naming_each_item`, test: `tests/model_checks.rs::a_chain_of_parents_is_no_cycle`
- **Code mode:** autonomous

### <a id="model-r004"></a>MODEL-R004 No requirement before an area

> IF a spec has no area, THEN spottor SHALL refuse a new requirement with a message that says how to add an area.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The spec files on disk decide whether an area exists, which the compiler cannot see.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [MODEL-D016](../areas/MODEL.md#model-d016) What belongs to an area; [MODEL-D017](../areas/MODEL.md#model-d017) No requirement before an area
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/cli/commands/new.rs::area_exists`, `src/model/checks.rs::requirements_in_areas`
- **Enforced in:** test: `tests/cli.rs::a_requirement_before_any_area_is_refused_with_how_to_add_one`, test: `tests/model_checks.rs::a_requirement_with_no_area_is_an_error_saying_how_to_add_one`, test: `tests/model_checks.rs::a_requirement_in_an_existing_area_is_no_error`
- **Code mode:** autonomous

### <a id="model-r005"></a>MODEL-R005 Citations follow the area dependencies

> IF an item cites an item of an area that its own area does not depend on, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The areas and their dependencies are data of a spec, which the compiler cannot see.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [MODEL-D018](../areas/MODEL.md#model-d018) Citing across areas
- **Terms:** `cite`, `spottor`
- **Implemented in:** `src/model/checks.rs::citations_across_areas`, `src/model/checks.rs::area_dependencies`
- **Enforced in:** test: `tests/model_checks.rs::a_citation_outside_the_area_dependencies_is_an_error`, test: `tests/model_checks.rs::a_citation_along_the_area_dependencies_is_no_error`
- **Code mode:** autonomous

### <a id="model-r006"></a>MODEL-R006 A grade on each link from a need to a group

> spottor SHALL hold a grade in each link from a need to a user group.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-008](../needs.md#need-008) A reader knows how far to trust each item
- **Cites:** [MODEL-D015](../areas/MODEL.md#model-d015) User groups
- **Terms:** `grade`, `spottor`
- **Implemented in:** `src/model/kinds.rs::Need::serves`, `src/model/link.rs::group_links_without_grade`
- **Enforced in:** construction: `src/model/link.rs::GroupLink`, test: `tests/commands.rs::a_need_links_a_group_only_with_a_grade`, test: `tests/model_checks.rs::a_link_from_a_need_to_a_group_without_a_grade_is_an_error`
- **Code mode:** autonomous

### <a id="model-r007"></a>MODEL-R007 The next id is computed

> spottor SHALL give each new item the id after the highest id ever given in its area.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D005](../areas/MODEL.md#model-d005) Why an item retired
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/model/spec.rs::<Spec>::next_number`
- **Enforced in:** test: `tests/commands.rs::an_id_given_once_is_not_given_again_after_a_move`, test: `tests/model_checks.rs::the_next_number_counts_retired_moved_and_unreadable_ids`, test: `tests/commands.rs::no_id_is_given_while_the_retired_file_of_its_kind_does_not_read`
- **Code mode:** autonomous

### <a id="model-r008"></a>MODEL-R008 No id held twice

> IF two items hold the same id, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/store/load.rs::retired`, `src/store/load.rs::retired_keys_twice`
- **Enforced in:** test: `tests/model_checks.rs::an_id_held_twice_is_an_error`, test: `tests/commands.rs::fmt_keeps_a_retired_item_whose_id_is_also_live`, test: `tests/commands.rs::an_id_written_twice_in_a_retired_file_is_an_error_and_the_file_is_kept`
- **Code mode:** autonomous

### <a id="model-r009"></a>MODEL-R009 No broken link

> IF a link names an item that does not exist, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D009](../areas/MODEL.md#model-d009) Where a link is held
- **Terms:** `spottor`
- **Implemented in:** `src/model/checks.rs::broken_links`
- **Enforced in:** test: `tests/model_checks.rs::a_link_to_a_missing_item_is_an_error`, test: `tests/model_checks.rs::a_link_to_a_retired_item_is_not_broken`, test: `tests/model_checks.rs::a_decision_answering_a_missing_question_is_a_broken_link`, test: `tests/model_checks.rs::a_question_answered_by_a_missing_decision_is_a_broken_link`, test: `tests/model_checks.rs::a_spike_whose_report_is_missing_is_a_broken_link`, test: `tests/model_checks.rs::an_item_superseded_by_a_missing_item_is_a_broken_link`, test: `tests/model_checks.rs::weak_grounds_on_a_missing_item_are_a_broken_link`
- **Code mode:** autonomous

### <a id="model-r010"></a>MODEL-R010 One lifecycle

> spottor SHALL hold each item in one state of the one lifecycle.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [MODEL-D001](../areas/MODEL.md#model-d001) The kinds of item; [MODEL-D002](../areas/MODEL.md#model-d002) One type for each kind; [MODEL-D003](../areas/MODEL.md#model-d003) One lifecycle; [MODEL-D019](../areas/MODEL.md#model-d019) Reports are items; [MODEL-D020](../areas/MODEL.md#model-d020) Findings
- **Terms:** `lifecycle`, `spottor`
- **Implemented in:** `src/model/lifecycle.rs::Lifecycle`
- **Enforced in:** construction: `src/model/lifecycle.rs::Lifecycle`
- **Code mode:** autonomous

### <a id="model-r011"></a>MODEL-R011 Retired items leave the main files

> WHEN an item retires, spottor SHALL move it to the file of retired items of its kind.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [MODEL-D004](../areas/MODEL.md#model-d004) What is hidden
- **Terms:** `kind`, `spottor`
- **Implemented in:** `src/cli/commands/status.rs::set`, `src/store/save.rs::render`, `src/store/save.rs::RetiredFile`, `src/store/layout.rs::retired_path`
- **Enforced in:** test: `tests/commands.rs::retiring_moves_the_item_to_the_retired_file_with_its_cause`, test: `tests/model_checks.rs::a_link_to_a_retired_item_is_not_broken`
- **Code mode:** autonomous

### <a id="model-r012"></a>MODEL-R012 A cause for each retired item

> spottor SHALL hold a cause in each retired item.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [MODEL-D005](../areas/MODEL.md#model-d005) Why an item retired
- **Terms:** `spottor`
- **Implemented in:** `src/cli/commands/status.rs::StatusArgs::cause`, `src/cli/commands/status.rs::check_cause`, `src/model/lifecycle.rs::Lifecycle::Retired`, `src/model/lifecycle.rs::RetireCause`
- **Enforced in:** construction: `src/model/lifecycle.rs::Lifecycle::Retired`, construction: `src/model/text.rs::NonEmptyText`, test: `tests/model_checks.rs::a_retired_item_whose_cause_in_words_is_empty_does_not_load`
- **Code mode:** autonomous

### <a id="model-r013"></a>MODEL-R013 Each need serves a group

> IF a need serves no user group, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-008](../needs.md#need-008) A reader knows how far to trust each item
- **Cites:** [MODEL-D015](../areas/MODEL.md#model-d015) User groups; [MODEL-D022](../areas/MODEL.md#model-d022) The two user groups
- **Terms:** `spottor`
- **Implemented in:** `src/model/checks.rs::needs_serve_groups`
- **Enforced in:** test: `tests/model_checks.rs::a_need_without_a_group_is_a_warning`
- **Code mode:** autonomous

### <a id="model-r014"></a>MODEL-R014 A decision names what it rejected

> IF a decision has no rejected option, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Terms:** `spottor`
- **Implemented in:** `src/model/checks.rs::decisions_reject_something`
- **Enforced in:** test: `tests/model_checks.rs::a_decision_without_a_rejected_option_is_a_warning`
- **Code mode:** autonomous

### <a id="model-r015"></a>MODEL-R015 A one-way requirement rests on a decision

> IF a one-way requirement cites no accepted decision, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-006](../needs.md#need-006) Decisions come before the content that carries them out
- **Terms:** `cite`, `one-way`, `spottor`
- **Implemented in:** `src/model/checks.rs::one_way_rest_on_decisions`
- **Enforced in:** test: `tests/model_checks.rs::a_one_way_requirement_rests_on_an_accepted_decision`
- **Code mode:** autonomous

### <a id="model-r016"></a>MODEL-R016 A non-goal names its guards

> IF a non-goal names no guard, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-011](../needs.md#need-011) A builder adds nothing unwanted
- **Terms:** `guard`, `spottor`
- **Implemented in:** `src/model/kinds.rs::NonGoal::guards`, `src/model/checks.rs::non_goals_name_guards`
- **Enforced in:** test: `tests/commands.rs::a_non_goal_that_names_no_guard_is_a_warning`
- **Code mode:** autonomous

### <a id="model-r017"></a>MODEL-R017 Each item holds a context

> spottor SHALL hold a context for each item.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 amended at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D023](../areas/MODEL.md#model-d023) Every item carries its context
- **Terms:** `context`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

A context holds levels, references, reviews and what it explains.


### <a id="model-r018"></a>MODEL-R018 A change of context keeps the revision

> spottor SHALL keep the revision of an item when only its context changes.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D023](../areas/MODEL.md#model-d023) Every item carries its context
- **Terms:** `context`, `revision`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="model-r019"></a>MODEL-R019 The choice apart from the options

> spottor SHALL keep the options of a decision apart from its choice.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 amended at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D024](../areas/MODEL.md#model-d024) A decision keeps its question and options apart from its answer
- **Terms:** `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

The question and the options come first, then the choice and the rejected options by key.


### <a id="model-r020"></a>MODEL-R020 A missing part of a context

> IF an item lacks a part of the context that its kind needs, THEN spottor SHALL report a diagnostic at the configured level.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D023](../areas/MODEL.md#model-d023) Every item carries its context
- **Terms:** `context`, `diagnostic`, `kind`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="model-r021"></a>MODEL-R021 The length of a level

> IF a level of a context holds more words than its configured maximum, or fewer than its minimum, THEN spottor SHALL report a warning.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D025](../areas/MODEL.md#model-d025) Context is written in levels of detail; [MODEL-D026](../areas/MODEL.md#model-d026) The configuration bounds each level for each kind
- **Terms:** `context`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="model-r022"></a>MODEL-R022 What a level counts

> spottor SHALL leave code blocks out of the word count of a level.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 amended at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D026](../areas/MODEL.md#model-d026) The configuration bounds each level for each kind
- **Terms:** `code`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

References and quotes are held apart from the levels, so they do not count either.


### <a id="model-r023"></a>MODEL-R023 A reference to no item

> IF a reference names an item that does not exist, THEN spottor SHALL report an error.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D028](../areas/MODEL.md#model-d028) A reference may quote a report
- **Terms:** `reference`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="model-r024"></a>MODEL-R024 A lost quote

> IF a quote no longer appears in the report it names, THEN spottor SHALL report an error.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D028](../areas/MODEL.md#model-d028) A reference may quote a report
- **Terms:** `quote`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="model-r025"></a>MODEL-R025 Context on command

> spottor SHALL write the context of an item on command.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D023](../areas/MODEL.md#model-d023) Every item carries its context
- **Terms:** `context`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="model-r026"></a>MODEL-R026 Options on command

> spottor SHALL write the options of an item on command.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 amended at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D024](../areas/MODEL.md#model-d024) A decision keeps its question and options apart from its answer
- **Terms:** `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

Decisions and questions hold options.


### <a id="model-r027"></a>MODEL-R027 Every option chosen or rejected

> IF an option of a decision is neither chosen nor rejected, THEN spottor SHALL report a diagnostic.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 amended at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D024](../areas/MODEL.md#model-d024) A decision keeps its question and options apart from its answer
- **Terms:** `diagnostic`, `spottor`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

Supersedes MODEL-R014 (a decision names what it rejected) once it is built.


## Decisions

### <a id="model-d001"></a>MODEL-D001 The kinds of item

> The kinds of item are need, non-goal, user group, requirement, decision, question, assumption, spike, report, finding, dimension and area.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `twelve`: The twelve kinds, with no kind for a measurement. Because: Each kind holds something the others do not hold, and a bare number is rarely useful without the report that gives it context.
- **Rejected:** `fold-questions`: Fold questions into decisions. Because: A question is open and a decision is a choice, and keeping them apart keeps each one simple to read.
- **Rejected:** `measurement`: Keep measurement as a kind. Because: A requirement that rests on a bare number cites thin grounds, and a report holds the numbers with their context.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `kind`

Ruled by nikessel in session 2, batch 1, rounds 1 to 3, and batch 3 (reports) and 5 (findings). How a dimension works is left to the topic of conditions and dimensions.


### <a id="model-d002"></a>MODEL-D002 One type for each kind

> Each kind of item, and each kind of link, has its own type in the code.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `own-type`: A type for each kind and each link. Because: The type then holds which kind needs which field, so the code has no way to build a wrong state.
- **Rejected:** `one-record`: One record shared by every kind, with optional fields. Because: A field left out on purpose and a field missing then look the same, and checks at run time do what the compiler does now.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `code`, `kind`

Ruled by nikessel in session 2, batch 1, round 3. Fixing the cascade of compiler errors is cheap when an agent does it. It would strain at around thirty kinds, not at twelve. Whether the shared fields are grouped inside each type is a question for the code.


### <a id="model-d003"></a>MODEL-D003 One lifecycle

> Every kind shares one lifecycle, and a state that only one kind has is held as data beside it.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `one`: One lifecycle, with no two states that mean the same. Because: A reader learns the states once, and no state is another word for a state of another kind.
- **Rejected:** `per-kind`: A lifecycle for each kind. Because: The kinds then name one state with different words.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `kind`, `lifecycle`

Ruled by nikessel in session 2, batch 1, round 1. Wanted later, not now, is one of the states.


### <a id="model-d004"></a>MODEL-D004 What is hidden

> An item is hidden from the main files once a reader no longer needs to see it as the project moves on.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 status at options:human_first by nikessel
- **Chosen:** `reader-test`: Hide an item that a reader no longer needs to see. Because: The main files stay short and hold only what is still read, and git keeps the rest.
- **Rejected:** `hide-decisions`: Also hide a decision once it has led to a requirement. Because: Only the decision holds the options it rejected and why, and a developer needs to explain each decision.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model

Ruled by nikessel in session 2, batch 1, rounds 1 and 2, and batch 3 and 4 (spikes). Hidden: a superseded or deleted item, an answered question, a finished or abandoned spike. Kept: an accepted decision. Where it is not clear what a user wants, a setting decides what is hidden.


### <a id="model-d005"></a>MODEL-D005 Why an item retired

> A retired item records why, as one of a typed list of causes, or as free text where none fits.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 status at options:human_first by nikessel
- **Chosen:** `typed-text`: A typed cause with free text as the fallback. Because: The common causes can be counted, and an uncommon one is still kept.
- **Rejected:** `fixed`: A fixed list of causes only. Because: An uncommon cause is then forced into a wrong one.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model

Ruled by nikessel in session 2, batch 1, round 1.


### <a id="model-d006"></a>MODEL-D006 Several parents

> A requirement can refine more than one need, non-goal or requirement, and the parent links form a graph with no cycle.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `several`: Several parents, in a graph with no cycle. Because: The standards now say one or more, every tool in the report allows it, and a reason and a review meet the costs.
- **Rejected:** `one`: One parent for each requirement. Because: A requirement that serves two parts is then split, or hides one of them.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [EV-004](../needs.md#ev-004) Research: one parent or several
- **Terms:** `parent`

Ruled by nikessel in session 2, batch 1, round 4, on the research report. Coverage counts distinct items.


### <a id="model-d007"></a>MODEL-D007 A reason for each extra parent

> The first parent link needs no reason, and each later parent link holds its own reason, in its type.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `typed`: A reason required by the type of each later link. Because: An extra parent without a reason is then impossible to write.
- **Rejected:** `optional`: An optional reason on every link. Because: An extra parent can then be written with no reason.
- **Lock-in:** costly
- **Grounds:** [EV-004](../needs.md#ev-004) Research: one parent or several
- **Terms:** `parent`

Ruled by nikessel in session 2, batch 2. The command that adds an extra parent takes the reason with it, and a file without one does not load. The rendered spec lists each requirement with several parents and their reasons.


### <a id="model-d008"></a>MODEL-D008 Specific at every level

> A requirement is specific and can be verified at every level, and a parent covers a larger part, not a more vague one.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `precise`: Every level is precise. Because: A vague parent is impossible to verify, and a wide part can be put as precisely as a narrow one.
- **Rejected:** `leaf-only`: Only a requirement with no child is specific. Because: A parent is then a heading, not a requirement.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `parent`

Ruled by nikessel in session 2, batch 1, round 2.


### <a id="model-d009"></a>MODEL-D009 Where a link is held

> Each link is held in the file of the item that cites, with the revision of its target.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `citing`: The citing item holds its links. Because: Each link belongs to one item, and two items that cite one target hold two links.
- **Rejected:** `own-files`: Links in files of their own. Because: No link is shared by several items, so a file of its own holds nothing more.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `cite`, `revision`

Ruled by nikessel in session 2, batch 2.


### <a id="model-d010"></a>MODEL-D010 petgraph for the graph

> The code holds the graph of items and links with the petgraph crate.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `petgraph`: Use petgraph. Because: It holds a graph and walks it, so the code does not write that again.
- **Rejected:** `own`: Write the graph code by hand. Because: The walks and the checks for a cycle are already written there, with tests.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `code`, `petgraph`

Ruled by nikessel in session 2, batch 2. The topic of views and footprint counts it in the budget of dependencies.


### <a id="model-d011"></a>MODEL-D011 The IPCC measures

> A grade uses the two IPCC measures, confidence and likelihood, with their definitions written down and explained in the guide.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 status at options:human_first by nikessel
- **Chosen:** `ipcc-both`: Both IPCC measures, as types reused wherever something is graded. Because: Confidence and likelihood say different things, and the IPCC scale was chosen for reasons that research can back.
- **Rejected:** `old-words`: The four likelihood words of the old tool. Because: They had bands of their own and no measure of confidence.
- **Rejected:** `one-word`: One scale of single words. Because: One word is unable to say both how sure the evidence is and how likely the statement is.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `confidence`, `grade`, `measure`

Ruled by nikessel in session 2, batches 4 and 5. That the IPCC measures model this well is itself a claim, to rest on a report.


### <a id="model-d012"></a>MODEL-D012 A likelihood only at high confidence

> A likelihood is given only at high confidence or above, and is left out where the evidence allows none.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 status at options:human_first by nikessel
- **Chosen:** `high`: The line is high confidence, as the IPCC draws it. Because: The IPCC gives a likelihood only where the evidence allows one, and the type then has no value for one below that line.
- **Rejected:** `medium`: Allow a likelihood from medium confidence. Because: It goes against the IPCC guidance the spec chose to follow.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `confidence`

Ruled by nikessel in session 2, batches 6 and 7. At high confidence and above the likelihood is optional.


### <a id="model-d013"></a>MODEL-D013 What carries a grade

> A statement about the world that the spec relies on carries a grade, and a choice, a definition or a plan does not.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `world`: Grade claims about the world, and nothing else. Because: A choice rests on its grounds, so its grade is theirs, and a grade is never forced where it has no use.
- **Rejected:** `all`: A grade on every item. Because: A grade on a choice or a plan repeats the grades of its grounds, or says nothing.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grade`, `spec`, `statement`

Ruled by nikessel in session 2, batch 7. Graded: an assumption, an active report, and the link from a need to a user group. When the agent decides for the human, it rests the decision on its own graded claim that the human would have chosen so (F47).


### <a id="model-d014"></a>MODEL-D014 No state of not graded yet

> A graded kind is always graded, and knowing nothing is very low confidence.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `very-low`: Very low confidence, not a missing grade. Because: Very low confidence is an honest grade, and a missing one says nothing.
- **Rejected:** `ungraded`: A state of not graded yet. Because: It leaves a claim that the spec rests on with no grade at all.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `confidence`, `kind`

Ruled by nikessel in session 2, batch 7.


### <a id="model-d015"></a>MODEL-D015 User groups

> A user group is a kind, each need serves one or more groups, and each link from a need to a group holds a grade.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `link-grade`: Grade each link from a need to a group. Because: One need can be sure for one group and not for another, which one grade on the need is unable to hold.
- **Rejected:** `need-grade`: The grade on the need. Because: It holds one grade where each group needs its own.
- **Rejected:** `one-base`: One set of users named for the whole spec. Because: It is unable to give one need two grades for two groups.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grade`, `kind`

Ruled by nikessel in session 2, batches 3 to 5. For now there are two groups: the author, using spottor to design software, and anyone using it as an open source tool.


### <a id="model-d016"></a>MODEL-D016 What belongs to an area

> Needs and non-goals belong to the spec, requirements always belong to an area, and decisions and questions can be either.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `by-kind`: Fixed where it is clear, and left to the author where it is not. Because: A user does not care which area meets a need, and anything specific belongs to an area.
- **Rejected:** `all-areas`: Everything in an area. Because: Needs belong to the whole spec, and some decisions, such as which areas to make, belong to no area.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `spec`

Ruled by nikessel in session 2, batch 3. A spike goes where the question it answers goes. nikessel is not highly sure that requirements of the whole spec should be ruled out.


### <a id="model-d017"></a>MODEL-D017 No requirement before an area

> The first requirement is refused until the spec has an area, and the refusal says how to add one.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `refuse`: Refuse the first requirement until an area exists. Because: A spec starts with work for the whole spec, and before the needs are known it is hard to tell what an area is.
- **Rejected:** `init-area`: Make an area when a spec is made. Because: It forces a guess at the areas before the needs show where the parts lie.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `spec`

Ruled by nikessel in session 2, batch 4.


### <a id="model-d018"></a>MODEL-D018 Citing across areas

> An item can cite an item of another area only when its own area can depend on that area.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `declared`: Check every link against the areas an area can depend on. Because: The dependencies of an area are then what its links show.
- **Rejected:** `free`: Allow any link across areas. Because: The areas an area can depend on then say nothing.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `cite`

Ruled by nikessel in session 2, batch 4.


### <a id="model-d019"></a>MODEL-D019 Reports are items

> A report is an item with an id and a status, active once written, and a review records each change to it.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `item`: Reports as items, cited by the revision of their content. Because: A report named but not written then shows in its status, and it retires by the same rules as the other kinds.
- **Rejected:** `files`: Reports as plain files that items name. Because: A report not written yet then shows only as a missing file.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `id`, `review`, `status`

Ruled by nikessel in session 2, batches 3 and 4. A finished spike is hidden, since its report is what is cited.


### <a id="model-d020"></a>MODEL-D020 Findings

> A finding is a kind with no id, kept until it is done with and then deleted, with git as the record.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `no-id`: Findings with no id, deleted when done with. Because: A finding is temporary by nature, and one that is cited over weeks has become a question or a decision.
- **Rejected:** `retire`: Retire findings as the other kinds. Because: A finding is not part of the record as a need or a requirement is.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `git`, `id`, `kind`

Ruled by nikessel in session 2, batches 5 and 6. Findings share a file, perhaps one for each area and one for the spec. A temporary id may be shown to find one.


### <a id="model-d021"></a>MODEL-D021 Low risk for now

> The item model and review stay at low risk until users show uses of spottor where a bug costs more.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `low`: Low risk for both areas, for now. Because: With no users yet, a bug costs rework and no data, and the risk rises as users come.
- **Rejected:** `expected`: Set the risk by the uses that spottor is expected to have. Because: Where spottor is going is not known yet, while a database has data to keep safe.
- **Rejected:** `medium`: Medium risk for both areas. Because: With no users yet, a bug costs rework and no data, and the risk rises as users come.
- **Lock-in:** cheap
- **Grounds:** [MODEL-A001](../areas/MODEL.md#model-a001) Only the author uses spottor
- **Terms:** `review`, `spottor`

Ruled by nikessel in session 2, batch 10, for the areas MODEL and REVIEW, to be reviewed on 2026-12-25. The risk of a tool for specs grows with how far its users depend on it and with the risk of the specs they write: high for the firmware of an aircraft, low for a personal app or this spec.


### <a id="model-d022"></a>MODEL-D022 The two user groups

> The spec has two user groups: its author, who designs software with it, and anyone who uses it as an open source tool.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `two`: Two groups, the author and open source users. Because: The needs were written for the author, and open source users ask for other things.
- **Rejected:** `one`: One group for every user. Because: One grade on each need would then hide that the author is sure and others are not.
- **Lock-in:** cheap
- **Grounds:** [EV-001](../needs.md#ev-001) Briefing 1: needs, users, non-goals, systems; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `spec`, `tool`
- **Taken on behalf of:** nikessel (very_high/very_likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with very-high confidence that nikessel agrees (F47).

Follows MODEL-D015 and batch 5. Decided by the agent for nikessel on 2026-11-25, confidence very-high; draft SG-MODL-01.


### <a id="model-d023"></a>MODEL-D023 Every item carries its context

> Every item holds a context of levels, references and reviews, kept outside its meaning.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Chosen:** `core`: A context in the core of every kind. Because: Every kind is read later by a developer who was not there, and a context outside the meaning changes no revision.
- **Rejected:** `beside`: A markdown file next to each item. Because: Check would not read it, so it would go stale unseen, as the briefs outside the spec did.
- **Rejected:** `decisions`: A context on decisions only. Because: Requirements, needs and the other kinds are also written without the human, and need the same account.
- **Lock-in:** costly
- **Terms:** `context`, `reference`, `review`

nikessel read the blind brief of AUTO-D009 (code carries its mode) on 2026-11-26 and found the spec itself too thin to review: a one-line context and one rejected option. The context replaces the rationale of every kind and the context list of a decision. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).


### <a id="model-d024"></a>MODEL-D024 A decision keeps its question and options apart from its answer

> A decision holds its question and its options apart from its choice, and a question holds options of the same shape.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Chosen:** `apart`: The question and the options, then the choice and the rejected options by key. Because: The question and the options can then be shown before the answer, and a question and a decision share one shape.
- **Rejected:** `inline`: Each summary inside the choice and the rejected options, as before. Because: The options could not be shown without the answer beside them.
- **Lock-in:** costly

Follows from showing a decision blind first (VIEW, what is shown first). Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).


### <a id="model-d025"></a>MODEL-D025 Context is written in levels of detail

> A context is written in four levels, summary, overview, detail and record, each adding to the one before.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Chosen:** `levels`: Four named levels, each adding to the last. Because: A reader can stop at any level, and the depth shown can follow how long ago a human last saw the item.
- **Rejected:** `free`: One text with no limit. Because: The reader cannot tell what to skip, and nothing signals an item that does too much.
- **Rejected:** `single`: One background text, with a limit that grows with the rung. Because: How much is shown would follow how the item was written, not what the reader knows.
- **Lock-in:** costly
- **Terms:** `context`

The idea of levels is nikessel's (round 1); the names and sizes were proposed by the agent and agreed in round 2. The writer judges how deep an item goes: a small item may stop at its summary. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).


### <a id="model-d026"></a>MODEL-D026 The configuration bounds each level for each kind

> The configuration bounds the words each level adds for each kind, with no minimum by default.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Chosen:** `level-kind`: A minimum and a maximum of words for each level and kind. Because: A requirement needs less than a decision, and a project can set the bounds it wants.
- **Rejected:** `level`: Bounds for each level, the same for every kind. Because: A requirement would get room it does not need, so the bound would not signal one that does too much.
- **Rejected:** `rung`: One bound for each rung. Because: The length would follow how the item was written, while every item is written in full.
- **Lock-in:** cheap
- **Terms:** `kind`

Defaults: a maximum of 60, 200, 400 and 600 words added for decisions and questions, and half that for every other kind (round 3, question 3). References, quotes and code blocks do not count. This repository sets no minimum. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).


### <a id="model-d027"></a>MODEL-D027 A shape sits at a level

> An option holds shapes, each at a level its writer chooses, and a context holds its shapes as code blocks in its levels.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Chosen:** `levelled`: Each shape names its level. Because: A short shape helps in the summary, and a long one belongs with the detail.
- **Rejected:** `detail`: Shapes show from the detail level only. Because: A one-line shape that would make the summary clear would be hidden.
- **Rejected:** `single`: One shape for each option, always shown. Because: A long shape would crowd the options, and a short one cannot show everything.
- **Lock-in:** costly
- **Terms:** `code`, `context`

A shape is code, pseudo code, JSON, TOML or a command: anything a markdown code block holds; diagrams later. nikessel, round 2: the shape belongs to a level the model chooses, not to a fixed one. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).


### <a id="model-d028"></a>MODEL-D028 A reference may quote a report

> A reference names an item with a pin, and may carry a sentence quoted from a report, which check holds to the report.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Chosen:** `quote`: Copied text, checked against the report. Because: The reader sees the one sentence that matters, and check finds it when the report no longer says it.
- **Rejected:** `id`: The id alone, as before. Because: The reader has to read the whole report to find the part that matters.
- **Rejected:** `section`: A selector into the markdown of the report, such as a heading. Because: It points at a section, not at the sentence, and the reader has to open the report.
- **Lock-in:** costly
- **Terms:** `pin`, `reference`

nikessel, round 1: a reference can pull out the one sentence of a report that matters, read inline. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).


## Questions

### <a id="model-q001"></a>MODEL-Q001 Requirements of the whole spec

> Whether a requirement can belong to the whole spec, outside every area.

- **Status:** proposed since 2026-11-25
- **Last write:** 2026-11-25 created at options:human_first by nikessel
- **Answer:** open

Raised by nikessel at the check-in of session 2, batch 8: the rule that a requirement belongs to an area stands for now, and nikessel is not highly sure of it.


## Assumptions

### <a id="model-a001"></a>MODEL-A001 Only the author uses spottor

> The only users of spottor are its author, on projects where a bug in spottor costs little.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 created at options:human_first by nikessel
- **Grade:** high/very_likely, review 2026-12-25
- **Signpost:** A user who depends on spottor for a spec where a bug costs users or data.
- **Verdict:** open
- **Cited by:** [MODEL-D021](../areas/MODEL.md#model-d021) Low risk for now

spottor has no code and no release yet. Its author uses it for its own spec and for personal tools.
