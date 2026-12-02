# AUTO: Automation

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How much the agent decides: modes on each write, the autonomy setup and its ceilings, risk, the activity log, check-ins and what autonomy later costs.

- **Risk:** low
- **May depend on:** [MODEL](../areas/MODEL.md) Item model, [REVIEW](../areas/REVIEW.md) Review, [STORE](../areas/STORE.md) Storage
- **Autonomy:** default autonomous, ceiling autonomous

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
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D006](../areas/AUTO.md#auto-d006) Where the rules of autonomy sit in the spec; [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode
- **Terms:** `mode`, `spottor`
- **Implemented in:** `src/write/mod.rs::record` (autonomous), `src/auto/ceiling.rs::<Limits>::mode_of` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_records_its_mode_and_its_author` (before:autonomous), test: `tests/transaction.rs::a_write_records_date_act_mode_and_author` (before:autonomous)

**Summary.**

Every write records how much the agent decided, so that later one can tell what the agent wrote, and at which rung (NEED-003).

**Overview.**

A **write** is one recorded change to an item, an area or the setup, held as `{date, act, mode, author}`. Its **mode** is the one the write names, else the setup's default (AUTO-R004).

It leaves out the vocabulary: `word add` and `word remove` change `words.json` with no mode recorded, an open question of the review pass.

**Detail.**

```json
"writes": [
  {"date": "2026-12-02", "act": "created", "mode": "recommend:agent_first:took+discussed",
   "author": {"agent": {"name": "claude", "model": "claude-opus-5-5", "acting_for": "nikessel"}}}
]
```

The acts are `created`, `amended`, `status`, `linked`, `unlinked`, `reviewed`, `deferred`, `moved`, `setup` and `context`. A write that spottor refuses records nothing.

- **Refers to:** [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [AUTO-R004](../areas/AUTO.md#auto-r004) The default mode

### <a id="auto-r002"></a>AUTO-R002 The author of each write

> spottor SHALL record the author in each write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D006](../areas/AUTO.md#auto-d006) Where the rules of autonomy sit in the spec; [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode
- **Terms:** `author`, `spottor`
- **Implemented in:** `src/write/mod.rs::record` (autonomous), `src/cli/env.rs::<Env>::writer` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_records_its_mode_and_its_author` (before:autonomous), test: `tests/auto_cli.rs::an_agent_name_that_is_not_utf8_is_refused_not_read_as_a_person` (before:autonomous)

**Summary.**

Every write records who made it, a person or an agent, so a comparison of modes can tell people, agents and models apart.

**Overview.**

The **author** is a person, named by `--author` or else by git's `user.name`, or an agent, read from `SPOTTOR_AGENT=name/model`. An agent name that is not valid UTF-8 is refused rather than read as a person, so a broken variable cannot turn an agent's write into a human's.

**Detail.**

```json
"author": {"person": {"name": "nikessel"}}
"author": {"agent": {"name": "claude", "model": "claude-opus-5-5", "acting_for": "nikessel"}}
```

- **Refers to:** [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode; [AUTO-R003](../areas/AUTO.md#auto-r003) The human an agent wrote for

### <a id="auto-r003"></a>AUTO-R003 The human an agent wrote for

> WHEN an agent writes for a human, spottor SHALL record that human in the write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode
- **Terms:** `spottor`
- **Implemented in:** `src/cli/env.rs::<Env>::writer` (before:autonomous), `src/model/history.rs::Author::Agent` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::an_agent_write_records_the_human_it_wrote_for` (before:autonomous)

**Summary.**

An agent's write names the human it worked for, so that a choice the human handed over can be told from one the agent made alone.

**Overview.**

With `SPOTTOR_AGENT` set, a write needs `--for NAME`; that the human handed the choice over is the mode `delegated`, which only an agent's write can take (AUTO-D023). The author holds whom the agent wrote for, and nothing more (AUTO-D018).

- **Refers to:** [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records; [AUTO-R002](../areas/AUTO.md#auto-r002) The author of each write

### <a id="auto-r004"></a>AUTO-R004 The default mode

> WHERE a write names no mode, spottor SHALL record the default mode of the setup.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records
- **Terms:** `mode`, `setup`, `spottor`
- **Implemented in:** `src/auto/ceiling.rs::<Limits>::mode_of` (before:autonomous), `src/model/setup.rs::<AutonomySetup>::resolve` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_naming_no_mode_records_the_default_of_the_setup` (before:autonomous), test: `tests/auto.rs::a_write_naming_no_mode_records_the_default_of_its_kind` (before:autonomous)

**Summary.**

A write that names no mode still records one, the setup's default, so no write goes unrecorded.

**Overview.**

The **default** is the most specific one the setup gives: the spec's, then its kind's, then the area's, then the area's kind's, each overriding the one before (AUTO-D010). A write of context takes its default from the entry for context instead (AUTO-R024). Every default is `autonomous` (AUTO-R029): a write a human answered names what they saw and answered.

**Detail.**

```json
"autonomy": {"default": "autonomous", "ceiling": "autonomous",
             "kinds": {"decision": {"ceiling": "recommend"}}}
```

With this setup, `spottor new requirement` with no `--mode` records `autonomous`, and `spottor new decision` with none is refused, its default being above its ceiling (AUTO-R005); it names its own, as `--mode recommend:agent_first:took`.

- **Refers to:** [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records; [NEED-002](../needs.md#need-002) The human decides how far the agent goes; [AUTO-R029](../areas/AUTO.md#auto-r029) The default mode is autonomous

### <a id="auto-r005"></a>AUTO-R005 The ceiling refuses

> IF a write records a mode above its ceiling, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [AUTO-D022](../areas/AUTO.md#auto-d022) Where a write of unknown mode stands against a ceiling; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records
- **Terms:** `ceiling`, `mode`, `spottor`
- **Implemented in:** `src/write/mod.rs::record` (autonomous), `src/auto/ceiling.rs::<Limits>::is_above` (before:autonomous), `src/model/history.rs::<Mode>::is_above` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_above_the_ceiling_is_refused_and_nothing_is_written` (before:autonomous), test: `tests/transaction.rs::a_write_above_its_ceiling_is_refused` (before:autonomous)

**Summary.**

A write above its ceiling is refused, so the limit the human set on how far the agent goes holds (F6), rather than being only reported.

**Overview.**

A **ceiling** is the highest rung a write may take; AUTO-R006 says which ceiling reaches a write. A refused write changes no file. A mode of `unknown` is above no ceiling; under one below `autonomous` it is reported instead (AUTO-D022, AUTO-R027).

**Detail.**

Scenario: the area `STORE` has a ceiling of `options`, and an agent runs `spottor new requirement --area STORE --mode autonomous ...`. spottor refuses it, names the ceiling, points to `--mode`, and writes nothing.

This spec's setup has a ceiling of `autonomous` and no risk binding, so no write in it has been refused for this reason.

- **Refers to:** [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records; [AUTO-R006](../areas/AUTO.md#auto-r006) The strictest ceiling; [NEED-002](../needs.md#need-002) The human decides how far the agent goes; [AUTO-D022](../areas/AUTO.md#auto-d022) Where a write of unknown mode stands against a ceiling; [AUTO-R027](../areas/AUTO.md#auto-r027) A write of unknown mode under a ceiling

### <a id="auto-r006"></a>AUTO-R006 The strictest ceiling

> spottor SHALL hold each write to the strictest ceiling that reaches it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-004](../needs.md#need-004) Care matches what is at stake
- **Cites:** [AUTO-D012](../areas/AUTO.md#auto-d012) What risk changes
- **Terms:** `ceiling`, `spottor`
- **Implemented in:** `src/auto/ceiling.rs::limits` (before:autonomous)
- **Enforced in:** test: `tests/auto.rs::the_risk_of_the_item_and_of_its_area_lower_the_ceiling` (before:autonomous), test: `src/model/setup.rs::tests::the_strictest_ceiling_and_the_nearest_default_hold` (before:autonomous)

**Summary.**

When several ceilings apply to one write, the strictest holds, so a stricter limit set for an area, a kind or a risk is never loosened by another.

**Overview.**

The ceilings that reach a write: the spec's, its kind's, the area's, the area's kind's, and, through the **risk binding** (a map from a level of risk to a rung), the risk of the area and, for a requirement, its own risk. Writes of context are held to the entry for context only (AUTO-R025).

No command sets the risk binding; only a hand edit of `spec.json` does, and this spec sets none, an open question.

**Detail.**

```json
"autonomy": {"default": "autonomous", "ceiling": "autonomous"},
"risk_binding": {"high": "options", "critical": "facts_only"}
```

With this, a requirement of risk `high` in an area of risk `low` gets the ceiling `options`. The spec's criticality does not enter the ceiling.

- **Refers to:** [AUTO-D012](../areas/AUTO.md#auto-d012) What risk changes; [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [NEED-004](../needs.md#need-004) Care matches what is at stake

### <a id="auto-r007"></a>AUTO-R007 The setup comes first

> spottor SHALL refuse the first item of a spec until its setup holds a default mode.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds
- **Terms:** `mode`, `setup`, `spec`, `spottor`
- **Implemented in:** `src/model/setup.rs::SpecFile::autonomy` (before:autonomous), `src/cli/commands/init.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::no_item_is_created_before_the_setup_holds_a_default_mode` (before:autonomous), test: `tests/cli.rs::init_refuses_without_the_autonomy_setup` (before:autonomous)

**Summary.**

A spec gets its autonomy setup before its first item, so the agent knows how far it may go from the start (F1).

**Overview.**

`init` refuses to start a spec without `--default-mode` and `--ceiling`, whose default can only be `autonomous` (AUTO-R029). `autonomy` is a required field of `spec.json`, so a spec without it does not load: the rule is held by construction as well as by its tests.

- **Refers to:** [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [NEED-002](../needs.md#need-002) The human decides how far the agent goes; [AUTO-R029](../areas/AUTO.md#auto-r029) The default mode is autonomous

### <a id="auto-r008"></a>AUTO-R008 A lowered ceiling

> IF an item was written above a ceiling that was lowered later, THEN spottor SHALL report it for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds
- **Terms:** `ceiling`, `review`, `spottor`
- **Implemented in:** `src/auto/checks.rs::above_ceiling` (before:autonomous)
- **Enforced in:** test: `tests/auto.rs::an_item_written_above_a_lowered_ceiling_is_reported_until_reviewed` (before:autonomous)

**Summary.**

Lowering a ceiling does not undo what was written above it, so those items are reported for a human to look at again (F8).

**Overview.**

`check` reports A001 `above-ceiling`, a warning, for an item whose last content write (created or amended) is above the ceiling in force and has no review after it. A review after it, of any mode, or an amendment within the ceiling clears it.

It leaves out code records: a code mode above a lowered ceiling is refused only at the next anchoring write (AUTO-R022). Only a hand edit of the setup lowers a ceiling.

- **Refers to:** [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [AUTO-R022](../areas/AUTO.md#auto-r022) The code mode under every ceiling

### <a id="auto-r009"></a>AUTO-R009 The least sure choices first

> spottor SHALL list the decisions that an agent took for a human, the least sure first.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D011](../areas/AUTO.md#auto-d011) How a decision taken for a human is recorded
- **Terms:** `spottor`
- **Implemented in:** `src/auto/stats.rs::on_behalf` (before:autonomous), `src/cli/commands/stats.rs::run` (before:autonomous), `src/cli/commands/new.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/auto.rs::decisions_taken_for_a_human_are_listed_least_sure_first` (before:autonomous), test: `tests/auto_cli.rs::a_delegated_decision_of_an_agent_names_whom_it_was_for` (before:autonomous)

**Summary.**

The decisions an agent took for a human are where a review starts, so spottor lists them with the least sure first (F47).

**Overview.**

`spottor stats on-behalf` lists the live decisions that hold an `on_behalf` field, ordered by confidence, then likelihood, then the riskier area first. `spottor new decision` refuses an agent's decision at `delegated` or `autonomous`, where the agent chose for the human, unless it gives `--on-behalf-of`, `--on-behalf-grade` and `--on-behalf-why` together.

**Detail.**

```text
AUTO-D012 low for nikessel, area risk low: Risk is nested
    The agent took this decision for nikessel on the night of 2026-11-25, ...
66 decision(s) taken for a human
```

- **Refers to:** [AUTO-D011](../areas/AUTO.md#auto-d011) How a decision taken for a human is recorded; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records

### <a id="auto-r012"></a>AUTO-R012 A toggle starts a period

> WHEN a human toggles activity on, spottor SHALL start a period in the activity log.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D001](../areas/AUTO.md#auto-d001) How spottor learns when the human is active
- **Terms:** `activity log`, `period`, `spottor`
- **Implemented in:** `src/auto/activity.rs::toggle_on` (before:autonomous), `src/auto/activity.rs::toggle_off` (before:autonomous), `src/cli/commands/active.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::toggling_on_starts_a_period_and_off_ends_it` (before:autonomous), test: `src/auto/activity.rs::tests::toggling_on_while_active_resets_the_timeout` (before:autonomous)

**Summary.**

Only the human can say when they are working, so a toggle the human makes opens a period in the log (F46).

**Overview.**

`spottor active on` opens a **period**, a span in which a human is active, in the spec's `activity.log`; `active off` ends it. Toggling on while active resets the timeout rather than opening a second period. An agent's toggle is refused: it would defeat the check that a human was there.

**Detail.**

```json
{"period": {"human": "nikessel", "start": "2026-11-25T19:30:00Z",
            "state": {"open": {"renewed": "2026-11-25T19:30:00Z"}}}}
```

`--at TIME` records a toggle at another time. `active status` shows who is active and which spec is current.

- **Refers to:** [AUTO-D001](../areas/AUTO.md#auto-d001) How spottor learns when the human is active; [NEED-031](../needs.md#need-031) Time is measured, not estimated

### <a id="auto-r013"></a>AUTO-R013 A timeout ends a period

> WHEN a period passes the timeout of the configuration, spottor SHALL end it as timed out.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D002](../areas/AUTO.md#auto-d002) What ends a period the human forgot to end
- **Terms:** `period`, `spottor`, `timeout`
- **Implemented in:** `src/auto/activity.rs::as_of` (before:autonomous), `src/auto/activity.rs::end_timed_out` (before:autonomous), `src/auto/config.rs::Timeout` (before:autonomous)
- **Enforced in:** test: `tests/auto.rs::a_period_past_the_timeout_ends_as_timed_out` (before:autonomous), test: `tests/auto_cli.rs::a_forgotten_period_ends_as_timed_out_at_the_next_toggle` (before:autonomous), test: `src/auto/config.rs::tests::timeouts_read_in_minutes_or_hours_or_off` (before:autonomous)

**Summary.**

People forget to toggle off, so a period ends by itself after the timeout and says so, which bounds what one forgotten toggle can add.

**Overview.**

The timeout is `[activity] timeout`: minutes (`30m`), hours (`2h`) or `off`; 30 minutes by default. It runs from the last toggle on. It is applied when the log is next read, and the period ends at the time it ran out, with `by: timeout`, not at the time it was noticed.

- **Refers to:** [AUTO-D002](../areas/AUTO.md#auto-d002) What ends a period the human forgot to end; [AUTO-R012](../areas/AUTO.md#auto-r012) A toggle starts a period

### <a id="auto-r014"></a>AUTO-R014 Overlapping periods

> IF two periods of the activity log overlap, THEN spottor SHALL report it at the level that the configuration sets.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D003](../areas/AUTO.md#auto-d003) How the activity log is kept in git
- **Terms:** `activity log`, `period`, `spottor`
- **Implemented in:** `src/auto/activity.rs::overlaps` (before:autonomous), `src/auto/checks.rs::activity_log` (before:autonomous)
- **Enforced in:** test: `tests/auto.rs::overlapping_periods_of_one_human_are_reported` (before:autonomous), test: `tests/auto_cli.rs::overlapping_periods_are_reported_at_the_configured_level` (before:autonomous)

**Summary.**

Merged logs can say a human was in two places at once, which would count the same time twice, so spottor reports overlapping periods.

**Overview.**

`check` reports A002 `overlapping-periods` at the level the configuration gives that code. The check compares the periods of one human only; two humans may well work at once. The statement says "two periods", which claims more than the code and the decision; an open question of the review pass. AUTO-D003's union merge is what lets two branches' periods meet.

**Record.**

The rule is nikessel's, from the batch 11 follow-up (2026-11-25): logs from several branches or containers are merged, and periods that overlap say the human was in two places at once; ideally a merge conflict, else a warning or a refusal from spottor.

- **Refers to:** [AUTO-D003](../areas/AUTO.md#auto-d003) How the activity log is kept in git; [NEED-031](../needs.md#need-031) Time is measured, not estimated

### <a id="auto-r015"></a>AUTO-R015 Writes need the human

> WHILE no human is active, spottor SHALL refuse a write at a mode other than autonomous where the configuration enforces activity.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D004](../areas/AUTO.md#auto-d004) Whether a write needs an active human
- **Terms:** `mode`, `spottor`
- **Implemented in:** `src/auto/mod.rs::<TxState>::applied` (before:autonomous), `src/auto/config.rs::Enforce` (before:autonomous), `src/auto/activity.rs::active_humans` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_needing_a_human_is_refused_while_none_is_active_where_enforced` (before:autonomous), test: `tests/auto_cli.rs::a_write_while_no_human_is_active_is_warned_where_configured` (before:autonomous), test: `tests/auto_cli.rs::a_human_whose_period_timed_out_is_not_active` (before:autonomous)

**Summary.**

A mode below autonomous claims a human took part, so where the configuration asks, spottor refuses such a write while no human is active.

**Overview.**

`[activity] enforce` is `off` (the default), `warn` or `refuse`. While no human has an open period, a write at any mode but `autonomous` is warned about or refused. A period that has timed out does not count. It also reads the log of the spec that was current before, so a write that switches specs does not lose the human. Reads, `check` included, are never held back.

- **Refers to:** [AUTO-D004](../areas/AUTO.md#auto-d004) Whether a write needs an active human; [AUTO-R016](../areas/AUTO.md#auto-r016) The current spec

### <a id="auto-r016"></a>AUTO-R016 The current spec

> IF a write names a spec other than the current spec, THEN spottor SHALL refuse it where the configuration says so.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Cites:** [AUTO-D005](../areas/AUTO.md#auto-d005) Which spec active time belongs to
- **Terms:** `current spec`, `spec`, `spottor`
- **Implemented in:** `src/auto/mod.rs::<TxState>::open` (before:autonomous), `src/auto/mod.rs::<TxState>::committed` (before:autonomous), `src/auto/activity.rs::switch_to` (before:autonomous), `src/auto/activity.rs::current_spec` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_write_to_another_spec_is_refused_where_configured` (before:autonomous), test: `tests/auto_cli.rs::a_write_to_another_spec_switches_to_it_by_default` (before:autonomous)

**Summary.**

Active time belongs to one spec at a time, so a write to another spec switches the current spec, or is refused where the configuration says so.

**Overview.**

The **current spec** is named in `.git/spottor/current-spec`, local to each clone. `[activity] other_spec` is `switch` (the default) or `refuse`. On a switch, the human's open period in the old spec ends with `by: switch` and one opens in the spec written to.

- **Refers to:** [AUTO-D005](../areas/AUTO.md#auto-d005) Which spec active time belongs to; [AUTO-R017](../areas/AUTO.md#auto-r017) Active time

### <a id="auto-r017"></a>AUTO-R017 Active time

> spottor SHALL total the active time of each spec from the activity log.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-30
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-031](../needs.md#need-031) Time is measured, not estimated
- **Terms:** `activity log`, `spec`, `spottor`
- **Implemented in:** `src/auto/activity.rs::active_time` (before:autonomous), `src/cli/commands/stats.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/auto.rs::active_time_is_totalled_per_human` (before:autonomous), test: `tests/auto_cli.rs::the_reports_list_on_behalf_decisions_and_active_time` (before:autonomous)

**Summary.**

Time is measured, not estimated (NEED-031), so spottor adds up the periods of the activity log into active time.

**Overview.**

`spottor stats active` totals the periods of the spec's own log, per human; an open period counts up to the report, or to its timeout if sooner.

The statement says "of each spec", while the code and its test give each human's time within one spec; an open question of the review pass.

- **Refers to:** [AUTO-D005](../areas/AUTO.md#auto-d005) Which spec active time belongs to; [NEED-031](../needs.md#need-031) Time is measured, not estimated

### <a id="auto-r018"></a>AUTO-R018 Check-ins are recorded

> spottor SHALL record each check-in in the activity log.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [AUTO-D020](../areas/AUTO.md#auto-d020) How check-ins are kept
- **Terms:** `activity log`, `check-in`, `spottor`
- **Implemented in:** `src/auto/activity.rs::checkin` (before:autonomous), `src/cli/commands/checkin.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_checkin_is_recorded_in_the_log` (before:autonomous)

**Summary.**

A check-in leaves a trail, so its time and author go into the activity log, and later reminders count from it (F5).

**Overview.**

`spottor checkin` adds a line to `activity.log` with the author, the time, and how many writes above `recommend` the spec held then. The reminder of AUTO-R019 counts from that number.

**Detail.**

```json
{"checkin": {"author": {"person": {"name": "nikessel"}},
             "at": "2026-11-26T10:00:00Z", "above_recommend": 412}}
```

- **Refers to:** [AUTO-D020](../areas/AUTO.md#auto-d020) How check-ins are kept; [AUTO-R019](../areas/AUTO.md#auto-r019) A reminder to check in; [NEED-005](../needs.md#need-005) The human keeps knowing what was built

### <a id="auto-r019"></a>AUTO-R019 A reminder to check in

> WHEN the writes above recommend since the last check-in pass the number that the configuration sets, spottor SHALL remind the author.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [AUTO-D020](../areas/AUTO.md#auto-d020) How check-ins are kept
- **Terms:** `author`, `check-in`, `spottor`
- **Implemented in:** `src/auto/mod.rs::<TxState>::checked` (before:autonomous), `src/auto/activity.rs::since_checkin` (before:autonomous), `src/auto/config.rs::ActivitySection` (before:autonomous)
- **Enforced in:** test: `tests/auto_cli.rs::a_reminder_comes_after_the_configured_writes_above_recommend` (before:autonomous)

**Summary.**

More autonomy calls for more check-ins (F5), so after a set number of writes above recommend, spottor reminds the author to check in.

**Overview.**

`[activity] checkin_after` sets the number; unset, there is no reminder. This repository sets 20. After each write, spottor counts the writes at `autonomous` in the whole spec since the last check-in, writes of context left out, and prints a note, not a warning, so a strict gate never blocks on it.

**Detail.**

Only `autonomous` is above `recommend`; an `unknown` mode does not count. The count is the spec's total of such writes less the total stored with the last check-in, so a spec with no check-in counts every such write it holds, and the note appears on every write until someone checks in.

- **Refers to:** [AUTO-D020](../areas/AUTO.md#auto-d020) How check-ins are kept; [AUTO-R018](../areas/AUTO.md#auto-r018) Check-ins are recorded; [NEED-005](../needs.md#need-005) The human keeps knowing what was built

### <a id="auto-r020"></a>AUTO-R020 The mode of each piece of code

> spottor SHALL record the code mode of each anchored piece of code once, however many requirements anchor it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded
- **Terms:** `anchor`, `code`, `mode`, `spottor`
- **Implemented in:** `src/auto/code_mode.rs::record_code` (before:autonomous), `src/model/kinds.rs::CodeRecord` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::code_that_two_requirements_anchor_has_one_record` (before:autonomous)

**Summary.**

Code that several requirements anchor still has one mode, so the mode is recorded once per piece of code, on its record (AUTO-D015).

**Overview.**

A **code record** is an entry of `code.json`, keyed by selector, holding the hash and the mode of one anchored piece of code. Requirements name records by selector. It replaces the code mode per requirement of AUTO-R011. Where the records are kept is ANCHOR-D010.

**Detail.**

```json
{"src/cli/commands/check.rs::run": {"hash": "…", "mode": "autonomous"}}
```

A record named by no requirement is an error (C012), and so is a requirement that names code with no record (C011). A record named only by retired requirements stays.

- **Refers to:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named; [AUTO-R011](../areas/AUTO.md#auto-r011) The code mode (retired); [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote

### <a id="auto-r021"></a>AUTO-R021 Linking keeps the code mode

> WHEN an anchor names code that already has a record, spottor SHALL keep the mode of that record unless the write declares another.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded
- **Terms:** `anchor`, `code`, `mode`, `spottor`
- **Implemented in:** `src/auto/code_mode.rs::record_code` (before:autonomous)
- **Enforced in:** test: `tests/anchor.rs::linking_code_that_has_a_record_keeps_its_mode` (before:autonomous)

**Summary.**

Anchoring existing code to a further requirement says nothing about how it was written, so the code keeps its recorded mode unless the write says otherwise.

**Overview.**

When `spottor anchor` names code that already has a record, the record keeps its mode and hash; a `--code-mode` that differs replaces the mode. Code with no record takes the declared mode, else the mode of the write, else the setup's default.

**Record.**

From a bug met on 2026-11-26 (commit ea89c8c): anchoring code without a code mode overwrote the mode it had. The fix's test became this requirement's enforcer. Which records the bug changed was not checked.

- **Refers to:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [CLI-R018](../areas/CLI.md#cli-r018) Existing content can be anchored

### <a id="auto-r022"></a>AUTO-R022 The code mode under every ceiling

> IF the code mode of a piece of code is above the ceiling of a requirement that anchors it, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded
- **Terms:** `anchor`, `ceiling`, `code`, `mode`, `spottor`
- **Implemented in:** `src/auto/code_mode.rs::hold_to_ceilings` (before:autonomous)
- **Enforced in:** test: `tests/auto.rs::the_code_mode_is_recorded_and_held_to_the_ceiling` (before:autonomous)

**Summary.**

The ceiling holds for code as for text, so code is never left at a mode above the ceiling of a requirement that names it.

**Overview.**

After `spottor anchor` changes the code records, each record it named is checked against the ceiling of every live requirement that names it; one above any of them refuses the whole write. The refusal points to `--code-mode` to declare a lower mode.

It is checked at the anchoring write only: a ceiling lowered later is not checked against code records.

- **Refers to:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [AUTO-R006](../areas/AUTO.md#auto-r006) The strictest ceiling; [NEED-002](../needs.md#need-002) The human decides how far the agent goes

### <a id="auto-r024"></a>AUTO-R024 The default mode of context

> spottor SHALL take the default mode of a write of context from the entry for context in the setup.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context
- **Terms:** `context`, `mode`, `setup`, `spottor`
- **Implemented in:** `src/model/setup.rs::<AutonomySetup>::resolve_context` (before:autonomous), `src/auto/ceiling.rs::limits` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::a_write_of_context_takes_its_mode_from_the_setup_entry_for_context` (before:autonomous)

**Summary.**

Context explains an item rather than deciding it, so a write of context takes its default mode from the setup's entry for context, not from the item's kind.

**Overview.**

The default is the area's entry for context, else the spec's, else `autonomous`. The kind's setup and the risk binding do not reach it. Every default is `autonomous` (AUTO-R029), so the entry for context matters for its ceiling (AUTO-R025).

**Detail.**

```json
"autonomy": {"default": "autonomous", "ceiling": "autonomous",
             "context": {"default": "autonomous", "ceiling": "recommend"}}
```

`spottor context` and `spottor options` are writes of context.

- **Refers to:** [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context; [AUTO-R025](../areas/AUTO.md#auto-r025) The ceiling of context; [NEED-002](../needs.md#need-002) The human decides how far the agent goes; [AUTO-R029](../areas/AUTO.md#auto-r029) The default mode is autonomous

### <a id="auto-r025"></a>AUTO-R025 The ceiling of context

> IF a write of context records a mode above the ceiling for context, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context
- **Terms:** `ceiling`, `context`, `mode`, `spottor`
- **Implemented in:** `src/model/setup.rs::<AutonomySetup>::resolve_context` (before:autonomous), `src/auto/ceiling.rs::limits` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::a_write_of_context_above_its_ceiling_is_refused` (before:autonomous)

**Summary.**

A project can still keep the agent from writing context alone, so a write of context above the ceiling for context is refused.

**Overview.**

The ceiling is the stricter of the spec's and the area's entries for context, `autonomous` when neither sets one. The item's kind and its risk do not lower it.

- **Refers to:** [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context; [AUTO-R024](../areas/AUTO.md#auto-r024) The default mode of context

### <a id="auto-r026"></a>AUTO-R026 A write of context is its own act

> spottor SHALL record a write of context with an act of its own.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/model/history.rs::WriteAct` (before:autonomous)
- **Enforced in:** construction: `src/model/history.rs::WriteAct` (before:autonomous)

**Summary.**

A write of context changes nothing the item says, so it gets an act of its own, `context`, and is not counted as a change to the item.

**Overview.**

The act `context` sets these writes apart: a study of cost need not count them as amendments, and the check-in count leaves them out.

Its enforcer is construction: `context` is a value of the act type, so the act can be recorded. That shows it exists, not that the context command uses it; a test of the command does, but it is not anchored here.

- **Refers to:** [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context; [AUTO-R019](../areas/AUTO.md#auto-r019) A reminder to check in; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote

### <a id="auto-r027"></a>AUTO-R027 A write of unknown mode under a ceiling

> IF an item or a piece of code is written at an unknown mode under a ceiling below autonomous, THEN spottor SHALL report it.

- **Status:** active since 2026-11-30
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D022](../areas/AUTO.md#auto-d022) Where a write of unknown mode stands against a ceiling
- **Terms:** `ceiling`, `code`, `mode`, `spottor`
- **Implemented in:** `src/auto/checks.rs::unknown_under_ceiling` (before:autonomous)
- **Enforced in:** test: `tests/auto.rs::code_of_unknown_mode_under_a_lower_ceiling_is_reported_on_its_requirement` (before:autonomous), test: `tests/auto_cli.rs::a_write_of_unknown_mode_under_a_lower_ceiling_is_a_warning_the_levels_can_refuse` (before:autonomous)

**Summary.**

Under a ceiling below `autonomous`, a write whose mode nobody knows is shown to a human, rather than refused outright or let through unseen (AUTO-D022).

**Overview.**

`check` reports A004 `unknown-mode-under-ceiling`, a warning by default, for a live item whose last content write is at an unknown mode with no review at a known mode after it, and for a live requirement naming code whose record has an unknown mode. Set to "deny" in `[lints]`, it is an error, and a write that adds it is refused (CLI-R001).

- **Refers to:** [AUTO-D022](../areas/AUTO.md#auto-d022) Where a write of unknown mode stands against a ceiling; [AUTO-R005](../areas/AUTO.md#auto-r005) The ceiling refuses; [CLI-R001](../areas/CLI.md#cli-r001) A write that adds an error; [CLI-R003](../areas/CLI.md#cli-r003) Levels from the configuration

### <a id="auto-r028"></a>AUTO-R028 Only a possible mode

> IF a mode names an outcome that does not follow from its order and rung, THEN spottor SHALL refuse it.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records
- **Terms:** `mode`, `rung`, `spottor`
- **Implemented in:** `src/model/history.rs::Mode` (autonomous), `src/model/history.rs::<Mode as FromStr>::from_str` (autonomous)
- **Enforced in:** test: `src/model/history.rs::tests::only_the_states_that_can_happen_parse` (autonomous), test: `src/model/history.rs::tests::every_answer_parses_from_its_own_text_with_and_without_discussion` (autonomous), test: `tests/auto_cli.rs::a_mode_names_what_the_human_saw_and_answered_and_nothing_else` (autonomous)

**Summary.**

A mode says what the human saw and how they answered, so a value that could not have happened, such as `options:agent_first:kept`, is not recorded (AUTO-D023).

**Overview.**

Each order has its own outcomes: `options:agent_first` is `picked` or `own`, `options:human_first` is `kept` or `switched`, `recommend:agent_first` is `took`, `other` or `own`, and `recommend:human_first` is `kept`, `took` or `other`. `+discussed` goes on any of them, on `delegated` and on `facts_only`, never on `autonomous`. Any other value is refused on `--mode`, and a file that holds one does not load (S001).

- **Refers to:** [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records; [AUTO-R001](../areas/AUTO.md#auto-r001) The mode of each write

### <a id="auto-r029"></a>AUTO-R029 The default mode is autonomous

> IF a setup names a default mode other than autonomous, THEN spottor SHALL refuse it.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes
- **Cites:** [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records
- **Terms:** `mode`, `setup`, `spottor`
- **Implemented in:** `src/model/setup.rs::DefaultMode` (autonomous)
- **Enforced in:** test: `src/model/setup.rs::tests::a_default_mode_can_only_be_autonomous` (autonomous)

**Summary.**

A write a human answered names what they saw and answered, which no setup can know ahead, so the only default is `autonomous` (AUTO-D023).

**Overview.**

`init --default-mode` takes only `autonomous`, and a `default` of another value in the setup of the spec, an area, a kind or context makes the file not load. Under a ceiling below `autonomous`, a write that names no mode is refused (AUTO-R005), so it names its own.

- **Refers to:** [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records; [AUTO-R004](../areas/AUTO.md#auto-r004) The default mode; [AUTO-R005](../areas/AUTO.md#auto-r005) The ceiling refuses; [AUTO-R007](../areas/AUTO.md#auto-r007) The setup comes first

### <a id="auto-r030"></a>AUTO-R030 An old mode is not written again

> IF a write names the mode of an old record, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Cites:** [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records
- **Terms:** `mode`, `spottor`
- **Implemented in:** `src/write/mod.rs::record` (autonomous), `src/model/history.rs::new_mode` (autonomous)
- **Enforced in:** test: `tests/transaction.rs::a_write_naming_the_mode_of_an_old_record_is_refused` (autonomous)

**Summary.**

Records from before modes held an outcome keep their old value as `before:OLD`; a new write says what the human saw and answered, so names no old value (AUTO-D023).

**Overview.**

`--mode before:...` is refused on the command line, and a write whose mode is `before:OLD` is refused before anything is written. The old values are `facts_only`, `options:ORDER`, `recommend:ORDER` and `autonomous`, with `+delegated` where the author recorded the choice as delegated.

- **Refers to:** [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records; [AUTO-R001](../areas/AUTO.md#auto-r001) The mode of each write

## Decisions

### <a id="auto-d001"></a>AUTO-D001 How spottor learns when the human is active

> The human toggles whether the human is active, and the tool logs each period.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `period`, `tool`

**Summary.**

How spottor learns when the human is working, so that time is measured rather than estimated (NEED-031). Active time feeds the comparison of modes by their later cost, and any check that a write claiming a human took part really had one.

**Overview.**

An **activity log** (a file of the spec) records **periods**: spans of time in which a human was active. Something has to open and close them.

Most of the human's work leaves no trace. Reading an answer, thinking it over and dictating a reply all happen before any message is sent, and the human often works in several sessions at once. The research on time (EV-005) found that nothing in reach records what the human is looking at.

It touches:
- the totals of active time (AUTO-R017) and any report of cost by mode (AUTO-D021);
- whether a write that needs a human waits for an active one (AUTO-D004);
- what ends a period nobody ends (AUTO-D002).

**Detail.**

**The data at hand** (EV-005, three days of this project):
- Gaps between the end of an agent turn and the next prompt had a median of 11.7 minutes, spread from 10 to 56 minutes with no break between thinking and being away.
- Depending on the threshold that joins gaps, the same days came out at about 1 to 11 hours.
- In 11 of 51 gaps the human was writing to another container.

**Comparable tools.**
- WakaTime joins editor events with a 15-minute timeout; reading without moving the cursor may send nothing.
- ActivityWatch and RescueTime watch the keyboard, mouse or focused window, and mark the user away after a few minutes.
- Toggl is a timer the user starts and stops.
- git-hours infers sessions from the gaps between commits.

**Hard cases.**
- The human reads a long brief for twenty minutes, then dictates for ten. Only the prompt shows in a transcript.
- The human forgets. A hand-kept record loses time or invents it until the next action.
- Two sessions in parallel: inferring from each session's gaps can count one hour twice.

**Record.**

nikessel raised F46 on 2026-11-25, after asking how long the spec would take: time should be computed from what is logged, judged by neither the human nor the agent, with some measure of focus, since the human runs several sessions at once. The research on time (EV-005) was gathered the same day for session 2. Draft SG-ACTV-01 lists the item. EV-005 marks some of its tool descriptions as unverified, taken from search summaries.

- **Refers to:** [NEED-031](../needs.md#need-031) Time is measured, not estimated; [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn; [AUTO-D002](../areas/AUTO.md#auto-d002) What ends a period the human forgot to end; [AUTO-D004](../areas/AUTO.md#auto-d004) Whether a write needs an active human; [AUTO-D021](../areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode
- **Quotes** [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn: "Nothing records keyboard or mouse input, which window has focus, or whether a prompt was dictated."

**Question.** How does spottor learn when the human is active?

- **Option** `infer`: Take activity from what the human sends: prompts to the agent, commits, or the agent's transcripts, joined by a threshold.
  - **Gains:** Nothing to remember or press; past sessions can be measured too, including those before spottor; the human's habits stay as they are.
  - **Costs:** A message marks the end of the work, not its start, so reading and thinking before it leave no trace, and the threshold moves a day between 1 and 11 hours. It ties spottor to one agent's transcript format.
  - **Shape** (summary):

    ```text
    active = union of gaps between prompts shorter than T   (T fixed, e.g. 15 min)
    ```

- **Option** `input`: A program on the human's machine marks them active while the keyboard, the mouse or the focused window shows use, as ActivityWatch does.
  - **Gains:** Nothing to remember or press; scrolling and moving the mouse while reading count; periods open and close by themselves.
  - **Costs:** It needs a program outside spottor on every machine the human uses; reading without touching anything still looks idle; it records the human's screen, which is private.
  - **Shape** (summary):

    ```text
    no input for 3 min   ->   the period ends at the last input
    ```

- **Option** `telemetry`: Read activity from the agent's own telemetry, such as the records Claude Code keeps of each session.
  - **Gains:** Nothing to remember or install beyond the agent; every session already says when it ran, past ones included.
  - **Costs:** It measures when the agent ran, not when the human worked; it ties spottor to one agent and its format; sessions in parallel overlap.
- **Option** `toggle`: The human toggles activity on and off with a command bound to a key, and spottor logs each period.
  - **Gains:** It records what the human says they did, reading and thinking included, and needs no agent and no transcript format. Each period is one line a person can read and fix.
  - **Costs:** It counts only when the human remembers: a forgotten toggle on loses time, a forgotten toggle off counts hours never worked. It asks for a habit, and only the human can keep it.
  - **Shape** (summary):

    ```text
    spottor active on     # bound to a key; `off` ends the period
    ```

  - **Shape** (detail):

    ```json
    {"period": {"human": "nikessel", "start": "2026-11-25T19:30:00Z",
                "state": {"ended": {"at": "2026-11-25T20:10:00Z", "by": "toggle"}}}}
    ```


- **Chosen:** `toggle`. Because: Reading leaves no trace that a tool can see, so only the human can say when the human is at work.
- **Rejected:** `infer`. Because: A message is not a sign of activity: the human reads and works for a long time before writing one.
- **Rejected:** `input`. Because: It needs a tool outside spottor wherever the human works, and reading that touches nothing still goes unseen.
- **Rejected:** `telemetry`. Because: It says when the agent was at work, not when the human was.

### <a id="auto-d002"></a>AUTO-D002 What ends a period the human forgot to end

> A period ends after a timeout that the configuration sets, thirty minutes by default, and records how it ended.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `period`, `timeout`

**Summary.**

What happens to a **period** (a span in which a human is marked active) that the human forgets to end. Left alone, one forgotten toggle can add a night that never happened to every total of active time.

**Overview.**

Periods are opened and closed by the human (AUTO-D001), and people forget. A period left open counts as active time, so one forgotten night outweighs a week of honest periods. It also keeps the human counted as active for any check that a write needing a human had one (AUTO-D004).

Any rule here trades lost time against invented time:
- end a period too early, and a long stretch of reading is cut short;
- end it too late or never, and absence counts as work.

It touches the totals of active time (AUTO-R017), any report of cost by mode (AUTO-D021) and the `[activity]` section of the configuration.

**Detail.**

**What the data says** (EV-005): gaps between prompts had quartiles of 4.8 and 30.1 minutes and a 90th percentile of 49.7. There is no clean threshold, since thinking and being away overlap between 10 and 56 minutes.

**Comparable tools.** WakaTime counts a gap shorter than its timeout (15 minutes by default) in full and a longer one as nothing. RescueTime stops logging after 5 minutes without input. Toggl can detect idle time and asks whether to keep it.

**Hard cases.**
- The human toggles on, reads for 40 minutes without touching anything, and toggles off. A rule that ends periods by itself must not cut this short, or must let the human extend it.
- The human toggles on at 18:00 and leaves for the night. With no rule, the period runs until the next toggle, perhaps the next morning.
- A period ended by a rule is less certain than one the human ended. The cost study (F45) may want to weigh the two differently, which it can only do if the log says how each ended.

**Record.**

F46 (2026-11-25) called tracking best effort: people forget, and then get a worse estimate. Session 2, batch 11, question 4 (2026-11-25) asked what to do with a period left open, with three options: cut it at a set limit and mark it as cut; flag it for the human to correct, with the transcripts as a guide; or nothing, leaving the human to fix it by hand. Draft SG-ACTV-02.

- **Refers to:** [AUTO-D001](../areas/AUTO.md#auto-d001) How spottor learns when the human is active; [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn; [AUTO-R013](../areas/AUTO.md#auto-r013) A timeout ends a period; [AUTO-R017](../areas/AUTO.md#auto-r017) Active time; [AUTO-D021](../areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode
- **Quotes** [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn: "Between 10 and 56 min the gaps are spread out, with no natural break that separates "thinking" from "away"."

**Question.** What ends a period that the human forgot to toggle off?

- **Option** `flag`: A period open past a set time is reported for the human to correct, with the agent's transcripts as a guide to when the work stopped.
  - **Gains:** The human sets the true end, so no rule cuts or invents time; the transcripts help where memory fails.
  - **Costs:** Each forgotten period counts in full until the human corrects it; it ties the correction to one agent's transcripts; more for the human to do.
- **Option** `limit`: A period longer than a set limit is cut at the limit and marked as cut.
  - **Gains:** A forgotten period costs at most the limit; a silent stretch shorter than the limit is never cut; the mark tells cut periods apart.
  - **Costs:** The limit has to fit a long working session, so a forgotten period still adds hours; the end it gives is the limit, not the last sign of work.
  - **Shape** (summary):

    ```toml
    [activity]
    limit = "4h"
    ```

- **Option** `none`: No rule: a period lasts until the human toggles it off, and a forgotten one is fixed by hand in the log.
  - **Gains:** The log holds only what the human did, with no number to tune; a long stretch of silent reading is never cut short.
  - **Costs:** A forgotten period counts every hour until someone notices and edits the log; until then, the human counts as active for every write.
- **Option** `timeout`: A period ends by itself after a set time with no toggle, and records that it ended that way. The time is set in the configuration, or turned off.
  - **Gains:** A forgotten period costs at most the timeout; the log tells periods the human ended from those the clock ended; toggling on again extends a long stretch.
  - **Costs:** A silent stretch longer than the timeout is cut unless the human toggles again, so some real time is lost; one number has to be picked and tuned.
  - **Shape** (summary):

    ```toml
    [activity]
    timeout = "30m"   # or "2h", or "off"
    ```

  - **Shape** (detail):

    ```json
    {"period": {"human": "nikessel", "start": "2026-11-25T18:00:00Z",
                "state": {"ended": {"at": "2026-11-25T18:30:00Z", "by": "timeout"}}}}
    ```


- **Chosen:** `timeout`. Because: People forget to toggle off, and a timeout bounds what one forgotten period can add.
- **Rejected:** `flag`. Because: A reported period counts in full until the human fixes it, which depends on memory again.
- **Rejected:** `limit`. Because: A limit long enough for a real session still adds a long time for each forgotten toggle.
- **Rejected:** `none`. Because: A forgotten period would then run for days and count as active time.

### <a id="auto-d003"></a>AUTO-D003 How the activity log is kept in git

> The activity log is one file in the spec, one line for each period, merged by union.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `activity log`, `period`, `spec`

**Summary.**

How the **activity log**, the record of the periods in which a human was active, is stored in git. It changes often and on several branches and containers at once, so its layout decides how the repository grows and whether merges conflict.

**Overview.**

The log belongs to the spec and lives in its git history (F46). Each toggle adds or changes a line, and work goes on in several branches and containers on one spec, so the log is changed in parallel and merged.

Two costs pull apart:
- **growth:** git stores each version of a changed file whole until it packs them;
- **merges:** two branches that both append to one file conflict, unless git is told to keep both sides.

It touches the report of overlapping periods (AUTO-R014), the timeout (AUTO-D002), which ends a period after the fact, and `init`, which prepares the repository.

**Detail.**

**Facts on git** (batch 11):
- A test appended one line per commit for 1000 commits: 68 KB of file, 12.2 MiB of loose objects, 282 KiB once `git gc` packed them as deltas. The hashing and compressing of the whole file stays a cost on every commit.
- A directory behaves the same way: each added file writes a tree listing every entry, so a flat directory of many small files grows too. Nesting by date keeps trees small.
- The `merge=union` attribute keeps the lines of both sides when two branches append to one file.
- A ref of its own, or git notes, sit outside the branch, and are not pushed or fetched unless configured.

**Hard cases.**
- A period is opened on one branch and ended on another. After the merge, the log may hold two versions of one period, and the reader has to keep one.
- Two containers record periods for the same human at the same hour; after the merge they overlap.
- Privacy: data committed to git is shared with every clone and stays in history (EV-005).

**Record.**

F46 (2026-11-25) asked for the log to be in git, but designed so that it does not grow as one file appended to on every commit. The growth figures came from a test the agent ran that day. Session 2, batch 11, question 1 (2026-11-25) asked where the log lives, with four layouts: a file per period under directories nested by date; a file per day, or per person and day, merged by union; a ref of its own outside the branch; or kept out of git and committed in batches. Draft SG-ACTV-03.

- **Refers to:** [AUTO-D002](../areas/AUTO.md#auto-d002) What ends a period the human forgot to end; [AUTO-R014](../areas/AUTO.md#auto-r014) Overlapping periods; [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn
- **Quotes** [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn: "Data committed to git is shared with everyone who clones the repo, and history keeps it after deletion."

**Question.** How should the activity log be kept in git?

- **Option** `later`: The log stays out of git until a set point, then is committed in batches, such as one file per week.
  - **Gains:** Few commits and files, each written once; work on the spec never waits on the log.
  - **Costs:** Until it is committed the log is in one clone only, which other clones cannot read; a lost container loses it; someone has to commit each batch.
- **Option** `one-file`: One file, `activity.log`, one JSON line per period, merged by union.
  - **Gains:** One place to read and to fix by hand; `merge=union` lets branches append without conflict; nothing to nest, clean up or configure.
  - **Costs:** Each change stores the whole file again until git packs it, which is the growth F46 asked to avoid; a period ended on another branch leaves two versions of its line to reconcile.
  - **Shape** (summary):

    ```text
    docs/spec/x/activity.log      .gitattributes: activity.log merge=union
    ```

- **Option** `per-day`: A file for each day, or each person and day, appended within the day and merged by union.
  - **Gains:** A commit rewrites at most one day's lines, so the cost per commit stays small however long the project runs; old days never change.
  - **Costs:** Many small files under nested directories to walk and merge; a period across midnight spans two files; the nesting has to be decided and kept.
  - **Shape** (summary):

    ```text
    docs/spec/x/activity/2026/11/25.log
    ```

- **Option** `per-period`: A small file for each period, under directories nested by date.
  - **Gains:** No file is rewritten by a new period, so a commit stores only the new file, and branches never conflict.
  - **Costs:** Many small files; each new file writes new trees up the nesting; ending a period rewrites its file; the nesting has to be decided and kept.
  - **Shape** (summary):

    ```text
    docs/spec/x/activity/2026/11/25/1930-nikessel.json
    ```

- **Option** `ref`: The log lives on a ref of its own, outside the branch, with its own commits.
  - **Gains:** Never in a diff of the spec, and the history of the branch does not grow with it.
  - **Costs:** Not pushed or fetched unless configured, so a fresh clone easily lacks it; periods no longer travel with the branch they were spent on.
  - **Shape** (summary):

    ```text
    refs/spottor/activity   (pushed only when configured)
    ```


- **Chosen:** `one-file`. Because: It is the simplest layout, and another can follow when it proves a problem.
- **Rejected:** `later`. Because: Until it is committed, the activity log is in one repository only, where no other can read it.
- **Rejected:** `per-day`. Because: More files, with no problem yet to solve.
- **Rejected:** `per-period`. Because: It adds many small files to read, for a few periods a day.
- **Rejected:** `ref`. Because: A ref is not pushed or fetched by default, so the activity log would be missing where the repository is fetched.

### <a id="auto-d004"></a>AUTO-D004 Whether a write needs an active human

> While tracking is enforced and no human is active, a write at a mode other than autonomous is refused or given a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `mode`

**Summary.**

Whether spottor holds back a write whose **mode** (how much the agent decided) says a human took part, while the activity log shows no human active. It decides whether a mode below `autonomous` can be checked against anything at all.

**Overview.**

Every mode below `autonomous` says the human took part: they gave the facts, chose among options, or accepted the agent's pick. spottor cannot see the human, but it can read the **activity log**: the periods in which a human toggled themselves active (AUTO-D001).

So the log offers one check. A write at `facts_only`, `options` or `recommend` while no period is open claims a human who, by the log, was not there.

The catch: the log is kept by hand and is best effort (F46). A human who forgets to toggle would have their own work held back.

It touches the write path of every command, the timeout that ends periods (AUTO-D002), and which spec's log a write reads (AUTO-D005).

**Detail.**

**Scenarios.**
- nikessel dictates answers to a batch at `options`, having forgotten to toggle on. A refusal stops the agent mid-batch until nikessel toggles; a warning lets it through and leaves a mark.
- An agent working alone at night writes at `options` by mistake. A check catches the wrong mode at once.
- An agent works at `autonomous` while the human sleeps. No rule here should touch it.

**What could be checked.** Batch 11 weighed writes only, writes plus reviews (which record that a human looked), and every command. A human's read cannot be told from the agent's own, so any check falls on writes.

**Strength of the check.** It shows that a period was open, not that the human took part in this write. An agent that toggles for the human defeats it, so a toggle by an agent would have to be refused for the check to mean anything.

**Record.**

F46 (2026-11-25) asked that tracking be configurable, off or on, and called it best effort. Session 2, batch 11, question 5 (2026-11-25) asked what a check would cover if one were on: writes of items and links; those and reviews; or everything but the toggle. The follow-up the same day narrowed it to writes, since a human's read cannot be told from the agent's, and the agent has to be able to work while the human is away. Draft SG-ACTV-04.

- **Refers to:** [AUTO-D001](../areas/AUTO.md#auto-d001) How spottor learns when the human is active; [AUTO-D005](../areas/AUTO.md#auto-d005) Which spec active time belongs to; [AUTO-R015](../areas/AUTO.md#auto-r015) Writes need the human; [NEED-031](../needs.md#need-031) Time is measured, not estimated

**Question.** Should spottor hold back a write that claims a human took part while no human is active?

- **Option** `enforce`: A setting: while no human is active, a write at a mode other than `autonomous` is refused, let through with a warning, or not checked.
  - **Gains:** A mode below `autonomous` then rests on a recorded period, not on memory, and each project picks how hard the check is.
  - **Costs:** Under `refuse`, a forgotten toggle stops the human's own work; the check proves a period was open, not that the human took part; one more setting to explain.
  - **Shape** (summary):

    ```toml
    [activity]
    enforce = "off"   # or "warn", or "refuse"
    ```

- **Option** `never`: spottor never reads the log on a write; the mode a write records is taken as given.
  - **Gains:** No setting, and nothing blocks work when someone forgets to toggle; the log stays a measure of time only.
  - **Costs:** A write can claim a human took part with nothing to back it, and a wrong mode is caught only on review, if at all.

- **Chosen:** `enforce`. Because: A write that claims a human took part then shows that one did.
- **Rejected:** `never`. Because: The record would then rest on memory alone.

### <a id="auto-d005"></a>AUTO-D005 Which spec active time belongs to

> A file in the git directory names the current spec, and a write to another spec is refused or switches it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `current spec`, `git`, `spec`

**Summary.**

How spottor knows which spec a human's active time belongs to when one repository holds several specs. Without an answer, the logs of two specs could claim the same hour, and totals of time per spec would count it twice.

**Overview.**

A **period** (a span in which a human is marked active, AUTO-D001) is kept in the activity log of a spec. One repository may hold several specs, and the human toggles activity for themselves, not for a spec. So something has to say which spec a toggle, and the time after it, belongs to.

It also decides which log a write reads when it checks for an active human (AUTO-D004): that of the spec written to, or that of the spec the human is working on.

It touches the totals of active time (AUTO-R017), the report of overlapping periods (AUTO-R014), and how a run finds its spec.

**Detail.**

**Scenarios.**
- A repository holds `docs/spec/app` and `docs/spec/lib`. nikessel toggles on and works on `app`; the agent then writes one item to `lib` to fix a term. Does the period move, split, or stay with `app`?
- Two containers on one repository, one on each spec. Each has its own git directory, so anything kept there is per container.
- The human toggles on at the root of the repository, where a run covers every spec below it.

**Where a marker could live.** In the spec (shared by every clone, and merged), in the git directory (local to one clone, never committed), or nowhere, with time split afterwards from what was written.

**Already settled.** Active is one state for the human, not one per area or spec, and a period says nothing about what it was spent on; that is read from git history afterwards (batch 11).

**Record.**

Session 2, batch 11, question 2 (2026-11-25) asked whether active is one state or one per spec; nikessel answered one state for the human. In the follow-up that day, nikessel added that one repository may hold several specs, which raised the question of tying time to one of them. Draft SG-ACTV-05.

- **Refers to:** [AUTO-D001](../areas/AUTO.md#auto-d001) How spottor learns when the human is active; [AUTO-D004](../areas/AUTO.md#auto-d004) Whether a write needs an active human; [AUTO-R016](../areas/AUTO.md#auto-r016) The current spec; [AUTO-R017](../areas/AUTO.md#auto-r017) Active time

**Question.** How does spottor know which spec the active time of a human belongs to?

- **Option** `file`: A file in the git directory names the spec being worked on; a write to another spec switches it, or is refused, by configuration.
  - **Gains:** Each period belongs to one spec, so time per spec adds up with no double counting, and the marker never enters a commit or a merge.
  - **Costs:** One more piece of local state to keep right; a write to another spec either moves the human's period or stops the agent; each clone has its own marker.
  - **Shape** (summary):

    ```text
    .git/spottor/current-spec   ->   docs/spec/app
    ```

  - **Shape** (detail):

    ```toml
    [activity]
    other_spec = "switch"   # or "refuse"
    ```

- **Option** `none`: No marker: a period belongs to the human alone, and time is split between specs afterwards from what was written during it.
  - **Gains:** No local state and no refusals; the human toggles once, whatever spec the agent touches.
  - **Costs:** Time spent reading one spec while the agent writes another lands on the wrong one, and the split is a guess made after the fact.

- **Chosen:** `file`. Because: Active time then belongs to one spec.
- **Rejected:** `none`. Because: Time could not be split between specs.

### <a id="auto-d006"></a>AUTO-D006 Where the rules of autonomy sit in the spec

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `mode`

**Summary.**

Where the rules on how far the agent goes sit in spottor's own spec: modes, ceilings, risk, the activity log and check-ins. It sets which areas cite which, and whether the subject can be read, or left aside, as one piece.

**Overview.**

spottor's spec is split into **areas**, each a subject with its own decisions, requirements and terms. MODEL holds the item model: what every item is made of. An area may cite only areas it depends on (MODEL-R005), and MODEL depends on none.

The subject in question:
- a **mode** on each write: how much the agent decided;
- a **ceiling**: the highest rung a write may take, from the setup and from risk;
- the **activity log** and **check-ins**, which record the human's time and attention.

Every write of every kind carries a mode (F47), so some of it has to be in MODEL. The question is how much.

**Detail.**

**Hard cases.**
- MODEL-R005 runs one way. An area that holds the ceilings may cite MODEL, but MODEL may not cite it back, so whatever stays in MODEL can only say that a write has a place for a mode and an author.
- A user with no agent has no use for modes, ceilings or check-ins. Kept together, the subject can be described, or skipped, as one piece.
- The activity log is about the human's time, not the agent's autonomy. It could stand alone, or sit with the modes because a check on writes ties them (AUTO-D004).

**What it changes.** Mostly where items live and which area each cites. Items can be moved between areas later (`spottor move`), so the lock-in is low.

**Record.**

Session 8, batch 1, question 6 (2026-11-25, draft SG-AREA-02) asked it, with three options: an area of its own; modes in MODEL with the log and check-ins in a small area of their own; or all of it in MODEL. The facts were F47 and MODEL-R005.

- **Refers to:** [MODEL-R005](../areas/MODEL.md#model-r005) Citations follow the area dependencies; [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [AUTO-D004](../areas/AUTO.md#auto-d004) Whether a write needs an active human

**Question.** Where in the spec do modes, ceilings, risk, the activity log and check-ins live?

- **Option** `area`: An area of its own for modes, ceilings, risk, the activity log and check-ins; MODEL holds only the place for a mode and an author on each write.
  - **Gains:** One subject with its own words (rung, ceiling, active) in one place; it cites MODEL and never the reverse; a project with no agent can leave it aside.
  - **Costs:** One more area, and a reader of the item model has to look in a second place to learn what a mode means.
  - **Shape** (summary):

    ```text
    AUTO: rungs, setup, ceilings, risk, activity log, check-ins   MODEL: a place for mode and author
    ```

- **Option** `model`: All of it in the item model, MODEL, beside the other parts of an item.
  - **Gains:** One area to read for everything an item holds, its mode included; what a mode is and where it is stored sit together.
  - **Costs:** MODEL grows by a whole subject, and every area that touches modes or ceilings cites MODEL for them, mixing autonomy into the core of the model.
  - **Shape** (summary):

    ```text
    MODEL: items, writes, modes, setup, ceilings, risk, activity log, check-ins
    ```

- **Option** `split`: Modes and ceilings in MODEL; the activity log and check-ins in a small area of their own.
  - **Gains:** What a write records sits with the item model that holds writes, and the human's time stands apart as a subject of its own.
  - **Costs:** Ceilings and risk land in MODEL, which grows; the rules on how far the agent goes are spread over two areas and cannot be left aside as one.
  - **Shape** (summary):

    ```text
    MODEL: modes, setup, ceilings, risk   ACTV: activity log, check-ins
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Automation is an area of its own, and the item model holds only the place for the mode and the author of each write.

- **Chosen:** `area`. Because: It is one subject with its own words, and a user with no agent can ignore it as a whole.
- **Rejected:** `model`. Because: Every area would cite the item model for it.
- **Rejected:** `split`. Because: It puts one subject in two areas, and the item model grows by the ceilings and risk.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d010"></a>AUTO-D010 What the autonomy setup holds

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `ceiling`, `kind`, `rung`, `setup`, `spec`

**Summary.**

What a spec's **setup** says about autonomy before any item is written: the rung the agent works at, the highest it may reach, or both. F1 found that nobody had asked this first, though it shapes how every session runs.

**Overview.**

A **rung** is a step on the ladder of modes, from `facts_only` to `autonomous` (AUTO-D007), and each write records one (AUTO-D017). The setup, part of `spec.json`, is where a spec says what the agent may do.

Two things could be set:
- a **default:** the rung the agent works at when a write names none;
- a **ceiling:** the highest rung a write may take; above it spottor refuses the write (F6).

They could be set at several scopes: the spec, an area, a kind of item. F8 asks that each can be raised or lowered as the project goes on.

It touches `init`, every write (AUTO-R004, AUTO-R005), and risk (AUTO-D012), which may lower a ceiling further.

**Detail.**

**Scenarios.**
- nikessel answers every decision but lets the agent write requirements alone: decisions at `options`, the rest at `autonomous`.
- An area proves critical and is tightened midway (F8). Items already written above the lowered ceiling need a look (AUTO-R008).
- An agent starts a spec without asking. In F1 it began at `options:human_first` because a brief said so, and nobody asked nikessel.

**Layering.** With several scopes, each value needs a rule for which layer wins: the nearest, or the strictest. For a ceiling, the strictest is the safe reading; for a default, the nearest is the natural one.

**Comparable tools.** toulmin 0.6.0 had ceilings per area, for spec and code, and a cap by risk; no spec-wide default, and nothing for kinds other than requirements.

**Record.**

F1 (2026-11-23) asked that the first thing settled on any spec be its autonomy: the global default, and the areas or kinds that differ. F6 (2026-11-24) asked that spottor refuse a write the setup does not allow. F8 asked that defaults and levels change over time. Session 8, batch 1, question 5 (2026-11-25, draft SG-AUTO-03) offered a ceiling per scope; a default and a ceiling per scope; or both, with kinds as scopes too. Risk as a scope was left to a later batch.

- **Refers to:** [NEED-002](../needs.md#need-002) The human decides how far the agent goes; [AUTO-D007](../areas/AUTO.md#auto-d007) Which rungs a mode is made of (retired); [AUTO-D012](../areas/AUTO.md#auto-d012) What risk changes; [AUTO-R004](../areas/AUTO.md#auto-r004) The default mode; [AUTO-R005](../areas/AUTO.md#auto-r005) The ceiling refuses; [AUTO-R007](../areas/AUTO.md#auto-r007) The setup comes first

**Question.** What does the setup of autonomy hold?

- **Option** `ceiling`: A ceiling per scope only: the highest rung a write may take, with each write naming its own mode.
  - **Gains:** One value per scope, and the one thing spottor can enforce; with nothing to fall back on, every write states its rung on purpose.
  - **Costs:** It says nothing about how the agent should work below the ceiling, so the agent guesses, or every command needs a mode typed in.
  - **Shape** (summary):

    ```json
    "autonomy": {"ceiling": "autonomous"}      // and --mode on every write
    ```

- **Option** `default-ceiling`: A default and a ceiling for the spec, which an area or a kind may change; a write that names no mode records the default, and the strictest ceiling holds.
  - **Gains:** The agent knows how to act without being told on each write, the setup reads as the human said it, and kinds and areas can differ.
  - **Costs:** Two values at up to four layers, with rules for which layer wins; a default can drift from what the human means without anyone noticing.
  - **Shape** (summary):

    ```json
    "autonomy": {"default": {"options": "human_first"}, "ceiling": "autonomous"}
    ```

  - **Shape** (detail):

    ```json
    "autonomy": {"default": {"options": "human_first"}, "ceiling": "autonomous",
                 "kinds": {"requirement": {"default": "autonomous"}}}
    // area.json may add its own default, ceiling and kinds
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The setup holds a default rung and a ceiling for the spec, which an area or a kind may change, and the strictest ceiling holds.

- **Chosen:** `default-ceiling`. Because: A default says how the agent acts, and a ceiling refuses what goes past it.
- **Rejected:** `ceiling`. Because: It does not say how the agent acts.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d011"></a>AUTO-D011 How a decision taken for a human is recorded

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `grade`

**Summary.**

How a decision that the agent took on a human's behalf says so, and how sure the agent was. The human reviews these later, least sure first, so the record has to make them easy to find and to sort.

**Overview.**

When a human delegates, the agent decides in their place, resting each choice on its own claim: "the human would have chosen this". F47 asked that this claim be graded, so the decisions the agent is least sure of fall out of the method and come first in a review.

A **grade** is the IPCC measure (MODEL-D030): a confidence, and a likelihood only at high confidence or above.

0.6.0 could hold the claim as an **assumption** item, which already carries a grade, and have the decision cite it. That was the interim rule while the spec was in 0.6.0 (F47).

It touches the list of decisions taken for a human (AUTO-R009), the grounds of a decision, and the review dates.

**Detail.**

**Scale.** In this spec, 67 of the 89 decisions written on 2026-11-25 were taken by the agent for nikessel (least-confident.md). Each needs whom it was for, a grade, and a sentence on why.

**Hard cases.**
- An assumption per decision has exactly one citer, its decision, and doubles the number of items to keep.
- An assumption can be cited by several decisions; a field cannot. A claim shared by many decisions ("nikessel prefers fewer settings") is written once as an assumption, or repeated in each field.
- When the human reviews, the claim is settled: the human decided. An assumption is then retired; a field is replaced or dropped.
- A grade is also a date: a medium-confidence claim is due for review by a set day.

**Record.**

F47 (2026-11-25, raised with batch 10) asked that every kind carry a mode, and that the agent's decisions for the human rest on a graded claim, so the least sure can be found and reviewed first. Until the automation topic was settled, each such decision in 0.6.0 cited an assumption. Draft SG-AUTO-04 (2026-11-25) put the question; session 8 had planned it for a later batch.

- **Refers to:** [MODEL-D030](../areas/MODEL.md#model-d030) Which measures a graded claim carries; [AUTO-R009](../areas/AUTO.md#auto-r009) The least sure choices first; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote

**Question.** How does a decision record that the agent took it for a human?

- **Option** `assumption`: An assumption item for each decision, "nikessel would choose X", graded, which the decision cites.
  - **Gains:** It uses a kind that already holds a graded claim, with its own review and history; one assumption can back several decisions.
  - **Costs:** One extra item per delegated decision, each with one citer; the least sure decisions are found through their assumptions.
  - **Shape** (summary):

    ```text
    AUTO-A001 "nikessel would choose X" (confidence medium)  <-  cited by AUTO-D0xx
    ```

- **Option** `field`: A graded field on the decision: whom it was taken for, a grade that the human agrees, and one sentence on why.
  - **Gains:** No extra item per decision; the list reads one field across all decisions; the grade sits where the review happens.
  - **Costs:** A claim shared by several decisions is repeated in each; a second place, beside assumptions, holds a graded claim; one more format field to keep.
  - **Shape** (summary):

    ```json
    "on_behalf": {"of": "nikessel", "grade": {"confidence": "medium", "review": {"date": "2027-01-25"}}, "why": "..."}
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A decision the agent takes for a human holds the human it was for, a grade that the human agrees, and a reason.

- **Chosen:** `field`. Because: An assumption for each decision would have one citer each, and the field is listed the same way.
- **Rejected:** `assumption`. Because: It doubles the items, each with one citer.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="auto-d012"></a>AUTO-D012 What risk changes

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `ceiling`, `criticality`, `spec`

**Summary.**

What risk does in spottor. A spec, an area and a requirement can each say how much a mistake there costs; the question is whether that limits how far the agent goes, how strict the checks are, or both.

**Overview.**

F6 says risk nests. A spec has a **criticality** set by its field (avionics against a browser's styling); an area's risk is relative to its spec, and a requirement's to its area. Even a low-risk part of an avionics spec weighs more than the riskiest part of a browser app.

A **ceiling** is the highest rung a write may take (AUTO-D010). Risk could lower it through a **binding**: a map from each level of risk to a ceiling. Risk could also make the checks stricter: errors where warnings would do, or more enforcers asked for.

It touches the ceilings (AUTO-R006), the review dates of what the agent wrote, and MODEL-D021, which sets this spec's own risk.

**Detail.**

**Scenarios.**
- An area holding the storage format is high risk. With a binding of high to `options`, the agent cannot write there above `options`.
- The same area risk in a spec of criticality `critical` (avionics) and one of `low` (a tool used by its author). Should it mean the same ceiling in both?
- A check finds a dangling link. Is it less wrong in a low-risk area?

**Comparable tools.** toulmin 0.6.0 had a risk binding on the spec that capped by risk; the stricter of it and the area's ceiling held. Its checks did not change with risk.

**What a spec's criticality could do:** nothing by itself (a recorded sentence on what a failure costs), shift every binding, or pick a stricter set of checks.

**Record.**

F6 (2026-11-23) asked for nested risk, and for modes and risk to stay in the types for traceability. Session 2, batch 10 noted that a development tool's risk is relative to its use. Session 8 planned the question for a later batch (draft SG-AUTO-05, 2026-11-25).

- **Refers to:** [NEED-004](../needs.md#need-004) Care matches what is at stake; [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [AUTO-R006](../areas/AUTO.md#auto-r006) The strictest ceiling; [MODEL-D021](../areas/MODEL.md#model-d021) The risk of the MODEL and REVIEW areas before spottor has users

**Question.** What should the risk of a spec, an area and an item change?

- **Option** `binding`: Nested risk (criticality, area, item) that lowers the ceiling through a binding of risk to rungs; checks stay the same at every risk.
  - **Gains:** Risk acts where the tool can act on it, on how far the agent goes; one map to set; a check means the same in every spec.
  - **Costs:** A spec's criticality changes nothing by itself; a high-risk area gets no more scrutiny than its ceiling gives; three levels of risk to keep.
  - **Shape** (summary):

    ```json
    "risk_binding": {"high": "options", "critical": "facts_only"}
    ```

- **Option** `criticality`: Nested risk, and a spec's criticality acts by itself: it shifts every level of the binding, so one area risk caps lower in a critical spec.
  - **Gains:** Criticality has an effect a reader can see, and one setting makes a whole spec stricter.
  - **Costs:** A shift has to be defined for every level, and may cap at a rung nobody chose; one more rule to explain beside the binding.
  - **Shape** (summary):

    ```text
    criticality critical: area risk medium is read as high
    ```

- **Option** `flat`: One risk per item, not nested: an item's risk alone sets its ceiling, with no criticality of the spec and no risk of an area.
  - **Gains:** One value to set and to read, and no rules for how levels combine.
  - **Costs:** A low risk means the same in avionics and in a browser's styling, against F6; an area cannot be made stricter as a whole.
  - **Shape** (summary):

    ```json
    "risk": "high"   // on the item only
    ```

- **Option** `strict`: The same binding, and risk also sets how strict the checks are: a higher risk turns warnings into errors or asks for more enforcers.
  - **Gains:** A critical area gets more scrutiny, not only less autonomy, and criticality has an effect a reader can see.
  - **Costs:** Each check needs a rule per level of risk; one spec gives different results by area; a check that is right in one area is waived in another.
  - **Shape** (summary):

    ```toml
    [risk.high]   deny = ["warnings"]   enforcers = 2
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A spec states its criticality, an area has risk relative to its spec and an item relative to its area, and risk sets ceilings.

- **Chosen:** `binding`. Because: An error costs more in some parts, and the ceiling is where the tool can act on it.
- **Rejected:** `criticality`. Because: A change of criticality could lower a ceiling to a rung nobody chose, where a spec can set its own binding.
- **Rejected:** `flat`. Because: Risk would mean the same in every spec, where the risk of an area is meant to be read within its spec.
- **Rejected:** `strict`. Because: A check is either right or wrong, at any risk.
- **Taken on behalf of:** nikessel (low, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with low confidence that nikessel agrees (F47).

</details>

### <a id="auto-d015"></a>AUTO-D015 Where the mode of code is recorded

> The code mode is a property of the anchored code, held once for each piece of code.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `anchor`, `code`, `mode`

**Summary.**

Where spottor records the **mode** that a piece of code was written at: how much the agent decided, as a rung from `facts_only` to `autonomous`. The record feeds the later comparison of each rung against the rework it caused (NEED-003), so it has to give each piece of code one honest answer, including code that several requirements anchor.

**Overview.**

A **mode** records how much the agent decided in a piece of work: `facts_only`, `options`, `recommend` or `autonomous`, or `unknown` with a reason. Every write to an item records one. This decision is about the *code*: where the mode it was written at is kept.

An **anchor** ties a requirement to the code that implements or enforces it, by a selector such as `src/cli/commands/check.rs::run` and a hash of that code. Spec ids may not appear in source files (ANCHOR-D007), so the record lives in the spec or in git.

Three cases make it hard:
- **Shared code:** when the question was put, 56 of the 543 anchored selectors were named by more than one requirement, and `check.rs::run` by seven. Each needs one answer.
- **Mixed authorship:** the agent writes a function, and nikessel later rewrites part of it by hand.
- **Linking existing code:** anchoring code that already exists to a further requirement says nothing about how that code was written.

**Detail.**

**What the record is for.** F45 asks whether letting the agent decide more paid off. In outline, the comparison reads:

```text
for each piece of anchored code:
    mode  = the mode it was written at
    churn = lines changed since it was first built   (from git)
report churn per mode, against lines built per mode
```

It is only as fine as the record. A mode held more than once for the same code can count it under two rungs; a mode per line can tell nikessel's edit from the agent's.

**What git says.** A commit's author is whoever ran git. Claude Code adds a `Co-Authored-By` trailer, which says an agent took part, not at which rung. Git alone cannot answer the question.

**Comparable tools.** toulmin 0.6.0 held one `code_mode` on each requirement, set when it was built. git-ai, an outside tool, has the agent's harness write line ranges into git notes, saying which lines an agent wrote.

**What else it touches.**
- AUTO-R011 required that the code mode be recorded.
- The ceiling: a write whose mode is above the strictest ceiling that reaches it is refused (AUTO-R005, AUTO-R006). Shared code is reached by the ceilings of every requirement that anchors it.
- A study of cost totals items by mode (F45); code needs the same totals, wherever its mode is held.
- `check --fix` rewrites a selector when its code moves, so whatever holds the mode has to move with it.

**Record.**

Session 8, batch 1, question 4 (2026-11-25, draft SG-AUTO-02) asked how code carries its mode, with three options: per requirement, per anchor, or per commit. It was decided as AUTO-D009, which was on the list of the least sure decisions.

On 2026-11-26 nikessel read its blind brief, RV-AUTO-D009, and found the spec too thin to review: a one-line context and one rejected option. That led to the design of context itself. The question was put again, as this decision, with the shared-code case spelled out and two further options for holding the mode once per piece of code (`link` and `code`). This decision supersedes AUTO-D009.

- **Refers to:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [AUTO-D009](../areas/AUTO.md#auto-d009) Code carries its mode for each requirement (retired); [AUTO-R011](../areas/AUTO.md#auto-r011) The code mode (retired); [ANCHOR-D007](../areas/ANCHOR.md#anchor-d007) Whether content files may name spec items by id; [AUTO-R006](../areas/AUTO.md#auto-r006) The strictest ceiling

**Question.** Where does spottor record the mode that a piece of code was written at?

- **Option** `code`: One record per piece of code, holding its hash and mode, which requirements name.
  - **Gains:** One answer per piece of code, however many requirements name it; linking existing code leaves its record alone.
  - **Costs:** A further file to keep in step with renames and removals; one mode per piece of code, so a hand edit inside a function shares its label.
  - **Shape** (summary):

    ```json
    code.json: {"src/x.rs::f": {"hash": "…", "mode": "autonomous"}}
    ```

  - **Shape** (detail):

    ```json
    // a requirement names the record by its selector
    "anchors": {"implementation": ["src/x.rs::f"],
                "enforcer": [{"class": "test", "selector": "tests/x.rs::f_works"}]}
    ```

- **Option** `commit`: A trailer on each commit, read through `git blame`.
  - **Gains:** Line by line, so mixed authorship is exact, and churn per rung comes straight from history.
  - **Costs:** Slow to read, since it walks history; rebases and squashes have to keep the trailers; the record lives outside the spec.
  - **Shape** (summary):

    ```text
    Spottor-Mode: recommend:human_first   (a commit trailer)
    ```

- **Option** `link`: One mode on each anchor, with a check that keeps the copies for the same code equal.
  - **Gains:** Nothing to look up elsewhere: the mode sits beside the hash it describes, and `anchor` updates every copy at once.
  - **Costs:** The mode is stored once for each requirement that anchors the code, and every write to one copy has to touch all the others.
  - **Shape** (summary):

    ```json
    "implementation": [{"selector": "src/x.rs::f", "hash": "…", "mode": "autonomous"}]
    ```

- **Option** `notes`: Line ranges in git notes, written by the agent's harness, as git-ai does.
  - **Gains:** Exact for mixed commits, with nothing for anyone to type.
  - **Costs:** It needs a hook in every agent and an outside format; notes are not pushed by default; it says agent or human, not the rung.
  - **Shape** (detail):

    ```text
    refs/notes/ai: commit -> [{file, lines 12-40, agent session}]
    ```

- **Option** `requirement`: One mode on each requirement, set when it is built.
  - **Gains:** One field and one flag, and totals by rung come straight from the requirements.
  - **Costs:** Code that several requirements anchor gets one mode from each, which can disagree; linking existing code to a requirement gives it a mode nobody wrote it at.
  - **Shape** (summary):

    ```json
    "code_mode": "autonomous"   // a field of the requirement
    ```


- **Chosen:** `code`. Because: Two requirements can anchor the same code, so only a record of the code itself gives one answer, kept in the spec without walking history. It was chosen over link, which the agent put first.
- **Rejected:** `commit`. Because: Reading it walks history, and a trailer grows with each requirement linked to the same code.
- **Rejected:** `link`. Because: It stores one fact once for each requirement, and the mode belongs to the code, not to the link. The agent put this option first.
- **Rejected:** `notes`. Because: It lives outside the spec, is not pushed by default, and gives agent or human rather than a rung.
- **Rejected:** `requirement`. Because: Shared code would carry as many modes as requirements, and linking existing code would overwrite how it was written.

### <a id="auto-d016"></a>AUTO-D016 Which mode and ceiling govern a write of context

> The autonomy setup holds a default and a ceiling for writes of context, apart from those of the kind, and the default is autonomous.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `ceiling`, `context`, `kind`, `setup`

**Summary.**

Which **mode** (how much the agent decided) and **ceiling** (the highest rung allowed) apply when someone writes the context of an item: the explanation of what it is and why. Every item gets a context written in full, so this rule decides who writes most of the words in a spec.

**Overview.**

Every item holds a **context** (MODEL-D035): what it is, why it exists, what was weighed, in levels from a summary to the record. It explains the item but is no part of what the item means, so writing it changes no revision and brings no citer back for review.

The **setup** gives each kind of item a default mode and a ceiling (AUTO-D010). When this was asked, this spec's default was `options:human_first`: the agent offers, the human chooses. If context followed the same mode, each context would be offered by the agent and chosen by the human.

Whatever rule applies, writes of context show up in any report of cost by mode (AUTO-D021), in the count that triggers a check-in (AUTO-D020), and in when a human last saw an item (REVIEW-D031). Each of these has to decide whether a write of context counts.

**Detail.**

**Scenarios.**
- A spec at `options:human_first` for every kind, with 300 items. The agent is asked to write their context. Under the kind's mode, each of 300 contexts waits for the human to choose among drafts.
- A project where the human wants to write the explanation of every decision themselves, because writing it is how they think it through.
- An agent rewrites the context of a decision the human ruled. Is that a choice of its own, or a clerical act?

**What context shapes.** It changes nothing an item says, but it shapes what a human reads before deciding: a decision's levels are shown blind, before its answer (VIEW-D007). A context that leans toward one option leans the human with it, whoever wrote it.

**Layering.** A setting for context could sit at the spec, at each area, or at each kind, as the item's own setup does.

**Record.**

It came up on 2026-11-26 in round 1 of the design of context (`docs/drafts/context-writing.md`, branch `spec/foundation`), once it was settled that every item gets its context written in full, whoever took part in it. Part 3 of that draft set out the options.

- **Refers to:** [MODEL-D035](../areas/MODEL.md#model-d035) Which items carry a context; [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first; [AUTO-R024](../areas/AUTO.md#auto-r024) The default mode of context; [AUTO-R025](../areas/AUTO.md#auto-r025) The ceiling of context; [AUTO-R026](../areas/AUTO.md#auto-r026) A write of context is its own act; [AUTO-D021](../areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records

**Question.** What mode and ceiling govern a write of context?

- **Option** `fixed`: Context is always written at `autonomous`, with no setting and no ceiling.
  - **Gains:** Nothing to configure; the agent explains every item, and the record says plainly that context is the agent's work.
  - **Costs:** A project that wants the human to write or approve the context has no way to say so, and nothing holds the agent back.
  - **Shape** (summary):

    ```text
    spottor context ID ...   # always recorded at autonomous
    ```

- **Option** `kind`: A write of context takes the mode and ceiling of its item's kind, like any other write to the item.
  - **Gains:** Nothing more to learn: context is governed like the rest of the item, and a human-led kind gets human-led explanations.
  - **Costs:** Where the human decides each item, every context waits for the human too, so most items stay unexplained; context and item cannot differ.
- **Option** `own`: An entry for context in the setup, with its own default and ceiling, apart from those of the kind, and one per area if wanted.
  - **Gains:** A project sets how context is written without touching how items are decided; the agent can explain items that wait for the human.
  - **Costs:** One more entry to understand; a context written at `autonomous` sits beside an item the human chose, so a reader has to know the two were written differently.
  - **Shape** (summary):

    ```json
    "autonomy": {"default": {"options": "human_first"}, "ceiling": "autonomous",
                 "context": {"default": "autonomous", "ceiling": "autonomous"}}
    ```

- **Option** `per-kind`: An entry for context with its own default and ceiling at the spec, at each area, and at each kind.
  - **Gains:** A project can have the human explain its decisions and the agent its requirements, as fine as the item's own setup.
  - **Costs:** Up to four layers for context beside the four for items; most projects would set it once, so the extra layers rarely pay.
  - **Shape** (summary):

    ```json
    "context": {"default": "autonomous", "kinds": {"decision": {"ceiling": "recommend"}}}
    ```


- **Chosen:** `own`. Because: Context explains an item rather than deciding it, so the agent can write it in full where the item itself waits for the human.
- **Rejected:** `fixed`. Because: A project that wants the human to write the context could not say so.
- **Rejected:** `kind`. Because: Where the human decides each item, the agent could not write the account of it alone.
- **Rejected:** `per-kind`. Because: More settings by kind add rules for a choice no project has asked for.

### <a id="auto-d017"></a>AUTO-D017 What carries a mode

> Each write records its mode, and the mode of an item or of a part of it is read from its writes.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-30
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `mode`

**Summary.**

What a **mode** (how much the agent decided) is attached to: an item, each part of it, or each change to it. The cost of autonomy is studied from this record (F45), so it decides what that study can tell apart.

**Overview.**

toulmin 0.6.0 kept a mode on requirements only: one for the text and one for the code, each the latest declaration. Past versions kept no mode, and other kinds had none (F1, F47).

Three things could carry it:
- the item as a whole;
- each part of it: the statement, the rationale, the options of a decision, each link;
- each change to it, from which the mode of an item or of a part could be read.

Who is recorded beside the mode is a question of its own. This one touches the rungs (AUTO-D007), any report of cost by mode (AUTO-D021), every command that writes, and the storage format, which has to hold whatever is picked.

**Detail.**

**Scenarios.**
- nikessel writes a statement; the agent later rewrites its rationale alone. One mode per item has to pick one of the two.
- A review or a deferral is a choice made at some rung, though it changes no text.
- A cost study asks how many of the items written at `autonomous` were amended later. It needs the mode each version was written at, not the latest one.

**Growth.** A record per change grows with history: every link, review and status change adds one. A mode per item stays one field; a mode per part is one field for each part.

**Record.**

Session 8, batch 1, question 2 (2026-11-25, draft SG-AUTO-02) asked it, with three options: a mode on the item; on each part (the statement, the rationale, the options of a decision, each link); or on each write. F1, F45 and F47 were the facts. It was first ruled together with who is recorded beside the mode (question 3), as AUTO-D008. On 2026-11-26 nikessel asked for that decision to be split, since its options answered only this half.

- **Refers to:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [AUTO-D007](../areas/AUTO.md#auto-d007) Which rungs a mode is made of (retired); [AUTO-D021](../areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode; [AUTO-D008](../areas/AUTO.md#auto-d008) What carries a mode, and who is recorded beside it (retired)

**Question.** What should carry a mode?

- **Option** `each-part`: A mode on each part of an item: the statement, the rationale, the options of a decision, each link.
  - **Gains:** The human's statement and the agent's rationale keep their own modes, so mixed work on one item is told apart.
  - **Costs:** Past versions still lose their mode; a review or a status change belongs to no part; each kind needs its own list of parts.
  - **Shape** (summary):

    ```json
    "statement": {"text": "...", "mode": "options:human_first"}, "rationale": {"text": "...", "mode": "autonomous"}
    ```

- **Option** `each-write`: Every write (create, amend, status, link, review, deferral, setup) records its mode; the mode of an item or of a part is read from its writes.
  - **Gains:** Every version holds the mode it was written at; acts like a review keep their own; a mode per item or per part can be computed.
  - **Costs:** A record on every write, which grows with history; every command has to fill it in; reading the mode of a part means finding its last write.
  - **Shape** (summary):

    ```json
    "writes": [{"date": "2026-11-25", "act": "created", "mode": "autonomous", "author": {...}}]
    ```

- **Option** `item`: One mode per item, the latest declared, as 0.6.0 held for requirements, extended to every kind.
  - **Gains:** One field per item, easy to read and to total by rung; nothing grows with history.
  - **Costs:** Past versions lose their mode, so later cost cannot be tied to the mode a version was written at; a review or a deferral has no mode of its own.
  - **Shape** (summary):

    ```json
    "mode": "autonomous"   // one field of the item
    ```


- **Chosen:** `each-write`. Because: The cost of each mode can only be compared when each version holds the mode it was written at.
- **Rejected:** `each-part`. Because: A part keeps only its latest mode, and acts such as a review belong to no part.
- **Rejected:** `item`. Because: Acts such as a review hold choices of their own.
- **Taken on behalf of:** nikessel (very_high/virtually_certain, review 2027-11-29): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

### <a id="auto-d018"></a>AUTO-D018 Who is recorded beside a mode

> Each write records its author, and for an agent the human it wrote for.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`

**Summary.**

Whom a write names beside its **mode** (how much the agent decided): nobody, its author, or also the human an agent worked for. A comparison of modes by their later cost (F45) is only fair if it can tell people, agents and models apart.

**Overview.**

Each write records its mode (AUTO-D017). Beside it could stand:
- nobody: the mode alone;
- an **author**: a person, or an agent by name and model;
- for an agent, also the human it worked for, and whether that human handed this choice over (**delegation**).

The names could be held on the write, or read from git's author of the commit that holds it.

It touches every command that writes, the rungs (AUTO-D007), where delegation could also sit, and the list of decisions taken for a human (AUTO-D011).

**Detail.**

**Scenarios.**
- One human runs several agents and models over months. A comparison by mode is fair only if it can tell them apart.
- nikessel hands one choice to the agent: "you decide this one". The write is at `autonomous` either way; only a record of delegation tells it from a choice the setup allowed.
- A person commits an agent's work, or one commit holds the writes of two agents. git's author names whoever ran git.

**What can be filled in for free.** A person's name comes from git's `user.name` or a flag; an agent's from an environment variable its harness sets. Whom the agent works for, and whether this choice was handed over, only the agent can say.

**Record.**

Session 8, batch 1, question 3 (2026-11-25, draft SG-AUTO-02) asked it, with three options: the mode alone; the mode and an author; or both, plus the human an agent worked for and whether that human delegated the choice. F45 and F47 were the facts. It was first ruled together with what carries a mode, as AUTO-D008, and split from it on 2026-11-26 at nikessel's request. Reading the author from git was added as an option then; the pilot of context had found it weighed but missing.

AUTO-D023 (2026-12-02) moved delegation into the mode, as `delegated`, and the ruling dropped it from the author.

- **Refers to:** [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [AUTO-D007](../areas/AUTO.md#auto-d007) Which rungs a mode is made of (retired); [AUTO-D011](../areas/AUTO.md#auto-d011) How a decision taken for a human is recorded; [AUTO-D008](../areas/AUTO.md#auto-d008) What carries a mode, and who is recorded beside it (retired); [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records

**Question.** Who should a write record beside its mode?

- **Option** `acting-for`: The mode and an author, and for an agent also the human it worked for and whether that human delegated this choice.
  - **Gains:** Every write says who acted, for whom, and whether the human handed the choice over; delegation needs no rung of its own.
  - **Costs:** An agent has to name its human on every run; delegation rests on the agent's word; a longer record on every write.
  - **Shape** (summary):

    ```json
    "author": {"agent": {"name": "claude", "model": "claude-opus-5-5",
                          "acting_for": "nikessel", "delegation": "delegated"}}
    ```

- **Option** `git-author`: The mode on the write; the author read from the git commit that holds it.
  - **Gains:** No author to keep in the spec, and git already records who committed and when.
  - **Costs:** git names whoever ran it, so an agent's write committed by a person, or several writes in one commit, get the wrong author; delegation has no place.
  - **Shape** (summary):

    ```text
    git log --format=%an -- docs/spec/x/areas/AUTO/decisions/008.json
    ```

- **Option** `mode-author`: The mode and an author: a person by name, or an agent by name and model.
  - **Gains:** People, agents and models are told apart, and both are filled in from git or the environment, with nothing to type.
  - **Costs:** A choice the human handed to the agent looks like one the setup let it make; whom an agent worked for is lost.
  - **Shape** (summary):

    ```json
    "author": {"agent": {"name": "claude", "model": "claude-opus-5-5"}}
    ```

- **Option** `mode-only`: The write records its mode and nothing more.
  - **Gains:** Nothing to fill in and nothing about people to keep; the record stays one field per write.
  - **Costs:** Agents and models cannot be told apart, nor a person's write from an agent's, so a comparison of modes mixes them all.

- **Chosen:** `acting-for`. Because: A comparison of modes has to tell each agent and model apart, and a choice the human delegated from one the setup allowed.
- **Rejected:** `git-author`. Because: git names the person who made the commit, not who made each write.
- **Rejected:** `mode-author`. Because: A choice the human delegated would look like one the agent made alone.
- **Rejected:** `mode-only`. Because: A comparison of modes could not tell a person, an agent and a model apart.
- **Taken on behalf of:** nikessel (very_high/virtually_certain, review 2027-11-29): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

### <a id="auto-d019"></a>AUTO-D019 How the way to disagree is kept

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

How spottor holds the way the agent says that something is wrong: directly, or by giving the facts and letting the human find it. The human picks the way (F4), and the agent has to know it in every session.

**Overview.**

**Disagreeing** (F4): in any mode, the agent raises at once what it believes is wrong. The human picks how: **direct** (the agent says what and why) or **guided** (it says that something is wrong, gives the facts, and lets the human find it), with exceptions. This project is guided.

F7 puts a rule in the types where it can be enforced or the trail is wanted, and in the guide otherwise. Nothing can check how the agent phrased a remark, so the question is where the way is kept, and whether writes record it.

It touches the method guide (GUIDE-R005) and the configuration.

**Detail.**

**Scenarios.**
- A new session starts with no memory of the last. The agent learns the way to disagree only from what it reads.
- nikessel switches a project from guided to direct. Should past writes say which way held?
- One human runs two projects, one guided and one direct.

**Record.**

nikessel raised F4 and F7 on 2026-11-23 (session 0). Draft SG-AUTO-07 (2026-11-25) put it together with check-ins, and it was first ruled with them, as AUTO-D014. On 2026-11-26 nikessel asked for that decision to be split, since its options differed only on check-ins.

- **Refers to:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built; [GUIDE-R005](../areas/GUIDE.md#guide-r005) The way to disagree; [AUTO-D014](../areas/AUTO.md#auto-d014) How the agent disagrees, and how check-ins are kept (retired)

**Question.** How should spottor keep the way the agent disagrees with the human?

- **Option** `each-write`: The setting, and each write records which way held when it was made.
  - **Gains:** Past writes say how the agent was told to disagree, so a review can weigh a write made under one way against the other.
  - **Costs:** One more field on every write, for a way of working nothing checks; the history of the setting in git already dates each change.
  - **Shape** (summary):

    ```json
    {"date": "2026-11-25", "act": "created", "mode": "autonomous", "disagree": "guided", ...}
    ```

- **Option** `fixed`: The guide states one way for every project, with no setting.
  - **Gains:** Nothing to configure or explain; the text of the guide is the rule.
  - **Costs:** A project that wants the other way has to tell the agent in each session; the human no longer picks, against F4.
- **Option** `setting`: A setting, direct or guided, that the method guide reads and prints in every session.
  - **Gains:** The agent is told the human's way in each session; one line to change; each project picks its own.
  - **Costs:** Nothing checks that the agent follows it; past writes do not say which way held.
  - **Shape** (summary):

    ```toml
    [guide]
    disagree = "guided"     # or "direct"
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The way to disagree is a setting that the guide reads.

- **Chosen:** `setting`. Because: The way to disagree is a way to work, and the guide is what the agent reads at the start of every session.
- **Rejected:** `each-write`. Because: It puts a way of working on every write, where the history of the setting already dates each change.
- **Rejected:** `fixed`. Because: The human picks the way to disagree, and one fixed way cannot follow that.
- **Taken on behalf of:** nikessel (low, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with low confidence that nikessel agrees (F47).

</details>

### <a id="auto-d020"></a>AUTO-D020 How check-ins are kept

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 status at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `activity log`, `check-in`, `spottor`

**Summary.**

How spottor holds the **check-in** (F5): a pause in which the agent quizzes the human on what was built and why. More autonomy calls for more of them, and the question is whether spottor records them, and whether it reminds or warns.

**Overview.**

A **check-in** (F5) is a pause in which the agent quizzes the human on what was built and why, so they remember it. F5: "Higher autonomy warrants more check-ins: the human wrote less of it." How often is a setting.

F7 puts a rule in the types where it can be enforced or the trail is wanted, and in the guide otherwise. A check-in could leave no trail, a line in a log, or an item; a due one could prompt with a note or with a warning.

It touches the activity log (AUTO-D003), `check`, and pushes under a strict gate.

**Detail.**

**Scenarios.**
- The agent has written 40 items at `autonomous` since the human last looked. Should something prompt a check-in, and should that be able to stop a push?
- The human is away and the agent works alone at `autonomous`. A check-in falls due with nobody to quiz.

**Counting.** Writes above `recommend` since the last check-in grow with autonomous work, which is what F5 ties to more check-ins. Counting from a check-in needs a record of each one.

**Warnings and gates.** A project that denies warnings (`check --deny-warnings`) fails a push on any warning, so a check-in that warns when due stops the push until someone checks in.

**Record.**

nikessel raised F5 and F7 on 2026-11-23 (session 0). F5 said check-ins are on for this project, at the agent's pace, after a substantial amount of work rather than after sessions where nikessel gave every answer; F5 also called enforcement possible, as a setting. Draft SG-AUTO-07 (2026-11-25) put it together with the way to disagree, and it was first ruled with it, as AUTO-D014. On 2026-11-26 nikessel asked for that decision to be split.

- **Refers to:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built; [AUTO-D003](../areas/AUTO.md#auto-d003) How the activity log is kept in git; [AUTO-D014](../areas/AUTO.md#auto-d014) How the agent disagrees, and how check-ins are kept (retired)

**Question.** How should spottor keep check-ins?

- **Option** `guide-only`: The guide tells the agent when to check in; spottor records nothing.
  - **Gains:** Nothing to build or configure; the agent paces check-ins as F5 asks, by its own reading of the work.
  - **Costs:** No trail of when the human last checked in, so nothing can count from it, and nobody can see that check-ins happen at all.
- **Option** `item`: Each check-in is an item of its own, holding what was asked, what the human answered, and the items it covered.
  - **Gains:** A full record of what the human knew and when; a review or a cost study can cite it.
  - **Costs:** Many items that say nothing about the product; more to write at each check-in, so fewer happen.
- **Option** `log`: Each check-in is a line in the activity log, and spottor prints a note after a set number of writes above `recommend` since the last one.
  - **Gains:** Check-ins leave a trail later reports can use; the reminder counts from the last one; a note never stops a push.
  - **Costs:** A note can be ignored; one more record in the log and one more setting; the count that triggers it is a guess at "substantial".
  - **Shape** (summary):

    ```toml
    [activity]
    checkin_after = 20      # writes above recommend; unset means never
    ```

  - **Shape** (detail):

    ```text
    spottor checkin    # logs {"checkin": {"author": ..., "at": ..., "above_recommend": 412}}
    ```

- **Option** `warning`: `check` gives a warning when a check-in is due, counted from the last one.
  - **Gains:** Hard to ignore: under a strict gate the work stops until the human checks in, which is the enforcement F5 calls possible.
  - **Costs:** A due check-in fails a push under `--deny-warnings`, even while the human is away and the agent works alone.
  - **Shape** (summary):

    ```text
    warning: 24 writes above recommend since the last check-in
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Each check-in is recorded in the activity log, and spottor gives a note after a set number of writes above recommend since the last one.

- **Chosen:** `log`. Because: A check-in leaves a trail worth keeping, and a reminder that never blocks lets the agent work while the human is away.
- **Rejected:** `guide-only`. Because: Without a record, no reminder can count from the last check-in.
- **Rejected:** `item`. Because: A check-in is an act, not something the spec states, and an item for each would crowd the spec.
- **Rejected:** `warning`. Because: A warning blocks a push under a strict gate.
- **Taken on behalf of:** nikessel (low, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with low confidence that nikessel agrees (F47).

</details>

### <a id="auto-d021"></a>AUTO-D021 Whether spottor reports the later cost of each mode

> spottor makes no report of what each mode cost later; the write records and the activity log stay for a study made outside it.

- **Status:** active since 2026-11-30
- **Last seen by a human:** 2026-11-30
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `activity log`, `mode`, `spottor`

**Summary.**

Whether spottor itself reports what each **mode** later cost: how much of what was written at each rung needed rework or removal afterwards. It is what F45 asked a mode on every write to make possible.

**Overview.**

F45 wants an honest record so that, over time, modes can be compared by their cost: how much of what was written at a higher rung had to be revised or deleted, against what was written with more oversight. This project is the first test: close oversight in its first sessions, autonomous work after.

The record exists either way: every write holds its mode and author (AUTO-D017, AUTO-D018), and the activity log holds the human's time (AUTO-D001). The question is whether spottor turns it into a report, or leaves that to a script.

It touches the write records, the causes recorded when an item is retired, the code's mode (AUTO-D015) and active time (AUTO-R017).

**Detail.**

**What could be totalled, per rung.**
- items created, how many were later amended or retired, and by which cause;
- code written, and how much of it later changed (this needs a mode per piece of code);
- the human's active time in the periods in which items were written.

**Hard cases.**
- The mode is usually chosen by how hard the item is, so a plain comparison is confounded (EV-005). Totals give numbers, not causes.
- An item amended for its wording only is not a defect.
- Active time belongs to a human; tying it to a rung needs the periods matched to the writes.

**Comparable measures.** GitClear counts lines changed within two weeks of being written; one study found relative churn predicted defects better than absolute churn. EV-005 marks both as unverified.

**Record.**

F45 (2026-11-25) asked for the comparison when nikessel changed the plan so that the rest of the spec would be written autonomously and reviewed after. F46, the same day, asked for time to be measured, which such a comparison could use. Draft SG-AUTO-06 (2026-11-25) put the question.

The agent first took it for nikessel as AUTO-D013 (2026-11-25), which ruled for a report by rung, built as `stats modes` (AUTO-R010, AUTO-R023). nikessel answered it afresh in batch 2 of the queue (2026-11-30), after reading that ruling, and this decision supersedes AUTO-D013.

- **Refers to:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn; [AUTO-D013](../areas/AUTO.md#auto-d013) Whether spottor compares modes by their later cost (retired); [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode; [AUTO-D001](../areas/AUTO.md#auto-d001) How spottor learns when the human is active; [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [AUTO-R017](../areas/AUTO.md#auto-r017) Active time
- **Quotes** [EV-005](../needs.md#ev-005) Research: measuring time, focus and churn: "the mode is usually chosen by how hard the item is, so the comparison is confounded"

**Question.** Should spottor itself compare the modes by what they cost later?

- **Option** `export`: An export of the write records and the log as one table, for analysis in another tool.
  - **Gains:** Any question can be asked with the tools made for it, and the export follows the format so scripts need not.
  - **Costs:** Every comparison still needs work outside spottor, so few are run; the numbers live away from the spec they describe.
  - **Shape** (summary):

    ```text
    spottor stats export > writes.csv   # date, item, act, mode, author
    ```

- **Option** `fuller`: The report by rung, with the share of each rung's code that changed later, read from git, and the active time split by rung.
  - **Gains:** It answers more of F45 at once: churn of code beside churn of items, and time beside both.
  - **Costs:** Churn walks git history, which is slow; splitting time by rung needs a rule that is a guess; more numbers that invite trust.
- **Option** `none`: No report: the write records and the log are there, and comparisons are made by script or by hand when needed.
  - **Gains:** Nothing to build or maintain; each question gets the analysis it needs, with its own caveats, rather than one fixed table.
  - **Costs:** Each comparison needs a script that reads the format, so few are run, and two scripts can count the same thing differently.
- **Option** `report`: A report by rung: items written, how many were later amended or retired, the code of each mode, and the active time.
  - **Gains:** Anyone can ask with one command, the totals follow the same rules every time, and the numbers sit beside the spec they describe.
  - **Costs:** It fixes one meaning of cost (amended, retired) that may be the wrong one; its numbers invite more trust than a confounded comparison deserves; it has to keep up with the format.
  - **Shape** (summary):

    ```text
    spottor stats modes   ->   mode  items  amended  retired  changed  code
    ```


- **Chosen:** `none`. Because: nikessel wants no study of spottor's own history yet, and a report can be added once one is wanted.
- **Rejected:** `export`. Because: It serves the same study of spottor's own history, which waits until someone asks for it.
- **Rejected:** `fuller`. Because: It reports more than any other option, and the study it serves waits until someone asks for it.
- **Rejected:** `report`. Because: It studies spottor's own history, which waits until someone asks for it.

### <a id="auto-d022"></a>AUTO-D022 Where a write of unknown mode stands against a ceiling

> Under a ceiling below autonomous, a write of unknown mode is a warning, which the lint levels can make an error that refuses it.

- **Status:** active since 2026-11-30
- **Last seen by a human:** 2026-11-30
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `ceiling`, `lint level`, `mode`
- **Answers:** [AUTO-Q001](../areas/AUTO.md#auto-q001) Where a write of unknown mode stands against a ceiling (retired)

**Summary.**

A write may record its mode as `unknown:WHY` when nobody can say how much the agent decided. A ceiling check has to place it: treated as below every ceiling it is a loophole; treated as above, nobody under a ceiling can record an honest "not known".

**Overview.**

A **mode** records how much the agent decided: the rungs `facts_only`, `options`, `recommend`, `autonomous`, or `unknown` with a reason. A **ceiling** is the highest rung a write may take; spottor refuses a write above it (AUTO-R005). AUTO-D007 lists `unknown` but does not place it.

Where it comes from: history from toulmin 0.6.0; a session nobody recorded; existing code anchored to a requirement, whose mode nobody knows (CLI-R018).

The lint levels of the configuration make each check a warning or an error (CLI-R003), and a write that adds an error is refused (CLI-R001).

**Detail.**

**Scenario.** The area `STORE` has risk high, and a risk binding caps it at `options`. An agent runs `spottor new requirement --area STORE ... --mode unknown:"pairing, not recorded"`. Is the write recorded, recorded with a warning, or refused?

**Code of unknown origin.** Code written before spottor is anchored with `spottor anchor REQ --impl src/x.rs::f --code-mode unknown:"written before spottor"`. The code record is held to the ceiling of each requirement that names it (AUTO-R022), so the placement decides whether such code can be anchored as unknown.

**In this spec.** The ceiling is `autonomous` and there is no risk binding, so every `unknown` write would pass here; none exists.

**A study of cost.** A comparison of modes by their cost cannot use a write of unknown mode.

**Effort.** `warn` is one comparison in `Mode::is_above` and a warning code; `setting` adds its lint level. `history-only` splits the mode type, which changes the `--mode` parser and the write path.

**Record.**

Found by the review pass after the build (2026-11-25): the types review saw that `unknown` was below every ceiling, so `--mode unknown:x` got past all of them. The agent fixed it in code the same day, ranking `unknown` above every ceiling below `autonomous`, and put the placement to nikessel as RV-RULE-01, later AUTO-Q001. toulmin 0.6.0 gave a warning (M02) for an unknown mode wherever a ceiling held.

nikessel answered it in batch 2 of the queue (2026-11-30), after reading the agent's case for `above`, and added the option `setting`.

- **Refers to:** [AUTO-Q001](../areas/AUTO.md#auto-q001) Where a write of unknown mode stands against a ceiling (retired); [AUTO-D007](../areas/AUTO.md#auto-d007) Which rungs a mode is made of (retired); [AUTO-R005](../areas/AUTO.md#auto-r005) The ceiling refuses; [AUTO-R022](../areas/AUTO.md#auto-r022) The code mode under every ceiling; [CLI-R018](../areas/CLI.md#cli-r018) Existing content can be anchored; [CLI-R001](../areas/CLI.md#cli-r001) A write that adds an error; [CLI-R003](../areas/CLI.md#cli-r003) Levels from the configuration

**Question.** How should a write of unknown mode compare with a ceiling?

- **Option** `above`: `unknown` counts as above every ceiling below `autonomous`: refused under any lower ceiling, accepted where the ceiling is `autonomous`.
  - **Gains:** One rule closes the loophole and keeps `unknown` for history and for autonomous specs; nothing to split in the types.
  - **Costs:** Under a lower ceiling an honest "not known" cannot be written at all, so code of unknown origin cannot be anchored as such; the ladder reads as if `unknown` were more than `recommend`.
  - **Shape** (summary):

    ```rust
    None => ceiling < Rung::Autonomous   // Mode::is_above for unknown
    ```

- **Option** `history-only`: No command takes `--mode unknown`; the value is only read, in old files and in imports.
  - **Gains:** No loophole, and every write names a rung, which F45's study needs.
  - **Costs:** Someone who does not know has to pick a rung anyway, so a guess is recorded as fact; imports need a way in past the write path; the model needs one type of mode for writes and another for history.
  - **Shape** (summary):

    ```text
    spottor new decision ... --mode unknown:x   ->  error: a write names a rung
    ```

  - **Shape** (detail):

    ```rust
    enum WriteMode { FactsOnly, Options(Order), Recommend(Order), Autonomous }
    enum Mode { Rung(WriteMode), Unknown(String) }   // read from history only
    ```

- **Option** `setting`: As `warn` by default; set to "deny" in `[lints]`, the warning becomes an error, so such a write is refused.
  - **Gains:** An honest "not known" can be written by default, and a spec that wants the refusal of F6 turns it on with one line.
  - **Costs:** Two behaviours to explain and test; in a spec left at the default, a warning is the only guard, as with `warn`.
  - **Shape** (summary):

    ```toml
    [lints]
    unknown-mode-under-ceiling = "deny"   # A004: such a write is refused
    ```

- **Option** `warn`: The write goes through, and `check` warns while an unknown mode sits under a lower ceiling, as 0.6.0 did.
  - **Gains:** The record stays honest and nothing is blocked; a human sees the warning and records the real mode later.
  - **Costs:** A warning is the only guard: in a spec that lets warnings pass, an agent steps past any ceiling by writing `unknown`, which is not the refusal F6 asks for.
  - **Shape** (summary):

    ```text
    warning: STORE-R020 was written at unknown:pairing under the ceiling options
    ```


- **Chosen:** `setting`. Because: An honest "not known" stays possible by default, and a spec that wants the refusal sets one line.
- **Rejected:** `above`. Because: Under a lower ceiling, an honest "not known" could not be written at all.
- **Rejected:** `history-only`. Because: Someone who does not know would have to record a guess as fact.
- **Rejected:** `warn`. Because: A warning alone gives no spec the refusal that a ceiling is for.

### <a id="auto-d023"></a>AUTO-D023 What a mode records

> A mode is one value that says what the human saw and how they answered; writes made before keep their old value, marked as old.

- **Status:** active since 2026-12-02
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `mode`

**Summary.**

The shape of a **mode**, the value each write records about how far a human took part in it. It is how an issue is traced back to the decision behind it, who made that decision, and how it went through.

**Overview.**

A **rung** is a step of the ladder `facts_only` &lt; `options` &lt; `recommend` &lt; `autonomous` (AUTO-D007). `options` and `recommend` carry an order, `agent_first` or `human_first`: whose view comes first. A ceiling compares rungs (AUTO-D010).

Answering AUTO-D007 again on 2026-11-30, nikessel asked for an enum in which only the possible states can be written, with nothing stored twice. It should also record whether the human asked for more or argued first, and whether they took the agent's pick or chose otherwise.

Beside the mode, the author records whom an agent wrote for and whether the human handed the choice over (AUTO-D018).

It touches every write (AUTO-D017), the setup's default (AUTO-D010) and every record already written.

**Detail.**

**What the order already says.** `agent_first` means the human saw the agent's view before answering, so "saw it first" needs no field of its own.

**Outcomes depend on what was shown.** "Took the pick" exists only where there was a pick, and "kept my own answer" only where the human answered first. Each kind of question has its own outcomes.

**Delegation is a grid.** Held on the author, delegation pairs with every rung: `facts_only` with a delegated author can be written but cannot happen, and `autonomous` with `kept` contradicts itself.

**A default.** A write a human answered has to name its outcome, which no setup can know ahead.

**Seen after.** A human who reads an item later is recorded by a review (REVIEW-D031), not by the mode.

**Old records.** Writes made earlier hold no outcome. They can keep their old value, marked as old, or have one guessed.

**Counting.** Every added value divides the same small number of items further; a count can roll values up by their prefix.

**Record.**

nikessel answered AUTO-D007 afresh in batch 2 of the queue (2026-11-30): not a grid of axes but an enum, for accountability. The agent worked the shape through and put the three options to nikessel in chat the same day, with A as its pick; nikessel took A on 2026-12-02.

The item put to nikessel counted 22 values; the enum has 25, 13 and the 12 of them with `+discussed`. Every write before it was migrated to `before:OLD`, except the writes of batch 2's answers, which got their outcomes.

- **Refers to:** [AUTO-D007](../areas/AUTO.md#auto-d007) Which rungs a mode is made of (retired); [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode; [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote

**Question.** Which shape should a write's mode take?

- **Option** `enum`: One value per write naming what the human saw and how they answered: outcomes per order under `options` and `recommend`, `delegated` apart from `autonomous`, `+discussed` on any value a human saw. The author loses its delegation.
  - **Gains:** Only states that can happen can be written, nothing is stored twice, and a trace from an issue to who decided reads one value.
  - **Costs:** 25 values plus unknown and old ones spread a count thin unless rolled up by prefix; a setup default can only be `autonomous`; every write record migrates.
  - **Shape** (summary):

    ```text
    autonomous                             setup let the agent choose; you had not seen it
    delegated                              you saw it, then told the agent "you decide"
    facts_only                             your idea; the agent gave facts only
    options:agent_first:picked|own         saw options, no pick; chose one | answered your own way
    options:human_first:kept|switched      answered first, saw options; kept yours | took one
    recommend:agent_first:took|other|own   saw the agent's pick first; took it | another option | your own
    recommend:human_first:kept|took|other  answered first, saw the pick; kept yours | took it | another
    +discussed                             on any value you saw: you asked for more or argued first
    unknown:WHY
    before:OLD                             old records only (the old ladder value kept); no new write
    ```

- **Option** `enum-author`: The same values, with delegation left on the author as AUTO-D018 rules, and a check that refuses the pairs that cannot happen.
  - **Gains:** AUTO-D018 stands as confirmed on 2026-11-30, and the author keeps its shape, so fewer records change.
  - **Costs:** One fact sits in two places, and only the check, not the type, rules out a delegated `facts_only`; a count must read two fields.
- **Option** `ladder-outcome`: The old ladder kept, plus a field saying whose answer was taken: the human's, the agent's, or unknown.
  - **Gains:** The least change: every old record stays valid and gains one field, and counts by rung keep their groups.
  - **Costs:** A grid with impossible pairs, such as `facts_only` with the agent's answer; no record of discussion; taking the pick looks like taking another option.
  - **Shape** (summary):

    ```json
    "mode": {"recommend": "agent_first"}, "outcome": "human"
    ```


- **Chosen:** `enum`. Because: Only its type rules out every impossible state, as the answer on AUTO-D007 asked, and `autonomous` with `kept` goes away.
- **Rejected:** `enum-author`. Because: It stores one fact twice, which the answer on AUTO-D007 asked not to do.
- **Rejected:** `ladder-outcome`. Because: It lets impossible states be written, and cannot tell whether the human took the agent's choice.

## Questions

### <a id="auto-q002"></a>AUTO-Q002 Writes to the shared vocabulary and the record of modes

> Should a write to the vocabulary record a mode and an author, and be held to a ceiling?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

Adding a plain word to the vocabulary widens what every statement may say, yet it is the one write in spottor with no mode, no author and no ceiling. The file is shared by specs, so a record has no single home.

**Overview.**

The **vocabulary** is the list of plain words, outside any dictionary, that statements may use: one JSON file at the path `[spec] vocabulary` names, here `docs/spec/words.json` with 1,241 words. Several specs may read one file. A word in a statement that is in neither is an error (L001).

`spottor word add` and `word remove` write that file outside the write transaction. They take the lock, refuse a removal that adds an error to any spec that reads the file, and show a diff under `--dry-run`. They record no mode or author and check no ceiling. `term add`, the other way past L001, is a recorded write. AUTO-R001 says every write records its mode.

**Suggested:** each-spec. It reuses the records and ceilings that exist, needs no change to the file's format, and puts the write where the human already looks.

**Why you:** it is a format change and an exception, or not, to F47's "everything else", which is yours to rule.

**Detail.**

**Scenario.** An agent works under a ceiling of `options`. It writes "IF the lock is stale, THEN spottor SHALL reclaim it", and L001 reports `reclaim`. `spottor term add reclaim ...` is a write held to the ceiling and recorded; `spottor word add reclaim reclaims` makes the statement lint clean with no record but git's history of `words.json`.

**Which ceiling.** With two specs reading the file, a record needs a ceiling: the strictest of the readers', that of the spec the command ran in, or none. `word remove` already checks every spec that reads the file.

**Size.** A history in the file adds a record to each of 1,241 words, all of mode unknown for the words already there.

**Record.**

Found by the fidelity review of the build (finding 21), 2026-11-25, and left open as RV-FMT-02 (`docs/drafts/review/05-format.md`) because a record needs somewhere to live. The brief counted 1,168 words; the file has since grown. F47 (2026-11-25) asked that decisions carry a mode "and so does everything else".

- **Refers to:** [AUTO-R001](../areas/AUTO.md#auto-r001) The mode of each write; [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote

- **Option** `each-spec`: `words.json` stays a plain list; `word add` runs as a write in every spec that reads it, recorded in each `spec.json` and held to each spec's ceiling.
  - **Gains:** No change to the file's format; it reuses the records and ceilings that exist; the human sees the write where they already look.
  - **Costs:** The record says a setup write happened, not which words, unless the record gets a note; one command writes several specs; a spec that starts reading the file later sees no history.
  - **Shape** (summary):

    ```json
    spec.json "writes": [{"date": "…", "act": "setup", "mode": "options:human_first", "author": {…}}]
    ```

- **Option** `in-file`: A history inside the vocabulary file: each word carries its own write records, a removed word keeps a record of its removal, and the strictest ceiling of the reading specs holds.
  - **Gains:** The record stays with the word, whichever spec reads it; a study of cost can count the words the agent added.
  - **Costs:** A format change to the vocabulary; the file grows, with a record of mode unknown on each existing word; removals need tombstones; a ceiling across specs to define and test.
  - **Shape** (summary):

    ```json
    {"words": {"reclaim": {"writes": [{"date": "…", "act": "created", "mode": "…", "author": {…}}]}}}
    ```

- **Option** `none`: No record in the spec: git's history of `words.json` is the record, and AUTO-R001 is reworded to cover writes to a spec.
  - **Gains:** Nothing to build and no ceiling across specs; the vocabulary stays the plain shared list its definition describes.
  - **Costs:** An agent under a low ceiling can widen what statements may say, with no mode on record; a study of cost cannot count vocabulary changes by mode; F47 gets an exception.
  - **Shape** (summary):

    ```text
    AUTO-R001: spottor SHALL record the mode in each write to a spec.
    ```


- **Answer:** open

### <a id="auto-q003"></a>AUTO-Q003 The record of code that no live requirement names

> Should spottor keep the record of code that no live requirement names?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

When the last live requirement stops naming a piece of code, its **code record** (hash and mode) can go or stay. Dropping it loses the mode of code that was removed, which is part of what the agent's work later cost (F45).

**Overview.**

A **code record** is an entry of `code.json`, keyed by selector, holding the hash and the mode of one anchored piece of code (AUTO-D015, ANCHOR-D010).

`spottor anchor REQ --remove SEL` drops the record once no requirement, live or retired, names it. A record named only by retired requirements stays. This spec holds five such records; the code of one of them, `record_code_mode`, no longer exists.

The removal write records its own mode, not the mode of the code it removed, so once the record goes, the mode of that code is gone from the spec.

**Suggested:** keep. F45 counts deleted code as a cost of its mode, and only a kept record can say what mode it had.

**Why you:** it decides what counts as cost in F45's comparison, and it changes the format of `code.json`.

**Detail.**

**Scenario.** An agent builds a CLI requirement at `autonomous`. nikessel deletes that code to rewrite it by hand and removes the anchor. With `drop`, the record goes and nothing in the spec says autonomous code was thrown away. With `live`, the same. With `keep`, the record stays, marked removed, and a study of cost can count it.

**What remains of the old finding.** RV-FMT-06 was about the code mode held on each requirement, with a placeholder `unknown: not built yet` before it was built. Code modes moved to code records, so a requirement with no code holds no mode and shows "none". What remains is the record of code that is no longer named.

**Checks.** C012 reports a record that no requirement names; records named only by retired requirements pass it.

**Record.**

RV-FMT-06 came from the invalid-states review of the build (finding 10, 2026-11-25), in `docs/drafts/review/05-format.md`. On 2026-11-26 code modes moved to code records (AUTO-D015, ANCHOR-D010), which removed the placeholder and the field it was about. This question is what of the finding holds after that move.

- **Refers to:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named; [AUTO-R020](../areas/AUTO.md#auto-r020) The mode of each piece of code

- **Option** `drop`: The record goes once no requirement, live or retired, names it; a record named only by retired requirements stays.
  - **Gains:** No change; `code.json` holds only code some requirement names, and nothing extra to explain.
  - **Costs:** The mode of removed code is lost when the last anchor goes, unless a retired requirement still names it; whether a record stays depends on retirement, not on the code.
  - **Shape** (summary):

    ```text
    spottor anchor CLI-R004 --remove src/x.rs::f   ->  record dropped if nothing names it
    ```

- **Option** `keep`: A record is never dropped; when no live requirement names it, it is marked removed with a date, kept out of the live totals, and counted as removed code.
  - **Gains:** The mode of every piece of code ever anchored survives, so a study of cost can count removed code by its mode.
  - **Costs:** A format change to `code.json`; the file only grows; C012 has to tell removed records apart.
  - **Shape** (summary):

    ```json
    "src/x.rs::f": {"hash": "…", "mode": "autonomous", "removed": "2026-11-26"}
    ```

- **Option** `live`: The record goes once no live requirement names it, so retiring the last requirement that names some code drops its record too.
  - **Gains:** `code.json` holds only code that live requirements stand behind, so it says what code the spec still claims.
  - **Costs:** The mode of removed code is lost in every case; retiring a requirement drops the records only it named; C012 changes meaning.
  - **Shape** (summary):

    ```text
    spottor status CLI-R004 retired ...   ->  drops the records only CLI-R004 named
    ```


- **Answer:** open

### <a id="auto-q004"></a>AUTO-Q004 Which overlapping periods are reported, and on what decision

> Which overlapping periods should spottor report, and what decision should the requirement rest on?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

AUTO-R014 says spottor reports any two overlapping periods of the activity log, but spottor compares the periods of one human only, and the decision it cites says nothing about overlap.

**Overview.**

A **period** is a span in which a human was active, one line of `activity.log` (AUTO-D001). The log is merged by union (AUTO-D003), so periods from two branches meet.

AUTO-R014: "IF two periods of the activity log overlap, THEN spottor SHALL report it at the level that the configuration sets." The check, A002 `overlapping-periods`, compares the periods of each human with each other only, and its tests are per human. Two humans working at once is normal.

AUTO-R014 cites AUTO-D003, which rules on one file merged by union, not on overlap. The overlap rule is nikessel's, from the batch 11 follow-up: overlapping periods say the human was in two places at once.

**Suggested:** decision. The rule is yours and no decision records it; the rewording alone would leave the requirement resting on a decision that does not say it.

**Why you:** it rewords a requirement and records a rule you gave, which the agent should not word for you.

**Record.**

Listed by the fidelity review of the build (2026-11-25) under "Statements that claim more than their decisions" in `least-confident.md`. No brief was written for it.

- **Refers to:** [AUTO-R014](../areas/AUTO.md#auto-r014) Overlapping periods; [AUTO-D003](../areas/AUTO.md#auto-d003) How the activity log is kept in git; [AUTO-D001](../areas/AUTO.md#auto-d001) How spottor learns when the human is active

- **Option** `any`: Keep the wording, and change the check to report any two overlapping periods, whoever they belong to.
  - **Gains:** The statement stays as written, and a team sees every overlap.
  - **Costs:** Two people working at once are reported as an error of the log; a team's log fills with reports nobody can fix.
  - **Shape** (summary):

    ```text
    A002: periods of nikessel and anna overlap 10:00 to 10:30
    ```

- **Option** `decision`: Reword AUTO-R014 to one human, and add a decision for the overlap rule from batch 11, which AUTO-R014 cites.
  - **Gains:** The rule and its reason are on record as yours, and the requirement rests on a decision that says it.
  - **Costs:** One more decision to write and review, for a rule that is small and already settled.
  - **Shape** (summary):

    ```text
    AUTO-D0xx "A human is in one place at a time": overlapping periods of one human are reported.
    ```

- **Option** `reword`: Reword AUTO-R014 to two periods of one human, still resting on AUTO-D003.
  - **Gains:** The statement matches the code and tests; one write, no further item.
  - **Costs:** The requirement keeps resting on a decision that does not mention overlap; the reason for the rule stays in a draft.
  - **Shape** (summary):

    ```text
    IF two periods of one human overlap, THEN spottor SHALL report it at the level that the configuration sets.
    ```


- **Answer:** open

### <a id="auto-q005"></a>AUTO-Q005 Whose active time is totalled

> Should spottor total the active time of each human, of each spec, or of each rung?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-30 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

AUTO-R017 says spottor totals the active time of each spec, but spottor totals each human's time within the one spec it runs on, and nothing ties time to a rung.

**Overview.**

Active time is the sum of the periods in the activity log, where a **period** is a span in which a human was active (AUTO-D001).

AUTO-R017: "spottor SHALL total the active time of each spec from the activity log." `spottor stats active` prints each human's total from the log of the spec it runs on; its test is named `active_time_is_totalled_per_human`. There is no total across humans, and no total across specs.

AUTO-R017 cited AUTO-D013, which totalled per rung "the active time of the human", as SG-AUTO-06 drafted it. AUTO-D021 superseded it: spottor makes no report of cost by mode, so nothing ties time to a rung.

**Suggested:** human. It is what the code does, and with one human per spec it equals the spec's total; time per rung belongs to a study of cost, which AUTO-D021 leaves out of spottor.

**Why you:** it decides what the time measure of F46 reports, and rewording a requirement is yours to approve.

**Record.**

Listed by the fidelity review of the build (2026-11-25) under "Statements that claim more than their decisions" in `least-confident.md`. No brief was written for it. This spec has no activity log yet, so the report has never run on real periods here.

- **Refers to:** [AUTO-R017](../areas/AUTO.md#auto-r017) Active time; [AUTO-D013](../areas/AUTO.md#auto-d013) Whether spottor compares modes by their later cost (retired); [NEED-031](../needs.md#need-031) Time is measured, not estimated; [AUTO-D021](../areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode

- **Option** `human`: Reword AUTO-R017 to the active time of each human in a spec.
  - **Gains:** The statement matches the code and its test; nothing to build.
  - **Costs:** Time per rung stays unbuilt, so a study of cost has to split the time itself.
  - **Shape** (summary):

    ```text
    spottor SHALL total the active time of each human from the activity log of a spec.
    ```

- **Option** `rung`: Total active time per rung: the time of the periods in which writes of each mode were made, as SG-AUTO-06 drafted.
  - **Gains:** A study of cost can set time against modes, which F45 and F46 together ask for.
  - **Costs:** A period holds writes of several modes, so its time has to be split by a rule that is a guess; more code and a test; it reports by mode, which AUTO-D021 leaves out.
  - **Shape** (summary):

    ```text
    spottor stats active --by-rung
    mode                 active
    options:human_first  14h05m
    ```

- **Option** `spec`: Keep the wording, and add the spec's total, all humans together, to `stats active`.
  - **Gains:** The statement stays; a team sees one number for the spec beside each person's.
  - **Costs:** Two people working at once count the hour twice, or overlaps across humans have to be merged; one more line of output.
  - **Shape** (summary):

    ```text
    nikessel active 12h40m
    spec active 12h40m
    ```


- **Answer:** open

### <a id="auto-q006"></a>AUTO-Q006 How the risk binding and the rest of the setup are changed

> How should a human set which ceiling each risk gives, and change the setup after it is made?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

AUTO-R006 holds each write to the strictest ceiling, the risk binding included, but no command sets the binding. Nor does any command change the rest of the setup after `init`, though F8 asks that it change over time.

**Overview.**

The **risk binding** maps a level of risk to a **ceiling**, the highest rung a write may take; through it, a risky area or requirement gets a lower ceiling (AUTO-D012). AUTO-R006 holds: its tests write a binding into the files and see the ceiling fall.

`init` writes an empty binding and takes only `--default-mode` and `--ceiling`. After `init`, no command changes the binding, the spec's default or ceiling, the overrides by kind or by area, or the criticality: only a hand edit of `spec.json` or `area.json` does, which records no write and no mode. This spec sets no binding, so risk lowers no ceiling here.

It also touches AUTO-R008: an item written above a lowered ceiling is reported, but only a hand edit lowers one.

**Suggested:** setup. F8 asks for changes over time with their history, and a command can record each as a write held to its ceiling.

**Why you:** it adds a command, against CLI-D003's count of about twenty, and sets how the autonomy you allow is changed.

**Detail.**

**Scenario.** The area `STORE` proves critical (F8). nikessel wants `high` to cap at `options` and STORE's risk raised. With hand edits, both changes land with no record of who made them or at what mode, and nothing checks the file until the next run.

**What a hand edit skips.** The write record, the ceiling check on the change itself, and the dry run with a diff that every command gives.

**Record.**

Listed by the fidelity review of the build (2026-11-25) under "Decisions no code carries" in `least-confident.md`. No brief was written for it. F8 (2026-11-23) asked that the default and the level of any area be raised or lowered as the project goes on.

- **Refers to:** [AUTO-R006](../areas/AUTO.md#auto-r006) The strictest ceiling; [AUTO-D012](../areas/AUTO.md#auto-d012) What risk changes; [AUTO-D010](../areas/AUTO.md#auto-d010) What the autonomy setup holds; [AUTO-R008](../areas/AUTO.md#auto-r008) A lowered ceiling; [CLI-D003](../areas/CLI.md#cli-d003) How many commands spottor has, and how they are cut

- **Option** `hand`: Keep it to a hand edit of `spec.json`, and say so in the guide and in AUTO-D012's context.
  - **Gains:** No command to build or name; the format is plain JSON that a human can read and edit.
  - **Costs:** Changes to how far the agent may go leave no write record and no mode, against F8; a typo is caught only on the next run.
  - **Shape** (summary):

    ```json
    "risk_binding": {"high": "options", "critical": "facts_only"}   // edited by hand
    ```

- **Option** `init`: `init` takes the binding, the criticality and the overrides as flags; later changes stay hand edits.
  - **Gains:** The whole setup can be given at the start, which F1 asks for, with little to build.
  - **Costs:** Nothing changes after the start with a record, so F8 is still unmet; `init` grows several flags.
  - **Shape** (summary):

    ```text
    spottor init --default-mode options:human_first --ceiling autonomous --risk-binding high=options
    ```

- **Option** `setup`: A `spottor setup` command that changes the binding, ceilings, defaults and criticality after `init`, each change recorded as a write with its mode.
  - **Gains:** Every change of autonomy has a record and a mode, as F8 asks; the dry run and the checks of other writes apply.
  - **Costs:** One more command, against about twenty; a write to the setup needs its own ceiling rule, since it can raise the ceiling it is held to.
  - **Shape** (summary):

    ```text
    spottor setup --risk-binding high=options --area STORE --ceiling recommend
    ```


- **Answer:** open

## Retired

- <a id="auto-r010"></a>AUTO-R010 What each mode later cost: retired 2026-11-30 (no report of cost by mode (AUTO-D021))
- <a id="auto-r011"></a>AUTO-R011 The code mode: retired 2026-11-26 (superseded by [AUTO-R020](../areas/AUTO.md#auto-r020) The mode of each piece of code)
- <a id="auto-r023"></a>AUTO-R023 Code in the totals of modes: retired 2026-11-30 (no report of cost by mode (AUTO-D021))
- <a id="auto-d007"></a>AUTO-D007 Which rungs a mode is made of: retired 2026-12-02 (superseded by [AUTO-D023](../areas/AUTO.md#auto-d023) What a mode records)
- <a id="auto-d008"></a>AUTO-D008 What carries a mode, and who is recorded beside it: retired 2026-11-26 (split into AUTO-D017 and AUTO-D018)
- <a id="auto-d009"></a>AUTO-D009 Code carries its mode for each requirement: retired 2026-11-26 (superseded by [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded)
- <a id="auto-d013"></a>AUTO-D013 Whether spottor compares modes by their later cost: retired 2026-11-30 (superseded by [AUTO-D021](../areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode)
- <a id="auto-d014"></a>AUTO-D014 How the agent disagrees, and how check-ins are kept: retired 2026-11-26 (split into AUTO-D019 and AUTO-D020)
- <a id="auto-q001"></a>AUTO-Q001 Where a write of unknown mode stands against a ceiling: retired 2026-11-30 (answered)
