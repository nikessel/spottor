# REVIEW: Review

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What brings an item back for review: a changed revision, a fallen grade or an event that fires; waits, chains, backstops and when an item is due.

- **Risk:** low
- **May depend on:** [MODEL](../areas/MODEL.md) Item model
- **Autonomy:** default options:human_first, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |
| [DIM-003](../needs.md#dim-003) Malformed files | excluded: The area reads and writes no files. Writes, locks and parsing belong to the area that stores the spec, which answers this dimension once it exists; until then the area is outside it. |

## Requirements

### <a id="review-r001"></a>REVIEW-R001 A changed citation is due

> WHEN an item gets a new revision, spottor SHALL make each item that cites it due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 reviewed at options:human_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (Revisions change in spec files between runs, which the compiler cannot see.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [REVIEW-D004](../areas/REVIEW.md#review-d004) What brings an item back
- **Terms:** `cite`, `due`, `review`, `revision`, `spottor`
- **Implemented in:** `src/review/due.rs::link_cause` (autonomous), `src/review/due.rs::causes` (autonomous), `src/review/due.rs::due` (autonomous), `src/review/checks.rs::due_items` (autonomous), `src/store/load.rs::report_markdown` (autonomous), `src/review/change.rs::review_item` (autonomous), `src/review/due.rs::pinned` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_changed_citation_makes_the_citing_item_due` (autonomous), test: `tests/review.rs::a_changed_term_makes_each_item_using_it_due` (autonomous), test: `tests/review.rs::a_spec_whose_pins_are_current_has_nothing_due` (autonomous), test: `tests/commands.rs::an_edited_report_is_due_and_its_review_makes_each_citer_due` (autonomous), test: `tests/lang.rs::a_new_definition_makes_a_need_using_the_term_due` (autonomous)

### <a id="review-r002"></a>REVIEW-R002 A fallen grade is due

> WHEN the grade of an item falls, spottor SHALL make each item that cites it due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (Grades change in spec files between runs, which the compiler cannot see.)
- **Refines:** [NEED-008](../needs.md#need-008) A reader knows how far to trust each item
- **Cites:** [REVIEW-D004](../areas/REVIEW.md#review-d004) What brings an item back
- **Terms:** `cite`, `due`, `grade`, `review`, `spottor`
- **Implemented in:** `src/review/due.rs::link_cause` (autonomous), `src/model/grade.rs::<Assessment>::fell_from` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_fallen_grade_makes_the_citing_item_due` (autonomous), test: `tests/review.rs::a_risen_grade_is_a_new_revision_but_no_fall` (autonomous), test: `src/model/grade.rs::tests::a_fall_in_either_measure_is_a_fall` (autonomous), test: `tests/review.rs::a_citation_of_a_graded_item_that_pins_no_grade_is_due` (autonomous)

**Overview.**

A grade falls when its confidence falls, when its likelihood falls, or when its likelihood is taken away. Each link records the grade it was reviewed at.

### <a id="review-r003"></a>REVIEW-R003 Every grade comes back

> spottor SHALL hold a review point in each grade.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D005](../areas/REVIEW.md#review-d005) Every grade has a review point
- **Terms:** `grade`, `review`, `spottor`
- **Implemented in:** `src/model/grade.rs::Grade` (autonomous), `src/review/due.rs::causes` (autonomous)
- **Enforced in:** construction: `src/model/grade.rs::Grade` (autonomous), test: `tests/review.rs::a_grade_does_not_load_without_its_review_point` (autonomous)

### <a id="review-r004"></a>REVIEW-R004 Every deferral comes back

> spottor SHALL hold in each deferral the point that brings its item back.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [REVIEW-D001](../areas/REVIEW.md#review-d001) What can be deferred; [REVIEW-D008](../areas/REVIEW.md#review-d008) Deferral and later are two things
- **Terms:** `deferral`, `spottor`
- **Implemented in:** `src/model/point.rs::Deferral` (autonomous)
- **Enforced in:** construction: `src/model/point.rs::Deferral` (autonomous), test: `tests/review.rs::a_deferral_does_not_load_without_its_point_or_its_reason` (autonomous)

**Overview.**

The point is a date or an event, and a chain of events ends in a backstop.

### <a id="review-r005"></a>REVIEW-R005 Every chain ends in a backstop

> IF a chain of events does not end in a backstop, THEN spottor SHALL report it at the level that the configuration sets.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (A chain is a property of the events of the whole spec, which no type can rule out.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D003](../areas/REVIEW.md#review-d003) Chains end in a backstop
- **Terms:** `backstop`, `event`, `spottor`
- **Implemented in:** `src/review/points.rs::<Clock<'a>>::ending` (autonomous), `src/review/checks.rs::chains_end_in_backstops` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_chain_without_a_backstop_is_reported` (autonomous), test: `tests/review.rs::a_cycle_of_events_is_reported_through_each_event` (autonomous), test: `tests/review.rs::a_chain_ends_at_the_review_point_of_the_grade_it_waits_on` (autonomous)

**Overview.**

A backstop is a date set for a choice, or a review on a schedule. The configuration sets whether the tool refuses such a chain or warns about it.

### <a id="review-r006"></a>REVIEW-R006 Weak grounds wait or say why

> IF an item rests on weak grounds with no wait and no reason, THEN spottor SHALL report it at the level the configuration sets.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (Grounds grow weak in spec files between runs, which the compiler cannot see.)
- **Refines:** [NEED-009](../needs.md#need-009) A commitment is never on unstated weak grounds
- **Cites:** [REVIEW-D006](../areas/REVIEW.md#review-d006) Weak grounds wait or say why; [REVIEW-D010](../areas/REVIEW.md#review-d010) The kinds of grounds
- **Terms:** `grounds`, `rest`, `spottor`
- **Implemented in:** `src/review/weak.rs::unexplained` (autonomous), `src/review/checks.rs::weak_grounds` (autonomous), `src/review/config.rs::ReviewSection` (autonomous)
- **Enforced in:** test: `tests/review.rs::weak_grounds_wait_or_say_why` (autonomous), test: `tests/review.rs::the_configuration_sets_where_grounds_turn_weak_and_their_level` (autonomous)

**Overview.**

Grounds are weak when a grade that the item rests on is below the level that the configuration sets. The wait is an event on which that grade comes to the level, and its backstop is the review point of the cited item.

### <a id="review-r007"></a>REVIEW-R007 A deferral comes back

> WHEN a deferral reaches its point, spottor SHALL make its item due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D015](../areas/REVIEW.md#review-d015) A deferral that comes back makes the item due
- **Terms:** `deferral`, `due`, `review`, `spottor`
- **Implemented in:** `src/review/due.rs::causes` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_deferral_that_came_back_makes_its_item_due_until_acted_on` (autonomous), test: `tests/review.rs::deferring_a_due_review_is_recorded_in_the_item_and_snoozes_it` (autonomous)

### <a id="review-r008"></a>REVIEW-R008 A deferred act holds back its warnings

> WHILE an act of an item is deferred, spottor SHALL hold back the warnings about that act.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [REVIEW-D016](../areas/REVIEW.md#review-d016) A deferred act holds back its warnings
- **Terms:** `defer`, `spottor`
- **Implemented in:** `src/review/deferral.rs::held_back` (autonomous), `src/review/deferral.rs::deferred` (autonomous), `src/diag/registry.rs::<Registry>::run` (autonomous), `src/diag/mod.rs::<Diagnostic>::about` (autonomous), `src/auto/checks.rs::above_ceiling` (autonomous), `src/lang/check.rs::term_records` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_deferred_act_holds_back_its_warnings_and_no_other` (autonomous), test: `tests/lang.rs::a_new_definition_makes_each_item_using_the_term_due` (autonomous), test: `tests/auto.rs::an_item_written_above_a_lowered_ceiling_is_reported_until_reviewed` (autonomous)

### <a id="review-r009"></a>REVIEW-R009 A fired event brings its waits back

> WHEN a named event fires, spottor SHALL make each item that waits on it due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D002](../areas/REVIEW.md#review-d002) One kind of event; [REVIEW-D009](../areas/REVIEW.md#review-d009) Which events exist
- **Terms:** `due`, `named event`, `review`, `spottor`
- **Implemented in:** `src/review/points.rs::<Clock<'a>>::happened` (autonomous), `src/review/change.rs::fire` (autonomous), `src/cli/commands/fire.rs::run` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_fired_event_brings_back_each_item_waiting_on_it` (autonomous), test: `tests/review.rs::defer_declares_a_named_event_and_fire_brings_its_waits_back` (autonomous)

### <a id="review-r010"></a>REVIEW-R010 A backstop fires at its date

> WHEN the date of a backstop passes, spottor SHALL fire its event.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D003](../areas/REVIEW.md#review-d003) Chains end in a backstop
- **Terms:** `backstop`, `event`, `spottor`
- **Implemented in:** `src/review/points.rs::<Clock<'a>>::bounds` (autonomous), `src/review/points.rs::<Clock<'a>>::came` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_backstop_fires_its_event_when_its_date_passes` (autonomous)

### <a id="review-r011"></a>REVIEW-R011 A reason in each deferral

> spottor SHALL hold a reason in each deferral.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [REVIEW-D017](../areas/REVIEW.md#review-d017) What a deferral records
- **Terms:** `deferral`, `spottor`
- **Implemented in:** `src/model/point.rs::Deferral` (autonomous), `src/review/change.rs::defer` (autonomous), `src/review/checks.rs::deferral_reasons` (autonomous), `src/review/checks.rs::one_sentence` (autonomous)
- **Enforced in:** construction: `src/model/point.rs::Deferral` (autonomous), construction: `src/model/text.rs::NonEmptyText` (autonomous), test: `tests/review.rs::a_deferral_does_not_load_without_its_point_or_its_reason` (autonomous)

### <a id="review-r012"></a>REVIEW-R012 Due items in the tally

> spottor SHALL count the due items in the tally of each check.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D018](../areas/REVIEW.md#review-d018) Due items and the gate
- **Terms:** `due`, `spottor`
- **Implemented in:** `src/diag/render.rs::<Tally>::of` (autonomous), `src/diag/render.rs::<Tally>::summary` (autonomous)
- **Enforced in:** test: `tests/review.rs::check_counts_due_items_in_its_tally_and_lists_them_alone_with_due` (autonomous)

### <a id="review-r013"></a>REVIEW-R013 A review records the revisions

> WHEN an author reviews an item, spottor SHALL record the current revision of each item that it cites.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link; [REVIEW-D012](../areas/REVIEW.md#review-d012) One review command
- **Terms:** `author`, `cite`, `review`, `revision`, `spottor`
- **Implemented in:** `src/review/change.rs::review` (autonomous), `src/review/change.rs::repin` (autonomous), `src/cli/commands/review.rs::run` (autonomous)
- **Enforced in:** test: `tests/review.rs::review_records_the_current_revision_of_each_citation_and_a_note` (autonomous), test: `tests/review.rs::review_only_one_link_leaves_the_others_due` (autonomous)

### <a id="review-r014"></a>REVIEW-R014 A rephrase is marked

> IF a cited item changed only in its wording, THEN spottor SHALL mark its due citations as rephrased.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [REVIEW-D011](../areas/REVIEW.md#review-d011) A rephrase brings citations back
- **Terms:** `citation`, `cite`, `due`, `spottor`
- **Implemented in:** `src/model/reviewlog.rs::<ReviewLog>::rephrased` (autonomous), `src/model/reviewlog.rs::<ReviewLog>::mark_rephrase` (autonomous), `src/review/due.rs::current` (autonomous), `src/cli/commands/amend.rs::mark_rephrase` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_rephrase_is_marked_on_the_due_citation` (autonomous), test: `src/model/reviewlog.rs::tests::a_chain_of_rephrases_leads_from_the_pin_to_now` (autonomous), test: `src/model/reviewlog.rs::tests::a_change_of_meaning_after_a_rephrase_is_no_rephrase` (autonomous), test: `tests/commands.rs::an_amendment_marked_as_wording_only_brings_its_citers_back_as_rephrased` (autonomous)

### <a id="review-r015"></a>REVIEW-R015 A default review point

> WHEN an author gives a grade with no review point, spottor SHALL set the point that the configuration gives for its confidence.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D013](../areas/REVIEW.md#review-d013) Review points come from the author or the configuration
- **Terms:** `author`, `confidence`, `grade`, `review`, `spottor`
- **Implemented in:** `src/review/config.rs::<ReviewSection>::default_point` (autonomous), `src/review/config.rs::<ReviewSection>::wait` (autonomous), `src/review/change.rs::set_grades` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_grade_given_with_no_review_point_gets_the_configured_one` (autonomous), test: `tests/review.rs::reviewing_a_grade_whose_point_came_moves_the_point_on` (autonomous), test: `src/review/config.rs::tests::a_kind_entry_beats_the_spec_entry_which_beats_the_built_in_wait` (autonomous), test: `tests/commands.rs::a_grade_given_with_no_review_point_gets_the_configured_one` (autonomous)

### <a id="review-r016"></a>REVIEW-R016 A deferred area defers its items

> WHILE an area is deferred, spottor SHALL hold each of its items deferred with it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [REVIEW-D014](../areas/REVIEW.md#review-d014) What can be deferred
- **Terms:** `defer`, `spottor`
- **Implemented in:** `src/review/deferral.rs::deferred` (autonomous), `src/review/deferral.rs::area_deferred` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_deferred_area_defers_each_of_its_items` (autonomous)

### <a id="review-r017"></a>REVIEW-R017 A snooze is recorded

> WHEN an author defers a due review, spottor SHALL record the deferral in the item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D014](../areas/REVIEW.md#review-d014) What can be deferred
- **Terms:** `author`, `defer`, `deferral`, `due`, `review`, `spottor`
- **Implemented in:** `src/review/change.rs::defer` (autonomous), `src/cli/commands/defer.rs::run` (autonomous)
- **Enforced in:** test: `tests/review.rs::deferring_a_due_review_is_recorded_in_the_item_and_snoozes_it` (autonomous)

### <a id="review-r018"></a>REVIEW-R018 A review joins the context

> WHEN a review is recorded, spottor SHALL add an entry for it to the context of the item.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [REVIEW-D019](../areas/REVIEW.md#review-d019) A person's review is recorded in the context
- **Terms:** `context`, `review`, `spottor`
- **Implemented in:** `src/review/change.rs::review_item` (autonomous), `src/cli/commands/review.rs::run` (autonomous)
- **Enforced in:** test: `tests/context.rs::a_persons_review_joins_the_context` (autonomous)

**Overview.**

The entry holds the person, the date, the outcome (agreed or changed) and a note.

### <a id="review-r019"></a>REVIEW-R019 A review only for the person acted for

> IF an agent records a review for a person it does not act for, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [REVIEW-D020](../areas/REVIEW.md#review-d020) The agent records the reviews a person gives
- **Terms:** `review`, `spottor`
- **Implemented in:** `src/review/change.rs::review_by` (autonomous)
- **Enforced in:** test: `tests/context.rs::an_agent_records_a_review_only_for_the_person_it_acts_for` (autonomous)

### <a id="review-r020"></a>REVIEW-R020 When a human last saw it

> spottor SHALL show, for each item, when a human last saw it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [REVIEW-D021](../areas/REVIEW.md#review-d021) When a human last saw an item
- **Terms:** `spottor`
- **Implemented in:** `src/review/context.rs::seen` (autonomous), `src/view/pages.rs::<Page<'a>>::core_facts` (autonomous), `src/view/show.rs::<Shown>::to_text` (autonomous)
- **Enforced in:** test: `tests/context.rs::show_says_when_a_human_last_saw_an_item_and_whether_an_agent_changed_it_since` (autonomous), test: `tests/context.rs::an_item_only_an_agent_wrote_alone_was_never_seen` (autonomous), test: `src/review/context.rs::tests::an_item_only_an_agent_wrote_alone_was_never_seen` (autonomous)

**Overview.**

Never, when no human has.

### <a id="review-r021"></a>REVIEW-R021 Changed since a human saw it

> spottor SHALL show whether an agent changed an item at autonomous after a human last saw it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [REVIEW-D021](../areas/REVIEW.md#review-d021) When a human last saw an item
- **Terms:** `spottor`
- **Implemented in:** `src/review/context.rs::seen` (autonomous)
- **Enforced in:** test: `tests/context.rs::show_says_when_a_human_last_saw_an_item_and_whether_an_agent_changed_it_since` (autonomous), test: `src/review/context.rs::tests::a_review_entry_shows_it_and_a_later_change_alone_is_marked` (autonomous)

### <a id="review-r022"></a>REVIEW-R022 A due context

> WHEN an item is rephrased, its anchored code changes, or an item its context references changes, spottor SHALL report its context as due.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [REVIEW-D022](../areas/REVIEW.md#review-d022) A context is checked again when what it explains changes
- **Terms:** `anchor`, `code`, `context`, `due`, `reference`, `spottor`
- **Implemented in:** `src/review/context.rs::due_reasons` (autonomous), `src/review/context.rs::context_due` (autonomous), `src/model/context.rs::code_pin` (autonomous)
- **Enforced in:** test: `tests/review.rs::a_context_is_due_once_its_item_is_rephrased_its_code_changes_or_a_reference_changes` (autonomous)

### <a id="review-r023"></a>REVIEW-R023 What a context explains

> WHEN a context is written or marked reviewed, spottor SHALL record what it now explains.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [REVIEW-D022](../areas/REVIEW.md#review-d022) A context is checked again when what it explains changes
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/cli/commands/context.rs::write_context` (autonomous), `src/model/context.rs::as_of_now` (autonomous)
- **Enforced in:** test: `tests/context.rs::marking_a_context_reviewed_records_what_it_explains_now` (autonomous), test: `tests/context.rs::context_is_written_on_command_keeps_the_revision_and_records_its_own_act` (autonomous)

**Overview.**

The revision of the item, a hash over its anchored code, and the revision of each item it references.

## Decisions

### <a id="review-d001"></a>REVIEW-D001 What can be deferred

> Most items can be deferred, for as long as the author says, and each deferral comes back at a date or on an event.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `author`, `defer`, `deferral`, `event`

**Overview.**

Ruled by nikessel in session 2, batches 4 to 6 (F40).

- **Option** `few`: Only some kinds can be deferred.
- **Option** `most`: Defer most things, never without a way back.

- **Chosen:** `most`. Because: Not all work can be done at once, and nothing deferred is to be forgotten.
- **Rejected:** `few`. Because: The work that gets deferred is of every kind, from parts of a model to design decisions.

### <a id="review-d002"></a>REVIEW-D002 One kind of event

> An event is one concept, reused wherever something waits.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at options:human_first by nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `event`

**Overview.**

Ruled by nikessel in session 2, batch 6. Which events exist is for the topic of grounds and staleness.

- **Option** `generic`: One kind of event for every wait.
- **Option** `per-use`: A kind of event for each use.

- **Chosen:** `generic`. Because: Waits on a report, on a grade or on an area being built then work the same way.
- **Rejected:** `per-use`. Because: Each wait then has its own rules.

### <a id="review-d003"></a>REVIEW-D003 Chains end in a backstop

> Events can form a chain with no cycle, and every chain ends in a backstop that fires by itself at a date.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at options:human_first by nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `backstop`, `event`

**Overview.**

Ruled by nikessel in session 2, batches 5 and 6. A backstop is a deadline or a review on a schedule. Deciding not to do the planned work fires the event too. Whether a chain with no backstop is refused or warned about is set in the configuration (F42).

- **Option** `backstop`: Every chain ends at a date.
- **Option** `date-each`: A date on every deferral.

- **Chosen:** `backstop`. Because: A deferral that waits on a report that nobody has to write then sits there for good.
- **Rejected:** `date-each`. Because: One backstop at the end of a chain serves every deferral that waits on it.

### <a id="review-d004"></a>REVIEW-D004 What brings an item back

> An item comes back for review when an item it cites changes, or when the grade of a cited item falls.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `cite`, `grade`, `review`

**Overview.**

Ruled by nikessel in session 2, batch 7. A grade falls when the confidence falls, the likelihood falls, or the likelihood is taken away. Each link records the grade it was reviewed at, outside the revision of its target.

- **Option** `confidence-first`: A fall of the grade as a whole, with confidence first.
- **Option** `either-falls`: A change, or a fall in either measure.
- **Option** `rise-too`: Any change of grade, up or down.

- **Chosen:** `either-falls`. Because: A few false alarms cost less than one review that is missed.
- **Rejected:** `confidence-first`. Because: More confidence then hides a fall in likelihood.
- **Rejected:** `rise-too`. Because: Growing more sure gives the items that rest on it no reason for a review.

### <a id="review-d005"></a>REVIEW-D005 Every grade has a review point

> Every grade comes back for review at a point, and the chain of that point ends at a date.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grade`, `review`

**Overview.**

Ruled by nikessel in session 2, batch 7.

- **Option** `below-high`: Only grades below high.
- **Option** `every`: A backstop for every grade.

- **Chosen:** `every`. Because: A sure report grows old too, and a review also asks whether an item is still of use, which keeps the spec small.
- **Rejected:** `below-high`. Because: A high grade that turned wrong then goes unseen.

### <a id="review-d006"></a>REVIEW-D006 Weak grounds wait or say why

> An item that rests on weak grounds waits for them to grow more sure, or records why it does not.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grounds`, `rest`

**Overview.**

Ruled by nikessel in session 2, batch 7. Whether it is refused or warned about, and which kinds it reaches, are set in the configuration, with a default (F42). The event is that a grade reaches a level, and its backstop is the review point of the cited item.

- **Option** `enforced`: Enforce it, with its reach and its weight set in the configuration.
- **Option** `guide`: Say it in the guide only.

- **Chosen:** `enforced`. Because: An option rejected for lack of confidence can win once the grounds grow more sure.
- **Rejected:** `guide`. Because: The one case that matters is then forgotten.

### <a id="review-d007"></a>REVIEW-D007 Code can start before the spec is settled

> Code can start on an area before a review of the spec, and spottor advises settling a requirement and its grounds first.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `code`, `grounds`, `review`, `spec`, `spottor`

**Overview.**

Ruled by nikessel in session 2, batch 6. This project specs this far ahead only because reference code exists and the aim is clear.

- **Option** `advise`: Advise, do not enforce.
- **Option** `gate`: Refuse code until a review of the spec.

- **Chosen:** `advise`. Because: A spec is a living document, and building shows what nobody foresaw.
- **Rejected:** `gate`. Because: Needs, areas and requirements change all the time in a project.

### <a id="review-d008"></a>REVIEW-D008 Deferral and later are two things

> Later is a state of an item that is not needed now, and a deferral waits on one act of an item in any state.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `deferral`

**Overview.**

Ruled by nikessel on 2026-11-25 (batch 12, question 1). Draft SG-GRND-07.

- **Option** `one`: One thing: a deferral moves the item to later.
- **Option** `only-deferral`: No later state.
- **Option** `two`: Two things: a state, and a wait on one act.

- **Chosen:** `two`. Because: Not wanted now and wanted but not done yet are different claims, and the second keeps an accepted item in force.
- **Rejected:** `one`. Because: An accepted requirement whose build waits would leave force.
- **Rejected:** `only-deferral`. Because: An item not wanted now would read as a proposal.

### <a id="review-d009"></a>REVIEW-D009 Which events exist

> A wait names what the tool sees in the spec, or a named event that an author fires by hand, with a backstop.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `backstop`, `named event`, `spec`, `tool`

**Overview.**

Ruled by nikessel on 2026-11-25 (batch 12, question 3). Each named event says how the author will know of it. Draft SG-GRND-09.

- **Option** `named`: Events in the spec, and named events fired by hand.
- **Option** `outside`: Events from git too.
- **Option** `spec-only`: Only what the tool sees in the spec.

- **Chosen:** `named`. Because: Many real triggers are things only a person knows of, and the backstop keeps a forgotten one from waiting for good.
- **Rejected:** `outside`. Because: It reads git refs on every run, and can be added later.
- **Rejected:** `spec-only`. Because: A wait on something only a person knows of would then have no name.

### <a id="review-d010"></a>REVIEW-D010 The kinds of grounds

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `rest`, `spec`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-GRND-01.

- **Option** `keep`: Keep measurements and waivers.
- **Option** `no-waivers`: Reports, assumptions and decisions; no measurements, no waivers.

<details><summary>The choice, which no human has seen yet</summary>

> An item rests on reports, assumptions, decisions and other items, and the spec has no measurements and no waivers.

- **Chosen:** `no-waivers`. Because: No item of the old spec used measurements or waivers, and a deferral of a build says what a waiver said.
- **Rejected:** `keep`. Because: Each adds a kind to learn and to check, with no item that needs it.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="review-d011"></a>REVIEW-D011 A rephrase brings citations back

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `cite`, `due`, `revision`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-GRND-03.

- **Option** `marked`: Bring citations back, marked as rephrased.
- **Option** `silent`: Bring nothing back on a rephrase.

<details><summary>The choice, which no human has seen yet</summary>

> A new revision brings back each citing item, and the due item says when only the wording changed.

- **Chosen:** `marked`. Because: The tool is unable to tell a rephrase from a new meaning, and the mark makes the review short.
- **Rejected:** `silent`. Because: A rephrase that changes the meaning would then pass unseen.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d012"></a>REVIEW-D012 One review command

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `rest`, `review`, `revision`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-GRND-04.

- **Option** `one`: One command for both acts of review.
- **Option** `two`: A command for each act, as the old tool had.

<details><summary>The choice, which no human has seen yet</summary>

> One review command records the revisions an item now rests on, its next review point and a note.

- **Chosen:** `one`. Because: An author who checked an item again has done one act, and two commands split it.
- **Rejected:** `two`. Because: The old tool showed that authors mixed the two up.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d013"></a>REVIEW-D013 Review points come from the author or the configuration

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `confidence`, `kind`, `review`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-GRND-05.

- **Option** `config`: A default point for each kind and confidence.
- **Option** `fixed`: One wait for every item.

<details><summary>The choice, which no human has seen yet</summary>

> The author sets each review point, and where none is given, the configuration gives one for the kind and its confidence.

- **Chosen:** `config`. Because: A lower confidence asks for a sooner review, and an author forgets to set one.
- **Rejected:** `fixed`. Because: A sure report and a guess would then come back at the same time.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d014"></a>REVIEW-D014 What can be deferred

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `defer`, `deferral`, `due`, `review`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-GRND-08.

- **Option** `all`: Items, areas and due reviews.
- **Option** `items`: Items only.

<details><summary>The choice, which no human has seen yet</summary>

> Any item, an area as a whole, and a due review can be deferred, and each deferral is recorded.

- **Chosen:** `all`. Because: A whole area often waits on another, and a review put off again and again then shows.
- **Rejected:** `items`. Because: The wait of an area would then be written into each of its items.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d015"></a>REVIEW-D015 A deferral that comes back makes the item due

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `defer`, `deferral`, `due`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-GRND-10.

- **Option** `due`: The item is due until someone acts.
- **Option** `once`: Report it once.

<details><summary>The choice, which no human has seen yet</summary>

> When a deferral reaches its point, its item is due until someone acts on it or defers it again.

- **Chosen:** `due`. Because: Due is how the spec already brings work back, and a report shown once is soon missed.
- **Rejected:** `once`. Because: A missed report then loses the wait.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="review-d016"></a>REVIEW-D016 A deferred act holds back its warnings

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `defer`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-GRND-11.

- **Option** `hide`: Hide the item until it comes back.
- **Option** `hold-back`: Hold back the warnings about the act that waits.
- **Option** `nothing`: Keep every warning.

<details><summary>The choice, which no human has seen yet</summary>

> While an act of an item is deferred, the warnings about that act are held back, and every other check holds.

- **Chosen:** `hold-back`. Because: Each such warning says what the deferral already records.
- **Rejected:** `hide`. Because: Work that is still wanted would then be out of sight.
- **Rejected:** `nothing`. Because: Warnings about planned work hide the ones that matter.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d017"></a>REVIEW-D017 What a deferral records

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `deferral`, `mode`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-GRND-12.

- **Option** `full`: The point, a reason, the mode and the author.
- **Option** `point`: The point only.

<details><summary>The choice, which no human has seen yet</summary>

> A deferral records its point, a reason of one sentence, and the mode and author of its write.

- **Chosen:** `full`. Because: A deferral is a choice, and the agent takes many of them.
- **Rejected:** `point`. Because: Nobody could later tell why it waits.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="review-d018"></a>REVIEW-D018 Due items and the gate

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `due`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-GRND-13.

- **Option** `error`: Due items fail every check.
- **Option** `warn`: Due items are warnings by default.

<details><summary>The choice, which no human has seen yet</summary>

> A check reports each due item as a warning, and the configuration sets whether it fails a gate.

- **Chosen:** `warn`. Because: An agent on its own then goes on until a human reviews.
- **Rejected:** `error`. Because: An agent on its own would then be blocked.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="review-d019"></a>REVIEW-D019 A person's review is recorded in the context

> An item is taken without a human until a person reviews it, and the person, date, outcome and note of the review join its context.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `context`, `review`

**Overview.**

The record of the agent's choice is `on_behalf`. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `clear`: Remove the record of the agent's choice when a person reviews it.
- **Option** `entry`: A review entry in the context, with the record of the agent's choice kept.
- **Option** `status`: A new state in the lifecycle.

- **Chosen:** `entry`. Because: Keeping the record lets the confidence of the agent be compared later with what the person found.
- **Rejected:** `clear`. Because: How sure the agent was would be lost.
- **Rejected:** `status`. Because: A review says who saw the item, not where it stands, so one lifecycle stays.

### <a id="review-d020"></a>REVIEW-D020 The agent records the reviews a person gives

> The agent records a review for a person who gives feedback on an item. A later change by the agent stays unreviewed until that person agrees.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `review`

**Overview.**

nikessel, round 2: it is the agent's job to mark an item reviewed when nikessel gives feedback on it; a later change by the agent is reviewed only once nikessel agrees to it. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `agent`: The agent records the review for the person it acts for.
- **Option** `person`: Only a command run by the person counts.
- **Option** `viewer`: The viewer records it when the person opens the item.

- **Chosen:** `agent`. Because: Feedback is given in the viewer and in conversation, where the person runs no command.
- **Rejected:** `person`. Because: Most feedback would go unrecorded, since the person rarely runs spottor.
- **Rejected:** `viewer`. Because: Opening is not reviewing, and the viewer keeps no state.

### <a id="review-d021"></a>REVIEW-D021 When a human last saw an item

> A human last saw an item at the latest write by a person, write by an agent below autonomous, or review by a person. If there is none, no human has seen it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `review`

**Overview.**

Never counts as the longest time ago. A later write by an agent at autonomous keeps the date and marks the item changed since (round 3, question 4). The viewer picks its default depth from this date: summary within 7 days, overview within 30, detail within 90, everything after that. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `opened`: The viewer also records each time a person opens an item.
- **Option** `recorded`: Recorded events only.
- **Option** `rung`: No date, only whether a human ever took part.

- **Chosen:** `recorded`. Because: Each one is in the spec, so every reader gets the same answer without state in a viewer.
- **Rejected:** `opened`. Because: It needs state in the viewer, and opening is not reading.
- **Rejected:** `rung`. Because: An item seen a year ago would show like one seen today.

### <a id="review-d022"></a>REVIEW-D022 A context is checked again when what it explains changes

> A context records the revision, the anchored code and the references it explains, and is due when one of them changes.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `anchor`, `code`, `context`, `due`, `reference`, `revision`

**Overview.**

nikessel, round 1: a change to the code or a rephrased item triggers another look at the context, to revise it and remove what no longer applies. The triggers were proposed by the agent and stood in rounds 2 and 3. A context write, or `spottor context ID --reviewed`, clears it. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

- **Option** `age`: A context is due again after a fixed time.
- **Option** `guide`: The guide asks the agent to keep context current, with no check.
- **Option** `pinned`: A pin of each, and a warning when one changes.

- **Chosen:** `pinned`. Because: Check finds a context that may no longer hold, the same way it finds a changed citation.
- **Rejected:** `age`. Because: It brings back contexts that still hold, and misses a change made the day after.
- **Rejected:** `guide`. Because: Nothing finds a context that was missed.

## Questions

### <a id="review-q001"></a>REVIEW-Q001 Due items from other areas

> Whether spottor keeps the due items of other areas from pulling an author out of the area they work on.

- **Status:** proposed since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Deferred:** decide until 2027-01-25: Deferred by nikessel on 2026-11-25, with no research, to a review, or sooner if the churn itself becomes the reminder.
- **Last write:** 2026-11-25 created at options:human_first by nikessel

**Overview.**

F44 in the findings. Deferred by nikessel on 2026-11-25, with no research, to a review on 2027-01-25, or sooner if the churn itself becomes the reminder. 0.6.0 has no date on a question, so the date is held here and in the findings.

- **Answer:** open
