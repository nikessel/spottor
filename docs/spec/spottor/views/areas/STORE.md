# STORE: Storage

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How a spec is held in files, read, written, locked and configured.

- **Risk:** low
- **May depend on:** [MODEL](../areas/MODEL.md) Item model
- **Autonomy:** default autonomous, ceiling autonomous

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
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec
- **Cites:** [STORE-D002](../areas/STORE.md#store-d002) How a write survives a crash or a second run
- **Terms:** `spec file`, `spottor`
- **Implemented in:** `src/store/atomic.rs::write_atomic` (before:autonomous), `src/store/atomic.rs::write_with` (before:autonomous)
- **Enforced in:** test: `src/store/atomic.rs::tests::a_write_cut_before_the_rename_leaves_the_old_file` (before:autonomous), test: `src/store/atomic.rs::tests::a_write_cut_after_the_rename_leaves_the_new_file` (before:autonomous), test: `src/store/atomic.rs::tests::a_whole_write_replaces_the_file` (before:autonomous)

**Summary.**

A run cut short must leave each spec file whole, old or new (NEED-030), so every file is written beside the old one and renamed over it.

**Overview.**

It covers every file a write changes or removes: items, `code.json`, the views, and `fmt`; the parse cache and the current spec are written the same way. The temporary file, `.NAME.spottor-tmp-PID`, is synced before the rename, and the directory after it on Unix. A command that writes several files is not atomic as a whole (STORE-D002): a run stopped between two files leaves some new and some old, which `check` and git show.

**Detail.**

A run killed before it removes its temporary file leaves it behind. Inside a kind directory, `check` reports it as a stray file (S005); at the top of a spec nothing reports it.

- **Refers to:** [STORE-D002](../areas/STORE.md#store-d002) How a write survives a crash or a second run; [NEED-030](../needs.md#need-030) A run cut short never breaks a spec

### <a id="store-r002"></a>STORE-R002 One writer at a time

> WHILE another run holds the write lock, spottor SHALL refuse a write with a message that names the lock.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec
- **Cites:** [STORE-D002](../areas/STORE.md#store-d002) How a write survives a crash or a second run
- **Terms:** `spottor`, `write lock`
- **Implemented in:** `src/store/lock.rs::<LockGuard>::acquire` (before:autonomous)
- **Enforced in:** test: `src/store/lock.rs::tests::a_second_lock_is_refused_naming_the_lock` (before:autonomous), test: `tests/transaction.rs::a_write_while_the_lock_is_held_is_refused_at_once` (before:autonomous), test: `src/store/lock.rs::tests::a_lock_whose_holder_has_not_yet_written_its_pid_is_held_not_stale` (before:autonomous)

**Summary.**

Two runs writing at once could give out one id twice or lose a write, so a second writer is refused at once, with the lock named.

**Overview.**

There is one lock for the whole repository (STORE-R010), so a write to one spec also stops a write to another. Reads, `check` among them, and dry runs take no lock, so a read during a write may see a command half done. A lock whose holder has not yet written its process id counts as held. spottor never waits for the lock: the caller runs the command again.

- **Refers to:** [STORE-D002](../areas/STORE.md#store-d002) How a write survives a crash or a second run; [STORE-R010](../areas/STORE.md#store-r010) The lock is in the git directory

### <a id="store-r003"></a>STORE-R003 A stale lock is reported

> IF the write lock outlives its run, THEN spottor SHALL report how to remove it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec
- **Cites:** [STORE-D002](../areas/STORE.md#store-d002) How a write survives a crash or a second run
- **Terms:** `spottor`, `write lock`
- **Implemented in:** `src/store/lock.rs::<LockGuard>::acquire` (before:autonomous)
- **Enforced in:** test: `src/store/lock.rs::tests::a_stale_lock_is_reported_with_how_to_remove_it` (before:autonomous)

**Summary.**

A crash leaves the write lock behind, and every later write would be refused, so spottor tells a stale lock from a held one and says how to remove it.

**Overview.**

The lock holds its holder's process id. On Linux, spottor looks for that process under `/proc`; when it is gone, the message names the lock and gives `rm PATH`. spottor never removes a lock itself. On other systems, and when another process has since taken the same id, a stale lock is reported as held, still with its path.

- **Refers to:** [STORE-R002](../areas/STORE.md#store-r002) One writer at a time

### <a id="store-r004"></a>STORE-R004 A malformed file is never loaded

> IF a spec file is malformed, THEN spottor SHALL report it without loading any part of it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-020](../needs.md#need-020) A check never passes on a misread file
- **Cites:** [STORE-D008](../areas/STORE.md#store-d008) Whether spec files may be edited by hand
- **Terms:** `spec file`, `spottor`
- **Implemented in:** `src/store/load.rs::<Reader<'_>>::parse` (before:autonomous), `src/store/load.rs::unknown_fields` (before:autonomous)
- **Enforced in:** test: `tests/store.rs::a_malformed_file_is_reported_with_its_path_and_none_of_it_loads` (before:autonomous), test: `tests/store.rs::a_file_with_an_unknown_field_is_malformed` (before:autonomous), test: `tests/store.rs::a_file_of_the_wrong_shape_is_malformed` (before:autonomous), test: `tests/commands.rs::a_write_that_would_change_a_file_that_does_not_read_is_refused` (before:autonomous), test: `tests/commands.rs::fmt_keeps_the_dictionary_of_an_area_whose_area_file_does_not_read` (before:autonomous), test: `tests/commands.rs::fmt_keeps_a_retired_item_whose_id_is_also_live` (before:autonomous), test: `tests/model_checks.rs::a_file_a_raw_check_stops_is_also_malformed_so_allowing_the_check_cannot_hide_it` (before:autonomous)

**Summary.**

A spec file read only in part could let a check pass that should fail (NEED-020), so a malformed file is reported with its path and none of it loads.

**Overview.**

Malformed means not UTF-8, not JSON, a wrong shape, an unknown field, or a rule checked on the raw file: an id twice in a retired file, a likelihood below high confidence, a parent without its reason, a group link without its grade. The rest still loads; S001 cannot be lowered. While the file exists, its id is never given out again, a write that would change it is refused, and `fmt` leaves it alone. If `spec.json` is malformed, nothing loads. Since hand edits are allowed (STORE-D008), this is what catches a broken edit or merge.

- **Refers to:** [STORE-D008](../areas/STORE.md#store-d008) Whether spec files may be edited by hand; [NEED-020](../needs.md#need-020) A check never passes on a misread file

### <a id="store-r005"></a>STORE-R005 Canonical form is checked

> IF a spec file is not in canonical form, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [STORE-D001](../areas/STORE.md#store-d001) The format each item is written in
- **Terms:** `canonical form`, `spec file`, `spottor`
- **Implemented in:** `src/store/load.rs::canonical_diagnostics` (before:autonomous)
- **Enforced in:** test: `tests/store.rs::a_non_canonical_file_is_reported_until_rewritten_canonically` (before:autonomous), test: `tests/cli.rs::a_non_canonical_file_is_a_warning_and_fmt_rewrites_it` (before:autonomous)

**Summary.**

Canonical form keeps diffs to real changes, and lets other programs write files that spottor reads alike (NEED-021), so a file not in it is a warning.

**Overview.**

spottor renders the spec it loaded and compares the bytes with each file on disk. It reports, as S002, a file that differs, a file that is missing, and a file holding an item that belongs in another, such as a retired item left in a live file. Files that did not load, and a spec in a newer minor format (STORE-R014), are left out.

- **Refers to:** [STORE-D001](../areas/STORE.md#store-d001) The format each item is written in; [STORE-R006](../areas/STORE.md#store-r006) Canonical form on request

### <a id="store-r006"></a>STORE-R006 Canonical form on request

> spottor SHALL let an author rewrite each spec file into canonical form.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [STORE-D001](../areas/STORE.md#store-d001) The format each item is written in
- **Terms:** `author`, `canonical form`, `spec file`, `spottor`
- **Implemented in:** `src/cli/commands/fmt.rs::run` (before:autonomous), `src/store/canonical.rs::to_canonical` (before:autonomous)
- **Enforced in:** test: `tests/cli.rs::a_non_canonical_file_is_a_warning_and_fmt_rewrites_it` (before:autonomous), test: `tests/store.rs::canonical_files_have_two_space_indent_and_a_final_newline` (before:autonomous)

**Summary.**

After a hand edit or a merge, an author needs one command that puts every spec file back in canonical form.

**Overview.**

`spottor fmt` rewrites each file of the specs the run covers, under the write lock and through atomic writes. `--check` lists the files and writes nothing; `--dry-run` shows the diff. It also moves a retired item out of a live file. It leaves malformed files as they are, and a spec in a newer format too, with an error.

- **Refers to:** [STORE-R005](../areas/STORE.md#store-r005) Canonical form is checked; [STORE-R001](../areas/STORE.md#store-r001) Atomic writes

### <a id="store-r007"></a>STORE-R007 A newer format is refused

> IF a spec records a format version newer than the binary reads, THEN spottor SHALL refuse to read it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-023](../needs.md#need-023) An upgrade never silently breaks a spec
- **Cites:** [STORE-D012](../areas/STORE.md#store-d012) How a spec records the format it is written in
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/store/load.rs::load` (before:autonomous), `src/store/load.rs::written_version` (before:autonomous)
- **Enforced in:** test: `tests/store.rs::a_spec_in_a_newer_format_is_refused_with_a_clear_message` (before:autonomous)

**Summary.**

A binary that reads a format it does not know could misread a spec (NEED-023), so a spec whose format has a newer major version is refused.

**Overview.**

`spec.json` holds `format.version` (`MAJOR.MINOR`), which spottor reads before anything else. A newer major is S003, which cannot be lowered: nothing loads, and the message says to install a newer spottor. A newer minor is read (STORE-R014), so "newer than the binary reads" means a newer major. An older or equal version is read as the binary's own format; nothing migrates it, though STORE-D013 says `check --fix` does, an open question.

- **Refers to:** [STORE-D012](../areas/STORE.md#store-d012) How a spec records the format it is written in; [STORE-R014](../areas/STORE.md#store-r014) A newer format with the same first number is read

### <a id="store-r008"></a>STORE-R008 The configuration cascades

> spottor SHALL read each key of its configuration from the nearest configuration file that sets it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D009](../areas/STORE.md#store-d009) How the configuration is found and combined
- **Terms:** `spottor`
- **Implemented in:** `src/store/config.rs::<Config>::load` (before:autonomous), `src/store/config.rs::merge` (before:autonomous)
- **Enforced in:** test: `src/store/config.rs::tests::nearer_files_override_key_by_key` (before:autonomous), test: `src/store/config.rs::tests::the_root_file_may_live_in_dot_config_but_not_both` (before:autonomous), test: `tests/cli.rs::the_nearer_configuration_applies_whatever_path_names_the_spec` (before:autonomous)

**Summary.**

Parts of a large repository need settings of their own (NEED-022), so each key comes from the nearest configuration file that sets it.

**Overview.**

At the root, `spottor.toml` or `.config/spottor.toml`, not both. Below it, a `spottor.toml` in each directory on the path from the root to the spec's directory, wherever spottor runs from. Tables merge key by key; any other value, a list included, replaces the farther one. Below the root a `.config/spottor.toml` is not read, and nothing says so, although F19 allows either name in any directory.

**Detail.**

```text
spottor.toml           [lints] need-without-group = "deny"    [output] limit = 50
docs/spottor.toml      [lints] need-without-group = "allow"
-> docs/spec           need-without-group allow, limit 50
```

An unknown section or key in any of the files stops the run with an error naming the file; no requirement states this, an open question.

- **Refers to:** [STORE-D009](../areas/STORE.md#store-d009) How the configuration is found and combined; [NEED-022](../needs.md#need-022) It fits any repository's layout

### <a id="store-r009"></a>STORE-R009 Each spec below the run

> spottor SHALL check each spec inside the directory where it runs.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/store/repo.rs::<Repo>::find_specs` (before:autonomous)
- **Enforced in:** test: `src/store/repo.rs::tests::specs_are_found_at_or_below_the_start` (before:autonomous)

**Summary.**

A run at the root of a repository with several specs covers them all, as Cargo covers a workspace.

**Overview.**

Since STORE-D010 it holds where the run is inside no spec; inside a spec, only that spec counts (STORE-R015). With `--repo`, every spec of the repository counts. The walk stops at a spec's directory, so a spec inside another is found only from inside it, and it skips every directory whose name starts with a dot and every `target`, at any depth. No requirement states either rule, an open question.

- **Refers to:** [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs; [STORE-R015](../areas/STORE.md#store-r015) The spec around the run; [STORE-R016](../areas/STORE.md#store-r016) The only spec

### <a id="store-r010"></a>STORE-R010 The lock is in the git directory

> spottor SHALL keep its write lock in the git directory.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches
- **Terms:** `git`, `spottor`, `write lock`
- **Implemented in:** `src/store/repo.rs::<Repo>::state_dir` (before:autonomous), `docs/format.md` (before:autonomous), `src/store/repo.rs::<Repo>::lock_path` (before:autonomous), `src/store/repo.rs::<Repo>::discover` (before:autonomous)
- **Enforced in:** test: `src/store/repo.rs::tests::a_linked_worktree_uses_its_own_git_dir` (before:autonomous)

**Summary.**

The lock is state of one clone; in the git directory it never shows as a change and needs no ignore rule (STORE-D006).

**Overview.**

The lock is `<git dir>/spottor/lock`. A linked worktree uses its own git directory, so two worktrees of one repository lock apart, as their files are apart. The same directory holds the parse cache, the index of content hashes (STORE-R018), the current spec and long output. Outside any git repository the lock is `.spottor/lock` at the root, a case the statement leaves out.

- **Refers to:** [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches; [STORE-R002](../areas/STORE.md#store-r002) One writer at a time; [STORE-R018](../areas/STORE.md#store-r018) An index of content hashes

### <a id="store-r011"></a>STORE-R011 A file for each item

> spottor SHALL hold each item in a file of its own.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [STORE-D005](../areas/STORE.md#store-d005) Where each item's file sits in a spec
- **Terms:** `spottor`
- **Implemented in:** `src/store/layout.rs::item_path` (before:autonomous), `src/store/save.rs::render` (before:autonomous)
- **Enforced in:** test: `src/store/layout.rs::tests::items_live_where_the_layout_says` (before:autonomous)

**Summary.**

One item to a file lets git diff and merge items apart, and two branches that add one id meet as a conflict (STORE-D005).

**Overview.**

A live item's file is named by its number: `needs/017.json`, `areas/STORE/requirements/011.json`; a report's markdown sits beside its file. Retired items and tombstones share one file for each kind, `.retired/<kind>.json`, so the statement claims more than holds for them, an open question.

- **Refers to:** [STORE-D005](../areas/STORE.md#store-d005) Where each item's file sits in a spec; [STORE-D001](../areas/STORE.md#store-d001) The format each item is written in

### <a id="store-r012"></a>STORE-R012 A broken index is built again

> IF its index is unreadable, THEN spottor SHALL build the index again from the content.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec
- **Cites:** [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches
- **Terms:** `content`, `spottor`
- **Implemented in:** `src/parse/cache.rs::<Cache>::get` (before:autonomous), `src/parse/mod.rs::<Session<'a>>::parts` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::load_hashes` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::an_unreadable_parse_cache_entry_is_built_again` (before:autonomous), test: `src/parse/cache.rs::tests::an_unreadable_cache_entry_is_built_again` (before:autonomous), test: `tests/hash.rs::an_unreadable_index_is_built_again_with_a_warning` (before:autonomous)

**Summary.**

State kept between runs can be cut short or damaged, and it only saves time, so an unreadable entry is built again, never trusted and never fatal.

**Overview.**

Two stores hold state between runs, and both hold it. The index of content hashes (STORE-R018): when it does not read, it is built again from the content, with a warning (S006 `index-problem`). The parse cache (STORE-D007): an entry that does not read is parsed again and rewritten, with a warning (P005 `parse-cache-problem`).

- **Refers to:** [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches; [STORE-D007](../areas/STORE.md#store-d007) How a run avoids repeating work on unchanged files; [STORE-R018](../areas/STORE.md#store-r018) An index of content hashes

### <a id="store-r013"></a>STORE-R013 A cache by content hash

> spottor SHALL parse each file again only when its content hash changed.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [STORE-D007](../areas/STORE.md#store-d007) How a run avoids repeating work on unchanged files
- **Terms:** `content`, `spottor`
- **Implemented in:** `src/parse/cache.rs::Cache` (before:autonomous), `src/parse/mod.rs::<Session<'a>>::parts` (before:autonomous)
- **Enforced in:** test: `src/parse/cache.rs::tests::a_file_is_parsed_again_only_when_its_content_changed` (before:autonomous)

**Summary.**

Parsing is the costly part of a run (F33), so a file is parsed again only when its content changed (NEED-025).

**Overview.**

It covers content files read by a parser: the built-in Rust parser or a custom program. The key is the parser and the file's git blob id; the Rust parser's form (`rust-1`) and a custom parser's program are part of it, so a changed parser parses again. Spec files are read and parsed on every run, although the statement and STORE-D007 speak of each file. Entries are never removed; the cache may be deleted at any time.

- **Refers to:** [STORE-D007](../areas/STORE.md#store-d007) How a run avoids repeating work on unchanged files; [NEED-025](../needs.md#need-025) It is fast enough to run on every edit

### <a id="store-r014"></a>STORE-R014 A newer format with the same first number is read

> WHEN a spec records a newer format version with the same first number, spottor SHALL read the spec.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-024](../needs.md#need-024) A newer spec is read when nothing breaks
- **Cites:** [STORE-D012](../areas/STORE.md#store-d012) How a spec records the format it is written in
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/model/setup.rs::<FormatVersion>::compatibility` (before:autonomous), `src/store/load.rs::load` (before:autonomous), `src/write/mod.rs::TxError::NewerFormat` (before:autonomous)
- **Enforced in:** test: `tests/store.rs::a_spec_in_a_newer_minor_format_is_read_skipping_unknown_fields` (before:autonomous), test: `tests/transaction.rs::a_spec_in_a_newer_minor_format_is_not_written` (before:autonomous)

**Summary.**

A newer minor format only adds fields, so a binary reads it safely by skipping what it does not know (NEED-024).

**Overview.**

Same major, newer minor: the spec loads with unknown fields skipped, and the check of canonical form is left out. Nothing may write it: a write command is refused and `fmt` leaves it, since writing it back would drop the fields that were skipped.

**Record.**

One of five requirements written on 2026-11-25 for needs that had none (`least-confident.md`). In session 1 batch 5 Q4 (2026-11-24), nikessel had answered "neither for now: refuse", with proper compatibility left to a type-schema crate of nikessel's (F29); NEED-024 was first written as a deferred need.

- **Refers to:** [STORE-R007](../areas/STORE.md#store-r007) A newer format is refused; [NEED-024](../needs.md#need-024) A newer spec is read when nothing breaks; [STORE-D012](../areas/STORE.md#store-d012) How a spec records the format it is written in

### <a id="store-r015"></a>STORE-R015 The spec around the run

> WHEN spottor runs inside the directory of a spec, spottor SHALL use that spec.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/store/repo.rs::<Repo>::spec_around` (before:autonomous), `src/cli/env.rs::<Env>::specs` (before:autonomous)
- **Enforced in:** test: `tests/store.rs::a_run_inside_a_spec_uses_that_spec_though_the_repository_holds_two` (before:autonomous), test: `src/store/repo.rs::tests::the_spec_around_a_directory_is_found_no_higher_than_the_root` (before:autonomous)

**Summary.**

Commands run inside a spec, such as `show` from its `needs/`, act on that spec, even when the repository holds others.

**Overview.**

The spec around a directory is the nearest directory at or above it that holds `spec.json`, no higher than the root; a spec above the root is not the repository's. For a spec inside another's directory, the inner one counts. `--spec` and `--repo` come first.

- **Refers to:** [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs; [STORE-R016](../areas/STORE.md#store-r016) The only spec

### <a id="store-r016"></a>STORE-R016 The only spec

> WHEN no spec is at or below the directory where spottor runs, and the repository holds one spec, spottor SHALL use that spec.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/cli/env.rs::<Env>::specs` (before:autonomous), `src/cli/env.rs::<Env>::some_specs` (before:autonomous)
- **Enforced in:** test: `tests/store.rs::a_run_with_no_spec_around_or_below_uses_the_only_spec` (before:autonomous)

**Summary.**

A run from `src/` of a repository with one spec should find it, as Cargo finds its manifest from anywhere.

**Overview.**

It applies when no spec is around or below the run. With several specs, the run stops, says how many there are, and asks for `--spec DIR`. The search walks the whole repository by the rules of STORE-R009, so a spec under a dot directory or a `target` directory is never the only spec.

- **Refers to:** [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs; [STORE-R009](../areas/STORE.md#store-r009) Each spec below the run

### <a id="store-r017"></a>STORE-R017 An example configuration

> spottor SHALL ship an example configuration that sets every option to the value it takes when not set.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (A file of text is compared with the defaults in the code, which only a run can do.)
- **Refines:** [NEED-032](../needs.md#need-032) The documented defaults are the tool's defaults
- **Cites:** [STORE-D011](../areas/STORE.md#store-d011) Where a user reads the default of every option
- **Terms:** `spottor`
- **Implemented in:** `spottor.example.toml` (before:autonomous)
- **Enforced in:** test: `tests/store.rs::the_example_configuration_sets_every_option_to_its_default` (before:autonomous)

**Summary.**

Defaults written in one place and coded in another drift (NEED-032), so one file sets every option to its default, and a test holds it to the code.

**Overview.**

The file is `spottor.example.toml`, at the root of spottor's repository. The test loads it as a configuration and compares it with no configuration, section by section and check by check, then checks that every option the code reads is named; an option with no default is commented out and counts once uncommented. `[compare]` is accepted by the loader, read by nothing, and absent from the example. This repository's own `spottor.toml` sets other values on purpose.

- **Refers to:** [STORE-D011](../areas/STORE.md#store-d011) Where a user reads the default of every option; [NEED-032](../needs.md#need-032) The documented defaults are the tool's defaults

### <a id="store-r018"></a>STORE-R018 An index of content hashes

> WHEN a file looks as it did when spottor last hashed it, spottor SHALL take its hash from an index without reading the file.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-026](../needs.md#need-026) It stays fast on a very large repository
- **Cites:** [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches
- **Terms:** `spottor`
- **Implemented in:** `src/anchor/index.rs` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::blobs` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::load_hashes` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::setup` (before:autonomous), `src/anchor/content.rs::<Worktree<'a>>::save_index` (before:autonomous)
- **Enforced in:** test: `tests/hash.rs::a_file_that_looks_unchanged_is_not_read_again` (before:autonomous), test: `tests/hash.rs::spottors_index_holds_what_it_hashed_and_git_reads_it` (before:autonomous), test: `tests/hash.rs::a_change_to_gits_attributes_hashes_every_file_again` (before:autonomous), test: `tests/hash.rs::gits_own_index_reads_in_versions_three_and_four` (before:autonomous), test: `src/anchor/index.rs::tests::an_entry_is_fresh_only_with_the_same_stat_before_the_index_was_written` (before:autonomous)

**Summary.**

Most files are unchanged between runs, so their hashes come from an index, as `git status` takes them, and a run on a large repository reads only what changed.

**Overview.**

A file looks the same when its size, times, inode and mode match its entry. Git's own index is tried first; else spottor's own, `.git/spottor/index`, in git's index format (version 2), which holds what spottor hashed that git's index did not. An entry changed in the same tick as its index was written is hashed again. A change to what decides git's filters (object format, filter settings, attributes files) hashes every file again. There is one index per working tree, not per spec: a file's hash is the same for every spec.

- **Refers to:** [STORE-R012](../areas/STORE.md#store-r012) A broken index is built again

## Decisions

### <a id="store-d001"></a>STORE-D001 The format each item is written in

> Each item is a JSON file of its own, in canonical form.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `canonical form`

**Summary.**

Which text format holds each item of a spec on disk. These files are what people read on GitHub, what pull requests diff, what git merges across branches, what a person fixes by hand, and what other programs read without spottor (NEED-021), so the format decides how well each of these goes.

**Overview.**

A **spec** is a directory that holds the items of one product. An **item** is one need, requirement, decision or other entry, with an id such as `STORE-R004`; its **kind** is what sort of entry it is. In every option here each item has a file of its own; the question is the format inside it.

The format has to hold nested types: a status with its date, a mode with its order, grades with a confidence and a review point, lists of anchors. It also holds long prose: contexts, rulings, reasons.

**Canonical form** is one fixed way of writing a file: the order of the fields, the indent, a final newline. Two writers of the same item then give the same bytes, and a diff shows only real changes. Whatever the format, spottor reports a file that is not in canonical form and rewrites it on request (STORE-R005, STORE-R006).

It touches the layout of a spec (STORE-D005), hand edits and merges (STORE-D008), and the converter that moved this spec from toulmin 0.6.0 (CLI-D002).

**Detail.**

**One decision in each format.** Take a decision with two paragraphs of context:

- In JSON, each paragraph is one string on one line, with `\n` inside. A one-word edit shows in a diff as a change to the whole line, and the raw file is hard to read.
- In TOML, prose sits in multi-line strings and reads well raw. A status such as `{"proposed": {"since": "2026-11-25"}}` becomes a nested table, and a list of objects becomes an array of tables.
- In markdown with a block of fields, the statement and the prose read as text on GitHub. The fields sit in a block at the top, in a second syntax, and a reader of the file has to tell the two apart.

**Hand edits.** A missing comma in JSON breaks the whole file, which is then not loaded at all (STORE-R004). In markdown, a heading typed in the wrong place can move text from one field to another with no error.

**Reading speed.** Every run reads every spec file. The draft noted that serde, the library that maps Rust types to text, reads TOML more slowly than JSON; this was not measured.

**Comparable tools.** toulmin 0.6.0 kept each item in a JSON file of its own. Tools for architecture decision records keep each decision as a markdown file. Doorstop keeps each requirement as a YAML file.

**Record.**

Draft SG-STOR-01, in the draft spec of 2026-11-25 (EV-006), put the question to nikessel as one to decide, with the three options and the cost of each. Before the first release no compatibility on disk is owed (WONT-001), so the format could still change without a migration for other users.

- **Refers to:** [NEED-021](../needs.md#need-021) A spec is usable without the tool; [STORE-R005](../areas/STORE.md#store-r005) Canonical form is checked; [STORE-R006](../areas/STORE.md#store-r006) Canonical form on request; [STORE-D005](../areas/STORE.md#store-d005) Where each item's file sits in a spec; [STORE-D008](../areas/STORE.md#store-d008) Whether spec files may be edited by hand; [CLI-D002](../areas/CLI.md#cli-d002) How this spec moves from toulmin 0.6.0 to spottor; [WONT-001](../needs.md#wont-001) No compatibility on disk before the first release; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** In which format does spottor write each item of a spec?

- **Option** `json`: JSON: a file for each item, written in canonical form.
  - **Gains:** serde maps the types to it one to one; any program reads it (NEED-021); one item to a file keeps merges small.
  - **Costs:** Long prose is one escaped line, poor to read raw and to diff; a missing comma breaks the whole file.
  - **Shape** (summary):

    ```json
    {"title": "Atomic writes", "status": {"active": {"since": "2026-11-25"}}, "statement": "spottor SHALL …"}
    ```

- **Option** `markdown`: Markdown, with the fields in a block at the top and the prose below.
  - **Gains:** The statement and the prose read as text on GitHub and in an editor; a diff of prose shows words, not escaped lines.
  - **Costs:** Two formats in one file, so two parsers; a hand edit can break either, and a misplaced heading moves text between fields unseen.
  - **Shape** (summary):

    ```markdown
    ---
    title: Atomic writes
    status: {active: {since: 2026-11-25}}
    ---
    spottor SHALL …
    ```

- **Option** `toml`: TOML, one file for each item.
  - **Gains:** Multi-line strings keep prose readable raw and in diffs; comments are allowed; Rust users know it from Cargo.
  - **Costs:** Nested enums (status, mode, grades) become nested tables that are awkward to read and write; serde reads it more slowly.
  - **Shape** (summary):

    ```toml
    title = "Atomic writes"
    statement = "spottor SHALL …"
    [status.active]
    since = 2026-11-25
    ```


- **Chosen:** `json`. Because: Any program reads it, the types map to it one to one, and one item to a file keeps merges small.
- **Rejected:** `markdown`. Because: Two formats share one file, and a hand edit can break either.
- **Rejected:** `toml`. Because: Nested types are awkward in it, and it takes longer to read.

### <a id="store-d002"></a>STORE-D002 How a write survives a crash or a second run

> Each file is written beside the old one, synced, and renamed over it, under a lock that refuses a second writer.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

How spottor writes the files of a spec so that a crash, a power loss, a full disk or a second run at the same time never leaves a spec broken (NEED-030). Agents start several commands at once, and a command that gives out the next free id must not give it out twice.

**Overview.**

A **dimension** is a kind of trouble that every part of the spec answers. Two bear on writes: DIM-001 (a run cut short by a crash, a power loss or a full disk) and DIM-002 (another run, of spottor or of git, on the same files at the same time).

F35 sets the bar: do what git does, unless that is very complex, weighed by risk. spottor is not a database or a service, and a failed write is seen by whoever ran it, who runs it again. Where spottor falls short of git, the spec says so and why.

Three things can go wrong:
- a file is left half written;
- a command that writes several files (the item, the items it links, the views, `code.json`) stops between two of them;
- two runs each read the spec, take the same next number, and write.

It touches NEED-030, the requirements on writes and the lock (STORE-R001 to STORE-R003), and where the lock lives (STORE-D006).

**Detail.**

**How git does it.** git writes a new index to `index.lock`, a file it creates only if none exists, then renames it over `index`. A second git process that finds the lock stops at once and names the file; when a crash left it behind, the message says to remove it by hand.

**Scenarios.**
- The power goes while `requirements/012.json` is half written. If each file is written beside the old one and renamed over it, the old file is still whole.
- An agent starts `spottor new requirement` twice in parallel. Both runs read R011 as the highest number and both write R012; one item is lost unless something makes the second run wait or stop.
- `spottor link` writes three files and is killed after the second. Each file is whole, but the change is half done. `check` reports what is broken, and `git diff` shows the files.

**Hard cases.**
- A lock left by a crash blocks every later write until someone removes it. Telling a stale lock from a held one needs the holder's process id, and a way to test it on each system.
- Reads such as `check` and `show` see the files as they are. With no lock on reads, a read during a write may see a command half done.
- A journal writes the planned changes first, then finishes or undoes them at the next start, as databases do. It makes a command all or nothing, at the price of a recovery step on every run.

**toulmin 0.6.0** wrote each file through a temporary file in the same directory and renamed it into place, with no lock.

**Record.**

nikessel set the bar in session 1, batch 10 (2026-11-24): spottor must survive a crash or power loss in the middle of a write, as git does, unless that is very complex, weighed by risk; where it cuts a corner, the spec says so and why (F35). That answer created DIM-001, DIM-002, DIM-003 and NEED-030.

At a check-in in session 2 (2026-11-24), asked about concurrent runs, nikessel answered that they were out of scope: no lock, only a line in the documents that spottor assumes one run at a time, since a lock brings stale locks after a crash. The agent pointed out that this contradicted DIM-002 and the bar of F35, and gave the facts: agents start tool calls in parallel, and `new` takes the next free id.

The decision was written from F35 into the draft spec of 2026-11-25 (EV-006).

- **Refers to:** [NEED-030](../needs.md#need-030) A run cut short never breaks a spec; [DIM-001](../needs.md#dim-001) Runs cut short; [DIM-002](../needs.md#dim-002) Concurrent runs; [STORE-R001](../areas/STORE.md#store-r001) Atomic writes; [STORE-R002](../areas/STORE.md#store-r002) One writer at a time; [STORE-R003](../areas/STORE.md#store-r003) A stale lock is reported; [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches

**Question.** How does spottor write the files of a spec so that a crash, a full disk or a second run never leaves a broken file?

- **Option** `git`: Each file is written beside the old one, synced and renamed over it, under a write lock that refuses a second writer at once, as git does.
  - **Gains:** A reader sees the old file or the new one, never part of one; two runs never give out one id; users know the behaviour from git.
  - **Costs:** A command that writes several files is not all or nothing; a crash leaves a lock that blocks writes until it is removed by hand; reads take no lock.
  - **Shape** (summary):

    ```text
    write .012.json.spottor-tmp-PID -> sync -> rename over 012.json   (holding .git/spottor/lock)
    ```

- **Option** `journal`: A journal of each command's planned changes, written before the files, so a run cut short is finished or undone as a whole at the next start.
  - **Gains:** A command lands entirely or not at all, across every file it writes, the views included.
  - **Costs:** A recovery step at the start of every run, and more code to get right; it still needs a lock against a second run.
  - **Shape** (summary):

    ```text
    journal: [write areas/X/requirements/012.json, write views/index.md] -> apply -> remove the journal
    ```

- **Option** `no-lock`: Each file is written beside the old one and renamed over it, with no lock; the documents say spottor assumes one run at a time.
  - **Gains:** No stale lock after a crash, nothing to remove by hand, and no need to tell a dead process from a live one.
  - **Costs:** Two runs at once can give out one id twice or lose a write, and agents do start commands in parallel.
  - **Shape** (summary):

    ```text
    write .012.json.spottor-tmp-PID -> sync -> rename over 012.json   (no lock)
    ```


- **Chosen:** `git`. Because: A reader then sees the old file or the new one, never part of one. The lock stops two runs from writing the same id.
- **Rejected:** `journal`. Because: Runs are cheap to repeat, and git shows what a stopped command left behind.
- **Rejected:** `no-lock`. Because: Two runs of `new` at once would take the same free id, and an agent often starts several runs at once. nikessel first asked for this option, then took it back on these facts.

### <a id="store-d005"></a>STORE-D005 Where each item's file sits in a spec

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `dictionary`, `kind`, `spec`

**Summary.**

Where each item's file sits inside the directory of a spec. The layout is what a person browses on GitHub or in an editor, what other programs read without spottor (NEED-021), and what git diffs and merges; changing it later moves every file of every spec.

**Overview.**

Each item is a JSON file of its own (STORE-D001). An id holds the kind and, for most kinds, the **area**: a part of the product with a short code. `NEED-017` is a need of the whole spec; `LANG-R003` is a requirement of the area `LANG` (R requirement, D decision, Q question, A assumption, S spike, E report).

Beside the items, a spec holds `spec.json` (title, settings, autonomy), `dictionary.json`, `code.json`, and an `area.json` and a dictionary for each area. Retired items, deleted or superseded, leave the main files for a hidden place that spottor still reads (F10).

Three readers to keep in mind:
- one holds `LANG-D005` and wants its file;
- an agent wants every decision of one area;
- a reviewer wants a pull request's diff to show what changed at a glance.

It touches every path of the format, the converter from toulmin 0.6.0 (CLI-D002), the handling of ids that collide across branches, and STORE-R011.

**Detail.**

**A git detail.** Two branches that add the same id create the same path, so git reports an add/add conflict by itself; spottor's handling of colliding ids relies on that. This holds in any layout where the path follows from the id.

**Size.** When the blind brief was written (2026-11-26), this spec had 302 item files, the largest group 31 needs.

**Hard cases.**
- A file name such as `003.json` says nothing in an editor tab, a search hit or a diff header, unless the name is the id.
- Moving an item to another area is a file move wherever the area is part of the path.
- A misspelled directory, such as `requirment/`, holds items that a loader looking for fixed names never sees.

**Comparable tools.** toulmin 0.6.0 put spec-wide kinds in their own top-level directories and each area's items in `areas/CODE/<kind>/NNN.json`; retired items stayed in place, marked by their status. Doorstop keeps one directory for each document, with a file for each item named by its full id. Tools for architecture decision records keep one flat directory of numbered files.

**Effort to change.** The paths live in one module, so the change of code is small; the cost is moving every file, the converter, and the tests that build specs on disk. Before the first release no compatibility on disk is owed (WONT-001).

**Record.**

nikessel ruled in F10 (2026-11-23) that retired items leave the main files for a hidden dot file, or files, that spottor still reads. Draft SG-STOR-02, in the draft spec of 2026-11-25 (EV-006), proposed a layout as a tree of paths, for review, with retired items in one hidden file for each kind. The draft's index listed it sixth among the proposals worth a closer look.

On 2026-11-26 the blind brief RV-STORE-D005 (`docs/drafts/review/02-other-decisions.md`) put the question again, with a third layout: a directory for each area, kinds mixed. The brief also noted two loose ends: STORE-R011 says each item is in a file of its own, while retired items share a file; and a misspelled kind directory is never reported.

- **Refers to:** [NEED-021](../needs.md#need-021) A spec is usable without the tool; [STORE-D001](../areas/STORE.md#store-d001) The format each item is written in; [STORE-R011](../areas/STORE.md#store-r011) A file for each item; [CLI-D002](../areas/CLI.md#cli-d002) How this spec moves from toulmin 0.6.0 to spottor; [WONT-001](../needs.md#wont-001) No compatibility on disk before the first release; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Where in the directory of a spec does the file of each item go?

- **Option** `by-area`: A directory for each area, kinds mixed: `areas/LANG/R003.json`, `areas/LANG/D005.json`, spec-wide items in `spec/NEED-017.json`.
  - **Gains:** An area is one directory, its decisions beside the requirements that rest on them; file names carry kind and number; shallower paths.
  - **Costs:** Kinds interleave, sorted only by their letter; the file name still lacks the area code; all decisions of a spec spread over every area.
  - **Shape** (summary):

    ```text
    areas/LANG/R003.json   areas/LANG/D005.json   spec/NEED-017.json
    ```

- **Option** `by-kind`: A directory for each kind and each area: `needs/017.json`, `areas/LANG/requirements/003.json`, `areas/LANG/decisions/005.json`.
  - **Gains:** The path follows from the id by rule; an area's items sit together, sorted by kind; directories stay small.
  - **Costs:** Deep paths; the file name alone says nothing in a tab, a search hit or a diff header; moving an item to another area is a file move.
  - **Shape** (summary):

    ```text
    needs/017.json   areas/LANG/requirements/003.json   .retired/decision.json
    ```

- **Option** `flat`: One directory for every item: `items/NEED-017.json`, `items/LANG-R003.json`, `items/LANG-D005.json`.
  - **Gains:** The file name is the id, so every tab, search hit and diff line names the item; `ls items/LANG-*` lists an area; the least code.
  - **Costs:** Hundreds of files in one listing, and growing; browsing by kind or area needs a pattern; a very large spec is hard to browse in a web view.
  - **Shape** (summary):

    ```text
    items/NEED-017.json   items/LANG-R003.json   items/LANG-D005.json
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A spec is a directory with its settings, its dictionary, a directory for each kind and area, and a file of retired items.

- **Chosen:** `by-kind`. Because: A reader gets to an item from its id alone.
- **Rejected:** `by-area`. Because: Kinds would then share one directory, and the option came up only after the layout was set.
- **Rejected:** `flat`. Because: A large spec would then be hard to browse.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="store-d006"></a>STORE-D006 Where spottor keeps its lock and caches

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 linked at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `git`, `live`, `write lock`
- **Answers:** [STORE-Q004](../areas/STORE.md#store-q004) Whether spottor keeps an index of content hashes (retired)

**Summary.**

Where spottor keeps what belongs to one clone and is never committed: the write lock, the parse cache, the file that names the spec being worked on, and long output. The place decides whether these show in `git status`, whether each repository needs an ignore rule, and what a clone or a second working tree gets.

**Overview.**

Besides the spec, spottor keeps state of its own:
- the **write lock**, which stops a second run from writing at the same time (STORE-D002);
- the **parse cache**: each source file's parsed parts, kept by the hash of its content (STORE-D007);
- the **index** of F28: spottor's own record of current content hashes, in git's index format, which can be built again from the content at any time;
- the **current spec**, the spec a human's active time belongs to (AUTO-D005);
- output longer than a set limit, written to a file (F22).

None of it is part of the spec, and all of it can be lost: the lock in a crash, the rest by deletion.

A **linked worktree** is a second working tree of one repository (`git worktree add`), with a git directory of its own.

It touches STORE-R010, STORE-R012, the lock (STORE-D002) and the cache (STORE-D007).

**Detail.**

**Where each option puts the lock.**

```text
git directory   .git/spottor/lock        (a linked worktree: .git/worktrees/wt/spottor/lock)
working tree    .spottor/lock            and `.spottor/` in .gitignore
user's cache    ~/.cache/spottor/<hash of the root>/lock
```

**Scenarios.**
- A fresh clone: git never clones its own index. State in the git directory starts empty, as git's does; state in the user's cache may belong to an older clone at the same path.
- Two linked worktrees of one repository: each has its own files, so each needs its own lock and its own current spec. A place keyed by the repository alone would share them.
- `git clean -fdx` removes ignored files in the working tree, but not the git directory or the user's cache.
- A directory with no git at all still needs a place.
- A container that mounts the working tree without its git directory loses whatever lives there.

**Comparable tools.** Git LFS keeps its objects in `.git/lfs`, git-annex in `.git/annex`, and git's own rerere in `.git/rr-cache`. Cargo builds into `target/` in the working tree, which each project ignores.

**Record.**

Session 1 batch 5 Q1 (2026-11-24) asked where spottor's own index should live: in the git directory, in the user's cache directory keyed by repository, or in the working tree, ignored. nikessel asked for facts before settling it: how git's index behaves on a clone, and whether other tools keep state there. F28 records those facts.

Draft SG-STOR-03, in the draft spec of 2026-11-25 (EV-006), gathered the lock, the index, the parse cache and the file naming the spec worked on into one place, as a proposal that follows from rulings already made.

The index was built on 2026-11-27, settling STORE-Q004 (STORE-R018). Value judgments by the agent: spottor's own reader and writer of git's index format, not gix; the index holds whole files only, since a part's hash comes from the parse cache by the file's blob id; one index per working tree, not one per spec as the batch 11 follow-up said, since a file's hash is the same for every spec; git's own index is read first and its entry preferred, as F28 asked. On VIEW-R009's test a warm check took 0.72 to 0.75 s, against 0.77 to 0.94 s before: the check for spec ids in content still reads every governed file.

- **Refers to:** [STORE-D002](../areas/STORE.md#store-d002) How a write survives a crash or a second run; [STORE-D007](../areas/STORE.md#store-d007) How a run avoids repeating work on unchanged files; [STORE-R010](../areas/STORE.md#store-r010) The lock is in the git directory; [STORE-R012](../areas/STORE.md#store-r012) A broken index is built again; [AUTO-D005](../areas/AUTO.md#auto-d005) Which spec active time belongs to; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Where does spottor keep its write lock, its caches and its other state for one working tree?

- **Option** `cache`: The user's cache directory, keyed by repository: `~/.cache/spottor/<hash of the root>/`.
  - **Gains:** Nothing inside the repository at all; it survives `git clean -fdx`; one place to clear for every project.
  - **Costs:** It outlives the clone and needs cleaning up; two clones or worktrees need keys kept apart; a moved repository loses its state.
  - **Shape** (summary):

    ```text
    ~/.cache/spottor/3fa7119e/{lock, cache/}
    ```

- **Option** `git-dir`: A directory of spottor's own inside the git directory: `.git/spottor/`, or a linked worktree's own git directory.
  - **Gains:** Never shows in a diff or in `git status`, needs no ignore rule, belongs to one clone and goes with it, as Git LFS and git-annex do.
  - **Costs:** Hidden from a user looking for it; a directory with no git needs another place; a mount of the working tree without `.git` loses it.
  - **Shape** (summary):

    ```text
    .git/spottor/{lock, cache/parse/, current-spec}
    ```

- **Option** `tree`: A directory in the working tree, ignored by git: `.spottor/`.
  - **Gains:** Visible and easy to find or delete; the same place with git or without it; kept by a mount of the working tree alone.
  - **Costs:** Every repository needs an ignore rule, and a missing one commits a lock or a cache; tools that do not read `.gitignore` see it.
  - **Shape** (summary):

    ```text
    .spottor/{lock, cache/}    and in .gitignore: /.spottor/
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The write lock, the index and the caches live in a directory of their own inside the git directory.

- **Chosen:** `git-dir`. Because: Nothing in it then shows as a change in the working tree, and no ignore rule is needed. It is also where session 1 batch 6 put the index.
- **Rejected:** `cache`. Because: It outlives the working tree and has to be deleted by hand. The answer to session 1 batch 5 kept this state inside the repository.
- **Rejected:** `tree`. Because: Each repository would need an ignore rule, which the answer to session 1 batch 5 did not want.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="store-d007"></a>STORE-D007 How a run avoids repeating work on unchanged files

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`

**Summary.**

How spottor keeps each run short when most files have not changed since the last one. An author runs spottor on every edit, push and hook only if it is fast (NEED-025), also on a very large repository (NEED-026).

**Overview.**

A run reads every spec file, and hashes the content that items **anchor**: tie to code or documents, by a selector and a hash. To hash a part of a file alone, such as one function, it parses the file into **parts** (functions, tests, sections). A **parser** does that: built in for Rust, or a program the user names for another language, which spottor runs.

Parsing is the costly step. Reading and hashing a file is cheap; running the Rust parser or a custom program over 10,000 files is not.

F12: in nikessel's use, toulmin 0.6.0 took a long time to load its files, although its documents claimed about 150 ms for each check.

VIEW-R009 sets the bar: a warm check within one second on a repository of ten thousand files.

It touches NEED-025, NEED-026, where the state lives (STORE-D006), what happens to a broken entry (STORE-R012), and custom parsers (PARSE).

**Detail.**

**Scenario.** A repository of 10,000 files, with 500 anchored Rust functions. The author edits one file and runs `spottor check` from a hook.
- With a cache keyed by content, the run reads and hashes every anchored file, finds 9,999 hashes it has seen before, and parses one file.
- With a daemon, a process started earlier holds the parsed spec and the parts in memory and watches the files. It parses the one changed file and answers the run from memory.

**Hard cases.**
- A changed parser must not reuse old entries: the key has to name the parser and its version, and for a custom parser the program itself.
- A broken entry, cut short by a crash, has to be built again, not trusted.
- A daemon has to notice every change, those git makes included (checkout, rebase), and has to be started, found and stopped; two clones need two daemons.
- A cache grows with every version of every file, so it has to be safe to delete at any time.

**Comparable tools.** git skips work without a daemon: its index keeps each file's size and time, so it reads only the files that look changed, and it adds an optional file-system monitor only for very large repositories (F33). rust-analyzer is a long-running server that keeps the parsed project in memory.

**Record.**

F12 (nikessel, 2026-11-23) made speed a need, not a non-goal. In session 1 batch 7 (2026-11-24), judging candidate non-goals, nikessel wrote that git is fast without a daemon by skipping work, that spottor's extra cost is parsing (spec files, source structure, item text), and that a daemon or file watcher is likely wanted later, as a deferred need rather than a non-goal (F33).

Draft SG-STOR-04, in the draft spec of 2026-11-25 (EV-006), proposed the answer for review.

- **Refers to:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit; [NEED-026](../needs.md#need-026) It stays fast on a very large repository; [VIEW-R009](../areas/VIEW.md#view-r009) One second on a repository of ten thousand files; [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches; [STORE-R012](../areas/STORE.md#store-r012) A broken index is built again; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** How does spottor keep a run short when most files have not changed?

- **Option** `daemon`: A daemon holds the parsed spec and content in memory, watches the files, and answers each run.
  - **Gains:** A warm run answers in milliseconds, with no rereading or rehashing; it opens the way to a language server later.
  - **Costs:** A process that outlives the run has to be started, found, stopped and kept in step with every change, git's included.
  - **Shape** (summary):

    ```text
    spottor daemon &      spottor check   # asks the daemon over a socket
    ```

- **Option** `hash`: Each parsed file's parts are cached by the hash of its content, so a run parses again only what changed.
  - **Gains:** No process outlives the run; the cache is plain files, safe to delete; a changed parser gets entries of its own.
  - **Costs:** Every run still reads and hashes every anchored file; the cache grows until someone deletes it; the first run on a clone starts cold.
  - **Shape** (summary):

    ```text
    .git/spottor/cache/parse/rust-1/<blob id>.json   -> the parts of one file
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Each parsed file is cached by its content hash, so a run parses again only what changed.

- **Chosen:** `hash`. Because: It is the main way to keep each run short without a daemon, and parsing is the main cost of a run.
- **Rejected:** `daemon`. Because: A process that outlives the run adds state that can go wrong, and none is needed yet.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="store-d008"></a>STORE-D008 Whether spec files may be edited by hand

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec file`

**Summary.**

Whether a person or an agent may change a spec file directly, in an editor or with a script, rather than through spottor's commands. Every git merge, rebase and resolved conflict already writes spec files without spottor, so the answer decides how spottor treats a file it did not write.

**Overview.**

A write through a command records an **act**, a **mode** (how much the agent decided) and an author, and checks the result before it lands. A hand edit records none of these; git still records the commit.

Hand edits happen for ordinary reasons:
- git merges two branches that changed the same spec, or a person resolves a conflict;
- a person fixes a file that no longer reads;
- an agent changes many files at once with a search and replace.

What a hand edit can get wrong: the JSON syntax, the canonical form, a link kept on one side only, an id held twice, a field that does not exist.

It touches NEED-020 (a check never passes on a misread file), DIM-003 (malformed files), STORE-R004 and STORE-R005, and the record of modes that F45 compares (NEED-003).

**Detail.**

**Scenario.** Two branches each amend `STORE-D005`. git merges them with a conflict in `decisions/005.json`. A person resolves it in an editor and commits. If hand edits were refused, spottor would have to tell this merge from any other edit, or refuse the merged spec.

**Telling a tool's write from a hand edit.** It needs a mark only the tool makes, such as a hash of each file kept in a record. Any merge, rebase or checkout of an older file breaks the mark.

**What checks can catch.** Text that does not parse, a value of the wrong shape, an unknown field, a file not in canonical form, an id held twice, a link with one side. They cannot catch a well-formed change to a statement that no command recorded: git's history is then the only record of who made it.

**Comparable tools.** git lets a user edit `.git/config` by hand, and `git config` does the same through a command. Terraform asks that its state file never be edited by hand, and gives commands for every change.

**Record.**

Draft SG-STOR-05, in the draft spec of 2026-11-25 (EV-006), proposed an answer as one that follows from rulings already made: malformed files are never loaded in part (DIM-003). The draft also had the guide still tell agents to write through spottor.

- **Refers to:** [NEED-020](../needs.md#need-020) A check never passes on a misread file; [DIM-003](../needs.md#dim-003) Malformed files; [STORE-R004](../areas/STORE.md#store-r004) A malformed file is never loaded; [STORE-R005](../areas/STORE.md#store-r005) Canonical form is checked; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** May a person or an agent edit a spec file by hand, without the commands of spottor?

- **Option** `allowed`: A spec file may be edited by hand, and `check` reports what an edit got wrong.
  - **Gains:** Merges, resolved conflicts and quick fixes need no tool; the files stay the interface that other programs read (NEED-021).
  - **Costs:** A hand edit records no mode or author, so the record of modes misses it; the checks have to catch every way an edit can break a file.
  - **Shape** (summary):

    ```text
    $EDITOR docs/spec/areas/STORE/decisions/005.json && spottor check
    ```

- **Option** `refuse`: spottor refuses a file it did not write, told by a mark that each of its writes leaves.
  - **Gains:** Every change has a write with its mode and author, so the record of modes is complete; nothing reaches the spec past the checks.
  - **Costs:** Each merge and resolved conflict would be refused, and a malformed file could not be fixed by hand; the mark is more state to keep.
  - **Shape** (summary):

    ```text
    error: decisions/005.json was not written by spottor (its mark does not match)
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A spec file may be edited by hand, and the check reports what a hand edit got wrong.

- **Chosen:** `allowed`. Because: A merge is a hand edit, and refusing them helps nobody.
- **Rejected:** `refuse`. Because: A merge is a hand edit, so each merge would then be refused.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="store-d009"></a>STORE-D009 How the configuration is found and combined

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

Where spottor reads its configuration, and how several files combine. The configuration sets how strict each check is (F42), which directories items govern, how activity is tracked, and more; a large repository has parts with different needs.

**Overview.**

The configuration is a TOML file, `spottor.toml`, or `.config/spottor.toml` at the root. It has sections such as `[lints]` (the level of each check: allow, warn or deny), `[govern]`, `[activity]`, `[output]` and `[context]`. The **root** is the repository's: the nearest `.git` above, else the nearest `spottor.toml`.

A repository may hold several specs (STORE-D010), and a large one has parts with different owners: a product's spec held strictly, an internal tool's spec held loosely.

**Key by key**: when two files set the same table, each key comes from the nearer file, and keys that only the farther file sets still apply.

It touches NEED-022 (spottor fits any repository's layout), STORE-R008, which spec a run uses (STORE-D010), and the example configuration (STORE-D011).

**Detail.**

**Scenario.** One repository holds `docs/spec` (the product) and `tools/gen/spec` (an internal tool). The root sets `need-without-group` to deny; the tool's team wants it allowed.

```toml
# spottor.toml (root)
[lints]
need-without-group = "deny"
[output]
limit = 50

# tools/gen/spottor.toml
[lints]
need-without-group = "allow"
```

With files that combine, `tools/gen/spec` gets `allow` and a limit of 50. With one file at the root, both specs share one setting, or that file needs a table for each spec.

**Hard cases.**
- Which files apply: those on the path from the root to the spec, or those from the directory where spottor runs, as Cargo reads them. A run from `src/` would then see other files than a run from `tools/gen/`.
- Merging: a nearer `[lints]` adds to the root's; a nearer list replaces the root's list.
- A typo in a section name, `[lint]`, in any one of the files.

**Comparable tools.** Cargo reads `.cargo/config.toml` in the current directory and each parent, nearer files winning. EditorConfig reads `.editorconfig` files up the tree until one says it is the root.

**Record.**

F19 (nikessel, 2026-11-23) asked that spottor work in any directory of a repository, and that a repository hold several specs in several directories, as a large code base may need. Session 1 batch 3 Q5 asked for the file's name: `.config/spottor.toml`, `spottor.toml` or `.spottor.toml`. F19 records the answer of 2026-11-24: either of the first two, both in one directory an error, and this repository uses the visible name.

Draft SG-STOR-06, in the draft spec of 2026-11-25 (EV-006), listed the sections and proposed how files combine, for review.

- **Refers to:** [NEED-022](../needs.md#need-022) It fits any repository's layout; [STORE-R008](../areas/STORE.md#store-r008) The configuration cascades; [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs; [STORE-D011](../areas/STORE.md#store-d011) Where a user reads the default of every option; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Where does spottor read its configuration from, and how do several files of it work together?

- **Option** `cascade`: A TOML file at the root and in any directory below it; nearer files win key by key.
  - **Gains:** A part of a repository, such as one spec among several, differs from the rest without repeating what it shares.
  - **Costs:** A setting may come from any of several files, so finding where a value came from takes a look up the tree; every reader of the configuration has to merge.
  - **Shape** (summary):

    ```text
    spottor.toml  ->  docs/spottor.toml  ->  docs/spec   (nearer wins, key by key)
    ```

- **Option** `one`: One file at the root of the repository, for every spec in it.
  - **Gains:** One place to read every setting; nothing to merge; what applies is plain to see.
  - **Costs:** Every spec of a repository gets the same settings, or the file needs a table for each spec, which grows with the repository.
  - **Shape** (summary):

    ```text
    spottor.toml   # the only file; every spec of the repository shares it
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The configuration is a TOML file at the root or in each directory below it, where nearer files win key by key.

- **Chosen:** `cascade`. Because: A part of a repository can then differ, as in Cargo, and a cascade of this kind was asked for from the start.
- **Rejected:** `one`. Because: A large repository has parts with other needs.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="store-d010"></a>STORE-D010 Which spec a run uses, given where it runs

> A run uses the spec around the place where it runs, else the specs at or below it, else the one spec in the repository.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `spec`

**Summary.**

A repository may hold several specs, and spottor runs from many places: the root, inside a spec, in the source. Each command has to know which spec, or specs, it acts on; a poor rule gives "no spec" in ordinary places, or acts on a spec the user did not mean.

**Overview.**

A **spec directory** is a directory that holds `spec.json`. The **root** is the repository's: the nearest `.git` above. `--spec DIR` names one spec; `--repo DIR` names the repository.

Places a run starts from:
- the root, in a repository with one spec or with several;
- inside a spec, such as `docs/spec/needs/`, when an agent works on its files;
- in the source, such as `src/cli/`, when an agent anchors code;
- a directory that holds several specs below it.

It touches NEED-022 (spottor fits any repository's layout), F19 (spottor works in any directory), CLI-D019 (typed paths read from where spottor runs), the configuration of a spec (STORE-D009), the current spec of AUTO-D005, and STORE-R009, STORE-R015 and STORE-R016.

**Detail.**

**One repository, two specs.**

```text
/                     .git  spottor.toml
/docs/spec/           spec.json  needs/  areas/
/tools/gen/spec/      spec.json
/src/cli/
```

- From `/`: both specs, for `check`; a write has to name one.
- From `/docs/spec/needs/`: the spec that holds it, or none, if only directories below count.
- From `/src/cli/`: neither spec is around it or below it, and the repository holds two, so there is no single answer.

**Cargo** walks up from the current directory to the nearest `Cargo.toml`; a workspace root covers its members, and `-p` names one of them.

**toulmin 0.6.0** had one spec for each repository, found through the configuration at the root, which it found by walking up.

**Hard cases.**
- A spec inside another spec's directory.
- A run in `/src/` of a repository with exactly one spec: nothing is around or below, yet only one answer is possible.
- A spec above the root, outside the repository.

**Record.**

Session 2, batch 11, follow-up 2 (2026-11-25) gave the rule for which specs a run covers: it works like Cargo; inside a spec's directory, only that spec; at the root of the repository, every spec found below. The agent read it, to confirm, as also covering a run in a subdirectory of a spec, such as its `needs/`. STORE-D004 was written from it: a run covers each spec at or below the directory where it runs. Under STORE-D004 a run in a spec's `needs/` or in `src/` found no spec.

The question was put again in the design of context (`docs/drafts/context-writing.md`, part 3, 2026-11-26).

- **Refers to:** [NEED-022](../needs.md#need-022) It fits any repository's layout; [CLI-D019](../areas/CLI.md#cli-d019) Where a path typed on the command line is read from; [STORE-D004](../areas/STORE.md#store-d004) A run covers the specs below it (retired); [STORE-D009](../areas/STORE.md#store-d009) How the configuration is found and combined; [AUTO-D005](../areas/AUTO.md#auto-d005) Which spec active time belongs to; [STORE-R009](../areas/STORE.md#store-r009) Each spec below the run; [STORE-R015](../areas/STORE.md#store-r015) The spec around the run; [STORE-R016](../areas/STORE.md#store-r016) The only spec

**Question.** Which spec, or specs, does a run use, given the directory where it runs?

- **Option** `around`: The spec around the place where it runs; else the specs at or below it; else the one spec of the repository.
  - **Gains:** It works from any directory, as Cargo does: inside a spec, in the source, at the root.
  - **Costs:** Three rules in order to learn; a run in the source of a repository with several specs still has to name one with `--spec`.
  - **Shape** (summary):

    ```text
    cd docs/spec/needs && spottor show STORE-R004    # uses docs/spec
    ```

- **Option** `below`: Only the specs at or below the place where it runs.
  - **Gains:** One rule, easy to state; a run at the root covers everything, as a Cargo workspace does.
  - **Costs:** A run inside a spec's subdirectory, or in the source, finds no spec, though the answer is plain.
  - **Shape** (summary):

    ```text
    cd docs/spec/needs && spottor show STORE-R004    # error: no spec at or below this directory
    ```

- **Option** `one`: One spec for each repository, found from anywhere in it, as toulmin 0.6.0 did.
  - **Gains:** No question of which spec: every run uses the one; the simplest rule.
  - **Costs:** A repository cannot hold the specs of two products, or a tool's spec beside the product's.

- **Chosen:** `around`. Because: spottor then works from any directory, as Cargo does, while the root stays the root of git. The answer in the first batch on context asked that spottor work as Cargo does, wherever it runs.
- **Rejected:** `below`. Because: A run inside a spec or in the source finds no spec.
- **Rejected:** `one`. Because: A repository can hold several products.

### <a id="store-d011"></a>STORE-D011 Where a user reads the default of every option

> The repository of spottor holds an example configuration that sets every option to its default, held to the code by a test.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `code`, `spottor`, `test`

**Summary.**

Where a user finds the default of every configuration option, and how that stays true as the code changes (NEED-032). A default written in one place and coded in another drifts, and a user then sets an option to what they believe is its default.

**Overview.**

The configuration has about ten sections (STORE-D009) and one level for each of more than sixty checks. Each default lives in the code: the value the code takes when the option is not set.

Three places could show them:
- a document, `docs/format.md`;
- an example file that sets each option to its default;
- the tool itself, printing the defaults it holds.

The trouble is **drift**: a change to a default in the code that the document does not follow.

It touches NEED-032, STORE-R017, the configuration (STORE-D009) and the levels of checks (F42).

**Detail.**

**Shapes.**

```toml
# spottor.example.toml (an excerpt)
[output]
# Output longer than this many lines goes to a file.
limit = 200

[lints]
stray-file = "warn"                      # S005
```

```text
$ spottor config --defaults      # prints the same, from the code
```

**Hard cases.**
- An option with no default, such as `[spec] vocabulary`: a file can show it only as a comment, with an example.
- A test both ways: the example's values equal the code's, and every option the code reads is in the example.
- A repository's own configuration sets values that differ from the defaults; it is not the example.

**Comparable tools.** rustfmt prints its defaults with `rustfmt --print-config default`. Cargo documents its configuration in a book.

**Record.**

It came up in the design of context, round 1 (2026-11-26), while the defaults of the `[context]` section were being set. The same day, two settings the spec asked for were found missing from the configuration, `[guide] disagree` and `[activity] checkin_after` (`docs/drafts/options/decision-context-batch-1.md`).

- **Refers to:** [NEED-032](../needs.md#need-032) The documented defaults are the tool's defaults; [STORE-R017](../areas/STORE.md#store-r017) An example configuration; [STORE-D009](../areas/STORE.md#store-d009) How the configuration is found and combined

**Question.** Where does a user find the default value of every option of the configuration?

- **Option** `docs`: The defaults written in the format document only.
  - **Gains:** One document describes every file of spottor; no file and no command to add.
  - **Costs:** Nothing holds the document to the code, so a changed default drifts unseen.
  - **Shape** (summary):

    ```text
    docs/format.md: "[output] limit, default 200 lines"
    ```

- **Option** `example`: An example configuration, `spottor.example.toml`, sets every option to its default, held to the code by a test both ways.
  - **Gains:** A user reads every default, with a comment, in one file and without the tool; the test fails when the file and the code differ.
  - **Costs:** One more file to keep, and a test that has to learn each new section; an option with no default shows only as a comment.
  - **Shape** (summary):

    ```toml
    [output]
    limit = 200   # spottor.example.toml
    ```

- **Option** `printed`: A command prints the defaults from the code.
  - **Gains:** Nothing can drift: the output is the code's own values.
  - **Costs:** No file to read without the tool; the comment on each option lives in the code; a user cannot browse it on GitHub.
  - **Shape** (summary):

    ```text
    spottor config --defaults
    ```


- **Chosen:** `example`. Because: A user reads every default in one file, and the test fails when the file and the code differ.
- **Rejected:** `docs`. Because: Nothing holds them to the code, so they drift.
- **Rejected:** `printed`. Because: There is no file to read without the tool, and the comment on each option would live in the code.

### <a id="store-d012"></a>STORE-D012 How a spec records the format it is written in

> A spec records the version of its format.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`

**Summary.**

Whether a spec records the version of the format its files are in, and in what form. Without it, an older binary can misread a newer spec, or an upgrade can break a spec without anyone seeing it (NEED-023).

**Overview.**

The **format** is the shape of the files on disk, as `docs/format.md` describes it. Two cases need care:
- an older binary meets a spec written by a newer one, say on a CI machine nobody upgraded;
- a newer binary meets a spec in an older format, after a field was renamed or split.

Two tools are at hand:
- a **record**: a version that spottor writes into the spec itself;
- a **pin**: a minimum version of the tool, set by hand in the configuration, as toulmin 0.6.0's `requires`.

How a spec in an older format is moved forward is a question of its own (STORE-D013).

It touches NEED-023, NEED-024 (a newer spec is read when nothing breaks), and the requirements on newer formats (STORE-R007, STORE-R014).

**Detail.**

**Scenario.** A team upgrades spottor, and the new build adds a field to every decision. A CI job still runs the old build.
- With no record, the old build meets a field it does not know. It either reports every decision as malformed, with no hint that the tool is too old, or it skips the field and may write the files back without it.
- With a record, the old build reads the newer version first and refuses with a clear message.
- With a pin, the team must have raised the pin by hand when it upgraded.

**What a record holds.** The version of the tool that last wrote the spec, or a format version of its own, kept apart from the tool's. A format version lets two releases that did not change the format read each other's specs. Session 1 batch 5 Q4 asked this.

**Who writes the record.** If `check` updated it, a hook or a CI run would change the working tree. If only write commands update it, a spec that is only checked keeps an old record.

**What a pin covers that a record does not.** A newer binary whose checks are stricter, before any write has happened.

**Comparable tools.** git records a format version in each repository's configuration (`core.repositoryformatversion`) and refuses one it does not know.

**Record.**

F17 (nikessel, 2026-11-23) reversed 0.6.0's rule of reading only the files its own version writes. It asked for semantic versioning, format changes marked as compatible or breaking, and a record of the version that wrote the spec, which the tool overwrites. F23 then put compatibility off until the first release (WONT-001).

Session 1 batch 3 Q3 asked how a pin and a record combine, with four options: both; the record only, an older binary refusing; the pin only; the record only, written by write commands and never by `check`. The agent put first both, with the record never written by `check`. Later follow-ups, batch 4 Q3 and batch 5 Q4, asked what an older binary does with a newer record; STORE-R007 and STORE-R014 carry those answers.

It was first ruled together with how a spec moves to a newer format, as STORE-D003, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-023](../needs.md#need-023) An upgrade never silently breaks a spec; [NEED-024](../needs.md#need-024) A newer spec is read when nothing breaks; [STORE-R007](../areas/STORE.md#store-r007) A newer format is refused; [STORE-R014](../areas/STORE.md#store-r014) A newer format with the same first number is read; [STORE-D003](../areas/STORE.md#store-d003) How a spec records its format and moves to a newer one (retired); [STORE-D013](../areas/STORE.md#store-d013) How a spec moves to a newer format

**Question.** How does a spec record the format it is written in?

- **Option** `both`: A pin in the configuration and a record in the spec, the record written only by write commands, never by `check`.
  - **Gains:** Each covers what the other misses, misread formats and stricter checks; `check` never changes the working tree.
  - **Costs:** Two version fields to explain and keep; the pin still goes stale by hand; a spec that is only checked keeps an old record.
- **Option** `none`: No version record: each binary reads every spec as if it were in its own format.
  - **Gains:** Nothing to write or keep in step; no field changes on an upgrade, so an upgrade adds nothing to a diff.
  - **Costs:** An older binary misreads a newer spec, or reports every new field as an error with no hint why; nothing tells which specs need a migration.
- **Option** `pin`: A minimum tool version set by hand in the configuration, as 0.6.0's `requires`, and no record.
  - **Gains:** It covers stricter checks too; one line, set on purpose, readable without the tool.
  - **Costs:** Kept current only by hand, so it goes stale; it says what a team wants, not which format the files are in.
  - **Shape** (summary):

    ```toml
    requires = ">=0.7"
    ```

- **Option** `record`: The spec records the version of its format, kept right by every write.
  - **Gains:** Each binary knows what it reads before reading it, and refuses a newer format with a clear message.
  - **Costs:** A field every write keeps right; it says nothing of a newer binary's stricter checks.
  - **Shape** (summary):

    ```json
    "format": "1.2"
    ```


- **Chosen:** `record`. Because: An upgrade then never breaks a spec unseen.
- **Rejected:** `both`. Because: The pin adds a field kept by hand, beside a record that already tells a binary which format it reads. The agent put this option first.
- **Rejected:** `none`. Because: A newer format would then be misread.
- **Rejected:** `pin`. Because: A pin is set by hand and goes stale, and it says nothing of which format the files are in.

### <a id="store-d013"></a>STORE-D013 How a spec moves to a newer format

> A check with the fix flag moves a spec to the format version of the binary.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`

**Summary.**

How a spec written in an older format is brought forward to the one a newer binary writes. A **migration** rewrites files from one format to the next; the question is how a user runs it, and so where it is found and documented.

**Overview.**

The **format** is the shape of the files on disk, and a spec records the version of its format (STORE-D012). A newer binary that meets an older version has to read it, refuse it, or move it forward.

A **migration** is the step that rewrites files from an older format to a newer one, where it can, with guidance for the agent where it cannot.

spottor applies its other fixes through one flag on `check`, as `cargo clippy --fix` does (F31). A migration could be one more fix, or a command of its own.

Until spottor is first published, it owes no compatibility with files an earlier build wrote (WONT-001), so migrations matter from the first release on. Whether the migration is built before a format changes is asked apart (STORE-Q005).

**Detail.**

**Scenario.** A release renames a field of every decision. A user upgrades and runs `check`.
- With the fix flag: `check` reports the old format and says to run `check --fix`, which rewrites every decision and the record.
- With a command: `check` says to run `spottor migrate`, a step of its own.

**Hard cases.**
- **A change no rule can make**, such as a field split in two by meaning: the migration stops and says what the agent or author has to decide.
- **A spec two versions behind:** migrations chain, each from one version to the next.
- **A migration that stops halfway** has to leave a spec that a binary of one of the two versions still reads.

```sh
spottor check --fix        # moves the format with the other fixes
spottor migrate            # a command of its own
```

**Record.**

F17 (nikessel, 2026-11-23) asked for a `migrate` command that moves a spec forward where it can, and guidance for the agent where it cannot. F31 (2026-11-24) made fixes a flag on `check`, as `cargo clippy --fix`, rather than commands of their own, and so set the migration aside as a command.

It was first ruled together with how a spec records its format, as STORE-D003, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-023](../needs.md#need-023) An upgrade never silently breaks a spec; [WONT-001](../needs.md#wont-001) No compatibility on disk before the first release; [STORE-D003](../areas/STORE.md#store-d003) How a spec records its format and moves to a newer one (retired); [STORE-D012](../areas/STORE.md#store-d012) How a spec records the format it is written in; [STORE-Q005](../areas/STORE.md#store-q005) When the migration of a spec's format is built

**Question.** How does a spec written in an earlier format move to the format of a newer binary?

- **Option** `command`: A `migrate` command of its own that moves a spec forward.
  - **Gains:** A migration is a step of its own, run on purpose and easy to find in the documents.
  - **Costs:** One more command to learn; fixes then live in two places, and a user has to know which one moves the format.
- **Option** `fix`: `check --fix` moves a spec in an older format to the version of the binary, with the other fixes.
  - **Gains:** A spec moves forward with the command users already run for fixes; one place for every rewrite.
  - **Costs:** A migration is one fix among many, harder to run on its own; each format change needs a migration written and tested.

- **Chosen:** `fix`. Because: The migration then runs where fixes already run.
- **Rejected:** `command`. Because: Fixes are one flag on `check`, not commands of their own.

## Questions

### <a id="store-q001"></a>STORE-Q001 Which directories the walk for specs skips

> Which directories does spottor skip when it looks for specs below a directory?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

To find the specs below a directory, spottor walks the file system. What the walk skips decides how fast a run is in a repository with `node_modules`, whether copies of a spec in build output are checked, and whether a real spec is missed without a word.

**Overview.**

A **spec** is a directory that holds `spec.json`. Since STORE-D010 the walk serves four cases: a run inside no spec covers the specs below it (STORE-R009); a run with none around or below looks for the repository's only spec from the root (STORE-R016); `--repo` covers every spec; and the message that counts the specs when none can be chosen.

The walk skips every directory whose name starts with a dot and every `target`, at any depth, and it stops at a spec's directory (`Repo::find_specs`). The search upward for the spec around a directory skips nothing, so a spec under `.config/` is used from inside it but never found from the root.

Content files are listed through git; finding specs is a walk of its own.

**Suggested:** git. It skips what the project already ignores, with no setup, and specs and content are then listed by one rule.

**Why you:** it decides which specs spottor does not see, without a word, by a rule no requirement states.

**Detail.**

**Three effects.**
- **Speed.** A JavaScript project's `node_modules` can hold tens of thousands of directories. Since STORE-R016, a run in `src/` of a repository with no spec below walks the whole repository, so every such run pays for them.
- **Specs that are not specs.** A docs site that copies `docs/spec/` into `public/` or `dist/`; a vendored library that ships its own spec; a test fixture under `tests/fixtures/`. Each one found is checked and its errors reported, and a write from the root then needs `--spec`.
- **Specs missed without a word.** A spec under `.config/`, the directory F19 allows for `spottor.toml`, or under any directory named `target`, is never found from the root.

**A spec inside a spec.** The walk does not look below a spec, so a nested spec is checked only from inside it. Every option keeps that unless you say otherwise; whichever you pick, a requirement should state it.

**Comparable tools.** ripgrep and fd skip hidden directories and honour `.gitignore` by default. Cargo walks up to find a manifest, and lists the members of a workspace by name or pattern rather than by searching.

**Effort to change.** `git` and `list` change `find_specs` and its test; `list` adds a key to `[spec]`.

**Record.**

The fidelity review after the build (2026-11-25, finding 32) found the rule in `find_specs`, called the choice of directories a ruling, and noted that the rule for a nested spec is stated nowhere. It went to `least-confident.md` and became the blind brief RV-RULE-07 (`docs/drafts/review/03-rulings-a.md`, 2026-11-26). Since then STORE-D010 has added the search upward and the fallback to the only spec, which widen where the walk runs. toulmin 0.6.0 had one spec for each repository and never walked down.

- **Refers to:** [STORE-R009](../areas/STORE.md#store-r009) Each spec below the run; [STORE-R016](../areas/STORE.md#store-r016) The only spec; [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs

- **Option** `fixed`: Skip every directory whose name starts with a dot and every `target`, at any depth, with no setting.
  - **Gains:** No setting and no git call; fast, and it fits the layout of Rust projects.
  - **Costs:** `node_modules`, `dist` and `vendor` are walked and searched; a spec under `.config/` or any `target` is never found from the root, and nothing says so.
  - **Shape** (summary):

    ```rust
    let skip = name.starts_with('.') || name == "target";
    ```

- **Option** `git`: Walk only what git would list: tracked files, and untracked files that are not ignored; outside git, a fixed list.
  - **Gains:** `node_modules`, build output and anything else the project ignores are skipped with no setup; a spec copied into ignored output is not found.
  - **Costs:** A spec someone ignored is invisible; a tracked vendored spec is still found; each run asks git, and there are two rules, inside git and outside.
  - **Shape** (summary):

    ```text
    git ls-files --cached --others --exclude-standard -- '*spec.json'
    ```

- **Option** `list`: Skip dot directories, `target` and `node_modules` by default, and read more names to skip from `[spec]` in the configuration.
  - **Gains:** Explicit; a team adds `vendor` or `dist` once, and the rule reads the same with git or without it.
  - **Costs:** One more setting; an unusual build directory is walked until someone names it; a nearer configuration cannot change a walk that starts before it is found.
  - **Shape** (summary):

    ```toml
    [spec]
    skip = ["dist", "vendor"]   # added to ".*", "target", "node_modules"
    ```


- **Answer:** open

### <a id="store-q002"></a>STORE-Q002 What else may sit in a spec directory

> Which unknown files and directories in a spec, outside the kind directories, does spottor report?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A spec is a directory with a fixed layout, and a name outside it is never read. A misspelled kind directory then loses its items without a word, while a README beside the spec is harmless. Which unknown names spottor reports decides between the two.

**Overview.**

The layout (STORE-D005, `docs/format.md`): `spec.json`, `dictionary.json`, `code.json`, optional `findings.md` and `activity.log`, `.gitattributes`, a directory for each spec-wide kind (`needs/`, `non-goals/`, `groups/`, `dimensions/`, `reports/`), `areas/CODE/` with `area.json`, `dictionary.json` and a directory for each area kind, `.retired/`, and `views/`.

Reported as `S005 stray-file`, a warning: a file inside a kind directory not named `NNN.json`, and a name inside `areas/` that is not an area code or not a directory. Never reported: any other name at the top of a spec, inside an area's directory, or inside `.retired/`.

Hand edits are allowed (STORE-D008), and each check's level is set in `[lints]` (F42).

**Suggested:** extras. It catches the misspelled directory and keeps the usual neighbours of a spec quiet.

**Why you:** it sets what you may keep beside a spec, and how strict spottor is about it (F43).

**Detail.**

**Scenario.** An agent writing by hand creates `spec/non_goals/004.json` for `spec/non-goals/004.json`, or `spec/areas/CORE/requirment/012.json`. The item does not exist for spottor: it is not loaded, not checked, not in the views, and `spottor check` passes. Its number can even go to the next new item, since only loaded, unreadable, retired and moved ids count.

**What belongs there by right.**
- a `README.md` that tells a visitor on GitHub what the directory is;
- a nearer `spottor.toml`: the configuration cascades along the path to a spec, the spec's own directory included (STORE-R008);
- files other tools leave, such as an editor's;
- the temporary file of a write cut short, such as `.spec.json.spottor-tmp-PID`.

**toulmin 0.6.0** reported any file or directory outside its layout as an error, with a help that listed what a spec and an area hold; a README in a spec directory was an error there too.

**Effort to change.** A listing of two levels in the loader, a list of names for `extras`, a rule of distance for `near`, and a test. No change of format.

**Record.**

The error-handling review after the build (2026-11-25, finding 14) found that unknown files and directories at the top of a spec or of an area are never reported. The agent left it, since reporting them needs a ruling on what else may live in a spec. It went to `least-confident.md` and became the blind brief RV-RULE-11 (`docs/drafts/review/04-rulings-b.md`, 2026-11-26). nikessel said earlier that defaults lean strict: "a few false positives over one missed review" (F43, session 2 batch 7 Q5).

- **Refers to:** [STORE-D005](../areas/STORE.md#store-d005) Where each item's file sits in a spec; [STORE-D008](../areas/STORE.md#store-d008) Whether spec files may be edited by hand; [STORE-R008](../areas/STORE.md#store-r008) The configuration cascades

- **Option** `all`: Report any file or directory the layout does not name, at the top of a spec, of an area or of `.retired/`, as a stray file.
  - **Gains:** No item is ever lost without a word; one rule, as in 0.6.0.
  - **Costs:** A README or a nearer `spottor.toml` warns until its level is lowered; the list of the layout has to grow with the format.
  - **Shape** (summary):

    ```text
    warning[S005]: spec/README.md is not part of the layout
    ```

- **Option** `extras`: As `all`, but a fixed list is always accepted: `README.md` in any case, `spottor.toml`, `.config/` and other dot files.
  - **Gains:** A misspelled directory is caught, and the usual neighbours stay quiet.
  - **Costs:** A fixed list to keep and document; a file not on it, say `NOTES.md`, still warns.
  - **Shape** (summary):

    ```text
    warning[S005]: spec/areas/CORE/requirment is not part of the layout    (README.md: quiet)
    ```

- **Option** `near`: Report an unknown name only when it is close to a name of the layout, with "did you mean `non-goals/`?".
  - **Gains:** It catches the likely mistake and never bothers a README.
  - **Costs:** A rule of distance to choose and test; a name that is not close but holds item files, such as `old-needs/001.json`, passes.
  - **Shape** (summary):

    ```text
    warning[S005]: spec/non_goals is not part of the layout; did you mean non-goals/?
    ```

- **Option** `none`: Report nothing outside the kind directories and `areas/`; the rest of a spec directory is the user's.
  - **Gains:** No false alarms; a spec directory can hold anything.
  - **Costs:** A misspelled kind directory loses its items without a word, and `check` passes.

- **Answer:** open

### <a id="store-q003"></a>STORE-Q003 Whether a retired item keeps a file of its own

> Should retired items also get a file each, or should the requirement on a file for each item speak of live items only?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

STORE-R011 says each item is held in a file of its own. Live items are; retired items and tombstones share one file for each kind under `.retired/`. Either the statement narrows to live items, or retired items get a file each.

**Overview.**

An item is **retired** when it is deleted or superseded; a **tombstone** records that a deleted id was used, so it is never given again. F10 ruled that retired items leave the main files for "a hidden dot file (or files)" that spottor still reads. The layout uses one file for each kind: `.retired/requirement.json` holds every retired requirement and tombstone, keyed by id (`src/store/layout.rs::retired_path`). STORE-D005's ruling names "a file of retired items".

The fidelity review found that the statement claims more than its decision.

**Suggested:** live. The ruling already says so, and a file each moves every retired item for a gain git rarely needs.

**Why you:** F10 left the choice between one hidden file and several open, and F10 is your ruling.

**Detail.**

**What differs in practice.**
- **Merges.** Two branches that each retire a requirement both edit `.retired/requirement.json`. The entries are sorted by id, so they usually land apart and merge; two ids next to each other can conflict. With a file each, they never touch.
- **Ids that collide.** With a file each, two branches that retire under the same id meet as an add/add conflict, as live items do. In a shared file git may keep both; spottor then reports the id held twice (M002).
- **Retiring.** With a file each, retiring is a move of one file, which git shows as a rename; in a shared file it is a removal and an edit.
- **Count.** This spec holds retired items of two kinds, decisions and requirements.

```text
live   .retired/decision.json          {"items": {"STORE-D004": {…}}, "tombstones": {…}}
each   .retired/decisions/004.json     tombstones: in a file of their own, or one each
```

**Record.**

Finding 46 of the fidelity review after the build (2026-11-25) listed STORE-R011 among statements that claim more than their decisions, with the rewording left to nikessel (`least-confident.md`, spec rewordings). The blind brief RV-STORE-D005 (2026-11-26) noted the same loose end. No brief was written for it.

- **Refers to:** [STORE-R011](../areas/STORE.md#store-r011) A file for each item; [STORE-D005](../areas/STORE.md#store-d005) Where each item's file sits in a spec

- **Option** `each`: Give each retired item a file of its own, `.retired/<kind>/NNN.json`, as live items have.
  - **Gains:** The statement holds as written; one rule for every item; retiring is a rename git can follow, and collisions show as conflicts.
  - **Costs:** A change of format: the layout, the loader, the writer, the converter and tests; many small hidden files; tombstones still need a place.
  - **Shape** (summary):

    ```text
    .retired/decisions/004.json   .retired/requirements/011.json
    ```

- **Option** `live`: Narrow the statement to live items; retired items and tombstones keep one file for each kind.
  - **Gains:** No file moves and no change of format; the statement then says what holds, and F10's hidden file stays as it is.
  - **Costs:** Retiring in two branches edits one shared file, which can conflict; a retired id that collides is caught by spottor, not by git.
  - **Shape** (summary):

    ```text
    spottor SHALL hold each live item in a file of its own.
    ```


- **Answer:** open

### <a id="store-q005"></a>STORE-Q005 When the migration of a spec's format is built

> Should the migration that STORE-D013 rules be built, held as a deferred requirement, or left out of the spec until a format changes?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

STORE-D013 rules that `check --fix` moves a spec in an older format to the binary's version. Nothing does: `--fix` only moves anchors, and no requirement states a migration. The only format is 1.0, so nothing needs one yet; the question is how the promise is held until then.

**Overview.**

A spec records `format.version` (`MAJOR.MINOR`, 1.0) in `spec.json`. A newer major is refused (STORE-R007), and a newer minor is read but never written (STORE-R014). An older version is read as if it were the binary's own: no step rewrites it, and nothing warns that it is older, which F29 asked for.

Until spottor is first published, no compatibility on disk is owed (WONT-001), so the first migration is needed at the first change of format after the first release.

A ruling cannot change in place: a change of meaning is a new decision that supersedes STORE-D013.

**Suggested:** defer. The promise stays on record and comes back at the event that makes it real, with no code for a case that cannot happen yet.

**Why you:** STORE-D013 is your ruling (F17, F29); what it promises, and when, is yours to change.

**Detail.**

**What each option leaves in the spec.**

```text
defer   STORE-Rxxx: WHEN check runs with --fix on a spec in an older format, spottor
        SHALL rewrite the spec in the format of the binary.
        deferred: build, until the first change of format after the first release
build   code: a list of migration steps (empty), `check --fix` writes the record,
        a warning when a spec is older
narrow  STORE-D013 retires; STORE-D012 alone says a spec records its format version
```

**F29's warning.** F29 also asked that `check` warn when a spec was written by an older version. Any option can add it; while there is one format version, it never fires.

**Deferral.** A deferral holds one act on an item, such as building it, until a point: a date, or a named event with a backstop (REVIEW). "The first change of format after the first release" would be an event someone fires by hand.

**Record.**

Found by the fidelity review after the build (2026-11-25), as an extra to finding 46: STORE-D003 says `check --fix` migrates the format, and no code and no requirement do. It went to `least-confident.md` under decisions no code carries. No brief was written for it. Before that, F17 (2026-11-23) asked for a `migrate` command and a record the tool writes, F29 settled on the record and a fix, and F31 (2026-11-24) made fixes a flag on `check`.

- **Refers to:** [STORE-D013](../areas/STORE.md#store-d013) How a spec moves to a newer format; [STORE-R007](../areas/STORE.md#store-r007) A newer format is refused; [STORE-R014](../areas/STORE.md#store-r014) A newer format with the same first number is read; [WONT-001](../needs.md#wont-001) No compatibility on disk before the first release

- **Option** `build`: Build the path now: an empty list of migration steps, `check --fix` writing the binary's version, and a warning when a spec is older.
  - **Gains:** The first change of format only adds a step; F29's warning exists from the start.
  - **Costs:** Code and tests with nothing to migrate, before WONT-001 asks for any compatibility.
  - **Shape** (summary):

    ```rust
    const MIGRATIONS: &[(FormatVersion, fn(&mut Value))] = &[];   // check --fix runs each newer step
    ```

- **Option** `defer`: Write the migration as a requirement now, deferred until the first change of format after the first release.
  - **Gains:** The promise is on record and comes back by itself; no code for a case that cannot happen yet.
  - **Costs:** One more deferred item, and an event someone has to fire; STORE-D013 stays ahead of the code until then.
  - **Shape** (summary):

    ```text
    spottor new requirement --area STORE ... && spottor defer STORE-Rxxx --act build --until EVENT
    ```

- **Option** `narrow`: Retire STORE-D013, so that STORE-D012 alone rules on the format, and leave migration to a decision of its own when a format first changes.
  - **Gains:** No ruling says more than the code holds, and no item waits on an event.
  - **Costs:** F17's wish for migration has no item until someone remembers it; a decision to write later.
  - **Shape** (summary):

    ```text
    spottor status STORE-D013 retired --cause "other:..."   (STORE-D012 stays)
    ```


- **Answer:** open

### <a id="store-q006"></a>STORE-Q006 How spottor treats configuration it does not know

> Should an unknown section or key of the configuration stop the run, be a check with a level, or be a warning?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

An unknown section or key in any `spottor.toml` stops every run with an error, and no requirement states it. It catches typos, and it also stops an older spottor on a configuration written for a newer one.

**Overview.**

`Config::load` knows ten sections: `spec`, `lints`, `output`, `govern`, `activity`, `compare`, `review`, `parsers`, `guide` and `context`. Any other, in any file of the cascade, stops the run with an error that names the file and the section. Each section refuses keys it does not know as well. This is not a check with a level, so `[lints]` cannot lower it. `[compare]` is accepted, though nothing reads it.

toulmin 0.6.0 refused unknown keys in `toulmin.toml` too. Cargo warns about an unused key in a manifest and goes on.

**Suggested:** check. Strict by default, as F43 asks, and a team that runs two versions of spottor can lower it.

**Why you:** it sets how strict spottor is with your own files (F42, F43), and whether a team has to upgrade spottor in step.

**Detail.**

**Two scenarios.**
- A typo: `[lint]` for `[lints]`. If it were ignored, every level would stay at its default while the user believes their levels hold. An error, or a check that denies, stops this at once.
- Versions: a newer spottor adds a section, and the repository's configuration sets it. A CI job on an older spottor then fails before any check, though the spec itself reads fine. NEED-024 asks for the same tolerance with specs.

**A check with a level.** The loader would collect what it does not know and report it as a diagnostic, deny by default. `[lints]` is read first, so a level set there applies to it.

```text
error[S006]: spottor.toml has a section `[lint]` spottor does not know (known: spec, lints, ...)
```

**Record.**

The review of tests after the build (2026-11-25, findings 10 and 11) unanchored the test `an_unknown_section_is_an_error` from STORE-R008, which it does not prove, and noted that no requirement says an unknown section is an error. It went to `least-confident.md` under behaviour no requirement states. No brief was written for it.

- **Refers to:** [STORE-R008](../areas/STORE.md#store-r008) The configuration cascades; [STORE-D009](../areas/STORE.md#store-d009) How the configuration is found and combined; [NEED-024](../needs.md#need-024) A newer spec is read when nothing breaks

- **Option** `check`: Report it as a check of the store group, deny by default, with a level that `[lints]` can set.
  - **Gains:** Strict by default; a team running two versions lowers it to warn; it shows among the other findings.
  - **Costs:** The loader has to read past what it does not know; one more code; a lowered level lets a typo pass.
  - **Shape** (summary):

    ```toml
    [lints]
    unknown-config = "warn"   # S006, deny by default
    ```

- **Option** `error`: Keep the error, and state it in a requirement: an unknown section or key stops the run.
  - **Gains:** A typo never silently does nothing; one rule; no code to change, one requirement to add.
  - **Costs:** A configuration written for a newer spottor stops every older one, and nothing can lower it.
  - **Shape** (summary):

    ```text
    IF a configuration file holds a section or key that spottor does not know, THEN spottor SHALL refuse to run.
    ```

- **Option** `warn`: Always a warning: the unknown part is ignored, and the run goes on.
  - **Gains:** Older binaries keep working with newer configurations, as Cargo does with manifests.
  - **Costs:** A typo leaves settings at their defaults with only a warning to say why, against F43's lean to strict.
  - **Shape** (summary):

    ```text
    warning: spottor.toml: section `[report]` is not known to this spottor; ignored
    ```


- **Answer:** open

## Retired

- <a id="store-d003"></a>STORE-D003 How a spec records its format and moves to a newer one: retired 2026-11-27 (split into STORE-D012 and STORE-D013)
- <a id="store-d004"></a>STORE-D004 A run covers the specs below it: retired 2026-11-26 (superseded by [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs)
- <a id="store-q004"></a>STORE-Q004 Whether spottor keeps an index of content hashes: retired 2026-11-27 (answered)
