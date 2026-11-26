# STORE: Storage

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How a spec is held in files, read, written, locked and configured.

- **Risk:** low
- **May depend on:** [MODEL](../areas/MODEL.md) Item model
- **Autonomy:** default options:human_first, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | applies |
| [DIM-002](../needs.md#dim-002) Concurrent runs | applies |
| [DIM-003](../needs.md#dim-003) Malformed files | applies |

## Requirements

### <a id="store-r001"></a>STORE-R001 Atomic writes

> spottor SHALL write each spec file through a temporary file that it renames over the old one.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec
- **Cites:** [STORE-D002](../areas/STORE.md#store-d002) Writes as git does them
- **Terms:** `spec file`, `spottor`
- **Implemented in:** `src/store/atomic.rs::write_atomic` (autonomous), `src/store/atomic.rs::write_with` (autonomous)
- **Enforced in:** test: `src/store/atomic.rs::tests::a_write_cut_before_the_rename_leaves_the_old_file` (autonomous), test: `src/store/atomic.rs::tests::a_write_cut_after_the_rename_leaves_the_new_file` (autonomous), test: `src/store/atomic.rs::tests::a_whole_write_replaces_the_file` (autonomous)

### <a id="store-r002"></a>STORE-R002 One writer at a time

> WHILE another run holds the write lock, spottor SHALL refuse a write with a message that names the lock.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec
- **Cites:** [STORE-D002](../areas/STORE.md#store-d002) Writes as git does them
- **Terms:** `spottor`, `write lock`
- **Implemented in:** `src/store/lock.rs::<LockGuard>::acquire` (autonomous)
- **Enforced in:** test: `src/store/lock.rs::tests::a_second_lock_is_refused_naming_the_lock` (autonomous), test: `tests/transaction.rs::a_write_while_the_lock_is_held_is_refused_at_once` (autonomous), test: `src/store/lock.rs::tests::a_lock_whose_holder_has_not_yet_written_its_pid_is_held_not_stale` (autonomous)

### <a id="store-r003"></a>STORE-R003 A stale lock is reported

> IF the write lock outlives its run, THEN spottor SHALL report how to remove it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec
- **Cites:** [STORE-D002](../areas/STORE.md#store-d002) Writes as git does them
- **Terms:** `spottor`, `write lock`
- **Implemented in:** `src/store/lock.rs::<LockGuard>::acquire` (autonomous)
- **Enforced in:** test: `src/store/lock.rs::tests::a_stale_lock_is_reported_with_how_to_remove_it` (autonomous)

### <a id="store-r004"></a>STORE-R004 A malformed file is never loaded

> IF a spec file is malformed, THEN spottor SHALL report it without loading any part of it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-020](../needs.md#need-020) A check never passes on a misread file
- **Cites:** [STORE-D008](../areas/STORE.md#store-d008) Hand edits are allowed and checked
- **Terms:** `spec file`, `spottor`
- **Implemented in:** `src/store/load.rs::<Reader<'_>>::parse` (autonomous), `src/store/load.rs::unknown_fields` (autonomous)
- **Enforced in:** test: `tests/store.rs::a_malformed_file_is_reported_with_its_path_and_none_of_it_loads` (autonomous), test: `tests/store.rs::a_file_with_an_unknown_field_is_malformed` (autonomous), test: `tests/store.rs::a_file_of_the_wrong_shape_is_malformed` (autonomous), test: `tests/commands.rs::a_write_that_would_change_a_file_that_does_not_read_is_refused` (autonomous), test: `tests/commands.rs::fmt_keeps_the_dictionary_of_an_area_whose_area_file_does_not_read` (autonomous), test: `tests/commands.rs::fmt_keeps_a_retired_item_whose_id_is_also_live` (autonomous), test: `tests/model_checks.rs::a_file_a_raw_check_stops_is_also_malformed_so_allowing_the_check_cannot_hide_it` (autonomous)

### <a id="store-r005"></a>STORE-R005 Canonical form is checked

> IF a spec file is not in canonical form, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [STORE-D001](../areas/STORE.md#store-d001) JSON, one file for each item
- **Terms:** `canonical form`, `spec file`, `spottor`
- **Implemented in:** `src/store/load.rs::canonical_diagnostics` (autonomous)
- **Enforced in:** test: `tests/store.rs::a_non_canonical_file_is_reported_until_rewritten_canonically` (autonomous), test: `tests/cli.rs::a_non_canonical_file_is_a_warning_and_fmt_rewrites_it` (autonomous)

### <a id="store-r006"></a>STORE-R006 Canonical form on request

> spottor SHALL let an author rewrite each spec file into canonical form.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [STORE-D001](../areas/STORE.md#store-d001) JSON, one file for each item
- **Terms:** `author`, `canonical form`, `spec file`, `spottor`
- **Implemented in:** `src/cli/commands/fmt.rs::run` (autonomous), `src/store/canonical.rs::to_canonical` (autonomous)
- **Enforced in:** test: `tests/cli.rs::a_non_canonical_file_is_a_warning_and_fmt_rewrites_it` (autonomous), test: `tests/store.rs::canonical_files_have_two_space_indent_and_a_final_newline` (autonomous)

### <a id="store-r007"></a>STORE-R007 A newer format is refused

> IF a spec records a format version newer than the binary reads, THEN spottor SHALL refuse to read it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-023](../needs.md#need-023) An upgrade never silently breaks a spec
- **Cites:** [STORE-D003](../areas/STORE.md#store-d003) A version record and migrations
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/store/load.rs::load` (autonomous), `src/store/load.rs::written_version` (autonomous)
- **Enforced in:** test: `tests/store.rs::a_spec_in_a_newer_format_is_refused_with_a_clear_message` (autonomous)

### <a id="store-r008"></a>STORE-R008 The configuration cascades

> spottor SHALL read each key of its configuration from the nearest configuration file that sets it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D009](../areas/STORE.md#store-d009) The configuration and its keys
- **Terms:** `spottor`
- **Implemented in:** `src/store/config.rs::<Config>::load` (autonomous), `src/store/config.rs::merge` (autonomous)
- **Enforced in:** test: `src/store/config.rs::tests::nearer_files_override_key_by_key` (autonomous), test: `src/store/config.rs::tests::the_root_file_may_live_in_dot_config_but_not_both` (autonomous), test: `tests/cli.rs::the_nearer_configuration_applies_whatever_path_names_the_spec` (autonomous)

### <a id="store-r009"></a>STORE-R009 Each spec below the run

> spottor SHALL check each spec inside the directory where it runs.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D010](../areas/STORE.md#store-d010) A run finds the spec around it
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/store/repo.rs::<Repo>::find_specs` (autonomous)
- **Enforced in:** test: `src/store/repo.rs::tests::specs_are_found_at_or_below_the_start` (autonomous)

### <a id="store-r010"></a>STORE-R010 The lock is in the git directory

> spottor SHALL keep its write lock in the git directory.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D006](../areas/STORE.md#store-d006) The lock and the index live in the git directory
- **Terms:** `git`, `spottor`, `write lock`
- **Implemented in:** `src/store/repo.rs::<Repo>::state_dir` (autonomous), `docs/format.md` (autonomous), `src/store/repo.rs::<Repo>::lock_path` (autonomous), `src/store/repo.rs::<Repo>::discover` (autonomous)
- **Enforced in:** test: `src/store/repo.rs::tests::a_linked_worktree_uses_its_own_git_dir` (autonomous)

### <a id="store-r011"></a>STORE-R011 A file for each item

> spottor SHALL hold each item in a file of its own.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [STORE-D005](../areas/STORE.md#store-d005) The layout of a spec
- **Terms:** `spottor`
- **Implemented in:** `src/store/layout.rs::item_path` (autonomous), `src/store/save.rs::render` (autonomous)
- **Enforced in:** test: `src/store/layout.rs::tests::items_live_where_the_layout_says` (autonomous)

### <a id="store-r012"></a>STORE-R012 A broken index is built again

> IF its index is unreadable, THEN spottor SHALL build the index again from the content.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec
- **Cites:** [STORE-D006](../areas/STORE.md#store-d006) The lock and the index live in the git directory
- **Terms:** `content`, `spottor`
- **Implemented in:** `src/parse/cache.rs::<Cache>::get` (autonomous), `src/parse/mod.rs::<Session<'a>>::parts` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::an_unreadable_parse_cache_entry_is_built_again` (autonomous), test: `src/parse/cache.rs::tests::an_unreadable_cache_entry_is_built_again` (autonomous)

### <a id="store-r013"></a>STORE-R013 A cache by content hash

> spottor SHALL parse each file again only when its content hash changed.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [STORE-D007](../areas/STORE.md#store-d007) A cache keyed by content hash
- **Terms:** `content`, `spottor`
- **Implemented in:** `src/parse/cache.rs::Cache` (autonomous), `src/parse/mod.rs::<Session<'a>>::parts` (autonomous)
- **Enforced in:** test: `src/parse/cache.rs::tests::a_file_is_parsed_again_only_when_its_content_changed` (autonomous)

### <a id="store-r014"></a>STORE-R014 A newer format with the same first number is read

> WHEN a spec records a newer format version with the same first number, spottor SHALL read the spec.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-024](../needs.md#need-024) A newer spec is read when nothing breaks
- **Cites:** [STORE-D003](../areas/STORE.md#store-d003) A version record and migrations
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/model/setup.rs::<FormatVersion>::compatibility` (autonomous), `src/store/load.rs::load` (autonomous), `src/write/mod.rs::TxError::NewerFormat` (autonomous)
- **Enforced in:** test: `tests/store.rs::a_spec_in_a_newer_minor_format_is_read_skipping_unknown_fields` (autonomous), test: `tests/transaction.rs::a_spec_in_a_newer_minor_format_is_not_written` (autonomous)

### <a id="store-r015"></a>STORE-R015 The spec around the run

> WHEN spottor runs inside the directory of a spec, spottor SHALL use that spec.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D010](../areas/STORE.md#store-d010) A run finds the spec around it
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/store/repo.rs::<Repo>::spec_around` (autonomous), `src/cli/env.rs::<Env>::specs` (autonomous)
- **Enforced in:** test: `tests/store.rs::a_run_inside_a_spec_uses_that_spec_though_the_repository_holds_two` (autonomous), test: `src/store/repo.rs::tests::the_spec_around_a_directory_is_found_no_higher_than_the_root` (autonomous)

### <a id="store-r016"></a>STORE-R016 The only spec

> WHEN no spec is at or below the directory where spottor runs, and the repository holds one spec, spottor SHALL use that spec.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D010](../areas/STORE.md#store-d010) A run finds the spec around it
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/cli/env.rs::<Env>::specs` (autonomous), `src/cli/env.rs::<Env>::some_specs` (autonomous)
- **Enforced in:** test: `tests/store.rs::a_run_with_no_spec_around_or_below_uses_the_only_spec` (autonomous)

### <a id="store-r017"></a>STORE-R017 An example configuration

> spottor SHALL ship an example configuration that sets every option to the value it takes when not set.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (A file of text is compared with the defaults in the code, which only a run can do.)
- **Refines:** [NEED-032](../needs.md#need-032) The documented defaults are the tool's defaults
- **Cites:** [STORE-D011](../areas/STORE.md#store-d011) An example configuration lists every option at its default
- **Terms:** `spottor`
- **Implemented in:** `spottor.example.toml` (autonomous)
- **Enforced in:** test: `tests/store.rs::the_example_configuration_sets_every_option_to_its_default` (autonomous)

## Decisions

### <a id="store-d001"></a>STORE-D001 JSON, one file for each item

> Each item is a JSON file of its own, in canonical form.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `canonical form`

**Overview.**

Ruled by nikessel on 2026-11-25. Draft SG-STOR-01.

- **Option** `json`: JSON, one file for each item.
- **Option** `markdown`: Markdown with a block of fields.
- **Option** `toml`: TOML for each item.

- **Chosen:** `json`. Because: Any program reads it, and one item to a file keeps merges small.
- **Rejected:** `markdown`. Because: Two formats in one file, and a hand edit can break either.
- **Rejected:** `toml`. Because: Nested types are awkward in it.

### <a id="store-d002"></a>STORE-D002 Writes as git does them

> Each file is written beside the old one, synced, and renamed over it, under a lock that refuses a second writer.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

Ruled by nikessel (F35, DIM-001, DIM-002). Draft F35.

- **Option** `git`: As git does.
- **Option** `journal`: A journal for whole commands.

- **Chosen:** `git`. Because: A reader then sees the old file or the new one, never part of one.
- **Rejected:** `journal`. Because: Runs are cheap to repeat, and git shows the rest.

### <a id="store-d003"></a>STORE-D003 A version record and migrations

> A spec records the version of its format, and a check with the fix flag moves it to the version of the binary.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`

**Overview.**

Ruled by nikessel (F17, F29). Draft F29.

- **Option** `none`: No version record.
- **Option** `record`: A version record with migrations by fix.

- **Chosen:** `record`. Because: An upgrade then never breaks a spec unseen.
- **Rejected:** `none`. Because: A newer format would then be misread.

### <a id="store-d005"></a>STORE-D005 The layout of a spec

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `dictionary`, `kind`, `spec`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-STOR-02.

- **Option** `by-kind`: A directory for each kind and each area.
- **Option** `flat`: One directory for every item.

<details><summary>The choice, which no human has seen yet</summary>

> A spec is a directory with its settings, its dictionary, a directory for each kind and area, and a file of retired items.

- **Chosen:** `by-kind`. Because: A reader gets to an item from its id alone.
- **Rejected:** `flat`. Because: A large spec would then be hard to browse.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="store-d006"></a>STORE-D006 The lock and the index live in the git directory

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `git`, `live`, `write lock`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-STOR-03.

- **Option** `git-dir`: Inside the git directory.
- **Option** `tree`: In the working tree, ignored.

<details><summary>The choice, which no human has seen yet</summary>

> The write lock, the index and the caches live in a directory of their own inside the git directory.

- **Chosen:** `git-dir`. Because: They then never show as changes in the working tree.
- **Rejected:** `tree`. Because: Each repository would need an ignore rule.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="store-d007"></a>STORE-D007 A cache keyed by content hash

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-STOR-04.

- **Option** `daemon`: A daemon that holds the spec.
- **Option** `hash`: A cache keyed by content hash.

<details><summary>The choice, which no human has seen yet</summary>

> Each parsed file is cached by its content hash, so a run parses again only what changed.

- **Chosen:** `hash`. Because: It is the main way to keep each run short without a daemon.
- **Rejected:** `daemon`. Because: A process that outlives the run adds state that can go wrong.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="store-d008"></a>STORE-D008 Hand edits are allowed and checked

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec file`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-STOR-05.

- **Option** `allowed`: Allow hand edits, and check them.
- **Option** `refuse`: Refuse every file not written by the tool.

<details><summary>The choice, which no human has seen yet</summary>

> A spec file may be edited by hand, and the check reports what a hand edit got wrong.

- **Chosen:** `allowed`. Because: A merge is a hand edit, and refusing them helps nobody.
- **Rejected:** `refuse`. Because: Each merge would then be refused.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="store-d009"></a>STORE-D009 The configuration and its keys

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

Ruled in part by nikessel (F19). Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-STOR-06.

- **Option** `cascade`: A cascade of TOML files.
- **Option** `one`: One file at the root.

<details><summary>The choice, which no human has seen yet</summary>

> The configuration is a TOML file at the root or in each directory below it, where nearer files win key by key.

- **Chosen:** `cascade`. Because: A part of a repository can then differ, as in cargo.
- **Rejected:** `one`. Because: A large repository has parts with other needs.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="store-d010"></a>STORE-D010 A run finds the spec around it

> A run uses the spec around the place where it runs, else the specs at or below it, else the one spec in the repository.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `spec`

**Overview.**

Supersedes STORE-D004 (a run covers the specs below it). nikessel, 2026-11-26: spottor works wherever it is invoked, as Cargo does; the root stays the git root. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `around`: The spec around the place, then those below, then the only one.
- **Option** `below`: Only the specs at or below the place where it runs, as before.

- **Chosen:** `around`. Because: spottor then works from any directory, as Cargo does, while the root stays the root of git.
- **Rejected:** `below`. Because: A run inside a spec or in the source finds no spec.

### <a id="store-d011"></a>STORE-D011 An example configuration lists every option at its default

> The repository of spottor holds an example configuration that sets every option to its default, held to the code by a test.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `code`, `spottor`, `test`

**Overview.**

The file is `spottor.example.toml`. This repository's own `spottor.toml` stays as it is, since it sets values that differ from the defaults. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `docs`: The defaults written in the format document only, as now.
- **Option** `example`: An example file, held to the code by a test both ways.
- **Option** `printed`: A command prints the defaults from the code.

- **Chosen:** `example`. Because: A user reads every default in one file, and the test fails when the file and the code differ.
- **Rejected:** `docs`. Because: Nothing holds them to the code, so they drift.
- **Rejected:** `printed`. Because: There is no file to read without the tool, and the comment on each option would live in the code.

## Retired

- <a id="store-d004"></a>STORE-D004 A run covers the specs below it: retired 2026-11-26 (superseded by [STORE-D010](../areas/STORE.md#store-d010) A run finds the spec around it)
