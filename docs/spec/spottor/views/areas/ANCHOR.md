# ANCHOR: Governed content

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

Anchors from items to content, the hashes that show drift, governed directories, and the way from a file to its items.

- **Risk:** low
- **May depend on:** [MODEL](../areas/MODEL.md) Item model, [STORE](../areas/STORE.md) Storage
- **Autonomy:** default autonomous, ceiling autonomous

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
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [ANCHOR-D013](../areas/ANCHOR.md#anchor-d013) What an anchor selects
- **Terms:** `anchor`, `author`, `content file`, `spottor`
- **Implemented in:** `src/anchor/selector.rs::Target` (before:autonomous), `src/anchor/resolve.rs::<Resolver<'a>>::select` (before:autonomous), `src/cli/commands/anchor.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::an_item_is_anchored_to_a_directory_a_file_lines_a_heading_and_a_symbol` (before:autonomous), test: `tests/anchor.rs::a_stored_selector_that_does_not_parse_is_an_error` (before:autonomous), test: `src/anchor/selector.rs::tests::each_kind_of_selector_parses_and_prints_back` (before:autonomous), test: `src/anchor/selector.rs::tests::bad_selectors_are_refused` (before:autonomous), test: `tests/anchor.rs::an_anchor_is_removed_by_the_selector_it_was_added_with` (before:autonomous)

**Summary.**

Any content may be governed (NEED-015), so an anchor can select a directory, a file, a range of lines, or a named part of a file, whatever the file holds.

**Overview.**

An **anchor** points a requirement at the content it implements or enforces. Only a requirement holds anchors: `spottor anchor` refuses any other kind, so "an item" claims more than holds. A file or directory whose name holds `#` or `:` cannot be anchored whole or by lines, since the selector reads those characters as a heading or a range; a named part of such a file works. Both gaps are an open question for nikessel. Selectors also reach lint settings in `Cargo.toml` (`lint:NAME`).

- **Refers to:** [ANCHOR-D013](../areas/ANCHOR.md#anchor-d013) What an anchor selects; [NEED-015](../needs.md#need-015) Any content can be specified, not only code

### <a id="anchor-r002"></a>ANCHOR-R002 The blob hash of git

> spottor SHALL hash each anchored file with the blob hash of git.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** one-way
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content
- **Terms:** `anchor`, `blob`, `git`, `spottor`
- **Implemented in:** `src/anchor/content.rs::<Worktree<'a>>::dir_tree` (before:autonomous), `src/anchor/hash.rs::<Format>::blob` (before:autonomous), `src/anchor/hash.rs::<Format>::tree` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_file_is_hashed_as_gits_blob_and_a_directory_as_gits_tree` (before:autonomous), test: `src/anchor/hash.rs::tests::the_empty_blob_and_tree_have_gits_ids` (before:autonomous)

**Summary.**

Git's blob hash lets any tool that reads git check an anchored file, and lets spottor find the reviewed content in git's object store for a diff.

**Overview.**

A directory takes git's tree hash, and a part of a file the blob hash of its selected text. The content hashed is what git would store, after its filters (ANCHOR-R026), and the hash is in the repository's object format (ANCHOR-R025). A reviewed hash may be stored as a prefix of 12 to 64 hex digits.

- **Refers to:** [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [NEED-021](../needs.md#need-021) A spec is usable without the tool; [ANCHOR-R026](../areas/ANCHOR.md#anchor-r026) Content as git would store it; [ANCHOR-R025](../areas/ANCHOR.md#anchor-r025) The object format of the repository

### <a id="anchor-r003"></a>ANCHOR-R003 Drift is reported

> IF the content of an anchor differs from its reviewed hash, THEN spottor SHALL report drift in the anchor.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [ANCHOR-D016](../areas/ANCHOR.md#anchor-d016) Where the reviewed hash of an anchor is kept
- **Terms:** `anchor`, `content`, `drift`, `spottor`
- **Implemented in:** `src/anchor/drift.rs::status` (before:autonomous), `src/anchor/checks.rs::check_anchor` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::changed_content_is_reported_as_drift_until_reviewed` (before:autonomous)

**Summary.**

**Drift**, a change to anchored content since its review, is what keeps spec and code in step (NEED-012): each one is reported so a person can judge it.

**Overview.**

The reviewed hash is the one in the code record (ANCHOR-D010). A changed anchor is C001, a warning, with the diff where git holds the reviewed content (ANCHOR-R012). A range found again elsewhere is reported as moved instead (ANCHOR-R006); content that is gone is C003, an error. Drift is cleared by re-reviewing the anchor, `spottor anchor --review`.

- **Refers to:** [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [ANCHOR-D016](../areas/ANCHOR.md#anchor-d016) Where the reviewed hash of an anchor is kept; [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step; [ANCHOR-R012](../areas/ANCHOR.md#anchor-r012) The diff of a drift

### <a id="anchor-r004"></a>ANCHOR-R004 No change, no drift

> IF the content of each anchor matches its reviewed hash, THEN spottor SHALL report no drift.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [ANCHOR-D016](../areas/ANCHOR.md#anchor-d016) Where the reviewed hash of an anchor is kept
- **Terms:** `anchor`, `content`, `drift`, `spottor`
- **Implemented in:** `src/anchor/drift.rs::status` (before:autonomous), `src/anchor/hash.rs::<ObjectId>::matches` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::unchanged_content_reports_no_drift` (before:autonomous), test: `src/anchor/hash.rs::tests::a_reviewed_prefix_matches_its_id` (before:autonomous)

**Summary.**

The other half of ANCHOR-R003: content that matches its reviewed hash is not reported, so drift reports stay worth reading.

**Overview.**

A stored prefix of the hash matches any full hash that starts with it.

- **Refers to:** [ANCHOR-R003](../areas/ANCHOR.md#anchor-r003) Drift is reported; [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step

### <a id="anchor-r005"></a>ANCHOR-R005 A heading selects its section

> spottor SHALL end the section of a heading anchor before the next heading of its level.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [ANCHOR-D004](../areas/ANCHOR.md#anchor-d004) What a heading anchor selects
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/anchor/resolve.rs::sections` (before:autonomous), `src/anchor/selector.rs::slugify` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_heading_section_ends_before_the_next_heading_of_its_level` (before:autonomous), test: `src/anchor/selector.rs::tests::a_heading_slug_is_made_as_github_makes_it` (before:autonomous)

**Summary.**

A heading anchor covers the section under the heading, so a change to the section's text drifts it.

**Overview.**

The section ends at the next heading of the same or a higher level (`##` ends at `##` or `#`), as ANCHOR-D004 says; "its level" in the statement means that. Subheadings lie inside it. A section with no later heading runs to the end of the file. Repeated headings get slugs as GitHub makes them (`example`, `example-1`).

- **Refers to:** [ANCHOR-D004](../areas/ANCHOR.md#anchor-d004) What a heading anchor selects

### <a id="anchor-r006"></a>ANCHOR-R006 A moved range is found

> IF the block of a range anchor is found once at another place, THEN spottor SHALL report the anchor as moved.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D003](../areas/ANCHOR.md#anchor-d003) What happens when an anchored range no longer matches
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/anchor/resolve.rs::<Resolver<'a>>::relocate` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::renames` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_range_found_once_elsewhere_is_moved_and_fix_records_the_new_place` (before:autonomous), test: `tests/anchor.rs::a_block_found_at_two_places_is_drift_not_a_guess` (before:autonomous), test: `tests/anchor.rs::a_symbol_moved_into_another_block_and_a_renamed_file_are_moved` (before:autonomous), test: `tests/anchor.rs::an_anchor_whose_content_is_gone_is_lost` (before:autonomous)

**Summary.**

An edit above a range shifts it without changing it, so a range found once elsewhere is reported as moved, not as drift.

**Overview.**

The search covers the same file, or the file it was renamed to, as git finds an exact rename once it is staged or committed. It also applies to a heading whose section is unchanged and to a renamed part. A block found more than once is reported as drift, not guessed. A directory is never relocated. A moved anchor is C002, a warning.

- **Refers to:** [ANCHOR-D003](../areas/ANCHOR.md#anchor-d003) What happens when an anchored range no longer matches; [ANCHOR-R007](../areas/ANCHOR.md#anchor-r007) Fix records the new place

### <a id="anchor-r007"></a>ANCHOR-R007 Fix records the new place

> WHEN an author runs a check with the fix flag, spottor SHALL record the new place of each moved anchor.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D003](../areas/ANCHOR.md#anchor-d003) What happens when an anchored range no longer matches
- **Terms:** `anchor`, `author`, `spottor`
- **Implemented in:** `src/cli/commands/anchor.rs::fix_moved` (before:autonomous), `src/cli/commands/check.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_range_found_once_elsewhere_is_moved_and_fix_records_the_new_place` (before:autonomous), test: `tests/anchor.rs::fix_moves_the_anchors_of_one_spec_when_another_does_not_read` (before:autonomous)

**Summary.**

`check` alone writes nothing tracked (F31), so recording a moved anchor's new place is the job of `check --fix`.

**Overview.**

The fix rewrites the key of the code record and every live requirement that names the old selector. A retired requirement keeps the old selector, and the old record with it. The fix lists each change it made.

- **Refers to:** [ANCHOR-D003](../areas/ANCHOR.md#anchor-d003) What happens when an anchored range no longer matches; [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named

### <a id="anchor-r008"></a>ANCHOR-R008 Ungoverned files are warnings

> IF a governed directory holds a content file that no item governs and no rule excludes, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-013](../needs.md#need-013) Nothing goes unspecified unnoticed
- **Cites:** [ANCHOR-D006](../areas/ANCHOR.md#anchor-d006) How a spec says which content must be governed
- **Terms:** `content file`, `govern`, `spottor`
- **Implemented in:** `src/anchor/govern.rs::check` (before:autonomous), `src/anchor/govern.rs::scan` (before:autonomous), `src/anchor/govern.rs::<GovernSection>::from_config` (before:autonomous), `src/anchor/govern.rs::pattern_matches` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::an_ungoverned_file_in_a_governed_directory_is_a_warning` (before:autonomous), test: `tests/anchor.rs::an_exclusion_without_a_reason_is_an_error` (before:autonomous), test: `tests/anchor.rs::a_content_configuration_that_does_not_read_is_an_error` (before:autonomous), test: `src/anchor/govern.rs::tests::patterns_match_paths_and_globs` (before:autonomous), test: `tests/anchor.rs::a_governed_directory_named_from_the_root_with_a_dot_governs_its_files` (before:autonomous)

**Summary.**

A file that no item governs in a directory the spec claims would grow unseen (NEED-013), so `check` names it.

**Overview.**

The directories are `[govern] dirs` in `spottor.toml`, and the exclusions `[govern] exclude`, each with a reason. A file counts as governed when a live requirement anchors it, a part of it, or a directory above it. Files of the spec itself are skipped. A listed directory that holds no file is an error of the configuration (C009). The warning is C006.

- **Refers to:** [ANCHOR-D006](../areas/ANCHOR.md#anchor-d006) How a spec says which content must be governed; [NEED-013](../needs.md#need-013) Nothing goes unspecified unnoticed

### <a id="anchor-r009"></a>ANCHOR-R009 No spec id in content

> IF a content file holds a spec id, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it
- **Cites:** [ANCHOR-D007](../areas/ANCHOR.md#anchor-d007) Whether content files may name spec items by id
- **Terms:** `content file`, `id`, `spec`, `spottor`
- **Implemented in:** `src/anchor/govern.rs::ids_in` (before:autonomous), `src/anchor/govern.rs::given_ids` (before:autonomous), `src/anchor/govern.rs::scan` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_spec_id_in_a_content_file_is_an_error` (before:autonomous), test: `src/anchor/govern.rs::tests::only_ids_the_spec_has_given_count_as_spec_ids` (before:autonomous), test: `tests/anchor.rs::a_content_file_that_does_not_read_is_reported_and_the_rest_still_scanned` (before:autonomous)

**Summary.**

Links run from the spec to the content, so a spec id written in a content file is an error that `check` reports.

**Overview.**

Only ids the spec has given count (live, retired, tombstoned or unreadable items), as whole words, so `R003` alone or `NEED-999` passes. `[govern] ids_allowed` exempts paths, each with a reason. The scan reads governed directories and files that live requirements anchor, not every content file: which files it should read is an open question for nikessel. The error is C007.

- **Refers to:** [ANCHOR-D007](../areas/ANCHOR.md#anchor-d007) Whether content files may name spec items by id; [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it

### <a id="anchor-r010"></a>ANCHOR-R010 From a file to its items

> spottor SHALL list the items that govern a given file.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it
- **Cites:** [ANCHOR-D008](../areas/ANCHOR.md#anchor-d008) How a person gets from a file to its items
- **Terms:** `govern`, `spottor`
- **Implemented in:** `src/anchor/which.rs::which` (before:autonomous), `src/anchor/which.rs::governing` (before:autonomous), `src/cli/commands/which.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::which_lists_the_items_that_govern_a_file_or_a_line` (before:autonomous)

**Summary.**

Spec ids are kept out of content, so `spottor which FILE` is the way from a file to the items about it (NEED-014).

**Overview.**

`which FILE:LINE` keeps only the anchors that cover the line. Each item is listed with what it does there (implementation, or an enforcer and its class), and the lines of a part. A file below an anchored directory is governed by it.

- **Refers to:** [ANCHOR-D008](../areas/ANCHOR.md#anchor-d008) How a person gets from a file to its items; [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it

### <a id="anchor-r011"></a>ANCHOR-R011 From a file to its neighbours

> IF no item governs a given file, THEN spottor SHALL list the items that govern the files beside it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it
- **Cites:** [ANCHOR-D008](../areas/ANCHOR.md#anchor-d008) How a person gets from a file to its items
- **Terms:** `govern`, `spottor`
- **Implemented in:** `src/anchor/which.rs::which` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::which_lists_the_items_beside_a_file_none_governs` (before:autonomous)

**Summary.**

A new file has no items yet, but those of its neighbours are likely the ones a change touches.

**Overview.**

"Beside it" is the nearest directory above the file that holds any governed file, and every item anchored in it is listed. For a file at the repository's root that can be every anchored item: `spottor which README.md` in this repository lists over 700 lines.

- **Refers to:** [ANCHOR-D008](../areas/ANCHOR.md#anchor-d008) How a person gets from a file to its items

### <a id="anchor-r012"></a>ANCHOR-R012 The diff of a drift

> WHEN an anchor has drift, spottor SHALL show the diff from the reviewed content where git holds it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D009](../areas/ANCHOR.md#anchor-d009) What a drift report shows
- **Terms:** `anchor`, `content`, `drift`, `git`, `spottor`
- **Implemented in:** `src/anchor/drift.rs::reviewed_diff` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::held_blob` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::held_tree` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::store` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_drift_shows_the_diff_from_the_reviewed_content` (before:autonomous)

**Summary.**

A reviewer judges drift by what changed, so the report shows the diff from the reviewed content, not only that the hash moved.

**Overview.**

`spottor anchor` writes the reviewed content into git's object store: the bytes of a file or part, but only the tree objects of a directory. A changed file in a directory whose old blob git lacks shows as "changed PATH". Nothing keeps these objects from `git gc`, and a clone lacks them, so the diff can be lost: an open question for nikessel. A diff is clipped to 60 lines.

- **Refers to:** [ANCHOR-D009](../areas/ANCHOR.md#anchor-d009) What a drift report shows; [ANCHOR-R002](../areas/ANCHOR.md#anchor-r002) The blob hash of git

### <a id="anchor-r013"></a>ANCHOR-R013 Built against planned

> spottor SHALL report the share of built requirements among the active requirements.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it
- **Terms:** `spottor`
- **Implemented in:** `src/anchor/mod.rs::<BuiltShare>::of` (before:autonomous), `src/anchor/mod.rs::<BuiltShare>::summary` (before:autonomous), `src/cli/commands/check.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::check_reports_the_share_of_built_requirements` (before:autonomous)

**Summary.**

The share of built requirements says how far the code has come against the spec (NEED-007).

**Overview.**

A requirement counts as built once it has an implementation anchor and no note of what is not built yet; one with such a note counts as **partly built** and is counted apart (ANCHOR-R023), and one with only an enforcer anchor counts as planned, though ANCHOR-R015 is satisfied by it. Retired and proposed requirements are left out. `check` prints the share, such as "171 of 175 active requirements built (97%), 2 partly built, 2 planned"; the partly built part is left out when there are none.

- **Refers to:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it; [NEED-007](../needs.md#need-007) A reader can tell built from planned; [ANCHOR-R023](../areas/ANCHOR.md#anchor-r023) Built in part is counted apart

### <a id="anchor-r014"></a>ANCHOR-R014 A weaker enforcer says why

> IF an enforcer weaker than construction gives no reason, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it
- **Terms:** `construction`, `enforcer`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::reasons` (before:autonomous), `src/cli/commands/anchor.rs::ensure_enforcer` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_weaker_enforcer_without_a_reason_is_an_error` (before:autonomous), test: `tests/anchor.rs::an_enforcer_anchor_of_a_class_the_requirement_does_not_list_is_an_error` (before:autonomous)

**Summary.**

An **enforcer** is what keeps a requirement true, in classes from construction to inspection; a weaker class must say why no stronger one serves.

**Overview.**

**Construction** means the shape of the code leaves no way to write the wrong state. The same error, C005, covers an enforcer anchor of a class the requirement does not list. Nothing reports the other way: a listed class with no anchor, or a class listed twice. When that should be reported is an open question for nikessel.

- **Refers to:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it

### <a id="anchor-r015"></a>ANCHOR-R015 An active requirement is built or deferred

> IF an active requirement has no anchor and no deferral of its build, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it
- **Terms:** `anchor`, `deferral`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::anchors` (before:autonomous), `src/anchor/mod.rs::build_deferred` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::an_active_requirement_neither_built_nor_deferred_is_a_warning` (before:autonomous)

**Summary.**

An active requirement with nothing anchored is not built, and the warning keeps that visible until it is built or its build is deferred.

**Overview.**

Any anchor satisfies it, an enforcer alone included, while ANCHOR-R013 counts only implementation anchors as built. A **deferral** of the build, held by the requirement or its area until it comes back, holds the warning back. The warning is C008. A requirement anchored but built only in part gets a warning of its own, C013 (ANCHOR-R022), held back by the same deferral.

- **Refers to:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it; [ANCHOR-R013](../areas/ANCHOR.md#anchor-r013) Built against planned; [ANCHOR-R022](../areas/ANCHOR.md#anchor-r022) Built in part is a warning

### <a id="anchor-r016"></a>ANCHOR-R016 Code with no record

> IF a requirement names code that has no record, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named
- **Terms:** `code`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::records` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::code_with_no_record_is_an_error` (before:autonomous)

**Summary.**

A requirement names code by its selector, and a selector with no **code record** has no reviewed hash or mode to check against.

**Overview.**

It is reported as C011, `code-record-missing`, whose level is fixed: the configuration cannot lower it. A hand edit of a requirement or of `code.json` is the usual cause; `spottor anchor` always writes both.

- **Refers to:** [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named; [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step

### <a id="anchor-r017"></a>ANCHOR-R017 A record no requirement names

> IF no requirement names a code record, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named
- **Terms:** `code record`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::records` (before:autonomous), `src/cli/commands/anchor.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_record_no_requirement_names_is_an_error` (before:autonomous), test: `tests/anchor.rs::a_record_is_dropped_once_no_requirement_names_it` (before:autonomous)

**Summary.**

A code record that no requirement names governs nothing, yet would still be counted and kept in step; `check` reports it.

**Overview.**

A retired requirement counts as naming its records, so they stay with it. `spottor anchor --remove` drops a record once no requirement names it, so the error comes from hand edits. It is C012.

- **Refers to:** [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named

### <a id="anchor-r018"></a>ANCHOR-R018 A shared reason is shown

> WHERE an enforcer names a shared reason, spottor SHALL show the text of that reason in the views.

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [ANCHOR-D011](../areas/ANCHOR.md#anchor-d011) Where the reason of a weaker enforcer is written
- **Terms:** `enforcer`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::requirement` (before:autonomous)
- **Enforced in:** test: `tests/view.rs::an_enforcer_naming_a_shared_reason_shows_its_text` (before:autonomous)

**Summary.**

A weaker enforcer may name a reason the spec holds once. A reader needs the reason itself, not its key, so the views show its text.

### <a id="anchor-r019"></a>ANCHOR-R019 A shared reason the spec lacks

> IF an enforcer names a shared reason that the spec does not hold, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [ANCHOR-D011](../areas/ANCHOR.md#anchor-d011) Where the reason of a weaker enforcer is written
- **Terms:** `enforcer`, `spec`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::reasons` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_weaker_enforcer_may_name_a_shared_reason_the_spec_holds` (before:autonomous)

**Summary.**

An enforcer naming a shared reason the spec lacks gives no reason at all, as after a typo. The check reports it, so a weaker enforcer always says why.

### <a id="anchor-r020"></a>ANCHOR-R020 Amend adds a shared reason

> WHEN an amend names a shared reason together with its text, spottor SHALL add that reason to the spec.

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [ANCHOR-D011](../areas/ANCHOR.md#anchor-d011) Where the reason of a weaker enforcer is written
- **Terms:** `amend`, `spec`, `spottor`
- **Implemented in:** `src/cli/commands/amend.rs::reword_reason` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::amend_rewords_an_enforcers_reason_and_adds_the_shared_reason_it_names` (before:autonomous)

**Summary.**

A shared reason is written once in the spec and named by many enforcers. Amend adds it in the write that first names it, with no hand edit.

### <a id="anchor-r021"></a>ANCHOR-R021 Marking a requirement built in part

> WHEN an author marks a requirement as built in part, spottor SHALL record what of its statement is not built.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D012](../areas/ANCHOR.md#anchor-d012) How a requirement built in part is marked
- **Terms:** `author`, `spottor`, `statement`
- **Implemented in:** `src/cli/commands/anchor.rs::run` (before:autonomous), `src/model/kinds.rs::Anchors` (before:autonomous), `src/anchor/mod.rs::build_of` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::the_note_of_what_is_not_built_stands_beside_an_implementation_anchor` (before:autonomous)

**Summary.**

A requirement whose code does part of its statement says in words what is left, beside its anchors, so that it is not read as done.

**Overview.**

`spottor anchor ID --unbuilt TEXT` writes `anchors.unbuilt`, and `--built` clears it. The note stands only beside an implementation anchor: `anchor` refuses it on a requirement with none, and refuses to remove the last implementation anchor while the note is there. It is not part of the meaning, so writing it moves no revision.

### <a id="anchor-r022"></a>ANCHOR-R022 Built in part is a warning

> IF an active requirement is built in part and its build is not deferred, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D012](../areas/ANCHOR.md#anchor-d012) How a requirement built in part is marked
- **Terms:** `defer`, `spottor`
- **Implemented in:** `src/anchor/checks.rs::anchors` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_requirement_built_in_part_is_a_warning_until_finished_or_deferred` (before:autonomous)

**Summary.**

A requirement built in part holds a push back under `check --deny-warnings` until the rest is built, or its build is put off with a reason.

**Overview.**

The warning is C013. A deferral of the build, held by the requirement or its area, holds it back, as it does for a requirement with no anchor (ANCHOR-R015).

- **Refers to:** [ANCHOR-R015](../areas/ANCHOR.md#anchor-r015) An active requirement is built or deferred

### <a id="anchor-r023"></a>ANCHOR-R023 Built in part is counted apart

> spottor SHALL count the requirements built in part apart from the built requirements.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D012](../areas/ANCHOR.md#anchor-d012) How a requirement built in part is marked
- **Terms:** `spottor`
- **Implemented in:** `src/anchor/mod.rs::<BuiltShare>::of` (before:autonomous), `src/anchor/mod.rs::<BuiltShare>::summary` (before:autonomous), `src/cli/commands/check.rs::run` (before:autonomous), `src/review/points.rs::area_built` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::the_share_counts_a_requirement_built_in_part_apart` (before:autonomous)

**Summary.**

The share of built requirements counts only those built in full, so that one built in part does not make the code look further along than it is.

**Overview.**

`check` prints "12 of 40 active requirements built (30%), 3 partly built, 25 planned", and in JSON `partly_built` beside `built` and `planned`. An area counts as built, for a deferral that waits on it, only once each of its active requirements is built in full.

### <a id="anchor-r024"></a>ANCHOR-R024 What is not built is shown

> WHERE a requirement is built in part, spottor SHALL show what of it is not built in the views.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [ANCHOR-D012](../areas/ANCHOR.md#anchor-d012) How a requirement built in part is marked
- **Terms:** `spottor`, `view`
- **Implemented in:** `src/view/show.rs::show` (before:autonomous), `src/view/show.rs::<Shown>::to_text` (before:autonomous), `src/view/pages.rs::requirement` (before:autonomous), `src/view/pages.rs::implemented` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::show_and_the_views_say_what_is_not_built` (before:autonomous)

**Summary.**

A reader of `show`, an area page or the trace table sees what of a requirement is still to build, next to what implements it.

**Overview.**

`show` prints "Built: in part; not built yet: TEXT" (`build` in JSON); an area page adds "Not built yet" under "Implemented in"; the trace table adds it to the cell of implementation anchors.

### <a id="anchor-r025"></a>ANCHOR-R025 The object format of the repository

> spottor SHALL hash anchored content in the object format of the repository.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content
- **Terms:** `anchor`, `content`, `spottor`
- **Implemented in:** `src/anchor/hash.rs::Format` (before:autonomous), `src/anchor/content.rs::object_format` (before:autonomous)
- **Enforced in:** test: `tests/hash.rs::a_sha256_repository_hashes_files_and_directories_as_git_does` (before:autonomous), test: `src/anchor/hash.rs::tests::the_empty_blob_and_tree_have_gits_sha256_ids` (before:autonomous)

**Summary.**

A repository made with SHA-256 names its objects with SHA-256, so its anchors hash the same way and git finds each reviewed content in its object store.

**Overview.**

The format is read from `extensions.objectFormat` in the config of the repository's common git directory, the one file git reads it from; with no setting it is SHA-1. A SHA-256 id has 64 hex digits, a SHA-1 id 40. Parts, files and directories hash in that format, and the parse cache is keyed by it. Keys git never reads, such as the fingerprint of a custom parser, stay SHA-1.

### <a id="anchor-r026"></a>ANCHOR-R026 Content as git would store it

> spottor SHALL hash each anchored file as git adds it, after its filters.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content
- **Terms:** `anchor`, `git`, `spottor`
- **Implemented in:** `src/anchor/content.rs::<Worktree<'a>>::blobs` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::hash_files` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::content` (before:autonomous)
- **Enforced in:** test: `tests/hash.rs::a_file_is_hashed_as_git_stores_it_after_its_filters` (before:autonomous)

**Summary.**

A file checked out with CRLF line endings or through Git LFS still has the content git stores, so its anchor matches git and drifts only when that content changes.

**Overview.**

Git hashes the files (`git hash-object --stdin-paths`), applying the line endings, `ident`, working-tree encoding and filter drivers that its settings and attributes call for. A part of a file is cut from that content; where the filters changed the bytes, the content is read back from git's object store. A symlink is hashed by spottor as its target. Where there is no git, a file's bytes are hashed as they are, since no filter can run.

## Decisions

### <a id="anchor-d003"></a>ANCHOR-D003 What happens when an anchored range no longer matches

> When a range does not match, its block is searched for in the file, and a block found once is reported as moved.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

What happens when a range of lines no longer hashes as it was reviewed. An edit above a range shifts it without touching it, so a mismatch may be a change to the anchored text or only a shift. Reporting every shift as drift makes noise; guessing wrongly hides a real change.

**Overview.**

An **anchor** ties a requirement to content, here a range of lines such as `src/lib.rs:40-62`, with a hash of those lines as they were reviewed. **Drift** is a change to anchored content since that review.

A file has no index of its lines: lines are found by counting newlines, and a byte offset moves just as a line number does (F21). So a range's place goes stale on any insert above it.

The same question comes up for a heading whose section moved, a symbol that was renamed, and a file that git saw renamed.

It touches:
- what `check` reports, and what `check --fix` may rewrite (F31: `check` alone writes nothing tracked);
- the selector in the code records;
- ranges in structured files, which a symbol or heading anchors more steadily (ANCHOR-D013).

**Detail.**

**Scenario.** `docs/policy.txt:40-52` is anchored. Someone adds a paragraph at the top, so the same twelve lines are at 47 to 59. Lines 40 to 52 then hash differently.

**Ways to tell a shift from a change.**
- Search the file for a block of the same length with the reviewed hash. Found once, the anchor has moved; found twice, it cannot be told which.
- Ask git: `git blame` or `git log -L` follow a range through history, line by line.
- Report the mismatch and let the reviewer judge.

```text
warning: ANCHOR-R009's anchor docs/policy.txt:40-52 has moved to docs/policy.txt:47-59
  `spottor check --fix` records the new place
```

**Hard cases.**
- **A block that appears twice**, such as a repeated license header: no search can say which one was meant.
- **A shift and an edit at once:** no block matches, so the anchor drifts, which is right.
- **Uncommitted edits:** git's history knows nothing about them, while a search of the file does.
- **A range in Rust code:** a symbol anchor would not have moved at all.

**Comparable tools.** Code review tools re-place a comment on later revisions by following the diff; `git log -L` follows a range through commits.

**Record.**

F21 (nikessel, 2026-11-23) asked for ranges of lines, and that text added before a range shift it without triggering it, perhaps by recording the offset. The facts gathered with it: a file has no index of its lines, and a byte offset moves as a line number does. Two ways to find a range again were weighed the same day: searching the file for the same block, and asking git.

The points raised with them: recording a new start line is a write, which `check` in a hook or in CI should not make; a block that appears twice cannot be placed without guessing; a range in a structured file is better anchored by its structure. F21 settled that `check` writes nothing tracked, and F31 (2026-11-24) made fixes a flag, `check --fix`. Draft SG-CONT-04.

- **Refers to:** [ANCHOR-D013](../areas/ANCHOR.md#anchor-d013) What an anchor selects; [ANCHOR-R006](../areas/ANCHOR.md#anchor-r006) A moved range is found; [ANCHOR-R007](../areas/ANCHOR.md#anchor-r007) Fix records the new place

**Question.** What does spottor do when an anchored range no longer matches its reviewed hash?

- **Option** `drift`: Report every mismatch as drift, and leave it to the reviewer to see that the text only moved.
  - **Gains:** Nothing to build and nothing guessed; every mismatch is seen by a person.
  - **Costs:** Each edit above a range makes a report that needs a review and a new range by hand; reviewers learn to wave drift through.
  - **Shape** (summary):

    ```text
    warning: the content of src/lib.rs:40-62 has changed since it was reviewed
    ```

- **Option** `git`: Follow the range through git's history, as `git log -L` does, to its current lines.
  - **Gains:** Git's line tracking handles a shift and a nearby edit together, and needs no search of spottor's own.
  - **Costs:** Slow on long histories, and blind to edits not yet committed; ties the check to git's history being present.
  - **Shape** (summary):

    ```text
    git log -L 40,62:src/lib.rs   ->   the range's lines at HEAD
    ```

- **Option** `search`: Search the file for a block with the reviewed hash. Found once, report the anchor as moved, and `check --fix` records the new place; found more than once, report drift.
  - **Gains:** An edit above a range is not reported as drift; works on uncommitted edits; one rule serves ranges, headings and parts.
  - **Costs:** A search of the file on every mismatch; a block that appears twice still drifts; a moved anchor needs a `check --fix` before it is quiet.
  - **Shape** (summary):

    ```text
    warning: anchor src/lib.rs:40-62 has moved to src/lib.rs:47-69 (fix with `check --fix`)
    ```


- **Chosen:** `search`. Because: An edit above a range moves it, and that is not drift.
- **Rejected:** `drift`. Because: An edit above a range would then make noise.
- **Rejected:** `git`. Because: The history of git costs too much to read on each check, and misses edits not yet committed.

### <a id="anchor-d004"></a>ANCHOR-D004 What a heading anchor selects

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`

**Summary.**

What content an anchor on a markdown heading covers. A heading is how a document is anchored by its structure, as a symbol anchors code (F14's privacy policy). Whether it covers the line or the text under it decides which edits drift it.

**Overview.**

An **anchor** ties a requirement to content with a hash, and **drift** is a change to that content since it was reviewed. A heading anchor is written `FILE#slug`, where the slug is made from the heading text as GitHub makes it (`## Check it` becomes `#check-it`).

A heading has a level (`#`, `##`, ...). Below it come text, and perhaps subheadings. The options differ in how much of that the hash covers.

It touches:
- documents governed by sections, such as guides and policies;
- moves: a renamed heading whose text is unchanged can be found again by its hash, as a moved range is (ANCHOR-D003);
- `which FILE:LINE`, which lists the anchors covering a line.

**Detail.**

**Scenario.** `guides/commands.md#check` is anchored.

```markdown
## check            <- the heading
Runs every check.   <- its text
### --fix           <- a subheading
Applies fixes.
## show             <- the next heading of the same level
```

Covering the heading line alone, a change to "Runs every check." does not drift it. Covering the section, it does, and so does a change to `--fix`'s text, since it lies inside.

**Hard cases.**
- **Repeated headings:** two `## Example` headings get the slugs `example` and `example-1`; reordering them swaps what each slug names.
- **A section that ends at the file's end:** it covers the rest of the file.
- **Overlap:** a requirement on `#check` and another on `#--fix` both drift on an edit to `--fix`'s text, which is right.
- **A heading in a code block** is not a heading.

**Comparable tools.** Markdown renderers and GitHub link to a heading by its slug, and treat a section as running to the next heading of the same or a higher level.

**Record.**

F14 (nikessel, 2026-11-23) gave the example of a privacy policy in markdown as content a requirement governs. F21's open points (2026-11-23) said a range in a structured file is better anchored by its structure. Draft SG-CONT-03 proposed heading anchors, marked for review, with a renamed heading whose section is unchanged treated as moved.

- **Refers to:** [ANCHOR-D013](../areas/ANCHOR.md#anchor-d013) What an anchor selects; [ANCHOR-D003](../areas/ANCHOR.md#anchor-d003) What happens when an anchored range no longer matches; [ANCHOR-R005](../areas/ANCHOR.md#anchor-r005) A heading selects its section; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "This is the structure anchor for documents (F14's privacy policy)."

**Question.** What does an anchor on a markdown heading select?

- **Option** `line`: The heading line alone.
  - **Gains:** Simple and stable: only a renamed heading drifts it; no rule for where a section ends.
  - **Costs:** The text under the heading can change freely without a report, which is what an anchor is for.
  - **Shape** (summary):

    ```text
    guides/commands.md#check   ->   "## check"
    ```

- **Option** `section`: The heading and the text below it, up to the next heading of the same or a higher level, subsections included.
  - **Gains:** A change to the text a reader means by "the section" drifts the anchor; a document is anchored by its parts as code is by its functions.
  - **Costs:** A long section with many subsections drifts on any edit in them; a section that ends at the file's end grows with every addition there.
  - **Shape** (summary):

    ```text
    guides/commands.md#check   ->   "## check" up to the next "## " or "# "
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A heading anchor selects the heading and the text up to the next heading of the same or a higher level.

- **Chosen:** `section`. Because: A document is read by sections, as code is read by functions.
- **Rejected:** `line`. Because: A change to the section would then not drift.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d005"></a>ANCHOR-D005 How a requirement records what implements and enforces it

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`, `construction`

**Summary.**

What a requirement records about the code that carries it out and what keeps it true. A reader wants to know whether a requirement is built and how sure it is to hold: a type that makes the fault impossible says more than a test, and a test more than a person reading the code.

**Overview.**

An **anchor** ties a requirement to content with a hash, so changes are reported. An **enforcer** is what keeps a requirement true: a type, a lint, a test, or a person's inspection.

Two things can be recorded:
- **What implements it:** the code that does what the statement says.
- **What enforces it:** the thing that would fail if that code broke.

They may be the same code (a type that is both), or apart (a function and its test).

It touches:
- the share of built requirements (ANCHOR-R013) and the warning for one not built (ANCHOR-R015);
- the reason a weaker enforcer gives (ANCHOR-R014);
- drift, since a changed test is as much a change as changed code;
- the trace table in the views.

**Detail.**

**The shape on a requirement:**

```json
"enforcers": [{"class": "test", "why_not_stronger": "…"}],
"anchors": {
  "implementation": ["src/anchor/drift.rs::status"],
  "enforcer": [{"class": "test", "selector": "tests/anchor.rs::a_changed_file_drifts"}]
}
```

**Classes, strongest first:**
- **construction:** the shape of the code leaves no way to write the wrong state;
- **analysis:** a lint or a static check;
- **test:** a test fails if the code breaks;
- **inspection:** a person reads it.

**Hard cases.**
- **A type that is both:** a newtype that cannot hold a bad value implements and enforces at once.
- **A requirement with no test yet:** built, but enforced only on paper.
- **Measured properties:** speed, size, or a model run against the code; 0.6.0 had classes for them.

**Comparable tools.** DO-178C and similar standards trace each requirement to code and to tests separately. OpenFastTrack traces requirements to implementation and test artefacts as distinct kinds. toulmin 0.6.0 kept six enforcer kinds, each planned or held.

**Record.**

Draft SG-CONT-05 kept this from toulmin 0.6.0, minus its measurement classes, which SG-GRND-01 dropped with measurements as grounds since no item of the old spec used them. Session 1, batch 1 listed "enforcers" among the old tool's groups: each rule names what holds it true, and the tally says how far the code has come.

- **Refers to:** [NEED-007](../needs.md#need-007) A reader can tell built from planned; [ANCHOR-R013](../areas/ANCHOR.md#anchor-r013) Built against planned; [ANCHOR-R014](../areas/ANCHOR.md#anchor-r014) A weaker enforcer says why; [ANCHOR-R015](../areas/ANCHOR.md#anchor-r015) An active requirement is built or deferred

**Question.** How does a requirement record what implements it and what keeps it true?

- **Option** `classes`: Two lists of anchors: implementation, and enforcers, each enforcer tagged with a class from construction to inspection; a weaker class says why no stronger one serves.
  - **Gains:** A reader sees how sure each requirement is to hold; a type or a lint counts as much as it proves; enforcers drift like code.
  - **Costs:** Four classes to learn and a reason to write for each weaker one; a listed class can be left without an anchor unless something checks it.
  - **Shape** (summary):

    ```json
    "anchors": {"implementation": ["src/x.rs::f"], "enforcer": [{"class": "test", "selector": "tests/x.rs::t"}]}
    ```

- **Option** `measured`: The classes, plus those of 0.6.0 for a model and a measurement, each enforcer planned or held.
  - **Gains:** Speed, size and model checks are named for what they are; a planned enforcer shows what is still to come.
  - **Costs:** More classes and a state for each, which no requirement of the old spec used; a measurement is a test in practice.
  - **Shape** (summary):

    ```json
    "enforcer": [{"class": "measurement", "selector": "benches/check.rs::large_spec", "upkeep": "planned"}]
    ```

- **Option** `tests`: Implementation anchors and the tests that cover them, with no classes.
  - **Gains:** One idea everyone knows; nothing to grade; the trace is code to test.
  - **Costs:** A type that makes the fault impossible, or a lint, does not count; a requirement no test can reach looks unenforced.
  - **Shape** (summary):

    ```json
    "anchors": {"implementation": ["src/x.rs::f"], "tests": ["tests/x.rs::t"]}
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A requirement anchors what implements it and, apart from that, what enforces it, in classes from construction to inspection.

- **Chosen:** `classes`. Because: A reader then knows how sure each requirement is to hold.
- **Rejected:** `measured`. Because: No item of the old spec used them, and a measurement or a model run is enforced as a test.
- **Rejected:** `tests`. Because: A type that makes a fault impossible is stronger than a test.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d006"></a>ANCHOR-D006 How a spec says which content must be governed

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content file`, `govern`, `spec`

**Summary.**

How spottor notices content that no item governs. Anchors run from items to content, so a file nobody anchored is silent: new code can grow outside the spec with nothing to say so (NEED-013).

**Overview.**

An item **governs** content when it says what the content does or holds, so that a change to either is reported against the other. A requirement governs content through its anchors. A **content file** is any file of the repository outside the spec.

The spec must say where governing is expected: not every file of a repository is product (fixtures, notes, generated files).

It touches:
- the configuration, `spottor.toml`, and how it says where governing is expected;
- the warning for a file that no item governs (ANCHOR-R008);
- which files the scan for spec ids reads (ANCHOR-D007);
- `which`, which leads from a file to its items.

**Detail.**

**The shape of a list in the configuration:**

```toml
[govern]
dirs = ["src", "tests"]
exclude = { "tests/fixtures/**" = "Inputs of tests, not product." }
```

**Scenarios.**
- Someone adds `src/cache.rs` and anchors nothing to it. With governed directories, `check` warns at once and names the file.
- The same file under a line-count budget: the code grows, and the warning comes only once the lines per built requirement pass the budget, without naming the file.

**Hard cases.**
- **A repository with no spec of its code yet**, or a spec of documents only: nothing is listed, and nothing is reported.
- **A file covered by a part anchor:** one function anchored makes the whole file governed, so the rest of it can grow unseen.
- **Directories that are not product:** each exclusion needs a reason, which is work, and a written record.

**Comparable tools.** toulmin 0.6.0 named code roots with a `root` command and fenced them once every file was anchored or excluded, with a budget of code lines per implemented requirement that warned when passed.

**Record.**

F19 (nikessel, 2026-11-23): any directory, with configuration that cascades. Session 1, batch 1, question 2 offered, for the old group "spec and code in step", to keep drift but drop the fences and density budgets. Draft SG-CONT-06 proposed a list of governed directories in `spottor.toml`, marked for review, as a replacement for 0.6.0's `root` command and its line-count baselines.

- **Refers to:** [NEED-013](../needs.md#need-013) Nothing goes unspecified unnoticed; [ANCHOR-R008](../areas/ANCHOR.md#anchor-r008) Ungoverned files are warnings

**Question.** How does a spec say which content files an item must govern?

- **Option** `baseline`: Fenced code roots with a budget of code lines per built requirement, as toulmin 0.6.0 had; passing the budget warns.
  - **Gains:** Catches code that grows faster than the spec without anchoring every file; a team tunes the budget.
  - **Costs:** A count hides which file is new; the budget has to be tuned, and raised with a reason when the code honestly grows.
  - **Shape** (summary):

    ```text
    warning: src/ holds 412 lines per built requirement, over the baseline of 350
    ```

- **Option** `config`: The configuration names the directories a spec governs; every content file in them is governed by an item, or excluded with a reason, or `check` warns.
  - **Gains:** A new file that nobody governs is named at once; the list is plain configuration that a review can read.
  - **Costs:** Every file in a governed directory has to be anchored or excluded with a reason; one anchored part makes a whole file count as governed.
  - **Shape** (summary):

    ```toml
    [govern]
    dirs = ["src"]
    exclude = { "src/generated/**" = "Written by the build." }
    ```

- **Option** `none`: No fences: drift is reported for anchored content, and nothing is said about content no item governs.
  - **Gains:** Nothing to configure or exclude; a spec can cover what matters and ignore the rest.
  - **Costs:** Code outside the spec grows unseen, which is what NEED-013 asks to prevent.

<details><summary>The choice, which no human has seen yet</summary>

> The configuration names the directories a spec governs, and each content file in them is governed or excluded with a reason.

- **Chosen:** `config`. Because: A new file that nobody governs then shows at once.
- **Rejected:** `baseline`. Because: A count hides which file is new.
- **Rejected:** `none`. Because: A file that no item governs would then grow with nobody to see it.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d007"></a>ANCHOR-D007 Whether content files may name spec items by id

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content file`, `id`, `spec`

**Summary.**

Whether a content file, such as code or a document, may name spec items by their ids: a comment `// LANG-R003: ...`, or a test named after a requirement. Such a link helps a reader without the tool, and goes stale when the item changes and the comment does not.

**Overview.**

A **content file** is a file of the repository other than the spec's own files (F26). An **anchor** points a requirement at content with a hash, so a change is reported. Links therefore run from the spec to the content.

Someone editing `ears.rs` wants to know which items govern it (NEED-014). Two ways lead there: the file says so in a comment, or a command answers (`spottor which src/lang/ears.rs:120`).

An id never changes meaning (F18: a change of meaning gets a new id), and a retired id is kept as a tombstone, a record of what became of it. So spottor can tell whether an id written somewhere is live, retired or unknown.

It touches:
- which files are read for ids, and the exceptions they need;
- `which` (ANCHOR-D008);
- the record of code modes (AUTO-D015), which cannot live in the source if ids do not.

**Detail.**

**Scenarios.**
- LANG-R003 is retired and replaced by LANG-R020, or its anchor moves to another function. A comment keeps saying LANG-R003, and nothing tells the reader.
- A reviewer on GitHub, without spottor, reads a function and sees no hint that it is specified at all.

**Exceptions any reading of files for ids needs.** Tests build small specs of their own whose ids match by chance; guides and format documents show ids as examples; drafts and notes discuss items by id.

```toml
[govern]
ids_allowed = { "tests/**" = "Tests build specs of their own.", "guides/**" = "The guides show ids as examples." }
```

**Hard cases.**
- **An id inside a string or a log message**, such as a help text that shows `MODEL-R001` as an example.
- **A live id whose requirement was reworded:** a check of ids alone passes it.
- **A changelog line** "fixes STORE-R009": useful to a reader, and the same case in a document.

**Comparable tools.** toulmin 0.6.0 made a spec id in any file its language profiles read an error, except in an examples directory. OpenFastTrack and StrictDoc put requirement ids into source comments and check that each names a real requirement. Regulated projects often name tests after requirement ids.

**Lock-in.** Allowing ids and refusing them later means removing every id written in the meantime.

**Record.**

toulmin 0.6.0 refused spec ids in the code it read. nikessel widened anchors to any file (F14, F21) and asked that whoever changes content finds the spec about it (NEED-014). Draft SG-CONT-07, marked for review, kept the rule from 0.6.0 and named the case against it.

The blind brief RV-ANCHOR-D007 (2026-11-26) set out three options: allow ids freely, allow them checked, or refuse them. The option of checked ids had not been weighed before the brief.

The review pass after the build found that the scan reads fewer files than "a content file" says, and left that to nikessel as a question of its own.

- **Refers to:** [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it; [ANCHOR-D008](../areas/ANCHOR.md#anchor-d008) How a person gets from a file to its items; [ANCHOR-R009](../areas/ANCHOR.md#anchor-r009) No spec id in content; [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Against: a comment naming the requirement helps a reader without the tool."

**Question.** May a content file name spec items by their ids?

- **Option** `allow`: Content may name any id, and spottor ignores them.
  - **Gains:** A reader without spottor sees the link; nothing to configure or build.
  - **Costs:** A stale id goes unseen; the link lives in two places that can disagree; an agent may scatter ids through the code.
  - **Shape** (summary):

    ```rust
    // LANG-R003: an off-pattern statement is an error
    ```

- **Option** `ban`: A spec id in a content file is an error; paths that need ids are listed in the configuration, each with a reason; `which` leads from a file to its items.
  - **Gains:** One place for links, so nothing in the code goes stale; code stays free of ids.
  - **Costs:** A reader without spottor sees nothing; exceptions to keep for tests, guides and docs; which files the scan reads is a choice of its own.
  - **Shape** (summary):

    ```text
    error[C007]: src/lang/ears.rs holds the spec id LANG-R003 (first on line 41)
    ```

- **Option** `checked`: Content may name ids, and `check` reports one that is retired or unknown, and could report one whose item does not anchor that file.
  - **Gains:** Readable in plain code and kept honest, as OpenFastTrack and StrictDoc do; the tombstones make the check cheap.
  - **Costs:** Still two places for one link; a new check to build and tune for ids in strings and logs; a live id whose requirement was reworded passes.
  - **Shape** (summary):

    ```text
    warning: src/lang/ears.rs:41 names LANG-R003, which was retired for LANG-R020
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A spec id written in a content file is an error, and the way from a file to its items is a command.

- **Chosen:** `ban`. Because: Links run from the spec to the content, and an id in code goes stale unseen.
- **Rejected:** `allow`. Because: A comment that names a requirement goes stale without a check.
- **Rejected:** `checked`. Because: A live id still passes the check when its requirement changes, and the link would be kept twice.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d008"></a>ANCHOR-D008 How a person gets from a file to its items

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `govern`

**Summary.**

How someone about to change a file finds the items that govern it (NEED-014). Anchors run from the spec to the content, so the file itself does not say which requirements bear on it.

**Overview.**

An item **governs** content when it says what the content does or holds; a requirement does so through its **anchors**, which point at content with a hash. Spec ids are kept out of content files (ANCHOR-D007).

The person may be a developer or an agent, about to edit a function, a document or a configuration. What they need: which requirements and decisions a change here touches, and what each one does here (implements, enforces).

The hard case is a file that no item governs yet: a new file, or one beside governed code. There is nothing to list, though the items of its neighbours are likely the ones that matter.

**Detail.**

**Shapes.**

```text
$ spottor which src/anchor/drift.rs:120
ANCHOR-R003  implementation  src/anchor/drift.rs::status      (lines 88-131)
ANCHOR-R012  implementation  src/anchor/drift.rs::reviewed_diff

$ spottor which src/anchor/new_file.rs
no item governs src/anchor/new_file.rs; the items of the files beside it:
ANCHOR-R003 ...
```

**Hard cases.**
- **A line inside a part:** only the anchors covering that line should be listed.
- **A file at the root:** its neighbours may be the whole repository, and the list everything.
- **A directory anchor:** every file below it is governed by it.

**Comparable tools.** `git blame` leads from a line to its commit; OpenFastTrack and StrictDoc lead from code to requirements through the ids in comments; toulmin 0.6.0 had a `which` command that listed the items anchoring a file, or the areas anchoring code beside it.

**Record.**

toulmin 0.6.0 had `which`. Draft SG-CONT-08 proposed `which FILE[:LINE]`, with neighbours for an ungoverned file. The blind brief on ANCHOR-D007 framed two ways to learn which items govern a file: a comment in it, or a command.

- **Refers to:** [NEED-014](../needs.md#need-014) Whoever changes content finds the spec about it; [ANCHOR-D007](../areas/ANCHOR.md#anchor-d007) Whether content files may name spec items by id; [ANCHOR-R010](../areas/ANCHOR.md#anchor-r010) From a file to its items; [ANCHOR-R011](../areas/ANCHOR.md#anchor-r011) From a file to its neighbours

**Question.** How does someone about to change a file find the items that govern it?

- **Option** `comments`: The file says so: a comment names the items that govern it.
  - **Gains:** Any reader, on any host, sees the link where the code is.
  - **Costs:** The comment goes stale when the item is retired or its anchor moves; the link lives in two places.
  - **Shape** (summary):

    ```rust
    // governed by ANCHOR-R003, ANCHOR-R012
    ```

- **Option** `none`: No command: a person searches the spec files for the path.
  - **Gains:** Nothing to build; `grep` over the spec works everywhere.
  - **Costs:** A search finds paths, not lines inside parts, and nothing for a file no item names; the selector syntax has to be known.
  - **Shape** (summary):

    ```text
    grep -r "src/anchor/drift.rs" docs/spec/
    ```

- **Option** `which`: A command takes a file, or a file and a line, and lists the items that govern it and what each does there; for a file with none, the items of the files beside it.
  - **Gains:** A person or agent sees the spec about any file before editing it, with nothing written in the file.
  - **Costs:** It needs spottor at hand; a reader on a code host sees nothing; neighbours can be a long list.
  - **Shape** (summary):

    ```text
    spottor which src/anchor/drift.rs:120
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A command lists the items that govern a file or a line, and for a file with none, the items of the files beside it.

- **Chosen:** `which`. Because: A person who changes content then sees the spec about it.
- **Rejected:** `comments`. Because: Spec ids are kept out of content files, so the way from a file to its items has to be outside the file.
- **Rejected:** `none`. Because: The way from code to the spec would need a search.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d009"></a>ANCHOR-D009 What a drift report shows

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `drift`, `git`

**Summary.**

What a reviewer is shown when anchored content has drifted. A hash says only that something changed; to judge whether the requirement still holds, the reviewer needs to see what.

**Overview.**

**Drift** is a change to anchored content since it was last reviewed. An **anchor** holds the hash of the content as reviewed, which is git's blob or tree hash (ANCHOR-D015). So git's object store may still hold the reviewed content under that hash, if it was staged, committed or written there.

The reviewer then reads the change, decides whether the requirement still holds, and re-reviews the anchor or fixes the code.

It touches:
- `check`'s output, which can grow long;
- what is written to git's object store when an anchor is reviewed;
- directory anchors, whose reviewed content is a tree of many files.

**Detail.**

**Shapes.**

```text
warning[C001]: the content of src/anchor/which.rs::run has changed since it was reviewed
  --- reviewed
  +++ current
  @@ -12,3 +12,4 @@
  -    let line = None;
  +    let line = arg.line;
```

or, with the hash alone:

```text
warning[C001]: the content of src/anchor/which.rs::run has changed (3fa9c1e0 -> 7b21d4aa)
```

**Hard cases.**
- **The reviewed content is gone:** it was never staged or committed, or `git gc` collected it, or this is a fresh clone.
- **A directory:** the report has to say which files changed, and diff each.
- **A large change:** a diff of hundreds of lines buries the rest of the report, so it needs a limit.

**Comparable tools.** Code review tools always show the diff; toulmin 0.6.0 looked for the reviewed content in the project's history.

**Record.**

Draft SG-CONT-09 raised the question, marked for review, noting that the reviewed content is usually still in git's object store, since its hash is git's. toulmin 0.6.0 had looked for it in the project's history.

- **Refers to:** [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [ANCHOR-R012](../areas/ANCHOR.md#anchor-r012) The diff of a drift

**Question.** What does a drift report show the reviewer?

- **Option** `diff`: Where git holds the reviewed content, the report shows the diff from it to the current content.
  - **Gains:** The reviewer sees the change at once; git's hash is already the key, so nothing new is stored.
  - **Costs:** Only where git holds the content: a fresh clone or a collected object gives no diff; long output needs a limit.
  - **Shape** (summary):

    ```text
    drift: src/x.rs::run   -    let line = None;   +    let line = arg.line;
    ```

- **Option** `hash`: The report says that the hash moved, with the old and new hash.
  - **Gains:** Short and the same in every clone; nothing depends on git's object store.
  - **Costs:** The reviewer has to find the change alone, in history or by memory.
  - **Shape** (summary):

    ```text
    drift: src/x.rs::run  3fa9c1e0 -> 7b21d4aa
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Where git holds the reviewed content, the drift report shows the diff from it to the current content.

- **Chosen:** `diff`. Because: A reviewer needs to see what changed, and the hash is already the key in git.
- **Rejected:** `hash`. Because: The reviewer then has to search for the change alone.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="anchor-d010"></a>ANCHOR-D010 How code records are stored and named

> The code records of a spec are kept in one file, keyed by selector.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `code record`, `selector`, `spec`

**Summary.**

Where spottor keeps the record of each piece of anchored code, and how requirements name it. Two requirements can anchor the same code, and the code's mode belongs to the code (AUTO-D015), so the hash and the mode are held once per piece of code and requirements point at them.

**Overview.**

An **anchor** ties a requirement to content, such as `src/cli/commands/check.rs::run`, by a **selector**: the path of a file with an optional part of it. A **code record** holds what spottor keeps about that piece of code: the hash it was reviewed at, and the **mode** it was written at (how much the agent decided).

When the question was put, 56 of 543 anchored selectors were named by more than one requirement, and `check.rs::run` by seven. Each needs one record.

It touches:
- the requirement files, which name the records;
- `check --fix`, which rewrites a selector when its code moves;
- `anchor --remove`, and what happens to a record nobody names;
- merges, when two branches add records at once.

**Detail.**

**The two shapes.** Keyed by selector, in one file at the spec root:

```json
// code.json
{"src/cli/commands/check.rs::run": {"hash": "cc8ece28…", "mode": "autonomous"}}
// a requirement
"anchors": {"implementation": ["src/cli/commands/check.rs::run"]}
```

A file per record, named by an id:

```json
// code/CODE-041.json
{"selector": "src/cli/commands/check.rs::run", "hash": "cc8ece28…", "mode": "autonomous"}
// a requirement
"anchors": {"implementation": ["CODE-041"]}
```

**Hard cases.**
- **A move:** `check --fix` finds a part at a new place. Keyed by selector, the key and each requirement naming it are rewritten; by id, one field of one file.
- **A merge:** two branches each add a record. Keys that are selectors only collide when both anchor the same code; ids numbered in sequence collide whenever both add one.
- **Reading a requirement:** a selector says where the code is; an id has to be looked up.
- **History:** git keeps the history of either file; who linked the code is in the requirement's write.
- **A record nobody names**, left by a removed anchor, and a selector with no record, left by a hand edit.

**Record.**

Written for the design of context (2026-11-26), after nikessel ruled that the code mode belongs to the code (AUTO-D015). The plan named selector keys against `CODE-NNN` ids, and the part on AUTO and ANCHOR in `docs/drafts/context-writing.md` listed the two options. The count of shared selectors was taken from this spec when AUTO-D009 was put again.

- **Refers to:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [ANCHOR-R016](../areas/ANCHOR.md#anchor-r016) Code with no record; [ANCHOR-R017](../areas/ANCHOR.md#anchor-r017) A record no requirement names; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote

**Question.** Where are the code records of a spec kept, and how do requirements name them?

- **Option** `file`: One file at the spec root, `code.json`, keyed by selector; requirements name the selector.
  - **Gains:** A requirement says where its code is; no ids to renumber on a merge; a move rewrites one key and the requirements that name it.
  - **Costs:** One file that every anchoring touches, so concurrent branches edit the same file; a move touches several requirement files.
  - **Shape** (summary):

    ```json
    code.json: {"src/x.rs::f": {"hash": "…", "mode": "autonomous"}}
    ```

- **Option** `ids`: A file for each record, named by an id such as `CODE-041`, which requirements cite.
  - **Gains:** A move rewrites one field of one file; records live like items, one file each, with no shared file to conflict on.
  - **Costs:** A requirement names code by an id a reader has to look up; ids numbered on two branches collide and need renumbering.
  - **Shape** (summary):

    ```json
    code/CODE-041.json: {"selector": "src/x.rs::f", "hash": "…", "mode": "autonomous"}
    ```


- **Chosen:** `file`. Because: Requirement files stay readable, no ids are renumbered on a merge, and a fix rewrites one key and the requirements that name it.
- **Rejected:** `ids`. Because: Requirements would name code by an id a reader has to look up, and the ids would collide across branches.

### <a id="anchor-d011"></a>ANCHOR-D011 Where the reason of a weaker enforcer is written

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it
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

- **Refers to:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it; [ANCHOR-R014](../areas/ANCHOR.md#anchor-r014) A weaker enforcer says why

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

### <a id="anchor-d012"></a>ANCHOR-D012 How a requirement built in part is marked

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-27 status at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `anchor`, `defer`, `rest`

**Summary.**

How spottor tells a requirement whose code does all its statement says from one whose code does only part. An **anchor** ties a requirement to the code that implements it, and any implementation anchor counts the requirement as built, so a requirement built in part reads as done.

**Overview.**

A requirement is **built** once it has an implementation anchor, and **planned** while it has none; an active requirement with no anchor and no deferral of its build is a warning (ANCHOR-R015), and `check` prints the share of built requirements (ANCHOR-R013). Nothing tells a requirement whose code does all of it from one whose code does a little.

The gap is real in this spec: nine rulings said more than the code held (gix, an index, fixtures per diagnostic), and the area writers found requirements worded wider than their code, in MODEL, REVIEW, CLI, LANG and VIEW.

It touches the requirement file, `anchor`, `check`, the share, the views, the guides, and a **deferral** (an act put off to a point, with a reason).

**Detail.**

**Scenarios.**
- A requirement says spottor hashes with the repository's object format and git's filters; the code hashes with SHA-1 and no filters. It is anchored, so it counts as built.
- An agent builds most of a requirement in one session and the rest in the next. Between the two, `check` should say what is left.
- The rest waits on a question to the human; the gap should stay visible without failing every push.

**What has to hold.** The mark says what is missing, in words; it can be cleared when the rest is built; `check --deny-warnings`, which this project runs before a push, stops on it unless the build is deferred; the share does not count it as built.

**Shapes.**

```json
"anchors": {"implementation": ["src/anchor/hash.rs"],
            "unbuilt": "git's filters are not applied."}
```

```sh
spottor anchor ANCHOR-R002 --impl src/anchor/hash.rs --unbuilt "git's filters are not applied."
spottor anchor ANCHOR-R002 --built
```

**Record.**

Asked by nikessel in batch 1 of the queue (2026-11-27), answering question 2 (rulings that claim more than the code holds): "update the guidance for the tool to say always to fully implement a requirement. Otherwise, we need some way to mark it as partially implemented ... figure out a good place to put it such that we can easily flag requirements that have not been fully written." The options were drawn up then.

- **Refers to:** [ANCHOR-R013](../areas/ANCHOR.md#anchor-r013) Built against planned; [ANCHOR-R015](../areas/ANCHOR.md#anchor-r015) An active requirement is built or deferred; [NEED-007](../needs.md#need-007) A reader can tell built from planned

**Question.** How should a requirement be marked when the code anchored to it does only part of what it says?

- **Option** `defer`: A deferral of the build on the anchored requirement, its reason saying what is missing.
  - **Gains:** No new field: the deferral holds the act, the reason and the point it comes back at.
  - **Costs:** The requirement still counts as built, and nothing warns once the deferral is gone, so the gap is visible only while it is deferred.
  - **Shape** (summary):

    ```sh
    spottor defer ANCHOR-R002 --act build --until 2027-01-25 --reason "git's filters are not applied."
    ```

- **Option** `narrow`: No mark: narrow the statement to what the anchored code holds, and keep the rest as a finding or a question.
  - **Gains:** Every requirement says only what holds; nothing new to read or keep.
  - **Costs:** A ruling then reads as less than its choice, and the rest lives outside the spec's checks.
  - **Shape** (summary):

    ```text
    spottor SHALL hash each anchored file with the blob hash of git.   (SHA-1 only)
    ```

- **Option** `note`: A note on the requirement's anchors saying what is not built; `check` warns until it is cleared or the build is deferred, and the share counts it apart.
  - **Gains:** The gap is said in words beside the code that exists; a deferral of the build holds it back as it does a requirement with no anchor; nothing else in the item changes.
  - **Costs:** A field that lives outside the requirement's meaning, so changing it does not bring back what cites the requirement; it is only as true as its author keeps it.
  - **Shape** (summary):

    ```json
    "anchors": {"implementation": ["src/x.rs"], "unbuilt": "What is not built yet."}
    ```

- **Option** `split`: Split the requirement: one for what the anchored code holds, which is built, and a new one for the rest, which is planned.
  - **Gains:** No new field or status: each requirement is built or planned, and the warning for a planned one covers the rest.
  - **Costs:** Statements are cut along the line of what code happens to exist; the parts are merged again once all is built; a ruling cited by one requirement is then cited by two.
  - **Shape** (summary):

    ```text
    ANCHOR-R002 (built) + ANCHOR-R021 (planned: the rest)
    ```

- **Option** `status`: A status in the requirement's lifecycle, such as `partial`, between active and built, with a reason.
  - **Gains:** It shows wherever the status shows, and a filter by status finds every one.
  - **Costs:** The lifecycle says whether a requirement is in force, not how far its code is; a status change is a write that every view and count of statuses has to learn.
  - **Shape** (summary):

    ```json
    "status": {"partial": {"since": "2026-11-27", "unbuilt": "What is not built yet."}}
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A requirement built in part keeps a note on its anchors of what is not built. Check warns about it until the rest is built or its build is deferred.

- **Chosen:** `note`. Because: It says what is missing where the anchors are. The warning holds a push back, with no change to the lifecycle or the statement.
- **Rejected:** `defer`. Because: The requirement would still count as built, and nothing would warn about what is missing once its deferral came back.
- **Rejected:** `narrow`. Because: It records the choices as less than they were, and nikessel asked for a mark on what is not built instead.
- **Rejected:** `split`. Because: A statement is split by the state of the code, and the two are merged again once the rest is built.
- **Rejected:** `status`. Because: The lifecycle says whether a requirement holds, and a second meaning in it would join two questions in one field.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): nikessel asked for a way to mark a requirement that is not built in full and left its design to the agent.

</details>

### <a id="anchor-d013"></a>ANCHOR-D013 What an anchor selects

> An anchor selects a directory, a file, some lines or a named part of a file.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`

**Summary.**

What an **anchor** can point at. An anchor ties a requirement to the content that implements or enforces it, with a hash of that content, so a change on either side is reported. What it can select decides which content a spec can govern at all, and how closely a report says what changed.

**Overview.**

A **content file** is any file of the repository outside the spec's own files (F26): code, a document, a configuration. **Drift** is a change to anchored content since it was last reviewed.

The question is one of grain:
- A whole file works for any type, but an edit anywhere in a large file drifts every requirement anchored to it.
- A named part, such as a Rust function, drifts only when that part changes, but needs a parser for each language.
- A line range works in any text file, but moves when lines above it change.
- A document has no functions; a privacy policy is read by sections (F14).

It touches the selector syntax and `check --fix`, which rewrites selectors; the parsers (the PARSE area) and headings (ANCHOR-D004); what happens to a range that moved (ANCHOR-D003); and NEED-015, which asks that any content can be governed. How the anchors of one item are hashed together is a question of its own (ANCHOR-D014).

**Detail.**

**The shapes a selector could take:**

```text
guides/                         a directory, with everything below it
docs/privacy.md                 a whole file
src/lib.rs:40-62                a range of lines
src/lang/ears.rs::parse         a named part: a Rust symbol
guides/commands.md#check        a markdown heading and its section
```

**Hard cases.**
- **A file with no parser**, such as YAML or SQL: only the whole file or a range can select part of it, and a range shifts when lines above it change.
- **Generated files or images:** only a directory or a whole file can govern them.
- **A name that holds `#` or `:`** collides with the syntax for headings and ranges.

**Comparable tools.** toulmin 0.6.0 anchored Rust by symbol and every other file only whole, by its bytes. OpenFastTrack and StrictDoc go the other way: the source names the requirement in a comment, and the tool checks the comment, so the grain is wherever the comment sits.

**Effort.** Each kind of selector needs its own resolver, its own relocation when it moves, and its own line in `which`. Directories need git's tree hash (ANCHOR-D015).

**Record.**

F14 (nikessel, 2026-11-23): anchors to any file, widened the same day from code to content, with a privacy policy met by a markdown file as the example. F21 (nikessel, 2026-11-23) asked for ranges of lines, and noted that 0.6.0 anchored other files only whole. F28 (2026-11-23 and 24) asked for directory anchors, always recursive as a git tree is.

Session 1, batch 1, question 2 offered narrower reaches for the old group "spec and code in step": Rust only, a real profile boundary, or text anchors only (a file plus a mark in it), whatever the language. Draft SG-CONT-01 gathered these.

It was first ruled together with how an item's anchors combine, as ANCHOR-D001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code; [ANCHOR-D003](../areas/ANCHOR.md#anchor-d003) What happens when an anchored range no longer matches; [ANCHOR-D004](../areas/ANCHOR.md#anchor-d004) What a heading anchor selects; [ANCHOR-D001](../areas/ANCHOR.md#anchor-d001) What an anchor selects (retired); [ANCHOR-D014](../areas/ANCHOR.md#anchor-d014) How the anchors of one item are hashed together; [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content

**Question.** What may an anchor select?

- **Option** `four`: Four kinds: a directory, a file, a range of lines, or a named part of a file (a Rust symbol, a markdown heading).
  - **Gains:** Any content can be governed at the grain that fits it, and a report names the one anchor that changed.
  - **Costs:** Four resolvers, four ways to move, and a selector syntax whose `#` and `:` collide with some file names; a named part needs a parser for its language.
  - **Shape** (summary):

    ```text
    guides/   docs/privacy.md   src/lib.rs:40-62   src/x.rs::parse   guides/a.md#check
    ```

- **Option** `marks`: Text anchors only: a mark written into any file opens and closes the anchored text, whatever the language.
  - **Gains:** One kind for every language, with no parser and no relocation: the mark moves with the text.
  - **Costs:** Every governed file carries marks the spec owns; a mark can be deleted or copied by hand; generated files and directories cannot hold one.
  - **Shape** (summary):

    ```text
    # spottor:begin parse-rules ... # spottor:end parse-rules
    ```

- **Option** `symbols`: Named parts only: a symbol in code, a heading in a document, each through a parser.
  - **Gains:** Every anchor survives edits around it with no search, and each drifts only when its own part changes; one kind to build.
  - **Costs:** Content with no parser, a directory, or a whole document cannot be governed; each new language needs a parser first.
  - **Shape** (summary):

    ```text
    src/lang/ears.rs::parse   guides/commands.md#check
    ```

- **Option** `whole`: Rust symbols, and every other file whole, as toulmin 0.6.0 did.
  - **Gains:** Two kinds, both proven in 0.6.0; no ranges to relocate; a whole file needs no parser.
  - **Costs:** A long document drifts as a whole on any edit; a directory has to be listed file by file; a privacy policy cannot be governed by section.
  - **Shape** (summary):

    ```text
    src/lang/ears.rs::parse   docs/privacy.md
    ```


- **Chosen:** `four`. Because: A report then names the anchor that changed, and a document or a directory can be governed whole.
- **Rejected:** `marks`. Because: It writes the spec into the content, and content that cannot hold a mark cannot be governed.
- **Rejected:** `symbols`. Because: A document or a whole directory could then not be governed.
- **Rejected:** `whole`. Because: It cannot govern a section of a document or a directory, which the reach to any content asks for.

### <a id="anchor-d014"></a>ANCHOR-D014 How the anchors of one item are hashed together

> The anchors of an item form a tree, with a hash for each anchor and one for the item.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`

**Summary.**

How the hashes of an item's several anchors add up. One item may anchor any mix of directories, files and parts, and a drift report can name each anchor that changed, give one hash that says whether anything changed, or do both.

**Overview.**

An **anchor** ties a requirement to content by a selector and a hash (ANCHOR-D013); **drift** is a change to anchored content since it was last reviewed. A requirement often has several anchors: a function, the test that enforces it, a section of a guide.

Two things are wanted from their hashes:
- a report that names the anchor that changed, so a reviewer reads one diff, not all of them;
- one value for the whole item, so a reader or a program can tell at once whether anything changed.

A hash per anchor gives the first, a hash over the union gives the second. Git's tree object holds a hash per entry and has a hash of its own, so it gives both (ANCHOR-D015).

It touches the stored form of the reviewed hashes (ANCHOR-D016), the drift report (ANCHOR-D009) and F28, which asked that anchors compose.

**Detail.**

**Scenario.** ANCHOR-R003 is anchored to `src/anchor/drift.rs::report`, to `tests/anchor.rs` and to the heading `guides/commands.md#check`. Someone edits the guide.
- One hash per anchor: the report names the heading, and the other two stay quiet.
- One hash over the union: the report says the item drifted, and the reviewer has to look through all three.
- A tree: the entry for the heading differs, and so does the item's own hash.

**Shape.**

```text
tree  4b825d...   ANCHOR-R003
  blob  e69de2...   src/anchor/drift.rs::report
  blob  9daeaf...   tests/anchor.rs
  blob  1f0a33...   guides/commands.md#check
```

**Hard cases.**
- **Order.** A union hash changes when the anchors are listed in another order unless they are sorted; a tree sorts its entries by name.
- **An anchor added or removed** changes the item's hash, though no content changed.

**Record.**

F28 (nikessel, 2026-11-23 and 24) asked for anchors that compose: one item may anchor any mix of directories, files and parts. Session 1, batch 4, question 2 (2026-11-24) asked how an item's anchors combine, with three options: one hash over the union, one per anchor, or both. nikessel answered both, and described it as a git tree, one entry for each anchor.

It was first ruled together with what an anchor selects, as ANCHOR-D001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [ANCHOR-D001](../areas/ANCHOR.md#anchor-d001) What an anchor selects (retired); [ANCHOR-D009](../areas/ANCHOR.md#anchor-d009) What a drift report shows; [ANCHOR-D013](../areas/ANCHOR.md#anchor-d013) What an anchor selects; [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [ANCHOR-D016](../areas/ANCHOR.md#anchor-d016) Where the reviewed hash of an anchor is kept

**Question.** How are the anchors of one item hashed together?

- **Option** `each`: One hash for each anchor, and nothing for the item as a whole.
  - **Gains:** Each report names the anchor that changed; nothing to build beyond the anchors' own hashes.
  - **Costs:** Whether an item changed at all is read only by comparing every anchor in turn, and no single value stands for the item.
- **Option** `tree`: The anchors of an item form a git tree, one entry each: a hash for each anchor, and the tree's hash for the item.
  - **Gains:** A report names the one anchor that changed, and the tree's hash compares the whole item at once, in a form git can read.
  - **Costs:** A tree to build for every item, with entry names drawn from selectors; adding or removing an anchor changes the item's hash.
  - **Shape** (summary):

    ```text
    tree <item>   blob <anchor 1>   blob <anchor 2>
    ```

- **Option** `union`: One hash over the union of the item's anchored content, and no hash for each anchor.
  - **Gains:** One short value per item, cheap to store and to compare.
  - **Costs:** A report says only that the item drifted, so a reviewer reads every anchor to find which one changed.

- **Chosen:** `tree`. Because: A report then names the anchor that changed, and one hash still says whether the item changed at all.
- **Rejected:** `each`. Because: No one value would say whether the item changed, so a reader would compare every anchor in turn.
- **Rejected:** `union`. Because: A report could then not say which anchor changed.

### <a id="anchor-d015"></a>ANCHOR-D015 Which hash an anchor holds for its content

> Content is hashed with the blob and tree hashes of git.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `blob`, `content`, `git`

**Summary.**

Which hash an anchor holds for its content. The hash is what makes drift visible: spottor keeps the hash of the content as it was reviewed, and reports drift when the content hashes differently. The choice decides who else can check the hash and where the reviewed content can be found again.

**Overview.**

An **anchor** ties a requirement to content (a directory, a file or a part of a file) by a selector and a hash. **Drift** is any change to anchored content since it was last reviewed.

A hash of one's own can be fitted to the task: hash tokens, so a reformat is no drift; keep it short. Git's hashes, the blob hash of a file's bytes and the tree hash of a directory, are known to every tool that reads git, and git's object store may already hold the content behind them.

It touches:
- the stored form of every anchor's hash, and where the reviewed one is kept (ANCHOR-D016);
- the diff a drift report can show (ANCHOR-D009), which needs the reviewed content found by its hash;
- the parsers, whose normal form of a Rust part decides which edits drift it.

**Detail.**

**The shapes.**

```text
git blob:  sha1("blob <len>\0" + bytes)       same id as `git hash-object FILE`
git tree:  sha1("tree <len>\0" + entries)     same id as `git rev-parse HEAD:guides`
own:       blake3(tokens)[..8]                 a fingerprint only spottor knows
```

**Hard cases.**
- **A part of a file** has no object in git. A git-style blob hash of the part's bytes still lets spottor store and later find it, but git never made it.
- **Git's filters** (line endings, `ident`, Git LFS) mean the bytes on disk and the bytes git hashes can differ, so a hash of the file on disk need not equal git's unless the filters are applied.
- **SHA-256.** Git can run with SHA-256 object ids, and is moving towards it as a default; a tool on git's hashes has to follow.
- **A reformat.** A blob hash changes on any byte. A token hash ignores formatting, so a reformat is not drift.

**Comparable tools.** toulmin 0.6.0 held its own short blake3 fingerprint over tokens or bytes, in a seal with the requirement's revision. Git LFS and git-annex keep their own ids for content, with git's ids beside them.

**Record.**

F28 (nikessel, 2026-11-23, refined 2026-11-24) raised whether anchors use git's hashes where git has them, and what that would take: a part of a file hashed with git's blob algorithm through gix's low-level crates; both SHA-1 and SHA-256, since git is moving to SHA-256; git's filters applied, so a hash equals git's byte for byte. Draft SG-CONT-02 listed these and marked them ruled.

Built in full on 2026-11-27, after nikessel's answer of that day to batch 1 (build what each ruling says): the repository's object format, SHA-1 or SHA-256 (ANCHOR-R025), and the hash git would store after its filters (ANCHOR-R026). Value judgments by the agent: spottor's own code hashes, with `sha2` for SHA-256, not gix (VIEW-D006 is still open); git itself runs the filters (`git hash-object`); without git, raw bytes are hashed, since no filter can run.

It was first ruled together with where the reviewed hash is kept, as ANCHOR-D002, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-021](../needs.md#need-021) A spec is usable without the tool; [ANCHOR-D009](../areas/ANCHOR.md#anchor-d009) What a drift report shows; [ANCHOR-D002](../areas/ANCHOR.md#anchor-d002) How anchored content is hashed (retired); [ANCHOR-D016](../areas/ANCHOR.md#anchor-d016) Where the reviewed hash of an anchor is kept

**Question.** Which hash does an anchor hold for its content?

- **Option** `git`: Git's blob and tree hashes: a directory by its tree hash, a file by its blob hash, a part by the blob hash of its bytes.
  - **Gains:** Any program that reads git can check a hash, and git's object store may already hold the reviewed content, which a diff needs.
  - **Costs:** Any byte changes the hash, so a reformat drifts; SHA-256 and git's filters have to be followed to stay equal to git; a hash is 40 or 64 hex digits.
- **Option** `own`: A hash of spottor's own, such as a short fingerprint over tokens, held with the requirement.
  - **Gains:** Fitted to the task: a token hash ignores a reformat, the value is short, and it does not depend on git's choice of algorithm or filters.
  - **Costs:** Nothing else can check it or find content by it, so a diff needs another way to the reviewed text; a directory needs a scheme of its own.

- **Chosen:** `git`. Because: Any program that reads git can then check a hash, with no tool of its own.
- **Rejected:** `own`. Because: Nothing else could check it, and the reviewed content could not be found in git by it.

### <a id="anchor-d016"></a>ANCHOR-D016 Where the reviewed hash of an anchor is kept

> The reviewed hash of an anchor is held in the committed spec files.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`, `spec file`

**Summary.**

Where spottor keeps the hash of anchored content as it was last reviewed, against which drift is found. Kept in the committed spec, it travels with every clone and shows in a diff; kept in an index of spottor's own, the spec files stay quiet but a clone starts with nothing.

**Overview.**

**Drift** is a change to anchored content since it was last reviewed, found by comparing the content's hash (ANCHOR-D015) with the **reviewed hash**, the one recorded when someone last confirmed the requirement still holds.

Two hashes are in play: the reviewed one, which changes only on a review, and the current one, which spottor works out on each run. Working out the current hash of a large directory costs time, so spottor may keep the current hashes in an **index** of its own, rebuilt when it cannot be read (STORE-D006).

The question is where the reviewed one lives: with the spec, committed and shared, or with the current ones in the index.

It touches the code records, which hold each selector's reviewed hash (ANCHOR-D010), what a clone or a CI job can check, and what a review changes in a diff.

**Detail.**

**Scenario.** An author reviews ANCHOR-R003 after a change to `src/anchor/drift.rs` and pushes. A CI job clones the repository and runs `check`.
- In the spec: the clone holds the reviewed hash, so CI finds no drift, and the review shows in the pull request as a changed hash.
- In the index: the clone has no index, so CI has nothing to compare with until the index is built, and the review leaves no trace in the commit.

**Shape**, in the spec's code records:

```json
"src/anchor/drift.rs::report": {"hash": "9daeaf...", "reviewed": "2026-11-27"}
```

**Hard cases.**
- **Two branches review the same anchor:** a hash in a committed file conflicts in a merge, and git shows it.
- **An index lost or out of date** must be rebuilt from the content, and is never the only record of what was reviewed.

**Record.**

Session 1, batch 6, question 1 (2026-11-24) asked where the reviewed hash lives: in the committed spec files, with spottor's own index holding only current hashes, or both in the index. Question 2 put the index in the git directory. Draft SG-CONT-02 listed these and marked them ruled.

It was first ruled together with which hash an anchor holds, as ANCHOR-D002, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [ANCHOR-D002](../areas/ANCHOR.md#anchor-d002) How anchored content is hashed (retired); [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named; [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches

**Question.** Where is the hash of an anchor's content, as it was last reviewed, kept?

- **Option** `index`: Both the reviewed and the current hashes are held in spottor's own index, outside the committed files.
  - **Gains:** Reviews leave the spec files alone, so they make no diff and no merge conflict.
  - **Costs:** A clone or a CI job starts with no reviewed hash, so it cannot check drift, and what was reviewed is lost with the index.
- **Option** `spec`: The reviewed hash is held in the committed spec files; spottor's own index holds only current hashes.
  - **Gains:** A clone carries what was reviewed, so CI checks drift with no state of its own, and a review shows in the diff.
  - **Costs:** Every review writes a committed file, and two branches that review the same anchor conflict in a merge.
  - **Shape** (summary):

    ```text
    docs/spec/<name>/code.json      reviewed hashes (committed)
    .git/spottor/index              current hashes (rebuilt)
    ```


- **Chosen:** `spec`. Because: CI then finds what was reviewed in the repository, and a review is part of the history.
- **Rejected:** `index`. Because: CI could then not check drift, and what was reviewed would not be shared.

## Questions

### <a id="anchor-q001"></a>ANCHOR-Q001 Which files the scan for spec ids reads

> Which files does spottor read when it looks for spec ids outside the spec?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A spec id written in a content file is an error (ANCHOR-D007, ANCHOR-R009), but spottor reads only some files for ids. Which files it reads sets what the rule costs: read too few and an id in new code goes unseen; read every file and every repository's notes and drafts must be listed as exceptions.

**Overview.**

A **content file** is any file of the repository outside the spec (F26). The scan counts only ids the spec has given (live, retired or moved), as whole words. `[govern] ids_allowed` lists paths that may hold ids, each with a reason. A **governed directory** is one listed in `[govern] dirs`, where every file must be governed by an item or excluded.

spottor reads the files under governed directories and every file a live requirement anchors, skipping the spec and `ids_allowed`. In this repository no directory is governed, so only anchored files are read. Outside them, 18 drafts under `docs/drafts/`, two data files under `tools/convert/` and `src/review/text.rs` (help examples) hold given ids and pass.

**Suggested:** code. It catches ids in unanchored code, as 0.6.0 did, and leaves notes and drafts alone; here it needs one exception, for `src/review/text.rs`.

**Why you:** it sets how far a rule about your repository reaches, and which of your files must carry exceptions.

**Detail.**

**Scenarios.**
- A new Python file nobody has anchored yet holds `# implements STORE-R009`. This is the case the rule exists for.
- A changelog line "fixes STORE-R009": the same case in a document, and useful to its reader.
- `docs/drafts/least-confident.md` names 65 ids while items are discussed.

**Hard cases.**
- **Code files with no parser**, such as shell scripts, YAML or SQL: under `code` they pass unless anchored.
- **Adding a parser** for a language widens the scan under `code` at once.
- **Under `anchored`**, an id in a file appears as an error the moment someone anchors the file, far from when it was written.

**Effort.** Each option changes `scan` in `src/anchor/govern.rs` and a test, plus new `ids_allowed` entries in this repository's `spottor.toml` for `every` (at least 21 files) or `code` (one).

**Record.**

Found by the fidelity review after the build (2026-11-25): the decision says any content file, but the scan reads only governed directories and anchored files. The reviewers left it to nikessel as RV-RULE-03 (`docs/drafts/review/03-rulings-a.md`), since reading every file would need exceptions only nikessel should choose. toulmin 0.6.0 scanned every file its Rust profile read, anywhere, except folders listed as id examples, and did not read markdown. Checked against the code on 2026-11-26: the finding holds; the counts of files are this repository's.

- **Refers to:** [ANCHOR-D007](../areas/ANCHOR.md#anchor-d007) Whether content files may name spec items by id; [ANCHOR-R009](../areas/ANCHOR.md#anchor-r009) No spec id in content; [ANCHOR-D006](../areas/ANCHOR.md#anchor-d006) How a spec says which content must be governed

- **Option** `anchored`: Governed directories and anchored files only: the files the spec has claimed. ANCHOR-R009 is reworded to say so.
  - **Gains:** No noise from notes and drafts; a team chooses how wide the rule reaches by governing directories.
  - **Costs:** Where nothing is governed, an unanchored file is never read, so an id in new code goes unseen until someone anchors the file.
  - **Shape** (summary):

    ```text
    IF a governed or anchored content file holds a spec id, THEN spottor SHALL report an error.
    ```

- **Option** `code`: Code files anywhere, plus anchored files: every file of a type a parser reads as code (`.rs`, and each extension with a custom parser), and anything anchored.
  - **Gains:** Catches ids in code comments across the repository without touching prose, as 0.6.0 did.
  - **Costs:** Scripts, YAML and SQL pass unless anchored; adding a parser widens the rule; help texts with example ids need exceptions.
  - **Shape** (summary):

    ```toml
    ids_allowed = { "src/review/text.rs" = "Help messages show ids as examples." }
    ```

- **Option** `every`: Every content file: all files outside the spec, minus `ids_allowed`.
  - **Gains:** The rule means what it says, and an id has no place to hide.
  - **Costs:** Every repository with notes, drafts or a changelog must list them with reasons before `check` passes; here at least 21 files at once; a changelog naming a fix's requirement is an error.
  - **Shape** (summary):

    ```toml
    ids_allowed = { "docs/drafts/**" = "Notes that discuss items.", "tools/convert/data/**" = "Data of the converter." }
    ```


- **Answer:** open

### <a id="anchor-q002"></a>ANCHOR-Q002 When a listed enforcer class with no anchor is reported

> When does spottor report an enforcer class that a requirement lists but has no anchor for?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A requirement lists how it is enforced, and anchors the code and the enforcers that exist. Nothing compares the two, so a requirement can be built, pass every check, and never get the test it promised. Reporting it at the wrong time makes noise on every requirement still being built.

**Overview.**

An **enforcer** keeps a requirement true, in classes from construction (the shape of the code leaves no way to write the wrong state) through analysis and test to inspection. A requirement lists its classes in `enforcers`, and holds `anchors.implementation` and `anchors.enforcer`, each enforcer anchor tagged with a class.

spottor reports a weaker class with no reason, and an enforcer anchor of an unlisted class (C005, ANCHOR-R014), and an active requirement with no anchor at all (C008, ANCHOR-R015). It does not report a listed class with no anchor, and accepts a class listed twice. In this spec all 171 active requirements are built and every listed class has an anchor, so such a check would fire nowhere here.

**Suggested:** built. It catches the gap when it matters, as 0.6.0 did and as F43's strict defaults lean, and is silent while a requirement is only planned.

**Why you:** it sets what "done" means for a requirement, and how much noise you accept while one is built.

**Detail.**

**Scenario.**
1. `spottor new requirement ... --enforcer "test:Files are read at run time."` lists `test`, and the requirement is made active.
2. `spottor anchor CORE-R004 --impl src/parse.rs::parse` anchors the code; C008 is satisfied.
3. No test is ever anchored.

**Timing.** An active requirement not yet built has no anchors, so a check on every listed class would fire beside C008 on each one. A write that adds an error is refused, so at error level such a check would refuse making a requirement active before its test exists. A deferral of the build holds back the warnings about building.

**Built and counted.** A requirement counts as built once it has an implementation anchor (ANCHOR-R013), but any anchor satisfies C008, so one with only an enforcer anchor is neither warned nor counted.

**Effort.** `built` or `with-c008` is one function in the anchor checks and a test; refusing duplicates is a load check or a set type, with no change to the file format.

**Record.**

Found by the invalid-states review after the build (2026-11-25, finding 11): a listed class can stay unanchored, and a class can be listed twice. The reviewers left the timing to nikessel as RV-RULE-12 (`docs/drafts/review/04-rulings-b.md`). toulmin 0.6.0 warned when an implemented requirement's enforcer was still planned. Checked against the code on 2026-11-26: the finding holds; the count of requirements grew from 138 to 171.

- **Refers to:** [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it; [ANCHOR-R013](../areas/ANCHOR.md#anchor-r013) Built against planned; [ANCHOR-R014](../areas/ANCHOR.md#anchor-r014) A weaker enforcer says why; [ANCHOR-R015](../areas/ANCHOR.md#anchor-r015) An active requirement is built or deferred

- **Option** `built`: Once built: a requirement with an implementation anchor is reported for each listed class with no anchor of that class, in a new warning that a deferral holds back. A class listed twice does not load.
  - **Gains:** Catches the scenario when it matters, as 0.6.0 did; silent while a requirement is only planned.
  - **Costs:** A new diagnostic code; a requirement built in two steps, code first and test in the next commit, warns in between.
  - **Shape** (summary):

    ```text
    warning: CORE-R004 is built, but lists the enforcer class test with no test anchored
    ```

- **Option** `never`: Never: `enforcers` states the plan and its reasons, and the anchors show what exists. A class listed twice is harmless.
  - **Gains:** No new check and no noise while building; nothing to refuse.
  - **Costs:** A requirement can be built and pass every check without the test its spec promised; the trace table shows the gap only to a reader who looks.
- **Option** `with-c008`: Folded into C008: an active requirement whose build is not deferred is reported for each listed class with no anchor, as well as for having no anchor at all.
  - **Gains:** One code for "not fully built"; one deferral silences both.
  - **Costs:** C008 fires until the last enforcer is anchored, which is noisier during a build; ANCHOR-R015 says "no anchor" and needs rewording.
  - **Shape** (summary):

    ```text
    warning[C008]: CORE-R004 has no anchor of the listed class test, and its build is not deferred
    ```


- **Answer:** open

### <a id="anchor-q003"></a>ANCHOR-Q003 How the reviewed content behind a drift diff is kept

> How does spottor keep the reviewed content of an anchor, so that a later drift report can still show the diff?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A drift report shows the diff from the reviewed content where git holds it (ANCHOR-R012). spottor writes that content into git's object store, but nothing keeps it there: `git gc` can collect it, a clone never has it, and a directory's files are not written at all. Drift is still found; the diff is lost.

**Overview.**

**Drift** is a change to anchored content since its review. The reviewed hash is git's blob or tree id (ANCHOR-D015).

When it anchors or reviews, `spottor anchor` writes the reviewed content with `git hash-object -w`: the bytes of a file or a part, or the tree objects of a directory, not its files. These loose objects are reachable from no commit or ref. Two ways lose the diff:
- **A directory reviewed with its edits unstaged:** git never had the old files, so a later report says only "changed guides/commands.md".
- **`git gc`**, which git also runs by itself, deletes unreachable loose objects older than two weeks by default; a fresh clone never had them. Then no diff shows at all, for directories and parts alike.

This spec has one directory record (`guides/`, GUIDE-R002) and 617 records of parts.

**Suggested:** ref. One ref keeps every reviewed content safe from `gc` for as long as its anchor lives, with one piece of state instead of thousands.

**Why you:** it decides whether spottor writes refs into your repository, a choice no decision covers.

**Detail.**

**Hard cases.**
- **Pushing:** a ref in `refs/spottor/` is local unless pushed, so a clone, CI or a colleague still has no diff unless the ref travels with the spec.
- **Removal and `move`:** whatever keeps the content has to drop it when the anchor goes, or `gc` never frees it.
- **Parts:** a Rust symbol's text is never an object of any commit, so only something spottor writes can keep it.
- **Size:** a large directory reviewed often writes many objects; they are shared with git's when the files were committed.

**Shapes.**

```text
ref per anchor:  refs/spottor/anchors/GUIDE-R002/1  ->  tree 9f2c…
one ref:         refs/spottor/reviewed  ->  commit  ->  tree { <hash> -> object, ... }
```

**Effort.** `blobs` is a few lines in `keep`. A ref needs cleanup on anchor removal and on `move`. `history` replaces `held_tree` and `held_blob` with a search of the log.

**Record.**

Found by the fidelity review after the build (2026-11-25, finding 31): a directory anchor keeps only tree ids, and git may collect the objects. The reviewers left it to nikessel as RV-FMT-04 (`docs/drafts/review/05-format.md`), since keeping objects from `gc` needs refs, which no decision covers; a ref per anchor was the reviewer's idea. F28 (2026-11-24) put spottor's own state in the git directory, never pushed, and named Git LFS, git-annex and rerere as tools that keep state there. toulmin 0.6.0 looked for reviewed content in the project's history. Checked against the code on 2026-11-26: the finding holds, and the reviewed hashes have since moved to `code.json`. The test of ANCHOR-R012 commits its files before anchoring, so it covers neither way of losing the diff.

- **Refers to:** [ANCHOR-R012](../areas/ANCHOR.md#anchor-r012) The diff of a drift; [ANCHOR-D009](../areas/ANCHOR.md#anchor-d009) What a drift report shows; [ANCHOR-D015](../areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content

- **Option** `blobs`: Also write the blob of every file in an anchored directory, still as loose objects.
  - **Gains:** A small change with no format change; the diff works for reviews of unstaged work.
  - **Costs:** The objects are still unreachable, so `gc` and clones lose them as before; a large directory writes many objects on each review.
- **Option** `history`: Search the history, as 0.6.0 did: find the commit in which the path had the reviewed id, and diff against it.
  - **Gains:** Works in any clone for committed content, with no state of spottor's own.
  - **Costs:** Slow on long histories; finds nothing for uncommitted reviews or after a squash merge; never covers parts, whose text is no file in any commit.
  - **Shape** (summary):

    ```text
    git log --format=%H -- guides/   ->   the first commit whose guides/ tree is 9f2c…
    ```

- **Option** `loose`: Loose objects only, while git keeps them: the tree objects of a directory and the bytes of a file or part; otherwise name the changed files, or show no diff.
  - **Gains:** Nothing to build, no refs to maintain, nothing new in the repository.
  - **Costs:** A review of unstaged work never yields a file diff, and after a `gc` or in a clone no diff at all; the reviewer searches alone, which ANCHOR-D009 set out to avoid.
- **Option** `ref`: One ref, `refs/spottor/reviewed`, pointing at a commit whose tree holds every reviewed object, rewritten on each anchor or review.
  - **Gains:** `gc` keeps everything, parts included, with one ref to maintain; pushing one ref shares the diffs with a clone.
  - **Costs:** Each anchor or review writes a new tree and commit over all reviewed objects; still local unless pushed; a design of spottor's own, with no tool to copy.
  - **Shape** (summary):

    ```text
    refs/spottor/reviewed  ->  commit  ->  tree of every reviewed blob and tree
    ```

- **Option** `ref-each`: A git ref per anchor, pointing at its reviewed content with the files, moved on each review and deleted with the anchor.
  - **Gains:** `gc` keeps what a ref points at, so the diff lasts as long as the anchor, for parts too.
  - **Costs:** Thousands of refs in a large spec, each to keep in step; local unless pushed, so a clone has no diff.
  - **Shape** (summary):

    ```text
    refs/spottor/anchors/GUIDE-R002/1  ->  tree 9f2c…
    ```


- **Answer:** open

### <a id="anchor-q004"></a>ANCHOR-Q004 What ANCHOR-R001 promises an author can anchor

> What should the requirement on anchoring promise, given that only a requirement holds anchors and some file names cannot be selected whole?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

ANCHOR-R001 says an author can anchor an item to any part of a content file. Two parts of that do not hold: only a requirement can hold anchors, and a file whose name holds `#` or `:` cannot be anchored whole or by lines. Either the statement narrows or the tool widens.

**Overview.**

An **anchor** points a requirement at content by a **selector**: a path with an optional part, such as `src/x.rs::f`, `docs/a.md#intro` or `src/x.rs:10-20`. A **content file** is any file outside the spec.

`spottor anchor` refuses a decision or a need ("only a requirement has anchors"), and no decision says other kinds may anchor. The selector reads `::` as a part, then the last `#` as a heading, then the last `:` as a range, so `notes#1.md` parses as a heading of `notes` and `a:b.txt` as a bad range. A part inside such a file works (`a#b.rs::f`), and so does a directory above it.

No file of this repository has such a name.

**Suggested:** narrow. The decisions never asked for more, and a directory or part covers the rare name.

**Why you:** it decides whether a statement is cut to fit the tool or the tool grows to fit it.

**Detail.**

**Hard cases.**
- **Decisions about code.** A decision such as "the hashes of git" bears on `hash.rs`, but reaches it only through the requirements that cite it.
- **A file named `C#.md` or `12:30.log`.** Under `narrow` it is governed through its directory; under `escape` it is written with a quoted or escaped path.
- **The `lint:` form:** selectors also reach lint settings in `Cargo.toml`, which the statement does not mention either.

**Effort.** `narrow` is a new statement superseding ANCHOR-R001. `escape` adds a quoting rule to the selector parser and to `check --fix`, which writes selectors. `any-item` puts anchors on every kind, with checks for drift, `which` and code records over all of them.

**Record.**

Found by the review pass after the build (2026-11-25) and listed in `docs/drafts/least-confident.md` among statements that claim more than their decisions. No brief was written for it. Checked against the code on 2026-11-26: `requirement_id` in `src/cli/commands/anchor.rs` refuses other kinds, and `Target::parse` reads `#` and `:` as above.

- **Refers to:** [ANCHOR-R001](../areas/ANCHOR.md#anchor-r001) What an anchor selects; [ANCHOR-D013](../areas/ANCHOR.md#anchor-d013) What an anchor selects; [ANCHOR-D005](../areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it

- **Option** `any-item`: Keep "an item": let decisions and other kinds hold anchors, and add the escape.
  - **Gains:** A decision can point at the code it shapes, and the statement holds as written.
  - **Costs:** Drift, `which`, code records and the views have to handle anchors on every kind; ANCHOR-D005's classes fit only requirements.
  - **Shape** (summary):

    ```text
    spottor anchor ANCHOR-D002 --impl src/anchor/hash.rs
    ```

- **Option** `escape`: Reword to a requirement, and add an escape to the selector syntax so any file name can be selected.
  - **Gains:** Any file can be anchored whole or by lines, as the statement promises.
  - **Costs:** A quoting rule in the parser and in every place that writes selectors, for names no file here has.
  - **Shape** (summary):

    ```text
    "notes#1.md"   "logs/12:30.log":5-9
    ```

- **Option** `narrow`: Reword ANCHOR-R001 to a requirement and the four kinds of selector; a name that holds `#` or `:` is governed through a directory or a part.
  - **Gains:** The statement says what holds, with no code to change; nothing the decisions asked for is lost.
  - **Costs:** A file with such a name cannot be anchored whole or by lines; a decision still reaches code only through requirements.
  - **Shape** (summary):

    ```text
    spottor SHALL let an author anchor a requirement to a directory, a file, a range of lines or a named part of a file.
    ```


- **Answer:** open

## Retired

- <a id="anchor-d001"></a>ANCHOR-D001 What an anchor selects: retired 2026-11-27 (split into ANCHOR-D013 and ANCHOR-D014)
- <a id="anchor-d002"></a>ANCHOR-D002 How anchored content is hashed: retired 2026-11-27 (split into ANCHOR-D015 and ANCHOR-D016)
