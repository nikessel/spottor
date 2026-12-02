# CLI: Command line

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The commands, their output and exit codes, the levels of diagnostics, and the way a spec moves between branches and areas.

- **Risk:** low
- **May depend on:** [ANCHOR](../areas/ANCHOR.md) Governed content, [AUTO](../areas/AUTO.md) Automation, [LANG](../areas/LANG.md) Controlled language, [MODEL](../areas/MODEL.md) Item model, [PARSE](../areas/PARSE.md) Parsers, [REVIEW](../areas/REVIEW.md) Review, [STORE](../areas/STORE.md) Storage, [VIEW](../areas/VIEW.md) Views
- **Autonomy:** default autonomous, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area STORE handles this dimension for this area. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area STORE handles this dimension for this area. |
| [DIM-003](../needs.md#dim-003) Malformed files | excluded: The area STORE handles this dimension for this area. |

## Requirements

### <a id="cli-r001"></a>CLI-R001 A write that adds an error

> IF a write adds an error, THEN spottor SHALL refuse it with the errors that it adds.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [CLI-D004](../areas/CLI.md#cli-d004) What happens to a write that would add an error
- **Terms:** `spottor`
- **Implemented in:** `src/write/mod.rs::<Transaction<'a,Changed>>::check` (before:autonomous), `src/cli/output.rs::print_refusal` (before:autonomous)
- **Enforced in:** test: `tests/transaction.rs::a_write_that_adds_an_error_is_refused_and_nothing_is_written` (before:autonomous), test: `tests/transaction.rs::an_error_already_there_does_not_block_another_write` (before:autonomous), test: `tests/lang.rs::a_write_that_adds_a_language_error_is_refused` (before:autonomous), test: `tests/transaction.rs::a_second_error_with_the_code_and_subject_of_one_already_there_is_refused` (before:autonomous)

**Summary.**

A write is checked before it lands, so an error is caught while its author can still fix it, and the refusal lists exactly what the write would add.

**Overview.**

An error is a diagnostic at the deny level after the configuration's levels (CLI-R003). What a write adds is counted by code and subject: an error already there does not block another write, an error that only moved with a renamed item is not new (F20), and a second error of one code on the same item is. A refused write writes nothing and exits 2; whether it should is open (the question on exit codes).

- **Refers to:** [CLI-R003](../areas/CLI.md#cli-r003) Levels from the configuration

### <a id="cli-r002"></a>CLI-R002 A dry run

> WHERE an author asks for a dry run, spottor SHALL show the diff of each file without a write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [CLI-D004](../areas/CLI.md#cli-d004) What happens to a write that would add an error
- **Terms:** `author`, `spottor`
- **Implemented in:** `src/cli/commands/active.rs::save` (before:autonomous), `src/cli/commands/apply.rs::transact` (before:autonomous), `src/write/mod.rs::Access::DryRun` (before:autonomous), `src/write/diff.rs::unified` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_dry_run_toggle_shows_the_log_diff_and_writes_nothing` (before:autonomous), test: `tests/cli.rs::dry_run_prints_the_diff_and_writes_nothing` (before:autonomous), test: `tests/transaction.rs::a_dry_run_shows_the_diff_and_writes_nothing` (before:autonomous), test: `src/write/diff.rs::tests::a_changed_line_shows_as_removed_and_added` (before:autonomous), test: `src/write/diff.rs::tests::a_new_file_diffs_from_dev_null` (before:autonomous), test: `tests/review.rs::a_dry_run_review_writes_nothing` (before:autonomous), test: `tests/parse.rs::a_custom_parser_runs_only_once_the_user_allowed_it` (before:autonomous)

**Summary.**

An author, or an agent, sees what a write would change before it happens, as a diff, without touching any file.

**Overview.**

`--dry-run` is a global flag, so every command that writes takes it, `move` and `active` included. It runs the whole transaction, the check included, so a write that would be refused is refused in a dry run too, and takes no lock. It prints a unified diff of each file that would change; a new file is shown against `/dev/null`.

### <a id="cli-r003"></a>CLI-R003 Levels from the configuration

> spottor SHALL set the level of each diagnostic from the lint levels of the configuration.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [CLI-D006](../areas/CLI.md#cli-d006) How the level of each diagnostic is set
- **Terms:** `diagnostic`, `lint level`, `spottor`
- **Implemented in:** `src/diag/levels.rs::Levels` (before:autonomous), `src/model/allow.rs::<Allows>::insert` (before:autonomous), `src/diag/registry.rs::allowed` (before:autonomous)
- **Enforced in:** test: `src/diag/levels.rs::tests::a_level_is_set_by_code_name_or_group` (before:autonomous), test: `src/diag/levels.rs::tests::a_fixed_code_is_not_lowered_and_says_so` (before:autonomous), test: `src/diag/levels.rs::tests::unknown_keys_and_levels_are_refused` (before:autonomous), test: `tests/cli.rs::a_lint_level_from_the_configuration_applies` (before:autonomous), test: `tests/model_checks.rs::an_item_that_allows_a_code_that_always_stays_an_error_does_not_read` (before:autonomous), test: `src/model/allow.rs::tests::a_code_that_always_stays_an_error_is_not_allowed` (before:autonomous)

**Summary.**

Each project sets how strict each check is, so one spottor serves a strict project and a lenient one (F42).

**Overview.**

`[lints]` takes a code (`R003`), a name (`weak-grounds`) or a group (an area such as `review`, or `strict`, `pedantic`), each set to `allow`, `warn` or `deny`. A code's own entry beats its groups; among groups, the strictest wins. Five codes stay errors whatever the configuration says (S001, S003, M001, M002, C011), and trying to lower one is itself a warning (S004). An unknown key or level is refused. There are no presets.

### <a id="cli-r004"></a>CLI-R004 Long output goes to a file

> IF the output of a command is longer than the limit of the configuration, THEN spottor SHALL write it to a file.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 unlinked at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [CLI-D021](../areas/CLI.md#cli-d021) What spottor does with output too long for its caller
- **Terms:** `spottor`
- **Implemented in:** `src/cli/output.rs::print_diagnostics` (before:autonomous)
- **Enforced in:** test: `tests/cli.rs::output_over_the_limit_goes_to_a_file` (before:autonomous)

**Summary.**

An agent pays for every line of output in its context, so long output goes to a file it can search (F22).

**Overview.**

Over `[output] limit` lines (200 by default), the output goes to `check-output.txt`, or `.jsonl` in JSON, in spottor's own directory (`.git/spottor/`, or `.spottor/` without git), and one line gives the totals, the line count and the path. Only `check` and `lint-text` apply the limit; `show`, `stats`, `which`, `guide` and the diff of a dry run print in full. The statement says any command; which commands it should cover is an open question.

### <a id="cli-r005"></a>CLI-R005 JSON for programs

> WHERE an author asks for JSON, spottor SHALL print one JSON object for each diagnostic.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 unlinked at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [CLI-D020](../areas/CLI.md#cli-d020) Whether spottor prints JSON for programs as well as text for people
- **Terms:** `author`, `diagnostic`, `spottor`
- **Implemented in:** `src/diag/render.rs::render` (before:autonomous)
- **Enforced in:** test: `tests/cli.rs::json_output_is_one_object_per_line` (before:autonomous), test: `tests/cli.rs::output_over_the_limit_goes_to_a_file` (before:autonomous)

**Summary.**

Hooks, CI and other programs read diagnostics without parsing text meant for people (NEED-021).

**Overview.**

`--format json` prints one object per line, with `code`, `name`, `level`, `subject`, `message`, `path` and `help`. Over the output limit, the one line printed is itself a JSON object with the totals, the line count and `written_to`. The statement covers diagnostics only, not the other output of a command.

### <a id="cli-r006"></a>CLI-R006 Exit code for a denied check

> IF a check reports a diagnostic at the deny level, THEN spottor SHALL exit with the status one.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [CLI-D008](../areas/CLI.md#cli-d008) What a command's exit code says
- **Terms:** `diagnostic`, `spottor`, `status`
- **Implemented in:** `src/cli/commands/check.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/cli.rs::deny_warnings_fails_on_a_warning` (before:autonomous), test: `tests/cli.rs::output_over_the_limit_goes_to_a_file` (before:autonomous), test: `tests/review.rs::the_configuration_decides_whether_due_items_fail_the_gate` (before:autonomous)

**Summary.**

A hook or a CI step reads the exit code before any text, so a check that fails must end with its own code.

**Overview.**

`check` exits 1 when any diagnostic is at the deny level after the configuration, `--deny-warnings` and the level of due items (`due-for-review = "deny"`) are applied. `lint-text`, `render --check` and `fmt --check` give 1 when they find something too. Which code a write turned down by the rules, a spec that does not read, and no spec should give is an open question.

### <a id="cli-r007"></a>CLI-R007 Exit code for a failed run

> IF a command is unable to run, THEN spottor SHALL exit with the status two.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [CLI-D008](../areas/CLI.md#cli-d008) What a command's exit code says
- **Terms:** `spottor`, `status`
- **Implemented in:** `src/main.rs::main` (before:autonomous), `src/cli/mod.rs::report_error` (before:autonomous)
- **Enforced in:** test: `tests/cli.rs::init_refuses_without_the_autonomy_setup` (before:autonomous)

**Summary.**

A script must tell a run that could not happen from a check that failed, to report the right fault or to retry.

**Overview.**

Bad arguments (clap's own exit), a configuration error, a held lock, a failing git, no spec found: each ends with 2. So does a write refused for the errors it would add or for its mode, since every error a command returns goes through one path; whether that is right is the open question on exit codes. The enforcer covers one case only: `init` refused without the autonomy setup.

### <a id="cli-r008"></a>CLI-R008 Only new errors against a base commit

> WHERE a check names a base commit, spottor SHALL report only the errors that are new against the base commit.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [CLI-D011](../areas/CLI.md#cli-d011) Which errors a check against a base commit reports
- **Terms:** `base commit`, `spottor`
- **Implemented in:** `src/cli/commands/check.rs::run` (before:autonomous), `src/cli/commands/check.rs::known_at` (before:autonomous), `src/cli/git.rs::<Git>::export` (before:autonomous), `src/cli/git.rs::<Git>::snapshot` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::check_against_a_base_reports_only_the_errors_that_are_new` (before:autonomous), test: `src/cli/git.rs::tests::batch_output_splits_into_each_blob` (before:autonomous), test: `tests/anchor.rs::check_against_a_base_reports_an_anchor_lost_since_the_base` (before:autonomous)

**Summary.**

A pull request should fail for what it broke, not for errors older than it (F20).

**Overview.**

`check --base REV` copies the base commit's tree out of git, checks the spec as it was there, and drops each finding whose code and subject it already had, following moved ids to the ids they hold now; it says how many it hid. A spec missing at the base makes everything new. Two limits: the base is checked with the configuration of the working tree, and a custom parser is not allowed at the base, so its anchors fail there, which can hide a new error of the same kind.

### <a id="cli-r009"></a>CLI-R009 Move to another area

> spottor SHALL let an author move an item to another area under a new id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D010](../areas/CLI.md#cli-d010) What a move does to an item's id
- **Terms:** `author`, `id`, `spottor`
- **Implemented in:** `src/cli/commands/move_item.rs::run` (before:autonomous), `src/cli/commands/move_item.rs::new_id` (before:autonomous), `src/cli/rename.rs::rename` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::move_gives_the_item_the_next_id_of_the_other_area` (before:autonomous)

**Summary.**

Areas get split and items get filed in the wrong place; moving one must not break what cites it (NEED-018).

**Overview.**

`move ID --to AREA` gives the item the next free number of its kind in that area; without `--to`, the next number in its own. Kinds of the whole spec (needs, non-goals, groups, dimensions) have no area and can only be renumbered. A report cannot change area, since its markdown lives in its area's directory.

### <a id="cli-r010"></a>CLI-R010 Mentions follow a new id

> WHEN an item gets a new id, spottor SHALL rewrite each mention of its old id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D010](../areas/CLI.md#cli-d010) What a move does to an item's id
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/cli/rename.rs::rename` (before:autonomous), `src/cli/rename.rs::rewrite` (before:autonomous), `src/write/mod.rs::moved_with` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::a_move_rewrites_each_mention_of_the_old_id` (before:autonomous), test: `tests/commands.rs::check_against_a_base_reports_only_the_errors_that_are_new` (before:autonomous)

**Summary.**

Links inside the spec should name the id an item holds, so a reader and every check see one id per item.

**Overview.**

A move rewrites every JSON string or key that is exactly the old id, in items, areas and the spec file: citations, parents, the answer to a question, review points, context references. Each item it changes records a `linked` write. An id inside a sentence (a context level, a rationale, a note) is left as written, so the statement's "each mention" holds for links only; whether prose should follow is an open question.

### <a id="cli-r011"></a>CLI-R011 An old id still leads to its item

> spottor SHALL lead from an old id to the item that holds it now.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D010](../areas/CLI.md#cli-d010) What a move does to an item's id
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/model/spec.rs::<Spec>::resolve` (before:autonomous), `src/cli/commands/apply.rs::current` (before:autonomous), `src/cli/commands/apply.rs::current_of` (before:autonomous), `src/cli/commands/apply.rs::current_target` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::an_old_id_still_leads_to_the_item_that_holds_it_now` (before:autonomous), test: `tests/commands.rs::an_erased_id_or_a_loop_of_moves_leads_to_no_item` (before:autonomous), test: `tests/view.rs::an_old_id_leads_to_the_item_it_moved_to` (before:autonomous)

**Summary.**

An id cited before a move, in a commit, a document or a person's memory, must still lead to the item (NEED-018).

**Overview.**

`show`, `review`, `defer`, `anchor`, `check --base` and the links of `new` follow tombstones from an old id to the item, through chains of moves. An erased id, or a loop of tombstones, leads to no item and says so. Two gaps: an id inside a point (`--until X:word`, `--next`) is stored as typed, so a wait on an old id never comes back by itself; and `review` and `defer` print the id as typed, not the one they wrote to.

### <a id="cli-r012"></a>CLI-R012 A collision takes the next id

> IF a merged branch gives a held id to another item, THEN spottor SHALL give the item of the branch the next free id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D023](../areas/CLI.md#cli-d023) Which item keeps an id that two branches both give
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/cli/commands/move_item.rs::collisions` (before:autonomous), `src/cli/commands/move_item.rs::free_id` (before:autonomous), `src/cli/commands/move_item.rs::same_item` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::an_item_of_a_merged_branch_whose_id_collides_takes_the_next_free_id` (before:autonomous)

**Summary.**

Two branches can give one id to two items; the branch's item gives way, by the rule of CLI-D023.

**Overview.**

git reports the common case as an add/add conflict, since each item is a file named by its id. `move --collisions` renumbers each item of this branch whose id the main branch (or `--onto REV`) gives to another item: it takes a number neither side has given, its mentions follow, and no tombstone is left, since the old id belongs to the other item. `check` reports any id held twice (MODEL-R008). `init` says that ids are final only on the main branch; it offers no hook.

- **Refers to:** [MODEL-R008](../areas/MODEL.md#model-r008) No id held twice

### <a id="cli-r013"></a>CLI-R013 Amend keeps the id

> spottor SHALL let an author amend an item with no change to its id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D009](../areas/CLI.md#cli-d009) The name of the command that rewords an item
- **Terms:** `amend`, `author`, `id`, `spottor`
- **Implemented in:** `src/cli/commands/amend.rs::amend` (before:autonomous), `src/cli/commands/amend.rs::main_text` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::amend_rewords_an_item_and_keeps_its_id` (before:autonomous)

**Summary.**

A rewording or an addition must not cost an item its id, while a change of meaning gets a new item (F18).

**Overview.**

`amend` changes a title or the main sentence (`--text`), or adds a guard to a non-goal, and keeps the id. A new main sentence gives the item a new revision, so its citers come back for review; `--wording-only` marks them as rephrased. Nothing stops a change of meaning through `amend`; the guide on commands asks for a new item instead.

### <a id="cli-r014"></a>CLI-R014 The main branch is found

> spottor SHALL take the main branch from origin HEAD, then main, then master.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D023](../areas/CLI.md#cli-d023) Which item keeps an id that two branches both give
- **Terms:** `main branch`, `spottor`
- **Implemented in:** `src/cli/git.rs::<Git>::main_branch` (before:autonomous), `src/cli/commands/init.rs::main_branch` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::the_main_branch_is_found_from_origin_head_then_main_then_master` (before:autonomous)

**Summary.**

Which branch's ids are final must be found without asking a remote, the same way on every clone (CLI-D023).

**Overview.**

`[spec] main_branch` in the configuration wins. Unset, spottor asks git for `origin/HEAD`, which `git clone` records with no network call, then a local `main`, then `master`. `init` writes the branch it found into the configuration as a comment, so the lookup keeps running until someone sets it.

### <a id="cli-r015"></a>CLI-R015 A check with no git

> spottor SHALL check a spec in a directory with no git repository.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [CLI-D012](../areas/CLI.md#cli-d012) What spottor needs git for
- **Terms:** `git`, `spec`, `spottor`
- **Implemented in:** `src/store/repo.rs::<Repo>::discover` (before:autonomous), `src/store/repo.rs::<Repo>::state_dir` (before:autonomous)
- **Enforced in:** test: `tests/cli.rs::a_spec_outside_any_git_repository_is_checked` (before:autonomous), test: `tests/commands.rs::a_command_that_needs_history_says_it_needs_git` (before:autonomous)

**Summary.**

A spec in an archive, a container or a plain directory must still be checkable (NEED-022).

**Overview.**

With no `.git` at or above the directory, a `spottor.toml` marks the root; with neither, the directory itself stands in as the root. spottor's own files (the lock, long output) then live in `.spottor/` at the root instead of `.git/spottor/`. Content is hashed in-process with git's algorithm, so no git is needed to check.

### <a id="cli-r016"></a>CLI-R016 History needs git

> IF a command needs history and git is absent, THEN spottor SHALL say that it needs git.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [CLI-D012](../areas/CLI.md#cli-d012) What spottor needs git for
- **Terms:** `git`, `spottor`
- **Implemented in:** `src/cli/git.rs::<Git>::of` (before:autonomous), `src/cli/git.rs::GitError::Absent` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::a_command_that_needs_history_says_it_needs_git` (before:autonomous)

**Summary.**

A command that reads history should say why it cannot run, rather than fail with an error from git.

**Overview.**

Two commands need history: `check --base` and `move --collisions`. Outside a git repository each stops with a message naming the command and the directory, and exits 2. `init` looks for the main branch only where git is, and otherwise writes `main`.

### <a id="cli-r017"></a>CLI-R017 A subcommand for each kind

> spottor SHALL refuse a flag that the kind of the new item does not have, before the command runs.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [CLI-D005](../areas/CLI.md#cli-d005) How the command that creates items takes the fields of each kind
- **Terms:** `kind`, `spottor`
- **Implemented in:** `src/cli/commands/new.rs::NewCommand` (before:autonomous)
- **Enforced in:** test: `tests/commands.rs::a_flag_of_another_kind_is_refused_before_the_command_runs` (before:autonomous), test: `tests/cli.rs::a_flag_the_kind_does_not_have_is_refused_before_anything_runs` (before:autonomous)

**Summary.**

A flag the kind lacks is caught by the argument parser before any file is read, with the flags the kind does take.

**Overview.**

Each of the eleven kinds has its own subcommand of `new`, with its own flags. The statement covers `new` only: `amend` is one command for every kind, and refuses at run time a guard on anything but a non-goal.

### <a id="cli-r018"></a>CLI-R018 Existing content can be anchored

> spottor SHALL let an author anchor a new item to content that existed before the item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-028](../needs.md#need-028) Existing content can be specified
- **Cites:** [CLI-D014](../areas/CLI.md#cli-d014) When spottor supports writing a spec for code that already exists
- **Terms:** `anchor`, `author`, `content`, `spottor`
- **Implemented in:** `src/cli/commands/anchor.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::content_that_existed_before_the_item_can_be_anchored` (before:autonomous)

**Summary.**

A spec can be written for content that already exists, by anchoring new items to it (NEED-028), with no adoption flow of its own (CLI-D014).

**Overview.**

`anchor` takes any selector whose content exists, whatever its age. For code with no record yet, `--code-mode` gives the mode it was written at; unset, the record takes the mode of the write, else the setup's default, which may claim a mode nobody wrote the code at. Code of unknown origin (`unknown:WHY`) is reported under any ceiling below `autonomous`, and refused where the lint levels make that an error (AUTO-D022).

- **Refers to:** [AUTO-D022](../areas/AUTO.md#auto-d022) Where a write of unknown mode stands against a ceiling

### <a id="cli-r019"></a>CLI-R019 A typed path from where spottor runs

> spottor SHALL read a selector typed on the command line relative to the directory where it runs.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [CLI-D019](../areas/CLI.md#cli-d019) Where a path typed on the command line is read from
- **Terms:** `selector`, `spottor`
- **Implemented in:** `src/anchor/selector.rs::rebase` (before:autonomous), `src/cli/commands/anchor.rs::typed` (before:autonomous), `src/cli/env.rs::<Env>::here` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_selector_typed_in_a_subdirectory_is_read_from_there` (before:autonomous), test: `src/anchor/selector.rs::tests::a_typed_selector_is_read_from_where_it_was_typed` (before:autonomous)

**Summary.**

spottor runs from any directory, so a path the user or the shell types must name the file it names from there.

**Overview.**

`anchor` reads the path of `--impl`, `--enforcer` and `--remove` from the current directory and stores it from the root. `.` and `..` resolve by their text alone, so `--remove` can name content that is gone; a path above the root is refused. `lint:NAME` names a lint in the root `Cargo.toml`, wherever spottor runs. `which FILE` reads its path from the current directory too.

**Record.**

nikessel asked on 2026-11-26 that paths be handled as Cargo does, wherever spottor is invoked; it was built with the search for the spec around a run (STORE-D010).

- **Refers to:** [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs

### <a id="cli-r020"></a>CLI-R020 A fixture for each diagnostic

> spottor SHALL have a test fixture for each diagnostic code, on which the check reports that code.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [CLI-D018](../areas/CLI.md#cli-d018) How each kind of requirement is shown to hold
- **Terms:** `code`, `diagnostic`, `spottor`, `test`
- **Implemented in:** `tests/diagnostics.rs::arrange` (before:autonomous)
- **Enforced in:** test: `tests/diagnostics.rs::each_diagnostic_code_has_a_fixture_that_triggers_it` (before:autonomous), test: `tests/diagnostics.rs::the_spec_every_fixture_starts_from_reports_nothing` (before:autonomous)

**Summary.**

Each diagnostic code has a fixture spec that check reports it on, so a code that stops firing fails a test, and a new code needs a fixture to compile.

**Overview.**

The fixtures live in one test file, one arm of a match per code. The match names every code and has no wildcard, so adding a code to the table does not compile until its fixture is written. The test runs `check --format json` through the binary on each fixture, in its own git repository, and fails on each code not reported; a second test checks that the spec every fixture starts from reports nothing. Codes at allow by default, such as V002, are raised by the fixture's own configuration.

## Decisions

### <a id="cli-d002"></a>CLI-D002 How this spec moves from toulmin 0.6.0 to spottor

> A converter outside the product moves this spec from the format of toulmin 0.6.0 to the format of spottor once.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `converter`, `spec`, `spottor`, `toulmin`

**Summary.**

How this spec, written in toulmin 0.6.0's format, is moved to spottor's format once spottor can read and check a spec. The move is one-way: after it, 0.6.0 no longer checks the spec, so whatever is lost or garbled in the move stays lost.

**Overview.**

toulmin 0.6.0 is the tool spottor replaces. Its format differs from spottor's:
- other kinds and other fields;
- `toulmin.toml` where spottor reads `spottor.toml` (F27);
- statements whose subject is "The tool", where spottor's name the product;
- per-area condition answers, which spottor has no place for.

What has to survive: every item with its id, its dates, its links with the revisions they pin, and the mode each was written at, since F45 compares modes with their later cost.

It touches the non-goal of compatibility on disk before the first release (WONT-001), and when spottor takes over its own spec (CLI-D015).

**Detail.**

**What a move involves**, for each item:

```text
read the 0.6.0 file  ->  map its kind and fields  ->  rewrite the subject of its statement
carry dates, modes, links and their pins          ->  write spottor's JSON
```

**Hard cases.**
- A field with no counterpart must be dropped or turned into something else, by a rule written down once.
- Pins: a link records the revision of what it cites. If revisions are computed differently, every pin must be computed again, or every citation comes back for review at once.
- The result is large, and has to be reviewable as a whole.
- Others may hold specs in 0.6.0's format too; whether they can move is a separate promise.

**Record.**

Draft SG-BOOT-02 (2026-11-25) put this to nikessel as a question to decide, since it is the one-way step at which 0.6.0 stops being the gate. It gave three ways: a one-off converter in `tools/`, outside the product; by hand, with the agent writing each item again through spottor's commands; or an `import` command in spottor that reads any 0.6.0 spec. F27 (2026-11-23) had named the rename of `toulmin.toml` as the first migration.

- **Refers to:** [WONT-001](../needs.md#wont-001) No compatibility on disk before the first release; [CLI-D015](../areas/CLI.md#cli-d015) When spottor takes over its own spec; [CLI-D016](../areas/CLI.md#cli-d016) Which tool gates this spec while it moves to spottor

**Question.** How does this spec move from the format of toulmin 0.6.0 to the format of spottor?

- **Option** `converter`: A one-off converter in `tools/`, outside the product, run once and reviewed as one commit.
  - **Gains:** Fast; dates, modes and links carry over by rule; the product keeps no code for an old format.
  - **Costs:** A program written to run once, with bugs of its own that nothing checks afterwards; its rules for fields with no counterpart are a judgement made once.
  - **Shape** (summary):

    ```text
    tools/convert/run.sh    # reads the 0.6.0 spec, writes spottor's
    ```

- **Option** `hand`: By hand: the agent writes each item again through spottor's own commands.
  - **Gains:** No converter to write; every item passes spottor's checks as it is written; nothing outside the product.
  - **Costs:** Slow for hundreds of items, and easy to lose a date, a mode or a link on the way.
  - **Shape** (summary):

    ```text
    spottor new requirement --area STORE --title ... --statement ...    # once per item
    ```

- **Option** `import`: An `import` command in spottor that reads any 0.6.0 spec.
  - **Gains:** Other users of 0.6.0 could move too, with the same tool; tested like the rest of spottor.
  - **Costs:** A promise of compatibility with an old format, kept in the product, before the first release.
  - **Shape** (summary):

    ```text
    spottor import --from-toulmin docs/spec/spottor
    ```


- **Chosen:** `converter`. Because: Moving by hand loses dates and links, and an import command is a promise of compatibility.
- **Rejected:** `hand`. Because: Slow, and dates and links get lost.
- **Rejected:** `import`. Because: A promise against the first non-goal.

### <a id="cli-d003"></a>CLI-D003 How many commands spottor has, and how they are cut

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `tool`

**Summary.**

How many top-level commands spottor has, and how they are cut. The set of commands is the interface an agent learns from `--help` and the guides, and what hooks and CI scripts call, so it is costly to change once in use.

**Overview.**

An **author** is a human or an agent who writes a spec; an **act** is one thing an author does to it: create an item, reword it, link it, move it through its lifecycle, record a review. Every write is a command, checked before anything is written.

toulmin 0.6.0 had about forty top-level commands, and several did one thing in two or three ways:
- three showed items: a list, a trace, and the items for a file;
- three added a kind of link: a dependency, a refinement, an anchor;
- modes and causes each had one command to set and another to total.

Some go whatever the count: the server and the lenses (the views are markdown only), a separate fix command (F31 makes it `check --fix`), and the old `edit` (F18 wants a name that says the purpose stays).

It touches the subcommands of `new` (CLI-D005), the name of the command that rewords (CLI-D009), and the guide on commands.

**Detail.**

**Scenario.** An agent wants to record that LANG-R003 rests on LANG-D005. With a command for each kind of link, it first picks the right one. With one linking command, it names both items, and the kind of link follows from them or from a flag.

**The trade-off.**
- Fewer commands push more flags into each: 0.6.0's `edit` took flags that it then refused at run time for some kinds.
- More commands make `--help` a wall and repeat work between them.
- Most calls come from agents, which absorb churn a human would not (F43), but nikessel reads and runs them too.

**Comparable tools.** `git help` lists about two dozen common commands out of more than a hundred. `gh` and `kubectl` group commands by noun, as in `gh pr create`. Cargo keeps a flat list of verbs.

**Record.**

Draft SG-CLI-01 (2026-11-25) listed the commands, with what merges and what goes, in the review group of EV-006: proposals for nikessel to skim and strike where wrong. The draft's index put it fourth in the list worth a closer look.

On 2026-11-26 the blind brief RV-CLI-D003 set out three ways to cut the commands, for nikessel to review.

- **Refers to:** [CLI-D005](../areas/CLI.md#cli-d005) How the command that creates items takes the fields of each kind; [CLI-D009](../areas/CLI.md#cli-d009) The name of the command that rewords an item; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Silence lets it stand."

**Question.** How many commands should spottor have, and how should they be split?

- **Option** `forty`: Keep 0.6.0's set, one purpose each: a command for each kind of link, separate commands to list, trace and look up a file, a pair for each of modes and causes.
  - **Gains:** Each command is small, with few flags, and its name says exactly what it does; 0.6.0's guides and habits carry over.
  - **Costs:** Overlap and a long `--help`; an agent learns three ways to link and three ways to show.
  - **Shape** (summary):

    ```text
    spottor dep LANG-R003 LANG-D005    # and `refine`, `anchor` for the other kinds of link
    ```

- **Option** `groups`: A few groups at the top, each a noun with verbs under it: `spottor item new`, `spottor item link`, `spottor spec check`.
  - **Gains:** A short top-level help and a tree that is easy to explore; a new verb does not grow the top level.
  - **Costs:** Longer commands to type and for an agent to emit; an act that spans nouns must be placed in one group; it breaks every habit from 0.6.0.
  - **Shape** (summary):

    ```text
    spottor item link LANG-R003 LANG-D005
    ```

- **Option** `twenty`: Around twenty top-level commands, one for each act of an author, merging the overlaps: one `link` and `unlink` for every kind of link, one `show` for listing and tracing, one `stats` for totals.
  - **Gains:** One command for each thing an author does, about half of 0.6.0's count; short, flat names an agent emits easily.
  - **Costs:** Merged commands carry more flags; the count creeps up as acts are added; it neither keeps 0.6.0's habits nor gives a tree to explore.
  - **Shape** (summary):

    ```text
    spottor link LANG-R003 LANG-D005    # the kind of link follows from the two items
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The product has about twenty commands, merged from the forty of the old tool, with one for each act of an author.

- **Chosen:** `twenty`. Because: Forty commands were hard to learn, and many did one thing twice.
- **Rejected:** `forty`. Because: Many did one thing twice.
- **Rejected:** `groups`. Because: Each command gets longer to type, and an act that touches two nouns has no clear group.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d004"></a>CLI-D004 What happens to a write that would add an error

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

What happens when a write would leave the spec with an error it did not have before: write nothing, or write it and report. It sets whether a spec can get worse through spottor's own commands, which agents run many times a day (NEED-016).

**Overview.**

Every write goes through one **transaction**: spottor builds the spec as it would be after the write, runs every check on it, and only then writes the files. An **error** is a diagnostic at the deny level, after the configuration has set the levels (CLI-D006).

The question is what an error found at that point does. A spec may already hold errors, from a hand edit or a change of rules, so an error the write adds has to be told from one already there.

It touches the dry run (CLI-R002), renames and moves, which shift errors from one id to another (F20), and the ceiling on modes, which also turns writes away (AUTO-R005).

**Detail.**

**Scenario.** An agent runs `spottor new need --title Fast --statement "The user gets a report."`. The statement follows no requirement pattern. Either nothing is written and the error is listed, or the item is written and `check` reports the error afterwards.

**Hard cases.**
- **Errors already there.** A spec with an error from a hand edit must not block every other write; only what the write adds counts.
- **Errors that move.** In F20, toulmin 0.6.0 turned down a rename of a spec because the errors it already had counted as new under the new path. An error that only moves with an item is the same error.
- **A second error of a code on the same item** is new, though one of that code was there.
- **Writes that are only right together**, such as an item and the item it must cite.

**Comparable tools.** A database refuses a write that breaks a constraint and leaves the table as it was. An editor saves whatever it is given, and a linter reports later.

**Record.**

Draft SG-CLI-02 (2026-11-25), in the auto group of EV-006: proposals that follow from a ruling already made. The draft cited F20 (2026-11-23): a spec rename in toulmin 0.6.0 was turned down for errors the spec already had, so the spec was moved by hand with `git mv`, and its old name was not recorded.

- **Refers to:** [NEED-016](../needs.md#need-016) Items are written right the first time; [CLI-D006](../areas/CLI.md#cli-d006) How the level of each diagnostic is set; [AUTO-R005](../areas/AUTO.md#auto-r005) The ceiling refuses; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "The agent writes it unless a title reads wrong to you."

**Question.** What happens to a write that would add an error to the spec?

- **Option** `refuse`: Check the spec as it would be; if the write adds an error, write nothing and list the errors it would add.
  - **Gains:** An agent never leaves the spec worse than it found it; each error reaches the author who caused it, when it is cheapest to fix.
  - **Costs:** Every write runs the whole check, which takes time; writes that are only right together must be made in an order that is right at each step.
  - **Shape** (summary):

    ```text
    error: the change adds 1 error(s); nothing was written
    ```

- **Option** `warn`: Write it, and report the errors it added, as `check` would.
  - **Gains:** Nothing blocks the author; writes that are only right together can come in any order; each write is cheaper.
  - **Costs:** Errors pile up when nobody reads the report, and an agent's run can end with the spec worse than it began.
  - **Shape** (summary):

    ```text
    created NEED-033; warning: it adds 1 error (not-a-requirement-pattern)
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Each write is checked before it is written, and one that adds an error writes nothing.

- **Chosen:** `refuse`. Because: An agent then never leaves the spec worse than it found it.
- **Rejected:** `warn`. Because: Errors would pile up.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d005"></a>CLI-D005 How the command that creates items takes the fields of each kind

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `kind`

**Summary.**

How the command that creates items takes the fields that differ by kind: a need has a statement, a decision a ruling, options and a chosen key. It decides whether a flag that does not fit the kind is caught before anything runs, or by the command once it reads the spec.

**Overview.**

`new` makes ten kinds of item, each its own type (MODEL-D002): need, group, requirement, decision, non-goal, dimension, question, assumption, spike and report; and areas, which group items (MODEL-D040). Each holds different fields.

toulmin 0.6.0's `edit` took every flag for every kind, and refused at run time the flags a kind lacks.

It touches `--help`, which an agent reads to learn what a kind takes, the guide on commands, and the command that rewords an item (CLI-D009), which faces the same choice.

**Detail.**

**Scenario.** An agent writes `spottor new need --title Fast --statement "..." --ruling "..."`. A need has no ruling. Either the argument parser rejects `--ruling` and lists the flags a need takes, before any file is read, or the command loads the spec and then turns the write down.

**Trade-offs.**
- Subcommands give each kind a short help, and the parser (clap) checks the flags; eleven of them repeat the shared flags (title, mode, author).
- One command keeps one help page, but lists every flag of every kind, and its own checks must be kept in step with the kinds.

**Comparable tools.** `kubectl create` has a subcommand per resource, each with its own flags; `gh issue create` and `gh pr create` take different flags.

**Record.**

Draft SG-CLI-03 (2026-11-25), in the auto group of EV-006, following MODEL-D002 (one type for each kind). It named the strain of 0.6.0's `edit` as the reason to look at it.

- **Refers to:** [MODEL-D002](../areas/MODEL.md#model-d002) How the code represents each kind of item and link; [CLI-D009](../areas/CLI.md#cli-d009) The name of the command that rewords an item; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings; [MODEL-D040](../areas/MODEL.md#model-d040) Whether an area has a lifecycle
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "The agent writes it unless a title reads wrong to you."

**Question.** How does the command for new items take the fields that differ by kind?

- **Option** `one`: One `new` command with every flag of every kind and a `--kind` flag, checking at run time which flags fit.
  - **Gains:** One help page and one command to learn; a field shared by several kinds is one flag.
  - **Costs:** Its help lists flags that fit few kinds; a wrong flag is caught only by code that must follow every kind, as with 0.6.0's `edit`.
  - **Shape** (summary):

    ```text
    spottor new --kind need --title ... --ruling ...    # refused once the command runs
    ```

- **Option** `per-kind`: Each kind gets its own subcommand of `new`, with only the flags that kind has, checked by the parser.
  - **Gains:** A wrong flag is refused before the command runs, with the flags the kind does take; each kind's help is short.
  - **Costs:** Eleven subcommands to keep, each repeating the shared flags; a new field means a new flag on its kind's subcommand.
  - **Shape** (summary):

    ```text
    spottor new decision --area CLI --title ... --ruling ... --chosen KEY
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Each kind has its own subcommand of new, with only the flags that kind has.

- **Chosen:** `per-kind`. Because: A flag the kind lacks is then refused before the command runs.
- **Rejected:** `one`. Because: The old edit command refused flags at run time.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d006"></a>CLI-D006 How the level of each diagnostic is set

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `code`, `diagnostic`

**Summary.**

How strict each check is: whether each diagnostic has a level fixed in the code, or one that a project sets. Several rules end in "refused or warned about, by configuration", and nikessel asked for one scheme for all of them (F42).

**Overview.**

A **diagnostic** is one finding of a check: a code such as `R003`, a name such as `weak-grounds`, a message, and the item or file. Its **level** is `allow` (not shown), `warn`, or `deny` (an error, which fails `check` and turns a write away).

toulmin 0.6.0 gave each diagnostic a fixed severity, and `check --deny-warnings` raised every warning at once. There was no level per check and no preset. F43 adds that defaults lean strict, since an agent absorbs much of the churn.

It touches what a write may add (CLI-D004), the exit code of `check` (CLI-D008), due items as a gate, and items on weak grounds (REVIEW-D027).

**Detail.**

**Scenario.** One project wants an item on weak grounds to fail CI; another wants only a warning. With fixed levels one of them is unserved. With levels in the configuration each writes its own:

```toml
[lints]
weak-grounds = "deny"
```

**Hard cases.**
- **Errors that must stay errors.** A malformed file or a broken link means the spec cannot be read right; lowering it would hide that.
- **Groups.** A project may want to set a whole area's checks, or all pedantic ones, at once.
- **Nearer files.** A spec in a subdirectory may want to be stricter than the root.

**Comparable tools.** rustc and clippy set allow, warn or deny per lint and per group (`clippy::pedantic`), in the code or in Cargo's `[lints]`. ESLint sets off, warn or error per rule, and shares presets through `extends`.

**Record.**

F42 (nikessel, session 2, batch 7, 2026-11-25): several rules end in "refused or warned about, by configuration", and these should share one scheme, something like warn-on and deny-on lists with presets, perhaps grouped by event or by kind. F42 was left for a later session on diagnostics and their defaults. Draft SG-CLI-04 (2026-11-25) made a proposal, in the review group of EV-006, fifth in the list worth a closer look.

- **Refers to:** [CLI-D004](../areas/CLI.md#cli-d004) What happens to a write that would add an error; [CLI-D008](../areas/CLI.md#cli-d008) What a command's exit code says; [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Silence lets it stand."

**Question.** How is the level of each diagnostic set?

- **Option** `fixed`: Each diagnostic has one level in the code; `--deny-warnings` raises every warning at once, as in toulmin 0.6.0.
  - **Gains:** Every project reads a diagnostic the same way; nothing to configure or get wrong; each level is tested once.
  - **Costs:** One level cannot fit every project; a team that wants one check stricter must make every warning an error.
  - **Shape** (summary):

    ```text
    spottor check --deny-warnings    # the only way to be stricter
    ```

- **Option** `levels`: Each diagnostic has a code, a name, groups and a default level; `[lints]` in the configuration sets a level by code, name or group, as Cargo's `[lints]` does. A few that mean the spec cannot be read stay errors.
  - **Gains:** Each project sets how strict it is, check by check or by group, in a form Rust users know; `--deny-warnings` stays for CI.
  - **Costs:** A table to read before knowing what a check does in a given project; a default to choose for every code; a project can lower the check that would have caught its mistake.
  - **Shape** (summary):

    ```toml
    [lints]
    weak-grounds = "deny"   # by name; R003 by code
    review = "warn"         # by group
    ```

- **Option** `lists`: Two lists in the configuration, the codes to warn on and the codes to deny on, with named presets that fill them.
  - **Gains:** Reads as a list of what fails; a preset gives a project a whole stance in one line.
  - **Costs:** A code in both lists, or in neither, needs a rule; presets are a second layer to name, document and keep in step with each new code.
  - **Shape** (summary):

    ```toml
    [lints]
    preset = "strict"
    deny_on = ["weak-grounds"]
    warn_on = ["due-for-review"]
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Each diagnostic has a code, a name and a default level, and the configuration sets the level by code, name or group.

- **Chosen:** `levels`. Because: A project then sets how strict it is, as with cargo.
- **Rejected:** `fixed`. Because: One level is unable to fit every project.
- **Rejected:** `lists`. Because: A table with one key per code holds the same in a form Cargo users know, with no rule for a code in two lists.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d008"></a>CLI-D008 What a command's exit code says

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

Which exit code a spottor command ends with, for hooks, CI steps and scripts to read. The split decides whether a script can tell "the spec has errors, show them" from "spottor could not run, check the setup".

**Overview.**

Every command ends with an exit code. A **deny-level** diagnostic is an error that fails a check (CLI-D006). Most callers of spottor are scripts: a pre-push hook, a CI step, an agent's tool call. They act on the code before they read any text.

The clear cases: `check` that finds an error; bad arguments, a held write lock (one write at a time), or a failed git call.

It touches the gate in hooks and CI (CLI-D013), the guide on commands, and every test that asserts a code.

**Detail.**

**Scenario.** A pre-commit hook runs `spottor check`. On one result it says "fix the spec, see above"; on another, "spottor is broken, check the install". A script that retries while the lock is held must not retry a result that will never change.

**Comparable tools.**
- ESLint: 0 for no errors, 1 for errors found, 2 for a bad configuration or a crash.
- grep: 0 when it finds a line, 1 when it finds none, 2 on an error.
- git: 1 for many failures, 128 for a fatal error.
- toulmin 0.6.0: a failed check and a failed run both ended with 1.

**Cases any split must place:** a write the rules turn down, a spec that does not parse under a command that must read it, and no spec at all.

**Record.**

Draft SG-CLI-06 (2026-11-25), in the auto group of EV-006. No session batch asked it, and no finding of nikessel's bears on it.

- **Refers to:** [CLI-D006](../areas/CLI.md#cli-d006) How the level of each diagnostic is set; [CLI-D013](../areas/CLI.md#cli-d013) Whether spottor installs git hooks; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "The agent writes it unless a title reads wrong to you."

**Question.** What does the exit code of a spottor command say?

- **Option** `three`: Three codes: 0 when nothing denies, 1 when something denies, 2 when the command could not run.
  - **Gains:** A hook tells a failed check from a broken run, as users of ESLint and grep expect.
  - **Costs:** Every way to fail must be sorted into 1 or 2, and some cases sit between; a third code to document and test.
  - **Shape** (summary):

    ```sh
    spottor check; echo $?    # 0 clean, 1 denied, 2 could not run
    ```

- **Option** `two`: Two codes: 0 for success, 1 for any failure, as toulmin 0.6.0 had in practice.
  - **Gains:** Nothing to sort: anything that is not a success is 1; the simplest contract for a script.
  - **Costs:** A hook cannot tell a spec with errors from a broken install or a held lock, so it gives the wrong advice for one of them.
  - **Shape** (summary):

    ```sh
    spottor check || echo "failed: errors in the spec, or spottor did not run"
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A command exits with 0 when nothing denies, 1 when something denies, and 2 when it is unable to run.

- **Chosen:** `three`. Because: A hook then tells a failed check from a broken run.
- **Rejected:** `two`. Because: A hook could not tell the two apart.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d009"></a>CLI-D009 The name of the command that rewords an item

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `amend`

**Summary.**

The name of the command that changes an item's wording, or adds to it, without changing what it is for. A change of meaning gets a new id (F18), so the name should say that the purpose stays; agents and nikessel type it often.

**Overview.**

toulmin 0.6.0's `edit` rewrote any field in place, the central sentence included, so nothing stopped a change of meaning under the same id. F18 replaced it with a command whose name says the purpose of the item does not change; `rephrase` was the working name, and the final word was left open.

The command does more than reword: in the draft it also added a rationale or a link, which are additions rather than rewording.

F25 put a name with little design in it among the questions where options come first and are cheap to change.

**Detail.**

**What each candidate says.**
- `rephrase`: say the same thing in other words.
- `reword`: change the words; git uses it for a commit message in an interactive rebase.
- `amend`: correct or add to a text without replacing it, as `git commit --amend` and an amended law.
- `revise`: go over a text again and change it, which may reach its substance.

**Scenario.** An agent adds a guard to a non-goal: `spottor NAME WONT-001 --guard "..."`. A name that says only "reword" reads oddly here; a name that says only "change" invites a change of meaning.

**Record.**

F18 (nikessel, 2026-11-23, on old need 002) decided that `edit` is replaced by a command whose name says the item's purpose does not change, with `rephrase` as the working name and the word left open. Draft SG-IDEN-03 (2026-11-25) listed four candidates, in the review group of EV-006.

- **Refers to:** [CLI-D005](../areas/CLI.md#cli-d005) How the command that creates items takes the fields of each kind; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Silence lets it stand."

**Question.** What is the name of the command that rewords an item or adds to it?

- **Option** `amend`: `amend`: correct or add to an item without replacing it.
  - **Gains:** Covers both acts, rewording and adding; familiar from `git commit --amend`.
  - **Costs:** It does not say by itself that the purpose stays; an amended law can mean something new.
  - **Shape** (summary):

    ```text
    spottor amend WONT-001 --guard "..."
    ```

- **Option** `rephrase`: `rephrase`: say the same thing in other words, the working name from F18.
  - **Gains:** Says exactly that the meaning stays, which is the point of F18.
  - **Costs:** It names only rewording, so adding a guard or a reason reads oddly.
  - **Shape** (summary):

    ```text
    spottor rephrase STORE-R004 --text "..."
    ```

- **Option** `revise`: `revise`: go over an item again and change it.
  - **Gains:** Covers rewording and adding alike, and is a common word.
  - **Costs:** It suggests a change of substance as readily as of wording, the opposite of what F18 asks the name to say.
  - **Shape** (summary):

    ```text
    spottor revise STORE-R004 --text "..."
    ```

- **Option** `reword`: `reword`: change the words of an item.
  - **Gains:** Short and plain; says the text changes and nothing else.
  - **Costs:** Like `rephrase`, it names only rewording; in git it names a narrower act on a commit message.
  - **Shape** (summary):

    ```text
    spottor reword STORE-R004 --text "..."
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The command that rewords an item or adds to it, with no change to what it is for, is called amend.

- **Chosen:** `amend`. Because: It also covers adding a rationale or a link, which is not rewording.
- **Rejected:** `rephrase`. Because: It names only a part of what the command does.
- **Rejected:** `revise`. Because: It reads as a change of what the item says, which the name is meant to rule out.
- **Rejected:** `reword`. Because: Like the name rephrase, it names only the part of the command that rewords.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d010"></a>CLI-D010 What a move does to an item's id

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `id`

**Summary.**

What happens when an item must leave its area, or take another number: whether it gets a new id, and what becomes of the old one. Ids are cited in other items, commits and documents, so this decides which of those citations still lead somewhere (NEED-018).

**Overview.**

Ids are per area: `STORE-R004` lives in STORE. An item moves when areas are split or merged, when it was filed in the wrong area, or when its id clashes with another branch's (CLI-D023).

A **tombstone** is a record, kept in the spec's hidden files, that an id was given and what became of it (F10). Ids are never given twice: the next id counts every id ever given (MODEL-R007).

Mentions live in link fields (citations, parents, the answer to a question) and in prose. Citations outside the spec, in commit messages and pull requests, cannot be rewritten.

It touches `check --base`, which must match an item across a move (CLI-D011), and every command that takes an id.

**Detail.**

**Scenario.** `MOVE-R002` is moved to the area `FILE` and becomes `FILE-R002`. Three places name it: a decision's citation inside the spec, a commit message "fix MOVE-R002 drift", and a sentence in another item's context.

**Hard cases.**
- **Chains.** An item moved twice: the oldest id must still lead to it.
- **Erased ids.** An id whose item was deleted leads nowhere, and should say so.
- **On purpose.** Prose that names the old id deliberately, such as "was MOVE-R002 until the split".

**Comparable tools.** toulmin 0.6.0 had `renumber` and `move`, and recorded the old ids it took away. A wiki keeps a redirect under a page's old name.

**Record.**

F10 (nikessel, 2026-11-23): an item can be deleted, its id is never reused, and a tombstone records that the id was used. Draft SG-IDEN-04 (2026-11-25), in the auto group of EV-006, following F10 and the rule on ids that clash across branches (SG-IDEN-02), which needs a renumber too.

- **Refers to:** [NEED-018](../needs.md#need-018) A citation stays correct; [MODEL-R007](../areas/MODEL.md#model-r007) The next id is computed; [CLI-D023](../areas/CLI.md#cli-d023) Which item keeps an id that two branches both give; [CLI-D011](../areas/CLI.md#cli-d011) Which errors a check against a base commit reports; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "The agent writes it unless a title reads wrong to you."

**Question.** What does a move to another area or number do to an item's id?

- **Option** `record`: A new id in the other area; every link in the spec that names the old id is rewritten; the old id stays as a tombstone that leads to the item and is never given again.
  - **Gains:** A citation made before the move, inside or outside the spec, still leads to the item; the spec's own links name the new id.
  - **Costs:** A hidden file of tombstones grows with every move; every command that takes an id must follow them; outside the spec the old id lives on, so a reader meets two ids for one item.
  - **Shape** (summary):

    ```json
    "tombstones": {"MOVE-R002": {"since": "2026-11-25", "fate": {"moved_to": "FILE-R002"}}}
    ```

- **Option** `rewrite`: A new id, with every mention in the spec rewritten and nothing kept of the old id.
  - **Gains:** No tombstones to keep or follow; the spec names each item one way.
  - **Costs:** A citation outside the spec, in a commit or a document, leads nowhere; the old id could later be given to another item unless something else records it.
  - **Shape** (summary):

    ```text
    spottor show MOVE-R002    # error: MOVE-R002 does not exist
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Moving an item gives it a new id, rewrites each mention, and records the old id so it still leads to the item.

- **Chosen:** `record`. Because: A citation made before the move still leads to the item.
- **Rejected:** `rewrite`. Because: A link from outside the spec would break.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d011"></a>CLI-D011 Which errors a check against a base commit reports

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `base commit`, `code`

**Summary.**

When `check` runs against a base commit, such as the main branch in a pull request, whether it reports every error the spec has, or only those the change brought. It decides whether an author can see what their change broke among what was already wrong.

**Overview.**

A **base commit** is a git revision to compare with, given as `check --base REV`. A spec may carry errors and warnings that nobody has fixed yet: on 2026-11-26 this spec reported over 300 warnings, most of them missing context.

Matching "the same error" across two revisions is the hard part: an item may have moved since, and an error that only moved with it is not new (F20).

It touches the CI step on pull requests, what a single write may add (CLI-D004), and moves, whose old ids must be followed (CLI-D010).

**Detail.**

**Scenario.** The main branch holds 12 errors from an old hand edit. A pull request adds one requirement with an unknown word. A full check shows 13 errors and fails as it did before the change; a check of what is new shows one.

**Matching.** By code and item (`L001` on `STORE-R020`), following moves through tombstones. A second error of a code on the same item counts as new.

**Hard cases.**
- **The base under which rules.** The configuration or the vocabulary may have changed since the base; checking the base with its own rules or with those of the change gives different sets.
- **One error gone and another come** on the same item with the same code: counted as the same.
- **Errors in files the change did not touch,** such as an anchor whose code drifted.

**Comparable tools** (from memory, not checked): SonarQube can gate on new code only; reviewdog filters a linter's output to the lines a diff touches.

**Record.**

F20 (2026-11-23): toulmin 0.6.0 turned down a spec rename because the errors the spec already had counted as new under the new path. Draft SG-IDEN-05 (2026-11-25), in the review group of EV-006, citing F20.

- **Refers to:** [CLI-D004](../areas/CLI.md#cli-d004) What happens to a write that would add an error; [CLI-D010](../areas/CLI.md#cli-d010) What a move does to an item's id; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Silence lets it stand."

**Question.** Which errors does a check against a base commit report?

- **Option** `all`: Every error the spec has, with or without a base.
  - **Gains:** Nothing is hidden; one rule for every run; no matching to get wrong.
  - **Costs:** A spec with old errors fails every pull request, so the gate is ignored or its errors lowered, and the change's own errors drown among them.
- **Option** `new`: Only the errors that are new against the base, matched by code and item, following moves.
  - **Gains:** An author sees exactly what the change broke; a pull request is not failed by errors older than it.
  - **Costs:** Old errors stay out of sight in pull requests and can last; matching by code and item can call a new error old when one of its code already sits on the item.
  - **Shape** (summary):

    ```text
    spottor check --base origin/main    # 12 finding(s) already at origin/main are not shown
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A check against a base commit reports only the errors that are new, matched by their code and their item.

- **Chosen:** `new`. Because: An author then sees what the change broke.
- **Rejected:** `all`. Because: Old errors would hide the new ones.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d012"></a>CLI-D012 What spottor needs git for

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `git`, `spec`, `tool`

**Summary.**

Whether spottor needs a git repository to work at all, or only for what reads history. It decides whether a spec can be checked in an unpacked archive, a container without `.git`, or a directory that was never a repository (NEED-022).

**Overview.**

spottor hashes the content that requirements anchor with git's own algorithm (F28), so its hashes equal git's where git has them. Some features read history:
- `check --base REV`, which checks the spec as it was (CLI-D011);
- renumbering ids that clash with the main branch (CLI-D023);
- the diff behind an anchor whose content changed.

It touches where spottor keeps its own state (the write lock, long output), the speed of a check, and NEED-022.

**Detail.**

**Scenarios.**
- A release archive holds the spec and the code, but no `.git`. Someone runs `spottor check` on it.
- A CI job checks out a shallow clone: a plain check needs nothing more, while `check --base` needs the base commit.
- A user runs `spottor check --base main` in a directory with no repository.

**Hard cases.**
- Where spottor keeps its own files when there is no git directory.
- Hashing without git, with results equal to git's for SHA-1 and SHA-256 repositories alike.

**Comparable tools.** Cargo builds a crate from a plain directory and uses git only to fetch git dependencies. pre-commit needs a repository to run at all.

**Record.**

F28 (nikessel, 2026-11-23, refined 2026-11-24): anchors use git's hashes, SHA-1 and SHA-256 alike, computed through low-level gix crates. Draft SG-IDEN-06 (2026-11-25), in the review group of EV-006.

- **Refers to:** [NEED-022](../needs.md#need-022) It fits any repository's layout; [CLI-D023](../areas/CLI.md#cli-d023) Which item keeps an id that two branches both give; [CLI-D011](../areas/CLI.md#cli-d011) Which errors a check against a base commit reports; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Silence lets it stand."

**Question.** Does spottor need git to check a spec, or only for history?

- **Option** `always`: Every command needs a git repository, and reads hashes from git.
  - **Gains:** One source of hashes, git's own; spottor's files always live in `.git`; history is always at hand.
  - **Costs:** A spec cannot be checked in an archive or a directory without `.git`.
- **Option** `history`: Checking needs no git: spottor hashes content itself, with git's algorithm; only commands that read history need git, and say so when it is missing.
  - **Gains:** A spec can be checked anywhere: an archive, a container, a plain directory.
  - **Costs:** Two ways to reach the same hashes, which must agree; spottor's own files need a home outside `.git` when there is none; each feature that reads history needs its own message.
  - **Shape** (summary):

    ```text
    error: `spottor check --base` needs git: it reads the history, and /tmp/x is in no git repository
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The tool checks a spec with no git, and asks for git only for history.

- **Chosen:** `history`. Because: A spec can then be checked anywhere.
- **Rejected:** `always`. Because: A spec could not be checked in an archive.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d013"></a>CLI-D013 Whether spottor installs git hooks

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `tool`

**Summary.**

Whether spottor writes git hooks into a repository, such as a pre-push hook that runs `spottor check`, or only shows how. A hook is the gate that keeps a broken spec from being pushed, but writing one changes a repository's setup.

**Overview.**

A **git hook** is a script in `.git/hooks/` that git runs at a step such as a commit, a merge or a push; it belongs to each clone and is not versioned. A CI step runs the same checks on a server.

Ids that clash across branches (CLI-D023) are a case git catches only in part: an id that is a file on one side and a line in a shared file on the other gives no conflict. The ruling on that case asked `init` to offer a hook for it.

It touches `init`, the method guide (GUIDE-R003), and repositories that already manage hooks with a tool such as pre-commit or husky.

**Detail.**

**Scenario.** A user runs `spottor init` in a repository whose `.git/hooks/pre-push` already runs their tests. Writing spottor's hook replaces it, appends to it, or asks first.

**A gate, in outline:**

```sh
# .git/hooks/pre-push
spottor check --deny-warnings
spottor render --check
spottor fmt --check
```

**Hard cases.**
- A merge made on GitHub runs no local hook, so only CI sees it.
- Hook managers (pre-commit, husky, lefthook) own `.git/hooks`; a tool that writes there fights them.
- An agent running `init` cannot answer a prompt the way a person can.

**Comparable tools.** pre-commit and husky install hooks only when asked (`pre-commit install`). Git LFS installs its hooks with `git lfs install`.

**Record.**

Draft SG-CLI-08 (2026-11-25), in the later group of EV-006. The same day, nikessel's ruling on ids that clash across branches (SG-IDEN-02) brought one hook forward: where git does not catch a clash, `init` asks whether to install a hook that does.

- **Refers to:** [CLI-D023](../areas/CLI.md#cli-d023) Which item keeps an id that two branches both give; [GUIDE-R003](../areas/GUIDE.md#guide-r003) The method guide; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "put off, with what brings it back."

**Question.** Does spottor install git hooks, or only show how to write them?

- **Option** `command`: A command that installs the hooks when the user runs it, such as `spottor hooks install`.
  - **Gains:** One step to a gate, at the user's choice, with lines kept in step with spottor.
  - **Costs:** One more command and its tests; it still has to handle existing hooks and hook managers.
  - **Shape** (summary):

    ```text
    spottor hooks install    # writes pre-push; refuses if one is there
    ```

- **Option** `documented`: Install no hook unless the user agrees; the guide shows a pre-push hook and a CI step to copy.
  - **Gains:** No repository's setup changes unasked; it works beside any hook manager; the same lines serve CI.
  - **Costs:** A gate exists only if someone copies it; a user who never reads the guide has none.
  - **Shape** (summary):

    ```text
    spottor guide method    # "Hooks and CI": a pre-push hook and a CI step
    ```

- **Option** `install`: `init` writes the hooks it needs, such as a pre-push hook that runs `check`.
  - **Gains:** Every repository with a spec has a gate from its first day, with nothing to copy.
  - **Costs:** It changes a repository's setup unasked; it may clash with an existing hook or a hook manager; each clone still needs it again.
  - **Shape** (summary):

    ```text
    spottor init ...    # also writes .git/hooks/pre-push
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The tool installs no hook unless the user agrees, and the guide shows a hook and a step for CI.

- **Chosen:** `documented`. Because: A tool that writes hooks unasked surprises a user.
- **Rejected:** `command`. Because: It adds a command for a step the guide already shows, and it can come later if users ask.
- **Rejected:** `install`. Because: It changes the setup of a repository unasked.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d014"></a>CLI-D014 When spottor supports writing a spec for code that already exists

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `spec`

**Summary.**

Whether the first release has a flow of its own for writing a spec for code that already exists: items inferred from the code, then confirmed or rejected by a person. NEED-028 asks that an author can specify existing content; this decides how much tooling that gets, and when.

**Overview.**

toulmin 0.6.0 had an **adoption** flow: it inferred items from existing code and marked them inferred, with commands to confirm them, reject them, and list those still waiting.

Without such a flow, an author writes each item like any other, by hand or through an agent, anchors it to code that already exists (CLI-R018), and the **mode** of the write (how much the agent decided) says how it came about. How that code was written is then not known unless someone says (AUTO-D022).

It touches NEED-028, the number of commands (CLI-D003), and the mode records of code.

**Detail.**

**Scenario.** A team brings a crate of 50,000 lines with no spec. With a flow, an agent proposes a hundred inferred requirements, and a person confirms or rejects each. Without one, the agent writes them as ordinary items at the mode it works at, and the person reviews them like any others.

**Trade-offs.**
- A flow marks inferred items apart, so nobody takes a guess for a decision; the mode of each write records part of the same.
- A flow costs about four commands and a status, and is best designed against a real code base.

**Effort to add later.** A status and a few commands, on top of anchors that already take existing content.

**Record.**

Draft SG-CLI-09 (2026-11-25), in the later group of EV-006, which keeps NEED-028 as a need and names what would bring the flow back: a user with an existing code base, or the review of the first release.

- **Refers to:** [NEED-028](../needs.md#need-028) Existing content can be specified; [CLI-D003](../areas/CLI.md#cli-d003) How many commands spottor has, and how they are cut; [AUTO-D022](../areas/AUTO.md#auto-d022) Where a write of unknown mode stands against a ceiling; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "put off, with what brings it back."

**Question.** Does the first release have a flow of its own for specifying code that already exists?

- **Option** `later`: No flow in the first release: items for existing content are written like any other, with their mode saying how; the flow comes back when a user brings existing code.
  - **Gains:** No commands or status to design without a user to test them on; the product stays smaller.
  - **Costs:** A team with a large code base writes its spec item by item, with nothing but the mode to mark guesses apart.
  - **Shape** (summary):

    ```text
    spottor new requirement ... --mode recommend:agent_first && spottor anchor STORE-R030 --impl src/x.rs::f
    ```

- **Option** `now`: Bring 0.6.0's flow into the first release: inferred items, with commands to confirm, reject and list them.
  - **Gains:** A large code base gets a spec quickly, with guesses marked until a person confirms them.
  - **Costs:** About four commands and a status, designed with no user to try them, and kept up as the rest of spottor changes.
  - **Shape** (summary):

    ```text
    spottor inferred; spottor confirm STORE-R030; spottor reject STORE-R031
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A spec for content that exists is written like any other spec, with no flow of its own in the first release.

- **Chosen:** `later`. Because: No user of spottor brings existing code yet.
- **Rejected:** `now`. Because: It costs four commands with no user.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d015"></a>CLI-D015 When spottor takes over its own spec

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `spottor`, `toulmin`

**Summary.**

At what point in the build spottor starts holding and checking its own spec, so that toulmin 0.6.0 leaves it. It sets the order of the build, and how early spottor's faults show, since its own spec is its first real user.

**Overview.**

spottor's spec was written in toulmin 0.6.0's format while spottor did not exist. At some point in the build the spec moves to spottor's format (CLI-D002), and spottor becomes the tool that checks it.

Before it can, spottor needs the item model, files read and written under a lock, the lint of the language, revisions and due items, and the commands to write and check. Anchors to code, automation and the views can come before the switch or after it.

It touches the order in which areas are built, the gate in hooks and CI (CLI-D016), and how much of the spec is written through spottor's own commands.

**Detail.**

**Two orders**, in outline:

```text
early:  MODEL -> STORE -> LANG -> REVIEW -> commands to write and check -> switch -> the rest
late:   every area built and tested -> switch at the end
```

**Hard cases.**
- After an early switch, the spec is held by a tool that lacks parts the spec describes, such as anchors, so for a while no requirement can be anchored.
- Before a late switch, every item written during the build is written in 0.6.0's format and converted later.
- A fault in spottor that damages the spec hits the project's own record.

**Comparable tools.** Compilers bootstrap: a compiler builds itself as soon as it can, as rustc is built by an earlier rustc.

**Record.**

Draft SG-BOOT-01 (2026-11-25), in the review group of EV-006, set out the order of the build. Bootstrapping had been planned as a session of its own (session 14) before the change of plan that day.

- **Refers to:** [CLI-D002](../areas/CLI.md#cli-d002) How this spec moves from toulmin 0.6.0 to spottor; [CLI-D016](../areas/CLI.md#cli-d016) Which tool gates this spec while it moves to spottor; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Silence lets it stand."

**Question.** At what point in the build does spottor take over its own spec?

- **Option** `last`: Build every area first, then move the spec once, at the end.
  - **Gains:** The switch happens once, to a complete tool; the spec never sits in a half-built one.
  - **Costs:** Faults show late, on the real spec, when they cost more to fix; the spec stays in the old format for the whole build.
  - **Shape** (summary):

    ```text
    every area  ->  switch
    ```

- **Option** `self-first`: Build first what spottor needs to hold and check its own spec, switch the spec to it, and build the rest on top.
  - **Gains:** The work moves to spottor soon, uses its features day to day, and finds its faults early, on a real spec.
  - **Costs:** For a while the spec is held by a tool that lacks parts the spec describes; a fault can damage the project's own record.
  - **Shape** (summary):

    ```text
    MODEL, STORE, LANG, REVIEW, CLI basics  ->  switch  ->  CONTENT, RUST, AUTO, VIEW, GUIDE
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The first goal of the build is spottor holding its own spec, after which toulmin 0.6.0 leaves it.

- **Chosen:** `self-first`. Because: The work then moves to spottor soon, and its faults show early. nikessel had asked for this order in the change of plan of 2026-11-25.
- **Rejected:** `last`. Because: Faults would show late.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d016"></a>CLI-D016 Which tool gates this spec while it moves to spottor

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spottor`, `toulmin`

**Summary.**

While the spec moves from toulmin 0.6.0 to spottor, which tool's check stops a bad push: one tool at a time, or both together for a while. Two gates that disagree can block every push; a gap with none lets a broken spec through.

**Overview.**

A **gate** is a check that must pass before a push or a merge: a pre-push hook locally, a CI step on the server. Before the move the gate is 0.6.0's `check`; after it, spottor's (CLI-D015).

The two tools have different rules: a new rule in spottor is unknown to 0.6.0, and the reverse.

It touches the move of the spec (CLI-D002), which turns it into spottor's format once, and this repository's hook and CI files.

**Detail.**

**Scenario.** spottor gains a rule that every decision has a neutral title. If both tools gate, the spec in 0.6.0's format and its converted copy must pass both; a fix made for one may break the other.

**Hard case.** A window between the two, with no gate, or with the old gate on a spec already in the new format.

**Comparable tools.** A team moving from one linter to another often runs the new one in a report-only mode first, then switches.

**Record.**

Draft SG-BOOT-03 (2026-11-25), in the auto group of EV-006, following the ruling the same day that a converter moves the spec (SG-BOOT-02).

- **Refers to:** [CLI-D002](../areas/CLI.md#cli-d002) How this spec moves from toulmin 0.6.0 to spottor; [CLI-D015](../areas/CLI.md#cli-d015) When spottor takes over its own spec; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "The agent writes it unless a title reads wrong to you."

**Question.** Which tool gates this spec while it moves from toulmin 0.6.0 to spottor?

- **Option** `one`: toulmin 0.6.0 gates until the switch, with spottor run read-only on a converted copy to compare; at the switch, hooks and CI move to spottor in one commit.
  - **Gains:** There is always exactly one gate and no conflict between rules; the comparison shows differences before they matter.
  - **Costs:** Until the switch, spottor's rules block nothing; the switch is one large commit to review.
  - **Shape** (summary):

    ```text
    before: toulmin check (gate) + spottor check on a converted copy (report)   after: spottor check (gate)
    ```

- **Option** `two`: Both tools gate for a while: the spec must pass 0.6.0's check and spottor's.
  - **Gains:** No single moment of switch; each tool's faults show while the other still guards.
  - **Costs:** They disagree on each new rule, so a fix for one can fail the other, and a push can be blocked by either.
  - **Shape** (summary):

    ```sh
    toulmin check && spottor check
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Until the switch, toulmin 0.6.0 is the gate, and at the switch the hooks and CI move to spottor in one commit.

- **Chosen:** `one`. Because: Two gates that disagree would block each other.
- **Rejected:** `two`. Because: They would disagree on each new rule.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d017"></a>CLI-D017 How spottor's code is split into packages

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

Whether spottor's Rust code is one package or a workspace of several crates. It shapes compile times, how the areas may depend on each other, and what a second program, such as a viewer, could reuse.

**Overview.**

A Rust **package** holds one library and any number of binaries; a **workspace** groups several packages that build together. spottor's spec has ten areas (MODEL, STORE, LANG, REVIEW, ANCHOR, PARSE, AUTO, VIEW, CLI, GUIDE), and each could be a module or a crate.

A spec viewer exists outside spottor, in a repository of its own, and reads spec files directly.

**Detail.**

**Trade-offs.**
- Crates make the dependencies between areas explicit and checked by the compiler, and build in parallel; each adds a manifest, a version and a public interface to keep.
- Modules in a single crate keep internal types private to the crate, can be refactored across areas freely, and build as one unit.

**Comparable tools.** ripgrep and Cargo are workspaces of several crates; many command-line tools of spottor's size are one package with a thin `main.rs`.

**Record.**

Draft SG-AREA-03 (2026-11-25), in the review group of EV-006, written after the areas were agreed in session 2.

- **Refers to:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "Silence lets it stand."

**Question.** Is spottor's code one package, or a workspace of several crates?

- **Option** `one`: One package: a library with one module per area, and a thin binary for arguments and output.
  - **Gains:** One manifest, free refactoring across areas, one build; the binary stays thin.
  - **Costs:** The compiler does not stop one area reaching into another; a second program must depend on the whole library.
  - **Shape** (summary):

    ```text
    src/lib.rs (mod model; mod store; ...)   src/main.rs (parse, run, print)
    ```

- **Option** `workspace`: A workspace with a crate per area, or per group of areas, and a crate for the binary.
  - **Gains:** Dependencies between areas are explicit and checked; crates build in parallel; a viewer takes only what it needs.
  - **Costs:** A manifest and a public interface per crate; a change across areas touches several crates; more to version.
  - **Shape** (summary):

    ```toml
    [workspace]
    members = ["crates/model", "crates/store", "crates/lang", "crates/cli"]
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The product is one package with a library and a thin binary, with one module for each area.

- **Chosen:** `one`. Because: No second crate is needed yet.
- **Rejected:** `workspace`. Because: Nothing needs a second crate yet.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d018"></a>CLI-D018 How each kind of requirement is shown to hold

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `diagnostic`, `git`

**Summary.**

How spottor's tests prove its requirements: for each kind of claim, which kind of check. Most requirements are held by tests, so what the tests can show is what the spec can honestly claim.

**Overview.**

An **enforcer** is what shows a requirement holds: construction (the types), analysis (a lint), a test, or inspection by a person. Requirements anchor the tests that enforce them.

Some claims cannot be checked by reading the code:
- that each diagnostic fires when it should, and not otherwise;
- that a write cut short leaves every file old or new, never a mix (DIM-001);
- that spottor's hashes equal git's;
- that `fmt` keeps meaning, and that a write then a read gives the same item.

It touches every area's enforcers, and CI, which runs spottor's own `check` on this spec.

**Detail.**

**Scenarios.**
- A new diagnostic code is added. With a fixture for each code, a spec that triggers it is part of the change; without one, nothing asks for a test.
- The writer stops between writing a temporary file and renaming it. A fault point between steps lets a test stop there and look at the files.
- A file's hash must equal what `git hash-object` gives, in SHA-1 and SHA-256 repositories.

**Tools weighed.** Snapshot tests (insta) for output; property tests (proptest) for laws such as `fmt` run twice changing nothing; repositories built with the git command line.

**The other way** is a checklist a person runs before a release.

**Record.**

Drafts SG-VERI-01 to 05 (2026-11-25): a fixture per diagnostic, hashes compared with git's, property tests where there is a law, faults injected between the steps of a write, and spottor checking its own spec. Four were in the auto group of EV-006, and the fault tests in the review group. F35 (2026-11-24) set git's bar for robustness.

Built in full on 2026-11-27, after nikessel's answer of that day to batch 1 (build what each ruling says). Of the three parts of the choice, two were built already: faults injected between the steps of an atomic write (the tests of src/store/atomic.rs, STORE-R001) and hashes compared with git's own in SHA-1 and SHA-256 repositories (tests/hash.rs, ANCHOR-R025 and ANCHOR-R026). The third, a fixture for each diagnostic, is CLI-R020: before it, two codes (S004 and M010) had no test at all. Snapshot and property tests, which the detail weighed, are not part of the ruling and were not added.

- **Refers to:** [DIM-001](../needs.md#dim-001) Runs cut short; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "The agent writes it unless a title reads wrong to you."

**Question.** How is each kind of requirement shown to hold?

- **Option** `fixtures`: Each diagnostic has a fixture that triggers it, writes are tested by faults injected between their steps, and hashes are compared with git's own.
  - **Gains:** Each proves a claim that a reader of the code cannot check, and runs on every change.
  - **Costs:** Fixtures and fault points to build and keep; a fault point is code for tests inside the writer; tests that call git need git on every machine.
  - **Shape** (summary):

    ```rust
    write_with(path, bytes, &mut fail_at(Stage::Synced))    // then: the old file, whole
    ```

- **Option** `manual`: A person checks these claims by hand before a release, from a checklist.
  - **Gains:** No test code to keep; a person notices what no fixture asks.
  - **Costs:** Not repeated on each change, so a fault slips in between releases; it depends on someone running it.

<details><summary>The choice, which no human has seen yet</summary>

> Each diagnostic has a fixture that triggers it, writes are tested by injected faults, and hashes are compared with those of git.

- **Chosen:** `fixtures`. Because: Each proves a claim that a reader of the code alone is unable to check.
- **Rejected:** `manual`. Because: They are not repeated.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d019"></a>CLI-D019 Where a path typed on the command line is read from

> A path typed on the command line is read from the directory where spottor runs, and stored from the root of the repository.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `spottor`

**Summary.**

When spottor runs in a subdirectory and a user types a path, such as `--impl ../lib.rs::pick`, where that path is read from. spottor runs from any directory of a repository (STORE-D010), so one typed path can name two different files.

**Overview.**

A **selector** names content that a requirement anchors: a directory, a file, a range of lines, a heading, or a Rust symbol, such as `src/cli/env.rs::here`. Selectors are stored relative to the repository root, so the spec reads the same from anywhere.

A user types selectors to `anchor` (`--impl`, `--enforcer`, `--remove`). A shell completes a path from the current directory. `lint:NAME` names a lint in the root `Cargo.toml` and has no directory part.

It touches the spec found around the run (STORE-D010), NEED-022, and the guide on commands.

**Detail.**

**Scenario.** In `src/cli/`, a user types `spottor anchor CLI-R019 --impl env.rs::here`, after the shell completed `env.rs`. Read from the current directory, it names `src/cli/env.rs`. Read from the root, it names `env.rs` at the root, which does not exist, or worse, another file that does.

**Hard cases.**
- `..` that leads above the root.
- `--remove` of content that is gone: the path must be resolved by its text, since there is no file to look at.
- Scripts and agents that pass paths from the root, whatever directory they run in.

**Comparable tools.** Cargo reads `--manifest-path` and other path flags from the current directory. git reads a pathspec from the current directory, and one written `:/path` from the root.

**Record.**

The question came up on 2026-11-26, when spottor was made to run from any directory of a repository (the answers on decision context, `options/decision-context-batch-1.md`). Part 3 of `context-writing.md` set out its two options with the other items of that change.

- **Refers to:** [STORE-D010](../areas/STORE.md#store-d010) Which spec a run uses, given where it runs; [NEED-022](../needs.md#need-022) It fits any repository's layout

**Question.** Where is a path typed on the command line read from?

- **Option** `here`: From the directory where spottor runs, as Cargo does, and stored relative to the root.
  - **Gains:** A path the shell completed names the file the shell meant; it agrees with how Cargo and git read paths.
  - **Costs:** The same command line gives different selectors in different directories, so a script must run from a known place.
  - **Shape** (summary):

    ```text
    cd src/cli && spottor anchor CLI-R019 --impl env.rs::here    # stored as src/cli/env.rs::here
    ```

- **Option** `root`: From the root of the repository, wherever spottor runs.
  - **Gains:** A command line means the same in every directory; a selector is typed as it is stored.
  - **Costs:** A path the shell completed in a subdirectory names the wrong file, or none.
  - **Shape** (summary):

    ```text
    cd src/cli && spottor anchor CLI-R019 --impl src/cli/env.rs::here
    ```


- **Chosen:** `here`. Because: A path typed in a subdirectory then means what the shell means by it. nikessel asked that a typed path be read as Cargo reads it, wherever spottor runs.
- **Rejected:** `root`. Because: A path the shell completed in a subdirectory would name the wrong file.

### <a id="cli-d020"></a>CLI-D020 Whether spottor prints JSON for programs as well as text for people

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `diagnostic`

**Summary.**

How spottor prints what it finds, for a person at a terminal and for a program. A person scans prose for the file and the fix, while a program or a hook needs fields it can parse without breaking when the wording changes.

**Overview.**

A **diagnostic** is a finding of `check`, with a code, a level, a subject, a message, a path and a help line.

Two kinds of caller read diagnostics:
- a person at a terminal, who scans for the file and the fix;
- a program, a hook or a CI step, which parses them, for instance to count errors.

An agent reads text, as a person does, but can also parse.

It touches JSON for programs (CLI-R005), a spec that others read without spottor (NEED-021), the handling of long output (CLI-D021), and the views, which are markdown files rather than output.

**Detail.**

**Scenario.** A CI step wants to fail when `check` reports an error of code S001 and pass on warnings. With text only, it greps prose; a reworded message breaks the step.

**Shapes.** In the style of rustc:

```text
warning[M015]: ANCHOR-D001 lacks part of its context: a summary, ... (missing-context)
  --> docs/spec/spottor/areas/ANCHOR/decisions/001.json
   = help: write the summary with `spottor context ANCHOR-D001`, ...
```

As a JSON line:

```json
{"code":"M015","name":"missing-context","level":"warn","subject":"ANCHOR-D001","message":"...","path":"...","help":"..."}
```

**Comparable tools.** rustc and clippy print a code, a message, the file and a help line, with colour only on a terminal, and JSON with `--message-format=json`. ESLint has formatters, JSON among them.

**Record.**

Draft SG-CLI-05 (2026-11-25), in the review group of EV-006, set the forms of output and a limit on long output.

Writing the context of CLI-D007 on 2026-11-26 showed it answered two questions: whether there is a form for programs, and what happens to long output. It was split, and this is the first.

- **Refers to:** [CLI-D021](../areas/CLI.md#cli-d021) What spottor does with output too long for its caller; [CLI-R005](../areas/CLI.md#cli-r005) JSON for programs; [NEED-021](../needs.md#need-021) A spec is usable without the tool; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Does spottor print its diagnostics as text only, or also as JSON lines for programs?

- **Option** `both`: Text in the style of rustc for people, and one JSON object per diagnostic, one per line, when the caller asks.
  - **Gains:** A person scans the text; a program parses fields that stay put when the wording of a message changes.
  - **Costs:** Two forms to build, test and keep in step; the JSON fields become a contract.
  - **Shape** (summary):

    ```text
    spottor check --json   # one object per line
    ```

- **Option** `text`: Text only, in the style of rustc, for every caller.
  - **Gains:** One form to build, test and document; what a person sees is what a program sees.
  - **Costs:** A program must parse prose that may change, and breaks when a message is reworded.

<details><summary>The choice, which no human has seen yet</summary>

> Diagnostics print as rustc prints them, and as JSON lines on request.

- **Chosen:** `both`. Because: A program then parses fields rather than prose.
- **Rejected:** `text`. Because: A program would parse prose.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47), as part of CLI-D007; it split CLI-D007 on 2026-11-26.

</details>

### <a id="cli-d021"></a>CLI-D021 What spottor does with output too long for its caller

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 status at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spottor`

**Summary.**

How spottor answers when a run has more to say than its caller can take in. Most callers are agents, whose context is small and costly to fill, and nikessel asked that the tool not flood its caller (F22, NEED-027); a person, though, wants to see the output.

**Overview.**

Three callers read spottor's output:
- a person at a terminal;
- a program, which parses it;
- an agent, which reads text but pays for every line in its context.

F22 (nikessel): when output would be too long, the tool writes it to a file and says where, so the agent can search it. Claude Code already saves any tool output over its own limit to a file, which covers one agent, but neither others nor people.

It touches the line limit in the configuration (CLI-R004), the forms of output (CLI-D020), and which commands the limit applies to, a question still open.

**Detail.**

**Scenario.** `spottor check` on this spec reported 317 warnings on 2026-11-26, about 1,270 lines. An agent wants the totals and a place to search, not 1,270 lines in its context.

**Hard cases.**
- A person in a terminal who wants the whole list has to open a file, or raise the limit.
- A program asking for JSON counts lines too, so a long run sends it a path, not objects.

**Comparable tools.** Claude Code saves a tool's output over its own limit to a file and shows the start of it. toulmin 0.6.0 had no limit on output.

**Record.**

F22 (nikessel, 2026-11-23) asked for it, noting that Claude Code already does a version of it. Draft SG-CLI-05 (2026-11-25), in the review group of EV-006, set a limit of 200 lines by default.

Writing the context of CLI-D007 on 2026-11-26 showed it answered two questions: whether there is a form for programs, and what happens to long output. It was split, and this is the second.

- **Refers to:** [CLI-D020](../areas/CLI.md#cli-d020) Whether spottor prints JSON for programs as well as text for people; [CLI-R004](../areas/CLI.md#cli-r004) Long output goes to a file; [NEED-027](../needs.md#need-027) It does not flood its caller; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Does spottor print long output in full, or write it to a file and print a line that says where?

- **Option** `file`: Output over a set number of lines, 200 by default, is written to a file, and spottor prints one line with the totals and the path.
  - **Gains:** An agent gets totals and a path to search; the limit is set in the configuration.
  - **Costs:** A caller over the limit must open a file to see anything; a limit to choose.
  - **Shape** (summary):

    ```text
    0 errors, 317 warnings; 1268 lines of output written to .git/spottor/check-output.txt
    ```

- **Option** `full`: Every line is printed in full, however long, as toulmin 0.6.0 did.
  - **Gains:** Nothing to configure, and no second step; a person sees the whole list at once.
  - **Costs:** A long run fills an agent's context, and costs it the room it needs for the work.

<details><summary>The choice, which no human has seen yet</summary>

> Long output goes to a file, and spottor prints a line that says where.

- **Chosen:** `file`. Because: An agent then gets no more than it can use.
- **Rejected:** `full`. Because: An agent would get more than it can use.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47), as part of CLI-D007; it split CLI-D007 on 2026-11-26.

</details>

### <a id="cli-d022"></a>CLI-D022 Whether ids are made so that two branches never give the same one

> Ids follow in order, and an item whose id collides across two branches gets a new id when they merge.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `id`

**Summary.**

Two branches can each add an item and give it the same next id, such as `MODEL-R007`. This decides whether ids are made so that no clash can happen, or stay short and in order, with a clash settled when the branches meet.

**Overview.**

Ids are sequential per kind and area: a new item takes the highest id ever given in its area, plus one (MODEL-R007). Work on two branches, or in two containers at once, gives both items the same id.

A clash can be avoided, with ids no other branch can give, or settled, with one of the two items renumbered when the branches meet. Which of the two keeps the id is a question of its own (CLI-D023).

It touches every id in the format and the checks, the renumbering of an item (CLI-D010), and citations in commits and documents outside the spec, which no rewrite reaches (NEED-018).

**Detail.**

**Shapes.**

```text
sequential:  MODEL-R007
random:      MODEL-R7k3f
ranges:      MODEL-R100 to MODEL-R199 claimed by branch a
```

**Hard cases.**
- Ids are read out: nikessel dictates much of the text, and a random part is hard to say.
- Ranges are records: someone hands them out, and numbers jump between branches.
- A settled clash renames an item, and a mention outside the spec keeps the old name.

**Record.**

Draft SG-IDEN-02 (2026-11-25) put this to nikessel as a question to decide, with three options: keep sequential ids and have `check --fix` renumber the newer item, rewriting its mentions and recording the old id; ids with a short random part; or numbers claimed per branch from a range. The draft gave why it was nikessel's to settle: the id is the one thing that cannot change once cited outside the spec.

It was first ruled together with which item keeps a clashing id, as CLI-D001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-018](../needs.md#need-018) A citation stays correct; [MODEL-R007](../areas/MODEL.md#model-r007) The next id is computed; [CLI-D001](../areas/CLI.md#cli-d001) Which item keeps an id that two branches both gave (retired); [CLI-D010](../areas/CLI.md#cli-d010) What a move does to an item's id; [CLI-D023](../areas/CLI.md#cli-d023) Which item keeps an id that two branches both give

**Question.** Should ids be made so that two branches never give the same one, or follow in order, with a new id given on a merge?

- **Option** `random`: Each id carries a short random part, so two branches never give the same one.
  - **Gains:** No clash, no renumbering and no main branch to name; an id is final the moment it is made.
  - **Costs:** Ids lose their order and are hard to read and to say aloud; every id in the format and the checks changes.
- **Option** `ranges`: Each branch claims a range of numbers, such as `MODEL-R100` to `MODEL-R199`, and gives ids only from it.
  - **Gains:** Ids stay short, ordered within a branch, and final when made.
  - **Costs:** Ranges are bookkeeping: someone hands them out and records them, and numbers jump between branches.
- **Option** `settle`: Sequential ids; when two branches meet with the same id, one of the two items is renumbered, its mentions rewritten and its old id recorded.
  - **Gains:** Ids stay short, in order and easy to say; nothing to hand out or claim.
  - **Costs:** An id made on a branch can change on a merge, even after it was cited.

- **Chosen:** `settle`. Because: Ids stay short and in order, and a renumber on merge needs no records of its own.
- **Rejected:** `random`. Because: Ids would have no order and would be hard to read out, and nikessel speaks much of the text.
- **Rejected:** `ranges`. Because: Ranges are records that someone has to keep, where a renumber on merge needs none.

### <a id="cli-d023"></a>CLI-D023 Which item keeps an id that two branches both give

> The main branch holds the final ids, and an item from a merged branch whose id collides gets the next free id.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `id`, `main branch`

**Summary.**

When two branches meet with the same id given to two items, one of the two must take another id (CLI-D022). This decides which one, and so which ids are safe to cite, since an id cited outside the spec cannot be taken back (NEED-018).

**Overview.**

Each item is a file named by its id, so git itself reports the common case as an add/add conflict, in a merge and in a rebase alike. It misses an id that is a file on one side and only a line in a shared file on the other, such as a retired item or a **tombstone** (the record that an id was given and where it went).

It touches:
- the check that no id is held twice (MODEL-R008);
- which branch counts as the main one (CLI-R014);
- the renumbering of an item, which a clash needs (CLI-D010);
- citations in commits and documents outside the spec, which no rewrite reaches.

**Detail.**

**Scenario.** On branch `a`, an agent adds `MODEL-R007` and names it in a commit message. On `main`, someone else adds `MODEL-R007` too, and merges first. When `a` is merged, one of the two items becomes `MODEL-R008`, and every mention of it on its side must follow.

**Hard cases.**
- The id that changes may already be cited in a commit, a pull request or a chat, which no rewrite reaches.
- Branches do not record when an item was written, and a rebase rewrites commit dates.
- A merge made on GitHub runs no local hook, so only a CI step sees it.
- Two containers working on one branch clash the same way once they push.

**Record.**

Draft SG-IDEN-02 (2026-11-25) offered to keep sequential ids and have `check --fix` renumber the newer item. The ruling took the main branch as the holder of final ids instead.

It was first ruled together with whether ids are kept from clashing at all, as CLI-D001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-018](../needs.md#need-018) A citation stays correct; [MODEL-R008](../areas/MODEL.md#model-r008) No id held twice; [CLI-D001](../areas/CLI.md#cli-d001) Which item keeps an id that two branches both gave (retired); [CLI-D010](../areas/CLI.md#cli-d010) What a move does to an item's id; [CLI-D022](../areas/CLI.md#cli-d022) Whether ids are made so that two branches never give the same one; [CLI-R014](../areas/CLI.md#cli-r014) The main branch is found

**Question.** When two branches give the same id to two items, which item keeps it?

- **Option** `first`: The item written first keeps the id; the later one is renumbered when the branches meet, with its mentions rewritten and its old id recorded.
  - **Gains:** Fair to both sides, and the item that may have been cited longest keeps its id.
  - **Costs:** Branches do not record when an item was written, and commit dates can be rewritten; an id on the main branch can change after a merge.
- **Option** `main`: The item already on the main branch keeps the id; the item from the branch being merged takes the next free id, and its mentions on that side follow.
  - **Gains:** An id that has reached the main branch never changes, so it is safe to cite; the rule needs no clock, only the name of the main branch.
  - **Costs:** An id made on any other branch is provisional until merged and may change, even after it was cited in a commit; spottor must know which branch is the main one.

- **Chosen:** `main`. Because: An id on the main branch is then never changed by a merge.
- **Rejected:** `first`. Because: Branches do not record when an item was written.

## Questions

### <a id="cli-q001"></a>CLI-Q001 Which commands send output over the line limit to a file

> Which commands should write output over the line limit to a file?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

Output over `[output] limit` (200 lines by default) goes to a file, so it does not flood an agent's context (F22). Only `check` and `lint-text` apply the limit, while CLI-R004 says the output of any command. Either the limit covers more commands, or the requirement is narrowed.

**Overview.**

Over the limit, spottor writes the whole output to `check-output.txt` (or `.jsonl`) in its own directory and prints one line with the totals, the line count and the path.

Commands whose output can grow long, and print in full:
- `show ID...`: any number of items, each with its links both ways and its context;
- `--dry-run` on a write: a diff of every file it would change;
- `which FILE` and `stats` (`stats on-behalf` lists every decision taken for a human);
- `guide`: `guide method` alone is 154 lines.

`show --level LEVEL` bounds the context of each item shown, not the number of items.

**Suggested:** except-read-whole. It covers what grows with the spec and keeps instructions whole, which an agent has to read in full anyway.

**Why you:** F22 is your rule, and this decides what you get when you run a command yourself.

**Detail.**

**Scenarios.**
- An agent runs `spottor show AUTO-R001 ... AUTO-R020` and gets several hundred lines, or previews a move with `--dry-run` that would rewrite 40 files. Does that land in its context, or in a file?
- A person runs `spottor guide method` in a terminal. Do they get the guide, or a path to it?

**A fact from F22.** Claude Code already saves any tool output over its own limit to a file, so one agent is partly covered either way; other agents and people are not.

**Effort.** Every option but `diagnostics` routes each command's printing through `src/cli/output.rs`, names a file per command, and adds tests. `diagnostics` changes only the statement.

**Record.**

Found by the fidelity review after the build (2026-11-25): the requirement says any command, and only the diagnostics are limited. The reviewers left it to nikessel as RV-RULE-04 (`docs/drafts/review/03-rulings-a.md`). toulmin 0.6.0 had no limit. Checked against the code on 2026-11-26: the finding holds; since then contexts in levels have made `show` longer, and `show --level` was added.

- **Refers to:** [CLI-R004](../areas/CLI.md#cli-r004) Long output goes to a file; [CLI-D021](../areas/CLI.md#cli-d021) What spottor does with output too long for its caller; [NEED-027](../needs.md#need-027) It does not flood its caller

- **Option** `diagnostics`: Diagnostics only (`check`, `lint-text`); other commands print in full, and CLI-R004 is narrowed to diagnostics.
  - **Gains:** Covers the output that grows with the spec without the caller asking; elsewhere the caller's own arguments set the size; no code to change.
  - **Costs:** `show` of many items, `stats` and the diff of a dry run can still flood an agent; F22 spoke of the tool as a whole.
  - **Shape** (summary):

    ```text
    IF the diagnostics of a command are longer than the limit of the configuration, THEN spottor SHALL write them to a file.
    ```

- **Option** `every`: Every command prints through one writer that applies the limit.
  - **Gains:** One rule and no surprises for an agent; the requirement holds as written.
  - **Costs:** A guide or a help text over the limit becomes a summary and a path, so reading it takes a second step; a person piping `show` into a pager gets a path; each command needs a file name of its own.
  - **Shape** (summary):

    ```text
    spottor guide method    # 154 lines of output written to .git/spottor/guide-output.txt
    ```

- **Option** `except-read-whole`: Every command except text meant to be read whole: lists, reports and diffs are limited; `guide` and `--help` are not.
  - **Gains:** Covers what grows with the spec, and keeps instructions whole.
  - **Costs:** Two rules to learn; where the line falls (is `show` of one item text to read whole?) is a judgement each new command repeats; a guide that grows still floods.
  - **Shape** (summary):

    ```text
    IF the output of a command other than guide or help is longer than the limit of the configuration, THEN spottor SHALL write it to a file.
    ```

- **Option** `not-terminal`: Every command applies the limit when its output goes to a pipe or a file, and prints in full to a terminal.
  - **Gains:** A person at a terminal reads everything; an agent, which reads through a pipe, is covered for every command.
  - **Costs:** A person piping into a pager or a file gets a path; one command acts differently by where its output goes, which tests must fake; an agent given a terminal is not covered.
  - **Shape** (summary):

    ```text
    spottor show AUTO-R001 ... | cat    # summary and path; the same in a terminal prints in full
    ```


- **Answer:** open

### <a id="cli-q002"></a>CLI-Q002 What a move does to an old id in other items' prose

> When an item gets a new id, what should become of its old id where other items' prose names it?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A move rewrites every link field that names the old id, but an id written inside a sentence stays as it was. Contexts in levels, with ids in their text, make such sentences common, so the gap between CLI-R010's "each mention" and what spottor does grows.

**Overview.**

`spottor move ID --to AREA` gives the item a new id and leaves a **tombstone** under the old one, a record that leads to the new id, so the old id still works and is never given again. Fields that are exactly the old id are rewritten: citations, parents, answers, review points, context references. An id inside a sentence is not: a context level, a rationale, a review note, an option's text.

Two facts shape the choice:
- An item's **revision** is a hash of what it means: a statement, a ruling with its chosen key, a question. Changing it brings every citer back for review. Context, rationale and option texts are no part of it.
- On 2026-11-26, 43 of 362 items held an id in their context's text, and no statement or ruling held one. Every item is to get a context with ids in its text.

**Suggested:** outside-meaning. It rewrites where ids are common and the change costs nothing, and reports the rare case where a rewrite would change meaning.

**Why you:** it decides whether a command may change other items' words without asking, a rule about your record.

**Detail.**

**Scenario.** MOVE-D001's context says "This decision serves MOVE-R002 and its test." Someone runs `spottor move MOVE-R002 --to FILE`. Its references then show FILE-R002, while its text still says MOVE-R002. A reader looks the old id up, and the tombstone leads them on.

**Hard cases.**
- **On purpose.** A record such as "was MOVE-R002 until the area split" means the old id.
- **Inside meaning.** A statement or ruling naming an id: rewriting it gives a new revision and brings citers back, marked as rephrased if marked as a change of wording only.
- **History.** Every item rewritten gets a write recorded, with a mode and an author.

**Comparable tools.** toulmin 0.6.0 rewrote whole-word ids in fields and prose alike, and recorded the old ids it took away.

**Effort.** `rewrite` in `src/cli/rename.rs` walks the JSON and matches whole strings. A rewrite of words inside text needs the list of prose fields; reporting needs a new check code.

**Record.**

Found by the fidelity review after the build (2026-11-25): the decision says the move rewrites each mention, and a run left a decision's context naming the old id, with nothing reported. The reviewers left it to nikessel as RV-RULE-06 (`docs/drafts/review/03-rulings-a.md`), naming the narrowing of the decision as the other way out. Checked against the code on 2026-11-26: the finding holds. Context references came later and are rewritten, since each is a whole string.

- **Refers to:** [CLI-R010](../areas/CLI.md#cli-r010) Mentions follow a new id; [CLI-D010](../areas/CLI.md#cli-d010) What a move does to an item's id; [CLI-R011](../areas/CLI.md#cli-r011) An old id still leads to its item

- **Option** `everywhere`: Rewrite whole-word ids in all prose too, meaning included, marking each as a change of wording only, as toulmin 0.6.0 did.
  - **Gains:** The spec reads with current ids everywhere.
  - **Costs:** A statement or ruling that names the id gets a new revision, and its citers come back marked as rephrased; a note that meant the old id is changed too; a move writes to every such item.
  - **Shape** (summary):

    ```text
    MOVE-D001 context: "serves MOVE-R002"  ->  "serves FILE-R002"
    ```

- **Option** `links-only`: Rewrite link fields only; prose stays as written, and the tombstone leads a reader on. CLI-R010 is narrowed to links.
  - **Gains:** A move never changes another item's words or revision, and a deliberate mention stays true; no code to change.
  - **Costs:** Prose drifts from the ids, so a reader meets old ids and looks each up; within one context, the references and the text can name different ids.
  - **Shape** (summary):

    ```text
    WHEN an item gets a new id, spottor SHALL rewrite each link that names its old id.
    ```

- **Option** `outside-meaning`: Rewrite whole-word ids in prose that is no part of an item's meaning (context, rationale, option texts, notes); leave statements, rulings and questions, and report an old id left there.
  - **Gains:** Fixes the common case at no cost to revisions or reviews; the rare id in a statement is seen, not changed in silence.
  - **Costs:** Two rules where there was one; a deliberate mention in a context's record is rewritten too; a list of prose fields to keep in step with the format, and a new check.
  - **Shape** (summary):

    ```text
    moved MOVE-R002 to FILE-R002; 3 links and 2 contexts now name FILE-R002; 1 statement still names MOVE-R002 (warning)
    ```

- **Option** `report`: Leave prose, and report each prose mention of a moved id as a warning, with the new id in its help; the author fixes it or marks it as meant.
  - **Gains:** Nothing changes behind the author's back, and nothing stale goes unseen.
  - **Costs:** A new check, and a way to mark a deliberate mention; every move adds warnings until someone acts.
  - **Shape** (summary):

    ```text
    warning: MOVE-D001 names MOVE-R002, which moved to FILE-R002 (moved-id-in-prose)
    ```


- **Answer:** open

### <a id="cli-q003"></a>CLI-Q003 The exit code when a command refuses, or finds no spec

> Which exit code should a command give when it refuses a write, meets a spec that does not read, or finds no spec?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

CLI-D008 gives three exit codes: 0 when nothing denies, 1 when something denies, 2 when the command could not run. It places none of three cases: a write the rules refuse, a spec that does not read under `render` or `fmt`, and no spec at all. A script acts on the code, so a misplaced case gives the wrong advice.

**Overview.**

What spottor does, run against the binary on 2026-11-26:
- every error a command returns goes through one path that exits 2, including a write refused for the errors it would add or for a mode above its ceiling (the highest rung a write may take);
- `render` and `fmt` print "cannot be read" and exit 1 on a spec that does not parse, as `check` would;
- with no spec found, `check`, `render` and every write stop with a usage error (2), while `fmt` finds nothing to format and exits 0.

No guide states the codes.

**Suggested:** refusal-is-1. 1 then always means "the spec or the change is wrong, read the errors", and 2 "fix the setup", so a retry on 2 never repeats a refusal.

**Why you:** the codes are a contract with every hook and script that calls spottor, yours included, and no human has reviewed the decision they rest on.

**Detail.**

**Scenarios.**
- `spottor new need --title Fast --statement "The user gets a report."` is refused, since the statement follows no requirement pattern, and nothing is written. It exits 2, so a script that retries on 2, expecting a held lock, retries it for ever.
- A pre-commit hook reads 1 as "show the spec's errors" and 2 as "check the install". A refused write under 2 gets the second advice.
- `spottor fmt --check` in a directory with no spec passes, while `spottor check` there fails.

**Comparable tools.** ESLint gives 0, 1 for errors found, and 2 for a bad configuration or a crash. git exits 1 when a push is rejected and 128 on a fatal error. toulmin 0.6.0 ended a refused edit and a failed run alike with 1.

**Effort.** Small: the mapping in `report_error`, two commands, and the tests that assert 2 for a refusal.

**Record.**

Found by the fidelity review after the build (2026-11-25, finding 34): the decision does not say which code a refused write gives, and `fmt` and `render` differ when there is no spec. The reviewers left it to nikessel as RV-RULE-08 (`docs/drafts/review/04-rulings-b.md`). Checked against the code on 2026-11-26: the finding holds as written.

- **Refers to:** [CLI-D008](../areas/CLI.md#cli-d008) What a command's exit code says; [CLI-R006](../areas/CLI.md#cli-r006) Exit code for a denied check; [CLI-R007](../areas/CLI.md#cli-r007) Exit code for a failed run; [CLI-D004](../areas/CLI.md#cli-d004) What happens to a write that would add an error

- **Option** `by-command`: By the kind of command: writes exit 2 on any refusal; `render` and `fmt` follow `check` on a spec that does not read (1); with no spec, `check` and `render` exit 2 and `fmt` exits 0.
  - **Gains:** Each command that reads agrees with what `check` says of the same spec; `fmt` with nothing to do is no error; no code to change.
  - **Costs:** No single rule: one unreadable spec gives 1 under `render` and 2 under `new`, and a hook's author learns the codes command by command.
  - **Shape** (summary):

    ```text
    new (refused) 2 | render (spec does not read) 1 | fmt (no spec) 0 | check (no spec) 2
    ```

- **Option** `fourth-code`: A fourth code, 3, for a write the rules turned down, meaning nothing was written; 0, 1 and 2 keep their meaning, and no spec gives 2 for every command.
  - **Gains:** A script tells all four cases apart, and can retry on 2 without repeating a refusal.
  - **Costs:** A fourth code to document and test, beyond the three that CLI-D008 chose; most tools stop at two or three, so a hook's author must look it up.
  - **Shape** (summary):

    ```text
    new (refused) 3 | check (errors) 1 | no spec 2
    ```

- **Option** `refusal-is-1`: A refusal by the rules exits 1: a write that adds errors or exceeds its ceiling, and `render` or `fmt` on a spec that does not read. 2 means the run could not start or finish: bad arguments, a held lock, a failing git, or no spec.
  - **Gains:** 1 always means "read the errors", and 2 "fix the setup", as git gives 1 for a rejected push.
  - **Costs:** A script cannot tell "check found errors" from "my write was refused"; the write path must sort refusals from failures of input and output; `fmt` with no spec starts to fail.
  - **Shape** (summary):

    ```text
    new (refused) 1 | render (spec does not read) 1 | fmt (no spec) 2 | held lock 2
    ```

- **Option** `refusal-is-2`: A command that did not do what it was asked exits 2: a refused write, `render` or `fmt` on a spec that does not read, `fmt` with no spec. 1 is kept for commands whose job is to judge: `check`, `lint-text` and the `--check` forms.
  - **Gains:** 1 means only "a check ran and found something"; one rule for every command.
  - **Costs:** A refused write, which needs the author to fix their text, looks like a broken install or a held lock, and a retry on 2 repeats it.
  - **Shape** (summary):

    ```text
    new (refused) 2 | render (spec does not read) 2 | fmt (no spec) 2 | check (errors) 1
    ```


- **Answer:** open

### <a id="cli-q004"></a>CLI-Q004 What a check against a base commit reads the base with

> When `check --base` checks the spec at a base commit, which configuration does it use, and which parsers does it allow?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

`check --base REV` reports only what is new against a commit: it checks the spec at that commit and hides each finding that was there too. It reads the old spec with the configuration and the date of today, and trusts none of its custom parsers.

**Overview.**

A **custom parser** is a program a spec names to find the anchors of a language spottor does not know; an **anchor** ties a requirement to the code that builds it. A person allows each parser with `spottor allow-parser`, and that trust is kept per repository root and per program.

What spottor does today with `--base REV`:
- it checks a copy of the base, with the working tree's configuration and today's date, and matches findings by code and item, following moves;
- the copy sits in another root, so no custom parser is trusted there: every requirement anchored through one gets `P004 parser-not-allowed` at the base. A P004 on the same requirement in the working tree then reads as old, and is hidden;
- a configuration made stricter in the change flags the old spec too, so what it adds reads as old.

No custom parser is used in this spec.

**Suggested:** trust-base. It ends the false P004 at the base and keeps "new" meaning new in content.

**Why you:** it sets what a gate on a pull request shows, and whether a stricter configuration counts as a new error.

**Detail.**

**Scenarios.**
- A change adds a custom parser's program file that has not been allowed. The working tree reports P004; the base, read with no trust, reported P004 on the same requirement; the error is hidden.
- A change raises `R003 weak-grounds` to an error. Every item on weak grounds fails in the working tree, and also at the base, so `--base` shows none of them.
- A review point passed last week. Read with today's date, the base shows it due too, so it is not new.

**The shapes:**

```text
spottor check --base origin/main     # only what this branch adds
```

- **Refers to:** [CLI-R008](../areas/CLI.md#cli-r008) Only new errors against a base commit; [CLI-D011](../areas/CLI.md#cli-d011) Which errors a check against a base commit reports

- **Option** `as-is`: Keep it: the base is read with today's configuration and date, and its custom parsers are not trusted.
  - **Gains:** Nothing to build; a change to the configuration never makes old findings look new.
  - **Costs:** A P004 in the working tree hides behind the false P004 at the base, and anchors through a custom parser are not compared at all.
  - **Shape** (summary):

    ```text
    base: today's spottor.toml, today's date, no parser trusted
    ```

- **Option** `own-config`: As trust-base, but the base is read with its own configuration, from the base commit.
  - **Gains:** A change that makes the configuration stricter shows what it adds as new, on the pull request that makes it.
  - **Costs:** Tightening a rule fails the pull request on every old case at once; two configurations to load and compare.
  - **Shape** (summary):

    ```text
    base: the base commit's spottor.toml, today's date, parsers trusted by program hash
    ```

- **Option** `trust-base`: Today's configuration and date, and a parser at the base runs when its program files are the same as a parser trusted in the working tree.
  - **Gains:** Anchors through a custom parser are compared as any other; the false P004 at the base goes.
  - **Costs:** Trust keyed by the program's content as well as the root, to build and test; a stricter configuration still hides what it adds.
  - **Shape** (summary):

    ```text
    base: today's spottor.toml, today's date, parsers trusted by program hash
    ```


- **Answer:** open

## Retired

- <a id="cli-d001"></a>CLI-D001 Which item keeps an id that two branches both gave: retired 2026-11-27 (split into CLI-D022 and CLI-D023)
- <a id="cli-d007"></a>CLI-D007 Output for people and for agents: retired 2026-11-26 (split into CLI-D020 and CLI-D021)
