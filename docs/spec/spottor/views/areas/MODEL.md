# MODEL: Item model

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The kinds of item and their types, the links between them, the one lifecycle, user groups, and the grades of the statements the spec relies on.

- **Risk:** low
- **Autonomy:** default autonomous, ceiling autonomous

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
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The grade is read from a spec file at run time, where the compiler does not reach.)
- **Refines:** [NEED-008](../needs.md#need-008) A reader knows how far to trust each item
- **Cites:** [MODEL-D012](../areas/MODEL.md#model-d012) At which confidence a likelihood may be given; [MODEL-D013](../areas/MODEL.md#model-d013) Which items and links carry a grade; [MODEL-D014](../areas/MODEL.md#model-d014) Whether a graded claim may be left ungraded; [MODEL-D030](../areas/MODEL.md#model-d030) Which measures a graded claim carries
- **Terms:** `confidence`, `grade`, `spottor`
- **Implemented in:** `src/model/grade.rs::RawAssessment` (before:autonomous), `src/model/grade.rs::likelihoods_below_high` (before:autonomous), `src/store/load.rs::<Reader<'_>>::raw_checks` (before:autonomous)
- **Enforced in:** test: `src/model/grade.rs::tests::a_likelihood_below_high_confidence_does_not_read` (before:autonomous), test: `src/model/grade.rs::tests::raw_scan_finds_a_nested_bad_grade` (before:autonomous), test: `tests/model_checks.rs::a_likelihood_below_high_confidence_is_an_error_and_the_file_is_not_loaded` (before:autonomous), test: `tests/model_checks.rs::a_likelihood_at_high_confidence_is_no_error` (before:autonomous)

**Summary.**

A likelihood claims a probability, and the IPCC gives one only at high confidence or above (MODEL-D012). This keeps grades from claiming more than is known.

**Overview.**

It covers every grade wherever it sits: an assumption, a report, a need's link to a group, and the grade a delegated decision gives its claim that the human would agree. The grade type has no value for a likelihood below high, so such a file does not read; a scan of the raw file reports it under its own code first, so the author sees which grade is wrong rather than only that the file is malformed. The command line refuses `medium/likely` when the grade is typed.

- **Refers to:** [MODEL-D012](../areas/MODEL.md#model-d012) At which confidence a likelihood may be given; [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Quotes** [EV-003](../needs.md#ev-003) Briefing 2: the item model: "A finding given a likelihood is taken to have high or very high confidence unless the text says otherwise."

### <a id="model-r002"></a>MODEL-R002 A reason on each later parent

> spottor SHALL hold a reason in each parent link of a requirement after the first.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** costly
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D007](../areas/MODEL.md#model-d007) Which parent links carry a reason
- **Terms:** `parent`, `spottor`
- **Implemented in:** `src/model/link.rs::Parents` (before:autonomous), `src/model/link.rs::parents_without_reason` (before:autonomous)
- **Enforced in:** construction: `src/model/link.rs::Parents` (before:autonomous), construction: `src/model/text.rs::NonEmptyText` (before:autonomous), construction: `src/model/link.rs::LaterParent` (before:autonomous), test: `tests/model_checks.rs::a_later_parent_without_a_reason_is_an_error` (before:autonomous), test: `tests/model_checks.rs::a_later_parent_with_an_empty_or_blank_reason_is_an_error` (before:autonomous)

**Summary.**

The first parent explains itself; each later parent must say why the requirement answers to it too (MODEL-D007), so that extra parents do not pile up without a purpose.

**Overview.**

The reason is part of the later link's type and may not be blank, so a file with a later parent and no reason does not read; a scan of the raw file names the link first. The order of the links carries meaning: unlinking the first parent makes the next one first, and its reason is dropped. Unlinking the only parent is refused. Later-parent reasons are not linted against the vocabulary.

- **Refers to:** [MODEL-D007](../areas/MODEL.md#model-d007) Which parent links carry a reason; [EV-004](../needs.md#ev-004) Research: one parent or several

### <a id="model-r003"></a>MODEL-R003 No cycle of parents

> IF the parent links of requirements form a cycle, THEN spottor SHALL report an error that names each item of the cycle.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (A cycle is a property of the whole graph, which no type can rule out.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [MODEL-D006](../areas/MODEL.md#model-d006) How many parents a requirement may refine; [MODEL-D010](../areas/MODEL.md#model-d010) What code holds the graph of items and links
- **Terms:** `parent`, `spottor`
- **Implemented in:** `src/model/checks.rs::parent_cycles` (before:autonomous), `src/model/graph.rs::<Graph>::parent_cycles` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_cycle_of_parents_is_an_error_naming_each_item` (before:autonomous), test: `tests/model_checks.rs::a_chain_of_parents_is_no_cycle` (before:autonomous), test: `src/model/graph.rs::tests::only_parent_links_make_a_cycle` (before:autonomous)

**Summary.**

With several parents per requirement the links form a graph (MODEL-D006), and a loop would make a requirement refine itself and coverage count forever.

**Overview.**

Only links from a requirement to a parent requirement can loop: needs and non-goals have no parents. A requirement that names itself as parent is a cycle of one. The error names every item of the cycle, once, reported on the lowest id.

- **Refers to:** [MODEL-D006](../areas/MODEL.md#model-d006) How many parents a requirement may refine

### <a id="model-r004"></a>MODEL-R004 No requirement before an area

> IF a spec has no area, THEN spottor SHALL refuse a new requirement with a message that says how to add an area.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The spec files on disk decide whether an area exists, which the compiler cannot see.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [MODEL-D016](../areas/MODEL.md#model-d016) Which kinds of item sit in an area, and which in the whole spec; [MODEL-D017](../areas/MODEL.md#model-d017) How a spec gets its first area
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/cli/commands/new.rs::area_exists` (before:autonomous), `src/model/checks.rs::requirements_in_areas` (before:autonomous)
- **Enforced in:** test: `tests/cli.rs::a_requirement_before_any_area_is_refused_with_how_to_add_one` (before:autonomous), test: `tests/model_checks.rs::a_requirement_with_no_area_is_an_error_saying_how_to_add_one` (before:autonomous), test: `tests/model_checks.rs::a_requirement_in_an_existing_area_is_no_error` (before:autonomous)

**Summary.**

Every requirement belongs to an area (MODEL-D016), and a spec starts with work for the whole spec (MODEL-D017). The refusal points to the next step instead.

**Overview.**

`spottor new requirement` refuses an area that does not exist, whether or not other areas do, and the message gives the command that makes one: `spottor new area CODE --name NAME --purpose TEXT --risk low`. A requirement whose area is missing after a hand edit is reported by `check` with the same help.

- **Refers to:** [MODEL-D016](../areas/MODEL.md#model-d016) Which kinds of item sit in an area, and which in the whole spec; [MODEL-D017](../areas/MODEL.md#model-d017) How a spec gets its first area; [MODEL-D039](../areas/MODEL.md#model-d039) Requirements of the whole spec

### <a id="model-r005"></a>MODEL-R005 Citations follow the area dependencies

> IF an item cites an item of an area that its own area does not depend on, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The areas and their dependencies are data of a spec, which the compiler cannot see.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [MODEL-D018](../areas/MODEL.md#model-d018) Which links between areas are checked
- **Terms:** `cite`, `spottor`
- **Implemented in:** `src/model/checks.rs::citations_across_areas` (before:autonomous), `src/model/checks.rs::area_dependencies` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_citation_outside_the_area_dependencies_is_an_error` (before:autonomous), test: `tests/model_checks.rs::a_citation_along_the_area_dependencies_is_no_error` (before:autonomous)

**Summary.**

An area's list of dependencies says all it relies on only if every citation keeps to it (MODEL-D018); otherwise a requirement could rest on another area's assumption unseen.

**Overview.**

It covers every pinned link: parents, cited decisions, assumptions and reports. Spec-wide items (needs, non-goals, groups, spec-wide reports) can be cited from anywhere, and a spec-wide item may cite into any area. The dependency list is read directly, not through other areas: if VIEW depends on STORE and STORE on MODEL, VIEW may not cite MODEL without listing it. A dependency on an unknown area, or on itself, is reported apart.

- **Refers to:** [MODEL-D018](../areas/MODEL.md#model-d018) Which links between areas are checked

### <a id="model-r006"></a>MODEL-R006 A grade on each link from a need to a group

> spottor SHALL hold a grade in each link from a need to a user group.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** costly
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-008](../needs.md#need-008) A reader knows how far to trust each item
- **Cites:** [MODEL-D032](../areas/MODEL.md#model-d032) Where the grade of a need is held
- **Terms:** `grade`, `spottor`
- **Implemented in:** `src/model/kinds.rs::Need::serves` (before:autonomous), `src/model/link.rs::group_links_without_grade` (before:autonomous)
- **Enforced in:** construction: `src/model/link.rs::GroupLink` (before:autonomous), test: `tests/commands.rs::a_need_links_a_group_only_with_a_grade` (before:autonomous), test: `tests/model_checks.rs::a_link_from_a_need_to_a_group_without_a_grade_is_an_error` (before:autonomous)

**Summary.**

One need can be certain for the author and weak for open-source users (MODEL-D032), so the grade sits on each link from a need to a group.

**Overview.**

`spottor link NEED-001 GROUP-002` refuses a link without `--grade`. A file with an ungraded group link does not read, and a scan of the raw file names the link first.

- **Refers to:** [MODEL-D032](../areas/MODEL.md#model-d032) Where the grade of a need is held; [MODEL-D013](../areas/MODEL.md#model-d013) Which items and links carry a grade

### <a id="model-r007"></a>MODEL-R007 The next id is computed

> spottor SHALL give each new item the id after the highest id ever given in its area.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D005](../areas/MODEL.md#model-d005) How a retired item records why it retired
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/model/spec.rs::<Spec>::next_number` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::an_id_given_once_is_not_given_again_after_a_move` (before:autonomous), test: `tests/model_checks.rs::the_next_number_counts_retired_moved_and_unreadable_ids` (before:autonomous), test: `tests/commands.rs::no_id_is_given_while_the_retired_file_of_its_kind_does_not_read` (before:autonomous)

**Summary.**

An id must never name two items over time, and a stored counter would conflict on every merge. So the next id is worked out from the ids given.

**Overview.**

The next number is one past the highest given in the area, for the kind: live items, retired items, tombstones of deleted items, the ids that moved items took, and ids held by files that do not read. Spec-wide kinds (needs, non-goals, groups, reports) count across the spec. While the retired file of a kind does not read, no id of that kind is given, since the highest may be in it.

**Record.**

From the agent's proposals on ids colliding across branches (SG-IDEN-02, 2026-11-25), written with the other MODEL requirements of SG-MODL-02.

- **Refers to:** [NEED-018](../needs.md#need-018) A citation stays correct; [MODEL-R008](../areas/MODEL.md#model-r008) No id held twice

### <a id="model-r008"></a>MODEL-R008 No id held twice

> IF two items hold the same id, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/store/load.rs::retired` (before:autonomous), `src/store/load.rs::retired_keys_twice` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::an_id_held_twice_is_an_error` (before:autonomous), test: `tests/commands.rs::fmt_keeps_a_retired_item_whose_id_is_also_live` (before:autonomous), test: `tests/commands.rs::an_id_written_twice_in_a_retired_file_is_an_error_and_the_file_is_kept` (before:autonomous)

**Summary.**

An id names one item, and citations, commits and people rely on that (NEED-018). Two branches that each add an item can still give one id twice.

**Overview.**

Git reports the common case itself, since each live item is a file named by its id. This check covers what git cannot see: an id that is a live file on one side and a retired item or tombstone in a shared retired file on the other, and an id written twice in one retired file. The live item stays in the spec, and the retired file is left as it is, not rewritten, until the id is held once. The error cannot be lowered by configuration.

- **Refers to:** [NEED-018](../needs.md#need-018) A citation stays correct; [MODEL-R007](../areas/MODEL.md#model-r007) The next id is computed

### <a id="model-r009"></a>MODEL-R009 No broken link

> IF a link names an item that does not exist, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link
- **Terms:** `spottor`
- **Implemented in:** `src/model/checks.rs::broken_links` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_link_to_a_missing_item_is_an_error` (before:autonomous), test: `tests/model_checks.rs::a_link_to_a_retired_item_is_not_broken` (before:autonomous), test: `tests/model_checks.rs::a_decision_answering_a_missing_question_is_a_broken_link` (before:autonomous), test: `tests/model_checks.rs::a_question_answered_by_a_missing_decision_is_a_broken_link` (before:autonomous), test: `tests/model_checks.rs::a_spike_whose_report_is_missing_is_a_broken_link` (before:autonomous), test: `tests/model_checks.rs::an_item_superseded_by_a_missing_item_is_a_broken_link` (before:autonomous), test: `tests/model_checks.rs::weak_grounds_on_a_missing_item_are_a_broken_link` (before:autonomous)

**Summary.**

A link names its target by id, and a link to nothing gives a reader a citation that cannot be followed (NEED-018).

**Overview.**

It covers every link an item holds: parents, cited decisions, assumptions and reports, a decision's answer to a question and the question's answer, a superseded item's successor, and weak grounds. A link to a retired item is not broken, since retired items still load. A target whose file does not read is not reported here; the unreadable file is. Items named inside review points and deferral events are not checked as links. The error cannot be lowered by configuration.

- **Refers to:** [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link

### <a id="model-r010"></a>MODEL-R010 One lifecycle

> spottor SHALL hold each item in one state of the one lifecycle.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds; [MODEL-D002](../areas/MODEL.md#model-d002) How the code represents each kind of item and link; [MODEL-D003](../areas/MODEL.md#model-d003) Whether every kind shares a lifecycle; [MODEL-D019](../areas/MODEL.md#model-d019) How the spec holds a report; [MODEL-D033](../areas/MODEL.md#model-d033) How a finding is kept until it is done with
- **Terms:** `lifecycle`, `spottor`
- **Implemented in:** `src/model/lifecycle.rs::Lifecycle` (before:autonomous)
- **Enforced in:** construction: `src/model/lifecycle.rs::Lifecycle` (before:autonomous)

**Summary.**

Every kind shares one lifecycle (MODEL-D003): proposed, active, later, or retired with a cause. One state per item is what views, events and checks read.

**Overview.**

The lifecycle is a single field of the shared part of every item's type, so an item cannot be in two states or in none. It holds for the ten kinds stored as items. An area is not an item but a directory with its setup that groups items (MODEL-D040), so it has no state. A finding has none either: findings are lines in a file, though MODEL-D001 counts them among the kinds.

- **Refers to:** [MODEL-D003](../areas/MODEL.md#model-d003) Whether every kind shares a lifecycle; [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds; [MODEL-D040](../areas/MODEL.md#model-d040) Whether an area has a lifecycle

### <a id="model-r011"></a>MODEL-R011 Retired items leave the main files

> WHEN an item retires, spottor SHALL move it to the file of retired items of its kind.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [MODEL-D004](../areas/MODEL.md#model-d004) Which items leave the main files
- **Terms:** `kind`, `spottor`
- **Implemented in:** `src/cli/commands/status.rs::set` (before:autonomous), `src/store/save.rs::render` (before:autonomous), `src/store/save.rs::RetiredFile` (before:autonomous), `src/store/layout.rs::retired_path` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::retiring_moves_the_item_to_the_retired_file_with_its_cause` (before:autonomous), test: `tests/model_checks.rs::a_link_to_a_retired_item_is_not_broken` (before:autonomous)

**Summary.**

A reader browses the main files, and a retired item there is clutter (MODEL-D004). Moving it out keeps them to what is in force; spottor still reads it.

**Overview.**

Each kind has one retired file for the whole spec, `.retired/<kind>.json`, holding retired items and the tombstones of deleted ones. Links to a retired item still resolve. Items that the reader test hides while live, such as an answered question, leave only when they are retired with the matching cause.

**Detail.**

```text
spottor status MODEL-Q001 retired --cause answered
  areas/MODEL/questions/001.json   removed
  .retired/question.json           gains MODEL-Q001 with its cause and date
```

- **Refers to:** [MODEL-D004](../areas/MODEL.md#model-d004) Which items leave the main files; [MODEL-R012](../areas/MODEL.md#model-r012) A cause for each retired item

### <a id="model-r012"></a>MODEL-R012 A cause for each retired item

> spottor SHALL hold a cause in each retired item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [MODEL-D005](../areas/MODEL.md#model-d005) How a retired item records why it retired
- **Terms:** `spottor`
- **Implemented in:** `src/cli/commands/status.rs::StatusArgs::cause` (before:autonomous), `src/cli/commands/status.rs::check_cause` (before:autonomous), `src/model/lifecycle.rs::Lifecycle::Retired` (before:autonomous), `src/model/lifecycle.rs::RetireCause` (before:autonomous)
- **Enforced in:** construction: `src/model/lifecycle.rs::Lifecycle::Retired` (before:autonomous), construction: `src/model/text.rs::NonEmptyText` (before:autonomous), test: `tests/model_checks.rs::a_retired_item_whose_cause_in_words_is_empty_does_not_load` (before:autonomous)

**Summary.**

Why an item left force is part of the record: for a reader who finds it, and for counting retirements by cause (MODEL-D005).

**Overview.**

`spottor status ID retired` takes `--cause`: `superseded-by:ID` (another item in force, not itself), `deleted`, `answered` (a question that holds an answer), `finished` (a spike), `refuted` (an assumption), `abandoned`, or `other:TEXT`. The free text may not be blank, and a file with a blank one does not read. `abandoned` is meant for a spike but is taken for any kind.

- **Refers to:** [MODEL-D005](../areas/MODEL.md#model-d005) How a retired item records why it retired

### <a id="model-r013"></a>MODEL-R013 Each need serves a group

> IF a need serves no user group, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-008](../needs.md#need-008) A reader knows how far to trust each item
- **Cites:** [MODEL-D022](../areas/MODEL.md#model-d022) Which groups of users this spec names; [MODEL-D031](../areas/MODEL.md#model-d031) Where a need names the users it serves
- **Terms:** `spottor`
- **Implemented in:** `src/model/checks.rs::needs_serve_groups` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_need_without_a_group_is_a_warning` (before:autonomous)

**Summary.**

A need is judged against the users it serves (MODEL-D031), and its confidence lives on its link to each group (MODEL-D032). A need with no group has no grade.

**Overview.**

It is a warning, not an error, so a need can be written before its groups are settled. Retired needs are not checked.

- **Refers to:** [MODEL-D031](../areas/MODEL.md#model-d031) Where a need names the users it serves; [MODEL-D022](../areas/MODEL.md#model-d022) Which groups of users this spec names

### <a id="model-r015"></a>MODEL-R015 A one-way requirement rests on a decision

> IF a one-way requirement cites no accepted decision, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-006](../needs.md#need-006) Decisions come before the content that carries them out
- **Terms:** `cite`, `one-way`, `spottor`
- **Implemented in:** `src/model/checks.rs::one_way_rest_on_decisions` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_one_way_requirement_rests_on_an_accepted_decision` (before:autonomous)

**Summary.**

A one-way choice, such as a public format, cannot be taken back once released, so the requirement that carries it must cite a decision where the options were weighed.

**Overview.**

**Lock-in** says what undoing a requirement costs: `cheap`, `costly` or `one_way` (public once released or cited). Only an active decision counts; a proposed one does not. The check does not ask whether the cited decision is about the same choice. In this spec, ANCHOR-R002 and PARSE-R012 are one-way.

**Record.**

Written by the agent on 2026-11-25, because NEED-006 had no requirement of its own (`docs/drafts/least-confident.md`).

- **Refers to:** [NEED-006](../needs.md#need-006) Decisions come before the content that carries them out; [ANCHOR-R002](../areas/ANCHOR.md#anchor-r002) The blob hash of git; [PARSE-R012](../areas/PARSE.md#parse-r012) The protocol of a custom parser

### <a id="model-r016"></a>MODEL-R016 A non-goal names its guards

> IF a non-goal names no guard, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-011](../needs.md#need-011) A builder adds nothing unwanted
- **Terms:** `guard`, `spottor`
- **Implemented in:** `src/model/kinds.rs::NonGoal::guards` (before:autonomous), `src/model/checks.rs::non_goals_name_guards` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::a_non_goal_that_names_no_guard_is_a_warning` (before:autonomous)

**Summary.**

A **non-goal** says what the product will not do. A builder working alone adds such things unasked, so each non-goal names the additions it blocks.

**Overview.**

A **guard** is one sentence naming something a builder would likely add unasked, which the non-goal blocks. A non-goal holds a list `guards`, written with `--guard` (repeatable) on `new wont` and `amend`; guards are not part of its revision. An empty list is a warning rather than an error, so a non-goal can be written before its guards are known.

**Record.**

Written by the agent on 2026-11-25 for NEED-011, which had no requirement. The statement used "guard" without defining it; the definition above was settled while building, and toulmin 0.6.0's single field for this became the first guard (`docs/drafts/least-confident.md`).

- **Refers to:** [NEED-011](../needs.md#need-011) A builder adds nothing unwanted; [WONT-001](../needs.md#wont-001) No compatibility on disk before the first release; [WONT-002](../needs.md#wont-002) No network access

### <a id="model-r017"></a>MODEL-R017 Each item holds a context

> spottor SHALL hold a context for each item.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D035](../areas/MODEL.md#model-d035) Which items carry a context; [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/model/context.rs::Context` (before:autonomous)
- **Enforced in:** construction: `src/model/kinds.rs::Core` (before:autonomous)

**Summary.**

Every kind of item, not only decisions, is read later by someone who was not there, so every kind holds a context beside what it says.

**Overview.**

A context holds four levels of text, references pinned at a revision, the reviews of it, and `as_of`: the revisions of the item and its code it was last written or checked against. It sits in the core every kind shares, and replaced a `rationale` list on every kind and a `context` list on decisions. A decision's question and options are held on the decision itself (MODEL-R019). Every part may be empty; which parts a kind needs is MODEL-R020's.

**Detail.**

```json
"context": {
  "summary": "…", "overview": "…", "detail": "…", "record": "…",
  "refs": [{"item": "EV-005", "revision": "80fdededa846", "quote": "…"}],
  "reviews": [ … ],
  "as_of": {"revision": "…", "code": "…"}
}
```

- **Refers to:** [MODEL-D035](../areas/MODEL.md#model-d035) Which items carry a context; [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept; [MODEL-R019](../areas/MODEL.md#model-r019) The choice apart from the options; [MODEL-R020](../areas/MODEL.md#model-r020) A missing part of a context

### <a id="model-r018"></a>MODEL-R018 A change of context keeps the revision

> spottor SHALL keep the revision of an item when only its context changes.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept
- **Terms:** `context`, `revision`, `spottor`
- **Implemented in:** `src/cli/commands/context.rs::write_context` (before:autonomous), `src/cli/commands/options.rs::write_options` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::context_is_written_on_command_keeps_the_revision_and_records_its_own_act` (before:autonomous), test: `tests/context.rs::options_are_written_on_command` (before:autonomous)

**Summary.**

A **revision** is a hash of what an item means; citers pin it. Rewording an explanation must not bring every citer back for review.

**Overview.**

The context, the title and the writes are not hashed. Neither are a decision's question, options and reasons, written with `spottor options`. A question's own question is its meaning, so `options` refuses to change it.

The other way round: when the revision changes, the context is due for another look (REVIEW-R022).

- **Refers to:** [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept; [MODEL-R025](../areas/MODEL.md#model-r025) Context on command; [MODEL-R026](../areas/MODEL.md#model-r026) Options on command; [REVIEW-R022](../areas/REVIEW.md#review-r022) A due context

### <a id="model-r019"></a>MODEL-R019 The choice apart from the options

> spottor SHALL keep the options of a decision apart from its choice.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D024](../areas/MODEL.md#model-d024) How a decision holds its options against its answer
- **Terms:** `spottor`
- **Implemented in:** `src/model/kinds.rs::Decision` (before:autonomous)
- **Enforced in:** construction: `src/model/kinds.rs::Decision` (before:autonomous)

**Summary.**

Holding the options apart lets any reader show a decision blind: the question and the options first, the answer only when asked.

**Overview.**

A decision holds `question` and `options` (each with summary, gain, cost and shapes). `chosen` names one option by key with its reason; `rejected` maps every other key to its reason. A question holds options of the same shape, with no reasons. `show --blind` prints the first part only (VIEW-R011).

**Detail.**

```json
"question": "…",
"options": {"code": {"summary": "…", "gain": "…", "cost": "…", "shapes": []}},
"chosen": {"key": "code", "because": "…"},
"rejected": {"link": "…"}
```

- **Refers to:** [MODEL-D024](../areas/MODEL.md#model-d024) How a decision holds its options against its answer; [VIEW-R011](../areas/VIEW.md#view-r011) A decision shown blind

### <a id="model-r020"></a>MODEL-R020 A missing part of a context

> IF an item lacks a part of the context that its kind needs, THEN spottor SHALL report a diagnostic at the configured level.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D035](../areas/MODEL.md#model-d035) Which items carry a context
- **Terms:** `context`, `diagnostic`, `kind`, `spottor`
- **Implemented in:** `src/model/context_checks.rs::missing_context` (before:autonomous), `src/model/context_checks.rs::missing_parts` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::an_item_without_a_summary_lacks_context_at_the_configured_level` (before:autonomous)

**Summary.**

A context that is never written helps nobody. `check` names what an item still lacks, so the gap shows before anyone needs the explanation.

**Overview.**

Every live item needs a summary. A decision also needs its question, at least two options each with a summary, gain and cost, the chosen key among them, a reason for the choice, and a reason for every other option. A question needs its question and options. Deeper levels and shapes are never required. Retired items are skipped. The code is `missing-context`, a warning unless `[lints]` sets another level.

- **Refers to:** [MODEL-D035](../areas/MODEL.md#model-d035) Which items carry a context; [MODEL-D024](../areas/MODEL.md#model-d024) How a decision holds its options against its answer; [MODEL-R027](../areas/MODEL.md#model-r027) Every option chosen or rejected

### <a id="model-r021"></a>MODEL-R021 The length of a level

> IF a level of a context holds more words than its configured maximum, or fewer than its minimum, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D025](../areas/MODEL.md#model-d025) How the text of a context is divided; [MODEL-D037](../areas/MODEL.md#model-d037) What the bounds on the length of a context are set for; [MODEL-D038](../areas/MODEL.md#model-d038) What bounds the other kinds take by default
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/model/context_checks.rs::context_length` (before:autonomous), `src/model/context_config.rs::ContextSection` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_level_longer_than_its_maximum_or_shorter_than_its_minimum_is_a_warning` (before:autonomous), test: `src/model/context_config.rs::tests::other_kinds_take_half_unless_their_own_entry_says` (before:autonomous)

**Summary.**

A level that runs long is a sign its item does too much; a minimum, where a project sets one, catches a level left thin.

**Overview.**

Each level is counted on its own. The bound comes from the kind's own `[context.kinds.KIND]` table; failing that, from `[context]`, halved for kinds other than decisions and questions; failing that, from built-in maximums of 60, 200, 400 and 600 words, halved the same way. There is no minimum unless one is set. Retired items are skipped.

- **Refers to:** [MODEL-D025](../areas/MODEL.md#model-d025) How the text of a context is divided; [MODEL-D037](../areas/MODEL.md#model-d037) What the bounds on the length of a context are set for; [MODEL-D038](../areas/MODEL.md#model-d038) What bounds the other kinds take by default; [MODEL-R022](../areas/MODEL.md#model-r022) What a level counts; [STORE-D011](../areas/STORE.md#store-d011) Where a user reads the default of every option

### <a id="model-r022"></a>MODEL-R022 What a level counts

> spottor SHALL leave code blocks out of the word count of a level.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D037](../areas/MODEL.md#model-d037) What the bounds on the length of a context are set for
- **Terms:** `code`, `spottor`
- **Implemented in:** `src/model/context.rs::word_count` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::code_blocks_do_not_count_toward_a_level` (before:autonomous), test: `src/model/context.rs::tests::code_blocks_and_bare_symbols_are_not_words` (before:autonomous)

**Summary.**

A shape in a code block shows what an option changes; counting it as words would push writers to leave it out.

**Overview.**

A word is a whitespace-separated token holding a letter or a digit, so a bare `-` or `→` does not count. Fenced blocks, with ``` or ~~~, are left out; inline code counts. References and quotes are held apart from the levels, so they do not count either.

**Detail.**

A fence that is never closed leaves the rest of the level uncounted.

- **Refers to:** [MODEL-D037](../areas/MODEL.md#model-d037) What the bounds on the length of a context are set for; [MODEL-R021](../areas/MODEL.md#model-r021) The length of a level

### <a id="model-r023"></a>MODEL-R023 A reference to no item

> IF a reference names an item that does not exist, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D028](../areas/MODEL.md#model-d028) How a context points into a report
- **Terms:** `reference`, `spottor`
- **Implemented in:** `src/model/context_checks.rs::context_refs` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_reference_to_no_item_is_an_error` (before:autonomous)

**Summary.**

A reference that points nowhere misleads the reader, so `check` fails on it as on any broken citation.

**Overview.**

A retired item still exists, so a reference to it passes. For an id that was renumbered or merged, the help names the item that holds it. `spottor context` refuses a reference to an item that does not exist, follows an old id to its holder, and keeps references already held, so that `check` reports them.

- **Refers to:** [MODEL-D028](../areas/MODEL.md#model-d028) How a context points into a report; [MODEL-R024](../areas/MODEL.md#model-r024) A lost quote

### <a id="model-r024"></a>MODEL-R024 A lost quote

> IF a quote no longer appears in the report it names, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D028](../areas/MODEL.md#model-d028) How a context points into a report
- **Terms:** `quote`, `spottor`
- **Implemented in:** `src/model/context_checks.rs::context_refs` (before:autonomous), `src/model/context_checks.rs::report_text` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_quote_the_report_no_longer_holds_is_an_error` (before:autonomous)

**Summary.**

A quote shows the reader one sentence of a report. When the report no longer says it, the context rests on something gone, and `check` fails.

**Overview.**

The quote must appear in the report's markdown once runs of whitespace are squeezed to one space, so line breaks do not matter, but markdown marks such as `**` do. A quote on an item that is not a report is an error too, as is a report whose markdown cannot be read. Retired items are not checked.

- **Refers to:** [MODEL-D028](../areas/MODEL.md#model-d028) How a context points into a report; [MODEL-R023](../areas/MODEL.md#model-r023) A reference to no item

### <a id="model-r025"></a>MODEL-R025 Context on command

> spottor SHALL write the context of an item on command.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/cli/commands/context.rs` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::context_is_written_on_command_keeps_the_revision_and_records_its_own_act` (before:autonomous), test: `tests/context.rs::marking_a_context_reviewed_records_what_it_explains_now` (before:autonomous)

**Summary.**

Writing context through spottor pins each reference, records the write as its own act, and refuses what `check` would reject.

**Overview.**

`spottor context ID` sets one level (`--summary`, `--overview`, `--detail`, `--record`), adds or removes a reference (`--ref`, `--quote ID=TEXT`, `--unref`), replaces the whole context from a TOML file (`--file`), or marks it current (`--reviewed`). Each write sets `as_of`. A retired item's context is kept as it was. The mode and ceiling of such a write are AUTO-D016's.

- **Refers to:** [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept; [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context; [AUTO-R026](../areas/AUTO.md#auto-r026) A write of context is its own act; [MODEL-R023](../areas/MODEL.md#model-r023) A reference to no item

### <a id="model-r026"></a>MODEL-R026 Options on command

> spottor SHALL write the options of an item on command.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D024](../areas/MODEL.md#model-d024) How a decision holds its options against its answer
- **Terms:** `spottor`
- **Implemented in:** `src/cli/commands/options.rs` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::options_are_written_on_command` (before:autonomous)

**Summary.**

The question and options of a decision are context, outside its meaning, so they need a command of their own beside `amend`.

**Overview.**

Only decisions and questions hold options; `spottor options` refuses any other kind, though the statement says "an item". It replaces every option from a TOML file. For a decision the file sets the question and each reason, and must keep the chosen key and every rejected one. For a question it takes no reasons and cannot change the question. Retired items are refused.

- **Refers to:** [MODEL-D024](../areas/MODEL.md#model-d024) How a decision holds its options against its answer; [MODEL-R018](../areas/MODEL.md#model-r018) A change of context keeps the revision; [MODEL-R027](../areas/MODEL.md#model-r027) Every option chosen or rejected

### <a id="model-r027"></a>MODEL-R027 Every option chosen or rejected

> IF an option of a decision is neither chosen nor rejected, THEN spottor SHALL report a diagnostic.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [MODEL-D024](../areas/MODEL.md#model-d024) How a decision holds its options against its answer
- **Terms:** `diagnostic`, `spottor`
- **Implemented in:** `src/model/context_checks.rs::missing_parts` (before:autonomous)
- **Enforced in:** test: `tests/model_checks.rs::a_decision_option_neither_chosen_nor_rejected_lacks_context` (before:autonomous), test: `tests/model_checks.rs::a_decision_without_a_reason_to_reject_an_option_lacks_context` (before:autonomous)

**Summary.**

The options are the record of what was weighed, so each one says why it won or lost; an option with no reason records nothing.

**Overview.**

It is part of the `missing-context` check (MODEL-R020). It also reports a rejected key that is not among the options, and a chosen key that is not. It replaced MODEL-R014, which warned only when a decision rejected nothing at all.

**Record.**

Written on 2026-11-26 with the context design; MODEL-R014 was retired the same day and names this one as its successor.

- **Refers to:** [MODEL-D024](../areas/MODEL.md#model-d024) How a decision holds its options against its answer; [MODEL-R014](../areas/MODEL.md#model-r014) A decision names what it rejected (retired); [MODEL-R020](../areas/MODEL.md#model-r020) A missing part of a context

### <a id="model-r028"></a>MODEL-R028 One graph of items and links

> spottor SHALL read the links to each item from one graph of every link in the spec.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [MODEL-D010](../areas/MODEL.md#model-d010) What code holds the graph of items and links
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/model/graph.rs` (before:autonomous), `src/view/show.rs::show` (before:autonomous), `src/view/pages.rs::render_all` (before:autonomous)
- **Enforced in:** test: `src/model/graph.rs::tests::the_links_to_an_item_read_in_the_order_they_were_added` (before:autonomous), test: `tests/view.rs::show_prints_an_item_with_its_links_both_ways_and_its_writes` (before:autonomous)

**Summary.**

Every walk over links (who links here, what refines a need, which parents loop) reads one graph, so they agree and none is written twice.

**Overview.**

The graph is petgraph's, built from the items whenever a spec is read: items are nodes in the order the spec lists them, links are edges with their role (refines, cites, rests on, answers, answered by, serves, reports in) in the order each item holds them, and a link to a missing id gets a node of its own. `show` reads "Linked from" from it, the views read "Refined by", "Needs" and "Cited by", and the check for parent cycles (MODEL-R003) runs Tarjan's components over its parent links.

- **Refers to:** [MODEL-R003](../areas/MODEL.md#model-r003) No cycle of parents

## Decisions

### <a id="model-d001"></a>MODEL-D001 Which kinds of item a spec holds

> The kinds of item are need, non-goal, user group, requirement, decision, question, assumption, spike, report, finding and dimension; an area is not one.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `kind`

**Summary.**

A spec is made of items, each of one **kind**: a need, a requirement, a decision, and so on. Which kinds exist sets what an author can say, what every command and check must handle, and how much a reader has to learn. toulmin 0.6.0 had ten kinds plus areas, and some of them overlapped or went unused.

**Overview.**

A **kind** is a sort of item with its own fields and rules: a need says what a user asks for, a requirement what a system does, a decision a choice with the options it turned down. Each kind costs code in every command, check and view that handles any item, and one more thing for a reader to learn.

The strain in 0.6.0 (EV-003):
- **Overlap:** an open question and a proposed decision are both a choice not yet made.
- **Unused:** measurement and waiver had full machinery and no items in 0.6.0's own spec; spikes and questions were used a handful of times.
- **Missing:** evidence was a markdown file with no id or status, and the users a need serves were one sentence inside one need.

Whether an **area**, a part of the spec with its own words (F38), counts as a kind is part of the question.

**Detail.**

**0.6.0's kinds**, with the items of each in its own spec (EV-003): need 27, non-goal 17, requirement 246, decision 49, assumption 30, question 6, spike 4, measurement 0, waiver 0, dimension 2.

**Hard cases.**
- *A question and a decision.* One kind makes one thread from question to ruling; two kinds keep an open choice from reading like a weak ruling.
- *A spike and a measurement.* Both end in numbers that others cite. A number with no method says little; a report holds the numbers with how they were found.
- *A non-goal.* It blocks something a builder would likely add unasked. Folded into needs, it becomes a need said in the negative, and that blocking role has to be read from its wording.
- *An assumption and evidence.* An assumption is believed, with a likelihood; evidence is found. One kind told apart by a grade loses that difference.
- *Reports, user groups, findings.* Each could be a kind: a report with an id that links can pin, a group a need names (F39), a loose finding or idea (F41).

**Comparable tools.** sphinx-needs and StrictDoc let a project declare its own kinds and their fields. Doorstop has one item type for everything. ReqIF and DOORS define the types per project.

**What it touches.** Each kind needs a type in the code (MODEL-D002), a place in the lifecycle (MODEL-D003), an id form, and an arm in every view of any item.

**Record.**

Session 2, batch 1, question 1 (2026-11-24) asked which kinds of item exist, with four options: the old set minus waivers (dropped in session 1), fold the overlaps, fewer still, or kinds the spec declares. The facts were in briefing 2 (EV-003). Because the question was about purpose, nikessel answered before seeing the agent's options (F25).

Before settling, nikessel asked how the kinds relate to one another and how a spike differs from a measurement, and the question ran over three rounds the same day. Later questions of session 2 weighed reports (batch 3, question 3), user groups (batch 4, question 3) and loose findings (batch 5, question 5) as kinds, and batch 3, question 2 asked what an area holds. Dimensions were left to session 7.

MODEL-D040 (2026-12-02) answered MODEL-Q002: an area groups items and is not one. The ruling was reworded from twelve kinds to eleven the same day.

- **Refers to:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [MODEL-D002](../areas/MODEL.md#model-d002) How the code represents each kind of item and link; [MODEL-D003](../areas/MODEL.md#model-d003) Whether every kind shares a lifecycle; [MODEL-D040](../areas/MODEL.md#model-d040) Whether an area has a lifecycle
- **Quotes** [EV-003](../needs.md#ev-003) Briefing 2: the item model: "`src/item.rs` alone has 13 ten-armed matches."

**Question.** Which kinds of item does a spec hold?

- **Option** `declared`: Kinds the spec declares: spottor ships a default set, and a spec may add kinds of its own with their fields, as sphinx-needs and StrictDoc do.
  - **Gains:** Each project models what it needs, and spottor need not guess every kind in advance.
  - **Costs:** A large addition: kinds and fields in data, checks written against declarations, and specs that differ in shape.
  - **Shape** (summary):

    ```toml
    [kinds.hazard]  fields = ["severity", "mitigation"]
    ```

- **Option** `fewer`: Fewer still: need, requirement, decision and grounds. A non-goal is a need said in the negative; assumptions and evidence are one kind told apart by a grade.
  - **Gains:** Four kinds to learn and to handle in each view, the smallest model that still separates what is wanted from why.
  - **Costs:** A non-goal's guard against what a builder would add unasked has no home; a belief and a finding look alike.
  - **Shape** (summary):

    ```text
    kinds: need | requirement | decision | grounds
    ```

- **Option** `fold-questions`: Fold questions into decisions: a question is a decision not yet made, and spikes and measurements become one kind of evidence.
  - **Gains:** Fewer kinds, and one thread from question through options to ruling, which is how this project already works.
  - **Costs:** An open choice and a weak ruling look alike; a reader cannot list what is still undecided without reading each decision's state.
  - **Shape** (summary):

    ```json
    {"kind": "decision", "status": "proposed", "ruling": null}   // a question
    ```

- **Option** `measurement`: Keep measurement as a kind: a number that is measured, with the method that gets it.
  - **Gains:** A load goal or a limit can rest on a number with an id of its own, cited directly and checked again when it changes.
  - **Costs:** A requirement can rest on a bare number with little context; the kind had machinery and no items in 0.6.0.
  - **Shape** (summary):

    ```json
    {"id": "VIEW-M001", "value": "0.8 s", "method": "check on 10 000 files"}
    ```

- **Option** `twelve`: Twelve kinds: need, non-goal, user group, requirement, decision, question, assumption, spike, report, finding, dimension and area. No kind for a measurement.
  - **Gains:** Each kind holds something no other holds; evidence, users and loose ideas get ids and links; a load goal is met by a spike and its report.
  - **Costs:** Twelve kinds to learn and to handle in each view; a question and a decision stay two kinds for one thread; an area is listed as a kind though it groups the others.
  - **Shape** (summary):

    ```text
    NEED-001  WONT-001  GROUP-001  MODEL-R001  MODEL-D001  MODEL-Q001  MODEL-A001  ...
    ```


- **Chosen:** `twelve`. Because: Each kind holds something the others do not, and a bare number is rarely useful without the report that gives it context.
- **Rejected:** `declared`. Because: It is a large change that no need asks for.
- **Rejected:** `fewer`. Because: A non-goal blocks what a builder would add unasked, which a need does not do, and an assumption is held true where evidence is found.
- **Rejected:** `fold-questions`. Because: A question is open and a decision is a choice, and keeping them apart keeps each simple to read. The agent put this option first.
- **Rejected:** `measurement`. Because: A requirement that rests on a bare number cites thin grounds, and a report holds the numbers with their context.

### <a id="model-d002"></a>MODEL-D002 How the code represents each kind of item and link

> Each kind of item, and each kind of link, has its own type in the code.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `code`, `kind`

**Summary.**

How spottor's Rust code holds items and links: as one record shared by every kind, or as a type for each kind and each link. The choice sets which rules the compiler checks and which must be checked while running, and how much code a new kind touches.

**Overview.**

A **type** in Rust fixes which fields a value has. With one type per kind, a requirement has a parent and a decision does not, and code that gives a decision a parent does not compile. With one shared record, every field is optional and a rule says which kind needs which.

The trade-off:
- **What is checked when.** A rule in a type is checked when the code is built; a rule in a check runs on each spec, and a missed case shows only on a spec that has it (F7).
- **Fan-out.** Code that handles any item has to say what to do for each kind. In 0.6.0 that meant many matches with one arm per kind (EV-003).
- **Links.** A link from a need to a user group holds a grade, and a later parent link holds a reason. Whether that data has its own type is the same question for links.

**Detail.**

**Shapes.** One record with a kind tag, against a type per kind:

```rust
struct Item { kind: Kind, parents: Vec<Link>, ruling: Option<String>, grade: Option<Grade>, .. }

struct Requirement { core: Core, parents: Parents, anchors: Anchors, .. }
struct Decision    { core: Core, ruling: Text, chosen: Chosen, rejected: Rejected, .. }
```

**A shared core.** A type per kind can still group the fields every kind has (lifecycle, context, writes) in one `Core` type, so a view of any item reads the core and only views that care about the kind match on it.

**Hard cases.**
- *A field left out on purpose.* A decision has no grade; an assumption must have one. In one record both are `None`, and only a check tells them apart.
- *A new kind.* With a type per kind the compiler lists every match that lacks the new arm; with one record nothing fails until a spec holds the kind.
- *Many kinds.* Matches grow with each kind; the estimate given was that this strains at about thirty kinds.

**Comparable tools.** Doorstop has one item type; sphinx-needs one generic object with a type field; 0.6.0 one Rust type per kind.

**Record.**

Session 2, batch 1, question 5 (2026-11-24) asked whether items are one generic record or a type per kind, with four options: a type per kind as in 0.6.0, one generic record, a shared core inside each kind's type, and kinds declared in data. nikessel asked for more detail, then for both approaches in code, with how views and checks would run on each. In the fourth round nikessel asked that links be types too, so the item types would be reconsidered with links in them (F37); batch 2, question 4 sketched link types. F7 holds the principle the question turns on: a rule goes into the types when it can be enforced there.

- **Refers to:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds
- **Quotes** [EV-003](../needs.md#ev-003) Briefing 2: the item model: "`src/item.rs` alone has 13 ten-armed matches."

**Question.** How does the code hold each kind of item and each kind of link?

- **Option** `declared`: One generic record, with the kinds and their fields declared in data, so a spec can add kinds.
  - **Gains:** A project shapes its own kinds without a new release of spottor.
  - **Costs:** Every rule runs on each spec, and only pays off if specs declare their own kinds.
  - **Shape** (summary):

    ```toml
    [kinds.requirement] fields = { parents = "links", statement = "text" }
    ```

- **Option** `one-record`: One record shared by every kind, with a kind tag and optional fields, and checks that say which kind needs which.
  - **Gains:** Views of any item are one code path; adding a kind is a new tag and a few rules, with no cascade.
  - **Costs:** A field left out on purpose and one missing look the same; the rules run on each spec instead of when the code is built.
  - **Shape** (summary):

    ```rust
    struct Item { kind: Kind, grade: Option<Grade>, reason: Option<String>, .. }
    ```

- **Option** `own-type`: A type for each kind of item and each kind of link, holding only the fields that kind has.
  - **Gains:** The compiler refuses a field a kind lacks, a required field left out, or a link to the wrong kind of target; a new kind shows every place to change.
  - **Costs:** Every view of any item matches on each kind; a new kind is a cascade of compiler errors to fix; it strains as kinds grow toward thirty.
  - **Shape** (summary):

    ```rust
    struct LaterParent { parent: ParentId, pin: Revision, reason: NonEmptyText }
    ```


- **Chosen:** `own-type`. Because: The type holds which kind needs which field, so the code has no way to build a wrong state.
- **Rejected:** `declared`. Because: It pays off only where a spec declares its own kinds, and the kinds are a fixed list.
- **Rejected:** `one-record`. Because: A field left out on purpose and a field missing then look the same, and checks at run time do what the compiler would do.

### <a id="model-d003"></a>MODEL-D003 Whether every kind shares a lifecycle

> Every kind shares one lifecycle, and a state that only one kind has is held as data beside it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `kind`, `lifecycle`

**Summary.**

Which states an item passes through, from written to in force to ended, and whether every kind uses the same ones. The states are what a reader learns, what views filter on, and what checks and events test.

**Overview.**

A **lifecycle** is the set of states an item goes through and the moves between them. In 0.6.0 each kind had its own words: a decision was accepted, an assumption held, a measurement valid, a spike concluded. Over them sat a **standing** (pending, live, retired) that was derived and never stored (EV-003).

Two things complicate a shared list:
- some states really are particular to a kind: a requirement planned or built, an assumption confirmed or refuted, a spike running;
- some items are wanted later but not yet. 0.6.0 held that apart, as a **horizon** on needs, whose values said a need was for the present, anticipated, or promoted; its own spec never used it.

It touches the status command, the retired files (MODEL-D004), retirement causes (MODEL-D005) and the events that fire when an item reaches a state.

**Detail.**

**Shapes.**

```rust
enum Lifecycle { Proposed, Active, Later, Retired { cause: RetireCause } }   // one for all
enum DecisionStatus { Proposed, Accepted, Superseded, Withdrawn }           // one per kind
```

**Hard cases.**
- *A need wanted later.* It still shapes the foundation: code built first should leave room for it. A state for it says it is not in force; a separate axis says it is agreed as wanted while nothing under it is built.
- *An assumption confirmed.* Is that the end of the assumption, or a fact beside an active one? With a shared lifecycle it is data beside the state.
- *A requirement planned or built.* Both are in force; building is a fact about its code, not its state.

**Comparable tools.** Nygard's decision records use proposed, accepted, deprecated and superseded. OpenFastTrack items are approved, proposed, draft or rejected. sphinx-needs lets the project set statuses as free text.

**Record.**

Session 2, batch 1, question 2 (2026-11-24) asked whether every kind shares a lifecycle or each has its own, with four options: per kind as in 0.6.0, a shared lifecycle, a shared lifecycle with a later state, and a shared lifecycle with a separate horizon on needs. The facts were in briefing 2 (EV-003). nikessel answered first (F25).

- **Refers to:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [MODEL-D004](../areas/MODEL.md#model-d004) Which items leave the main files; [MODEL-D005](../areas/MODEL.md#model-d005) How a retired item records why it retired
- **Quotes** [EV-003](../needs.md#ev-003) Briefing 2: the item model: "Each kind has its own words for the same few states: active, accepted, held, valid, concluded all mean "in force"."

**Question.** Does every kind of item share a lifecycle, or does each kind have its own?

- **Option** `horizon`: A shared lifecycle of three states, and a separate horizon on needs alone: a need is for the present or for later, and a later need still shapes the foundation.
  - **Gains:** A later need can be agreed (active) while nothing under it is built, and still constrains the design.
  - **Costs:** A second axis to learn, on one kind only; 0.6.0 had it and its own spec never used it.
  - **Shape** (summary):

    ```json
    "status": {"active": {}}, "horizon": "later"
    ```

- **Option** `one`: A shared lifecycle for every kind: proposed, active, later (wanted, not yet) and retired, with no two states that mean the same. A state only one kind has is data beside it.
  - **Gains:** A reader learns the states once; views and events test one set; wanted-later is a state any kind can be in.
  - **Costs:** What is particular to a kind (built, confirmed, running) lives in separate fields that a reader must also know.
  - **Shape** (summary):

    ```json
    "status": {"active": {"since": "2026-11-25"}}
    ```

- **Option** `per-kind`: Each kind has its own states, as in 0.6.0, with a standing derived over them.
  - **Gains:** Each state is named in the words natural to its kind: an assumption is held, a spike is concluded.
  - **Costs:** The kinds name one state with different words, and every view that asks what is in force maps each kind's words.
  - **Shape** (summary):

    ```text
    decision: accepted   assumption: held   spike: concluded   (all mean in force)
    ```

- **Option** `plain`: A shared lifecycle of three states, proposed, active and retired, and no state for wanted later.
  - **Gains:** The fewest states, the simplest rules; wanted later is said in the text or by a deferral.
  - **Costs:** An item wanted later but not yet has no state, so it looks either proposed or in force.
  - **Shape** (summary):

    ```rust
    enum Lifecycle { Proposed, Active, Retired { cause } }
    ```


- **Chosen:** `one`. Because: A reader learns the states once, and no state is another word for a state of another kind. Wanted later is one of the states.
- **Rejected:** `horizon`. Because: It adds a second measure on needs alone, which no need in the spec of toulmin 0.6.0 used. The agent put this option first.
- **Rejected:** `per-kind`. Because: The kinds then name one state with different words.
- **Rejected:** `plain`. Because: It has no state for an item that is wanted later but not yet.

### <a id="model-d004"></a>MODEL-D004 Which items leave the main files

> An item is hidden from the main files once a reader no longer needs to see it as the project moves on.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model

**Summary.**

Which items stay in the spec's main files and which move out to hidden files that spottor still reads. The main files are what a reader browses, so what stays there sets how much they grow and what a reader can find without asking.

**Overview.**

The **main files** hold each item as a file of its own, under the spec's directories. Items moved out go to a **retired file** per kind (MODEL-R011); spottor still loads them, so links to them hold, and git keeps every version.

The question is the test for moving an item out. Items that could go:
- a superseded or deleted item;
- an answered question;
- a finished or abandoned spike;
- a decision once it has led to a requirement.

What is at stake: a reader of the main files sees less clutter, but may need an item that moved out. A decision is the only place that holds the options it turned down and why (NEED-001).

**Detail.**

**Scenarios.**
- *A decision that led to three requirements.* The requirements cite it and come back for review when it changes. A developer asked why the design is so opens the decision, which holds the rejected options.
- *An answered question.* The decision that answers it holds the choice and the options; the question adds little once answered.
- *A superseded need.* Its replacement says what is wanted; the old one is history.

**Shapes.**

```text
docs/spec/spottor/areas/MODEL/decisions/004.json   main file: one item
docs/spec/spottor/.retired/decision.json           every retired decision
```

**Comparable tools.** 0.6.0 kept every item in the main files, ended or not, and its guide said never to delete a file. Nygard's decision records keep superseded records in place, marked so.

**Record.**

nikessel asked on 2026-11-23 that retired items leave the main files for hidden files that the tool still reads, so the spec does not clutter (F10). Session 2, batch 1, question 3 (2026-11-24) asked what retirement covers and what it records; the test for which items move out came up in its answers, over two rounds. Batches 3 and 4 asked the same of reports and spikes.

- **Refers to:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it; [MODEL-R011](../areas/MODEL.md#model-r011) Retired items leave the main files; [MODEL-D005](../areas/MODEL.md#model-d005) How a retired item records why it retired

**Question.** Which items leave the main files of a spec?

- **Option** `delete-supersede`: Only deleted and superseded items leave; endings others still learn from, such as a refuted assumption or a spike's findings, stay as states in the main files.
  - **Gains:** What others learn from stays in plain view next to what is live.
  - **Costs:** Each kind brings back its own endings as states, and the main files grow with them.
  - **Shape** (summary):

    ```json
    "status": {"refuted": {"on": "2026-11-25"}}   // stays in the main file
    ```

- **Option** `endings`: Only an item that ends leaves: superseded or deleted, a refuted assumption, an abandoned spike. A live item stays, answered or not.
  - **Gains:** A plain rule, with no judgement: the state alone says where an item lives.
  - **Costs:** An answered question or a finished spike stays in the main files though nobody reads it again.
  - **Shape** (summary):

    ```text
    retired (any cause)  ->  .retired/<kind>.json;   everything else stays
    ```

- **Option** `hide-decisions`: As the reader test, and a decision also leaves the main files once it has led to a requirement being written.
  - **Gains:** The main files shrink further: a decision's work is done once its requirements exist.
  - **Costs:** The only place that holds the rejected options and why moves out of sight, while the requirements still cite it.
  - **Shape** (summary):

    ```text
    requirement written citing MODEL-D004  ->  MODEL-D004 moves to .retired/decision.json
    ```

- **Option** `reader-test`: An item leaves the main files once a reader no longer needs to see it as the project moves on: superseded, deleted, an answered question, a finished or abandoned spike. An accepted decision stays.
  - **Gains:** The main files hold only what is still read; one test covers every kind, including ones added later.
  - **Costs:** The test needs judgement per kind, and a reader looking for an answered question has to know to look in the retired files.
  - **Shape** (summary):

    ```text
    spottor status MODEL-Q001 retired --cause answered   # moves to .retired/question.json
    ```


- **Chosen:** `reader-test`. Because: The main files stay short and hold only what is still read, and git keeps the rest.
- **Rejected:** `delete-supersede`. Because: Each kind then brings back its own end states in the main files, which grow.
- **Rejected:** `endings`. Because: It moves out only what ends, so an answered question stays in the main files. The agent put this option first.
- **Rejected:** `hide-decisions`. Because: Only the decision holds the options it rejected and why, and a developer needs to explain each decision. nikessel first proposed this, and the agent set out what only a decision holds.

### <a id="model-d005"></a>MODEL-D005 How a retired item records why it retired

> A retired item records why, as one of a typed list of causes, or as free text where none fits.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model

**Summary.**

Every retired item records why it left force. The question is the form of that cause: a fixed list, free text, or a list with free text where nothing fits. The form decides whether retirements can be counted and whether a rare cause can be stated as it is.

**Overview.**

An item **retires** when it leaves force: superseded by another, deleted, an answered question, a finished spike, a refuted assumption. Each retirement records a **cause** (F10).

Causes are read two ways:
- **Counted.** F6 asks whether parts the agent wrote needed more correction than parts a human wrote. Totals of superseded or deleted items by mode need causes a program can tell apart.
- **Read.** A reader who finds a retired item wants to know what happened to it, and some endings fit no name given in advance.

It touches the status command, which takes the cause, and the retired files where the cause is kept (MODEL-R011).

**Detail.**

**Shapes.**

```text
spottor status MODEL-D001 retired --cause superseded-by:MODEL-D029
spottor status MODEL-S001 retired --cause other:"the crate it tested was dropped"
```

**Hard cases.**
- *A cause no list foresaw*, such as an item merged into another without a successor of its own. A fixed list forces it under the nearest name; free text holds it as it is.
- *Free text that means a listed cause.* "replaced by D029" and "superseded" count as two causes unless someone maps them.
- *A superseded item.* The cause names the successor, which is a link and has to resolve.

**Comparable tools.** 0.6.0 recorded a typed cause per retired item. Nygard's decision records mark a record superseded and name the record that replaces it.

**Record.**

F10 (2026-11-23) asked that every retirement record a reason, with retired items moved to hidden files. Session 2, batch 1, question 3 (2026-11-24) asked what retirement covers and what it records, with three options: every ending retires with a typed cause, only delete and supersede retire, and every ending retires with free text only.

- **Refers to:** [MODEL-R011](../areas/MODEL.md#model-r011) Retired items leave the main files; [MODEL-R012](../areas/MODEL.md#model-r012) A cause for each retired item; [MODEL-D004](../areas/MODEL.md#model-d004) Which items leave the main files

**Question.** In what form does a retired item record why it retired?

- **Option** `fixed`: A fixed list of causes and nothing else.
  - **Gains:** Every cause can be counted and compared, and no author has to word one.
  - **Costs:** A cause the list did not foresee is forced under the nearest name, so the record is wrong in that case.
  - **Shape** (summary):

    ```json
    "retired": {"cause": "deleted"}
    ```

- **Option** `free-text`: Free text only: the reason says what happened, in the author's words.
  - **Gains:** Any ending is said as it is, with no list to keep up to date.
  - **Costs:** Causes cannot be totalled without reading each one, and a successor is named in prose, not as a link.
  - **Shape** (summary):

    ```json
    "retired": {"reason": "replaced by the new grading rule"}
    ```

- **Option** `typed-text`: A typed cause from a list (superseded by, deleted, answered, finished, refuted, abandoned), with free text as the cause where none fits.
  - **Gains:** The common causes can be counted, and a rare one is kept in its own words.
  - **Costs:** Two forms to read; free text that means a listed cause is counted apart from it.
  - **Shape** (summary):

    ```json
    "retired": {"cause": {"other": "merged into MODEL-R004"}}
    ```


- **Chosen:** `typed-text`. Because: The common causes can be counted, and an uncommon one is still kept.
- **Rejected:** `fixed`. Because: An uncommon cause is then forced into a wrong one. The agent put this option first.
- **Rejected:** `free-text`. Because: Free text cannot be counted, and the counts show whether parts the agent wrote needed more changes later.

### <a id="model-d006"></a>MODEL-D006 How many parents a requirement may refine

> A requirement can refine more than one need, non-goal or requirement, and the parent links form a graph with no cycle.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [EV-004](../needs.md#ev-004) Research: one parent or several
- **Terms:** `parent`

**Summary.**

A requirement **refines** a parent: a need, a non-goal or a broader requirement it helps meet. The question is whether it may refine more than one. That sets whether the parent links form a tree or a graph, and how a need's coverage is read.

**Overview.**

A **parent link** says that a requirement exists to meet part of its parent. Coverage reads them upward: a need is met when the requirements under it are.

The case that raises the question is one behaviour that serves two needs, such as a check that guards both the citation's accuracy and the record's honesty.

What is at stake:
- **One parent** gives a tree: each requirement answers to one place, and coverage splits cleanly.
- **More than one parent** gives a graph, which must not loop, and coverage must count each item once. Practitioners name the costs: a child that is not atomic, parents that overlap.
- **A second kind of link** keeps the tree and records the other needs a requirement serves, without counting it there.

The research report on parents (EV-004) is the grounds; briefing 2 (EV-003) the facts on 0.6.0.

**Detail.**

**Shapes.**

```json
"parents": [{"parent": "NEED-016", "revision": "a43d7986195c"},
            {"parent": "NEED-018", "revision": "aaf6a3b9b770", "reason": "the same check keeps citations right"}]
```

**Hard cases.**
- *Coverage counted per link.* A requirement under two needs counted twice inflates totals; EV-004 gives a tool bug of exactly this kind.
- *A cycle.* With more than one parent, A under B under A becomes possible and needs a check.
- *Drawing the tree.* A graph shown as a tree repeats a node under each parent, unless one parent places it.

**Comparable tools** (EV-004): the standards' wording moved from one parent to one or more; Doorstop, sphinx-needs, StrictDoc and the others checked allow several. 0.6.0 allowed exactly one, and its levels were named system and component.

**What it touches.** A reason per extra parent (MODEL-D007), what a parent is (MODEL-D008), the graph code (MODEL-D010), and the cycle check (MODEL-R003).

**Record.**

Session 2, batch 1, question 4 (2026-11-24) asked what a parent is and what levels are for, with four options: as 0.6.0 (one parent, two named levels), one parent at any depth, more than one parent, and one parent plus links that serve without refining. In the third round nikessel asked for the pros and cons of one parent against several, and for online research as a report in the evidence directory, to be the grounds. The research report (EV-004) was written for that.

- **Refers to:** [EV-004](../needs.md#ev-004) Research: one parent or several; [EV-003](../needs.md#ev-003) Briefing 2: the item model; [MODEL-D007](../areas/MODEL.md#model-d007) Which parent links carry a reason; [MODEL-D008](../areas/MODEL.md#model-d008) Whether a parent requirement may be broad; [MODEL-R003](../areas/MODEL.md#model-r003) No cycle of parents
- **Quotes** [EV-004](../needs.md#ev-004) Research: one parent or several: "A TestLink bug double-counted coverage because counters ran "once per requirement link" instead of once per distinct item; the cause was many-to-many links."

**Question.** How many parents may a requirement refine?

- **Option** `one`: One parent for each requirement, at any depth; what part a requirement is about is its subject, not its level.
  - **Gains:** A tree: each requirement answers to one place, and a need's coverage reads straight off it.
  - **Costs:** A requirement that serves two parts is split into two, or names only one of them.
  - **Shape** (summary):

    ```json
    "parent": {"parent": "NEED-016", "revision": "a43d7986195c"}
    ```

- **Option** `serves`: One parent, plus links that say which other needs a requirement serves, without counting it under them.
  - **Gains:** The tree stays clean for coverage, and the other needs a requirement helps are still recorded.
  - **Costs:** A second kind of link a reader must tell from the first; a need served this way looks uncovered.
  - **Shape** (summary):

    ```json
    "parent": {"parent": "NEED-016"}, "serves": ["NEED-018"]
    ```

- **Option** `several`: More than one parent: a requirement may refine more than one need, non-goal or requirement, and the parent links form a graph with no cycle.
  - **Gains:** One behaviour that serves two parts says so once, and each need shows everything that meets it.
  - **Costs:** A cycle check, coverage counted by distinct items, and the risk of a child that is not atomic or of parents that overlap.
  - **Shape** (summary):

    ```json
    "parents": [{"parent": "NEED-016"}, {"parent": "NEED-018", "reason": "..."}]
    ```


- **Chosen:** `several`. Because: The standards say one or more, every tool in the report allows it, and a reason and a review meet the costs.
- **Rejected:** `one`. Because: A requirement that serves two parts is then split, or hides one of them. The agent put this option first, before the research.
- **Rejected:** `serves`. Because: Its extra links are not counted, so a need that relies on them shows nothing under it. A reader must also tell two kinds of link apart.

### <a id="model-d007"></a>MODEL-D007 Which parent links carry a reason

> The first parent link needs no reason, and each later parent link holds its own reason, in its type.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-004](../needs.md#ev-004) Research: one parent or several
- **Terms:** `parent`

**Summary.**

When a requirement may have several parents, some of its parent links may need to say why they exist. The question is which ones: every link, all links once there are two, every link but the first, or none by force.

**Overview.**

A **parent link** ties a requirement to a need, non-goal or requirement it refines (MODEL-D006). A **reason** on the link says why the requirement answers to that parent too.

The practitioners in EV-004 warn of links that pile up with no stated purpose. A reason makes each extra link explain itself, but a reason on a link that needs none only repeats that the requirement refines its parent.

What is at stake:
- how many reasons an author writes: most requirements have one parent;
- whether a missing reason can be written at all, or is caught later;
- whether one parent places the requirement in the rendered tree.

**Detail.**

**Shapes.**

```rust
struct Parents { first: FirstParent, later: Vec<LaterParent> }
struct LaterParent { parent: ParentId, pin: Revision, reason: NonEmptyText }
```

```text
spottor link MODEL-R002 NEED-016 --reason "it also keeps the spec written right first time"
```

**Hard cases.**
- *Adding a second parent* when all links are equal: the first link, which had no reason, then needs one.
- *Removing the first parent:* the next becomes first, and its reason may no longer be needed.
- *A rendered tree:* with a first parent, each requirement shows once, under it, with its other parents as references.

**Numbers.** All 246 requirements in 0.6.0's own spec had one parent, so a reason on every link means hundreds of reasons that say nothing new.

**Record.**

After batch 1 allowed several parents, session 2, batch 2, question 1 (2026-11-24) asked which parent links carry a reason, with four options: every link, all equal with reasons once there are several, a home parent plus extra parents with reasons, and reasons optional. Question 2 of the same batch asked how requirements with several parents are reviewed. The facts were in briefing 2 and the research report (EV-004).

- **Refers to:** [EV-004](../needs.md#ev-004) Research: one parent or several; [MODEL-D006](../areas/MODEL.md#model-d006) How many parents a requirement may refine; [MODEL-R002](../areas/MODEL.md#model-r002) A reason on each later parent

**Question.** Which parent links of a requirement carry a reason?

- **Option** `every`: Every parent link carries a reason, even the only one.
  - **Gains:** One rule for all links, and every link says why it exists.
  - **Costs:** Most requirements have one parent, and their reasons repeat that they refine it.
  - **Shape** (summary):

    ```json
    "parents": [{"parent": "NEED-001", "reason": "it refines this need"}]
    ```

- **Option** `once-several`: All parents equal: no reason with one parent; with two or more, every parent link needs one.
  - **Gains:** No parent is special, and a single parent needs no text.
  - **Costs:** A rule checked at run time; adding a second parent forces a reason onto the first.
  - **Shape** (summary):

    ```text
    2 parents -> both need a reason;  1 parent -> none
    ```

- **Option** `optional`: Any parent link may carry a reason; a review lists the extra links that have none.
  - **Gains:** No order among parents and no forced text; an author adds a reason where it helps.
  - **Costs:** An extra parent can be written with no reason, which is the pile-up the practitioners warn of.
  - **Shape** (summary):

    ```json
    {"parent": "NEED-008", "reason": null}
    ```

- **Option** `typed`: The first parent link needs no reason; each later one holds a reason that its type requires.
  - **Gains:** An extra parent without a reason cannot be written; the first parent places the requirement in the tree.
  - **Costs:** The first link is special, so removing it promotes the next, and the order of links carries meaning.
  - **Shape** (summary):

    ```json
    "parents": [{"parent": "NEED-001"}, {"parent": "NEED-008", "reason": "..."}]
    ```


- **Chosen:** `typed`. Because: An extra parent without a reason is then impossible to write. The agent put this option first.
- **Rejected:** `every`. Because: Most requirements have one parent, and a reason there would only repeat the link.
- **Rejected:** `once-several`. Because: It is a rule checked at run time, and adding a second parent forces a reason onto the first.
- **Rejected:** `optional`. Because: An extra parent can then be written with no reason.

### <a id="model-d008"></a>MODEL-D008 Whether a parent requirement may be broad

> A requirement is specific and can be verified at every level, and a parent covers a larger part, not a more vague one.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `parent`

**Summary.**

A requirement can be the parent of narrower requirements. The question is whether that parent must be as specific and verifiable as a leaf, or may be a broader statement that only its children make precise.

**Overview.**

A **leaf** is a requirement with no child requirement; a **parent** requirement has children that refine it. A requirement is meant to be specific and verifiable.

The tension: a parent covers more ground than its children. If only leaves must be precise, a parent can be a heading in sentence form. If every level must be precise, a parent has to say something checkable about a larger part.

It touches the language checks, which flag vague words in statements, and the review of a parent when its children change.

**Detail.**

**Example.** A broad parent: "spottor keeps the spec consistent." A precise parent of the same breadth: "IF a link names an item that does not exist, THEN spottor SHALL report an error." Its children then say which links and how the error reads.

**Hard cases.**
- *A heading with children that all hold.* Under leaf-only, the parent is met by its children; under precise, it must still hold on its own.
- *A parent nobody can test.* It cannot be shown met except through its children.

**Comparable tools.** Standards that name levels (system, component) often allow higher levels to be less detailed; 0.6.0 named two levels.

**Record.**

Session 2, batch 1, question 4 (2026-11-24) asked what a parent is and what levels are for. In the first round nikessel asked how a broad parent requirement fits with requirements being specific and actionable: is only a leaf specific, or does the definition change? The agent gave the facts on how levels are used elsewhere.

- **Refers to:** [MODEL-D006](../areas/MODEL.md#model-d006) How many parents a requirement may refine

**Question.** Must a parent requirement be as specific as a requirement with no child?

- **Option** `leaf-only`: Only a requirement with no child must be specific; a parent may state a broad aim that its children make precise.
  - **Gains:** Parents are easy to write and read as an outline of the spec.
  - **Costs:** A parent cannot be verified by itself, and the language checks must treat parents and leaves differently.
  - **Shape** (summary):

    ```text
    spottor keeps the spec consistent.   (met through its children)
    ```

- **Option** `precise`: Every level is precise and verifiable; a parent covers a larger part, not a vaguer one.
  - **Gains:** Every requirement can be checked on its own, and a parent never hides vagueness behind its children.
  - **Costs:** Broad parents are harder to write, and a statement that only groups its children has no place.
  - **Shape** (summary):

    ```text
    IF a link names an item that does not exist, THEN spottor SHALL report an error.
    ```


- **Chosen:** `precise`. Because: A vague parent is impossible to verify, and a wide part can be put as precisely as a narrow one.
- **Rejected:** `leaf-only`. Because: A parent is then a heading, not a requirement.

### <a id="model-d009"></a>MODEL-D009 Which file holds a link

> Each link is held in the file of the item that cites, with the revision of its target.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `cite`, `revision`

**Summary.**

Every link between two items is stored somewhere: in the item that cites, in a file of its own, or in both items. The choice decides what one write touches, whether the copies can disagree, and where a link's own data, such as a reason, sits.

**Overview.**

A **link** points from one item to another: a requirement to its parents, a decision to its grounds. Each link **pins** the **revision** of its target, a hash of the target's meaning at the time it was last reviewed, so a change to the target brings the citing item back.

Each file is written whole and at once; a command that writes two files is not (F35). So where a link lives decides whether adding it is one safe write.

What is at stake:
- a crash in the middle of a write;
- whether a link reads the same from both sides;
- whether a merge of two branches touches one file or two.

**Detail.**

**Shapes.**

```json
// in the citing item
"parents": [{"parent": "NEED-016", "revision": "a43d7986195c"}]
// in a file of its own
{"from": "MODEL-R003", "to": "NEED-016", "kind": "refines", "revision": "a43d7986195c"}
```

**Hard cases.**
- *A new requirement with two parents and reasons.* Held in the citing item, it is one file. In files of their own, it is three, and a crash can leave a requirement with no parent or a link to nothing.
- *Two items citing one target.* Each holds its own revision and reason, so nothing is shared between them.
- *Reading backward.* "What cites this need?" needs either a stored copy at the target or a pass over all items when the spec loads.

**Comparable tools.** 0.6.0 and Doorstop keep links in the item that points; ReqIF holds relations as objects of their own.

**Record.**

Session 2, batch 2, question 3 (2026-11-24) asked which item holds a link, with three options: the citing item, links as records of their own, and both ends. Before answering, nikessel asked whether any link is shared by several items.

- **Refers to:** [MODEL-D006](../areas/MODEL.md#model-d006) How many parents a requirement may refine; [MODEL-R009](../areas/MODEL.md#model-r009) No broken link

**Question.** Which file holds a link between two items?

- **Option** `both-ends`: Each link is stored in the files of both items it joins.
  - **Gains:** A link reads the same from either side, with nothing to work out at load.
  - **Costs:** Two copies that can disagree, and every new link writes into its target's file too.
  - **Shape** (summary):

    ```json
    // NEED-016: "cited_by": ["MODEL-R003"]
    ```

- **Option** `citing`: The citing item's file holds each of its links, with the revision of the target; the reverse links are worked out when the spec loads.
  - **Gains:** A new item with its links is one write; the link's data sits beside the item it explains.
  - **Costs:** Who cites an item is not stored at it, so the reverse view needs the whole spec loaded.
  - **Shape** (summary):

    ```json
    // MODEL-R003: "parents": [{"parent": "NEED-016", "revision": "a43d…"}]
    ```

- **Option** `own-files`: Links in files of their own, apart from the items, which hold none.
  - **Gains:** A link is a thing of its own with its own history, and items stay small.
  - **Costs:** A new item with links is several writes, and a crash between them leaves a link to nothing; the reason sits away from what it explains.
  - **Shape** (summary):

    ```text
    links/MODEL-R003--NEED-016.json
    ```


- **Chosen:** `citing`. Because: Each link belongs to one item, and two items that cite one target hold two links. The agent put this option first.
- **Rejected:** `both-ends`. Because: Two copies of one link can disagree, and each new link writes into the file of its target too.
- **Rejected:** `own-files`. Because: No link is shared by several items, so a file of its own holds nothing more.

### <a id="model-d010"></a>MODEL-D010 What code holds the graph of items and links

> The code holds the graph of items and links with the petgraph crate.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `code`, `petgraph`

**Summary.**

Items and their links form a graph that spottor walks: to find cycles, to list what a change reaches, to order output. The question is whether spottor writes that graph code itself or uses the petgraph crate.

**Overview.**

The **graph** has items as nodes and links as edges. spottor needs a few walks over it: cycles among parent links (MODEL-R003), the reverse walk from a changed item to what cites it, filtered views by kind of link, and a stable order so that output is the same on every run.

What is at stake: code to write and test by hand, against a dependency counted in the budget of crates (VIEW-D006). A spec holds hundreds to a few thousand items, so speed is no concern either way.

**Detail.**

**petgraph** (0.8.3, September 2025; EV-003) is the common Rust graph crate. It needs `fixedbitset`, `hashbrown` and `indexmap`. It provides Tarjan's components, cycle detection, topological sort, walks, reversed and filtered views. `Graph` addresses nodes by index, so a map from item id to index sits beside it, kept private; output is stable if items are inserted in id order. `GraphMap` uses the node value as key but allows only one edge per pair of nodes and needs ids that are `Copy`.

**0.6.0's own code**: two `BTreeMap`s, outgoing and incoming, chosen for sorted output, and its own Tarjan in about 75 lines plus tests.

**Shapes.**

```rust
let mut g = petgraph::Graph::<ItemId, LinkKind>::new();      // nodes in id order
let cycles = petgraph::algo::tarjan_scc(&g);                 // parent cycles
```

**Record.**

nikessel asked in session 2, batch 1, round 4 (2026-11-24) that petgraph be considered for holding the graph (F37). Session 2, batch 2, question 5 weighed it, given with the agent's view up front since it was mechanics, and left the final call to the dependency budget of session 12.

Built in full on 2026-11-27, after nikessel's answer of that day to batch 1 (build what each ruling says; until then petgraph found parent cycles only). One graph of every item and link, held with petgraph and built from the items whenever a spec is read (MODEL-R028), is now read by every walk over links: `show`'s links to an item, the views' "Refined by", "Needs" and "Cited by", and the cycle check. Value judgment by the agent: the graph is built where it is read, not kept beside the spec, since a write changes the items and a kept graph would have to follow; building it is one pass over the items, as the maps it replaced were. Nothing lists the reach of a change yet: no requirement asks for it.

- **Refers to:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [MODEL-R003](../areas/MODEL.md#model-r003) No cycle of parents; [VIEW-D006](../areas/VIEW.md#view-d006) Which crates spottor may depend on

**Question.** What code holds the graph of items and links?

- **Option** `own`: Write the graph code by hand: maps of outgoing and incoming links and a cycle search, as 0.6.0 did.
  - **Gains:** No dependency, and the code fits spottor's ids and order exactly.
  - **Costs:** Each walk and the cycle search are written and tested by hand, about 75 lines plus tests for the cycles alone.
  - **Shape** (summary):

    ```rust
    struct Graph { out: BTreeMap<ItemId, Vec<Link>>, back: BTreeMap<ItemId, Vec<Link>> }
    ```

- **Option** `petgraph`: Use the petgraph crate, built from the items each time the spec is read.
  - **Gains:** Cycles, reverse walks, filtered views and ordering come written and tested.
  - **Costs:** Three small dependencies, and a map from item id to node index beside the graph.
  - **Shape** (summary):

    ```toml
    [dependencies] petgraph = "0.8"
    ```


- **Chosen:** `petgraph`. Because: It holds a graph and walks it, so the code does not write that again. The agent put this option first.
- **Rejected:** `own`. Because: The walks and the checks for a cycle are already written there, with tests.

### <a id="model-d012"></a>MODEL-D012 At which confidence a likelihood may be given

> A likelihood is given only at high confidence or above, and is left out where the evidence allows none.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `confidence`

**Summary.**

A grade has a confidence and may have a likelihood (MODEL-D030). The question is how much confidence a grade needs before it may also state a likelihood, so that a probability is never claimed on evidence too thin to bear it.

**Overview.**

**Confidence** says how well a claim is backed; **likelihood** says how probable it is. A likelihood on thin evidence claims more than is known: "low confidence, unlikely" reads as if users probably do not want something, when nothing is known either way.

The IPCC guidance gives a likelihood only where the evidence allows it, and treats a finding given a likelihood as one of high or very high confidence (EV-003). With limited evidence and low agreement it gives only the evidence and agreement words.

What is at stake: which grades can exist, whether the rule is held by the type or by a check, and what an author writes for a claim on thin evidence.

**Detail.**

**Shapes.**

```rust
// the likelihood sits inside the confidences that allow it
enum Grade { VeryLow, Low, Medium, High(Option<Likelihood>), VeryHigh(Option<Likelihood>) }
```

```json
"grade": "medium"                 // allowed under every option
"grade": {"medium": "likely"}     // allowed only if the line is at medium or below
```

**Hard cases.**
- *A need for open-source users, on the author's word.* Low confidence; a likelihood would be a guess.
- *A hand edit that writes a likelihood below the line.* If the type has no such value, the file does not load; if a check guards it, the file loads and the check reports it.
- *At or above the line.* The likelihood may still be left out where the evidence says nothing about probability.

**Record.**

Batch 5 of session 2 gave the open-source group "low confidence and low likelihood" on a need, and the agent flagged that this goes against the IPCC guidance. Session 2, batch 6, question 2 (2026-11-25) asked when a likelihood is given where the evidence is thin, with four options: both always, likelihood only from medium confidence up, the IPCC in full with evidence and agreement recorded, and a likelihood optional at any confidence. Batch 7 asked whether the likelihood is optional at high confidence.

- **Refers to:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [MODEL-D030](../areas/MODEL.md#model-d030) Which measures a graded claim carries; [MODEL-R001](../areas/MODEL.md#model-r001) No likelihood below high confidence
- **Quotes** [EV-003](../needs.md#ev-003) Briefing 2: the item model: "A finding given a likelihood is taken to have high or very high confidence unless the text says otherwise."

**Question.** From which confidence up may a grade give a likelihood?

- **Option** `always`: Every grade holds both a confidence and a likelihood.
  - **Gains:** One shape for every grade, nothing optional, and any two grades compare on both measures.
  - **Costs:** Thin evidence is forced into a probability nobody has, such as unlikely for a need nobody has asked about.
  - **Shape** (summary):

    ```json
    "grade": {"confidence": "low", "likelihood": "unlikely"}
    ```

- **Option** `any`: A likelihood is optional at any confidence, the author's call.
  - **Gains:** No rule to learn or check; an author states a probability whenever they have one in mind.
  - **Costs:** A probability on thin evidence is allowed, the claim the IPCC rules out.
  - **Shape** (summary):

    ```json
    "grade": {"very_low": "likely"}
    ```

- **Option** `full`: The IPCC in full: evidence (limited, medium, robust) and agreement (low, medium, high) are recorded too; confidence where they allow it, and a likelihood only from high confidence up.
  - **Gains:** The grade shows why it stands where it does, and follows the guidance to the letter.
  - **Costs:** Two more scales for an author to set on every grade.
  - **Shape** (summary):

    ```json
    "grade": {"evidence": "limited", "agreement": "low"}
    ```

- **Option** `high`: From high confidence up, as the IPCC draws the line; at or above it a likelihood is optional.
  - **Gains:** It follows the chosen source, and the type can hold the rule, so a likelihood below the line cannot be written.
  - **Costs:** Most early claims sit below high, so a probable but thinly backed claim cannot say so.
  - **Shape** (summary):

    ```json
    "grade": {"high": "likely"}
    ```

- **Option** `medium`: From medium confidence up; below medium a grade has no likelihood.
  - **Gains:** A middling claim can still state a probability; one rule keeps a likelihood off a claim held on one person's word.
  - **Costs:** A likelihood at medium confidence claims more than the IPCC allows.
  - **Shape** (summary):

    ```json
    "grade": {"medium": "likely"}
    ```


- **Chosen:** `high`. Because: The IPCC gives a likelihood only where the evidence allows one, and the type then has no value for one below that line.
- **Rejected:** `always`. Because: It forces a likelihood just where the IPCC rules one out.
- **Rejected:** `any`. Because: It allows the very claim that the IPCC rules out.
- **Rejected:** `full`. Because: It adds two more measures for an author to set on every grade.
- **Rejected:** `medium`. Because: It goes against the IPCC guidance that the spec chose to follow. The agent put this option first.

### <a id="model-d013"></a>MODEL-D013 Which items and links carry a grade

> A statement about the world that the spec relies on carries a grade, and a choice, a definition or a plan does not.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grade`, `spec`, `statement`

**Summary.**

A grade says how sure the spec is of a claim (MODEL-D030). The question is what carries one: every item, only claims about the world, or grades on items alone or on links alone. It decides where an author must grade and where a grade would only repeat another.

**Overview.**

A grade can sit in two places:
- **on an item**, for its own soundness: an assumption's likelihood, a report whose spike may have had a bug;
- **on a link**, for how far one item supports another: how much a group needs a need.

Not every item states something that could be wrong. A decision is a choice, a term a definition, a spike a plan. Grading them asks an author for a number that says nothing, or copies the grades of their grounds.

The case that shapes it: one need, two user groups. The author certainly needs it; open-source users may not (F39). One grade on the need cannot hold both.

**Detail.**

**Shapes.**

```rust
struct Assumption { statement: Text, grade: Grade, .. }
struct GroupLink  { group: GroupId, pin: Revision, grade: Grade }     // need -> group
struct Cites<T>   { target: T, pin: Revision }                        // no grade
```

**Candidates, item by item.** Assumption: a claim the spec rests on. Report once written: its findings may be wrong. Need: graded per group it serves. Requirement, decision, non-goal: choices. Question, spike, area, group, finding: open, a plan, a definition, or temporary. A citation: the target holds the grade.

**Hard cases.**
- *A decision on weak grounds.* Its grade is its grounds' grades; a grade of its own may disagree with them.
- *A report cited by ten decisions.* Its soundness is one fact; copied onto ten links it can drift.
- *An agent deciding for a human.* What the decision rests on is a claim that the human would choose so, which can be graded.

**Record.**

Session 2, batch 6, question 3 (2026-11-25) asked where grades sit, with three options: on items, on links, or both. nikessel asked for examples and a code sketch before answering. Batch 7 set out the agent's design of the grade types, with a table of the things graded, and asked in question 1 whether its rule holds.

- **Refers to:** [MODEL-D030](../areas/MODEL.md#model-d030) Which measures a graded claim carries; [MODEL-D014](../areas/MODEL.md#model-d014) Whether a graded claim may be left ungraded; [MODEL-R006](../areas/MODEL.md#model-r006) A grade on each link from a need to a group

**Question.** Which items and links carry a grade?

- **Option** `all`: A grade on every item, of every kind.
  - **Gains:** One rule, and every item shows how sure its author is.
  - **Costs:** A grade on a choice or a plan repeats its grounds' grades or says nothing, and authors grade by habit.
  - **Shape** (summary):

    ```json
    // every item: "grade": "medium"
    ```

- **Option** `items`: Grades on items only: an assumption, a report and a need carry their own.
  - **Gains:** A grade is found on the item it describes; links stay plain.
  - **Costs:** One need holds one grade, so the author's group and the open-source group cannot differ.
  - **Shape** (summary):

    ```json
    // NEED-001: "grade": "low"
    ```

- **Option** `links`: Grades on links only: a grade always says how far one item supports another.
  - **Gains:** One place for grades, and each says something about a pair of items.
  - **Costs:** A report's soundness is copied onto every link that cites it, and the copies can drift.
  - **Shape** (summary):

    ```json
    "grounds": {"reports": {"EV-003": {"grade": "high"}}}
    ```

- **Option** `world`: A claim about the world that the spec relies on carries a grade, on the item or the link that states it; a choice, a definition or a plan does not.
  - **Gains:** A grade is asked for only where it says something, and its type says which kinds need one.
  - **Costs:** An author must tell a claim from a choice for each kind; a decision's strength is read off its grounds.
  - **Shape** (summary):

    ```text
    graded: assumption, active report, need -> group link
    ```


- **Chosen:** `world`. Because: A choice rests on its grounds, so its grade is theirs, and a grade is never forced where it has no use.
- **Rejected:** `all`. Because: A grade on a choice or a plan repeats the grades of its grounds, or says nothing.
- **Rejected:** `items`. Because: A grade on the need cannot hold a different confidence for each group it serves.
- **Rejected:** `links`. Because: The grade of a report would be copied onto every link that cites it.

### <a id="model-d014"></a>MODEL-D014 Whether a graded claim may be left ungraded

> A graded kind is always graded, and knowing nothing is very low confidence.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `confidence`, `kind`

**Summary.**

Where a kind carries a grade (MODEL-D013), an author may not know yet how sure to be. The question is whether a grade may be missing for a while, or whether "nothing known" is itself a grade.

**Overview.**

A **graded kind** is one whose type holds a grade: an assumption, a written report, a need's link to a group. A new claim often has no evidence at first.

Two readings of that state:
- **not graded yet**: the grade is missing, and something should report it until it is set;
- **very low confidence**: the lowest grade on the IPCC scale, which says honestly that little is known.

It touches the grade types, the checks, and the rule that a fall in grade brings the citing items back for review.

**Detail.**

**Shapes.**

```json
"grade": "very_low"     // a grade
"grade": null           // not graded yet
```

**Hard cases.**
- *A report named but not written.* It has nothing to grade until it exists; its proposed state already says so.
- *A need for a group nobody has asked.* Very low says little is known; a missing grade says nothing at all, and an item that cites it cannot tell.
- *Falls in grade.* With a missing state, it is unclear whether going from none to low is a rise.

**Record.**

Session 2, batch 7 (2026-11-25) set out the agent's design of grades in the type system and asked four questions; question 3 asked whether there is a "not graded yet" state, and stated the agent's view with it.

- **Refers to:** [MODEL-D013](../areas/MODEL.md#model-d013) Which items and links carry a grade; [MODEL-D030](../areas/MODEL.md#model-d030) Which measures a graded claim carries

**Question.** May a graded claim be left without a grade?

- **Option** `ungraded`: A state of not graded yet, reported until an author sets a grade.
  - **Gains:** A claim can be written before it is judged, and the report shows which claims still need judging.
  - **Costs:** A claim the spec rests on can stand with no grade at all, and every reader of grades must handle the missing case.
  - **Shape** (summary):

    ```rust
    struct Assumption { grade: Option<Grade>, .. }
    ```

- **Option** `very-low`: A graded kind is always graded; knowing nothing is very low confidence.
  - **Gains:** Every claim states how sure it is, and the type has no missing state to handle.
  - **Costs:** An author must pick a grade before knowing much, and very low by default can hide that nobody looked.
  - **Shape** (summary):

    ```rust
    struct Assumption { grade: Grade, .. }   // no Option
    ```


- **Chosen:** `very-low`. Because: Very low confidence is an honest grade, and a missing one says nothing. The agent put this option first.
- **Rejected:** `ungraded`. Because: It leaves a claim that the spec rests on with no grade at all.

### <a id="model-d016"></a>MODEL-D016 Which kinds of item sit in an area, and which in the whole spec

> Needs and non-goals belong to the spec, requirements always belong to an area, and decisions and questions can be either.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `spec`

**Summary.**

Which kinds of item live in an **area**, and which belong to the whole spec. The split decides where an author files each item, which words its text is read against, and which links between the parts of a spec can be checked.

**Overview.**

An **area** is one part of a spec, such as MODEL or STORE. It has its own requirements, its own words where it needs them (F38), and a list of the areas it may depend on. An item in an area carries the area's code in its id (`MODEL-R001`); a spec-wide one does not (`NEED-001`).

Some items are about one part: a requirement on how files are stored. Some are about the whole: a need, which a user states without caring which part meets it, or the choice of which areas to make. Others can go either way: an assumption under a need, a question that spans two parts.

It touches the ids, the check on links between areas (MODEL-D018), how a spec gets its first area (MODEL-D017), the words an area reads (F38), and whether a requirement can belong to the whole spec, which MODEL-D039 answered no.

**Detail.**

**Scenarios.**
- The decision on which areas to make. No area exists before it, so it cannot sit in one.
- An assumption under a need, "agents run commands in parallel". F34 notes it need not sit in an area; an assumption under a requirement probably sits in the requirement's area.
- A spike that answers a question on storage. It goes where the question goes.

**Hard cases.**
- An item that starts vague and becomes specific has to move, and a move changes its id.
- If the author decides, two authors file the same kind of item in different places.

**Comparable tools.**
- toulmin 0.6.0 put requirements, decisions, assumptions, questions and spikes each in one area, and needs, non-goals and dimensions in the spec as a whole (EV-003).
- Doorstop groups items into documents that form a tree; every item sits in exactly one document.

**Record.**

Session 2, batch 3, question 2 (2026-11-24) asked what an area holds and where an assumption lives, with four options: as 0.6.0; areas hold requirements only; area or spec-wide by the author's call, with some kinds fixed; or no areas, with the subject of each item (session 1) grouping them. It came with F34, which said the assumption under a need need not sit in an area. The item also carries a second option, every item in an area, written when the ruling became an item.

- **Refers to:** [MODEL-D017](../areas/MODEL.md#model-d017) How a spec gets its first area; [MODEL-D018](../areas/MODEL.md#model-d018) Which links between areas are checked; [MODEL-D039](../areas/MODEL.md#model-d039) Requirements of the whole spec; [EV-003](../needs.md#ev-003) Briefing 2: the item model

**Question.** Which kinds of item belong to an area, and which belong to the whole spec?

- **Option** `all-areas`: Every item sits in an area, needs and spec-wide decisions included.
  - **Gains:** One rule with no exceptions: every item has an area code, reads its area's words and follows its area's dependencies.
  - **Costs:** A need, which no one part owns, and a decision on which areas to make must be filed in an area that does not fit them.
  - **Shape** (summary):

    ```text
    MODEL-N001, MODEL-R001, MODEL-D001   (no spec-wide ids)
    ```

- **Option** `by-kind`: Fixed where it is clear: needs and non-goals belong to the spec, requirements to an area. Decisions and questions go in an area or the spec, as the author judges.
  - **Gains:** Each item sits where its scope is, and a choice that spans parts can stay spec-wide.
  - **Costs:** Two places to look for a decision; two authors may file alike items differently; spottor checks only the fixed part.
  - **Shape** (summary):

    ```text
    NEED-001, WONT-001 (spec) · MODEL-R001 (area) · a decision: in an area or spec-wide
    ```

- **Option** `fixed`: As 0.6.0: needs, non-goals and dimensions belong to the spec; requirements, decisions, assumptions, questions and spikes each to one area.
  - **Gains:** No judgement: the place follows from the kind, and readers of 0.6.0 know it.
  - **Costs:** An assumption under a need, or a choice that spans parts, must be forced into one area.
- **Option** `no-areas`: No areas: the subject of each item says which part it is about, and filters group the items.
  - **Gains:** No area to choose, move or depend on, and one vocabulary for the whole spec.
  - **Costs:** It loses the words of each part and the check on what a part may rely on.
- **Option** `requirements-only`: Areas hold requirements only; every other kind belongs to the whole spec.
  - **Gains:** A simple rule, and an area is exactly the unit that is built and reviewed.
  - **Costs:** A part's decisions sit away from the requirements they shape, and its words cover none of them.

- **Chosen:** `by-kind`. Because: A user does not care which area meets a need, and anything specific belongs to an area.
- **Rejected:** `all-areas`. Because: Needs belong to the whole spec, and some decisions, such as which areas to make, belong to no area.
- **Rejected:** `fixed`. Because: It forces the assumption under a need, and a choice about more than one part, into an area where it does not belong.
- **Rejected:** `no-areas`. Because: An area holds its own words, since two parts of one spec can mean different things by one word.
- **Rejected:** `requirements-only`. Because: It would take the decisions of a part away from the requirements they shape.

### <a id="model-d017"></a>MODEL-D017 How a spec gets its first area

> The first requirement is refused until the spec has an area, and the refusal says how to add one.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `spec`

**Summary.**

A requirement always sits in an area, so a new spec has nowhere to put its first one. This decides how a spec gets its first area, and with it whether the author must guess the parts of the system before the needs are known.

**Overview.**

A spec starts with `spottor init`, which asks for the autonomy setup (AUTO-R007). Requirements always belong to an area (MODEL-D016), and their ids carry its code, as in `STORE-R004`. Until an area exists, `new requirement` has no home.

The early work on a spec is spec-wide: groups of users, needs, research. Where the parts of the system lie often shows only once the needs are written.

It touches what `init` asks, the stability of ids (a change in meaning gets a new id, but an id itself never changes, F18), and what a new author meets first.

**Detail.**

**Scenario.** An author runs `spottor init`, writes three needs, and then tries:

```text
spottor new requirement --statement "spottor SHALL …"
```

**Hard cases.**
- The author knows the parts from the start, for a small tool, and wants to write requirements at once.
- The parts are guessed early and turn out wrong. Moving a requirement to another area gives it a new id.
- A small spec that never needs a second area.

**This project.** Its areas were left to sessions 1 and 2, so that the needs could show where the parts lie; MODEL and REVIEW came first, the other areas later (draft SG-AREA-01).

**Record.**

Session 2, batch 4, question 6 (2026-11-25), after batch 3 had settled that requirements always belong to an area. It offered three options: `init` asks for the first area; a default unnamed area whose ids carry no code until a second area exists; or nothing special, with the first requirement refused until an area exists.

- **Refers to:** [MODEL-D016](../areas/MODEL.md#model-d016) Which kinds of item sit in an area, and which in the whole spec; [MODEL-R004](../areas/MODEL.md#model-r004) No requirement before an area; [AUTO-R007](../areas/AUTO.md#auto-r007) The setup comes first

**Question.** What happens when an author adds a requirement to a spec that has no area yet?

- **Option** `default-area`: A spec with no area holds its requirements in an unnamed one, and ids carry no area code until a second area exists.
  - **Gains:** Nothing to name and nothing refused; a small spec never needs to think about areas.
  - **Costs:** When a second area arrives, every id in the unnamed area changes, and so does every citation and mention of it.
  - **Shape** (summary):

    ```text
    R001, R002 … then, with a second area: CORE-R001, CORE-R002
    ```

- **Option** `init-area`: `init` asks for the first area, named by the author, so a spec always has one.
  - **Gains:** One question at the start, then one rule for every spec, and the first requirement always has a home.
  - **Costs:** It forces a guess at the parts before the needs show them, and a wrong guess means moving items and changing ids later.
  - **Shape** (summary):

    ```text
    spottor init --default-mode … --ceiling … --area CORE "The core"
    ```

- **Option** `refuse`: Nothing special: the first requirement is turned away while the spec has no area, with a message naming the command that adds one.
  - **Gains:** No guess is forced: spec-wide work comes first, and the area is made when its part is known. The message teaches the step.
  - **Costs:** The first thing a new author tries may be refused, and a small spec needs one more command.
  - **Shape** (summary):

    ```text
    error: the spec has no area yet: add one first with `spottor new area CODE --name NAME --purpose TEXT --risk low`
    ```


- **Chosen:** `refuse`. Because: A spec starts with work for the whole spec, and before the needs are known it is hard to tell what an area is.
- **Rejected:** `default-area`. Because: Ids would change when a second area is added, while an id is meant never to change.
- **Rejected:** `init-area`. Because: It forces a guess at the areas before the needs show where the parts lie.

### <a id="model-d018"></a>MODEL-D018 Which links between areas are checked

> An item can cite an item of another area only when its own area can depend on that area.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `cite`

**Summary.**

Each area lists the areas it may depend on. This decides which links from an item in one area to an item in another that list governs, and so whether the list says everything an area relies on or only part of it.

**Overview.**

To **cite** is to link from one item to another it rests on, pinned at the target's revision (MODEL-D009). An area's list of the areas it **may depend on** forms no loop, and sets the order the parts can be built in.

Links are of several kinds: a requirement refines or depends on another, and a decision or requirement rests on decisions, assumptions and reports. Any of these can point into another area.

It touches the check itself (MODEL-R005), spec-wide items, which belong to no area (MODEL-D016), and the words an area may read (F38).

**Detail.**

**Scenario.** In a spec for a web shop, a requirement in UI rests on an assumption in DISK, "a reader sees a whole file, because every write renames". UI's list names only CORE. Under one rule the link is an error until UI declares that it depends on DISK; under another it passes, and UI's list never shows that it relies on DISK.

```json
"areas/UI/area.json": {"may_depend_on": ["CORE"]}
```

**Hard cases.**
- A spec-wide item, such as a need or a report of the whole spec, is cited from many areas.
- Declaring a dependency to make one link pass can open the way to a loop elsewhere, which is refused.

**What 0.6.0 did** (EV-003): it checked only a requirement's link to a requirement it depends on, and let links to decisions, assumptions and reports cross freely.

**Record.**

Session 2, batch 3, question 2 (2026-11-24) proposed, as part of one option, that an item in an area may be cited only from its own area and the areas that may depend on it. The answer to that batch left this rule open, so batch 4, question 4 (2026-11-25) asked it on its own, with three options: as 0.6.0, every link checked, or no rule.

- **Refers to:** [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link; [MODEL-D016](../areas/MODEL.md#model-d016) Which kinds of item sit in an area, and which in the whole spec; [MODEL-R005](../areas/MODEL.md#model-r005) Citations follow the area dependencies; [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Quotes** [EV-003](../needs.md#ev-003) Briefing 2: the item model: "Only a requirement's "depends on" link is checked against it."

**Question.** Which links from an item in one area to an item in another are held to the areas it may depend on?

- **Option** `declared`: Every link is checked: an item in an area may cite its own area, the areas it may depend on, and spec-wide items.
  - **Gains:** The list of dependencies says everything an area relies on, grounds included.
  - **Costs:** A new link into another area may need a new dependency first, so more errors to resolve while writing.
  - **Shape** (summary):

    ```text
    error: UI-R004 cites DISK-A001, but UI may not depend on DISK
    ```

- **Option** `depends-only`: Only a requirement's link to a requirement it depends on is checked against the list, as 0.6.0 did.
  - **Gains:** The build order between parts is checked, and grounds can be cited from anywhere without friction.
  - **Costs:** An area's decisions, assumptions and reports from other areas stay outside its list.
- **Option** `free`: Any link may cross areas: areas group items and hold words, and nothing between them is checked.
  - **Gains:** No friction while writing, and nothing to declare or keep in step.
  - **Costs:** The list of dependencies has nothing to check against, so it says nothing about what an area relies on.

- **Chosen:** `declared`. Because: The dependencies of an area are then what its links show.
- **Rejected:** `depends-only`. Because: Grounds in other areas would stay outside the list, so it would not say all an area relies on.
- **Rejected:** `free`. Because: The areas an area can depend on then say nothing.

### <a id="model-d019"></a>MODEL-D019 How the spec holds a report

> A report is an item with an id and a status, active once written, and a review records each change to it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `id`, `review`, `status`

**Summary.**

A **report** is the written result of research or an experiment, which needs and decisions cite as evidence. This decides whether a report is a plain file or an item with an id and a status, which sets how a missing, changed or withdrawn report shows.

**Overview.**

A report is markdown: the method, what was found, the numbers. A **spike** is a planned experiment that ends in a report. Items cite a report with a grade of how far it supports them.

Evidence changes over time:
- a report is named before it is written, so an item can wait on it;
- a report is rewritten, and what rests on it should come back for review (F36);
- a report is withdrawn or replaced.

It touches the grounds of decisions and needs, the review of an item when what it rests on changes, the kinds of item (MODEL-D001), retirement (MODEL-D004, MODEL-D005), and the ids.

**Detail.**

**Scenario.** A decision cites "research on measuring time", which is planned but not written. Later the research is written, then corrected a day after.
- As a file: until written, the citation names a missing file. The correction changes its hash, and what cites it comes back.
- As an item: until written, it is a proposed report. Written, it is active; the correction is reviewed and recorded, and what cites it comes back.

**Hard cases.**
- A report whose spike had a bug: is the report withdrawn, or graded lower?
- A report that is written but nobody has checked yet.

**What 0.6.0 did** (EV-003): a spike was an item, planned, running, then concluded or abandoned. A report was a markdown file in the evidence folder, cited by name, which weighed nothing until a review sealed it by its content hash.

**Record.**

Session 2, batch 3, question 3 (2026-11-24) asked how evidence is held, with three options: as 0.6.0, a spike as an item and a report as a file checked by its hash; reports as items, a spike being a report not yet written; or reports only, with spikes dropped. Whether spikes stay is a matter of the kinds (MODEL-D001). Batch 4, question 5 (2026-11-25) then asked the states of reports and spikes in the one lifecycle, including a draft state for a report written but not reviewed.

- **Refers to:** [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds; [MODEL-D004](../areas/MODEL.md#model-d004) Which items leave the main files; [MODEL-D005](../areas/MODEL.md#model-d005) How a retired item records why it retired; [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Quotes** [EV-003](../needs.md#ev-003) Briefing 2: the item model: "the evidence directory holds markdown reports that items cite but that have no status"

**Question.** How does the spec hold a report that items cite as evidence?

- **Option** `draft`: Each report is an item, with a state of its own for a report written but not yet reviewed, which weighs nothing until reviewed.
  - **Gains:** A reader tells a checked report from an unchecked one at a glance.
  - **Costs:** One more state to learn and to move through, for a fact that the content hash and the review record already tell.
- **Option** `files`: Reports are markdown files that items name, checked by a hash of their content.
  - **Gains:** No kind and no lifecycle for what is a document; the hash already notices any change to it.
  - **Costs:** A report not yet written shows only as a missing file, and withdrawing one leaves no record.
  - **Shape** (summary):

    ```json
    "grounds": {"reports": {"evidence/time.md": {"hash": "f5a7…"}}}
    ```

- **Option** `item`: Each report is an item with an id and a status, active once written; a review records each new content hash.
  - **Gains:** A report named but not written shows in its status; it retires by the same rules as every kind, and is cited like any item.
  - **Costs:** A sidecar file and a lifecycle for each report, and every correction needs a review before it counts.
  - **Shape** (summary):

    ```json
    reports/005.json: {"title": "…", "status": {"active": …}, "file": "research-02-time.md", "content": "f5a7…"}
    ```


- **Chosen:** `item`. Because: A report named but not written then shows in its status, and it retires by the same rules as the other kinds.
- **Rejected:** `draft`. Because: The content hash and a review already tell a written report from a reviewed one, so the state would add nothing.
- **Rejected:** `files`. Because: A report not written yet then shows only as a missing file.

### <a id="model-d021"></a>MODEL-D021 The risk of the MODEL and REVIEW areas before spottor has users

> The item model and review stay at low risk until users show uses of spottor where a bug costs more.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [MODEL-A001](../areas/MODEL.md#model-a001) Only the author uses spottor
- **Terms:** `review`, `spottor`

**Summary.**

Each area carries a **risk**: what a mistake in it costs. This decides the risk of MODEL (the item model) and REVIEW (what brings items back for review) while spottor has no users but its author, which weighs how much care their work gets.

**Overview.**

Risk takes four words: `low` (cheap to find and undo), `medium` (some rework), `high` (costs users or data) and `critical` (costs users or data, and may not be found in time). A requirement may name its own risk over its area's.

Risk is relative (F6): a part's risk is judged against the spec, and the spec's against its use. A development tool matters as much as the specs that rest on it.

It touches the autonomy setup, where a risk binding can cap how far the agent goes on risky items (AUTO-D012); the assumption that only the author uses spottor (MODEL-A001); and how the agent spends care on each area.

**Detail.**

**The case for more care.** A bug in MODEL tends to show: a link that does not resolve, an item that does not load. A bug in REVIEW can be silent: an item stays in force on grounds that fell, and nothing says so.

**The case for less.** Before the first release no one else's spec depends on spottor, and a non-goal rules out reading files written by earlier builds, so a mistake costs rework and no data.

**Hard cases.**
- The first outside user arrives. Whatever is set must come back for review then.
- Setting by expected use: a database is judged by the data it will hold, before it holds any. Where spottor is going is less clear.

**Record.**

Session 2, batch 10 (2026-11-25) set up the two areas before their first item: autonomy, risk and the three dimensions. Question 2 asked their risk, with three options: `medium` for both; `medium` for MODEL and `high` or `critical` for REVIEW, since a review that never fires is silent; or none until the code starts. F6 (session 0, 2026-11-23) had asked that risk nest: "Even a low-risk part of an avionics spec weighs more than the highest-risk part of a browser app."

- **Refers to:** [MODEL-A001](../areas/MODEL.md#model-a001) Only the author uses spottor; [AUTO-D012](../areas/AUTO.md#auto-d012) What risk changes; [WONT-001](../needs.md#wont-001) No compatibility on disk before the first release

**Question.** What risk do the item model and the review areas carry before spottor has users?

- **Option** `expected`: Set each area's risk by the uses spottor is expected to have once it is released.
  - **Gains:** Care fits where the tool is going, as a database is built for the data it will hold, before it holds any.
  - **Costs:** The expected use is a guess, and may set a high risk for uses that never come.
- **Option** `low`: `low` for both areas until users show uses where a bug costs more, with a date to look again.
  - **Gains:** The least care spent while the only user is the author, and a review date brings it back.
  - **Costs:** A silent bug in REVIEW gets the least care, and the risk must be raised by hand when users come.
  - **Shape** (summary):

    ```json
    areas/MODEL/area.json: "risk": "low"
    ```

- **Option** `medium`: `medium` for both areas: before the first release, a mistake costs rework and no one's data.
  - **Gains:** Some extra care in the two areas every other area rests on, and the level the plan set out.
  - **Costs:** Care spent where a bug costs one person some rework.
- **Option** `split`: `medium` for MODEL, and `high` or `critical` for REVIEW, since a review that never fires is silent.
  - **Gains:** Care goes where a failure hides, without raising the area whose bugs show.
  - **Costs:** Much more care for an area whose failure, before any user, costs its author rework.
- **Option** `unset`: No risk for either area until their code starts.
  - **Gains:** No number picked before there are facts to judge it by.
  - **Costs:** The areas would hold items with no risk, while F6 asks that risk be tagged from the start.

- **Chosen:** `low`. Because: With no users yet, a bug costs rework and no data, and the risk rises as users come.
- **Rejected:** `expected`. Because: Where spottor is going is not known yet, while a database has data to keep safe. This view came up in the answer, not among the options.
- **Rejected:** `medium`. Because: With no users yet, a bug costs rework and no data, which is what the low rung means, and the risk rises as users come.
- **Rejected:** `split`. Because: Before any user, an error in the review area that nobody sees still costs rework and no data. One requirement can still name a higher risk of its own.
- **Rejected:** `unset`. Because: Every area carries a risk, and a review date brings it back once users come.

### <a id="model-d022"></a>MODEL-D022 Which groups of users this spec names

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-001](../needs.md#ev-001) Briefing 1: needs, users, non-goals, systems; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `spec`, `tool`

**Summary.**

Needs are graded against the users they serve (F39), so this spec has to name its users. This decides whether it names one group or two, and so whether a need can be sure for its author and unsure for everyone else.

**Overview.**

A **user group** is an item naming a set of users; a need links to the groups it serves (MODEL-D031). Two uses of spottor were in view: its author, using it as an internal tool to design software, and anyone using it as an open source tool, with no one more specific in mind.

The author's word makes a need near certain for the author. For people the author has never asked, the same word is weak evidence.

It touches every need's links and grades, the assumption that only the author uses spottor (MODEL-A001), and the needs' review dates.

**Detail.**

**Scenario.** NEED-031, time is measured: the author asked for it, so high confidence for the author. For open source users nothing is known, so low confidence and no likelihood (MODEL-D012).

```json
"serves": {"GROUP-001": {"grade": {"confidence": "high"}},
           "GROUP-002": {"grade": {"confidence": "low"}}}
```

**Hard cases.**
- A group as wide as "anyone" says little about whom to ask. It can be split later.
- With two groups, each need needs two grades, and both come back for review.

**Record.**

F39 came from session 2, batch 3 (2026-11-24). Batch 5, question 2 (2026-11-25) asked whether the spec names one group or two, and where the grade sits; where the grade sits is MODEL-D032. Draft SG-MODL-01 (2026-11-25) listed the groups as items to write.

- **Refers to:** [MODEL-D031](../areas/MODEL.md#model-d031) Where a need names the users it serves; [MODEL-A001](../areas/MODEL.md#model-a001) Only the author uses spottor; [GROUP-001](../needs.md#group-001) The author; [GROUP-002](../needs.md#group-002) Open source users; [EV-001](../needs.md#ev-001) Briefing 1: needs, users, non-goals, systems

**Question.** Which groups of users does this spec name, for its needs to be graded against?

- **Option** `one`: One group for every user of spottor.
  - **Gains:** One grade per need, nothing to split, and a short list to review.
  - **Costs:** The author's certainty and the open source unknown merge into one grade, which is the problem F39 raised.
  - **Shape** (summary):

    ```text
    GROUP-001 "Anyone who uses spottor"
    ```

- **Option** `two`: Two groups: the author, who designs software with spottor, and anyone who uses it as an open source tool.
  - **Gains:** Each need can be sure for the author and unsure for others, and the low grades show where research is due.
  - **Costs:** Two links per need to grade and review, and the second group is broad and names no one to ask.
  - **Shape** (summary):

    ```text
    GROUP-001 "The author" · GROUP-002 "Open source users"
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The spec has two user groups: its author, who designs software with it, and anyone who uses it as an open source tool.

- **Chosen:** `two`. Because: The needs were written for the author, and open source users ask for other things.
- **Rejected:** `one`. Because: One grade on each need would then hide that the author is sure and others are not.
- **Taken on behalf of:** nikessel (very_high/very_likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with very-high confidence that nikessel agrees (F47).

</details>

### <a id="model-d024"></a>MODEL-D024 How a decision holds its options against its answer

> A decision holds its question and its options apart from its choice, and a question holds options of the same shape.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly

**Summary.**

A decision that someone reviews should first be read blind: the question and the options, then the answer. This decides how a decision stores the options it weighed against its choice, which sets whether spottor and other readers can show it blind.

**Overview.**

A decision held `chosen` (key, summary, reason) and `rejected` (for each key, a summary and a reason), and no question of its own. A question held options with a summary only. To show a decision blind, a reader had to rebuild the options from those two places and strip the reasons.

It touches what is shown first (VIEW-D007), `show --blind` (VIEW-R011), the viewer's review flow, the check that every option is chosen or rejected (MODEL-R027), and the question kind, which weighs options before any answer.

**Detail.**

**Scenario.** `spottor show AUTO-D015 --blind`, and the viewer's review page, print the question and the five options, then stop. Each must not reveal which option won.

**Hard cases.**
- Order: if the chosen option is stored first, printing in stored order gives it away.
- A question later answered by a decision: its options carry over only if the two share one shape.
- A reader that is not spottor, such as a script over the JSON (NEED-021), must know what to hide.

**The two layouts.**

```json
"chosen": {"key": "code", "summary": "…", "because": "…"},
"rejected": {"link": {"summary": "…", "because": "…"}}
```

```json
"question": "…", "options": {"code": {"summary": "…"}, "link": {"summary": "…"}},
"chosen": {"key": "code", "because": "…"}, "rejected": {"link": "…"}
```

**Record.**

The first batch on decision context, question 5 (2026-11-26), asked whether the item should keep the question and options apart from the answer, with two options: a block of its own for the background, question and options, or no change to the format, with the viewer hiding the choice and the ruling until asked. Before it, the viewer showed the answer first, with a banner pointing to the brief.

- **Refers to:** [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first; [VIEW-R011](../areas/VIEW.md#view-r011) A decision shown blind; [MODEL-R019](../areas/MODEL.md#model-r019) The choice apart from the options; [MODEL-R027](../areas/MODEL.md#model-r027) Every option chosen or rejected; [NEED-021](../needs.md#need-021) A spec is usable without the tool

**Question.** How does a decision hold the options it weighed, so that they can be read before its answer?

- **Option** `apart`: The question and every option sit in fields of their own; the choice and each rejection name an option by key, with its reason.
  - **Gains:** Any reader shows the blind part by printing two fields in order, and a question and a decision share one shape.
  - **Costs:** A format change for every decision, and each reason sits apart from the option it is about, joined only by its key.
  - **Shape** (summary):

    ```json
    "options": {"code": {…}, "link": {…}}, "chosen": {"key": "code", "because": "…"}, "rejected": {"link": "…"}
    ```

- **Option** `inline`: Each option's summary stays inside `chosen` or `rejected`, beside its reason; a reader hides the answer when showing it blind.
  - **Gains:** No format change, and each option reads together with its reason in one place.
  - **Costs:** Every reader must know which fields to strip and rebuild the list from two places, and a question keeps a shape of its own.
  - **Shape** (summary):

    ```json
    "chosen": {"key": "code", "summary": "…", "because": "…"}, "rejected": {"link": {"summary": "…", "because": "…"}}
    ```


- **Chosen:** `apart`. Because: The question and the options can then be shown before the answer, and a question and a decision share one shape.
- **Rejected:** `inline`. Because: The options could not be shown without the answer beside them.

### <a id="model-d025"></a>MODEL-D025 How the text of a context is divided

> A context is written in four levels, summary, overview, detail and record, each adding to the one before.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `context`

**Summary.**

A context can run from one line to several pages. This decides how its text is divided, which sets how much a reader must read to judge an item, and whether a reader who knows the item can be shown less.

**Overview.**

Readers differ in what they already know. One saw the item yesterday; another never has. How long ago a human last saw an item is recorded (REVIEW-D031), and the viewer and the agent choose how much to show (VIEW-D008).

Writers differ too. Every item is explained, whoever took part in it, and how much an item needs is the writer's judgment: a small item needs little.

It touches the bounds on length (MODEL-D037), where shapes sit (MODEL-D027), what `show` prints (VIEW-R012), the guide on writing context (GUIDE-D006), and every kind's format.

**Detail.**

**Scenario.** AUTO-D015, where the mode of code is recorded. A reader who saw it last week needs two sentences to recall it. A reader who never saw it needs the terms, the shared-code case, what git can and cannot say, and where the question came from.

**Hard cases.**
- A requirement whose statement says it all: any required structure must let it stop early.
- The line between parts is a judgment, so two writers cut the same text differently.
- A reader skimming 100 items wants the same first part from each.

**Comparable forms.** An architecture decision record has fixed sections: context, decision, consequences. Rust's RFCs ask for a summary, the motivation, a guide-level and a reference-level explanation, and the alternatives. A news story puts the most important facts first, so it can be cut from the end.

**Record.**

The first batch on decision context, question 2 (2026-11-26), asked what the context must hold, with three options: fixed sections (background, question, every option with its shape, a worked hard case, what it touches); free text with a minimum length; or a fixed core with more sections as risk and lock-in rise. nikessel answered that the amount is the agent's judgment and grows with the autonomy, "as a developer would explain an implementation to another developer". The first draft of the context design (commit f6c6373) proposed one `background` text with a bound per rung of 300 to 800 words.

- **Refers to:** [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [VIEW-D008](../areas/VIEW.md#view-d008) How deep a context is shown, and who picks; [MODEL-D037](../areas/MODEL.md#model-d037) What the bounds on the length of a context are set for; [MODEL-D027](../areas/MODEL.md#model-d027) At which level a shape is shown; [GUIDE-D006](../areas/GUIDE.md#guide-d006) Where the rules for writing context are given

**Question.** How is the text of a context split up, so that a reader can stop once they have enough?

- **Option** `free`: One text with no limit; the reader skims.
  - **Gains:** Nothing to learn and nothing to cut: the writer writes what the item needs.
  - **Costs:** A reader cannot tell what to skip, and nothing signals an item that does too much.
- **Option** `levels`: Four named levels, `summary`, `overview`, `detail` and `record`, each adding to the one before.
  - **Gains:** A reader stops at any level, the depth shown can follow how long since a human saw the item, and each level can be bounded.
  - **Costs:** The writer cuts every text into parts, where the lines are a judgment, and four fields join every kind.
  - **Shape** (summary):

    ```json
    "context": {"summary": "…", "overview": "…", "detail": "…", "record": "…"}
    ```

- **Option** `scaled`: A fixed core of background, question and options, with more sections required as risk and lock-in rise.
  - **Gains:** The effort follows what a mistake would cost, and a cheap item stays short.
  - **Costs:** A reader's need follows what they know, not the risk, and the rules per risk must be kept.
- **Option** `sections`: Fixed sections: the background, the question, every option with its shape, a worked hard case, and the items it touches.
  - **Gains:** Every context covers the same points in the same order, and a check can require each.
  - **Costs:** A small item fills sections it does not need, and no part is short enough to read first.
  - **Shape** (summary):

    ```json
    "context": {"background": "…", "hard_case": "…", "touches": ["…"]}
    ```

- **Option** `single`: One background text, with a bound on its length that grows with the rung of the item.
  - **Gains:** One field, written in one go, with more room where the agent decided more alone.
  - **Costs:** No place for a reader to stop, and how much is shown follows how the item was written, not what the reader knows.
  - **Shape** (summary):

    ```json
    "context": {"background": "…"}     [context] max_words = {autonomous = 800, …}
    ```


- **Chosen:** `levels`. Because: A reader can stop at any level, and the depth shown can follow how long ago a human last saw the item.
- **Rejected:** `free`. Because: The reader cannot tell what to skip, and nothing signals an item that does too much.
- **Rejected:** `scaled`. Because: What a reader needs follows what they already know of the item, not its risk.
- **Rejected:** `sections`. Because: Every item would hold the same sections, whether it needs them or not, and no part is short enough to read first.
- **Rejected:** `single`. Because: How much is shown would follow how the item was written, not what the reader knows.

### <a id="model-d027"></a>MODEL-D027 At which level a shape is shown

> An option holds shapes, each at a level its writer chooses, and a context holds its shapes as code blocks in its levels.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `code`, `context`

**Summary.**

A **shape** shows what an option or an item changes: the JSON, the TOML, the command or the code. This decides where shapes sit among the levels of detail, which sets whether a reader who stops early still sees what an option looks like.

**Overview.**

A shape is anything a markdown code block can hold: real or pseudo code, JSON, TOML, a command line. Diagrams may come later. Prose about a data structure is not enough to judge it.

An option of a decision has a summary, a gain and a cost. A context has levels from `summary` to `record` (MODEL-D025), and a reader may stop at any of them. A one-line shape can make a summary clear; a twenty-line one crowds it.

It touches `show --level` (VIEW-R012), the views, which print every level (VIEW-R013), the word count, which leaves code blocks out (MODEL-R022), and the viewer.

**Detail.**

**Scenario.** AUTO-D015's option `code`. One line shows the record:

```json
code.json: {"src/x.rs::f": {"hash": "…", "mode": "autonomous"}}
```

A longer shape shows how a requirement then names it. A reader at `summary` wants the first; a reader at `detail` wants both.

**Hard cases.**
- An option whose shape is the whole point, such as a file layout.
- A context, not an option: its shapes sit as code blocks inside the text of a level.
- An option that changes no data: it needs no shape.

**Comparable forms.** Rust's RFCs split the explanation into a guide-level part, with short examples, and a reference-level part, with the full detail.

**Record.**

The first draft of the context design (commit f6c6373, 2026-11-26) gave each option one optional `shape` text, and asked every option that changes data, a file or a command to show it. In round 1 (2026-11-26), nikessel said a shape includes code, "real or pseudo code; anything markdown can hold. Diagrams later", and the levels of detail were agreed in the same round.

- **Refers to:** [MODEL-D025](../areas/MODEL.md#model-d025) How the text of a context is divided; [VIEW-R012](../areas/VIEW.md#view-r012) Shown to a level; [VIEW-R013](../areas/VIEW.md#view-r013) Every level in the views; [MODEL-R022](../areas/MODEL.md#model-r022) What a level counts

**Question.** At which level of detail is a shape shown, for an option and in a context?

- **Option** `detail`: Shapes show from the `detail` level only; the levels above stay prose.
  - **Gains:** One rule, and the first levels stay short and quick to skim.
  - **Costs:** A reader who stops at the summary never sees the one line that makes an option clear.
- **Option** `levelled`: Each shape names its level, and an option may hold several; a context holds its shapes as code blocks in its levels.
  - **Gains:** A one-line shape sits at `summary` and a long one at `detail`, so each reader gets what helps at their depth.
  - **Costs:** One more field per shape, and the writer judges each placement.
  - **Shape** (summary):

    ```json
    "shapes": [{"level": "summary", "lang": "json", "text": "…"}, {"level": "detail", "lang": "rust", "text": "…"}]
    ```

- **Option** `single`: One shape for each option, always shown with it.
  - **Gains:** Simple to write and read: every option shows its shape at every depth.
  - **Costs:** A long shape crowds the list of options, and a short one cannot show everything.
  - **Shape** (summary):

    ```json
    "code": {"summary": "…", "shape": "code.json: {…}", "gain": "…", "cost": "…"}
    ```


- **Chosen:** `levelled`. Because: A short shape helps in the summary, and a long one belongs with the detail.
- **Rejected:** `detail`. Because: A one-line shape that would make the summary clear would be hidden.
- **Rejected:** `single`. Because: A long shape would crowd the options, and a short one cannot show everything.

### <a id="model-d028"></a>MODEL-D028 How a context points into a report

> A reference names an item with a pin, and may carry a sentence quoted from a report, which check holds to the report.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `pin`, `reference`

**Summary.**

A context should point to a report rather than repeat it, but a report can run to pages. This decides how a reference can point to the part that matters, and how spottor notices when the report no longer says it.

**Overview.**

A **reference** is an entry in a context's `refs` that names an item. A **pin** is the revision of that item when the context was written; when the item changes, the context is due for another look (REVIEW-D022). A report's revision is a hash of its whole markdown (MODEL-D019).

A pin says that the report changed, not whether the part the context relied on still holds. And a reader sent to a twenty-page report has to find the part themselves.

It touches the reports (EV-001 to EV-006), the due check, the views and the viewer, which show references, and the guide's rule to reference rather than repeat.

**Detail.**

**Scenario.** AUTO-D001 relies on one sentence of the research on time (EV-005): that nothing records keyboard or mouse input. Later the report gains a section on input tools, and the sentence goes.
- A copied sentence: `check` no longer finds it and says so.
- A heading: the selector still resolves, and nothing says the sentence went.
- The id alone: the pin changes, the context is due, and the reader rereads the whole report.

**Hard cases.**
- Line breaks and runs of spaces in the markdown differ from the copied text.
- Markdown marks such as `**` inside the sentence.
- A reference to an item that is not a report, which has no markdown to quote.

```json
{"item": "EV-005", "revision": "…", "quote": "Nothing records keyboard or mouse input, …"}
```

**Record.**

The first draft of the context design (commit f6c6373, 2026-11-26) held references as a list of ids, and asked writers to put a report's id in `refs` and say in one sentence what it shows, rather than copy it. Round 1 (2026-11-26) took up how a reference reaches into a report.

- **Refers to:** [REVIEW-D022](../areas/REVIEW.md#review-d022) What brings a context back for another look; [MODEL-D019](../areas/MODEL.md#model-d019) How the spec holds a report; [MODEL-R023](../areas/MODEL.md#model-r023) A reference to no item; [MODEL-R024](../areas/MODEL.md#model-r024) A lost quote; [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn

**Question.** How does a context point a reader to the part of a report that matters?

- **Option** `id`: A reference names the report and its pin, and nothing more.
  - **Gains:** Nothing to keep in step but the pin, which spottor sets by itself.
  - **Costs:** The reader has to read the whole report to find the part that matters.
  - **Shape** (summary):

    ```json
    {"item": "EV-005", "revision": "…"}
    ```

- **Option** `quote`: A reference may carry one sentence copied from the report, shown inline; `check` holds it to the report's text.
  - **Gains:** The reader sees the sentence that matters without opening the report, and `check` fails when the report no longer says it.
  - **Costs:** The copy must match the report's text and marks, and fixing it is extra work each time the report is reworded.
  - **Shape** (summary):

    ```json
    {"item": "EV-005", "revision": "…", "quote": "Nothing records keyboard or mouse input, …"}
    ```

- **Option** `section`: A reference may carry a selector into the report's markdown, such as a heading.
  - **Gains:** Nothing is copied, and the selector survives rewording within the section.
  - **Costs:** It points at a section, not at the sentence, so the reader opens the report; a renamed heading breaks it.
  - **Shape** (summary):

    ```json
    {"item": "EV-005", "revision": "…", "section": "## What the transcripts show"}
    ```


- **Chosen:** `quote`. Because: The reader sees the one sentence that matters, and check finds it when the report no longer says it.
- **Rejected:** `id`. Because: The reader has to read the whole report to find the part that matters.
- **Rejected:** `section`. Because: It points at a section, not at the sentence, and the reader has to open the report.

### <a id="model-d029"></a>MODEL-D029 What scale a grade uses

> A grade uses the words of the IPCC, with their definitions written down and explained in the guide.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grade`

**Summary.**

Some items state things about the world that the spec relies on, and those claims carry a **grade**: how sure the author is. This decides the words or numbers a grade is written in, which sets what an author can say about a weak claim and whether a reader can check what a grade means.

**Overview.**

toulmin 0.6.0 gave each assumption one of four likelihood words, from about as likely as not to virtually certain, with ranges of its own and no word below even odds; needs had no grade.

A scale can be a few words of the spec's own, a number, or a scale defined elsewhere. The IPCC, which grades findings in climate reports, defines its scales in writing, with guidance on how to apply them (EV-003):
- **Confidence:** very low to very high, judged from the evidence and how far the sources agree.
- **Likelihood:** ten words from exceptionally unlikely to virtually certain, each with a range of probability.

Which of those measures a claim carries is a question of its own (MODEL-D030). This one touches the guide, the converter from 0.6.0, and every check that compares grades.

**Detail.**

**Shapes.**

```json
"grade": {"confidence": "low"}                   // a scale defined by the IPCC
"likelihood": "about-as-likely-as-not"           // 0.6.0's four words
"grade": 0.4                                     // a number
```

**Hard cases.**
- *The author's need, for open-source users.* Little is known, but nobody believes users probably do not want it. A scale with no word below even odds cannot say so.
- *Two authors grading the same claim.* With written definitions they can check each other; with words of the spec's own, each reads them their way.
- *A number.* It reads as precise, though nobody measured it.

**Record.**

Session 2, batch 4, question 1 asked for one confidence scale for needs and assumptions, with four options: the four IPCC words of 0.6.0, one scale extended down, low/medium/high for needs, and a number. The agent put the scale extended down first. The briefing then gained the IPCC's two measures (EV-003), and the answer took the IPCC's scales with their definitions.

It was first ruled together with which measures a claim carries, as MODEL-D011, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [MODEL-D011](../areas/MODEL.md#model-d011) How a claim is graded (retired); [MODEL-D030](../areas/MODEL.md#model-d030) Which measures a graded claim carries

**Question.** What scale does a grade use?

- **Option** `ipcc`: The scales of the IPCC, confidence and likelihood, with their definitions written down and explained in the guide.
  - **Gains:** One source defines the words, so a reader can check a grade against the guidance, and the reasons for the scale rest on research.
  - **Costs:** More words to learn than the old four, and the definitions have to be kept in the guide.
- **Option** `number`: A number between 0 and 1 for how sure the author is of the claim.
  - **Gains:** Fine steps, easy to sort, compare and add up across items.
  - **Costs:** It claims a precision nobody measured, and two authors mean different things by the same number.
- **Option** `old-words`: The four likelihood words of 0.6.0, from about as likely as not to virtually certain, with their own ranges.
  - **Gains:** Known from 0.6.0, four words, and the converter keeps every grade as it is.
  - **Costs:** No word below even odds, no way to say the evidence is thin, and ranges that differ from the source's.
- **Option** `one-word`: One shared scale of single words for needs and assumptions, the likelihood words extended down to unlikely.
  - **Gains:** One scale learned once, and a need can be compared with the assumption it rests on.
  - **Costs:** A need held on one person's word is graded as a probability, so thin evidence reads as unlikely.
- **Option** `three-words`: Three words of the spec's own, low, medium and high, for how sure the spec is of a need.
  - **Gains:** Three words anyone reads at once, with nothing to look up.
  - **Costs:** No written definitions, so each author reads them their way; nothing for the likelihood an assumption states.

- **Chosen:** `ipcc`. Because: The reasons for the IPCC scale can rest on research, and a reader can check a grade against its definitions.
- **Rejected:** `number`. Because: A number claims more than any evidence gives, with no definitions to check it against.
- **Rejected:** `old-words`. Because: They had bands of their own and no measure of confidence.
- **Rejected:** `one-word`. Because: One word cannot say both how sure the evidence is and how likely the claim is.
- **Rejected:** `three-words`. Because: Words of the spec's own have no definitions a reader can check, and say nothing of likelihood.

### <a id="model-d030"></a>MODEL-D030 Which measures a graded claim carries

> A grade holds the two IPCC measures, confidence and likelihood, as types reused wherever something is graded.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `confidence`, `grade`, `measure`

**Summary.**

A claim can be weak in two ways: the evidence for it may be thin, or the thing it states may be unlikely. This decides which of the two measures a **grade** holds, for which kinds, and so whether a weak claim and an unlikely one can be told apart.

**Overview.**

A grade uses the scales of the IPCC (MODEL-D029), which keeps two separate measures (EV-003):
- **Confidence:** very low to very high, judged from the evidence and how far the sources agree. Not a probability.
- **Likelihood:** a probability that an outcome holds, in ten words from exceptionally unlikely to virtually certain, with overlapping ranges.

The case that sharpens it: a need held on the author's word alone, for users of an open-source tool. Little is known, but nobody believes users probably do not want it. As a likelihood it reads "unlikely"; as a confidence it reads "low": weakly evidenced.

It touches which items carry a grade (MODEL-D013), the line below which no likelihood is given (MODEL-D012), and when a fall in grade brings citing items back.

**Detail.**

**Shapes.**

```json
"grade": {"confidence": "low"}                              // confidence alone
"grade": {"confidence": "high", "likelihood": "likely"}     // both
```

**Hard cases.**
- *An assumption such as "agents run commands in parallel".* What it states is a probability; a confidence alone drops that.
- *A spike whose test had a bug.* Its report may have found the right thing, with little confidence in its method.
- *A need that also states a probability,* such as "most users run on Linux". A measure fixed by kind has nowhere to put it.
- *Comparing grades.* A need and an assumption it rests on can be compared only if they share the measure.

**Record.**

Session 2, batch 5, question 1 (2026-11-25) asked which measure a need carries: likelihood with four words, likelihood with all ten, confidence for needs and likelihood for assumptions, or confidence alone. The agent put first confidence for needs and likelihood for assumptions. The answer took both measures, for every graded kind.

It was first ruled together with what scale a grade uses, as MODEL-D011, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [EV-003](../needs.md#ev-003) Briefing 2: the item model; [MODEL-D011](../areas/MODEL.md#model-d011) How a claim is graded (retired); [MODEL-D012](../areas/MODEL.md#model-d012) At which confidence a likelihood may be given; [MODEL-D013](../areas/MODEL.md#model-d013) Which items and links carry a grade; [MODEL-D029](../areas/MODEL.md#model-d029) What scale a grade uses

**Question.** Which measures does a graded claim carry: confidence, likelihood, or both?

- **Option** `both`: Both measures, confidence and likelihood, as types reused wherever something is graded.
  - **Gains:** A weak claim and an unlikely one are told apart, for every kind, with one pair of types.
  - **Costs:** Two measures to set on each grade; the rules that tie them together have to be written too.
- **Option** `confidence-only`: Confidence for every graded claim, and no likelihood anywhere.
  - **Gains:** One measure, judged from evidence and agreement, with no probability to invent.
  - **Costs:** A claim whose content is a probability, as many assumptions are, cannot state it.
- **Option** `likelihood-only`: Likelihood alone, in all ten of the IPCC's words, for every graded claim.
  - **Gains:** One measure, with words down to exceptionally unlikely, so a doubtful claim can be stated.
  - **Costs:** Thin evidence has to be written as a probability, so a need nobody has asked about reads as unlikely.
- **Option** `split`: As the IPCC uses them: a need carries a confidence; an assumption carries a likelihood, and a confidence too where that is below high.
  - **Gains:** Each kind gets the measure that fits its claim, and a need on thin evidence reads as low, not unlikely.
  - **Costs:** Which measure applies depends on the kind, and a need or a report that also states a probability has nowhere to put it.

- **Chosen:** `both`. Because: Confidence and likelihood say different things, and a claim of any kind can need either.
- **Rejected:** `confidence-only`. Because: It leaves out the likelihood that an assumption states.
- **Rejected:** `likelihood-only`. Because: It cannot say that the evidence is thin, only that the claim is unlikely.
- **Rejected:** `split`. Because: A need, a report or an assumption can each need both measures. The agent put this option first.

### <a id="model-d031"></a>MODEL-D031 Where a need names the users it serves

> A user group is a kind, and each need serves one or more groups.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `kind`

**Summary.**

How sure a spec can be that users need something depends on who the users are (F39). This decides where the spec says who its users are: in each need, once for the whole spec, or as items of their own that needs link to.

**Overview.**

A **need** states what a user asks of the product. Its **grade** says how sure the spec is of it (MODEL-D029, MODEL-D030).

The problem: evidence for a need comes from users, not from the author's wish (F34). If the only user is the author, the author's word makes a need near certain. If the users are anyone in the open source community, one person's word makes it weak. A grade that does not say whose need it is says little.

Where a need's grade sits once the users are named is a question of its own (MODEL-D032).

It touches the kinds of item (MODEL-D001), since one option adds a kind; which groups this spec names (MODEL-D022); and the warning on a need that names no users (MODEL-R013).

**Detail.**

**Shapes.**

```json
"serves": ["GROUP-001", "GROUP-002"]                     // groups as items
"users": "Rust developers who keep a spec beside code"   // in the need's own text
```

**Hard cases.**
- The users are redefined, for example to include agents. Every grade judged against them is then judged against something else, and should come back for review.
- A need serves only one kind of user. Any scheme must let it say so.
- A spec with one author and no other users. Any scheme must stay cheap there.

**What 0.6.0 did.** Its own spec said who the users were in the rationale of its first need, and nowhere else.

**Record.**

nikessel raised F34 and F39 in session 2, batch 3 (2026-11-24): a need's grounds hold a confidence and a reason, and confidence only means something against a stated user base. Batch 4, question 3 (2026-11-25) asked where the user base is written, with four options: once for the whole spec, linked by revision from each need; groups of users as a kind; in each need's own text; or once for the spec, with a narrower group named in a need's reason.

It was first ruled together with where a need's grade sits, as MODEL-D015, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds; [MODEL-D015](../areas/MODEL.md#model-d015) Where a need's grade is judged against its users (retired); [MODEL-D022](../areas/MODEL.md#model-d022) Which groups of users this spec names; [MODEL-D032](../areas/MODEL.md#model-d032) Where the grade of a need is held; [MODEL-R013](../areas/MODEL.md#model-r013) Each need serves a group

**Question.** Where does the spec say who the users of a need are?

- **Option** `groups`: Each group of users is an item, and a need links to the groups it serves.
  - **Gains:** Each group is written once and pinned by revision, so redefining a group brings back what is judged against it.
  - **Costs:** A new kind with its own files, and links to set on every need.
- **Option** `in-need`: Each need says in its own text who its users are, beside its grade.
  - **Gains:** Nothing new to model or link: each need reads on its own, and can name exactly the users it means.
  - **Costs:** The users are written again in every need and free to differ; nothing notices when the users change.
- **Option** `narrower`: One statement of the users for the whole spec, and a need may name a narrower group in the reason for its grade.
  - **Gains:** One base to read and review, with room for the need that serves only some of the users.
  - **Costs:** The narrower group is free text that nothing links or checks.
- **Option** `one-base`: One statement of who the users are, for the whole spec; each need's grade links to it by revision.
  - **Gains:** One place to read and change, and a change to it brings every grade back for review. No new kind.
  - **Costs:** A need that matters to two kinds of user cannot say so, and the author's certainty and the open source unknown merge.

- **Chosen:** `groups`. Because: Each group is then written once, and a change to it brings back what rests on it.
- **Rejected:** `in-need`. Because: The users would be written again in every need, free to differ, and nothing would bring a grade back when they change.
- **Rejected:** `narrower`. Because: The group within a group would be free text in a reason, which nothing links or checks.
- **Rejected:** `one-base`. Because: It cannot tell one need's two groups apart.

### <a id="model-d032"></a>MODEL-D032 Where the grade of a need is held

> Each link from a need to a user group holds a grade.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grade`

**Summary.**

A need links to the groups of users it serves (MODEL-D031). This decides whether it holds one grade, or one for each group, and so whether a need can be sure for one group and unknown for another.

**Overview.**

A **grade** says how sure the spec is of a claim: a confidence, and a likelihood only at high confidence or above (MODEL-D030, MODEL-D012). A **user group** is an item that says who some of the users are, and a need links to each group it serves.

The same need can be near certain for the author, who asked for it, and unknown for everyone else, whom nobody asked. One grade per need has to pick one of the two.

It touches which groups this spec names (MODEL-D022), the grade on each link (MODEL-R006), and when a grade comes back for review, since no content can show a confidence wrong (F36).

**Detail.**

**Scenario.** NEED-031 asks that time on a spec is measured, not estimated. nikessel asked for it, so for the author it is near certain. Whether open source users want it is unknown: nobody has asked them, so the confidence is low and no likelihood can be given.

```json
"serves": {"GROUP-001": {"revision": "…", "grade": {"confidence": "high"}},
           "GROUP-002": {"revision": "…", "grade": {"confidence": "low"}}}
```

**Hard cases.**
- A need serves only one group. It then holds one grade either way.
- Sorting needs by how sure they are: with a grade per link, a sort has to pick a group or the lowest grade.

**Record.**

Batch 5, question 2 (2026-11-25) asked where the grade sits once two uses were named: on the need, judged against the widest group, or on each link from a need to a group.

It was first ruled together with where a need names its users, as MODEL-D015, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-031](../needs.md#need-031) Time is measured, not estimated; [MODEL-D015](../areas/MODEL.md#model-d015) Where a need's grade is judged against its users (retired); [MODEL-D022](../areas/MODEL.md#model-d022) Which groups of users this spec names; [MODEL-D031](../areas/MODEL.md#model-d031) Where a need names the users it serves; [MODEL-R006](../areas/MODEL.md#model-r006) A grade on each link from a need to a group

**Question.** Where does a need hold its grade, once it names the groups it serves?

- **Option** `link-grade`: Each link from a need to a group holds its own grade.
  - **Gains:** One need can be near certain for the author and unknown for everyone else, and each link pins the group's revision.
  - **Costs:** A grade to set and review for each pair of need and group; no single grade to sort needs by.
- **Option** `need-grade`: The need holds one grade, judged against the widest group it serves.
  - **Gains:** One grade per need, as easy to read and sort as a single number, while the links still say whom the need serves.
  - **Costs:** The high grade for the author is lost under the low one for everyone else, and with it the reason to name the author's group at all.

- **Chosen:** `link-grade`. Because: One need can be sure for one group and not for another, which one grade on the need is unable to hold.
- **Rejected:** `need-grade`. Because: It holds one grade where each group needs its own.

### <a id="model-d033"></a>MODEL-D033 How a finding is kept until it is done with

> A finding is kept until it is done with and then deleted, with git as the record.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `git`

**Summary.**

A **finding** is knowledge that comes up while working, before anyone knows whether it goes into the spec, gets researched, or is dropped. This decides where such a note lives and what becomes of it when it is done with, so that it leaves a record without the weight of a full item.

**Overview.**

F41 asked for a place for these notes: written down so a record exists, and removed without much fuss.

The kinds of item have one shared lifecycle, and retire into hidden files that keep them (MODEL-D003, MODEL-D004, MODEL-D005). A finding could be one more kind in that lifecycle, a file outside what `check` reads, or a note that is deleted when done with, with git's history as its record.

Whether a finding has an id is a question of its own (MODEL-D034).

It touches storage (one file for many notes, or one each), the lifecycle, and the guide.

**Detail.**

**Scenario.** In a session, "the ids of deleted notes" comes up as an aside. It is written down. A week later it has become a question with options, and the note is done with.

**Shapes.**

```markdown
<spec>/findings.md
- The ids of deleted notes: does a deleted note's id come back?
```

**Hard cases.**
- Most notes are dropped. A record of each in the retired files grows with every passing aside.
- A note that people cite for weeks. This project's list of old-tool notes is such a case.

**This project.** 0.6.0 has no such kind, so the notes were kept in a markdown file among the drafts outside the spec, numbered by hand (F1, F2, …).

**Record.**

nikessel raised F41 in session 2, batch 4 (2026-11-25), and pointed to the list of F-numbers as an example. Batch 5, question 5 (2026-11-25) asked how to keep them, with three options: a kind in the one lifecycle, retired when taken up or dropped; a plain markdown file that `check` does not read; or the kind, with all of them in one file.

It was first ruled together with whether a finding has an id, as MODEL-D020, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [MODEL-D003](../areas/MODEL.md#model-d003) Whether every kind shares a lifecycle; [MODEL-D004](../areas/MODEL.md#model-d004) Which items leave the main files; [MODEL-D020](../areas/MODEL.md#model-d020) How a finding is kept, and whether it has an id (retired); [MODEL-D034](../areas/MODEL.md#model-d034) Whether a finding has an id

**Question.** How does the spec keep a finding, from when it is written down until it is done with?

- **Option** `deleted`: Notes in one file of the spec, kept until done with and then deleted, with git as the record.
  - **Gains:** The lightest form: nothing to retire or keep in step, and git still holds every note that was ever written.
  - **Costs:** A note done with is gone from the spec, so finding it again means searching git's history.
- **Option** `file`: A plain markdown list in the drafts, numbered by hand; `check` does not read it.
  - **Gains:** Nothing to learn or build, and any editor will do.
  - **Costs:** Ids, links and states are all kept by hand, and nothing checks them.
- **Option** `retire`: A kind in the one lifecycle: written active, retired when taken up or dropped, then hidden.
  - **Gains:** Links to what a note became, and a record kept in the retired file.
  - **Costs:** A passing note carries the weight of an item, and retired notes pile up in the record.

- **Chosen:** `deleted`. Because: A finding is temporary by nature, and git keeps the record.
- **Rejected:** `file`. Because: Ids, links and states would all be kept by hand, with nothing to check them.
- **Rejected:** `retire`. Because: A finding is not part of the record as a need or a requirement is.

### <a id="model-d034"></a>MODEL-D034 Whether a finding has an id

> A finding has no id.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `id`

**Summary.**

A finding is a short-lived note, deleted when it is done with (MODEL-D033). This decides whether it carries an id, which sets whether a commit or a chat can name it, and what an old mention points at once it is gone.

**Overview.**

An item's id is never given out twice, since the next id follows the highest ever given (MODEL-R007).

The pull is two ways. A note is short-lived, and most are dropped. But people name things by id: a note that is mentioned in commits needs a name that keeps pointing at it.

Three answers: an id that never comes back, with a counter that outlives deleted notes; no id at all; or ids given out again, with git's history telling two notes of one id apart.

It touches ids and the counter behind them, and what a mention in a commit can point at.

**Detail.**

**Hard cases.**
- A note that people cite for weeks. This project's list of old-tool notes is such a case: by 2026-11-25 its F-numbers were named in 22 commit messages.
- A note with the highest id is deleted. Unless the highest id is recorded, the next note gets the same id.
- A note cited for long has become something else: a question or a decision, which has an id of its own.

**Record.**

Batch 6, question 5 (2026-11-25) asked what deleting a finding would mean for its id: never given out twice, no ids, or ids given out again.

It was first ruled together with how a finding is kept, as MODEL-D020, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [MODEL-D020](../areas/MODEL.md#model-d020) How a finding is kept, and whether it has an id (retired); [MODEL-D033](../areas/MODEL.md#model-d033) How a finding is kept until it is done with; [MODEL-R007](../areas/MODEL.md#model-r007) The next id is computed

**Question.** Does a finding have an id, and if it does, can a deleted finding's id be given again?

- **Option** `kept-id`: An id per finding; spottor records the highest id given, so an id never comes back.
  - **Gains:** An id to cite in commits and chat that never points at the wrong note.
  - **Costs:** Ids and a counter for notes meant to be brief, and every deleted note still uses up a number.
- **Option** `no-id`: Sentences with no id, named for the moment by a number shown beside them.
  - **Gains:** Nothing to number or keep in step, and no counter that outlives the notes.
  - **Costs:** Nothing stable to cite: a mention in a commit cannot point at one.
- **Option** `reused-id`: An id per finding; ids are given out again, and git history tells the two apart.
  - **Gains:** Short ids and no counter to keep.
  - **Costs:** An old mention may name a different note than the one it meant.

- **Chosen:** `no-id`. Because: A finding is temporary by nature, and one that is cited over weeks has become a question or a decision.
- **Rejected:** `kept-id`. Because: Ids that never repeat are for what is kept for good, and a note is not kept.
- **Rejected:** `reused-id`. Because: An old mention would point at whichever note holds its id later.

### <a id="model-d035"></a>MODEL-D035 Which items carry a context

> Every item holds a context.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `context`

**Summary.**

Every item needs an explanation of what it is, why it exists and what was weighed, for a reader who was not there. This decides which items carry that explanation, the **context**: every kind, decisions only, or only what was taken without a human.

**Overview.**

The spec held two thin fields for this: a `rationale` list on each kind, and a `context` list on a decision, often one line naming the session and the draft. The fuller account, 33 blind briefs of 150 to 400 words each, lived in drafts outside the spec. 67 of the 117 decisions were taken by the agent for nikessel overnight, and requirements, needs and reports were written the same way.

Where the context is kept is a question of its own (MODEL-D036).

It touches NEED-001 (a developer can explain and defend the product), how a person's review is recorded (REVIEW-D019), what is shown first (VIEW-D007), who may write context (AUTO-D016), and every kind's file.

**Detail.**

**Scenarios.**
- A requirement written by the agent overnight. Months later a reader asks why it says what it says, and which decision it serves.
- A decision nikessel ruled in a session. The reasons were spoken, then forgotten; when the decision proves wrong, nobody can tell how.

**Hard cases.**
- An item reviewed by a human: does its account stay, or may it be cut back?
- A small item, such as a term or a plain need: an account in full is padding.

**Comparable tools.** An architecture decision record (Nygard's form) keeps the context, the decision and its consequences together, for decisions only. sphinx-needs and Doorstop let any item hold free text beside its fields.

**Record.**

On 2026-11-26 nikessel read the blind brief RV-AUTO-D009 and found the spec itself too thin to review: "If something has been decided without a human, then we should enforce that a lot of context is added in order to bring the human up to speed when reviewing that decision ... we should figure out a way to put that into the spec itself."

The first batch on decision context (2026-11-26) asked, among others, what counts as decided without a human (question 1) and what the context must hold (question 2). The answer to question 2 asked for context on decisions made with the human too.

It was first ruled together with where the context is kept, as MODEL-D023, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it; [REVIEW-D019](../areas/REVIEW.md#review-d019) How a person's review of an item is held (retired); [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first; [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context; [MODEL-D023](../areas/MODEL.md#model-d023) Which items carry an account of why, and where it is kept (retired); [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept

**Question.** Which items hold an account of what they are and why?

- **Option** `decisions`: A context on decisions only, where options are weighed and chosen.
  - **Gains:** The account sits where choices are made, and the other kinds stay lean and keep their format.
  - **Costs:** A requirement, a need or a report written by the agent alone has no account of why it says what it says.
- **Option** `every`: A context on every kind of item: needs, requirements, decisions, questions, reports and the rest.
  - **Gains:** Every item is explained, whoever wrote it and however it was taken.
  - **Costs:** Every kind's file grows, and every kind needs its own rules for what its context holds.
- **Option** `unattended`: A context only on items taken without a human, kept until a person has reviewed them.
  - **Gains:** The effort goes where no human knows the item, and items a human decided stay short.
  - **Costs:** An item decided with a human keeps no account, so if it proves wrong, nobody can trace how.

- **Chosen:** `every`. Because: Every kind is read later by a developer who was not there.
- **Rejected:** `decisions`. Because: Requirements, needs and the other kinds are also written without the human, and need the same account.
- **Rejected:** `unattended`. Because: An item decided with a human needs its account too, so that it is clear later how a wrong choice came about.

### <a id="model-d036"></a>MODEL-D036 Where the context of an item is kept

> The context of an item is kept in its file, outside its meaning, in levels with references and reviews.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `context`, `reference`, `review`

**Summary.**

Every item carries a **context** (MODEL-D035). This decides where it is kept, which sets whether it is read, checked and kept current along with the item, and whether editing it brings back the items that cite it.

**Overview.**

A **revision** is a hash of what an item means. Items that cite it pin the revision, and a change to it brings them back for review. Whatever holds the explanation must decide whether editing it counts as such a change.

The fuller account of this spec's decisions, 33 blind briefs, lived in drafts outside the spec, where `check` did not see them and they went stale unnoticed.

It touches every kind's file and format, what `check` reads, what brings a context back for another look (REVIEW-D022), and the levels a context is written in (MODEL-D025).

**Detail.**

**Hard cases.**
- An explanation that is part of the revision: fixing a typo in it brings back every item that cites the item.
- An explanation in a file of its own: renames, moves and retirement must carry it, and `check` must learn to read it.
- A brief kept in the drafts. The decision is reworded; the brief still argues the old wording.

**Shape**, in the item's own file:

```json
"context": {"summary": "…", "overview": "…", "refs": [{"item": "NEED-003", "revision": "…"}]}
```

**Record.**

The first draft of the context design (`docs/drafts/context-writing.md`, commit f6c6373, 2026-11-26) set out where the context lives, with three options: in the core of every kind; in decisions only; or a markdown file next to each item. Question 6 of the first batch on decision context (the same day) asked what becomes of the 33 briefs: moved into the items, kept as drafts the items link to, or split.

It was first ruled together with which items carry a context, as MODEL-D023, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [MODEL-D023](../areas/MODEL.md#model-d023) Which items carry an account of why, and where it is kept (retired); [MODEL-D025](../areas/MODEL.md#model-d025) How the text of a context is divided; [MODEL-D035](../areas/MODEL.md#model-d035) Which items carry a context; [REVIEW-D022](../areas/REVIEW.md#review-d022) What brings a context back for another look

**Question.** Where is the context of an item kept, and does a change to it count as a change to the item?

- **Option** `beside`: A markdown file next to each item, holding its account.
  - **Gains:** Free form, easy to read and edit in any editor, and the item's JSON stays small.
  - **Costs:** A second file per item to move, rename and retire with it, which `check` does not read unless taught to.
- **Option** `core`: In the item's own file, in the core every kind shares, outside the fields hashed into the revision.
  - **Gains:** `check` reads it with the item, it moves and retires with it, and editing it brings nothing back for review.
  - **Costs:** Every file grows, every kind's format changes at once, and a wrong explanation brings no citer back.
- **Option** `drafts`: Briefs in the drafts outside the spec, which the items link to.
  - **Gains:** Nothing in the spec's format changes, and a brief can be as long as it needs.
  - **Costs:** `check` does not see the briefs, so they go stale unnoticed, and a link can point at a brief that moved.

- **Chosen:** `core`. Because: It is read and checked with the item, and a change to it changes no revision.
- **Rejected:** `beside`. Because: Check would not read it, so it would go stale unseen, as the briefs outside the spec did.
- **Rejected:** `drafts`. Because: Briefs outside the spec went stale unnoticed, since `check` did not see them.

### <a id="model-d037"></a>MODEL-D037 What the bounds on the length of a context are set for

> The configuration bounds the words each level adds for each kind, with no minimum by default.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `kind`

**Summary.**

A context grows if nothing stops it, and a long one is a sign that its item does too much. This decides what the configured bounds on its words attach to: each level, each kind of item, the rung, the risk, or one number.

**Overview.**

A **rung** says how much the agent decided in a write, from `facts_only` to `autonomous`. A context is written in levels (MODEL-D025), each adding to the one before, and words are counted without code blocks (MODEL-R022). A bound gives a warning, not a refusal (MODEL-R021).

Kinds differ: a decision weighs up to five options and tells their history; a requirement states one thing. Items differ in how they were written, but every item is written in full, whoever took part.

The default numbers for kinds other than decisions and questions are a question of their own (MODEL-D038).

It touches the `[context]` section of the configuration and the example configuration that lists every default (STORE-D011).

**Detail.**

**Scenario.** A requirement whose summary runs to 90 words. Under a bound per kind it warns at 30; under one bound for every kind it passes at 60, and nobody sees that it does too much.

**Hard cases.**
- A minimum makes small items pad their text; a default of none leaves it to the writer.
- The numbers have to be set before there is content to tune them on.
- A bound per rung gives an item decided with a human less room, though it is explained as fully.

```toml
[context]                      # words each level adds
summary = { max = 60 }
[context.kinds.requirement]
summary = { max = 30, min = 5 }
```

**Record.**

The first batch on decision context, question 3 (2026-11-26), asked how spottor knows there is enough context, with four options: required parts, an error when missing; required parts with a minimum of words, a warning below it; both scaled by risk and lock-in; or no check, with thin decisions listed first in review. On question 4 nikessel added: "Context must not grow without bound: a configured upper limit on its length." The first draft of the context design (commit f6c6373) proposed `[context] max_words` per rung, with three options: an upper bound per rung only, a minimum and a maximum, or one fixed limit.

It was first ruled together with the default bounds of the other kinds, as MODEL-D026, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [MODEL-D025](../areas/MODEL.md#model-d025) How the text of a context is divided; [MODEL-D026](../areas/MODEL.md#model-d026) How the length of a context is bounded (retired); [MODEL-D038](../areas/MODEL.md#model-d038) What bounds the other kinds take by default; [MODEL-R021](../areas/MODEL.md#model-r021) The length of a level; [MODEL-R022](../areas/MODEL.md#model-r022) What a level counts; [STORE-D011](../areas/STORE.md#store-d011) Where a user reads the default of every option

**Question.** What are the configured bounds on the words of a context set for: each level, each kind, the rung, the risk, or the whole?

- **Option** `fixed`: One maximum of words for the whole context of any item.
  - **Gains:** One number to learn and set, the same everywhere.
  - **Costs:** No level signals on its own, and the one number fits neither a short requirement nor a long decision.
- **Option** `level`: Bounds for each level, the same for every kind.
  - **Gains:** Four numbers, easy to learn and to set.
  - **Costs:** A requirement gets the room meant for a decision, so the bound misses a requirement that does too much.
- **Option** `level-kind`: A minimum and a maximum of words for each level and each kind, with built-in maximums and no minimum unless set.
  - **Gains:** A requirement warns at a fraction of a decision's length, each level signals on its own, and a project sets its own numbers.
  - **Costs:** Up to 80 numbers to set, defaults chosen before content existed, and one table per kind to learn.
- **Option** `risk`: Bounds and required parts that grow with the item's risk and lock-in, raised to errors at the top.
  - **Gains:** More care is asked where a mistake costs more, and a cheap item is left alone.
  - **Costs:** What a reader needs follows what they know, not the risk, and each check's level comes to depend on two fields.
- **Option** `rung`: One bound on the whole context for each rung: more words where the agent decided more alone.
  - **Gains:** The most explaining where there was the least oversight, in four numbers.
  - **Costs:** Length follows how the item was written, so an item decided with a human gets less room though it is explained in full.

- **Chosen:** `level-kind`. Because: A requirement needs less than a decision, and a project can set the bounds it wants.
- **Rejected:** `fixed`. Because: One number fits neither a short requirement nor a decision that weighs five options.
- **Rejected:** `level`. Because: A requirement would get room it does not need, so the bound would not signal one that does too much.
- **Rejected:** `risk`. Because: What a reader needs follows what they know of the item, not its risk. The level of each check is set in one place already.
- **Rejected:** `rung`. Because: The length would follow how the item was written, while every item is written in full.

### <a id="model-d038"></a>MODEL-D038 What bounds the other kinds take by default

> A kind other than a decision or a question takes half of each default maximum of a decision.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `kind`

**Summary.**

The bounds on a context are set for each level and each kind (MODEL-D037), and the built-in numbers are written for decisions and questions. This decides what every other kind gets when its own table sets none: needs, requirements, reports, terms and the rest.

**Overview.**

A decision's context may add up to 60, 200, 400 and 600 words at its four levels. A decision weighs up to five options and tells their history; a requirement states one thing, and a need or a non-goal states one claim.

A bound gives a warning, not a refusal (MODEL-R021), and a project can set any kind's numbers in its configuration. The default decides what a project that sets nothing is warned about.

It touches the example configuration that lists every default (STORE-D011) and the guide on writing context.

**Detail.**

**Shapes.**

```toml
[context.kinds.requirement]    # what "half" gives every other kind
summary = { max = 30 }
overview = { max = 100 }
detail = { max = 200 }
record = { max = 300 }
```

**Hard cases.**
- A need or a non-goal that grew from a long discussion may hit the limit, though it does one thing.
- A requirement given a decision's room passes at 60 words, and nobody sees that it does too much.
- Numbers per kind have to be set before any content exists to tune them on.

**Record.**

Round 3 of the context design (2026-11-26, `docs/drafts/context-writing.md`, question 3) asked the default maximums for kinds other than decisions and questions, with three options: half for every other kind (30, 100, 200, 300); half for requirements only, the decision's full numbers for every other kind; or set per kind. nikessel agreed to the first.

It was first ruled together with what the bounds attach to, as MODEL-D026, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [MODEL-D026](../areas/MODEL.md#model-d026) How the length of a context is bounded (retired); [MODEL-D037](../areas/MODEL.md#model-d037) What the bounds on the length of a context are set for; [MODEL-R021](../areas/MODEL.md#model-r021) The length of a level; [STORE-D011](../areas/STORE.md#store-d011) Where a user reads the default of every option

**Question.** What are the default bounds on the words of kinds other than decisions and questions?

- **Option** `half`: Half for every other kind: 30, 100, 200 and 300 words.
  - **Gains:** One rule for every other kind, and a requirement that does too much warns early.
  - **Costs:** A need or non-goal that grew from a long discussion may hit the limit.
- **Option** `per-kind`: Numbers set per kind, from what each kind is expected to hold.
  - **Gains:** Each kind gets the room that fits it from the start.
  - **Costs:** Eight sets of numbers to tune before any content exists to tune them on.
- **Option** `requirements-half`: Half for requirements only; every other kind gets the decision's full numbers.
  - **Gains:** A need, a report or a term never hits a limit meant for a requirement.
  - **Costs:** The limit stops signalling a need or a report that does too much.

- **Chosen:** `half`. Because: One rule covers every other kind, and a project can set other numbers in its configuration.
- **Rejected:** `per-kind`. Because: Eight sets of numbers would be set before any content showed what fits.
- **Rejected:** `requirements-half`. Because: The limit would no longer signal the other kinds when they do too much.

### <a id="model-d039"></a>MODEL-D039 Requirements of the whole spec

> Every requirement belongs to an area, a requirement about the whole product included.

- **Status:** active since 2026-12-02
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Answers:** [MODEL-Q001](../areas/MODEL.md#model-q001) Requirements of the whole spec (retired)

**Summary.**

Every requirement belongs to an area, and its id carries the area's code. Some requirements concern the whole tool rather than one part, such as how fast it runs. The question is whether such a requirement may belong to the spec itself, outside every area.

**Overview.**

An **area** is a part of the spec with its own words, its risk and autonomy setup, and the list of areas it may depend on. A requirement's area decides which items it may cite (MODEL-R005), which words its statement may use, and which ceiling its writes meet.

Every requirement has an id of the form `AREA-R001`, and `new requirement` refuses an area that does not exist (MODEL-R004). Spec-wide ids exist only for needs, non-goals, dimensions, user groups and reports. MODEL-D016 lets decisions and questions be either.

**Detail.**

**Scenario.** VIEW-R009 says a warm check of a repository of ten thousand files finishes within one second. It refines NEED-026, about speed on a very large repository. Speed is a property of the whole tool: loading (STORE), anchors (ANCHOR), the language checks (LANG). It sits in VIEW. Under `area-only` it stays there, or moves to an area made for cross-cutting goals; under `spec-wide` it becomes `REQ-001`; under `shared-area` it moves to an area every other area may depend on.

**Hard cases.**
- *Words.* A spec-wide requirement can use only the spec's own terms, not an area's.
- *Ceiling and risk.* An area sets them; a spec-wide requirement takes the spec's.
- *Citations.* A spec-wide item may be cited from anywhere; a requirement that many areas rest on then bypasses the dependency lists.
- *Code.* Anchors and the `built` event are per area; a spec-wide requirement needs a rule for when it counts as built.

**Record.**

Session 2, batch 3, question 2 (2026-11-24) asked what an area holds. nikessel's framing: anything specific belongs to an area, anything vague or open-ended may sit in an area or at the spec level, and requirements always belong to an area (MODEL-D016). At the check-in after batch 8 (2026-11-25), nikessel added that they were not highly confident spec-wide requirements should be ruled out, and raised MODEL-Q001.

nikessel answered it in batch 3 of the queue (2026-12-02), after reading the agent's case for `area-only`: some requirements will repeat across areas, and in practice few. The answer keeps the rule of MODEL-D016.

- **Refers to:** [MODEL-Q001](../areas/MODEL.md#model-q001) Requirements of the whole spec (retired); [MODEL-D016](../areas/MODEL.md#model-d016) Which kinds of item sit in an area, and which in the whole spec; [MODEL-D017](../areas/MODEL.md#model-d017) How a spec gets its first area; [MODEL-R004](../areas/MODEL.md#model-r004) No requirement before an area; [MODEL-R005](../areas/MODEL.md#model-r005) Citations follow the area dependencies; [VIEW-R009](../areas/VIEW.md#view-r009) One second on a repository of ten thousand files

**Question.** Can a requirement belong to the whole spec, outside every area?

- **Option** `area-only`: Every requirement belongs to an area. A requirement about the whole tool goes to the area that does most of the work, or to an area made for such goals.
  - **Gains:** One id form and one set of rules for words, ceilings and citations; nothing to change.
  - **Costs:** A requirement about the whole tool sits in one part, or in an area that exists only to hold it, which has no words or code of its own.
  - **Shape** (summary):

    ```text
    VIEW-R009   (stays in VIEW)
    ```

- **Option** `shared-area`: Every requirement stays in an area, and an area may be marked shared: every other area may depend on it without listing it.
  - **Gains:** Requirements about the whole tool have a home with one id form, and no dependency list grows to name it.
  - **Costs:** A new setting on areas and a rule in the citation check; the shared area still needs a code, words and a ceiling.
  - **Shape** (summary):

    ```json
    areas/CORE/area.json: {"name": "Core", "shared": true, ...}
    ```

- **Option** `spec-wide`: A requirement may belong to the spec: it has an id with no area code, uses the spec's words and setup, and may be cited from any area.
  - **Gains:** A requirement about the whole tool says so in its id and sits with the needs it refines.
  - **Costs:** A second id form, rules for its words, ceiling and built state, and a path around the area dependency lists.
  - **Shape** (summary):

    ```text
    spottor new requirement --spec-wide ...   ->   REQ-001
    ```


- **Chosen:** `area-only`. Because: One id form and one set of rules hold for every requirement, and the few requirements that repeat across areas cost little.
- **Rejected:** `shared-area`. Because: It adds a setting and a rule to the citation check that few requirements would use.
- **Rejected:** `spec-wide`. Because: A second id form is hard to take back once items cite it.

### <a id="model-d040"></a>MODEL-D040 Whether an area has a lifecycle

> An area groups items and is not an item, so it has no state in the lifecycle.

- **Status:** active since 2026-12-02
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `lifecycle`
- **Answers:** [MODEL-Q002](../areas/MODEL.md#model-q002) Whether an area has a lifecycle (retired)

**Summary.**

MODEL-D001 counted the area among the kinds of item, and MODEL-R010 holds every item in one state of the lifecycle. An area has no state: `area.json` holds no status. Either the decision is reworded or areas get a lifecycle.

**Overview.**

An **area** splits a spec into parts (MODEL, LANG, VIEW, ...). Its file `areas/CODE/area.json` holds its name, purpose, the areas it may depend on, risk, autonomy setup, dimension checklist, deferrals and write records. The **lifecycle** is the set of states every item goes through: proposed, active, later, and retired with a cause (MODEL-D003).

The `Area` type has no lifecycle field, and the ten item kinds in the code do not include it. An area is made with `new area`, is in force at once, and is never retired. "Not yet" for an area is a deferral of one act (decide, build, review or refine). `spottor status` refuses an area code, since it is not an item id.

**Detail.**

**Scenario, an area that goes.** Suppose spottor drops its views, so VIEW goes. Each of its items retires with a cause. `areas/VIEW/area.json` stays, with nothing saying the area is done; other areas may still list it in `may_depend_on`; the event `VIEW:built`, which fires once every active requirement of the area is built, never fires, because none is left.

**Scenario, an area that comes.** An agent runs `spottor new area`. An item it made would stay proposed until a human accepts it; an area is in force at once.

**Effort.**
- *container:* reword MODEL-D001 to eleven kinds plus areas; no code.
- *lifecycle:* a `status` on `Area`, the converter, `status` extended to areas, and checks that tie an area's state to its items' (an active requirement in a retired area). The `later` state overlaps area deferrals.
- *derived:* a function over the items, read by views and the `built` event; MODEL-D001 still reworded.

**Record.**

In session 2, batch 1, question 1 (2026-11-24), one option said areas group items and are not items; nikessel's answers listed the kinds without areas. In batch 3, question 2 nikessel ruled that areas stay, to split a complex spec and give each part its own words (F38). The written ruling of MODEL-D001 counted the area among twelve kinds. The fidelity review after the build (finding 25) found the mismatch and left it open as RV-FMT-03, later MODEL-Q002.

nikessel answered it in batch 3 of the queue (2026-12-02), after reading the agent's case for `container`. MODEL-D001's ruling was reworded to eleven kinds the same day.

- **Refers to:** [MODEL-Q002](../areas/MODEL.md#model-q002) Whether an area has a lifecycle (retired); [MODEL-D001](../areas/MODEL.md#model-d001) Which kinds of item a spec holds; [MODEL-R010](../areas/MODEL.md#model-r010) One lifecycle; [MODEL-D003](../areas/MODEL.md#model-d003) Whether every kind shares a lifecycle

**Question.** Is an area an item that goes through the lifecycle, or a group whose items do?

- **Option** `container`: An area is a container, not an item: MODEL-D001 is reworded to the kinds of item plus areas that group them, and MODEL-R010 then covers every item.
  - **Gains:** No format or code change, and an area stays a way to split the spec and hold its words, not a claim to review.
  - **Costs:** A costly ruling is reworded; an area an agent makes has no proposed state; an emptied area stays until someone removes it.
  - **Shape** (summary):

    ```text
    MODEL-D001: "... and dimension; an area groups items and is not one."
    ```

- **Option** `derived`: No field: spottor shows an area as retired when every item in it is retired, and as proposed while every item is proposed.
  - **Gains:** No format change, and the state shown can never disagree with the items.
  - **Costs:** An empty new area has no state; an area cannot be retired on purpose while one item lives; MODEL-D001 still needs rewording.
  - **Shape** (summary):

    ```text
    VIEW: retired (all 14 items retired)
    ```

- **Option** `lifecycle`: Areas share the lifecycle: `area.json` gains a `status`, moved by `spottor status`, and a retired area needs all its items retired.
  - **Gains:** MODEL-D001 and MODEL-R010 hold as written; a human accepts the areas an agent proposes; views can hide retired areas.
  - **Costs:** A format change to every `area.json`, rules tying an area's state to its items', and a later state that overlaps area deferrals.
  - **Shape** (summary):

    ```json
    areas/VIEW/area.json: {"name": "Views", "status": {"retired": {"cause": "deleted"}}, ...}
    ```


- **Chosen:** `container`. Because: An area stays a way to split the spec and own its words, with no format change.
- **Rejected:** `derived`. Because: A state read from the items says nothing of a new area, or of one with no items left.
- **Rejected:** `lifecycle`. Because: It changes every area file and adds rules that tie an area's state to its items.

## Questions

### <a id="model-q003"></a>MODEL-Q003 How spottor guards values that no requirement names

> Should a value with no meaning keep its file from being read, be reported by a check, or be read as it is?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

Some values in a spec's files load although they mean nothing valid, and no requirement mentions them: a decision whose chosen option is also rejected, an empty unknown mode, a term name of any shape. The question is a policy: whether spottor guards such values, and how.

**Overview.**

When spottor loads a spec, each JSON file is read into typed values. A file of the wrong shape does not load (S001, an error that cannot be lowered), and the rest of the spec still loads. After loading, model checks report problems between items, each under its own code. MODEL-D002 gives each kind its own type so the code cannot build a wrong state.

Values that load as written:
- an **option key** is any text (`"Twelve Kinds!"`), and a decision's chosen key may also be a rejected key; `spottor new decision --chosen X --rejected "X::...::..."` writes such a file;
- an unknown mode with an empty reason, `{"unknown": ""}`, though the command line refuses `--mode unknown:`;
- term names and reason keys, of any shape;
- a period in the activity log renewed before it starts.

**Suggested:** check. The file keeps loading, each message names the value, and existing codes can carry some rules.

**Why you:** it sets how far spottor guards what no requirement asks for, which decides what the spec promises.

**Detail.**

**Scenario.** A merge leaves MODEL-D001 with the chosen key `twelve` and a rejected option also keyed `twelve`. The page shows one option as both. Citing requirements pin its revision and see nothing wrong; `spottor check` passes.

**What exists.** Some rules already follow the load pattern: a likelihood below high confidence (M003), a later parent without a reason (M005) and an ungraded group link (M008) are each reported by a scan of the raw file under their own code, and the file is not loaded. The context check (M015, a warning) reports a chosen key missing from the options and a rejected key missing from them, but not a key both chosen and rejected.

**Effects.**
- A file that does not load drops all its content until fixed, so its citers show broken links (M001). One bad line makes the whole activity log unreadable.
- A check keeps the item loaded; readers of the value must cope with the bad state.
- Active time counts a period that ends before it starts as zero, so the totals are not thrown off by it.

**Record.**

The invalid-states review after the build (findings 12 and 13, 2026-11-25) found these values and left them open as RV-FMT-07 (`docs/drafts/review/05-format.md`), since the review held itself to fixes that prove a requirement. Checked against the code on 2026-11-26: every case still loads as written. The brief's check M011 no longer exists; M015 holds its part. 0.6.0 read names such as terms and reasons through types that refuse a bad value on load.

- **Refers to:** [MODEL-D002](../areas/MODEL.md#model-d002) How the code represents each kind of item and link

- **Option** `as-written`: Load them as written: commands check what they take, as `--mode unknown:` is refused, and hand edits and merges are trusted.
  - **Gains:** No new codes or requirements for cases nobody has met, and the spec stays the list of what spottor promises.
  - **Costs:** A key both chosen and rejected, an empty unknown reason or a malformed key passes `check`, with no guard after a merge.
  - **Shape** (summary):

    ```json
    "mode": {"unknown": ""}     // loads, and no check reports it
    ```

- **Option** `check`: Checks after load: each rule is reported under a code of its own, or under an existing one such as M015 for a key both chosen and rejected, with a requirement for each.
  - **Gains:** The file keeps loading, the message names the exact value, and a team can lower a rule it does not care about.
  - **Costs:** A few new codes and requirements; the types still allow the bad state, so every reader must handle it.
  - **Shape** (summary):

    ```text
    warning[M015]: MODEL-D001 holds option `twelve` as chosen and as rejected
    ```

- **Option** `load`: Shape rules at load: option keys, term names and reason keys get types that refuse a bad value, an unknown mode needs a reason, chosen may not be rejected, a period may not start after its renewal.
  - **Gains:** The types hold each rule everywhere, as MODEL-D002 intends; no reader of these values has to cope with a bad one.
  - **Costs:** One bad key drops a whole item until fixed, so its citers show broken links; one bad line drops the activity log.
  - **Shape** (summary):

    ```rust
    struct OptionKey(String);   // deserialised only as lower-case words joined by `-`
    ```


- **Answer:** open

### <a id="model-q004"></a>MODEL-Q004 Where the link between a decision and the question it answers is held

> Where is the link between a decision and the question it answers held?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A decision that answers a question is linked to it from both sides: the decision holds `answers`, the question holds `answer`, and a check (M014) reports a hand edit that leaves one side. No requirement states this, and it departs from the rule that a link lives in the citing item (MODEL-D009).

**Overview.**

MODEL-D009 holds each link in the file of the item that cites, with the reverse worked out on load. The answer link is the exception: spottor writes it into both files, and `link` and `unlink` write both or neither. The check M014 (an error) reports a decision whose `answers` the question does not hold back, or the reverse.

Why both sides: a question can retire as `answered` only while it holds an answer, and the `answered` event fires on that. A question may also be answered by text alone, with no decision.

The double record was added on 2026-11-25 after the types review found that `new decision --answers` wrote only the decision's side, so the question could not retire as answered and the event never fired.

**Suggested:** decision. It keeps to MODEL-D009 and to the precedent of AUTO-D015, where copies kept equal by a check were turned down; this spec holds no answer link to migrate.

**Why you:** both ways touch your own ruling: keeping both sides is an exception to MODEL-D009, and holding one is a format change.

**Detail.**

**Shapes.**

```json
// decisions/029.json
"answers": "MODEL-Q001"
// questions/001.json
"answer": {"decision": "MODEL-D029"}       // or {"text": "..."} with no decision
```

**What reads which side.** `status Q retired --cause answered` needs the question's `answer`. The review point that waits on a question being answered reads it too. The question's `answer` is part of its meaning, so a change brings its citers back; the decision's `answers` is not pinned and not part of its meaning.

**Hard cases.**
- *A hand edit or a merge* sets one side. Under `both`, M014 reports it; under one side, nothing can disagree.
- *An answer by text.* Only the question can hold it, under every option.
- *Reading the reverse.* With one side stored, the other is worked out on load, as for every other link.

**In this spec.** No decision holds `answers` and no question holds `answer`; the eight questions are all open.

**Record.**

Added in code on 2026-11-25 (commit e9948ed), from the types review, with tests for the command and for the check, and documented in `docs/format.md`. The review pass listed it in `least-confident.md` under behaviour no requirement states. In session 2, batch 2, question 3, storing a link at both ends was weighed for links in general. Checked against the code on 2026-11-26: it still holds.

- **Refers to:** [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link; [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [MODEL-R009](../areas/MODEL.md#model-r009) No broken link

- **Option** `both`: Both sides hold the link, as spottor does: a requirement states it, as an exception to MODEL-D009, and M014 reports a one-sided edit.
  - **Gains:** Each side reads the link without loading the other; nothing to change but the spec.
  - **Costs:** Two copies that a hand edit or merge can split, a check to keep them equal, and an exception to one rule for links.
  - **Shape** (summary):

    ```text
    error[M014]: MODEL-D029 answers MODEL-Q001, which does not hold the answer
    ```

- **Option** `decision`: Only the decision holds the link, as every citing item does; the question's answered state is worked out on load, and `answer` keeps only an answer by text.
  - **Gains:** One copy, no check to keep two equal, and the answer link follows MODEL-D009 like every other.
  - **Costs:** A format change; retiring a question as answered and the `answered` event read the reverse link, and a change of answer no longer changes the question's meaning.
  - **Shape** (summary):

    ```json
    decisions/029.json: "answers": "MODEL-Q001"     questions/001.json: no field
    ```

- **Option** `question`: Only the question holds the link, beside an answer by text; the decision's `answers` is worked out on load.
  - **Gains:** One copy, in the item whose state depends on it; retiring as answered reads its own file.
  - **Costs:** A format change; the link points from the question to the decision, against the direction of every other link.
  - **Shape** (summary):

    ```json
    questions/001.json: "answer": {"decision": "MODEL-D029"}     decisions/029.json: no field
    ```


- **Answer:** open

## Assumptions

### <a id="model-a001"></a>MODEL-A001 Only the author uses spottor

> The only users of spottor are its author, on projects where a bug in spottor costs little.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Grade:** high/very_likely, review 2026-12-25
- **Signpost:** A user who depends on spottor for a spec where a bug costs users or data.
- **Verdict:** open
- **Cited by:** [MODEL-D021](../areas/MODEL.md#model-d021) The risk of the MODEL and REVIEW areas before spottor has users

**Summary.**

The assumption that spottor's only users are its author, on projects where a bug in spottor costs little. The low risk of the spec rests on it.

**Overview.**

An **assumption** is a claim about the world that the spec relies on but cannot prove, with a grade and a signpost: what would show it wrong. With no release and no users, a bug costs its author rework and no one's data. So the spec states a low criticality, and its areas a low risk (MODEL-D021). The risk rises as users come and say what they use spottor for.

**Record.**

Session 2, batch 10, question 2 (2026-11-25): nikessel set the risk of the first two areas to low, against the agent's suggestion of medium. A development tool's risk is relative to its use: high for an aircraft's firmware, low for a personal app or this spec. A database is set by its expected use, since its data must be kept safe, but where spottor is going is not known yet.

- **Refers to:** [MODEL-D021](../areas/MODEL.md#model-d021) The risk of the MODEL and REVIEW areas before spottor has users

## Retired

- <a id="model-r014"></a>MODEL-R014 A decision names what it rejected: retired 2026-11-26 (superseded by [MODEL-R027](../areas/MODEL.md#model-r027) Every option chosen or rejected)
- <a id="model-d011"></a>MODEL-D011 How a claim is graded: retired 2026-11-27 (split into MODEL-D029 and MODEL-D030)
- <a id="model-d015"></a>MODEL-D015 Where a need's grade is judged against its users: retired 2026-11-27 (split into MODEL-D031 and MODEL-D032)
- <a id="model-d020"></a>MODEL-D020 How a finding is kept, and whether it has an id: retired 2026-11-27 (split into MODEL-D033 and MODEL-D034)
- <a id="model-d023"></a>MODEL-D023 Which items carry an account of why, and where it is kept: retired 2026-11-27 (split into MODEL-D035 and MODEL-D036)
- <a id="model-d026"></a>MODEL-D026 How the length of a context is bounded: retired 2026-11-27 (split into MODEL-D037 and MODEL-D038)
- <a id="model-q001"></a>MODEL-Q001 Requirements of the whole spec: retired 2026-12-02 (answered)
- <a id="model-q002"></a>MODEL-Q002 Whether an area has a lifecycle: retired 2026-12-02 (answered)
