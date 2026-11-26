# AUTO: Automation

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How much the agent decides: modes on each write, the autonomy setup and its ceilings, risk, the activity log, check-ins and what autonomy later costs.

- **Risk:** low
- **May depend on:** [MODEL](../areas/MODEL.md) Item model, [REVIEW](../areas/REVIEW.md) Review, [STORE](../areas/STORE.md) Storage
- **Autonomy:** default options:human_first, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area STORE handles this dimension for this area. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area STORE handles this dimension for this area. |
| [DIM-003](../needs.md#dim-003) Malformed files | excluded: The area STORE handles this dimension for this area. |

## Requirements

### <a id="auto-r001"></a>AUTO-R001 The mode of each write

> spottor SHALL record the mode in each write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D006](../areas/AUTO.md#auto-d006) Automation is an area; [AUTO-D008](../areas/AUTO.md#auto-d008) Each write records its mode and author
- **Terms:** `mode`, `spottor`
- **Implemented in:** `src/write/mod.rs::record` (autonomous), `src/auto/ceiling.rs::<Limits>::mode_of` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_records_its_mode_and_its_author` (autonomous), test: `tests/transaction.rs::a_write_records_date_act_mode_and_author` (autonomous)

### <a id="auto-r002"></a>AUTO-R002 The author of each write

> spottor SHALL record the author in each write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D006](../areas/AUTO.md#auto-d006) Automation is an area; [AUTO-D008](../areas/AUTO.md#auto-d008) Each write records its mode and author
- **Terms:** `author`, `spottor`
- **Implemented in:** `src/write/mod.rs::record` (autonomous), `src/cli/env.rs::<Env>::writer` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_records_its_mode_and_its_author` (autonomous), test: `tests/auto_cli.rs::an_agent_name_that_is_not_utf8_is_refused_not_read_as_a_person` (autonomous)

### <a id="auto-r003"></a>AUTO-R003 The human an agent wrote for

> WHEN an agent writes for a human, spottor SHALL record that human in the write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D008](../areas/AUTO.md#auto-d008) Each write records its mode and author
- **Terms:** `spottor`
- **Implemented in:** `src/cli/env.rs::<Env>::writer` (autonomous), `src/model/history.rs::Author::Agent` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::an_agent_write_records_the_human_it_wrote_for` (autonomous)

### <a id="auto-r004"></a>AUTO-R004 The default mode

> WHERE a write names no mode, spottor SHALL record the default mode of the setup.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D007](../areas/AUTO.md#auto-d007) The rungs; [AUTO-D010](../areas/AUTO.md#auto-d010) The autonomy setup
- **Terms:** `mode`, `setup`, `spottor`
- **Implemented in:** `src/auto/ceiling.rs::<Limits>::mode_of` (autonomous), `src/model/setup.rs::<AutonomySetup>::resolve` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_naming_no_mode_records_the_default_of_the_setup` (autonomous), test: `tests/auto.rs::a_write_naming_no_mode_records_the_default_of_its_kind` (autonomous)

### <a id="auto-r005"></a>AUTO-R005 The ceiling refuses

> IF a write records a mode above its ceiling, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D007](../areas/AUTO.md#auto-d007) The rungs; [AUTO-D010](../areas/AUTO.md#auto-d010) The autonomy setup
- **Terms:** `ceiling`, `mode`, `spottor`
- **Implemented in:** `src/write/mod.rs::record` (autonomous), `src/auto/ceiling.rs::<Limits>::is_above` (autonomous), `src/model/history.rs::<Mode>::is_above` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_above_the_ceiling_is_refused_and_nothing_is_written` (autonomous), test: `tests/auto_cli.rs::a_write_of_unknown_mode_is_above_every_ceiling_below_autonomous` (autonomous), test: `tests/transaction.rs::a_write_above_its_ceiling_is_refused` (autonomous)

### <a id="auto-r006"></a>AUTO-R006 The strictest ceiling

> spottor SHALL hold each write to the strictest ceiling that reaches it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-004](../needs.md#need-004) Care matches what is at stake
- **Cites:** [AUTO-D012](../areas/AUTO.md#auto-d012) Risk is nested
- **Terms:** `ceiling`, `spottor`
- **Implemented in:** `src/auto/ceiling.rs::limits` (autonomous)
- **Enforced in:** test: `tests/auto.rs::the_risk_of_the_item_and_of_its_area_lower_the_ceiling` (autonomous), test: `src/model/setup.rs::tests::the_strictest_ceiling_and_the_nearest_default_hold` (autonomous)

### <a id="auto-r007"></a>AUTO-R007 The setup comes first

> spottor SHALL refuse the first item of a spec until its setup holds a default mode.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D010](../areas/AUTO.md#auto-d010) The autonomy setup
- **Terms:** `mode`, `setup`, `spec`, `spottor`
- **Implemented in:** `src/model/setup.rs::SpecFile::autonomy` (autonomous), `src/cli/commands/init.rs::run` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::no_item_is_created_before_the_setup_holds_a_default_mode` (autonomous), test: `tests/cli.rs::init_refuses_without_the_autonomy_setup` (autonomous)

### <a id="auto-r008"></a>AUTO-R008 A lowered ceiling

> IF an item was written above a ceiling that was lowered later, THEN spottor SHALL report it for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D010](../areas/AUTO.md#auto-d010) The autonomy setup
- **Terms:** `ceiling`, `review`, `spottor`
- **Implemented in:** `src/auto/checks.rs::above_ceiling` (autonomous)
- **Enforced in:** test: `tests/auto.rs::an_item_written_above_a_lowered_ceiling_is_reported_until_reviewed` (autonomous)

### <a id="auto-r009"></a>AUTO-R009 The least sure choices first

> spottor SHALL list the decisions that an agent took for a human, the least sure first.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D011](../areas/AUTO.md#auto-d011) The choices of the agent, graded
- **Terms:** `spottor`
- **Implemented in:** `src/auto/stats.rs::on_behalf` (autonomous), `src/cli/commands/stats.rs::run` (autonomous), `src/cli/commands/new.rs::run` (autonomous)
- **Enforced in:** test: `tests/auto.rs::decisions_taken_for_a_human_are_listed_least_sure_first` (autonomous), test: `tests/auto_cli.rs::a_delegated_decision_of_an_agent_names_whom_it_was_for` (autonomous)

### <a id="auto-r010"></a>AUTO-R010 What each mode later cost

> spottor SHALL total the items of each mode with the share that changed later.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D013](../areas/AUTO.md#auto-d013) Autonomy against its later cost
- **Terms:** `mode`, `spottor`
- **Implemented in:** `src/auto/stats.rs::costs` (autonomous)
- **Enforced in:** test: `tests/auto.rs::the_cost_report_totals_items_per_mode_with_the_share_changed` (autonomous), test: `tests/auto_cli.rs::the_reports_list_on_behalf_decisions_modes_and_active_time` (autonomous)

### <a id="auto-r012"></a>AUTO-R012 A toggle starts a period

> WHEN a human toggles activity on, spottor SHALL start a period in the activity log.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D001](../areas/AUTO.md#auto-d001) One toggle for activity
- **Terms:** `activity log`, `period`, `spottor`
- **Implemented in:** `src/auto/activity.rs::toggle_on` (autonomous), `src/auto/activity.rs::toggle_off` (autonomous), `src/cli/commands/active.rs::run` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::toggling_on_starts_a_period_and_off_ends_it` (autonomous), test: `src/auto/activity.rs::tests::toggling_on_while_active_resets_the_timeout` (autonomous)

### <a id="auto-r013"></a>AUTO-R013 A timeout ends a period

> WHEN a period passes the timeout of the configuration, spottor SHALL end it as timed out.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D002](../areas/AUTO.md#auto-d002) A timeout ends a forgotten period
- **Terms:** `period`, `spottor`, `timeout`
- **Implemented in:** `src/auto/activity.rs::as_of` (autonomous), `src/auto/activity.rs::end_timed_out` (autonomous), `src/auto/config.rs::Timeout` (autonomous)
- **Enforced in:** test: `tests/auto.rs::a_period_past_the_timeout_ends_as_timed_out` (autonomous), test: `tests/auto_cli.rs::a_forgotten_period_ends_as_timed_out_at_the_next_toggle` (autonomous), test: `src/auto/config.rs::tests::timeouts_read_in_minutes_or_hours_or_off` (autonomous)

### <a id="auto-r014"></a>AUTO-R014 Overlapping periods

> IF two periods of the activity log overlap, THEN spottor SHALL report it at the level that the configuration sets.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D003](../areas/AUTO.md#auto-d003) The log is one file, merged by union
- **Terms:** `activity log`, `period`, `spottor`
- **Implemented in:** `src/auto/activity.rs::overlaps` (autonomous), `src/auto/checks.rs::activity_log` (autonomous)
- **Enforced in:** test: `tests/auto.rs::overlapping_periods_of_one_human_are_reported` (autonomous), test: `tests/auto_cli.rs::overlapping_periods_are_reported_at_the_configured_level` (autonomous)

### <a id="auto-r015"></a>AUTO-R015 Writes need the human

> WHILE no human is active, spottor SHALL refuse a write at a mode other than autonomous where the configuration enforces activity.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D004](../areas/AUTO.md#auto-d004) Writes need the human while enforced
- **Terms:** `mode`, `spottor`
- **Implemented in:** `src/auto/mod.rs::<TxState>::applied` (autonomous), `src/auto/config.rs::Enforce` (autonomous), `src/auto/activity.rs::active_humans` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_needing_a_human_is_refused_while_none_is_active_where_enforced` (autonomous), test: `tests/auto_cli.rs::a_write_while_no_human_is_active_is_warned_where_configured` (autonomous), test: `tests/auto_cli.rs::a_human_whose_period_timed_out_is_not_active` (autonomous)

### <a id="auto-r016"></a>AUTO-R016 The current spec

> IF a write names a spec other than the current spec, THEN spottor SHALL refuse it where the configuration says so.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D005](../areas/AUTO.md#auto-d005) The current spec
- **Terms:** `current spec`, `spec`, `spottor`
- **Implemented in:** `src/auto/mod.rs::<TxState>::open` (autonomous), `src/auto/mod.rs::<TxState>::committed` (autonomous), `src/auto/activity.rs::switch_to` (autonomous), `src/auto/activity.rs::current_spec` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_to_another_spec_is_refused_where_configured` (autonomous), test: `tests/auto_cli.rs::a_write_to_another_spec_switches_to_it_by_default` (autonomous)

### <a id="auto-r017"></a>AUTO-R017 Active time

> spottor SHALL total the active time of each spec from the activity log.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D013](../areas/AUTO.md#auto-d013) Autonomy against its later cost
- **Terms:** `activity log`, `spec`, `spottor`
- **Implemented in:** `src/auto/activity.rs::active_time` (autonomous), `src/cli/commands/stats.rs::run` (autonomous)
- **Enforced in:** test: `tests/auto.rs::active_time_is_totalled_per_human` (autonomous), test: `tests/auto_cli.rs::the_reports_list_on_behalf_decisions_modes_and_active_time` (autonomous)

### <a id="auto-r018"></a>AUTO-R018 Check-ins are recorded

> spottor SHALL record each check-in in the activity log.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [AUTO-D014](../areas/AUTO.md#auto-d014) Disagreement and check-ins
- **Terms:** `activity log`, `check-in`, `spottor`
- **Implemented in:** `src/auto/activity.rs::checkin` (autonomous), `src/cli/commands/checkin.rs::run` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_checkin_is_recorded_in_the_log` (autonomous)

### <a id="auto-r019"></a>AUTO-R019 A reminder to check in

> WHEN the writes above recommend since the last check-in pass the number that the configuration sets, spottor SHALL remind the author.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 linked at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [AUTO-D014](../areas/AUTO.md#auto-d014) Disagreement and check-ins
- **Terms:** `author`, `check-in`, `spottor`
- **Implemented in:** `src/auto/mod.rs::<TxState>::checked` (autonomous), `src/auto/activity.rs::since_checkin` (autonomous), `src/auto/config.rs::ActivitySection` (autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_reminder_comes_after_the_configured_writes_above_recommend` (autonomous)

### <a id="auto-r020"></a>AUTO-R020 The mode of each piece of code

> spottor SHALL record the code mode of each anchored piece of code once, however many requirements anchor it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D015](../areas/AUTO.md#auto-d015) Code carries its mode for each piece of code
- **Terms:** `anchor`, `code`, `mode`, `spottor`
- **Implemented in:** `src/auto/code_mode.rs::record_code` (autonomous), `src/model/kinds.rs::CodeRecord` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::code_that_two_requirements_anchor_has_one_record` (autonomous)

**Overview.**

Supersedes AUTO-R011 (the code mode) once it is built.

### <a id="auto-r021"></a>AUTO-R021 Linking keeps the code mode

> WHEN an anchor names code that already has a record, spottor SHALL keep the mode of that record unless the write declares another.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D015](../areas/AUTO.md#auto-d015) Code carries its mode for each piece of code
- **Terms:** `anchor`, `code`, `mode`, `spottor`
- **Implemented in:** `src/auto/code_mode.rs::record_code` (autonomous)
- **Enforced in:** test: `tests/anchor.rs::linking_code_that_has_a_record_keeps_its_mode` (autonomous)

**Overview.**

The bug met on 2026-11-26 (ea89c8c): anchoring code without a code mode overwrote it.

### <a id="auto-r022"></a>AUTO-R022 The code mode under every ceiling

> IF the code mode of a piece of code is above the ceiling of a requirement that anchors it, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D015](../areas/AUTO.md#auto-d015) Code carries its mode for each piece of code
- **Terms:** `anchor`, `ceiling`, `code`, `mode`, `spottor`
- **Implemented in:** `src/auto/code_mode.rs::hold_to_ceilings` (autonomous)
- **Enforced in:** test: `tests/auto.rs::the_code_mode_is_recorded_and_held_to_the_ceiling` (autonomous)

### <a id="auto-r023"></a>AUTO-R023 Code in the totals of modes

> spottor SHALL count the anchored code of each mode in the totals of modes.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D015](../areas/AUTO.md#auto-d015) Code carries its mode for each piece of code
- **Terms:** `anchor`, `code`, `mode`, `spottor`
- **Implemented in:** `src/auto/stats.rs::costs` (autonomous)
- **Enforced in:** test: `tests/auto.rs::the_totals_of_modes_count_the_code_of_each_mode` (autonomous)

### <a id="auto-r024"></a>AUTO-R024 The default mode of context

> spottor SHALL take the default mode of a write of context from the entry for context in the setup.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D016](../areas/AUTO.md#auto-d016) Writing context has its own autonomy
- **Terms:** `context`, `mode`, `setup`, `spottor`
- **Implemented in:** `src/model/setup.rs::<AutonomySetup>::resolve_context` (autonomous), `src/auto/ceiling.rs::limits` (autonomous)
- **Enforced in:** test: `tests/context.rs::a_write_of_context_takes_its_mode_from_the_setup_entry_for_context` (autonomous)

### <a id="auto-r025"></a>AUTO-R025 The ceiling of context

> IF a write of context records a mode above the ceiling for context, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D016](../areas/AUTO.md#auto-d016) Writing context has its own autonomy
- **Terms:** `ceiling`, `context`, `mode`, `spottor`
- **Implemented in:** `src/model/setup.rs::<AutonomySetup>::resolve_context` (autonomous), `src/auto/ceiling.rs::limits` (autonomous)
- **Enforced in:** test: `tests/context.rs::a_write_of_context_above_its_ceiling_is_refused` (autonomous)

### <a id="auto-r026"></a>AUTO-R026 A write of context is its own act

> spottor SHALL record a write of context with an act of its own.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D016](../areas/AUTO.md#auto-d016) Writing context has its own autonomy
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/model/history.rs::WriteAct` (autonomous)
- **Enforced in:** construction: `src/model/history.rs::WriteAct` (autonomous)

## Decisions

### <a id="auto-d001"></a>AUTO-D001 One toggle for activity

> The human toggles whether the human is active, and the tool logs each period.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `period`, `tool`

**Overview.**

Ruled by nikessel on 2026-11-25 (F46). Draft SG-ACTV-01.

- **Option** `infer`: Take activity from messages.
- **Option** `toggle`: A toggle that the human binds to a key.

- **Chosen:** `toggle`. Because: Reading leaves no trace that a tool can see.
- **Rejected:** `infer`. Because: A message is not a sign of activity.

### <a id="auto-d002"></a>AUTO-D002 A timeout ends a forgotten period

> A period ends after a timeout that the configuration sets, thirty minutes by default, and records how it ended.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `period`, `timeout`

**Overview.**

Ruled by nikessel in batch 11. Draft SG-ACTV-02.

- **Option** `none`: No timeout.
- **Option** `timeout`: A timeout that may be turned off.

- **Chosen:** `timeout`. Because: People forget to toggle off.
- **Rejected:** `none`. Because: A forgotten period would then run for days.

### <a id="auto-d003"></a>AUTO-D003 The log is one file, merged by union

> The activity log is one file in the spec, one line for each period, merged by union.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `activity log`, `period`, `spec`

**Overview.**

Ruled by nikessel in batch 11. Draft SG-ACTV-03.

- **Option** `one-file`: One file, merged by union.
- **Option** `per-day`: A file for each day.

- **Chosen:** `one-file`. Because: It is the simplest layout, and another can follow when it proves a problem.
- **Rejected:** `per-day`. Because: More files with no problem yet to solve.

### <a id="auto-d004"></a>AUTO-D004 Writes need the human while enforced

> While tracking is enforced and no human is active, a write at a mode other than autonomous is refused or given a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `mode`

**Overview.**

Ruled by nikessel on 2026-11-25 (F46). Draft SG-ACTV-04.

- **Option** `enforce`: Refuse, or give a warning, by configuration.
- **Option** `never`: Never enforce.

- **Chosen:** `enforce`. Because: A write that claims a human took part then shows that one did.
- **Rejected:** `never`. Because: The record would then rest on memory alone.

### <a id="auto-d005"></a>AUTO-D005 The current spec

> A file in the git directory names the current spec, and a write to another spec is refused or switches it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `current spec`, `git`, `spec`

**Overview.**

Ruled by nikessel in batch 11. Draft SG-ACTV-05.

- **Option** `file`: A file in the git directory.
- **Option** `none`: No such file.

- **Chosen:** `file`. Because: Active time then belongs to one spec.
- **Rejected:** `none`. Because: Time could not be split between specs.

### <a id="auto-d006"></a>AUTO-D006 Automation is an area

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `mode`

**Overview.**

Session 8, batch 1, question 6. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-AREA-02.

- **Option** `area`: An area of its own.
- **Option** `model`: All of it in the item model.

<details><summary>The choice, which no human has seen yet</summary>

> Automation is an area of its own, and the item model holds only the place for the mode and the author of each write.

- **Chosen:** `area`. Because: It is one subject with its own words, and a user with no agent can turn it off as a whole.
- **Rejected:** `model`. Because: Every area would cite the item model for it.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d007"></a>AUTO-D007 The rungs

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `rung`

**Overview.**

Session 8, batch 1, question 1. The agent is less sure that nikessel wants no rung for delegation. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-AUTO-01.

- **Option** `axes`: Two measures in place of a ladder.
- **Option** `delegated`: A rung for a choice the human hands over.
- **Option** `ladder`: The ladder of the old tool, with a new meaning of facts only.

<details><summary>The choice, which no human has seen yet</summary>

> The rungs are facts only, options, recommend, autonomous and unknown, with the order agent first or human first.

- **Chosen:** `ladder`. Because: It carried two sessions without strain, and a study of cost needs few stable rungs.
- **Rejected:** `axes`. Because: More to learn, and no case yet needs it.
- **Rejected:** `delegated`. Because: Who asked belongs to the author of the write.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d008"></a>AUTO-D008 Each write records its mode and author

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `mode`

**Overview.**

Session 8, batch 1, questions 2 and 3. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-AUTO-02.

- **Option** `each-write`: Mode and author on each write.
- **Option** `item`: One mode for each item.

<details><summary>The choice, which no human has seen yet</summary>

> Each write records its mode, its author, and for an agent the human it wrote for and whether that human delegated the choice.

- **Chosen:** `each-write`. Because: The cost of each mode can only be compared when each version holds the mode it was written at.
- **Rejected:** `item`. Because: Acts such as a review hold choices of their own.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d010"></a>AUTO-D010 The autonomy setup

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `ceiling`, `kind`, `rung`, `setup`, `spec`

**Overview.**

Session 8, batch 1, question 5. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-AUTO-03.

- **Option** `ceiling`: A ceiling only.
- **Option** `default-ceiling`: A default and a ceiling, by spec, area and kind.

<details><summary>The choice, which no human has seen yet</summary>

> The setup holds a default rung and a ceiling for the spec, which an area or a kind may change, and the strictest ceiling holds.

- **Chosen:** `default-ceiling`. Because: A default says how the agent acts, and a ceiling refuses what goes past it.
- **Rejected:** `ceiling`. Because: It does not say how the agent acts.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d011"></a>AUTO-D011 The choices of the agent, graded

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `grade`

**Overview.**

F47. While the spec is held by toulmin 0.6.0, each such decision cites an assumption instead. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-AUTO-04.

- **Option** `assumption`: An assumption for each decision.
- **Option** `field`: A graded field on the decision.

<details><summary>The choice, which no human has seen yet</summary>

> A decision the agent takes for a human holds the human it was for, a grade that the human agrees, and a reason.

- **Chosen:** `field`. Because: An assumption for each decision would have one citer each, and the field is listed the same way.
- **Rejected:** `assumption`. Because: It doubles the items, each with one citer.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d012"></a>AUTO-D012 Risk is nested

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `ceiling`, `criticality`, `spec`

**Overview.**

The agent is least sure whether the criticality of the spec should change anything by itself. Decided by the agent for nikessel on 2026-11-25, confidence low; draft SG-AUTO-05.

- **Option** `binding`: Nested risk that sets the ceiling.
- **Option** `strict`: Risk also sets how strict the checks are.

<details><summary>The choice, which no human has seen yet</summary>

> A spec states its criticality, an area has risk relative to its spec and an item relative to its area, and risk sets ceilings.

- **Chosen:** `binding`. Because: An error costs more in some parts, and the ceiling is where the tool can act on it.
- **Rejected:** `strict`. Because: A check is either right or wrong, at any risk.
- **Taken on behalf of:** nikessel (low, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with low confidence that nikessel agrees (F47).

</details>

### <a id="auto-d013"></a>AUTO-D013 Autonomy against its later cost

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `amend`, `rung`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-AUTO-06.

- **Option** `none`: No report.
- **Option** `report`: A report by rung.

<details><summary>The choice, which no human has seen yet</summary>

> A report totals, for each rung, the items written, how many were amended or retired later, and the active time of the human.

- **Chosen:** `report`. Because: Only a record of each write lets the modes be compared by what they cost.
- **Rejected:** `none`. Because: The comparison would need a script for each question.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d014"></a>AUTO-D014 Disagreement and check-ins

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `check-in`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence low; draft SG-AUTO-07.

- **Option** `setting`: A setting and recorded check-ins.
- **Option** `warning`: A warning when a check-in is due.

<details><summary>The choice, which no human has seen yet</summary>

> Disagreement is a setting that the guide reads, and each check-in is recorded, with a reminder after a number of writes.

- **Chosen:** `setting`. Because: A check-in leaves a trail worth keeping, and the way of disagreeing is a way to work.
- **Rejected:** `warning`. Because: A warning blocks a push under a strict gate.
- **Taken on behalf of:** nikessel (low, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with low confidence that nikessel agrees (F47).

</details>

### <a id="auto-d015"></a>AUTO-D015 Code carries its mode for each piece of code

> The code mode is a property of the anchored code, held once for each piece of code.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`, `code`, `mode`

**Overview.**

Supersedes AUTO-D009 (code carries its mode for each requirement), which the agent took for nikessel on 2026-11-25 with low confidence. The options were put again on 2026-11-26 with the agent's suggestion, link; nikessel chose code. 56 of the 543 anchored selectors are named by more than one requirement. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `code`: One record for each piece of code, holding its hash and mode, which requirements name.
- **Option** `commit`: A trailer on each commit, read through blame.
- **Option** `link`: One mode on each anchor, with a check that keeps the copies equal.
- **Option** `notes`: Line ranges in git notes, written by the harness of the agent.
- **Option** `requirement`: One mode on each requirement, as before.

- **Chosen:** `code`. Because: Two requirements can anchor the same code, so only a record of the code itself gives one answer, kept in the spec without walking history.
- **Rejected:** `commit`. Because: Reading it walks history, and a trailer grows with each requirement linked to the same code.
- **Rejected:** `link`. Because: It stores one fact once for each requirement, and the mode belongs to the code, not to the link.
- **Rejected:** `notes`. Because: It lives outside the spec, is not pushed by default, and gives agent or human rather than a rung.
- **Rejected:** `requirement`. Because: Shared code would carry as many modes as requirements, and linking existing code would overwrite how it was written.

### <a id="auto-d016"></a>AUTO-D016 Writing context has its own autonomy

> The autonomy setup holds a default and a ceiling for writes of context, apart from those of the kind, and the default is autonomous.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `ceiling`, `context`, `kind`, `setup`

**Overview.**

nikessel, round 1: writing context defaults to autonomous even where writing the items does not. A write of context records its own act, `context`, so it does not count as a change to the content of the item. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `fixed`: Always autonomous, with no setting.
- **Option** `kind`: Context follows the mode of the kind of its item.
- **Option** `own`: An entry of its own in the setup.

- **Chosen:** `own`. Because: Context explains an item rather than deciding it, so the agent can write it in full where the item itself waits for the human.
- **Rejected:** `fixed`. Because: A project that wants the human to write the context could not say so.
- **Rejected:** `kind`. Because: Where the human decides each item, the agent could not write the account of it alone.

## Retired

- <a id="auto-r011"></a>AUTO-R011 The code mode: retired 2026-11-26 (superseded by [AUTO-R020](../areas/AUTO.md#auto-r020) The mode of each piece of code)
- <a id="auto-d009"></a>AUTO-D009 Code carries its mode for each requirement: retired 2026-11-26 (superseded by [AUTO-D015](../areas/AUTO.md#auto-d015) Code carries its mode for each piece of code)
