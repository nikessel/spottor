# CLI: Command line

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The commands, their output and exit codes, the levels of diagnostics, and the way a spec moves between branches and areas.

- **Risk:** low
- **May depend on:** [ANCHOR](../areas/ANCHOR.md) Governed content, [AUTO](../areas/AUTO.md) Automation, [LANG](../areas/LANG.md) Controlled language, [MODEL](../areas/MODEL.md) Item model, [PARSE](../areas/PARSE.md) Parsers, [REVIEW](../areas/REVIEW.md) Review, [STORE](../areas/STORE.md) Storage, [VIEW](../areas/VIEW.md) Views
- **Autonomy:** default options:human_first, ceiling autonomous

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
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [CLI-D004](../areas/CLI.md#cli-d004) A write that adds an error is refused
- **Terms:** `spottor`
- **Implemented in:** `src/write/mod.rs::<Transaction<'a,Changed>>::check` (autonomous), `src/cli/output.rs::print_refusal` (autonomous)
- **Enforced in:** test: `tests/transaction.rs::a_write_that_adds_an_error_is_refused_and_nothing_is_written` (autonomous), test: `tests/transaction.rs::an_error_already_there_does_not_block_another_write` (autonomous), test: `tests/lang.rs::a_write_that_adds_a_language_error_is_refused` (autonomous), test: `tests/transaction.rs::a_second_error_with_the_code_and_subject_of_one_already_there_is_refused` (autonomous)

### <a id="cli-r002"></a>CLI-R002 A dry run

> WHERE an author asks for a dry run, spottor SHALL show the diff of each file without a write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [CLI-D004](../areas/CLI.md#cli-d004) A write that adds an error is refused
- **Terms:** `author`, `spottor`
- **Implemented in:** `src/cli/commands/active.rs::save` (autonomous), `src/cli/commands/apply.rs::transact` (autonomous), `src/write/mod.rs::Access::DryRun` (autonomous), `src/write/diff.rs::unified` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_dry_run_toggle_shows_the_log_diff_and_writes_nothing` (autonomous), test: `tests/cli.rs::dry_run_prints_the_diff_and_writes_nothing` (autonomous), test: `tests/transaction.rs::a_dry_run_shows_the_diff_and_writes_nothing` (autonomous), test: `src/write/diff.rs::tests::a_changed_line_shows_as_removed_and_added` (autonomous), test: `src/write/diff.rs::tests::a_new_file_diffs_from_dev_null` (autonomous), test: `tests/review.rs::a_dry_run_review_writes_nothing` (autonomous), test: `tests/parse.rs::a_custom_parser_runs_only_once_the_user_allowed_it` (autonomous)

### <a id="cli-r003"></a>CLI-R003 Levels from the configuration

> spottor SHALL set the level of each diagnostic from the lint levels of the configuration.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [CLI-D006](../areas/CLI.md#cli-d006) Lint levels in the configuration
- **Terms:** `diagnostic`, `lint level`, `spottor`
- **Implemented in:** `src/diag/levels.rs::Levels` (autonomous), `src/model/allow.rs::<Allows>::insert` (autonomous), `src/diag/registry.rs::allowed` (autonomous)
- **Enforced in:** test: `src/diag/levels.rs::tests::a_level_is_set_by_code_name_or_group` (autonomous), test: `src/diag/levels.rs::tests::a_fixed_code_is_not_lowered_and_says_so` (autonomous), test: `src/diag/levels.rs::tests::unknown_keys_and_levels_are_refused` (autonomous), test: `tests/cli.rs::a_lint_level_from_the_configuration_applies` (autonomous), test: `tests/model_checks.rs::an_item_that_allows_a_code_that_always_stays_an_error_does_not_read` (autonomous), test: `src/model/allow.rs::tests::a_code_that_always_stays_an_error_is_not_allowed` (autonomous)

### <a id="cli-r004"></a>CLI-R004 Long output goes to a file

> IF the output of a command is longer than the limit of the configuration, THEN spottor SHALL write it to a file.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [CLI-D007](../areas/CLI.md#cli-d007) Output for people and for agents
- **Terms:** `spottor`
- **Implemented in:** `src/cli/output.rs::print_diagnostics` (autonomous)
- **Enforced in:** test: `tests/cli.rs::output_over_the_limit_goes_to_a_file` (autonomous)

### <a id="cli-r005"></a>CLI-R005 JSON for programs

> WHERE an author asks for JSON, spottor SHALL print one JSON object for each diagnostic.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [CLI-D007](../areas/CLI.md#cli-d007) Output for people and for agents
- **Terms:** `author`, `diagnostic`, `spottor`
- **Implemented in:** `src/diag/render.rs::render` (autonomous)
- **Enforced in:** test: `tests/cli.rs::json_output_is_one_object_per_line` (autonomous), test: `tests/cli.rs::output_over_the_limit_goes_to_a_file` (autonomous)

### <a id="cli-r006"></a>CLI-R006 Exit code for a denied check

> IF a check reports a diagnostic at the deny level, THEN spottor SHALL exit with the status one.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [CLI-D008](../areas/CLI.md#cli-d008) Exit codes
- **Terms:** `diagnostic`, `spottor`, `status`
- **Implemented in:** `src/cli/commands/check.rs::run` (autonomous)
- **Enforced in:** test: `tests/cli.rs::deny_warnings_fails_on_a_warning` (autonomous), test: `tests/cli.rs::output_over_the_limit_goes_to_a_file` (autonomous), test: `tests/review.rs::the_configuration_decides_whether_due_items_fail_the_gate` (autonomous)

### <a id="cli-r007"></a>CLI-R007 Exit code for a failed run

> IF a command is unable to run, THEN spottor SHALL exit with the status two.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [CLI-D008](../areas/CLI.md#cli-d008) Exit codes
- **Terms:** `spottor`, `status`
- **Implemented in:** `src/main.rs::main` (autonomous), `src/cli/mod.rs::report_error` (autonomous)
- **Enforced in:** test: `tests/cli.rs::init_refuses_without_the_autonomy_setup` (autonomous)

### <a id="cli-r008"></a>CLI-R008 Only new errors against a base commit

> WHERE a check names a base commit, spottor SHALL report only the errors that are new against the base commit.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [CLI-D011](../areas/CLI.md#cli-d011) Comparing against a base commit
- **Terms:** `base commit`, `spottor`
- **Implemented in:** `src/cli/commands/check.rs::run` (autonomous), `src/cli/commands/check.rs::known_at` (autonomous), `src/cli/git.rs::<Git>::export` (autonomous), `src/cli/git.rs::<Git>::snapshot` (autonomous)
- **Enforced in:** test: `tests/commands.rs::check_against_a_base_reports_only_the_errors_that_are_new` (autonomous), test: `src/cli/git.rs::tests::batch_output_splits_into_each_blob` (autonomous), test: `tests/anchor.rs::check_against_a_base_reports_an_anchor_lost_since_the_base` (autonomous)

### <a id="cli-r009"></a>CLI-R009 Move to another area

> spottor SHALL let an author move an item to another area under a new id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D010](../areas/CLI.md#cli-d010) Move and renumber
- **Terms:** `author`, `id`, `spottor`
- **Implemented in:** `src/cli/commands/move_item.rs::run` (autonomous), `src/cli/commands/move_item.rs::new_id` (autonomous), `src/cli/rename.rs::rename` (autonomous)
- **Enforced in:** test: `tests/commands.rs::move_gives_the_item_the_next_id_of_the_other_area` (autonomous)

### <a id="cli-r010"></a>CLI-R010 Mentions follow a new id

> WHEN an item gets a new id, spottor SHALL rewrite each mention of its old id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D010](../areas/CLI.md#cli-d010) Move and renumber
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/cli/rename.rs::rename` (autonomous), `src/cli/rename.rs::rewrite` (autonomous), `src/write/mod.rs::moved_with` (autonomous)
- **Enforced in:** test: `tests/commands.rs::a_move_rewrites_each_mention_of_the_old_id` (autonomous), test: `tests/commands.rs::check_against_a_base_reports_only_the_errors_that_are_new` (autonomous)

### <a id="cli-r011"></a>CLI-R011 An old id still leads to its item

> spottor SHALL lead from an old id to the item that holds it now.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D010](../areas/CLI.md#cli-d010) Move and renumber
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/model/spec.rs::<Spec>::resolve` (autonomous), `src/cli/commands/apply.rs::current` (autonomous), `src/cli/commands/apply.rs::current_of` (autonomous), `src/cli/commands/apply.rs::current_target` (autonomous)
- **Enforced in:** test: `tests/commands.rs::an_old_id_still_leads_to_the_item_that_holds_it_now` (autonomous), test: `tests/commands.rs::an_erased_id_or_a_loop_of_moves_leads_to_no_item` (autonomous), test: `tests/view.rs::an_old_id_leads_to_the_item_it_moved_to` (autonomous)

### <a id="cli-r012"></a>CLI-R012 A collision takes the next id

> IF a merged branch gives a held id to another item, THEN spottor SHALL give the item of the branch the next free id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D001](../areas/CLI.md#cli-d001) Ids that collide across branches
- **Terms:** `id`, `spottor`
- **Implemented in:** `src/cli/commands/move_item.rs::collisions` (autonomous), `src/cli/commands/move_item.rs::free_id` (autonomous), `src/cli/commands/move_item.rs::same_item` (autonomous)
- **Enforced in:** test: `tests/commands.rs::an_item_of_a_merged_branch_whose_id_collides_takes_the_next_free_id` (autonomous)

### <a id="cli-r013"></a>CLI-R013 Amend keeps the id

> spottor SHALL let an author amend an item with no change to its id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D009](../areas/CLI.md#cli-d009) The command that rewords is amend
- **Terms:** `amend`, `author`, `id`, `spottor`
- **Implemented in:** `src/cli/commands/amend.rs::amend` (autonomous), `src/cli/commands/amend.rs::main_text` (autonomous)
- **Enforced in:** test: `tests/commands.rs::amend_rewords_an_item_and_keeps_its_id` (autonomous)

### <a id="cli-r014"></a>CLI-R014 The main branch is found

> spottor SHALL take the main branch from origin HEAD, then main, then master.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [CLI-D001](../areas/CLI.md#cli-d001) Ids that collide across branches
- **Terms:** `main branch`, `spottor`
- **Implemented in:** `src/cli/git.rs::<Git>::main_branch` (autonomous), `src/cli/commands/init.rs::main_branch` (autonomous)
- **Enforced in:** test: `tests/commands.rs::the_main_branch_is_found_from_origin_head_then_main_then_master` (autonomous)

### <a id="cli-r015"></a>CLI-R015 A check with no git

> spottor SHALL check a spec in a directory with no git repository.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [CLI-D012](../areas/CLI.md#cli-d012) git for history, not for checking
- **Terms:** `git`, `spec`, `spottor`
- **Implemented in:** `src/store/repo.rs::<Repo>::discover` (autonomous), `src/store/repo.rs::<Repo>::state_dir` (autonomous)
- **Enforced in:** test: `tests/cli.rs::a_spec_outside_any_git_repository_is_checked` (autonomous), test: `tests/commands.rs::a_command_that_needs_history_says_it_needs_git` (autonomous)

### <a id="cli-r016"></a>CLI-R016 History needs git

> IF a command needs history and git is absent, THEN spottor SHALL say that it needs git.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [CLI-D012](../areas/CLI.md#cli-d012) git for history, not for checking
- **Terms:** `git`, `spottor`
- **Implemented in:** `src/cli/git.rs::<Git>::of` (autonomous), `src/cli/git.rs::GitError::Absent` (autonomous)
- **Enforced in:** test: `tests/commands.rs::a_command_that_needs_history_says_it_needs_git` (autonomous)

### <a id="cli-r017"></a>CLI-R017 A subcommand for each kind

> spottor SHALL refuse a flag that the kind of the new item does not have, before the command runs.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [CLI-D005](../areas/CLI.md#cli-d005) A subcommand for each kind
- **Terms:** `kind`, `spottor`
- **Implemented in:** `src/cli/commands/new.rs::NewCommand` (autonomous)
- **Enforced in:** test: `tests/commands.rs::a_flag_of_another_kind_is_refused_before_the_command_runs` (autonomous), test: `tests/cli.rs::a_flag_the_kind_does_not_have_is_refused_before_anything_runs` (autonomous)

### <a id="cli-r018"></a>CLI-R018 Existing content can be anchored

> spottor SHALL let an author anchor a new item to content that existed before the item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-028](../needs.md#need-028) Existing content can be specified
- **Cites:** [CLI-D014](../areas/CLI.md#cli-d014) Adopting existing code comes later
- **Terms:** `anchor`, `author`, `content`, `spottor`
- **Implemented in:** `src/cli/commands/anchor.rs::run` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::content_that_existed_before_the_item_can_be_anchored` (autonomous)

### <a id="cli-r019"></a>CLI-R019 A typed path from where spottor runs

> spottor SHALL read a selector typed on the command line relative to the directory where it runs.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-022](../needs.md#need-022) It fits any repository's layout
- **Cites:** [CLI-D019](../areas/CLI.md#cli-d019) Typed paths are read from where spottor runs
- **Terms:** `selector`, `spottor`
- **Implemented in:** `src/anchor/selector.rs::rebase` (autonomous), `src/cli/commands/anchor.rs::typed` (autonomous), `src/cli/env.rs::<Env>::here` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::a_selector_typed_in_a_subdirectory_is_read_from_there` (autonomous), test: `src/anchor/selector.rs::tests::a_typed_selector_is_read_from_where_it_was_typed` (autonomous)

## Decisions

### <a id="cli-d001"></a>CLI-D001 Ids that collide across branches

> The main branch holds the final ids, and an item from a merged branch whose id collides gets the next free id.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `id`, `main branch`

**Overview.**

Ruled by nikessel on 2026-11-25. Draft SG-IDEN-02.

- **Option** `first`: The first item to be written wins.
- **Option** `main`: The main branch wins.

- **Chosen:** `main`. Because: An id on the main branch is then never changed by a merge.
- **Rejected:** `first`. Because: Branches do not record when an item was written.

### <a id="cli-d002"></a>CLI-D002 A converter moves the spec

> A converter outside the product moves this spec from the format of toulmin 0.6.0 to the format of spottor once.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `converter`, `spec`, `spottor`, `toulmin`

**Overview.**

Ruled by nikessel on 2026-11-25. Draft SG-BOOT-02.

- **Option** `converter`: A converter used once.
- **Option** `hand`: By hand.
- **Option** `import`: An import command.

- **Chosen:** `converter`. Because: Moving by hand loses dates and links, and an import command is a promise of compatibility.
- **Rejected:** `hand`. Because: Slow, and dates and links get lost.
- **Rejected:** `import`. Because: A promise against the first non-goal.

### <a id="cli-d003"></a>CLI-D003 About twenty commands

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `tool`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CLI-01.

- **Option** `forty`: The forty of the old tool.
- **Option** `twenty`: About twenty commands.

<details><summary>The choice, which no human has seen yet</summary>

> The product has about twenty commands, merged from the forty of the old tool, with one for each act of an author.

- **Chosen:** `twenty`. Because: Forty commands were hard to learn, and many did one thing twice.
- **Rejected:** `forty`. Because: Many did one thing twice.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d004"></a>CLI-D004 A write that adds an error is refused

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-CLI-02.

- **Option** `refuse`: Refuse the write.
- **Option** `warn`: Write it and report.

<details><summary>The choice, which no human has seen yet</summary>

> Each write is checked before it is written, and one that adds an error writes nothing.

- **Chosen:** `refuse`. Because: An agent then never leaves the spec worse than it found it.
- **Rejected:** `warn`. Because: Errors would pile up.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d005"></a>CLI-D005 A subcommand for each kind

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `kind`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-CLI-03.

- **Option** `one`: One command with every flag.
- **Option** `per-kind`: A subcommand for each kind.

<details><summary>The choice, which no human has seen yet</summary>

> Each kind has its own subcommand of new, with only the flags that kind has.

- **Chosen:** `per-kind`. Because: A flag the kind lacks is then refused before the command runs.
- **Rejected:** `one`. Because: The old edit command refused flags at run time.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d006"></a>CLI-D006 Lint levels in the configuration

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `code`, `diagnostic`

**Overview.**

F42. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CLI-04.

- **Option** `fixed`: Fixed levels.
- **Option** `levels`: Levels in the configuration.

<details><summary>The choice, which no human has seen yet</summary>

> Each diagnostic has a code, a name and a default level, and the configuration sets the level by code, name or group.

- **Chosen:** `levels`. Because: A project then sets how strict it is, as with cargo.
- **Rejected:** `fixed`. Because: One level is unable to fit every project.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d007"></a>CLI-D007 Output for people and for agents

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `diagnostic`

**Overview.**

F22. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CLI-05.

- **Option** `both`: Text, JSON lines, and a file for long output.
- **Option** `text`: Text only.

<details><summary>The choice, which no human has seen yet</summary>

> Diagnostics print as rustc prints them, as JSON lines on request, and long output goes to a file.

- **Chosen:** `both`. Because: An agent then gets no more than it can use.
- **Rejected:** `text`. Because: A program would parse prose.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d008"></a>CLI-D008 Exit codes

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-CLI-06.

- **Option** `three`: Three exit codes.
- **Option** `two`: Two exit codes.

<details><summary>The choice, which no human has seen yet</summary>

> A command exits with 0 when nothing denies, 1 when something denies, and 2 when it is unable to run.

- **Chosen:** `three`. Because: A hook then tells a failed check from a broken run.
- **Rejected:** `two`. Because: A hook could not tell the two apart.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d009"></a>CLI-D009 The command that rewords is amend

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `amend`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-IDEN-03.

- **Option** `amend`: amend.
- **Option** `rephrase`: rephrase.

<details><summary>The choice, which no human has seen yet</summary>

> The command that rewords an item or adds to it, with no change to what it is for, is called amend.

- **Chosen:** `amend`. Because: It also covers adding a rationale or a link, which is not rewording.
- **Rejected:** `rephrase`. Because: It names only a part of what the command does.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d010"></a>CLI-D010 Move and renumber

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `id`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-IDEN-04.

- **Option** `record`: A new id, with the old one recorded.
- **Option** `rewrite`: Rewrite mentions, with no record.

<details><summary>The choice, which no human has seen yet</summary>

> Moving an item gives it a new id, rewrites each mention, and records the old id so it still leads to the item.

- **Chosen:** `record`. Because: A citation made before the move still leads to the item.
- **Rejected:** `rewrite`. Because: A link from outside the spec would break.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d011"></a>CLI-D011 Comparing against a base commit

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `base commit`, `code`

**Overview.**

F20. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-IDEN-05.

- **Option** `all`: Report every error.
- **Option** `new`: Report only new errors.

<details><summary>The choice, which no human has seen yet</summary>

> A check against a base commit reports only the errors that are new, matched by their code and their item.

- **Chosen:** `new`. Because: An author then sees what the change broke.
- **Rejected:** `all`. Because: Old errors would hide the new ones.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d012"></a>CLI-D012 git for history, not for checking

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `git`, `spec`, `tool`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-IDEN-06.

- **Option** `always`: git always.
- **Option** `history`: git only for history.

<details><summary>The choice, which no human has seen yet</summary>

> The tool checks a spec with no git, and asks for git only for history.

- **Chosen:** `history`. Because: A spec can then be checked anywhere.
- **Rejected:** `always`. Because: A spec could not be checked in an archive.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d013"></a>CLI-D013 Hooks are documented, not installed

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `tool`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CLI-08.

- **Option** `documented`: Documented hooks.
- **Option** `install`: Install hooks at init.

<details><summary>The choice, which no human has seen yet</summary>

> The tool installs no hook unless the user agrees, and the guide shows a hook and a step for CI.

- **Chosen:** `documented`. Because: A tool that writes hooks unasked surprises a user.
- **Rejected:** `install`. Because: It changes the setup of a repository unasked.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d014"></a>CLI-D014 Adopting existing code comes later

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `spec`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-CLI-09.

- **Option** `later`: Later, when a user brings existing code.
- **Option** `now`: The flow of the old tool now.

<details><summary>The choice, which no human has seen yet</summary>

> A spec for content that exists is written like any other spec, with no flow of its own in the first release.

- **Chosen:** `later`. Because: No user of spottor brings existing code yet.
- **Rejected:** `now`. Because: It costs four commands with no user.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d015"></a>CLI-D015 spottor reads its own spec first

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `spottor`, `toulmin`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-BOOT-01.

- **Option** `last`: Move the spec at the end.
- **Option** `self-first`: Its own spec first.

<details><summary>The choice, which no human has seen yet</summary>

> The first goal of the build is spottor holding its own spec, after which toulmin 0.6.0 leaves it.

- **Chosen:** `self-first`. Because: The work then moves to spottor soon, and its faults show early.
- **Rejected:** `last`. Because: Faults would show late.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="cli-d016"></a>CLI-D016 One gate at a time

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spottor`, `toulmin`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-BOOT-03.

- **Option** `one`: One gate at a time.
- **Option** `two`: Both gates at once.

<details><summary>The choice, which no human has seen yet</summary>

> Until the switch, toulmin 0.6.0 is the gate, and at the switch the hooks and CI move to spottor in one commit.

- **Chosen:** `one`. Because: Two gates that disagree would block each other.
- **Rejected:** `two`. Because: They would disagree on each new rule.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d017"></a>CLI-D017 One crate

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-AREA-03.

- **Option** `one`: One package.
- **Option** `workspace`: A workspace of crates.

<details><summary>The choice, which no human has seen yet</summary>

> The product is one package with a library and a thin binary, with one module for each area.

- **Chosen:** `one`. Because: No second crate is needed yet.
- **Rejected:** `workspace`. Because: Nothing needs a second crate yet.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d018"></a>CLI-D018 How each kind of requirement is shown to hold

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `diagnostic`, `git`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-VERI.

- **Option** `fixtures`: Fixtures, faults and the hashes of git.
- **Option** `manual`: Manual checks.

<details><summary>The choice, which no human has seen yet</summary>

> Each diagnostic has a fixture that triggers it, writes are tested by injected faults, and hashes are compared with those of git.

- **Chosen:** `fixtures`. Because: Each proves a claim that a reader of the code alone is unable to check.
- **Rejected:** `manual`. Because: They are not repeated.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="cli-d019"></a>CLI-D019 Typed paths are read from where spottor runs

> A path typed on the command line is read from the directory where spottor runs, and stored from the root of the repository.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `spottor`

**Overview.**

Selectors of a lint stay at the root. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `here`: From the current directory, as Cargo does.
- **Option** `root`: From the root of the repository, as before.

- **Chosen:** `here`. Because: A path typed in a subdirectory then means what the shell means by it.
- **Rejected:** `root`. Because: A path the shell completed in a subdirectory would name the wrong file.
