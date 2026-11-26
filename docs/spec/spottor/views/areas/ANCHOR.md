# ANCHOR: Governed content

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

Anchors from items to content, the hashes that show drift, governed directories, and the way from a file to its items.

- **Risk:** low
- **May depend on:** [MODEL](../areas/MODEL.md) Item model, [STORE](../areas/STORE.md) Storage
- **Autonomy:** default options:human_first, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area STORE handles this dimension for this area. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area STORE handles this dimension for this area. |
| [DIM-003](../needs.md#dim-003) Malformed files | excluded: The area STORE handles this dimension for this area. |

## Requirements

### <a id="anchor-r001"></a>ANCHOR-R001 What an anchor selects

> spottor SHALL let an author anchor an item to any part of a content file.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [ANCHOR-D001](../areas/ANCHOR.md#anchor-d001) What an anchor selects
- **Terms:** `anchor`, `author`, `content file`, `spottor`
- **Implemented in:** `src/anchor/selector.rs::Target` (autonomous), `src/anchor/resolve.rs::<Resolver<'a>>::select` (autonomous), `src/cli/commands/anchor.rs::run` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::an_item_is_anchored_to_a_directory_a_file_lines_a_heading_and_a_symbol` (autonomous), test: `tests/anchor.rs::a_stored_selector_that_does_not_parse_is_an_error` (autonomous), test: `src/anchor/selector.rs::tests::each_kind_of_selector_parses_and_prints_back` (autonomous), test: `src/anchor/selector.rs::tests::bad_selectors_are_refused` (autonomous), test: `tests/anchor.rs::an_anchor_is_removed_by_the_selector_it_was_added_with` (autonomous)

### <a id="anchor-r002"></a>ANCHOR-R002 The blob hash of git

> spottor SHALL hash each anchored file with the blob hash of git.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** one-way
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [ANCHOR-D002](../areas/ANCHOR.md#anchor-d002) The hashes of git
- **Terms:** `anchor`, `blob`, `git`, `spottor`
- **Implemented in:** `src/anchor/hash.rs::blob_id` (autonomous), `src/anchor/hash.rs::tree_id` (autonomous), `src/anchor/content.rs::<Worktree<'a>>::dir_tree` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_file_is_hashed_as_gits_blob_and_a_directory_as_gits_tree` (autonomous), test: `src/anchor/hash.rs::tests::the_empty_blob_and_tree_have_gits_ids` (autonomous)

### <a id="anchor-r003"></a>ANCHOR-R003 Drift is reported

> IF the content of an anchor differs from its reviewed hash, THEN spottor SHALL report drift in the anchor.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D002](../areas/ANCHOR.md#anchor-d002) The hashes of git
- **Terms:** `anchor`, `content`, `drift`, `spottor`
- **Implemented in:** `src/anchor/drift.rs::status` (autonomous), `src/anchor/checks.rs::check_anchor` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::changed_content_is_reported_as_drift_until_reviewed` (autonomous)

### <a id="anchor-r004"></a>ANCHOR-R004 No change, no drift

> IF the content of each anchor matches its reviewed hash, THEN spottor SHALL report no drift.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D002](../areas/ANCHOR.md#anchor-d002) The hashes of git
- **Terms:** `anchor`, `content`, `drift`, `spottor`
- **Implemented in:** `src/anchor/drift.rs::status` (autonomous), `src/anchor/hash.rs::<ObjectId>::matches` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::unchanged_content_reports_no_drift` (autonomous), test: `src/anchor/hash.rs::tests::a_reviewed_prefix_matches_its_id` (autonomous)

### <a id="anchor-r005"></a>ANCHOR-R005 A heading selects its section

> spottor SHALL end the section of a heading anchor before the next heading of its level.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [ANCHOR-D004](../areas/ANCHOR.md#anchor-d004) A heading anchors its section
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/anchor/resolve.rs::sections` (autonomous), `src/anchor/selector.rs::slugify` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_heading_section_ends_before_the_next_heading_of_its_level` (autonomous), test: `src/anchor/selector.rs::tests::a_heading_slug_is_made_as_github_makes_it` (autonomous)

### <a id="anchor-r006"></a>ANCHOR-R006 A moved range is found

> IF the block of a range anchor is found once at another place, THEN spottor SHALL report the anchor as moved.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D003](../areas/ANCHOR.md#anchor-d003) A range that moves is found again
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/anchor/resolve.rs::<Resolver<'a>>::relocate` (autonomous), `src/anchor/content.rs::<Worktree<'a>>::renames` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_range_found_once_elsewhere_is_moved_and_fix_records_the_new_place` (autonomous), test: `tests/anchor.rs::a_block_found_at_two_places_is_drift_not_a_guess` (autonomous), test: `tests/anchor.rs::a_symbol_moved_into_another_block_and_a_renamed_file_are_moved` (autonomous), test: `tests/anchor.rs::an_anchor_whose_content_is_gone_is_lost` (autonomous)

### <a id="anchor-r007"></a>ANCHOR-R007 Fix records the new place

> WHEN an author runs a check with the fix flag, spottor SHALL record the new place of each moved anchor.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D003](../areas/ANCHOR.md#anchor-d003) A range that moves is found again
- **Terms:** `anchor`, `author`, `spottor`
- **Implemented in:** `src/cli/commands/anchor.rs::fix_moved` (autonomous), `src/cli/commands/check.rs::run` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_range_found_once_elsewhere_is_moved_and_fix_records_the_new_place` (autonomous), test: `tests/anchor.rs::fix_moves_the_anchors_of_one_spec_when_another_does_not_read` (autonomous)

### <a id="anchor-r008"></a>ANCHOR-R008 Ungoverned files are warnings

> IF a governed directory holds a content file that no item governs and no rule excludes, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-013](../needs.md#need-013) Nothing goes unspecified unnoticed
- **Cites:** [ANCHOR-D006](../areas/ANCHOR.md#anchor-d006) Governed directories in the configuration
- **Terms:** `content file`, `govern`, `spottor`
- **Implemented in:** `src/anchor/govern.rs::check` (autonomous), `src/anchor/govern.rs::scan` (autonomous), `src/anchor/govern.rs::<GovernSection>::from_config` (autonomous), `src/anchor/govern.rs::pattern_matches` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::an_ungoverned_file_in_a_governed_directory_is_a_warning` (autonomous), test: `tests/anchor.rs::an_exclusion_without_a_reason_is_an_error` (autonomous), test: `tests/anchor.rs::a_content_configuration_that_does_not_read_is_an_error` (autonomous), test: `src/anchor/govern.rs::tests::patterns_match_paths_and_globs` (autonomous), test: `tests/anchor.rs::a_governed_directory_named_from_the_root_with_a_dot_governs_its_files` (autonomous)

### <a id="anchor-r009"></a>ANCHOR-R009 No spec id in content

> IF a content file holds a spec id, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it
- **Cites:** [ANCHOR-D007](../areas/ANCHOR.md#anchor-d007) No spec ids in content
- **Terms:** `content file`, `id`, `spec`, `spottor`
- **Implemented in:** `src/anchor/govern.rs::ids_in` (autonomous), `src/anchor/govern.rs::given_ids` (autonomous), `src/anchor/govern.rs::scan` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_spec_id_in_a_content_file_is_an_error` (autonomous), test: `src/anchor/govern.rs::tests::only_ids_the_spec_has_given_count_as_spec_ids` (autonomous), test: `tests/anchor.rs::a_content_file_that_does_not_read_is_reported_and_the_rest_still_scanned` (autonomous)

### <a id="anchor-r010"></a>ANCHOR-R010 From a file to its items

> spottor SHALL list the items that govern a given file.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it
- **Cites:** [ANCHOR-D008](../areas/ANCHOR.md#anchor-d008) From a file to its items
- **Terms:** `govern`, `spottor`
- **Implemented in:** `src/anchor/which.rs::which` (autonomous), `src/anchor/which.rs::governing` (autonomous), `src/cli/commands/which.rs::run` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::which_lists_the_items_that_govern_a_file_or_a_line` (autonomous)

### <a id="anchor-r011"></a>ANCHOR-R011 From a file to its neighbours

> IF no item governs a given file, THEN spottor SHALL list the items that govern the files beside it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it
- **Cites:** [ANCHOR-D008](../areas/ANCHOR.md#anchor-d008) From a file to its items
- **Terms:** `govern`, `spottor`
- **Implemented in:** `src/anchor/which.rs::which` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::which_lists_the_items_beside_a_file_none_governs` (autonomous)

### <a id="anchor-r012"></a>ANCHOR-R012 The diff of a drift

> WHEN an anchor has drift, spottor SHALL show the diff from the reviewed content where git holds it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D009](../areas/ANCHOR.md#anchor-d009) A drift report shows what changed
- **Terms:** `anchor`, `content`, `drift`, `git`, `spottor`
- **Implemented in:** `src/anchor/drift.rs::reviewed_diff` (autonomous), `src/anchor/content.rs::<Worktree<'a>>::held_blob` (autonomous), `src/anchor/content.rs::<Worktree<'a>>::held_tree` (autonomous), `src/anchor/content.rs::<Worktree<'a>>::store` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_drift_shows_the_diff_from_the_reviewed_content` (autonomous)

### <a id="anchor-r013"></a>ANCHOR-R013 Built against planned

> spottor SHALL report the share of built requirements among the active requirements.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) Implementation and enforcers
- **Terms:** `spottor`
- **Implemented in:** `src/anchor/mod.rs::<BuiltShare>::of` (autonomous), `src/anchor/mod.rs::<BuiltShare>::summary` (autonomous), `src/cli/commands/check.rs::run` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::check_reports_the_share_of_built_requirements` (autonomous)

### <a id="anchor-r014"></a>ANCHOR-R014 A weaker enforcer says why

> IF an enforcer weaker than construction gives no reason, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) Implementation and enforcers
- **Terms:** `construction`, `enforcer`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::reasons` (autonomous), `src/cli/commands/anchor.rs::ensure_enforcer` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_weaker_enforcer_without_a_reason_is_an_error` (autonomous), test: `tests/anchor.rs::an_enforcer_anchor_of_a_class_the_requirement_does_not_list_is_an_error` (autonomous)

### <a id="anchor-r015"></a>ANCHOR-R015 An active requirement is built or deferred

> IF an active requirement has no anchor and no deferral of its build, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) Implementation and enforcers
- **Terms:** `anchor`, `deferral`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::anchors` (autonomous), `src/anchor/mod.rs::build_deferred` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::an_active_requirement_neither_built_nor_deferred_is_a_warning` (autonomous)

### <a id="anchor-r016"></a>ANCHOR-R016 Code with no record

> IF a requirement names code that has no record, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) Code records are kept in one file, keyed by selector
- **Terms:** `code`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::records` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::code_with_no_record_is_an_error` (autonomous)

### <a id="anchor-r017"></a>ANCHOR-R017 A record no requirement names

> IF no requirement names a code record, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) Code records are kept in one file, keyed by selector
- **Terms:** `code record`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::records` (autonomous), `src/cli/commands/anchor.rs::run` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_record_no_requirement_names_is_an_error` (autonomous), test: `tests/anchor.rs::a_record_is_dropped_once_no_requirement_names_it` (autonomous)

## Decisions

### <a id="anchor-d001"></a>ANCHOR-D001 What an anchor selects

> An anchor selects a directory, a file, some lines or a named part of a file, and the anchors of an item form a tree.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`

**Overview.**

Ruled by nikessel (F28). Draft SG-CONT-01.

- **Option** `four`: Directories, files, ranges and named parts.
- **Option** `symbols`: Named parts only.

- **Chosen:** `four`. Because: A report then names the anchor that changed.
- **Rejected:** `symbols`. Because: A document or a whole directory could then not be governed.

### <a id="anchor-d002"></a>ANCHOR-D002 The hashes of git

> Content is hashed with the blob and tree hashes of git, and the reviewed hash is held in the spec file.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `blob`, `content`, `git`, `spec file`

**Overview.**

Ruled by nikessel (F28, F31). The filters of git are not applied yet. Draft SG-CONT-02.

- **Option** `git`: The hashes of git.
- **Option** `own`: A hash of our own.

- **Chosen:** `git`. Because: Any program that reads git can then check a hash, with no tool of its own.
- **Rejected:** `own`. Because: Nothing else could check it.

### <a id="anchor-d003"></a>ANCHOR-D003 A range that moves is found again

> When a range does not match, its block is searched for in the file, and a block found once is reported as moved.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

Ruled by nikessel (F31). Draft SG-CONT-04.

- **Option** `drift`: Report each moved range as drift.
- **Option** `search`: Search the file for the block.

- **Chosen:** `search`. Because: An edit above a range moves it, and that is not drift.
- **Rejected:** `drift`. Because: An edit above a range would then make noise.

### <a id="anchor-d004"></a>ANCHOR-D004 A heading anchors its section

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CONT-03.

- **Option** `line`: The heading line only.
- **Option** `section`: The section under the heading.

<details><summary>The choice, which no human has seen yet</summary>

> A heading anchor selects the heading and the text up to the next heading of the same or a higher level.

- **Chosen:** `section`. Because: A document is read by sections, as code is read by functions.
- **Rejected:** `line`. Because: A change to the section would then not drift.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d005"></a>ANCHOR-D005 Implementation and enforcers

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`, `construction`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-CONT-05.

- **Option** `classes`: Classes of enforcer, the strongest first.
- **Option** `tests`: Tests only.

<details><summary>The choice, which no human has seen yet</summary>

> A requirement anchors what implements it and, apart from that, what enforces it, in classes from construction to inspection.

- **Chosen:** `classes`. Because: A reader then knows how sure each requirement is to hold.
- **Rejected:** `tests`. Because: A type that makes a fault impossible is stronger than a test.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d006"></a>ANCHOR-D006 Governed directories in the configuration

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content file`, `govern`, `spec`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CONT-06.

- **Option** `baseline`: A count of lines as the old tool had.
- **Option** `config`: A list in the configuration.

<details><summary>The choice, which no human has seen yet</summary>

> The configuration names the directories a spec governs, and each content file in them is governed or excluded with a reason.

- **Chosen:** `config`. Because: A new file that nobody governs then shows at once.
- **Rejected:** `baseline`. Because: A count hides which file is new.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d007"></a>ANCHOR-D007 No spec ids in content

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content file`, `id`, `spec`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CONT-07.

- **Option** `allow`: Allow ids in comments.
- **Option** `ban`: Refuse spec ids in content.

<details><summary>The choice, which no human has seen yet</summary>

> A spec id written in a content file is an error, and the way from a file to its items is a command.

- **Chosen:** `ban`. Because: Links run from the spec to the content, and an id in code goes stale unseen.
- **Rejected:** `allow`. Because: A comment that names a requirement goes stale without a check.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d008"></a>ANCHOR-D008 From a file to its items

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `govern`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-CONT-08.

- **Option** `none`: No command.
- **Option** `which`: A command from a file to its items.

<details><summary>The choice, which no human has seen yet</summary>

> A command lists the items that govern a file or a line, and for a file with none, the items of the files beside it.

- **Chosen:** `which`. Because: A person who changes content then sees the spec about it.
- **Rejected:** `none`. Because: The way from code to the spec would need a search.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d009"></a>ANCHOR-D009 A drift report shows what changed

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `drift`, `git`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CONT-09.

- **Option** `diff`: Show the diff.
- **Option** `hash`: Show only that the hash moved.

<details><summary>The choice, which no human has seen yet</summary>

> Where git holds the reviewed content, the drift report shows the diff from it to the current content.

- **Chosen:** `diff`. Because: A reviewer needs to see what changed, and the hash is already the key in git.
- **Rejected:** `hash`. Because: The reviewer then has to search for the change alone.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d010"></a>ANCHOR-D010 Code records are kept in one file, keyed by selector

> The code records of a spec are kept in one file, keyed by selector.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `code record`, `selector`, `spec`

**Overview.**

The file is `code.json` at the root of the spec. A record holds the hash and the mode of its code, and no history of its own: git has that. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `file`: One file, keyed by selector.
- **Option** `ids`: A file for each record, named by an id that requirements cite.

- **Chosen:** `file`. Because: Requirement files stay readable, no ids are renumbered on a merge, and a fix rewrites one key and the requirements that name it.
- **Rejected:** `ids`. Because: Requirements would name code by an id a reader has to look up, and the ids would collide across branches.
