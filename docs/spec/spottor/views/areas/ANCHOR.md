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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) Code records are kept in one file, keyed by selector
- **Terms:** `code record`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::records` (autonomous), `src/cli/commands/anchor.rs::run` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_record_no_requirement_names_is_an_error` (autonomous), test: `tests/anchor.rs::a_record_is_dropped_once_no_requirement_names_it` (autonomous)

### <a id="anchor-r018"></a>ANCHOR-R018 A shared reason is shown

> WHERE an enforcer names a shared reason, spottor SHALL show the text of that reason in the views.

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [ANCHOR-D011](../areas/ANCHOR.md#anchor-d011) Where the reason of a weaker enforcer is written
- **Terms:** `enforcer`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::requirement` (autonomous)
- **Enforced in:** test: `tests/view.rs::an_enforcer_naming_a_shared_reason_shows_its_text` (autonomous)

**Summary.**

A weaker enforcer may name a reason the spec holds once. A reader needs the reason itself, not its key, so the views show its text.

### <a id="anchor-r019"></a>ANCHOR-R019 A shared reason the spec lacks

> IF an enforcer names a shared reason that the spec does not hold, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [ANCHOR-D011](../areas/ANCHOR.md#anchor-d011) Where the reason of a weaker enforcer is written
- **Terms:** `enforcer`, `spec`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::reasons` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_weaker_enforcer_may_name_a_shared_reason_the_spec_holds` (autonomous)

**Summary.**

An enforcer naming a shared reason the spec lacks gives no reason at all, as after a typo. The check reports it, so a weaker enforcer always says why.

### <a id="anchor-r020"></a>ANCHOR-R020 Amend adds a shared reason

> WHEN an amend names a shared reason together with its text, spottor SHALL add that reason to the spec.

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [ANCHOR-D011](../areas/ANCHOR.md#anchor-d011) Where the reason of a weaker enforcer is written
- **Terms:** `amend`, `spec`, `spottor`
- **Implemented in:** `src/cli/commands/amend.rs::reword_reason` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::amend_rewords_an_enforcers_reason_and_adds_the_shared_reason_it_names` (autonomous)

**Summary.**

A shared reason is written once in the spec and named by many enforcers. Amend adds it in the write that first names it, with no hand edit.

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

### <a id="anchor-d011"></a>ANCHOR-D011 Where the reason of a weaker enforcer is written

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) Implementation and enforcers
- **Terms:** `enforcer`, `spec`

**Summary.**

A requirement enforced by analysis, a test or inspection says why no stronger class of enforcer can hold it. When most requirements of a spec give the same reason, the question is where that reason is written, and whether a reason of one requirement can still be told apart from the common one.

**Overview.**

An **enforcer** is what holds a requirement: construction (the type system or the build), analysis, a test, or a person reading. Every class weaker than construction carries `why_not_stronger`, and `C005` reports one that gives none. The guide on requirements asks for a reason that fits the requirement.

In spottor's own spec, 151 of 177 enforcers give one sentence word for word: the behaviour depends on files read at run time, where the compiler does not reach. For a tool whose behaviour is about the files of a spec, that is true of most requirements. The few reasons that say something of their own drown among the copies.

`spec.json` already holds shared reasons, cited as `@key` by allows and by the conditions an area or a dimension leaves out. The question touches ANCHOR-D005 (classes of enforcer), the requirement format, the views, and the revision, which hashes the enforcers.

**Detail.**

A reviewer reads the enforcers of an area to see which requirements rest on a weak class for a reason of their own. With the sentence written out 151 times, they read it 151 times, or stop reading it and miss the one that differs:

```json
"enforcers": [{"test": {"why_not_stronger": "The behaviour depends on files read at run time, where the compiler does not reach."}}]
```

With a key, the common case is one token and a reason written out stands out:

```json
"reasons": {"runtime-files": "The behaviour depends on files read at run time, where the compiler does not reach."},
"enforcers": [{"test": {"why_not_stronger": "@runtime-files"}}]
```

Hard cases:

- **The revision.** The revision of a requirement hashes its enforcers as written. A key in place of the text changes it once; afterwards a new text for the shared reason moves no requirement's revision, so nothing comes due when it changes.
- **A missing key.** A key that `spec.json` does not hold gives no reason at all, and has to be reported like an empty reason.
- **Writing it.** No command writes a shared reason; allows and conditions name ones written by hand or by the converter. A shared reason for enforcers needs a way to be written through spottor, with a recorded write.
- **The guide's rule.** A reason that fits the requirement is what the guide asks for. A shared reason fits many; whether it fits each is still the author's call.

**Record.**

The 151 copies came from the build of 2026-11-25, when every requirement was anchored and given an enforcer in one pass. The count was noticed while the context of the AUTO area was written, on 2026-11-26, and put to nikessel as an open point beside the answers on the AUTO pilot. nikessel then gave the agent the remaining areas to decide alone, to review afterwards.

- **Refers to:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) Implementation and enforcers; [ANCHOR-R014](../areas/ANCHOR.md#anchor-r014) A weaker enforcer says why

**Question.** Where does a requirement give the reason why no stronger class can enforce it, when many requirements give the same reason?

- **Option** `default`: The spec sets a default reason per class, used by every enforcer of that class that gives none.
  - **Gains:** Nothing to write in a requirement that gives the common reason, and no key to learn.
  - **Costs:** A requirement whose author forgot the reason looks like one that took the default, so `C005` can no longer report a missing reason.
  - **Shape** (summary):

    ```json
    "settings": {"enforcer_reasons": {"test": "The behaviour depends on ..."}}
    ```

- **Option** `inline`: Each requirement writes its reason out in full, even when the sentence is word for word another's.
  - **Gains:** Each file reads alone, without a lookup, and the revision hashes the very text, so a change to it brings the requirement's citers back.
  - **Costs:** One sentence copied into most requirements: a reader skims past it, and cannot tell the few particular reasons from the common one.
  - **Shape** (summary):

    ```json
    "enforcers": [{"test": {"why_not_stronger": "The behaviour depends on files read at run time, ..."}}]
    ```

- **Option** `particular`: Each requirement writes a reason of its own, naming what in its case the compiler cannot see.
  - **Gains:** It follows the guide's rule that a reason fits its requirement, and a reader learns something from each enforcer.
  - **Costs:** About 150 rewrites, most of them new words for one fact: the behaviour depends on files read at run time.
- **Option** `shared`: A requirement names a shared reason of the spec by its key, as `@runtime-files`; `spec.json` holds the text once.
  - **Gains:** The common reason is written once, and a reason written out marks a requirement whose case is its own. Allows and conditions already name shared reasons this way.
  - **Costs:** A reader of the JSON sees a key, so the views must show the text. The revision hashes the key, so a new text for the shared reason moves no requirement's revision.
  - **Shape** (summary):

    ```json
    "enforcers": [{"test": {"why_not_stronger": "@runtime-files"}}]
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A weaker enforcer gives its reason written out, or names a shared reason of the spec by its key.

- **Chosen:** `shared`. Because: Most requirements give the same reason, since the spec is read from files. A key writes it once, and a reason of one requirement then shows.
- **Rejected:** `default`. Because: A reason left out must stay an error, or a reason that an author forgot passes unseen.
- **Rejected:** `inline`. Because: One sentence repeated in most requirements hides the few reasons that are their own.
- **Rejected:** `particular`. Because: For most requirements the honest reason is the common one, and new words for it would only hide that.
- **Taken on behalf of:** nikessel (medium, review 2027-02-18): nikessel let the agent decide; the guide asks each requirement for a reason of its own, which a shared reason meets only in part.

</details>
