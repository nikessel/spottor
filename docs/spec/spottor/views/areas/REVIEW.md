# REVIEW: Review

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What brings an item back for review: a changed revision, a fallen grade or an event that fires; waits, chains, backstops and when an item is due.

- **Risk:** low
- **May depend on:** [MODEL](../areas/MODEL.md) Item model
- **Autonomy:** default autonomous, ceiling autonomous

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
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (Revisions change in spec files between runs, which the compiler cannot see.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back
- **Terms:** `cite`, `due`, `review`, `revision`, `spottor`
- **Implemented in:** `src/review/due.rs::link_cause` (before:autonomous), `src/review/due.rs::causes` (before:autonomous), `src/review/due.rs::due` (before:autonomous), `src/review/checks.rs::due_items` (before:autonomous), `src/store/load.rs::report_markdown` (before:autonomous), `src/review/change.rs::review_item` (before:autonomous), `src/review/due.rs::pinned` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_changed_citation_makes_the_citing_item_due` (before:autonomous), test: `tests/review.rs::a_changed_term_makes_each_item_using_it_due` (before:autonomous), test: `tests/review.rs::a_spec_whose_pins_are_current_has_nothing_due` (before:autonomous), test: `tests/commands.rs::an_edited_report_is_due_and_its_review_makes_each_citer_due` (before:autonomous), test: `tests/lang.rs::a_new_definition_makes_a_need_using_the_term_due` (before:autonomous)

**Summary.**

A citation holds the revision it was last read at, so a change to what an item rests on cannot pass unseen (NEED-018).

**Overview.**

A **revision** is a hash of the fields that carry an item's meaning; a **due** item is listed for review until someone reads it again. Every link that pins a revision counts: parents, cited decisions, assumptions, reports and terms, a decision's grounds, a need's links to its groups. A report is also due for an edit of its markdown. A change marked as wording only is still due, marked (REVIEW-R014). The grade of an assumption or report is not part of its revision; a link pins it apart (REVIEW-R002).

- **Refers to:** [NEED-018](../needs.md#need-018) A citation stays correct; [REVIEW-R014](../areas/REVIEW.md#review-r014) A rephrase is marked; [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [REVIEW-R002](../areas/REVIEW.md#review-r002) A fallen grade is due

### <a id="review-r002"></a>REVIEW-R002 A fallen grade is due

> WHEN the grade of an item falls, spottor SHALL make each item that cites it due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (Grades change in spec files between runs, which the compiler cannot see.)
- **Refines:** [NEED-008](../needs.md#need-008) A reader knows how far to trust each item
- **Cites:** [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back
- **Terms:** `cite`, `due`, `grade`, `review`, `spottor`
- **Implemented in:** `src/review/due.rs::link_cause` (before:autonomous), `src/model/grade.rs::<Assessment>::fell_from` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_fallen_grade_makes_the_citing_item_due` (before:autonomous), test: `src/model/grade.rs::tests::a_fall_in_either_measure_is_a_fall` (before:autonomous), test: `tests/review.rs::a_citation_of_a_graded_item_that_pins_no_grade_is_due` (before:autonomous), test: `tests/review.rs::a_risen_grade_brings_nothing_back` (before:autonomous), test: `tests/review.rs::a_report_grade_is_not_part_of_its_revision` (before:autonomous)

**Summary.**

A grade can fall with no change to a claim's words; the link holds the grade it was read at, so a fall brings the citing item back (REVIEW-D004).

**Overview.**

A grade falls when its confidence falls, its likelihood falls, or its likelihood is taken away. Only assumptions and reports count: a fall in a delegated decision's grade or in a need's grade for a user group brings nothing back, which an open question asks about. A citation of a graded item that holds no grade is due as well, so that a review pins one.

The grade is not part of the item's revision, so a rise brings nothing back; a later fall is measured against the grade the link pinned, the one its citer read.

- **Refers to:** [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back

### <a id="review-r003"></a>REVIEW-R003 Every grade comes back

> spottor SHALL hold a review point in each grade.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** costly
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point
- **Terms:** `grade`, `review`, `spottor`
- **Implemented in:** `src/model/grade.rs::Grade` (before:autonomous), `src/review/due.rs::causes` (before:autonomous)
- **Enforced in:** construction: `src/model/grade.rs::Grade` (before:autonomous), test: `tests/review.rs::a_grade_does_not_load_without_its_review_point` (before:autonomous)

**Summary.**

A claim that no content can show false is found wrong only by reading it again; a grade with no review point would never come back (REVIEW-D005).

**Overview.**

Assumptions, reports and each link from a need to a user group hold a grade, and a grade cannot be built without its point. When the author names none, the configuration gives one, sooner for a lower confidence (REVIEW-R015).

- **Refers to:** [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point; [REVIEW-R015](../areas/REVIEW.md#review-r015) A default review point

### <a id="review-r004"></a>REVIEW-R004 Every deferral comes back

> spottor SHALL hold in each deferral the point that brings its item back.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** costly
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [REVIEW-D008](../areas/REVIEW.md#review-d008) How a deferral relates to the later state; [REVIEW-D024](../areas/REVIEW.md#review-d024) How long a deferral waits
- **Terms:** `deferral`, `spottor`
- **Implemented in:** `src/model/point.rs::Deferral` (before:autonomous)
- **Enforced in:** construction: `src/model/point.rs::Deferral` (before:autonomous), test: `tests/review.rs::a_deferral_does_not_load_without_its_point_or_its_reason` (before:autonomous)

**Summary.**

A deferral with no way back is a way to forget work, which REVIEW-D024 rules out.

**Overview.**

The point is a date or an event, and a chain of events ends in a backstop (REVIEW-R005). An item or an area holds at most one deferral per act, and `defer` replaces the one it had; an area's deferrals sit in its `area.json`. `defer` refuses a date in the past, a named event nobody declared, and a wait on the deferral's own return.

- **Refers to:** [REVIEW-D024](../areas/REVIEW.md#review-d024) How long a deferral waits; [REVIEW-R005](../areas/REVIEW.md#review-r005) Every chain ends in a backstop

### <a id="review-r005"></a>REVIEW-R005 Every chain ends in a backstop

> IF a chain of events does not end in a backstop, THEN spottor SHALL report it at the level that the configuration sets.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (A chain is a property of the events of the whole spec, which no type can rule out.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D025](../areas/REVIEW.md#review-d025) Where the bound of a wait sits; [REVIEW-D026](../areas/REVIEW.md#review-d026) What counts as a backstop at the end of a chain
- **Terms:** `backstop`, `event`, `spottor`
- **Implemented in:** `src/review/points.rs::<Clock<'a>>::ending` (before:autonomous), `src/review/checks.rs::chains_end_in_backstops` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_chain_without_a_backstop_is_reported` (before:autonomous), test: `tests/review.rs::a_cycle_of_events_is_reported_through_each_event` (before:autonomous), test: `tests/review.rs::a_chain_ends_at_the_review_point_of_the_grade_it_waits_on` (before:autonomous)

**Summary.**

An event can fail to come, and a chain that ends in no date leaves whatever waits on it waiting for good (REVIEW-D025).

**Overview.**

A chain is bounded when an event in it has a date: a named event's backstop; for an event on an item, that item's review points, deferrals and a spike's end. A cycle and an undeclared named event are reported with their cause. An event that names an item that does not exist is reported as a chain with no date, with no word that the item is missing, which an open question asks about.

- **Refers to:** [REVIEW-D025](../areas/REVIEW.md#review-d025) Where the bound of a wait sits; [REVIEW-D026](../areas/REVIEW.md#review-d026) What counts as a backstop at the end of a chain

### <a id="review-r006"></a>REVIEW-R006 Weak grounds wait or say why

> IF an item rests on weak grounds with no wait and no reason, THEN spottor SHALL report it at the level the configuration sets.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (Grounds grow weak in spec files between runs, which the compiler cannot see.)
- **Refines:** [NEED-009](../needs.md#need-009) A commitment is never on unstated weak grounds
- **Cites:** [REVIEW-D010](../areas/REVIEW.md#review-d010) Which kinds of grounds an item can rest on; [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds; [REVIEW-D028](../areas/REVIEW.md#review-d028) Which kinds the weak-grounds check covers
- **Terms:** `grounds`, `rest`, `spottor`
- **Implemented in:** `src/review/weak.rs::unexplained` (before:autonomous), `src/review/checks.rs::weak_grounds` (before:autonomous), `src/review/config.rs::ReviewSection` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::weak_grounds_wait_or_say_why` (before:autonomous), test: `tests/review.rs::the_configuration_sets_where_grounds_turn_weak_and_their_level` (before:autonomous)

**Summary.**

A choice made for lack of confidence can flip once its grounds grow more sure, and nothing else brings it back (REVIEW-D027).

**Overview.**

A ground is weak below `[review] weak_below` (medium by default). The wait is a deferral of the item until the ground's grade reaches that level, as `--until MODEL-A001:medium`; the reason is a sentence in the item's `review.weak_grounds`, keyed by the ground. Requirements and decisions are covered, fixed, where REVIEW-D028 set the kinds in the configuration; no command writes the reason. Two open questions ask about both. No ground in this spec is below medium.

- **Refers to:** [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds; [REVIEW-D028](../areas/REVIEW.md#review-d028) Which kinds the weak-grounds check covers

### <a id="review-r007"></a>REVIEW-R007 A deferral comes back

> WHEN a deferral reaches its point, spottor SHALL make its item due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back
- **Terms:** `deferral`, `due`, `review`, `spottor`
- **Implemented in:** `src/review/due.rs::causes` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_deferral_that_came_back_makes_its_item_due_until_acted_on` (before:autonomous), test: `tests/review.rs::deferring_a_due_review_is_recorded_in_the_item_and_snoozes_it` (before:autonomous)

**Summary.**

A deferral that came back has to be acted on; making its item due keeps it in every `check` until someone does (REVIEW-D015).

**Overview.**

A review clears it: it drops each deferral whose point has come, and any deferral of the review itself (a snooze). Deferring the act again replaces the deferral that came back, and doing the act removes it (REVIEW-R024). With `[review] escalate_after` set, one back for longer is an error (REVIEW-R025).

- **Refers to:** [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back; [REVIEW-R024](../areas/REVIEW.md#review-r024) Doing a deferred act ends its deferral; [REVIEW-R025](../areas/REVIEW.md#review-r025) A deferral back too long is an error

### <a id="review-r008"></a>REVIEW-R008 A deferred act holds back its warnings

> WHILE an act of an item is deferred, spottor SHALL hold back the warnings about that act.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [REVIEW-D016](../areas/REVIEW.md#review-d016) What check reports about an act while it is deferred
- **Terms:** `defer`, `spottor`
- **Implemented in:** `src/review/deferral.rs::held_back` (before:autonomous), `src/review/deferral.rs::deferred` (before:autonomous), `src/diag/registry.rs::<Registry>::run` (before:autonomous), `src/diag/mod.rs::<Diagnostic>::about` (before:autonomous), `src/auto/checks.rs::above_ceiling` (before:autonomous), `src/lang/check.rs::term_records` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_deferred_act_holds_back_its_warnings_and_no_other` (before:autonomous), test: `tests/lang.rs::a_new_definition_makes_each_item_using_the_term_due` (before:autonomous), test: `tests/auto.rs::an_item_written_above_a_lowered_ceiling_is_reported_until_reviewed` (before:autonomous)

**Summary.**

A warning about work planned for later says nothing new; holding it back keeps planned work from hiding the rest (REVIEW-D016).

**Overview.**

Only warnings about the deferred act are held back, whether the item's own act or its area's is deferred; errors always show, and a due item counts as a warning at any level. A due review, an item above its ceiling and a redefined term are about review; a requirement not built is about build. No diagnostic is about decide or refine, so deferring those holds nothing back.

- **Refers to:** [REVIEW-D016](../areas/REVIEW.md#review-d016) What check reports about an act while it is deferred

### <a id="review-r009"></a>REVIEW-R009 A fired event brings its waits back

> WHEN a named event fires, spottor SHALL make each item that waits on it due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D002](../areas/REVIEW.md#review-d002) Whether waits share one kind of event; [REVIEW-D009](../areas/REVIEW.md#review-d009) Which events a wait can name
- **Terms:** `due`, `named event`, `review`, `spottor`
- **Implemented in:** `src/review/points.rs::<Clock<'a>>::happened` (before:autonomous), `src/review/change.rs::fire` (before:autonomous), `src/cli/commands/fire.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_fired_event_brings_back_each_item_waiting_on_it` (before:autonomous), test: `tests/review.rs::defer_declares_a_named_event_and_fire_brings_its_waits_back` (before:autonomous)

**Summary.**

A named event is a trigger only a person sees; firing it by hand is how spottor learns that it came (REVIEW-D009).

**Overview.**

`defer` or `review` with `--know` and `--backstop` declares a named event in `spec.json`; `spottor fire NAME` records the day it fired. A wait on it comes back, through a chain too. No command or view lists the named events not yet fired.

**Detail.**

```json
"events": {"second-user": {"how_you_will_know": "A second user opens an issue.",
                           "backstop": "2027-06-01", "fired": "2027-02-01"}}
```

- **Refers to:** [REVIEW-D009](../areas/REVIEW.md#review-d009) Which events a wait can name; [REVIEW-D002](../areas/REVIEW.md#review-d002) Whether waits share one kind of event

### <a id="review-r010"></a>REVIEW-R010 A backstop fires at its date

> WHEN the date of a backstop passes, spottor SHALL fire its event.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D026](../areas/REVIEW.md#review-d026) What counts as a backstop at the end of a chain
- **Terms:** `backstop`, `event`, `spottor`
- **Implemented in:** `src/review/points.rs::<Clock<'a>>::bounds` (before:autonomous), `src/review/points.rs::<Clock<'a>>::came` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_backstop_fires_its_event_when_its_date_passes` (before:autonomous)

**Summary.**

A backstop is sure to fire only if spottor fires it without being told; otherwise a forgotten event waits for good (REVIEW-D026).

**Overview.**

An event comes when it happens, or when one of its bounds comes: a named event's backstop date; for an event on an item, that item's review points, deferrals and a spike's end, followed down the chain. A wait whose chain reaches a past date comes back, whatever became of the event.

- **Refers to:** [REVIEW-D026](../areas/REVIEW.md#review-d026) What counts as a backstop at the end of a chain; [REVIEW-R005](../areas/REVIEW.md#review-r005) Every chain ends in a backstop

### <a id="review-r011"></a>REVIEW-R011 A reason in each deferral

> spottor SHALL hold a reason in each deferral.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** construction; test (The type holds it in memory; this test proves that a file on disk without it does not load, which the compiler does not see.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [REVIEW-D017](../areas/REVIEW.md#review-d017) What a deferral records
- **Terms:** `deferral`, `spottor`
- **Implemented in:** `src/model/point.rs::Deferral` (before:autonomous), `src/review/change.rs::defer` (before:autonomous), `src/review/checks.rs::deferral_reasons` (before:autonomous), `src/review/checks.rs::one_sentence` (before:autonomous)
- **Enforced in:** construction: `src/model/point.rs::Deferral` (before:autonomous), construction: `src/model/text.rs::NonEmptyText` (before:autonomous), test: `tests/review.rs::a_deferral_does_not_load_without_its_point_or_its_reason` (before:autonomous)

**Summary.**

Whoever meets a deferral later needs to know why the work waits, to judge whether the wait still makes sense (REVIEW-D017).

**Overview.**

`defer` refuses a reason that is empty or not one sentence; a hand edit that leaves such a reason is reported as `R004 deferral-reason`. The mode and the author of the deferral are in its write, not in the deferral.

- **Refers to:** [REVIEW-D017](../areas/REVIEW.md#review-d017) What a deferral records

### <a id="review-r012"></a>REVIEW-R012 Due items in the tally

> spottor SHALL count the due items in the tally of each check.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D018](../areas/REVIEW.md#review-d018) How due items weigh on a check
- **Terms:** `due`, `spottor`
- **Implemented in:** `src/diag/render.rs::<Tally>::of` (before:autonomous), `src/diag/render.rs::<Tally>::summary` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::check_counts_due_items_in_its_tally_and_lists_them_alone_with_due` (before:autonomous)

**Summary.**

A reader of `check` sees at once how many items wait for review, even when warnings are many.

**Overview.**

The last line reads `2 errors, 5 warnings, 3 due for review`, and leaves the due part out when none is due. A due item is counted once, however many causes it has, and also among the warnings or errors at its level. An item whose review is snoozed, or whose level is `allow`, is not counted. `check --due` lists the due items alone.

- **Refers to:** [REVIEW-D018](../areas/REVIEW.md#review-d018) How due items weigh on a check

### <a id="review-r013"></a>REVIEW-R013 A review records the revisions

> WHEN an author reviews an item, spottor SHALL record the current revision of each item that it cites.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link; [REVIEW-D012](../areas/REVIEW.md#review-d012) How many commands record a review
- **Terms:** `author`, `cite`, `review`, `revision`, `spottor`
- **Implemented in:** `src/review/change.rs::review` (before:autonomous), `src/review/change.rs::repin` (before:autonomous), `src/cli/commands/review.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::review_records_the_current_revision_of_each_citation_and_a_note` (before:autonomous), test: `tests/review.rs::review_only_one_link_leaves_the_others_due` (before:autonomous)

**Summary.**

Recording the revisions a review read is what stops the reviewed item's citations from being due.

**Overview.**

`spottor review ID` pins every link that holds a revision: parents, cited decisions, assumptions and reports (with their grade), terms, and a need's links to its groups. `--only LINK` pins one and leaves the rest due. A link whose target is gone is left as it is, and reported as a broken link. A review of a report also records its markdown as it stands.

- **Refers to:** [REVIEW-D012](../areas/REVIEW.md#review-d012) How many commands record a review; [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link

### <a id="review-r014"></a>REVIEW-R014 A rephrase is marked

> IF a cited item changed only in its wording, THEN spottor SHALL mark its due citations as rephrased.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [REVIEW-D011](../areas/REVIEW.md#review-d011) Whether a rephrase brings citing items back
- **Terms:** `citation`, `cite`, `due`, `spottor`
- **Implemented in:** `src/model/reviewlog.rs::<ReviewLog>::rephrased` (before:autonomous), `src/model/reviewlog.rs::<ReviewLog>::mark_rephrase` (before:autonomous), `src/review/due.rs::current` (before:autonomous), `src/cli/commands/amend.rs::mark_rephrase` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_rephrase_is_marked_on_the_due_citation` (before:autonomous), test: `src/model/reviewlog.rs::tests::a_chain_of_rephrases_leads_from_the_pin_to_now` (before:autonomous), test: `src/model/reviewlog.rs::tests::a_change_of_meaning_after_a_rephrase_is_no_rephrase` (before:autonomous), test: `tests/commands.rs::an_amendment_marked_as_wording_only_brings_its_citers_back_as_rephrased` (before:autonomous)

**Summary.**

A change of wording still brings citing items back (REVIEW-D011), marked, so the reviewer knows a quick read will do.

**Overview.**

The author marks an amendment as wording only with `spottor amend ID --wording-only`, and the item records the step from its old revision to its new one. A due citation reads "MODEL-D009 was rephrased (wording only)" when a chain of such steps leads from the pinned revision to the current one. A change of meaning anywhere in the chain drops the mark. spottor trusts the author's mark: it cannot tell wording from meaning.

**Record.**

F18 (2026-11-23) left open whether items citing a rephrased item are told. `--wording-only` was the lead's choice while building: the statement had no way to mark a rephrase but a hand edit, and CLI-D009 keeps one command for rewording (`least-confident.md`).

- **Refers to:** [REVIEW-D011](../areas/REVIEW.md#review-d011) Whether a rephrase brings citing items back; [CLI-D009](../areas/CLI.md#cli-d009) The name of the command that rewords an item

### <a id="review-r015"></a>REVIEW-R015 A default review point

> WHEN an author gives a grade with no review point, spottor SHALL set the point that the configuration gives for its confidence.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D013](../areas/REVIEW.md#review-d013) Where review points come from
- **Terms:** `author`, `confidence`, `grade`, `review`, `spottor`
- **Implemented in:** `src/review/config.rs::<ReviewSection>::default_point` (before:autonomous), `src/review/config.rs::<ReviewSection>::wait` (before:autonomous), `src/review/change.rs::set_grades` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_grade_given_with_no_review_point_gets_the_configured_one` (before:autonomous), test: `tests/review.rs::reviewing_a_grade_whose_point_came_moves_the_point_on` (before:autonomous), test: `src/review/config.rs::tests::a_kind_entry_beats_the_spec_entry_which_beats_the_built_in_wait` (before:autonomous), test: `tests/commands.rs::a_grade_given_with_no_review_point_gets_the_configured_one` (before:autonomous)

**Summary.**

Authors forget review points, and a grade with none would never come back; the configuration gives one, sooner for a lower confidence.

**Overview.**

The wait comes from the kind's entry in `[review.kinds]`, else `[review.points]`, else the built-in waits: 2, 4, 12, 26 and 52 weeks from very low to very high, counted from the day of the write. It also applies when a review finds that a grade's point has come and names no new one. The statement names only the confidence; the kind is used too (REVIEW-D013). A need holds one grade per group link, so `review --grade` is refused there; each link is graded with `link`.

- **Refers to:** [REVIEW-D013](../areas/REVIEW.md#review-d013) Where review points come from; [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point

### <a id="review-r016"></a>REVIEW-R016 A deferred area defers its items

> WHILE an area is deferred, spottor SHALL hold each of its items deferred with it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-019](../needs.md#need-019) The spec holds what matters now, without losing what came before
- **Cites:** [REVIEW-D014](../areas/REVIEW.md#review-d014) What a deferral can apply to
- **Terms:** `defer`, `spottor`
- **Implemented in:** `src/review/deferral.rs::deferred` (before:autonomous), `src/review/deferral.rs::area_deferred` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_deferred_area_defers_each_of_its_items` (before:autonomous)

**Summary.**

An area often waits as a whole; holding its items deferred with it saves writing one wait into every item (REVIEW-D014).

**Overview.**

An act of an item is deferred while its own deferral of that act has not come back, or its area's has not. Items added to the area after the deferral wait with it. A deferral of one act (build) defers no other (review). The area itself comes due when its deferral comes back, not each item, and `spottor review AREA` clears it.

**Detail.**

```text
spottor defer VIEW --act build --until STORE:built --reason "The views wait on the store's layout."
```

The deferral is kept in the area's `area.json`, in `deferrals`, with the same shape as an item's.

- **Refers to:** [REVIEW-D014](../areas/REVIEW.md#review-d014) What a deferral can apply to; [REVIEW-R008](../areas/REVIEW.md#review-r008) A deferred act holds back its warnings

### <a id="review-r017"></a>REVIEW-R017 A snooze is recorded

> WHEN an author defers a due review, spottor SHALL record the deferral in the item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D014](../areas/REVIEW.md#review-d014) What a deferral can apply to
- **Terms:** `author`, `defer`, `deferral`, `due`, `review`, `spottor`
- **Implemented in:** `src/review/change.rs::defer` (before:autonomous), `src/cli/commands/defer.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::deferring_a_due_review_is_recorded_in_the_item_and_snoozes_it` (before:autonomous)

**Summary.**

Putting off a due review is the most common deferral; recording it keeps a review put off again and again from vanishing (REVIEW-D014).

**Overview.**

`spottor defer ID --act review --until POINT --reason SENTENCE` adds a deferral of the review to the item, and holds back its due warning until the point comes, at any level. A later review clears it. The item holds one deferral per act, so a second snooze replaces the first: how often a review was put off shows only in the item's `deferred` writes, which do not name the act, and in git. `defer` takes a review that is not yet due as well.

- **Refers to:** [REVIEW-D014](../areas/REVIEW.md#review-d014) What a deferral can apply to; [REVIEW-R008](../areas/REVIEW.md#review-r008) A deferred act holds back its warnings

### <a id="review-r018"></a>REVIEW-R018 A review joins the context

> WHEN a review is recorded, spottor SHALL add an entry for it to the context of the item.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [REVIEW-D030](../areas/REVIEW.md#review-d030) How a person's review of an item is held
- **Terms:** `context`, `review`, `spottor`
- **Implemented in:** `src/review/change.rs::review_item` (before:autonomous), `src/cli/commands/review.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::a_persons_review_joins_the_context` (before:autonomous)

**Summary.**

A person's feedback is what ends an item being taken without a human (REVIEW-D029); keeping it in the context puts it where a reader looks.

**Overview.**

`spottor review ID --outcome agreed\|changed --note TEXT` adds the date, the person, the outcome and the note to `context.reviews`. The note may be left out, although REVIEW-D030 names it. A review without `--outcome`, an author's check that the links still hold, keeps its note in the item's review notes, outside the context. An area takes no entry.

**Detail.**

```json
"context": {"reviews": [{"date": "2026-11-26", "by": "nikessel", "outcome": "changed",
                         "note": "Options shown with the agent's choice; nikessel chose code."}]}
```

- **Refers to:** [REVIEW-D030](../areas/REVIEW.md#review-d030) How a person's review of an item is held; [REVIEW-D020](../areas/REVIEW.md#review-d020) Who records the review a person gives

### <a id="review-r019"></a>REVIEW-R019 A review only for the person acted for

> IF an agent records a review for a person it does not act for, THEN spottor SHALL refuse the write.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [REVIEW-D020](../areas/REVIEW.md#review-d020) Who records the review a person gives
- **Terms:** `review`, `spottor`
- **Implemented in:** `src/review/change.rs::review_by` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::an_agent_records_a_review_only_for_the_person_it_acts_for` (before:autonomous)

**Summary.**

An agent records reviews for the person it works for (REVIEW-D020); refusing any other keeps it from claiming that someone else has seen an item.

**Overview.**

The person is taken from the write's author: an agent records a review only for the human it acts for (`--for`), and a person only for themselves. `--by` names the person and has to match; without it, that person is used. Nothing checks that the person gave the feedback: the entry rests on the agent's word.

- **Refers to:** [REVIEW-D020](../areas/REVIEW.md#review-d020) Who records the review a person gives; [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode

### <a id="review-r020"></a>REVIEW-R020 When a human last saw it

> spottor SHALL show, for each item, when a human last saw it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item
- **Terms:** `spottor`
- **Implemented in:** `src/review/context.rs::seen` (before:autonomous), `src/view/pages.rs::<Page<'a>>::core_facts` (before:autonomous), `src/view/show.rs::<Shown>::to_text` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::show_says_when_a_human_last_saw_an_item_and_whether_an_agent_changed_it_since` (before:autonomous), test: `tests/context.rs::an_item_only_an_agent_wrote_alone_was_never_seen` (before:autonomous), test: `src/review/context.rs::tests::an_item_only_an_agent_wrote_alone_was_never_seen` (before:autonomous)

**Summary.**

How much context the viewer and the agent show depends on how long ago a human last saw an item (REVIEW-D031), so spottor shows that date.

**Overview.**

`show` prints `last seen by a human DATE` or `never seen by a human`, and each item's page in the views prints the same date. The date is the latest write by a person, write by an agent below `autonomous`, or review entry by a person; the `reviewed` write that recorded an entry counts at any mode. spottor picks no depth from the date (VIEW-D008).

- **Refers to:** [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [VIEW-D008](../areas/VIEW.md#view-d008) How deep a context is shown, and who picks

### <a id="review-r021"></a>REVIEW-R021 Changed since a human saw it

> spottor SHALL show whether an agent changed an item at autonomous after a human last saw it.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built
- **Cites:** [REVIEW-D032](../areas/REVIEW.md#review-d032) How a change by the agent alone after a human saw an item counts
- **Terms:** `spottor`
- **Implemented in:** `src/review/context.rs::seen` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::show_says_when_a_human_last_saw_an_item_and_whether_an_agent_changed_it_since` (before:autonomous), test: `src/review/context.rs::tests::a_review_entry_shows_it_and_a_later_change_alone_is_marked` (before:autonomous)

**Summary.**

An agent may change an item alone after a human saw it; the date stays, so without a mark a reader would take the new version as seen.

**Overview.**

`show` and the views add `; an agent changed it alone since` to the date. Only a created or amended write by the agent at `autonomous` counts; its writes of context, links, status or reviews do not. A later write with a human, or a new review entry, clears the mark.

**Record.**

Round 3, question 4 of the design of context (2026-11-26) asked how such a change counts: the date stays and the item is marked; the item counts as never seen; or the date stays with no mark. nikessel chose the first, with the viewer showing such an item from `overview` at least.

- **Refers to:** [REVIEW-D032](../areas/REVIEW.md#review-d032) How a change by the agent alone after a human saw an item counts; [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first

### <a id="review-r022"></a>REVIEW-R022 A due context

> WHEN an item is rephrased, its anchored code changes, or an item its context references changes, spottor SHALL report its context as due.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [REVIEW-D022](../areas/REVIEW.md#review-d022) What brings a context back for another look
- **Terms:** `anchor`, `code`, `context`, `due`, `reference`, `spottor`
- **Implemented in:** `src/review/context.rs::due_reasons` (before:autonomous), `src/review/context.rs::context_due` (before:autonomous), `src/model/context.rs::code_pin` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::a_context_is_due_once_its_item_is_rephrased_its_code_changes_or_a_reference_changes` (before:autonomous)

**Summary.**

A context explains an item at one revision, with its code and the items it refers to; when any changes, it may no longer hold (REVIEW-D022).

**Overview.**

`check` reports R005 `context-due`, listing what changed: "the item was rephrased", "its anchored code changed", or "MODEL-D009 changed". The code part follows the hashes in `code.json`, so a code edit shows first as anchor drift, and makes the context due once `spottor anchor ID --review` records the new hash. A context never written through `spottor context` has no pins and is never due. Retired items are skipped.

**Detail.**

A code record is shared, so reviewing it for one requirement brings back the context of every requirement that names it. A reference to an item that is gone is reported as unknown (M017), not as due. A change to the context alone never makes it due.

- **Refers to:** [REVIEW-D022](../areas/REVIEW.md#review-d022) What brings a context back for another look; [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named; [REVIEW-R023](../areas/REVIEW.md#review-r023) What a context explains

### <a id="review-r023"></a>REVIEW-R023 What a context explains

> WHEN a context is written or marked reviewed, spottor SHALL record what it now explains.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [REVIEW-D022](../areas/REVIEW.md#review-d022) What brings a context back for another look
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/cli/commands/context.rs::write_context` (before:autonomous), `src/model/context.rs::as_of_now` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::marking_a_context_reviewed_records_what_it_explains_now` (before:autonomous), test: `tests/context.rs::context_is_written_on_command_keeps_the_revision_and_records_its_own_act` (before:autonomous)

**Summary.**

Recording what a context explained when it was written is what lets `check` find it due later (REVIEW-R022).

**Overview.**

A write through `spottor context`, or `spottor context ID --reviewed`, sets `as_of` to the item's revision and, for a requirement with anchors, a hash over the recorded hashes of its code; it pins each reference at its target's revision. `--reviewed` changes no text. Writing the options of a decision (`spottor options`) sets no pin. A retired item's context is refused.

**Detail.**

```json
"as_of": {"revision": "570f81435470", "code": "9c1e0a7d2b44"},
"refs": [{"item": "MODEL-D009", "revision": "b5ae72b91611"}]
```

- **Refers to:** [REVIEW-D022](../areas/REVIEW.md#review-d022) What brings a context back for another look; [REVIEW-R022](../areas/REVIEW.md#review-r022) A due context

### <a id="review-r024"></a>REVIEW-R024 Doing a deferred act ends its deferral

> WHEN a write does an act whose deferral came back, spottor SHALL remove that deferral.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back
- **Terms:** `deferral`, `spottor`
- **Implemented in:** `src/review/change.rs::clear_acted` (before:autonomous), `src/write/mod.rs::<Transaction<'a,Opened>>::apply` (before:autonomous)
- **Enforced in:** test: `tests/review.rs::deciding_or_refining_clears_the_deferral_of_it_that_came_back` (before:autonomous), test: `tests/anchor.rs::building_a_requirement_in_full_clears_the_build_deferral_that_came_back` (before:autonomous)

**Summary.**

A deferral that came back keeps its item due until someone acts on it (REVIEW-D015); doing the act is acting, so it ends the deferral as a review does.

**Overview.**

The acts and the writes that do them: `status`, or an amended decision or question, decides; a write that leaves a requirement built in full builds it, and its area once every requirement in force there is built; a requirement created or linked under a parent refines that parent. Only a deferral that came back goes; one still waiting stays. A review still drops every deferral that came back (REVIEW-R007), and `defer` replaces one.

The pass runs in the write transaction, over what the write touched, so every command gets it.

- **Refers to:** [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back; [REVIEW-R007](../areas/REVIEW.md#review-r007) A deferral comes back

### <a id="review-r025"></a>REVIEW-R025 A deferral back too long is an error

> WHERE the configuration sets a wait, spottor SHALL report as an error each deferral that came back at least that wait ago.

- **Status:** active since 2026-11-27
- **Last seen by a human:** never
- **Deferred:** build until 2027-01-25: The spec keeps no date for three kinds of event, and no ruling yet says it should.
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review
- **Cites:** [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back
- **Terms:** `deferral`, `spottor`
- **Implemented in:** `src/review/checks.rs::overdue_deferrals` (before:autonomous), `src/review/points.rs::<Came>::on` (before:autonomous), `src/review/points.rs::happened_on` (before:autonomous), `src/review/config.rs::ReviewSection` (before:autonomous)
- **Not built yet:** A deferral back by an event whose date the spec does not keep (a grade reached, an area built, another deferral gone) never turns into an error.
- **Enforced in:** test: `tests/review.rs::a_deferral_back_longer_than_escalate_after_is_an_error` (before:autonomous)

**Summary.**

REVIEW-D015 kept escalation as a setting, off by default: a deferral nobody acts on turns from a due warning into an error after a set time.

**Overview.**

`[review] escalate_after = "2w"` sets the wait and turns on `R006 deferral-overdue`, at `deny`: a deferral still there two weeks or more after it came back fails `check`. Left out, nothing turns, since an error would stop an agent working alone until a human acts. The day it came back is the date of its point, the day its named event was fired, or the day an item reached the state it waited on.

A deferral back by an event whose date the spec does not keep (a grade reached, an area built, another deferral gone) never turns.

- **Refers to:** [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back; [REVIEW-D018](../areas/REVIEW.md#review-d018) How due items weigh on a check

## Decisions

### <a id="review-d002"></a>REVIEW-D002 Whether waits share one kind of event

> An event is one concept, reused wherever something waits.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `event`

**Summary.**

Whether every wait in a spec uses a single kind of event, or each kind of wait has its own triggers. Deferrals, review points and grades all wait on something, and the answer sets how many rules an author learns.

**Overview.**

An **event** is something that happens in the spec, such as a report being written or an area being built, that brings back whatever waits on it. Waits come in several forms:
- a **deferral**: an act on an item waits (REVIEW-D023);
- a **review point**: a graded claim comes back to be read again (REVIEW-D005);
- an item on weak grounds waits for them to grow more sure (REVIEW-D027).

toulmin 0.6.0 had triggers per use: an assumption came back at a date, when a named spike concluded, or when a named need came into force; a question could wait on a spike. Nothing else waited.

It touches which events exist (REVIEW-D009), how a chain of them ends (REVIEW-D025, REVIEW-D026), and the command forms that name them.

**Detail.**

**Scenarios.**
- A decision waits on a report being written; an assumption's review point is the same report.
- An area's design waits on another area being built.
- A decision that rejected an option for lack of confidence waits on that ground's grade reaching high.

**Hard cases.**
- A trigger that makes sense for one wait only, such as a spike ending, which a review point would never use.
- An event that is itself a wait: "the deferral of X comes back".

**The two shapes:**

```text
one kind:   until = date | event      event = reaches | report_written | grade_reaches | area_built | ...
per use:    assumption.recheck = date | spike_concluded | need_in_force
            question.awaits    = spike
```

**Record.**

No batch put this as its own question. It came up in session 2, batch 6, question 1 (2026-11-25), on what can be deferred (REVIEW-D001). Which events exist was left for the topic of grounds and staleness, and became batch 12, question 3 (REVIEW-D009).

- **Refers to:** [REVIEW-D024](../areas/REVIEW.md#review-d024) How long a deferral waits; [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point; [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds; [REVIEW-D009](../areas/REVIEW.md#review-d009) Which events a wait can name; [REVIEW-D025](../areas/REVIEW.md#review-d025) Where the bound of a wait sits

**Question.** Do all waits in a spec share a single kind of event, or does each kind of wait have its own triggers?

- **Option** `generic`: A single kind of event, used by every wait: a deferral, a review point, a wait on a grade.
  - **Gains:** One list of events to learn, check and show; a new event serves every wait at once; events can chain, since a wait can itself be an event.
  - **Costs:** Some events make sense for few waits, and the list grows to cover all of them; a check of a chain has to handle every kind.
  - **Shape** (summary):

    ```text
    until = date | event        # the same field in a deferral and in a review point
    ```

- **Option** `per-use`: Each kind of wait has its own triggers, fitted to it: a review point has some, a deferral others.
  - **Gains:** Each wait offers only what makes sense for it, so an author cannot pick a trigger that never fits; each list stays short.
  - **Costs:** Several lists to learn; a trigger added for one wait is missing from the others; a chain across kinds of wait needs its own rules.
  - **Shape** (summary):

    ```text
    assumption.recheck = date | spike_concluded | need_in_force
    ```


- **Chosen:** `generic`. Because: Waits on a report, on a grade or on an area being built then work the same way. It came from the answer on what can be deferred, not from an option put to it.
- **Rejected:** `per-use`. Because: Each wait then has its own rules, and an author learns several lists where one would do.

### <a id="review-d004"></a>REVIEW-D004 Which changes to a cited item bring its citing items back

> An item comes back for review when an item it cites changes, or when the grade of a cited item falls.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `cite`, `grade`, `review`

**Summary.**

Which changes to an item bring back for review the items that cite it. A change of meaning has to; a grade that changes is the open part, since a grade can rise, fall, or do both at once.

**Overview.**

An item **cites** another when it rests on it: a requirement on a decision, a decision on a report. The link **pins** the target: it holds the target's **revision**, a hash of the fields that carry its meaning. When the revision moves, the citing item is **due**: brought back for review.

A **grade** says how sure the spec is of a claim. It has two measures, from the IPCC: a **confidence** (very low to very high) and, at high confidence or above, a **likelihood** (exceptionally unlikely to virtually certain). Assumptions and reports hold one.

The problem: a grade can rise (more sure), fall, or rise in one measure while it falls in the other. Each change is a reason to read the citing items again, or not.

It touches what a link holds (MODEL-D009), the waits on a grade (REVIEW-D027) and how often items come back.

**Detail.**

**Scenarios.**
- A report goes from medium to low confidence. A decision that rests on it may no longer hold.
- An assumption goes from high and likely to very high and about as likely as not. More confidence, less likelihood.
- A likelihood is taken away: the evidence no longer supports one.
- An assumption grows from low to high. A decision that rejected an option for lack of confidence might then choose it.

**Hard cases.**
- A change in both measures, in opposite ways: is that a fall?
- A rise that matters, as in the last scenario: either every citing item comes back, or only an item that waits on the rise (REVIEW-D027).

**What a link holds:**

```json
"cites": {"assumptions": {"MODEL-A001": {"revision": "a1b2c3d4e5f6",
                                         "grade": {"confidence": "high", "likelihood": "likely"}}}}
```

A rule of "due unless neither measure fell" is the same as either-falls, stated the other way.

**Record.**

Session 2, batch 7, question 4 (2026-11-25) asked whether a grade is part of an item's revision, so that a change to it brings back everything that cites it.

Question 5 of the same batch asked what counts as a fall when one measure rises and the other falls: either measure falls; grades ordered by confidence, then likelihood; or any change but a clean rise. EV-003, the briefing on the item model, describes links in the old tool as pinning their target.

Built in full on 2026-11-27, when nikessel asked for each ruling to be built (batch 1). Until then the grade was part of the revision of an assumption or report, so a rise also brought each citer back, against the ruling. The grade left the revision; the pins of this spec to the one assumption and six reports were moved to the new revisions once, as a change of format, not as reviews.

- **Refers to:** [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link; [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds; [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Quotes** [EV-003](../needs.md#ev-003) Briefing 2: the item model: "When the target changes, the link is stale and the citing item is due for review."

**Question.** Which changes to a cited item bring back for review the items that cite it?

- **Option** `confidence-first`: Grades are ordered by confidence, then by likelihood, and a citing item comes back only when the grade as a whole falls in that order.
  - **Gains:** One order for grades, easy to state and to sort by; fewer reviews when a grade moves both ways.
  - **Costs:** More confidence hides a fall in likelihood, though very sure that a claim is about as likely as not says more firmly that it may not hold.
  - **Shape** (summary):

    ```text
    due if (confidence, likelihood) < pinned (confidence, likelihood)
    ```

- **Option** `either-falls`: A citing item comes back when the cited item's revision moves, or when either measure of its grade falls: the confidence, the likelihood, or the likelihood taken away.
  - **Gains:** No fall in either measure goes unseen; each measure is its own claim, and a citing item may rest on either.
  - **Costs:** Some reviews bring nothing: a fall in likelihood beside a rise in confidence may leave the citing item as it was. A rise brings nothing back.
  - **Shape** (summary):

    ```text
    due if revision moved || confidence fell || likelihood fell || likelihood removed
    ```

- **Option** `rise-too`: Any change of grade, up or down, brings the citing items back, as a change of meaning does: the grade is part of the revision.
  - **Gains:** One rule and nothing to order; a decision that rejected an option for lack of confidence comes back by itself when the grounds rise.
  - **Costs:** Every rise brings back every citing item, most of which a surer ground does not change.
  - **Shape** (summary):

    ```text
    revision = hash(statement, grade, ...)   # any change of grade moves it
    ```


- **Chosen:** `either-falls`. Because: A few false alarms cost less than one review that is missed.
- **Rejected:** `confidence-first`. Because: More confidence then hides a fall in likelihood.
- **Rejected:** `rise-too`. Because: Growing more sure gives the items that rest on it no reason for a review. This option was put first, and a wait on a grade covers the one case where a rise matters.

### <a id="review-d005"></a>REVIEW-D005 Which grades have a review point

> Every grade comes back for review at a point, and the chain of that point ends at a date.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grade`, `review`

**Summary.**

Which graded claims come back for review after a while, whatever else happens. A claim about the world can turn false with no change in the repository, so only a review on a date or an event finds it. The question is which grades get one.

**Overview.**

A **grade** says how sure the spec is of a claim about the world: a confidence and, at high or above, a likelihood. Assumptions, reports and each link from a need to a user group hold one.

A **review point** is when a graded claim comes back to be read again: a date, or an event whose chain ends in a date (REVIEW-D026).

The problem (F36): drift is found by content or by time. Content is checked wherever it can be, on every run. A review point is for what no content can show false, such as "only one person uses spottor". A point costs a review; a missing point costs a claim that turned false and stays unseen.

It touches where points come from when the author gives none (REVIEW-D013), the wait on a grade that rises (REVIEW-D027), and how large the spec grows.

**Detail.**

**Scenarios.**
- An assumption at low confidence comes back in four weeks; the author finds more evidence and raises it.
- A report at very high confidence on a tool's behaviour: the tool ships a new version, and nothing in the repository changes.
- A report nobody cites any more: a review asks whether it is still of use, and it is retired.

**Hard cases.**
- A virtually certain claim. A review costs a little, often; no review costs a lot, rarely.
- A decision waits on an assumption's grade rising. If the assumption never comes back, the decision waits for good: its backstop is the assumption's own point.

**The shape:**

```json
"grade": {"confidence": "high", "likelihood": "likely", "review": {"date": "2027-05-25"}}
```

**Record.**

F36 (2026-11-24, session 2 check-in) set the split between drift by content and drift by time: a review date is for what no content can show false.

Session 2, batch 7, question 7 (2026-11-25) asked which grades get a review point, with three options: every grade; only grades below high; only where the author sets one. It came after nikessel asked how an item waiting on a grade to rise is kept from being forgotten.

- **Refers to:** [REVIEW-D026](../areas/REVIEW.md#review-d026) What counts as a backstop at the end of a chain; [REVIEW-D013](../areas/REVIEW.md#review-d013) Where review points come from; [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds

**Question.** Which grades come back for review at a point, whatever else happens?

- **Option** `author-sets`: A grade has a review point only where its author sets one.
  - **Gains:** The author, who knows the claim, decides whether it can drift; no review where none is needed, and no default to tune.
  - **Costs:** An author who forgets leaves a claim unread for good, which is the forgetting a review point exists to prevent.
  - **Shape** (summary):

    ```json
    "grade": {"confidence": "medium", "review": null}
    ```

- **Option** `below-high`: Only grades below high confidence have a review point; a high or very high grade stands until something else brings it back.
  - **Gains:** Reviews go to the claims most likely to be wrong; sure claims cost nothing to keep.
  - **Costs:** A high grade that turned wrong goes unseen, and nothing asks whether a sure report is still of use.
  - **Shape** (summary):

    ```json
    "grade": {"confidence": "high"}            # no review point
    ```

- **Option** `every`: Each grade holds a review point, and its chain ends at a date: an assumption, an active report, each link from a need to a group.
  - **Gains:** No claim goes unread for good; the review also asks whether an item is still of use, so the spec sheds what nobody needs; a wait on a rise is always bounded.
  - **Costs:** A review for every grade, high ones included; an author sets a long point for a sure claim, or takes the default.
  - **Shape** (summary):

    ```json
    "grade": {"confidence": "very_high", "review": {"date": "2027-11-25"}}
    ```


- **Chosen:** `every`. Because: A sure report grows old too, and a review also asks whether an item is still of use, which keeps the spec small.
- **Rejected:** `author-sets`. Because: It leaves each review to memory, which is the forgetting that review points exist to stop.
- **Rejected:** `below-high`. Because: A high grade that turned wrong then goes unseen.

### <a id="review-d007"></a>REVIEW-D007 Whether code can start before the spec is reviewed

> Code can start on an area before a review of the spec, and spottor advises settling a requirement and its grounds first.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `code`, `grounds`, `review`, `spec`, `spottor`

**Summary.**

Whether code on an area can start before the spec it builds on is reviewed. Code written to an unsettled spec may be wasted; a spec settled before any code misses what building shows.

**Overview.**

A **review** of the spec here means a person reading it and accepting it as the ground for code. An **area** is a part of the spec with its own items, built as a unit.

The problem: this project planned one review of the whole spec before any code (phase 2 of its plan). Code built to a spec that later changes is rework; a spec that waits for every part to be settled delays code that could already teach something. Requirements, needs and areas change as a project goes on: needs are found, areas come and go, requirements are added and deleted.

It touches deferral (REVIEW-D023): areas not yet reviewed wait on something, and the guide, which says how far to settle a requirement before building it.

**Detail.**

**Scenarios.**
- The store area is reviewed; the views area is not. May the store's code start?
- Code on an area finds that a requirement cannot be met as stated. The spec changes after the code started.
- An area's code is written, then its need is dropped.

**Hard cases.**
- A requirement that depends on another area's requirement, not yet reviewed.
- Reference code that already exists, as for this project, makes a full spec first cheaper than it would be from nothing.

**The shapes:**

```text
advise:     spottor guide build      # "settle a requirement and its grounds with reasonable confidence first"
area gate:  error: code anchored to VIEW-R004, whose area VIEW is not reviewed
whole gate: error: code anchored before the spec is reviewed
```

**Record.**

Session 2, batch 5, question 3 (2026-11-25) asked, beside what can be deferred, whether code may start on an area before the whole spec is reviewed, since the plan's phase 2 was one review of the whole spec before any code. It was left unanswered, and asked again as batch 6, question 1, the same day. F40 had noted that code often starts before the spec is finished.

- **Refers to:** [REVIEW-D023](../areas/REVIEW.md#review-d023) How much of a spec can be deferred

**Question.** Can code on an area start before the spec of the area is reviewed?

- **Option** `advise`: Code can start at any time; spottor advises, and does not enforce, that a requirement and what it depends on be settled with reasonable confidence first.
  - **Gains:** Building can show early what nobody foresaw, and the spec changes with it; nothing blocks a team that knows its aim.
  - **Costs:** Code can be written to a requirement that changes, and that code is rework; the advice holds only if it is read.
  - **Shape** (summary):

    ```text
    spottor guide build   # settle a requirement and its grounds first
    ```

- **Option** `area-gate`: Code can start on an area once it and the areas it depends on are reviewed; the other areas wait on deferrals.
  - **Gains:** Code starts early where the spec is settled, and an area is the unit that is built and reviewed.
  - **Costs:** An area waits on every area it depends on; a gate to check, and a review to record per area.
  - **Shape** (summary):

    ```text
    error: code anchored to VIEW-R004, whose area VIEW is not reviewed
    ```

- **Option** `gate`: No code until the whole spec is reviewed: spottor refuses code before a review of the spec.
  - **Gains:** No code is written to a spec that later changes; one clear line between spec and code.
  - **Costs:** The whole spec waits on its slowest part, and what only building shows comes late.
  - **Shape** (summary):

    ```text
    error: the spec is not reviewed; no code may be anchored yet
    ```


- **Chosen:** `advise`. Because: A spec is a living document, and building shows what nobody foresaw. This project wrote much of its spec before code only because reference code exists and the aim is clear.
- **Rejected:** `area-gate`. Because: It still blocks code, where spottor only advises on when to start it. This option was put first.
- **Rejected:** `gate`. Because: Needs, areas and requirements change all the time in a project, so a spec never stays reviewed as a whole.

### <a id="review-d008"></a>REVIEW-D008 How a deferral relates to the later state

> Later is a state of an item that is not needed now, and a deferral waits on one act of an item in any state.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `deferral`

**Summary.**

Whether putting an item off and marking it as wanted later are one thing or two. The lifecycle has a state for an item that is not wanted yet; a deferral makes an item wait. The answer decides whether a deferred item leaves its state.

**Overview.**

**Later** is one of the states of the one lifecycle that every item goes through (MODEL-D003): the item is wanted, but not yet, as a need's horizon was in toulmin 0.6.0. A **deferral** records that an act on an item waits until a point, a date or an event (REVIEW-D024).

The problem: different things wait. An answer to a question, a decision to be taken, a requirement to be built, a review that is due, the spec of a whole area. Some of these items are accepted and in force; some are not wanted yet at all.

It touches the lifecycle (MODEL-D003), what a deferral names (REVIEW-D014), what a deferred item holds back while it waits (REVIEW-D016), and the state that requirements count from when a check asks whether they are built.

**Detail.**

**Scenarios.**
- An accepted requirement whose build is put off until another area is built. Is it still in force?
- A need nobody wants yet, but that is likely to come: "a second user's needs".
- A decision whose answer waits on a report, while it is still proposed.

**Hard cases.**
- A deferred item that is also in the later state: two dates that say the same thing.
- A check that every accepted requirement is built: a requirement whose build waits should not fail it, nor stop being a requirement.

**The shapes:**

```text
one:            REVIEW-R004  state: later  (until: STORE:built)
two:            REVIEW-R004  state: accepted, deferrals: [{act: build, until: STORE:built}]
only deferral:  NEED-040     state: proposed, deferrals: [{act: decide, until: second-user}]
```

**Record.**

After REVIEW-D001, D002 and D003 and MODEL-D003, session 2, batch 12 (2026-11-25) asked what those rulings left open. Its question 1 asked whether a deferral and the later state are one thing or two, with three options: one thing, where deferring moves an item to later; two things, a state and a wait on one act; only deferral, with no later state. Draft SG-GRND-07 holds the same text.

Facts given with the batch: 0.6.0 gave every proposed item a date to come back four weeks after it was proposed, so every proposal was deferred by default; its needs carried a horizon.

- **Refers to:** [MODEL-D003](../areas/MODEL.md#model-d003) Whether every kind shares a lifecycle; [REVIEW-D023](../areas/REVIEW.md#review-d023) How much of a spec can be deferred; [REVIEW-D014](../areas/REVIEW.md#review-d014) What a deferral can apply to; [REVIEW-D016](../areas/REVIEW.md#review-d016) What check reports about an act while it is deferred

**Question.** Are a deferral and the later state of the lifecycle one thing or two?

- **Option** `one`: One thing: deferring an item moves it to the later state, and the date or event that brings it back is held beside the state.
  - **Gains:** One idea to learn; a deferred item reads as such from its state alone; no item is both later and deferred.
  - **Costs:** An accepted requirement whose build is put off leaves the accepted state while it waits, so it drops out of force.
  - **Shape** (summary):

    ```json
    {"state": {"later": {"until": {"date": "2027-02-01"}}}}
    ```

- **Option** `only-deferral`: Only deferral: no later state; an item not wanted yet is a proposal deferred to a point.
  - **Gains:** One idea and one fewer state; every wait names what brings it back.
  - **Costs:** An item not wanted yet reads as a proposal waiting for a choice, and a need's horizon has no place of its own.
  - **Shape** (summary):

    ```json
    {"state": "proposed", "deferrals": [{"act": "decide", "until": {"date": "2027-02-01"}}]}
    ```

- **Option** `two`: Two things: later is a state, for an item not wanted yet; a deferral is a wait on one act (decide, build, review, refine) of an item in any state.
  - **Gains:** An accepted requirement whose build waits stays accepted and in force; each act waits on its own point.
  - **Costs:** Two ideas to learn, and an item can be both later and deferred, which an author has to keep apart.
  - **Shape** (summary):

    ```json
    {"state": "active", "deferrals": [{"act": "build", "until": {"date": "2027-02-01"}, "reason": "..."}]}
    ```


- **Chosen:** `two`. Because: Not wanted yet and wanted but not done are different claims, and the second keeps an accepted item in force.
- **Rejected:** `one`. Because: An accepted requirement whose build waits would leave force.
- **Rejected:** `only-deferral`. Because: An item not wanted yet would read as a proposal.

### <a id="review-d009"></a>REVIEW-D009 Which events a wait can name

> A wait names what the tool sees in the spec, or a named event that an author fires by hand, with a backstop.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `backstop`, `named event`, `spec`, `tool`

**Summary.**

Which events a deferral or a review point can wait on. Some things that should bring work back are visible in the spec; others happen outside it, in git or in the world, and only a person knows of them.

**Overview.**

An **event** is something that brings back whatever waits on it (REVIEW-D002). A **backstop** is a date that is sure to fire, which ends every chain of events (REVIEW-D025, REVIEW-D026).

What the spec itself shows: a date; an item reaching a state (accepted, answered, built, retired); a report being written; a grade reaching a level; an area being built (each requirement in force in it is built); a deferral coming back.

What it does not show: a second user starting to use the tool, a release, a branch merged, a customer saying yes.

The problem: a list too short leaves real triggers without a name, and an author picks a date and guesses. A list too long ties the tool to sources it has to read on every run.

It touches the file format of points, the commands that name them, and the guide.

**Detail.**

**Scenarios.**
- MODEL-A001 assumes one user. It should come back when a second user turns up, which nothing in the repository shows.
- A deferral waits until the next release, which is a git tag.
- A decision waits until an area is built.

**Hard cases.**
- An event that only a person can fire, and nobody fires. Its backstop brings the waits back at its date.
- A git tag that is moved or deleted after it fired.
- An event named in one branch and fired in another.

**The shapes:**

```text
spec:    --until STORE:built        --until EV-007:written     --until MODEL-A001:high
named:   --until second-user --know "A second user opens an issue." --backstop 2027-06-01
         spottor fire second-user
git:     --until tag:v1.0
```

**Record.**

REVIEW-D002 left the list of events to the topic of grounds and staleness. Session 2, batch 12, question 3 (2026-11-25) asked which events a wait can name, with three options: only what the tool sees in the spec; that, and named events an author declares and fires by hand, each with a backstop; that, and events from outside the spec (a git tag, a release, a branch merged). Draft SG-GRND-09 holds the same text.

toulmin 0.6.0 brought an assumption back at a date, when a named spike concluded, or when a named need came into force (F40).

- **Refers to:** [REVIEW-D002](../areas/REVIEW.md#review-d002) Whether waits share one kind of event; [REVIEW-D025](../areas/REVIEW.md#review-d025) Where the bound of a wait sits; [MODEL-A001](../areas/MODEL.md#model-a001) Only the author uses spottor

**Question.** Which events can a deferral or a review point wait on?

- **Option** `named`: As spec-only, and named events an author declares and fires by hand, each with a backstop and a line on how the author will know.
  - **Gains:** Real triggers that only a person knows of get a name; the backstop keeps one nobody fires from waiting for good.
  - **Costs:** A person has to remember to fire it; until the backstop, a wait can sit past the moment it should have come back.
  - **Shape** (summary):

    ```json
    "events": {"second-user": {"how_you_will_know": "A second user opens an issue.", "backstop": "2027-06-01"}}
    ```

- **Option** `outside`: As named, and events from outside the spec that the tool reads by itself: a git tag, a release, a branch merged.
  - **Gains:** A trigger visible in git fires with no one to remember it; fewer named events to fire by hand.
  - **Costs:** The tool reads git refs on every run; a tag can be moved or deleted after it fired; a release elsewhere needs the network.
  - **Shape** (summary):

    ```text
    --until tag:v1.0      --until merged:spec/foundation
    ```

- **Option** `spec-only`: Only what the tool sees in the spec: a date, an item reaching a state, a report written, a grade reaching a level, an area built, a deferral back.
  - **Gains:** Every event fires by itself, from the files; nothing to remember or to fire; nothing outside the spec to read.
  - **Costs:** A trigger only a person knows of has no name, so the author picks a date and guesses when it will happen.
  - **Shape** (summary):

    ```text
    --until DATE | ID:active | EV-007:written | ID:high | AREA:built | ID:ACT-back
    ```


- **Chosen:** `named`. Because: Many real triggers are things only a person knows of, and the backstop keeps a forgotten one from waiting for good. A named event nobody fires costs at most the time until its backstop.
- **Rejected:** `outside`. Because: It reads git refs on every run, and can be added later.
- **Rejected:** `spec-only`. Because: A wait on something only a person knows of would then have no name.

### <a id="review-d010"></a>REVIEW-D010 Which kinds of grounds an item can rest on

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `rest`, `spec`

**Summary.**

Which kinds of item can serve as the grounds of another: what a decision or a requirement may rest on. toulmin 0.6.0 had two kinds beside reports and assumptions, measurements and waivers, and each kind costs types, checks and commands.

**Overview.**

An item's **grounds** are what it rests on and cites: a decision rests on reports and assumptions, a requirement on decisions.

toulmin 0.6.0 had, beside these:
- a **measurement**: a number that is measured, with the method that gets it;
- a **waiver**: the product does not hold one requirement in one place, for a while.

A **report** (MODEL-D019) holds evidence, research or a spike's results, with a grade. An **assumption** is a graded claim. A requirement in force can have its build put off with a deferral (REVIEW-D008).

It touches the kinds of item (MODEL area), the checks and commands for each, and how a known gap between spec and code is written down.

**Detail.**

**Scenarios.**
- A load goal: "a check of 2,000 items runs in under a second". As a measurement, a number with its method; as a spike, a report holding the numbers and how they were found.
- A requirement that the product knowingly does not meet in one place. As a waiver, an exception beside it; as a deferral of its build, a wait with a point and a reason.

**Hard cases.**
- A number whose meaning depends on the machine and the load it was measured under.
- A waiver that outlives its reason, with nothing to bring it back.

**The shapes:**

```text
measurement:  MEAS-001  check_time_ms = 640  (method: hyperfine, 2,000 items)
waiver:       WAIV-001  waives STORE-R004 in src/store/lock.rs, until 2027-03-01
deferral:     spottor defer STORE-R004 --act build --until 2027-03-01 --reason "..."
```

**Record.**

In session 1 (2026-11-23), the agent's notes on the 27 old needs counted 0 waivers and 0 measurements in the old spec, and session 1 weighed whether to keep waivers until one is needed.

Session 2, batch 1, question 1 (2026-11-24) asked which kinds of item to keep, measurement among them, over three rounds; nikessel asked how a spike differs from a measurement. Draft SG-GRND-01 (2026-11-25) states the item.

- **Refers to:** [MODEL-D019](../areas/MODEL.md#model-d019) How the spec holds a report; [REVIEW-D008](../areas/REVIEW.md#review-d008) How a deferral relates to the later state; [EV-001](../needs.md#ev-001) Briefing 1: needs, users, non-goals, systems
- **Quotes** [EV-001](../needs.md#ev-001) Briefing 1: needs, users, non-goals, systems: "Measurements and waivers have machinery and checks, but no item of either exists."

**Question.** Which kinds of item can a decision or a requirement rest on?

- **Option** `keep`: Keep measurements and waivers as kinds of their own, beside reports, assumptions and decisions.
  - **Gains:** A bare number and a known exception each have a precise home, with checks fitted to them; a spec that needs either has it at once.
  - **Costs:** Two kinds to learn, build and check, with types and commands, that no item of the old spec used.
  - **Shape** (summary):

    ```text
    grounds = report | assumption | decision | measurement | waiver
    ```

- **Option** `measurements`: Keep measurements, drop waivers: a number that is measured is a kind of its own; a known gap is a deferral.
  - **Gains:** A load goal rests on a number with its method, checked on its own; the unused waiver goes.
  - **Costs:** A kind no item of the old spec used, and a number cut off from the context that gives it meaning.
  - **Shape** (summary):

    ```text
    grounds = report | assumption | decision | measurement
    ```

- **Option** `no-waivers`: Reports, assumptions, decisions and other items; no measurements and no waivers.
  - **Gains:** Two kinds fewer; a number lives in a report with its context; a known gap is a deferral of a build, which comes back at a point.
  - **Costs:** A spec that needs a bare number or a standing exception writes a report or a deferral; either kind can come back when a real case needs it.
  - **Shape** (summary):

    ```text
    grounds = report | assumption | decision | item
    ```


<details><summary>The choice, which no human has seen yet</summary>

> An item rests on reports, assumptions, decisions and other items, and the spec has no measurements and no waivers.

- **Chosen:** `no-waivers`. Because: No item of the old spec used measurements or waivers, and a deferral of a build says what a waiver said.
- **Rejected:** `keep`. Because: Each adds a kind to learn and to check, with no item that needs it.
- **Rejected:** `measurements`. Because: A requirement that rests on a bare number has a thin reference, and a report holds the numbers with their context.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="review-d011"></a>REVIEW-D011 Whether a rephrase brings citing items back

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `cite`, `due`, `revision`

**Summary.**

Whether the items that cite an item come back for review when only its wording changed. A rephrase keeps the meaning, so a review should find nothing; but the tool cannot tell a rephrase from a new meaning.

**Overview.**

A **revision** is a hash of the fields that carry an item's meaning. An item that **cites** another pins its revision; when the revision moves, the citing item is **due**: brought back for review (REVIEW-D004).

A **rephrase** changes the words of an item and keeps its meaning. A change of meaning takes a new item with a new id (F18), so editing an item in place is meant to rephrase only. Both still move the revision.

The problem: a rephrase that brings back every citing item costs reviews that find nothing; one that brings back none lets a change of meaning, by mistake or not, pass unseen.

It touches the command that rewords an item (CLI-D009) and what a due item says.

**Detail.**

**Scenarios.**
- MODEL-D009's ruling is reworded for clarity. Twelve requirements cite it.
- A ruling is reworded, and the new words also narrow what it allows. The author calls it a rephrase.

**Hard cases.**
- Two rephrases, then a change of meaning, between two reviews of a citing item: which mark does it see?
- An author who marks a change of meaning as a rephrase.

**The shapes:**

```text
marked:    warning: MODEL-R003 is due: MODEL-D009 was rephrased (wording only)
unmarked:  warning: MODEL-R003 is due: MODEL-D009 has a new revision
silent:    (nothing; MODEL-R003 keeps the old revision pinned)
```

**Record.**

F18 (2026-11-23) found that toulmin 0.6.0 rewrote an item in place under the same id, with each link storing a hash of what it cites as the only safeguard, and left open whether the items that cite a rephrased item are told. Draft SG-GRND-03 (2026-11-25) put it to nikessel as a proposal to read.

- **Refers to:** [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [CLI-D009](../areas/CLI.md#cli-d009) The name of the command that rewords an item

**Question.** When only the wording of an item changes, do the items that cite it come back for review?

- **Option** `marked`: Every new revision brings the citing items back, and the due item says when the author marked the change as wording only.
  - **Gains:** A change of meaning cannot slip through, and the mark tells the reviewer a quick read will do.
  - **Costs:** Every rephrase still costs a review in each citing item; the mark is only as true as the author who set it.
  - **Shape** (summary):

    ```text
    spottor amend MODEL-D009 --text "..." --wording-only
    ```

- **Option** `silent`: A change marked as a rephrase brings nothing back; the citing items keep the old revision pinned.
  - **Gains:** No review for a change that keeps the meaning; a large rewording costs nothing downstream.
  - **Costs:** A rephrase that changes the meaning, by mistake or not, passes unseen in every item that cites it.
  - **Shape** (summary):

    ```text
    spottor amend MODEL-D009 --text "..." --wording-only   # citations re-pinned
    ```

- **Option** `unmarked`: Every new revision brings the citing items back, with nothing to tell a rephrase from a change of meaning.
  - **Gains:** One rule, no flag, nothing for the author to claim; the reviewer reads every change the same way.
  - **Costs:** Each reviewer reads the change in full to find out whether the meaning moved, though most rewordings change nothing.
  - **Shape** (summary):

    ```text
    warning: MODEL-R003 is due: MODEL-D009 has a new revision
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A new revision brings back each citing item, and the due item says when only the wording changed.

- **Chosen:** `marked`. Because: The tool is unable to tell a rephrase from a new meaning, and the mark makes the review short.
- **Rejected:** `silent`. Because: A rephrase that changes the meaning would then pass unseen.
- **Rejected:** `unmarked`. Because: A reviewer who cannot tell a rephrase from a new meaning reads every change in full, and the mark makes most of these reviews short.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d012"></a>REVIEW-D012 How many commands record a review

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `rest`, `review`, `revision`

**Summary.**

How many commands an author uses to say that an item was read again and still holds. Two things happen when an item is checked: the citations it holds are marked as read, and the next point at which its own grade comes back is set. They can be one command or two.

**Overview.**

A **revision** is a hash over the parts of an item that hold its meaning. A **citation** is a link from one item to another that holds the target's revision at its last review, a **pin** (MODEL-D009). When the target gets a new revision, the citing item is **due**: brought back for review (REVIEW-D004).

A **grade** (how sure the spec is of a claim) has a **review point**: a date or an event at which the claim is read again (REVIEW-D005).

So an author who checks an item may:
- re-pin its citations, so that they stop being due;
- set the next review point of its own grade;
- leave a note of what they found.

It touches the number of commands (about twenty, CLI-D003), how a person's feedback on an item is recorded (REVIEW-D030), and NEED-018: a citation stays correct.

**Detail.**

**Scenarios.**
- MODEL-D009 is reworded. Each requirement citing it is due. The author reads one, finds it still holds, and re-pins it. Its own grade is not involved.
- An assumption's review point comes. The author reads it, keeps the grade, and sets the next point. Nothing it cites changed.
- A decision cites a report that changed, and the decision's own grade came due the same week. One reading settles both.

**Hard cases.**
- Three of an item's citations changed, and the author has read only one. Re-pinning all three claims a reading that did not happen.
- An item with no grade (a requirement) has citations but no review point.
- A report's review also has to record its markdown as it stands, since a changed report is a new revision.

**What a review changes in the item file:**

```json
"cites": {"decisions": {"MODEL-D009": {"revision": "b5ae72b91611"}}},
"review": {"notes": [{"date": "2026-12-01", "note": "MODEL-D009 reworded; still holds"}]}
```

**toulmin 0.6.0** had two commands: `ack`, which recorded the current revisions of what an item cites, and `review`, which recorded that a claim was checked again and set its next point.

**Record.**

No session batch asked it. Draft SG-GRND-04 of the agent's draft spec of 2026-11-25 stated it as a proposal for nikessel to read, among those where silence lets a proposal stand. F18 (2026-11-23) names 0.6.0's `ack` as the only safeguard when an item is reworded in place. Session 2, batch 11, question 5 (2026-11-25) named `ack` and `review` as the records that claim a human looked, on another subject (what activity enforcement holds back).

- **Refers to:** [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link; [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point; [CLI-D003](../areas/CLI.md#cli-d003) How many commands spottor has, and how they are cut; [REVIEW-D030](../areas/REVIEW.md#review-d030) How a person's review of an item is held; [NEED-018](../needs.md#need-018) A citation stays correct

**Question.** How many commands does an author use to pin the citations of an item again and set the next review point of its grade?

- **Option** `one`: One command, `review`, re-pins the item's citations, sets the next point of its grade, and keeps a note; a flag limits it to one citation.
  - **Gains:** One step for what the author does as one act of reading; the note sits beside the revisions it explains; one name to learn.
  - **Costs:** One command with many flags; without the flag it re-pins every citation, including ones the author did not read.
  - **Shape** (summary):

    ```text
    spottor review MODEL-R003 --note "MODEL-D009 reworded; still holds" [--next 2027-03-01] [--only MODEL-D009]
    ```

- **Option** `two`: One command re-pins the citations, and another records that a claim was checked again and sets its next point, as 0.6.0 had.
  - **Gains:** Each command does one thing, and each write says which: marking citations read never moves a grade's point, and the reverse.
  - **Costs:** Two names for what the author does as one reading; running one and forgetting the other leaves the item due.
  - **Shape** (summary):

    ```text
    spottor ack MODEL-R003 [--only MODEL-D009]
    spottor review MODEL-A001 --next 2027-03-01 --note "still holds"
    ```


<details><summary>The choice, which no human has seen yet</summary>

> One review command records the revisions an item now rests on, its next review point and a note.

- **Chosen:** `one`. Because: An author who checked an item again has done one act, and two commands split it.
- **Rejected:** `two`. Because: In the old tool, authors mixed the two up.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d013"></a>REVIEW-D013 Where review points come from

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `confidence`, `kind`, `review`

**Summary.**

Every grade comes back for review at a point (REVIEW-D005). This decides where that point comes from when a grade is written. Too soon, and reviews become churn; too late, and a claim that turned false stays unseen (F36).

**Overview.**

A **grade** says how sure the spec is of a claim about the world: an IPCC confidence from very low to very high, and at high or above a likelihood (MODEL-D030). Assumptions, reports, a need's link to a user group, and a decision an agent took for a human carry one.

A **review point** is when the grade comes back: a date, a named event, or a state another item reaches, such as `MODEL-A001:high`.

F36 splits drift in two. Content that changes is found by its hash, at once. A review point is for what no content can show false, and its author knows best how likely the claim is to change and what it costs if it does.

It touches REVIEW-R015, the `[review]` section of the configuration, `review --grade` and `--next`, and every grade the agent writes on someone's behalf.

**Detail.**

**Scenario.** An agent writes 60 decisions overnight on a human's behalf, each graded by how sure it is the human would agree: some low, most medium, a few high. Each grade needs a point.
- If only the author sets points, the agent picks 60 dates, or leaves some out.
- With a default by confidence, the low ones come back in weeks and the high ones in months.
- With one wait for all, the 60 come back on the same day.

**Hard cases.**
- A grade whose point came is reviewed and the author names no new point. Does it get another, or stay without one?
- The right point is an event, such as a report being written. A default can only give a date.
- Kinds differ: an assumption about users may change faster than a report of a measurement.

**toulmin 0.6.0** gave every proposed item a date it comes back at, four weeks after it was written, from one spec-wide wait. An assumption came back at a date, when a named spike concluded, or when a named need came into force.

**Record.**

F36 (2026-11-24, session 2 check-in): the author of a claim sets its review time from how likely it is to change and what that costs. Session 2, batch 4, question 2 (2026-11-25): nikessel wants "an event where one can settle the confidence, a time only as a last resort".

Session 2, batch 7, question 7 (2026-11-25) asked whether every grade has a review point, with three options: every grade; only grades below high; only where the author sets one. nikessel's answer, "a backstop for everything", is REVIEW-D005. Where the point comes from when none is given was not asked; draft SG-GRND-05 of the agent's draft spec of 2026-11-25 stated it as a proposal for nikessel to read.

- **Refers to:** [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point; [MODEL-D030](../areas/MODEL.md#model-d030) Which measures a graded claim carries; [NEED-010](../needs.md#need-010) A claim that no content can show false comes back for review; [REVIEW-R015](../areas/REVIEW.md#review-r015) A default review point

**Question.** Where does the review point of a grade come from when its author gives none?

- **Option** `author-only`: A grade has a review point only where its author sets one; there is no default.
  - **Gains:** Every point is a judgment about its claim, and can be an event; nothing comes back on a date nobody chose.
  - **Costs:** A grade written in haste has no point and never comes back, unless a rule outside the grade catches it.
  - **Shape** (summary):

    ```text
    spottor new assumption ... --grade medium@2027-03-01   # the point is part of the grade, or absent
    ```

- **Option** `config`: The author may set each point; where none is given, the configuration gives a wait for the kind and the confidence of the grade.
  - **Gains:** Every grade comes back, and sooner when it is less sure; a project tunes the waits once, per kind where it matters.
  - **Costs:** A default is a date picked by a table, not by thought; most grades end up with it, and it can never be an event.
  - **Shape** (summary):

    ```toml
    [review.points]
    low = "4w"
    high = "26w"
    ```

  - **Shape** (detail):

    ```toml
    [review.kinds.assumption]    # over [review.points], for one kind
    low = "2w"
    ```

- **Option** `fixed`: One wait for every grade that has no point of its own, set once for the spec, as 0.6.0 had.
  - **Gains:** One number to understand and to set; every grade comes back, and nothing depends on a table of confidences.
  - **Costs:** A sure measurement and a guess come back on the same day, so the guess waits too long or the measurement too little.
  - **Shape** (summary):

    ```toml
    [review]
    wait = "12w"
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The author sets each review point, and where none is given, the configuration gives one for the kind and its confidence.

- **Chosen:** `config`. Because: A lower confidence asks for a sooner review, and an author forgets to set one.
- **Rejected:** `author-only`. Because: A grade with no point never comes back, and nothing deferred may be forgotten.
- **Rejected:** `fixed`. Because: A sure report and a guess would then come back at the same time.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d014"></a>REVIEW-D014 What a deferral can apply to

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `defer`, `deferral`, `due`, `review`

**Summary.**

A deferral puts one act off until a date or an event. This decides what it can be put on: a single item, a whole area, and a review that has come due. It sets how much an author writes to plan a wait, and what the record shows of reviews put off.

**Overview.**

A **deferral** waits on one act (decide, build, review or refine) until a point brings it back (REVIEW-D008, REVIEW-D009). An **area** is a part of the spec with its own items, such as `MODEL` or `VIEW`. To **snooze** is to defer a review that is due.

Most items can be deferred (REVIEW-D023), for as long as the author says (REVIEW-D024). F40 adds a case it does not cover: "when one area is implemented, the design of another comes due".

It touches where a deferral is stored, what a deferral holds back while it waits (REVIEW-D016), what happens when it comes back (REVIEW-D015), and the events that name an area, such as `STORE:built`.

**Detail.**

**Scenarios.**
- The build of the area `VIEW` waits until `STORE` is built. On items alone, that is one deferral for each of its 13 requirements. On the area, it is one.
- An assumption's review point comes while the author works on another area. They put the review off two weeks.
- The refinement of a need waits on a report about its users.

**Hard cases.**
- A requirement is added to an area whose build waits. With a deferral per item, it waits only if someone remembers to add one.
- An item deferred on its own, inside an area deferred as a whole, holds two waits.
- A review put off five times in a row. Unless each time is recorded, it looks like a review done once.
- Without a snooze, the only way to clear a due review is to do it, or to move the grade's point, which records a review that did not happen.

**toulmin 0.6.0** had no deferral of an item or an area. An assumption came back at a date, a spike or a need; every proposed item carried a date it came back at.

**Record.**

F40 (2026-11-25, session 2, batch 4): good tooling for deferring work; nothing deferred may be forgotten. Batches 5 and 6 settled that most items can be deferred, always to a date or an event (REVIEW-D001).

Session 2, batch 12, question 2 (2026-11-25) asked it, with three options: any item, each on its own; any item and an area as a whole; and also a due review, recorded as a snooze. nikessel answered questions 1 and 3 of that batch; this one went unanswered into the agent's draft spec as draft SG-GRND-08.

- **Refers to:** [REVIEW-D023](../areas/REVIEW.md#review-d023) How much of a spec can be deferred; [REVIEW-D008](../areas/REVIEW.md#review-d008) How a deferral relates to the later state; [REVIEW-D016](../areas/REVIEW.md#review-d016) What check reports about an act while it is deferred; [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back; [REVIEW-R016](../areas/REVIEW.md#review-r016) A deferred area defers its items; [REVIEW-R017](../areas/REVIEW.md#review-r017) A snooze is recorded

**Question.** Besides an item on its own, what else can a deferral be put on?

- **Option** `all`: A deferral can be put on any item, on an area as a whole, and on a review that is due, each one recorded.
  - **Gains:** One wait for a whole area, items added later included; a review put off again and again shows in the record.
  - **Costs:** Three targets to understand; an item can wait through its own deferral and its area's, so finding why it waits means looking in two places.
  - **Shape** (summary):

    ```text
    spottor defer VIEW --act build --until STORE:built --reason "..."
    spottor defer MODEL-A001 --act review --until 2026-12-15 --reason "..."
    ```

- **Option** `areas`: A deferral can be put on an item or an area; a due review is either done or its point moved, with no snooze.
  - **Gains:** One wait for a whole area; a due review stays due until it is read, so reviews are not put off lightly.
  - **Costs:** An author who cannot review yet has to move the grade's point, which records a review that did not happen, so putting it off leaves no trace.
  - **Shape** (summary):

    ```text
    spottor defer VIEW --act build --until STORE:built --reason "..."   # an area; no --act review
    ```

- **Option** `items`: A deferral can be put on an item only; an area waits through a deferral on each of its items.
  - **Gains:** One place to look for why an item waits; one rule; nothing is deferred that does not name itself.
  - **Costs:** The wait of an area is written once per item and has to be added to each new item; a due review can only be done or its point moved.
  - **Shape** (summary):

    ```text
    for r in VIEW-R001 ... VIEW-R013: spottor defer $r --act build --until STORE:built --reason "..."
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Any item, an area as a whole, and a due review can be deferred, and each deferral is recorded.

- **Chosen:** `all`. Because: A whole area often waits on another, and a review put off again and again then shows.
- **Rejected:** `areas`. Because: A snooze is the most common deferral, and without one a review put off would look like a review done.
- **Rejected:** `items`. Because: The wait of an area would then be written into each of its items.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="review-d015"></a>REVIEW-D015 What happens when a deferral comes back

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `defer`, `deferral`, `due`

**Summary.**

When the date or the event of a deferral arrives, its item has to come back to someone's attention. This decides how, and for how long, so that nothing deferred is forgotten (F40) while an agent working alone is not stopped by it.

**Overview.**

A deferral **comes back** when its point is reached: a date passes, an event fires, or a backstop (an event that fires by itself at a date) ends the chain (REVIEW-D025, REVIEW-D026).

An item is **due** when it is brought back for review. `check` lists each due item as a diagnostic and counts it in its last line (REVIEW-R012).

The **gate** is the check that has to pass before a push or in CI.

It touches REVIEW-R007, how due items weigh on a check (REVIEW-D018), and what ends the return: a review, a new deferral, or nothing at all.

**Detail.**

**Scenario.** On 2026-12-01 an author runs `spottor defer MODEL-R012 --act build --until 2027-01-25 --reason "..."`. On 2027-01-26:
- if the item stays due, every `check` lists it until someone reviews it or defers it again;
- if it is reported once, the first check after that date names it, and the deferral is gone;
- if it turns into an error after a set time, it is a warning for, say, two weeks, then fails the gate.

**Hard cases.**
- Nobody runs `check` for a month, or the first run after the date is in a CI log nobody reads.
- An agent works overnight at `autonomous` (deciding alone). An item that turns into an error stops its pushes until a human acts.
- Many deferrals share one date, so a whole batch comes back on the same day.

**toulmin 0.6.0** had a severity of its own for due items. It held back no write, and only a strict check failed on it; the pre-push gate was strict.

**Record.**

F40 (2026-11-25): nothing deferred may be forgotten. F42 (2026-11-25): how strict each check is belongs in one scheme of configuration.

Session 2, batch 12, question 4 (2026-11-25) asked it, with three options: the item is due until someone acts on it or defers it again; the same, and a due item turns from warning to error after a time the configuration sets; or it is reported once and the deferral is gone. The question went unanswered into the agent's draft spec as draft SG-GRND-10.

Built on 2026-11-27, when nikessel asked for each ruling to be built (batch 1). Until then only a review or a new deferral ended a deferral that came back; now doing the act ends it too (REVIEW-R024). The setting the batch kept is `[review] escalate_after`, off by default (REVIEW-R025), built in part: a deferral back by an event whose date the spec does not keep never turns, and that build is deferred to 2027-01-25.

- **Refers to:** [REVIEW-D025](../areas/REVIEW.md#review-d025) Where the bound of a wait sits; [REVIEW-D018](../areas/REVIEW.md#review-d018) How due items weigh on a check; [REVIEW-R007](../areas/REVIEW.md#review-r007) A deferral comes back; [REVIEW-R012](../areas/REVIEW.md#review-r012) Due items in the tally

**Question.** What happens to an item when a deferral of one of its acts comes back?

- **Option** `due`: The item is due, in every check and in the tally, until someone reviews it or defers it again.
  - **Gains:** The same mechanism that brings back a changed citation; it cannot be missed by skipping one run.
  - **Costs:** A due item that nobody acts on stays a warning for good, and the list of due items can grow unread.
  - **Shape** (summary):

    ```text
    warning[R001]: MODEL-R012 is due for review: its deferred build came back: 2027-01-25 passed
    ```

- **Option** `escalate`: The item is due until someone acts, and after a time the configuration sets, it turns from a warning into an error.
  - **Gains:** A due item cannot be ignored for ever: past its grace it fails the gate, so someone has to act.
  - **Costs:** An error fails the gate, so an agent working alone stops until a human acts; one more setting to tune.
  - **Shape** (summary):

    ```toml
    [review]
    due_becomes_error_after = "14d"
    ```

- **Option** `once`: The first check after the point reports it once, and the deferral is then gone.
  - **Gains:** Nothing piles up; a reminder appears once and the author decides what to do with it.
  - **Costs:** A report shown once in a run nobody reads is lost, and with it the wait; nothing marks the item afterwards.
  - **Shape** (summary):

    ```text
    note: the deferred build of MODEL-R012 came back (2027-01-25); the deferral is removed
    ```


<details><summary>The choice, which no human has seen yet</summary>

> When a deferral reaches its point, its item is due until someone acts on it or defers it again.

- **Chosen:** `due`. Because: Due is how the spec already brings work back, and a report shown once is soon missed.
- **Rejected:** `escalate`. Because: An error after a time fails the gate, so an agent working alone would wait on the human. The batch kept it only as a setting, off by default.
- **Rejected:** `once`. Because: A missed report then loses the wait.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="review-d016"></a>REVIEW-D016 What check reports about an act while it is deferred

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `defer`

**Summary.**

While an act of an item waits, such as the build of a requirement, a check may keep saying that the act is not done. This decides whether the item is hidden, whether those reports are held back, or whether every report stays, so that a reader sees what matters without losing planned work from view.

**Overview.**

Some diagnostics are about one act of an item:
- an active requirement with no anchor (C008, `requirement-not-built`) is about its build;
- an item due for review (R001), a term redefined since the item recorded it (L009), and an item written above a lowered ceiling (A001) are about its review.

An **anchor** points a requirement at the code that implements or enforces it.

MODEL-D004 hides an item from the main files once a reader no longer needs it.

It touches REVIEW-R008, a deferred area (REVIEW-R016), the views, and whether the gate fails on planned work.

**Detail.**

**Scenario.** VIEW-R012 is active, and its build is deferred to 2027-02-01.
- Hidden: it leaves the views until February; a reader of the area does not see it.
- Held back: the views show it marked as waiting, with its point; C008 is silent until February; a broken link in it is still an error.
- Nothing changes: C008 fires on every run until February.

**Hard cases.**
- A diagnostic about the act that a project has raised to an error. Holding it back silences an error.
- A snooze is a deferral of the review; the due warning it would hold back is the reason the snooze exists.
- An area deferred as a whole: each of its items is affected at once.
- 30 warnings that each say "planned for later" hide the one warning that is new.

**Facts at the time.** Checked by toulmin 0.6.0, this spec gave 30 warnings that nothing refined a need; each was true, and each was planned work for later areas.

**Record.**

Session 2, batch 12, question 5 (2026-11-25) asked it, with three options: shown and marked as deferred, with the warnings about the act that waits held back and every other check kept; hidden from the main files until it comes back, as MODEL-D004 hides what a reader no longer needs; or nothing changes but the mark. Its facts named the 30 warnings above. The question went unanswered into the agent's draft spec as draft SG-GRND-11.

- **Refers to:** [MODEL-D004](../areas/MODEL.md#model-d004) Which items leave the main files; [REVIEW-D008](../areas/REVIEW.md#review-d008) How a deferral relates to the later state; [REVIEW-R008](../areas/REVIEW.md#review-r008) A deferred act holds back its warnings; [REVIEW-R016](../areas/REVIEW.md#review-r016) A deferred area defers its items

**Question.** What does a check report about an item while one of its acts is deferred?

- **Option** `hide`: The item is hidden from the main files and the views until the deferral comes back.
  - **Gains:** A reader sees only what is in play; nothing about the waiting item can distract or fail a check.
  - **Costs:** Work that is still wanted drops out of sight, and a reader of an area cannot see what it plans; every other check on the item stops too.
  - **Shape** (summary):

    ```text
    views/areas/VIEW.md   # VIEW-R012 absent until 2027-02-01
    ```

- **Option** `hold-back`: The item stays in view, marked with its wait; warnings about the act that waits are held back until it comes back; every other check holds.
  - **Gains:** Planned work shows as a plan, not as a warning; the warnings that remain are the ones that are new.
  - **Costs:** Each diagnostic has to say which act it is about; a problem reported only through a held-back warning stays unseen until the wait ends.
  - **Shape** (summary):

    ```text
    VIEW-R012  build deferred until 2027-02-01   # no C008 until then
    ```

- **Option** `nothing`: The item is marked as deferred, and every warning stays as it is.
  - **Gains:** Nothing is held back, so nothing can be hidden by a deferral; the rule is the simplest.
  - **Costs:** Warnings about planned work repeat on every run, and a new warning is lost among them; a strict gate fails on plans.
  - **Shape** (summary):

    ```text
    warning[C008]: VIEW-R012 is active and has no anchor   # every run until it is built
    ```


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
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `author`, `deferral`, `mode`

**Summary.**

A deferral is a choice to wait. This decides what it keeps beside the point that ends the wait: nothing more, a reason, or also who chose it and at which mode. A later reader needs that to tell a planned wait from a forgotten one, and the agent's choices from the human's (F47).

**Overview.**

A **mode** says how much the agent decided in a piece of work, as a **rung** from `facts_only` to `autonomous`. F45 compares the rungs by what they later cost, and F47 asks that every kind of choice carry a mode, since an agent may run a whole spec alone.

Deferrals are many and cheap, and an agent working alone may take most of them.

It touches REVIEW-R011 (a reason in each deferral), the check that a reason is one sentence (R004), how each write records its mode and author (AUTO-D017, AUTO-D018), and every view that shows a wait.

**Detail.**

**Shapes.** A deferral in an item file:

```json
"deferrals": [{"act": "build", "until": {"date": "2027-02-01"}}]
```

**Scenario.** The agent defers the build of 30 requirements overnight; the human defers two more the next morning. A year later someone asks why VIEW-R004 still waits:
- with the point only, the file says until when, not why, nor who chose it;
- with a reason, it says why;
- with the mode and author too, the study of F45 can count how many of the agent's waits were later undone.

**Hard cases.**
- A reason that says nothing ("later").
- A wait whose reason turns false before its point.
- A snooze of a due review: the reason is often "busy", which still tells a reader the review was put off on purpose.

**Record.**

F47 (2026-11-25, with batch 10): every kind of choice carries a mode, and attribution is wanted too. Session 2, batch 12, question 6 (2026-11-25) asked it, with three options: only the point; the point and a reason of one sentence, linted like a ruling; and that, with who deferred it and at which mode. The question went unanswered into the agent's draft spec as draft SG-GRND-12. The automation session, which settled what carries a mode, came after it (session 8).

- **Refers to:** [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [REVIEW-R011](../areas/REVIEW.md#review-r011) A reason in each deferral

**Question.** What does a deferral record beside its point?

- **Option** `full`: The point, a reason of one sentence, and the mode and author of the write that made it.
  - **Gains:** A reader learns why it waits, and the study of each rung can tell the agent's waits from the human's.
  - **Costs:** Every deferral asks for a sentence; the mode and author add a record to each, and many deferrals are small.
  - **Shape** (summary):

    ```json
    {"act": "build", "until": {"date": "2027-02-01"}, "reason": "Waits on the store's layout."}
    + writes: {"date": "2026-12-01", "act": "deferred", "mode": "autonomous", "author": {"agent": {...}}}
    ```

- **Option** `point`: The point only: the date or the event that brings the act back.
  - **Gains:** Nothing to write but when; a deferral costs one flag, so authors defer freely instead of leaving warnings.
  - **Costs:** Nobody can later tell why the item waits, or whether a human or the agent decided to wait.
  - **Shape** (summary):

    ```json
    {"act": "build", "until": {"date": "2027-02-01"}}
    ```

- **Option** `reason`: The point and a reason of one sentence, with nothing on who chose it or at which mode.
  - **Gains:** A reader learns why it waits; the deferral stays small, and the reason is checked like any other text.
  - **Costs:** A study of what the agent decided cannot count deferrals, so a rung that defers much and builds little looks cheap.
  - **Shape** (summary):

    ```json
    {"act": "build", "until": {"date": "2027-02-01"}, "reason": "Waits on the store's layout."}
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A deferral records its point, a reason of one sentence, and the mode and author of its write.

- **Chosen:** `full`. Because: A deferral is a choice, and the agent takes many of them.
- **Rejected:** `point`. Because: Nobody could later tell why it waits.
- **Rejected:** `reason`. Because: The agent takes most deferrals, and without the mode no later study can tell its waits from the human's.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="review-d018"></a>REVIEW-D018 How due items weigh on a check

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `due`

**Summary.**

A due item asks for a review. This decides whether it fails a check, fails only the gate, warns, or only informs, and so whether review can stop other work. Too weak, and due items pile up unread (F40); too strong, and an agent working alone stops until a human reviews.

**Overview.**

An item is **due** when it is brought back for review. The **gate** is the check that has to pass before a push or in CI; spottor documents the hook rather than installing it (CLI-D013).

Each diagnostic has a level, `allow`, `warn` or `deny`, which `[lints]` in the configuration sets by code, name or group (CLI-D006, F42). A check exits with 1 when something is at `deny` (CLI-D008).

F43 asks that defaults lean to the strict side, since an agent absorbs much of the churn. F44 asks that an author working in one area not be pulled away by due items in others; when an author hears of them, what they block and which areas count are REVIEW-Q007 to REVIEW-Q009, deferred to 2027-01-25.

It touches REVIEW-R012 (due items in the tally), `check --due`, and `check --deny-warnings`.

**Detail.**

**Scenario.** An agent works overnight at `autonomous` in the area `CLI`. At midnight the review point of an assumption in `MODEL` comes.
- If due fails every check, each `check` the agent runs exits 1. The agent stops, or works around a red check, until a human reviews.
- If due fails only the gate, the agent's checks pass, but its push fails on a claim in another area.
- If due warns, the agent goes on, and the warning and the tally show it; a project that wants a hard stop sets the level to `deny`.
- If due only informs, nothing can stop on it, whatever the configuration says.

**toulmin 0.6.0** had a third severity beside error and warning. A due finding held back no write, and no setting allowed it away. Only a strict check failed on it, and the pre-push gate was strict, so a push of work in one area failed on a claim due in any other.

```toml
[lints]
due-for-review = "deny"   # a project's own choice of level
```

**Record.**

F42 (2026-11-25, batch 7): one configuration for how strict each check is, like rustc's allow, warn and deny. F43 (2026-11-25): an agent running the tool absorbs much of the churn, so defaults lean strict. F44 (2026-11-25): due items pull an author out of the area they work on.

Session 2, batch 8 (2026-11-25), question 2 asked what a due item blocks: any due item anywhere blocks the gate, as 0.6.0; only due items in the areas a change touches; nothing, due only informs; or the second, with anything overdue past a grace period blocking everywhere. nikessel put the whole batch off to 2027-01-25, with no research, until it is a real problem (REVIEW-Q001). Draft SG-GRND-13 of the agent's draft spec stated a level for due items, apart from the focus, as a proposal for nikessel to read.

- **Refers to:** [REVIEW-Q007](../areas/REVIEW.md#review-q007) When an author hears of a due item in another area; [REVIEW-Q008](../areas/REVIEW.md#review-q008) What a due item in another area blocks; [CLI-D006](../areas/CLI.md#cli-d006) How the level of each diagnostic is set; [CLI-D008](../areas/CLI.md#cli-d008) What a command's exit code says; [CLI-D013](../areas/CLI.md#cli-d013) Whether spottor installs git hooks; [REVIEW-R012](../areas/REVIEW.md#review-r012) Due items in the tally

**Question.** How does a due item weigh on a check and on the gate?

- **Option** `error`: A due item is an error, so every check fails until it is reviewed or deferred.
  - **Gains:** Nothing due can be overlooked; reviews happen as soon as they come, which F43's strict defaults favour.
  - **Costs:** Any due item anywhere stops all work, and an agent working alone is blocked until a human reviews.
  - **Shape** (summary):

    ```text
    error[R001]: MODEL-A001 is due for review ...   (exit 1)
    ```

- **Option** `gate`: Due is a level of its own: it holds back no write, and only a strict check, such as the gate before a push, fails on it, as 0.6.0 had.
  - **Gains:** Daily work is never stopped, yet nothing due reaches the shared branch unreviewed.
  - **Costs:** A push of work in one area fails on a claim due in any other, which pulls the author away (F44); one more level to learn.
  - **Shape** (summary):

    ```text
    spottor check            # passes, lists due items
    spottor check --strict   # the gate: fails on any due item
    ```

- **Option** `nothing`: A due item only informs: it is listed and counted, and no level makes it fail anything.
  - **Gains:** Review never blocks work, and nobody has to tune a level; the list is there for whoever reads it.
  - **Costs:** A review nobody does waits for good, and no project can make due items binding.
  - **Shape** (summary):

    ```text
    note: 3 items due for review   (never a warning or an error)
    ```

- **Option** `warn`: A due item is a warning by default, counted in the tally; the configuration can raise it so that it fails a check or the gate.
  - **Gains:** Work goes on while reviews wait; each project sets its own strictness in the same scheme as every other check.
  - **Costs:** By default nothing forces a review, so a project that never raises the level can let due items pile up.
  - **Shape** (summary):

    ```toml
    [lints]
    due-for-review = "warn"   # or "deny" to fail a check
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A check reports each due item as a warning, and the configuration sets whether it fails a gate.

- **Chosen:** `warn`. Because: An agent on its own then goes on until a human reviews.
- **Rejected:** `error`. Because: An agent on its own would then be blocked.
- **Rejected:** `gate`. Because: A due item anywhere fails the gate, so work in one area stops on a claim that came due in another.
- **Rejected:** `nothing`. Because: A due item would then only be shown, so a review nobody does would wait for good, and nothing deferred may be forgotten.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="review-d020"></a>REVIEW-D020 Who records the review a person gives

> The agent records a review for a person who gives feedback on an item. A later change by the agent stays unreviewed until that person agrees.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `review`

**Summary.**

A person gives feedback on an item in a viewer or in a conversation, and rarely by running spottor. This decides who turns that feedback into a recorded review, and what a later change by the agent does to it, so that the record of what a human has seen is complete and honest.

**Overview.**

A person's review is held as an entry in the item's context: who, when, `agreed` or `changed`, and a note (REVIEW-D030).

Every write by an agent names the human it acts for (AUTO-D018). An agent working for nikessel can only speak for nikessel.

Who records the review decides how many reviews are recorded at all, and whether a recorded review can be trusted.

It touches when a human last saw an item (REVIEW-D031), REVIEW-R019, the guide on context (GUIDE-D006), and the viewer, which only reads the spec.

**Detail.**

**Scenario.** nikessel reads REVIEW-D014 in the viewer and says in the conversation: "fine, but drop the snooze".
- The agent records `changed` with that note, then edits the item. Is the edited version reviewed?
- If only nikessel's own command counts, nothing is recorded unless nikessel runs one.
- If the viewer records it, it records that the page was opened.

**Hard cases.**
- One message covers twenty items: "these all look right".
- The agent paraphrases the feedback wrongly in the note.
- An agent acting for one person records a review for another.
- The person opens a page and reads nothing, or reads it on a phone where nothing is recorded.

```text
spottor review REVIEW-D014 --outcome changed --note "drop the snooze"
```

**Record.**

It came from the design of context on 2026-11-26 (`docs/drafts/context-writing.md`, branch `spec/foundation`). Decision-context batch 1, the same day, ruled that the viewer keeps no state of its own, for the time being. Round 2 of that design spoke of feedback given "in the viewer or in conversation". Part 3 of the draft set out three options for who records a review.

- **Refers to:** [REVIEW-D029](../areas/REVIEW.md#review-d029) When an item counts as taken without a human; [REVIEW-D030](../areas/REVIEW.md#review-d030) How a person's review of an item is held; [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode; [GUIDE-D006](../areas/GUIDE.md#guide-d006) Where the rules for writing context are given; [REVIEW-R019](../areas/REVIEW.md#review-r019) A review only for the person acted for

**Question.** Who records the review that a person gives on an item?

- **Option** `agent`: The agent records the review for the person it acts for, from feedback given anywhere; a later change by the agent is not reviewed until that person agrees to it.
  - **Gains:** Feedback given in a conversation or a viewer is recorded where it happens, and the person types nothing.
  - **Costs:** The record rests on the agent's word and its reading of the feedback; a note may say what the person did not quite mean.
  - **Shape** (summary):

    ```text
    spottor review ID --outcome agreed|changed --note "..." --for nikessel   # run by the agent
    ```

- **Option** `person`: Only a review command run by the person counts.
  - **Gains:** Every recorded review is the person's own act, so it cannot be claimed for them.
  - **Costs:** Most feedback goes unrecorded, since a person who reviews by reading and talking rarely runs a command.
  - **Shape** (summary):

    ```text
    spottor review ID --outcome agreed   # refused unless the author is a person
    ```

- **Option** `viewer`: The viewer records a review when the person opens the item.
  - **Gains:** Nothing for anyone to remember; every item the person looks at is recorded.
  - **Costs:** Opening a page is not reviewing it; the viewer has to keep state and write to the spec; what the person said is not recorded.
  - **Shape** (summary):

    ```text
    GET /item/REVIEW-D014   ->   records {"by": "nikessel", "outcome": "opened"}
    ```


- **Chosen:** `agent`. Because: Feedback is given in the viewer and in conversation, where the person runs no command.
- **Rejected:** `person`. Because: Most feedback would go unrecorded, since the person rarely runs spottor.
- **Rejected:** `viewer`. Because: Opening is not reviewing, and the viewer keeps no state.

### <a id="review-d022"></a>REVIEW-D022 What brings a context back for another look

> A context records the revision, the anchored code and the references it explains, and is due when one of them changes.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `anchor`, `code`, `context`, `due`, `reference`, `revision`

**Summary.**

A context explains an item at one moment. When the item, its code or what it refers to changes, the explanation can turn wrong. This decides how a context that may no longer hold is found, so that a reader months later is not misled.

**Overview.**

An item's **context** is kept outside its meaning: writing it changes no **revision** (the hash over the parts that hold its meaning), and the item's revision does not track its context (MODEL-D036).

A context can go stale three ways:
- the item is reworded or amended;
- its anchored code changes (a **code record** holds the hash and mode of each piece of anchored code, ANCHOR-D010);
- an item it refers to changes.

Citations already work this way: a link pins its target's revision, and a change makes the citing item due (MODEL-D009, REVIEW-D004).

It touches REVIEW-R022 and R023, the act a write of context records (AUTO-D016), and quotes held to their reports (MODEL-D028).

**Detail.**

**Scenario.** Suppose the context of REVIEW-R017 says that a second snooze replaces the first. Then the code changes to keep every snooze, and REVIEW-D014, which the context refers to, is amended.
- With pins: `check` warns that the context is due, naming what changed; the agent revises it, or marks it current with one command.
- With a guide only: the agent is asked to remember; nothing finds it if it does not.
- With an age: every context comes due after, say, 90 days, whether or not anything changed.

**Hard cases.**
- A rename across the spec changes hundreds of revisions at once, and every context that refers to them comes due.
- Code shared by seven requirements changes, and all seven contexts come due.
- A context whose text is still right needs a cheap way to say so.
- A change made the day after a review.

```text
warning[R005]: the context of REVIEW-R017 is due for another look: the item was rephrased; REVIEW-D014 changed
```

**Record.**

Decision-context batch 1, question 4 (2026-11-26): nikessel answered that context no longer relevant, "after a decision is revised and the code with it", is removed, with git keeping the history, and that "Context must not grow without bound". Principle 8 of the design of context (`docs/drafts/context-writing.md`) asks that a context be kept current. Part 3 of the draft set out three options for finding one that is not.

- **Refers to:** [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept; [MODEL-D009](../areas/MODEL.md#model-d009) Which file holds a link; [ANCHOR-D010](../areas/ANCHOR.md#anchor-d010) How code records are stored and named; [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [MODEL-D028](../areas/MODEL.md#model-d028) How a context points into a report; [REVIEW-R022](../areas/REVIEW.md#review-r022) A due context; [REVIEW-R023](../areas/REVIEW.md#review-r023) What a context explains

**Question.** How does spottor find a context that may no longer hold?

- **Option** `age`: A context comes due again a fixed time after it was last written or checked.
  - **Gains:** Every context is read again at some point, whatever changed, and the rule is one number.
  - **Costs:** Contexts that still hold come back for nothing, and a change made the day after a check waits the whole period.
  - **Shape** (summary):

    ```toml
    [context]
    due_after = "90d"
    ```

- **Option** `guide`: The guide asks the agent to keep each context current when it changes an item; nothing checks it.
  - **Gains:** Nothing to store and nothing to warn; the agent revises the context in the same step as the change, while it knows why.
  - **Costs:** A context that was missed stays wrong until someone happens to read it; changes by people or by other sessions are not seen.
  - **Shape** (summary):

    ```text
    guide context: "When you change an item or its code, revise its context."
    ```

- **Option** `pinned`: The context pins the item's revision, a hash of its anchored code and each referenced item; a change to any makes it due, a warning by default.
  - **Gains:** A stale context is found the moment it may be stale, by the same rule as a changed citation; a cheap mark says one that still holds is current.
  - **Costs:** A rename or a shared piece of code brings many contexts back at once, most still right; a context changed by nothing outside it is never checked.
  - **Shape** (summary):

    ```json
    "as_of": {"revision": "570f81435470", "code": "9c1e0a7d2b44"}, "refs": [{"item": "MODEL-D009", "revision": "b5ae72b91611"}]
    ```

  - **Shape** (detail):

    ```text
    spottor context REVIEW-R017 --reviewed   # read again, still right: pins everything as it is
    ```


- **Chosen:** `pinned`. Because: Check finds a context that may no longer hold, the same way it finds a changed citation. The agent put this option first.
- **Rejected:** `age`. Because: It brings back contexts that still hold, and misses a change made the day after.
- **Rejected:** `guide`. Because: Nothing finds a context that was missed.

### <a id="review-d023"></a>REVIEW-D023 How much of a spec can be deferred

> Most items can be deferred, and each deferral is recorded.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `defer`, `deferral`

**Summary.**

How much of the work in a spec an author can put off. Not everything can be done at once: a design waits on another area being built, a decision waits on a report. This decides whether most work can wait, or only some kinds of item.

**Overview.**

A **deferral** records that one act on an item (deciding it, building it, reviewing it, refining it) waits.

The problem (F40): work of every kind waits, from part of the item model to a design decision, and code often starts before the spec is finished. toulmin 0.6.0 let only an assumption wait, on a date, a spike or a need coming into force. Ideas and planned work were forgotten.

How long a deferral waits, and what brings it back, is a question of its own (REVIEW-D024). The exact acts and targets a deferral can name are REVIEW-D014's.

It touches a deferral beside the "later" state (REVIEW-D008) and whether code can start before the spec is reviewed (REVIEW-D007).

**Detail.**

**Scenarios.**
- The design of the views waits until the store is built.
- A decision waits for a spike's report.
- A due review is put off a week, since the author is in the middle of another area.
- An assumption about a second user waits until one turns up.

**Hard cases.**
- Deferring used to silence `check`: every warning put off, none settled.
- An area that waits as a whole: one wait per item means dozens of the same wait.
- An accepted requirement whose build is put off: a proposal is not the only thing that waits.

**Comparable tools.** Issue trackers have a "snooze" or a due date on a ticket, with no tie to what the ticket waits for.

**Record.**

nikessel raised deferral in session 2, batch 4, question 2 (2026-11-25). Asked when a need's confidence comes back for review, nikessel widened it to waiting in general (F40): "Nothing deferred may be forgotten."

Batch 5, question 3 (2026-11-25) asked which items can wait, with three options: any proposed item; any item and whole areas; only questions and spikes. It was left unanswered, and asked again unchanged as batch 6, question 1, the same day. The answer went past the three options: most things can wait.

It was first ruled together with how long a deferral waits, as REVIEW-D001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D001](../areas/REVIEW.md#review-d001) How much of a spec can be deferred (retired); [REVIEW-D007](../areas/REVIEW.md#review-d007) Whether code can start before the spec is reviewed; [REVIEW-D008](../areas/REVIEW.md#review-d008) How a deferral relates to the later state; [REVIEW-D014](../areas/REVIEW.md#review-d014) What a deferral can apply to; [REVIEW-D024](../areas/REVIEW.md#review-d024) How long a deferral waits

**Question.** Which parts of a spec can an author put off?

- **Option** `any-item`: Any proposed item of any kind can be deferred. A part of the design waits by deferring the question or decision that holds it.
  - **Gains:** One rule for every kind, and the wait sits on the item it concerns, so a reader sees it where the work is.
  - **Costs:** Only proposals wait: an accepted requirement whose build is put off has no form, and an area that waits as a whole waits item by item.
- **Option** `few`: Only questions and spikes can be deferred; any other item that waits does so by citing an open question or a spike.
  - **Gains:** One way to wait, easy to check and to show: every wait is a question with its options, so nothing waits without a stated choice behind it.
  - **Costs:** An author writes a question for every wait, even to put off a build or a review. A part of the model or a whole area has no direct way to wait.
- **Option** `items-and-areas`: As any-item, and whole areas: a deferred area defers what is in it, and its requirements are not expected to be built.
  - **Gains:** Covers the common case of one area's design waiting on another area being built, in one record instead of one per item.
  - **Costs:** A fixed list of what can wait: an accepted item, a single act of an item, or a due review still has no form.
- **Option** `most`: Most things can be deferred: an item of any kind in any state, an act of it, an area, a due review.
  - **Gains:** Any kind of work can wait with no workaround, and the wait sits where the work is.
  - **Costs:** More waits to hold, check and show; deferring can be used to quiet warnings; which acts and targets exactly is left to settle apart.

- **Chosen:** `most`. Because: Not all work can be done at once, and work of every kind waits.
- **Rejected:** `any-item`. Because: It stops at proposals and at single items, while accepted items and whole areas wait too.
- **Rejected:** `few`. Because: The work that waits is of every kind, from part of a model to a design decision. A question for each wait is too much.
- **Rejected:** `items-and-areas`. Because: It lists what can wait, where most things have to be able to wait; which ones is for REVIEW-D014.

### <a id="review-d024"></a>REVIEW-D024 How long a deferral waits

> A deferral waits for as long as the author says, and comes back at a date or on an event.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `author`, `deferral`, `event`

**Summary.**

How long work that was put off may wait, and what brings it back. Putting work off must not mean losing it, and a fixed time does not fit work that waits on something else happening.

**Overview.**

A **deferral** records that one act on an item waits (REVIEW-D023). Its **point** is what brings it back: a date, or an **event**, something that happens in the spec, such as a report being written. When the point comes, the item is **due**: brought back for review and listed by `check` until someone acts.

toulmin 0.6.0 gave every proposal the same date four weeks on, whatever it waited for.

It touches the events a wait can name (REVIEW-D002, REVIEW-D009), what ends a chain of them (REVIEW-D025), and what happens when a deferral comes back (REVIEW-D015).

**Detail.**

**What a deferral holds**, in the item's file:

```json
"deferrals": [{"act": "build",
               "until": {"event": {"report_written": {"report": "EV-007"}}},
               "reason": "The parser waits on the spike's numbers."}]
```

**Hard cases.**
- A wait on an event that never comes: a report nobody is bound to write.
- A wait on another wait, which waits on the first: nothing ever comes back.
- A fixed four weeks: a design that waits on a whole area being built comes back again and again before it can be settled.

**Comparable tools.** GitHub Actions jobs wait on other jobs by name (`needs:`), within one run only.

**Record.**

F40 (nikessel, 2026-11-25, session 2, batch 4) asked that a deferral say for how long at the least, ideally tied to an event, a time being the last resort: "Nothing deferred may be forgotten." Batch 5, question 4 then asked what a deferral holds (REVIEW-D025).

It was first ruled together with which parts of a spec can wait, as REVIEW-D001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D001](../areas/REVIEW.md#review-d001) How much of a spec can be deferred (retired); [REVIEW-D002](../areas/REVIEW.md#review-d002) Whether waits share one kind of event; [REVIEW-D009](../areas/REVIEW.md#review-d009) Which events a wait can name; [REVIEW-D015](../areas/REVIEW.md#review-d015) What happens when a deferral comes back; [REVIEW-D023](../areas/REVIEW.md#review-d023) How much of a spec can be deferred; [REVIEW-D025](../areas/REVIEW.md#review-d025) Where the bound of a wait sits

**Question.** How long can a deferral wait, and what brings it back?

- **Option** `fixed`: Every deferral comes back after the same time, set in the configuration, as 0.6.0 brought every proposal back four weeks on.
  - **Gains:** Nothing to choose per wait, and nothing can wait for good.
  - **Costs:** The time fits no wait: work that waits on an event comes back before it can be done, or long after.
- **Option** `point`: As long as the author says: every deferral holds the point that brings it back, a date or an event.
  - **Gains:** Each wait fits what it waits for, and nothing that waits is lost, since each one names what brings it back.
  - **Costs:** A point to choose for every wait, and an event that never comes has to be caught some other way.
  - **Shape** (summary):

    ```text
    spottor defer VIEW-D003 --act decide --until EV-007:written --reason "..."
    ```


- **Chosen:** `point`. Because: Nothing that is deferred may be forgotten, and what a wait is for decides how long it waits.
- **Rejected:** `fixed`. Because: The time would fit no wait, and work that waits on something else would come back before it could be done.

### <a id="review-d025"></a>REVIEW-D025 Where the bound of a wait sits

> Events can form a chain with no cycle, and every chain ends in a backstop.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `backstop`, `event`

**Summary.**

What stops a deferral that waits on an event from waiting for good when the event never comes. An event can fail to happen: a report nobody writes, an area never built. The question is where in a wait the part that is sure to bring it back sits.

**Overview.**

An **event** is something that happens in the spec and brings back what waits on it (REVIEW-D002). A wait can name an event that is itself a wait: a decision waits on a report, and the report's writing waits on a spike. That is a **chain** of events.

A **backstop** is what is sure to fire. The question is where it sits: on each deferral, at the end of each chain, or nowhere, trusting the event. What counts as a backstop is a question of its own (REVIEW-D026).

It touches what a deferral holds (REVIEW-D017), the check that reports a chain with no backstop (REVIEW-R005), and whether deciding not to do the planned work also fires the event.

**Detail.**

**Scenarios.**
- A decision waits on a report. The report's own deferral waits on a spike. The spike has an end date. One date bounds all three.
- Five deferrals wait on one report. The report is never written. Each deferral had to come back somewhere.
- The planned report is dropped. Whatever waited on it has to be told.

**Hard cases.**
- A cycle: X waits on Y, Y waits on X.
- An event on an item that is retired, or that stays proposed for good, so the event can never happen.
- A date on each deferral that is guessed, and moved again and again.

**The shapes:**

```text
chain:     VIEW-D003 --until EV-007:written
           EV-007    --until MODEL-S010:finished
           MODEL-S010 ends 2027-02-01              # the backstop bounds all three
date each: VIEW-D003 --until EV-007:written --or 2027-02-01
```

**Comparable tools.** Make and GitHub Actions refuse a cycle among targets or jobs.

**Record.**

F40 (2026-11-25, session 2, batch 4) asked that a deferral say for how long at the least, ideally tied to an event, a time being the last resort.

Batch 5, question 4 (2026-11-25) asked what a deferral holds: an event or a time, at least one; always a time, and an event where one exists; or an event, or a time where none exists, with `check` refusing an event that can no longer happen. The second was put first. The answer chose a chain with a backstop at its end, which went past the options put to it.

It was first ruled together with what ends a chain, as REVIEW-D003, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D002](../areas/REVIEW.md#review-d002) Whether waits share one kind of event; [REVIEW-D003](../areas/REVIEW.md#review-d003) How a wait on an event is kept from waiting for good (retired); [REVIEW-D017](../areas/REVIEW.md#review-d017) What a deferral records; [REVIEW-D026](../areas/REVIEW.md#review-d026) What counts as a backstop at the end of a chain; [REVIEW-R005](../areas/REVIEW.md#review-r005) Every chain ends in a backstop

**Question.** What keeps a wait on an event from waiting for good when the event never comes?

- **Option** `backstop`: Events can chain, with no cycle, and every chain ends in a backstop.
  - **Gains:** One backstop bounds every wait in the chain; a wait can name only its event; deciding not to do the planned work fires the event too.
  - **Costs:** A chain is checked as a whole; a forgotten event still waits until the backstop, which can be months away.
- **Option** `date-each`: Every deferral holds a date, and an event where one exists; whichever comes first brings it back.
  - **Gains:** Each wait is bounded on its own and can be read alone; no chain to follow, no check across items.
  - **Costs:** A date on every wait, often a guess; five waits on one report need five dates, each moved by hand when the report slips.
- **Option** `dead-event`: A deferral holds an event, or a date where no event exists, and `check` refuses an event that can no longer happen.
  - **Gains:** No guessed dates where an event exists; an event on a retired item is caught as soon as it can no longer come.
  - **Costs:** It catches a retired target but not one that stays proposed for good, which is the common way an event fails to come.
- **Option** `event-alone`: A deferral holds an event or a date, at least one, and an event alone is trusted to come.
  - **Gains:** The simplest form: the author names what the wait is for, and nothing more is asked or checked.
  - **Costs:** An event can fail to come, a report never written or an area never built, and what waits on it then waits for good.

- **Chosen:** `backstop`. Because: A deferral that waits on a report that nobody has to write then still comes back.
- **Rejected:** `date-each`. Because: One backstop at the end of a chain serves every deferral that waits on it. This option was put first.
- **Rejected:** `dead-event`. Because: It finds a retired target, not one that stays proposed for good.
- **Rejected:** `event-alone`. Because: An event that never comes leaves its waits forgotten, which deferral exists to stop.

### <a id="review-d026"></a>REVIEW-D026 What counts as a backstop at the end of a chain

> A backstop fires by itself at a date: a fixed date, or a review on a schedule.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `backstop`, `review`

**Summary.**

Every chain of waits ends in a **backstop**, which is sure to bring it back (REVIEW-D025). This decides what may serve as one: only a deadline, also a review on a schedule, a point in the project such as a release, or a list of open work that stays in sight.

**Overview.**

A **chain** of events is a wait on an event that is itself a wait. Its backstop is the one part that does not depend on someone doing the planned work.

A date fires by itself. A point in the project, such as a release, fires when the project gets there, which may be never. A list shown on every run fires nothing; it relies on someone reading it.

It touches what a review point holds (REVIEW-D005), the event fired when a backstop's date passes (REVIEW-R010), and the check on a chain with no backstop (REVIEW-R005), whose level the configuration sets.

**Detail.**

**Shapes.**

```text
deadline:  MODEL-S010 ends 2027-02-01
schedule:  MODEL-A003 review every 90 days
release:   VIEW-D003 --until release:1.0
open list: check prints "open work: EV-007 (3 waits)" on every run
```

**Hard cases.**
- A release that slips for a year: everything behind it waits a year.
- A review on a schedule that nobody holds: the date still passes, and the item is due.
- A list read past on every run, which is the forgetting deferral exists to stop.

**Record.**

Batch 6, question 4 (2026-11-25) asked what ends a chain: only a deadline; a deadline or a fixed point in the project, such as a release; or a deadline or a list of open work that every `check` shows. It also asked whether a chain with no backstop is refused or warned about; the answer put that level in the configuration (REVIEW-R005). The answer took a deadline or a review on a schedule.

It was first ruled together with where the bound of a wait sits, as REVIEW-D003, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D003](../areas/REVIEW.md#review-d003) How a wait on an event is kept from waiting for good (retired); [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point; [REVIEW-D025](../areas/REVIEW.md#review-d025) Where the bound of a wait sits; [REVIEW-R005](../areas/REVIEW.md#review-r005) Every chain ends in a backstop; [REVIEW-R010](../areas/REVIEW.md#review-r010) A backstop fires at its date

**Question.** What can end a chain of events as its backstop?

- **Option** `date`: A date that fires by itself: a deadline, or a review on a schedule.
  - **Gains:** Every chain is sure to come back, and a review that recurs serves as a backstop with no date to move by hand.
  - **Costs:** A date to set where none is known, and a backstop months away still lets a forgotten event wait that long.
- **Option** `deadline`: Only a deadline, a fixed date written on the chain.
  - **Gains:** One form to check and show, and always sure to fire.
  - **Costs:** An item reviewed on a schedule needs a deadline written beside it, and moved by hand at each review.
- **Option** `open-list`: A deadline, or a list of open work that every `check` shows until it is done.
  - **Gains:** No date to guess where none is known; the open work stays in sight on every run.
  - **Costs:** A list shown on every run is soon read past, and nothing in it is sure to bring a wait back.
- **Option** `release`: A deadline, or a fixed point in the project, such as a release.
  - **Gains:** A wait can follow the project's own milestones, with no date to guess.
  - **Costs:** A release can slip for good, so what waits on it can wait for good too.

- **Chosen:** `date`. Because: A date fires by itself, and a review on a schedule is one too.
- **Rejected:** `deadline`. Because: A review on a schedule is as sure to fire as a fixed date, and would need one written beside it.
- **Rejected:** `open-list`. Because: A list that every check shows is still ignored, which is the forgetting that deferral exists to stop.
- **Rejected:** `release`. Because: A release can be put off for good, and what waits on it with it.

### <a id="review-d027"></a>REVIEW-D027 Whether spottor checks items that rest on weak grounds

> An item on weak grounds waits for them to grow more sure or records why not, and check reports it otherwise.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grounds`

**Summary.**

Whether spottor makes an item that rests on weak grounds either wait for them to grow more sure, or record why it goes ahead. A choice made for lack of confidence can flip when the grounds improve, and nothing brings it back by itself.

**Overview.**

An item's **grounds** are the assumptions and reports it rests on. A ground is **weak** when its grade, how sure the spec is of it, is low. A fall in a ground's grade brings the items that cite it back (REVIEW-D004); a rise does not.

The problem: a decision that rejected an option for lack of confidence may choose differently once the ground is more sure. It can wait on the event "the grade of X reaches high", but only if someone remembers to write that wait.

The wait's backstop is the ground's own review point (REVIEW-D005). The way of setting how strict a check is follows F42: one scheme for every such check. Which kinds the check covers is a question of its own (REVIEW-D028).

**Detail.**

**Scenario.** A decision chose SQLite over Postgres, resting on an assumption at low confidence that one machine holds the load. Should the assumption rise to high, the choice may flip.

**Hard cases.**
- Every item of a young spec rests on low grounds: a check asks for dozens of waits or reasons.
- A reason that explains a weak ground away, with no record of who wrote it.

**The two ways out**, for an item resting on assumption CORE-A002 at low:

```text
wait:    spottor defer CORE-D003 --act review --until CORE-A002:high --reason "..."
reason:  review.weak_grounds = {"CORE-A002": "SQLite ships at once; a move costs a week."}
```

**Comparable tools.** rustc and clippy set allow, warn or deny per lint; an allowed lint can carry a reason written beside it.

**Record.**

In session 2, batch 7 (2026-11-25), after the question of what counts as a fall, nikessel asked how an item that waits on a grade rising is kept from being forgotten: the event must be defined, guidance must say which kinds should wait on it, and something down the chain must end in a time. Question 6 of that batch then asked whether spottor checks it, with three options; F42 and F43 were raised in the answer.

It was first ruled together with which kinds the check covers, as REVIEW-D006, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point; [REVIEW-D006](../areas/REVIEW.md#review-d006) Whether an item on weak grounds has to wait or say why (retired); [REVIEW-D028](../areas/REVIEW.md#review-d028) Which kinds the weak-grounds check covers; [REVIEW-R006](../areas/REVIEW.md#review-r006) Weak grounds wait or say why

**Question.** Does spottor make an item on weak grounds wait for them to grow more sure, or record why it does not wait?

- **Option** `enforced`: A check: an item on a weak ground waits on its rise or records why not, and a breach is refused or warned about as the configuration sets.
  - **Gains:** The one case that matters cannot be forgotten, and each spec sets how hard the check bites.
  - **Costs:** A wait or a reason to write for each item it reaches, and a level to choose.
- **Option** `guide`: Say it in the guide only: an agent or author reads which items should wait on a rise, and spottor checks nothing.
  - **Gains:** No check, no configuration, no churn; the author judges each case.
  - **Costs:** The rule lives in memory: an item written on a weak ground, with no wait, stays as it is when the ground grows more sure.

- **Chosen:** `enforced`. Because: An option rejected for lack of confidence can win once the grounds grow more sure.
- **Rejected:** `guide`. Because: The one case that matters is then forgotten.

### <a id="review-d028"></a>REVIEW-D028 Which kinds the weak-grounds check covers

> The configuration sets which kinds the weak-grounds check covers.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:options:human_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Briefing 2: the item model
- **Terms:** `grounds`, `kind`

**Summary.**

An item on weak grounds waits for them to grow more sure or says why not (REVIEW-D027). This decides which kinds of item that check reaches: decisions only, every kind that rests on grounds, or whatever each spec sets.

**Overview.**

Requirements (through `cites`) and decisions (through `grounds`) are the kinds that rest on assumptions and reports.

The case for decisions only: a decision that rejected an option for lack of confidence can flip when its grounds grow more sure; a requirement under a weak ground does not change. The case for both: F43 leans the defaults strict, since an agent absorbs much of the churn. One scheme for all such settings is F42's.

Which kinds a spec covers by default is asked apart (REVIEW-Q004).

**Detail.**

**Scenario.** A requirement serves a need of low confidence. Should the need grow more sure, the requirement stays as it is. A check that covers requirements asks for a wait or a reason on it anyway.

**Shape.**

```toml
[review]
weak_below = "medium"
weak_kinds = ["decision"]        # or ["decision", "requirement"]
```

**Hard cases.**
- Every requirement of a young spec rests on low grounds: covering them asks for dozens of waits or reasons.
- A kind added later that rests on grounds: a fixed reach has to be changed in spottor itself.

**Record.**

Session 2, batch 7, question 6 (2026-11-25) offered the check for every item that cites a ground below a set confidence, or for decisions only; the agent put decisions only first. The answer set the reach in the configuration, which went past the options put to it.

It was first ruled together with whether the check exists, as REVIEW-D006, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D006](../areas/REVIEW.md#review-d006) Whether an item on weak grounds has to wait or say why (retired); [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds; [REVIEW-Q004](../areas/REVIEW.md#review-q004) Which kinds the weak-grounds check covers; [REVIEW-R006](../areas/REVIEW.md#review-r006) Weak grounds wait or say why

**Question.** Which kinds of item does the check on weak grounds reach?

- **Option** `configured`: A key in the configuration sets which kinds the check covers.
  - **Gains:** Each spec tunes the churn: decisions only, or every kind that rests on grounds.
  - **Costs:** A configuration key and a default to choose.
- **Option** `decisions`: Decisions only, fixed: a decision on a ground below a set confidence waits on its rise or says why.
  - **Gains:** It covers the kind whose choice can flip, and spares requirements, which a surer ground does not change.
  - **Costs:** A requirement that was shaped by a weak ground is never asked; the reach is fixed for every spec.
- **Option** `every-item`: Every item that cites a ground below a set confidence, fixed.
  - **Gains:** No case is missed, whatever the kind; one rule to state.
  - **Costs:** Every requirement under a low need asks for a wait or a reason, though a surer need changes none of them.

- **Chosen:** `configured`. Because: Each spec can then set how many waits and reasons it asks for.
- **Rejected:** `decisions`. Because: The reach would be fixed, where each spec has to be able to set it. This option was put first.
- **Rejected:** `every-item`. Because: Its reach is fixed, where each spec has to be able to set which kinds it covers.

### <a id="review-d029"></a>REVIEW-D029 When an item counts as taken without a human

> An item is taken without a human until a person reviews it.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `review`

**Summary.**

Items the agent took alone need more context and a human's look. This decides which items count as taken without a human, so that the viewer, `show` and a later study of the agent's choices agree on what a person still has to see.

**Overview.**

When an agent decides for a human, it writes `on_behalf`: whom it acted for, and a grade of how sure it is that the human would agree (F47). Every write also records its **mode**, how much the agent decided (AUTO-D017).

What counts as taken without a human could be read from the first write (its mode or its author), from `on_behalf`, or be a state that something ends.

How a person's review is held is a question of its own (REVIEW-D030). When a human last saw an item is REVIEW-D021's.

It touches what a decision shows first (VIEW-D007) and NEED-005: the human keeps knowing what was built and why.

**Detail.**

**Scenarios.**
- The agent took AUTO-D009 overnight, graded low. nikessel reads it and agrees. Is it still taken without a human?
- The agent writes a requirement alone. It carries no `on_behalf`, since `on_behalf` is for decisions.
- The agent writes nikessel's ruling at the rung `options`, human first.

**Hard cases.**
- A rule read from the first write never changes: an item reviewed and agreed still counts as the agent's.
- A rule on decisions only leaves requirements and needs that the agent wrote alone unmarked.

**Record.**

Decision-context batch 1 (2026-11-26), question 1, asked what counts as decided without a human, with four options: a decision with `on_behalf`; any decision first written at `autonomous` or `recommend`; any decision an agent wrote; or the first, for every kind. nikessel answered none of the four: "not decided together with a human: everything the agent decided overnight. Once nikessel has reviewed it, it is decided with a human", a state that review ends.

It was first ruled together with how a review is held, as REVIEW-D019, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-005](../needs.md#need-005) The human keeps knowing what was built; [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [REVIEW-D019](../areas/REVIEW.md#review-d019) How a person's review of an item is held (retired); [REVIEW-D021](../areas/REVIEW.md#review-d021) When a human last saw an item (retired); [REVIEW-D030](../areas/REVIEW.md#review-d030) How a person's review of an item is held; [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first

**Question.** What makes an item count as taken without a human, and what ends it?

- **Option** `agent-author`: Any decision whose author is an agent, at any rung.
  - **Gains:** The simplest rule: who wrote it, read from the writes alone.
  - **Costs:** A ruling of nikessel's that the agent wrote down counts as the agent's.
- **Option** `every-kind`: `on_behalf` on decisions, and the same rule for requirements and the other kinds an agent writes alone.
  - **Gains:** Every kind is covered, from one field.
  - **Costs:** Every kind needs `on_behalf`, and it still stays after a person agrees.
- **Option** `first-write`: Any decision whose first write is at `autonomous` or `recommend`, whoever it was for.
  - **Gains:** Read from the writes alone, with nothing for the agent to add.
  - **Costs:** A decision the agent proposed and nikessel agreed counts as unattended, and a review never ends it.
- **Option** `on-behalf`: A decision with `on_behalf`: the agent took it for a named human.
  - **Gains:** Read from one field the agent already writes, for every decision.
  - **Costs:** Requirements and other kinds carry no `on_behalf`, and a decision keeps it after a person agrees.
- **Option** `until-review`: A state that a review ends: an item is taken without a human until a person reviews it.
  - **Gains:** It follows what a human knows, for any kind of item.
  - **Costs:** A review has to be recorded, and an item read with no word stays the agent's.

- **Chosen:** `until-review`. Because: An item the agent decided alone is decided with a human once a person has reviewed it.
- **Rejected:** `agent-author`. Because: It counts as the agent's a ruling that came from a human.
- **Rejected:** `every-kind`. Because: It never ends once a person has reviewed the item.
- **Rejected:** `first-write`. Because: It never ends, and it counts as the agent's a choice that a human accepted.
- **Rejected:** `on-behalf`. Because: It never ends, and it leaves out every kind but decisions.

### <a id="review-d030"></a>REVIEW-D030 How a person's review of an item is held

> The person, date, outcome and note of a review join the context of the item.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Terms:** `context`, `review`

**Summary.**

An item taken without a human stays that way until a person reviews it (REVIEW-D029). This decides how that review is held in the item, so that the viewer, `show` and a later study of the agent's choices can all tell what a person has seen and what they said.

**Overview.**

When an agent decides for a human, it writes `on_behalf`: whom it acted for, and a grade of how sure it is that the human would agree (F47). The choices it is least sure of can then be found and reviewed first.

Every item holds a **context**: why it exists and what was weighed, kept outside its meaning (MODEL-D036). Every item also moves through one **lifecycle**: proposed, active, later, retired (MODEL-D003).

A person's **review** here is their feedback on an item: they agreed with it, or asked for a change, and said something about it.

It touches when a human last saw an item (REVIEW-D021), who records the review (REVIEW-D020), and NEED-003: whether the agent's confidence matched what the human found.

**Detail.**

**Scenario.** The agent took AUTO-D009 overnight, graded low. nikessel reads it and changes the choice.
- A review entry: the item gains `{date, by: nikessel, outcome: changed, note}`, and `on_behalf` keeps its low grade, so a later count can ask how many low-graded choices were changed.
- Clear: `on_behalf` is removed, and the item reads as if a human had taken it.
- Status: the item moves to a state such as `reviewed`, beside `active`.
- Owner: the item's author becomes nikessel, and the agent's version stays in the history of writes.

**Hard cases.**
- A review that agrees and changes nothing.
- The agent changes the item again after the review (REVIEW-D020).
- A decision reviewed, then superseded: where does the review go?

**Record.**

Decision-context batch 1 (2026-11-26), question 4, asked what happens to the context once a human has reviewed it: it stays, with the human's ruling beside it; the author becomes the human, the agent's version kept in the history; or it may be cut back. nikessel answered that what the human decided on review is added to the context. Part 3 of the design of context (`docs/drafts/context-writing.md`, 2026-11-26) then set out three ways to hold the review.

It was first ruled together with what counts as taken without a human, as REVIEW-D019, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [MODEL-D003](../areas/MODEL.md#model-d003) Whether every kind shares a lifecycle; [MODEL-D036](../areas/MODEL.md#model-d036) Where the context of an item is kept; [REVIEW-D019](../areas/REVIEW.md#review-d019) How a person's review of an item is held (retired); [REVIEW-D020](../areas/REVIEW.md#review-d020) Who records the review a person gives; [REVIEW-D021](../areas/REVIEW.md#review-d021) When a human last saw an item (retired); [REVIEW-D029](../areas/REVIEW.md#review-d029) When an item counts as taken without a human

**Question.** How is a person's review of an item held in the item?

- **Option** `clear`: When a person reviews the item, `on_behalf` is removed, so the item reads as decided with a human.
  - **Gains:** Nothing to add to the format; an item either carries `on_behalf` or not, and every reader sees at once which.
  - **Costs:** How sure the agent was is lost, along with what the person said, so no one can later compare confidence with outcome.
- **Option** `entry`: A review entry in the context: the person, the date, the outcome and a note; `on_behalf` stays as it was.
  - **Gains:** The agent's confidence and the person's verdict sit side by side, so they can be compared later; the lifecycle is untouched.
  - **Costs:** An item keeps saying the agent took it, even after a person agreed; a reader has to look at the entries to learn it was reviewed.
- **Option** `owner`: The item's author becomes the person who reviewed it, and the agent's version stays in the history of writes.
  - **Gains:** The item says plainly who answers for it; the history still shows the agent wrote it first.
  - **Costs:** The latest write no longer says who wrote the text and at which mode; what the person said has no place.
- **Option** `status`: A new state in the lifecycle, such as `reviewed`, which the item enters when a person reviews it.
  - **Gains:** Every list and view that filters by state can show what is reviewed; one field answers the question.
  - **Costs:** Review is about who saw the item, not where it stands, so the state mixes two things; every kind and check has to handle one more state.

- **Chosen:** `entry`. Because: Keeping the record lets the confidence of the agent be compared later with what the person found.
- **Rejected:** `clear`. Because: How sure the agent was would be lost.
- **Rejected:** `owner`. Because: The writes would then no longer say who wrote each version and at which mode, and what the person said would have no place.
- **Rejected:** `status`. Because: A review says who saw the item, not where it stands, so one lifecycle stays.

### <a id="review-d031"></a>REVIEW-D031 What counts as a human having seen an item

> A human last saw an item at the latest write by a person, write by an agent below autonomous, or review by a person. If there is none, no human has seen it.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `review`

**Summary.**

The viewer and the agent choose how much of an item's context to show by how long ago a human last saw it, and a decision no human has seen is shown blind (VIEW-D007). This decides what counts as a human having seen it, so the date is honest and every reader gets the same answer.

**Overview.**

Every write records its **mode** (how much the agent decided, as a rung from `facts_only` to `autonomous`) and its author: a person, or an agent and the human it acts for (AUTO-D017, AUTO-D018). A person's feedback is a review entry in the context (REVIEW-D030).

The viewer shows `summary` for an item seen within 7 days, `overview` within 30, `detail` within 90, and everything after that or if never; the guide tells the agent the same (VIEW-D008). Never counts as the longest time ago.

How a change by the agent alone after a human saw the item counts is a question of its own (REVIEW-D032).

It touches REVIEW-R020 and writes of context at `autonomous` (AUTO-D016).

**Detail.**

**Scenarios.** Which of these mean a human saw the item?
- The agent created it at `autonomous`, working alone overnight.
- The agent amended it at the rung `recommend`, agent first: it proposed, and nikessel agreed.
- The agent wrote nikessel's ruling at the rung `options`, human first.
- nikessel opened its page in the viewer yesterday and said nothing.
- nikessel reviewed it a year ago, and nobody has touched it since.

**Hard cases.**
- One message agrees with twenty items at once.
- A read in the viewer cannot be told apart from the agent's read of the same file.

**Shape** of what a reader sees:

```text
MODEL-D023 Every item carries its context
  decision, active since 2026-11-26
  last seen by a human 2026-11-26
```

**Record.**

Round 1 of the design of context (2026-11-26, `docs/drafts/context-writing.md`): nikessel asked that the viewer pick its default depth "from one metric: the time since a human last looked at the item", with never as the longest possible time. Decision-context batch 1 had ruled the same day that the viewer keeps no state of its own for the time being.

Session 2, batch 11, follow-up 2 (2026-11-25) put off whether opening a view counts as the human's activity until the views topic, and at the latest 2027-01-25. Part 3 of the draft set out three options; the agent put first the recorded events.

It was first ruled together with how a later change by the agent counts, as REVIEW-D021, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [AUTO-D016](../areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context; [AUTO-D017](../areas/AUTO.md#auto-d017) What carries a mode; [AUTO-D018](../areas/AUTO.md#auto-d018) Who is recorded beside a mode; [REVIEW-D021](../areas/REVIEW.md#review-d021) When a human last saw an item (retired); [REVIEW-D030](../areas/REVIEW.md#review-d030) How a person's review of an item is held; [REVIEW-D032](../areas/REVIEW.md#review-d032) How a change by the agent alone after a human saw an item counts; [REVIEW-R020](../areas/REVIEW.md#review-r020) When a human last saw it; [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first; [VIEW-D008](../areas/VIEW.md#view-d008) How deep a context is shown, and who picks

**Question.** What counts as a human having seen an item, and so gives the date a human last saw it?

- **Option** `opened`: The recorded events, and the viewer also records each time a person opens an item.
  - **Gains:** A human's quiet reading counts, so items read but not commented on are shown at a shallower depth.
  - **Costs:** The viewer has to keep state or write to the spec; opening a page is not reading it; a read cannot be told from the agent's.
- **Option** `recorded`: Recorded events only: a write by a person, a write by an agent at a rung below `autonomous`, and a review entry by a person; with none, never.
  - **Gains:** The answer comes from the spec alone, so `show`, the views and the viewer agree, and git keeps it.
  - **Costs:** Reading without a word leaves no trace, so an item a human read closely can still show as never seen.
- **Option** `rung`: No date: only whether a human ever took part, from the rungs of the writes.
  - **Gains:** One yes or no per item, simple to compute and to show; nothing depends on the date.
  - **Costs:** An item seen a year ago shows like one seen yesterday, so the depth of what is shown cannot follow time.

- **Chosen:** `recorded`. Because: Each one is in the spec, so every reader gets the same answer without state in a viewer.
- **Rejected:** `opened`. Because: It needs state in the viewer, and opening is not reading.
- **Rejected:** `rung`. Because: An item seen a year ago would show like one seen today.

### <a id="review-d032"></a>REVIEW-D032 How a change by the agent alone after a human saw an item counts

> A change by an agent at autonomous after a human last saw an item keeps the date, and marks the item changed since.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap

**Summary.**

A human saw an item at a recorded point (REVIEW-D031); later the agent changes it alone. This decides whether the human still counts as having seen it, and whether the change is shown, so that a fix the human has not read is not taken as known.

**Overview.**

The date a human last saw an item sets how much of its context the viewer shows (VIEW-D008), and a decision no human has seen is shown blind (VIEW-D007). A write at `autonomous` is not a human seeing the item.

Three answers: the date stays and the item is marked changed since; the item counts as never seen, as if it were new; or the date stays with no mark.

It touches REVIEW-R021, which shows the mark, and what the viewer shows first.

**Detail.**

**Scenario.** nikessel reviewed MODEL-D023 on 2026-11-26. On 2026-11-27 the agent rewords its overview at `autonomous`.
- Marked: "last seen by a human 2026-11-26, changed since"; the viewer shows it from `overview` at least.
- Never seen: the decision shows blind again, everything unfolded.
- No mark: it shows as seen on 2026-11-26, and the change may pass unnoticed.

**Hard cases.**
- A small fix to an item the human knows well: as never seen, it reopens in full.
- Many small changes in a row: the mark stays until the human looks again.

**Record.**

Round 3 of the design of context (2026-11-26, `docs/drafts/context-writing.md`, question 4) asked how a change by the agent at `autonomous` after a human last saw the item counts, with three options: the date stays and the item is marked "changed since you last saw it", the viewer showing it from `overview` at least; as never seen; or the date stays with no mark. nikessel agreed to the first.

It was first ruled together with what counts as a human having seen an item, as REVIEW-D021, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D021](../areas/REVIEW.md#review-d021) When a human last saw an item (retired); [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [REVIEW-R021](../areas/REVIEW.md#review-r021) Changed since a human saw it; [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first; [VIEW-D008](../areas/VIEW.md#view-d008) How deep a context is shown, and who picks

**Question.** When an agent changes an item at autonomous after a human last saw it, how does the change count?

- **Option** `marked`: The date stays, and the item is marked changed since a human last saw it; the viewer shows it from `overview` at least.
  - **Gains:** The human sees that something changed, with no need to read it all again.
  - **Costs:** One more state to show.
- **Option** `never-seen`: The item counts as never seen: blind first, everything shown.
  - **Gains:** No change by the agent alone can pass as known.
  - **Costs:** A small fix to an item the human knows well reopens it in full.
- **Option** `no-mark`: The date stays, with no mark of the change.
  - **Gains:** Nothing more to record or show, and the item reads as seen.
  - **Costs:** The human may not notice the change, and may take a version they never read as known.

- **Chosen:** `marked`. Because: The human then sees the change without reading the whole item again.
- **Rejected:** `never-seen`. Because: A small fix would show in full again an item the human knows well.
- **Rejected:** `no-mark`. Because: The human might not see that the item changed.

## Questions

### <a id="review-q002"></a>REVIEW-Q002 Whether a delegated decision's grade and a need's grade bring citing items back

> Does a fall in a delegated decision's grade, or in a need's grade for a user group, bring back the items that rest on them?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A fall in the grade of an assumption or a report brings back the items that cite it. Two other grades bring nothing back when they fall: the grade on a decision the agent took for a person, and a need's grade for each user group.

**Overview.**

A **grade** says how sure the spec is. A citation **pins** its target: it holds the target's revision (a hash of its meaning) and, for a graded target, its grade. The citing item is **due** when the revision moves or the grade falls (REVIEW-D004).

Two more grades:
- a **delegated decision** (one the agent took for a person) holds in `on_behalf` the agent's confidence that the person would choose the same;
- a need holds a grade on each link to a user group: how sure it is that the group has the need.

What spottor does today: a decision has no grade of its own, and `on_behalf` is outside its revision; a link to a parent need pins only the need's statement. So `spottor review CLI-D021 --grade low` makes nothing due, and the weak-grounds check (REVIEW-D027) reads neither.

**Suggested:** on-behalf. F47 asks that the agent's least sure choices fall out of the method, down to the code resting on them; a need's grade is about who has the need, not about the requirements under it.

**Why you:** it weighs how far the agent's re-grading ripples through your spec against a re-pin of every citation of a delegated decision.

**Detail.**

**Scenarios.**
- CLI-D021 was delegated at medium. The agent learns the person dislikes it and lowers the grade to low. CLI-R004 rests on it. Should it come back?
- LANG-D005 is delegated at low. A trial in a copy of this spec: `review LANG-D005 --grade very_low` left LANG-R003, which cites it, not due, and raised no weak-grounds warning.
- NEED-008's link to GROUP-001 falls from high to low. MODEL-R001, MODEL-R006 and MODEL-R013 refine NEED-008.

Each `on_behalf` grade has its own review point, at which the decision itself comes due.

**Scale in this spec.** 73 of 141 live decisions are delegated (4 at low, 37 at medium, 30 at high, 2 at very high), all but ANCHOR-D011 with a review point on 2027-01-25. 90 requirements hold 99 citations of them.

**Hard cases.**
- A need with several groups: which fall counts? spottor refuses `review --grade` on such a need; each link is graded with `link`.
- A session of re-grading brings many items back at once.

**What a citation would pin:**

```json
"cites": {"decisions": {"CLI-D021": {"revision": "af6450dc02eb",
                                     "grade": {"confidence": "medium"}}}}
```

**Record.**

nikessel ruled in session 2, batch 7 (2026-11-25) that an item comes back when the grade of an item it cites falls (REVIEW-D004). F39 put a grade on each link from a need to a user group. F47 (2026-11-25) asked that the agent's least sure choices "fall out of the method, as the decisions resting on low grades". The review pass found that REVIEW-R002 speaks of "the grade of an item", which these two grades do not meet, and left it for a ruling (RV-RULE-02), since counting the delegated grade means re-pinning every citation of a delegated decision.

- **Refers to:** [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [REVIEW-R002](../areas/REVIEW.md#review-r002) A fallen grade is due; [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds; [CLI-D021](../areas/CLI.md#cli-d021) What spottor does with output too long for its caller; [NEED-008](../needs.md#need-008) A reader knows how far to trust each item

- **Option** `both`: Both count: a citation of a delegated decision pins its grade, and a requirement's link to its parent need pins the need's grades for its groups.
  - **Gains:** One rule for every grade; a fall in a delegated choice or in a need's users reaches all the way to the code.
  - **Costs:** A format change and a re-pin of 99 citations and every parent link to a need; a rule for which of a need's groups counts; many items back after a session of re-grading.
  - **Shape** (summary):

    ```json
    "parent": {"NEED-008": {"revision": "…", "grades": {"GROUP-001": {"confidence": "high"}}}}
    ```

- **Option** `neither`: Neither counts: only assumptions and reports bring citing items back by a fall in grade. A delegated decision or a need comes back alone, at its own review point.
  - **Gains:** No change to the format; an agent re-grading its own guess does not ripple through the spec.
  - **Costs:** A fall in confidence in a delegated decision leaves the requirements built on it quiet, and a need whose users turn out few keeps its requirements quiet too.
  - **Shape** (summary):

    ```json
    "cites": {"decisions": {"CLI-D021": {"revision": "af6450dc02eb"}}}
    ```

- **Option** `on-behalf`: Only the delegated grade counts: a citation of a delegated decision pins its grade, and a need's grades stay with the need.
  - **Gains:** It covers the case where the agent stood in for a person; a need's grade is about who has the need, not about the requirements under it.
  - **Costs:** The same re-pin of 99 citations; two kinds of grade that behave differently, for a reader to learn; the need's case stays open.
  - **Shape** (summary):

    ```json
    "cites": {"decisions": {"CLI-D021": {"revision": "af6450dc02eb", "grade": {"confidence": "medium"}}}}
    ```


- **Answer:** open

### <a id="review-q003"></a>REVIEW-Q003 How the reason for not waiting on weak grounds is written

> How does an author record why an item does not wait on the weak grounds it rests on?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

An item on weak grounds waits for them to grow more sure or records why it does not (REVIEW-D027). spottor holds the reason in the item's file, and no command writes it: the author edits the JSON by hand.

**Overview.**

An item's **grounds** are the assumptions and reports it cites. A ground is **weak** when its confidence is below `[review] weak_below` (medium by default). `check` reports an item on weak grounds that neither waits nor says why as `R003 weak-grounds`, a warning by default that `[lints]` can raise.

The reason is one sentence per weak ground, in the item's `review.weak_grounds`, keyed by the ground's id. R003's help tells the author to write it there. No command does; an item's `allow` list is also written only by hand. A hand edit is checked after (a key naming no item is a broken link), but it records no **mode** (how far a person took part) and no author, and no **ceiling** (the highest mode an area allows) applies to it.

No ground in this spec is below medium, so R003 fires nowhere yet.

**Suggested:** review-flag. A reason that lets an item go ahead on weak grounds is a choice, and every other choice in the spec carries a mode and an author (F47).

**Why you:** it weighs an audit trail against one more flag, which is your principle F7 to apply.

**Detail.**

**Scenario.** CORE-D003 chose SQLite over Postgres and rests on assumption CORE-A002, "one machine holds the whole load", graded low. The author goes ahead: "SQLite ships at once; a move to Postgres costs a week." How does that sentence reach the file?

**Hard cases.**
- An agent explains a weak ground away. With a hand edit, nothing records who did.
- A ground that grows more sure: the reason stays, unused.

**What the file holds:**

```json
"review": {"weak_grounds": {"CORE-A002": "SQLite ships at once; a move to Postgres costs a week."}}
```

**Comparable tools.** toulmin 0.6.0 took a reason for a warning as a flag on its change commands (`CODE=WHY`). rustc's `#[allow(lint, reason = "...")]` is written by hand in the source.

**Record.**

nikessel ruled in session 2, batch 7, question 6 (2026-11-25) that an item on weak grounds waits on their rise or records why not. The review pass found that the reason has no command, listed it among choices left for a person, and wrote it up with the reach of the check as one ruling (RV-RULE-10). F7: "a rule goes into the tool's types when it can be enforced, or when the audit trail is wanted."

- **Refers to:** [REVIEW-D027](../areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds; [REVIEW-R006](../areas/REVIEW.md#review-r006) Weak grounds wait or say why

- **Option** `allow`: One command writes every reason an item holds for a check: the reason for a weak ground and the codes it allows on itself.
  - **Gains:** Both fields written only by hand get one checked way in, with a mode and an author.
  - **Costs:** A new command with its own rules, larger than a flag; two kinds of reason under one name.
  - **Shape** (summary):

    ```text
    spottor allow CORE-D003 R003 --ground CORE-A002 --why "SQLite ships at once."
    ```

- **Option** `hand`: A hand edit: the author types the sentence into `review.weak_grounds` in the item's file, and `check` reads it.
  - **Gains:** Nothing new to build; the format already holds the reason; weak grounds are rare.
  - **Costs:** The reason carries no mode and no author and passes no ceiling, so an agent can explain a weak ground away with no record; the author has to know the JSON shape.
  - **Shape** (summary):

    ```json
    "review": {"weak_grounds": {"CORE-A002": "SQLite ships at once."}}
    ```

- **Option** `review-flag`: A flag on `review` writes the reason through the checked write, with a mode, an author and a ceiling.
  - **Gains:** The reason has an audit trail as any other choice; the author needs no JSON; the write is refused when the ground does not exist.
  - **Costs:** A new flag to build, test and document, for a case that fires nowhere in this spec yet.
  - **Shape** (summary):

    ```text
    spottor review CORE-D003 --weak-ground CORE-A002 --why "SQLite ships at once."
    ```


- **Answer:** open

### <a id="review-q004"></a>REVIEW-Q004 Which kinds the weak-grounds check covers

> Is the set of kinds that the weak-grounds check covers fixed, or set in the configuration?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

The check that an item on weak grounds waits or says why covers requirements and decisions, fixed in the code. The ruling it rests on (REVIEW-D028) set its reach in the configuration, with a default.

**Overview.**

A ground is **weak** when its confidence is below `[review] weak_below`. Requirements (through `cites`) and decisions (through `grounds`) are the only kinds that rest on assumptions and reports, and the check covers both. The configuration sets the threshold and the level (`[lints]`), not the kinds.

The case for decisions only: a decision that rejected an option for lack of confidence can flip when its grounds grow more sure; a requirement under a weak ground does not change. The case for both: F43 leans the defaults strict, since an agent absorbs much of the churn. One scheme for all such settings is F42's; the default was left to session 11.

**Suggested:** config-both. It follows the ruling as worded, keeps the strict default that F43 asks for, and a spec that wants only decisions narrows it in one line.

**Why you:** the ruling is yours and the code departs from it, and the default was left for you to set.

**Detail.**

**Scenarios.**
- A young spec whose needs are all at low confidence: with requirements covered, every requirement asks for a wait or a reason.
- A spec that wants decisions checked only: with the reach fixed, it lowers R003 as a whole, or writes a reason on every requirement.

**The shapes:**

```toml
[review]
weak_below = "medium"
weak_kinds = ["decision", "requirement"]
```

**Record.**

The record of nikessel's answer to session 2, batch 7, question 6 (2026-11-25) reads: the check "is the same, but its reach is configured, not fixed to decisions; the default is left to session 11". The review pass found the reach fixed in the code and left it for a ruling, with the way the reason is written (RV-RULE-10).

- **Refers to:** [REVIEW-D028](../areas/REVIEW.md#review-d028) Which kinds the weak-grounds check covers; [REVIEW-R006](../areas/REVIEW.md#review-r006) Weak grounds wait or say why

- **Option** `config-both`: A key sets the kinds, with requirements and decisions by default.
  - **Gains:** Follows the ruling as worded; the strict default catches every case; a spec narrows it in one line.
  - **Costs:** A key to build, test and document; a young spec on low needs gets many warnings until it narrows the key.
  - **Shape** (summary):

    ```toml
    weak_kinds = ["decision", "requirement"]   # the default
    ```

- **Option** `config-decisions`: A key sets the kinds, with decisions only by default.
  - **Gains:** Follows the ruling; the default covers the kind whose choice can flip and spares requirements.
  - **Costs:** A key to build; a requirement shaped by a weak ground goes unchecked unless a spec widens the key.
  - **Shape** (summary):

    ```toml
    weak_kinds = ["decision"]   # the default
    ```

- **Option** `fixed`: Fixed: the check covers requirements and decisions, and no key sets the kinds.
  - **Gains:** One setting fewer to build and document; every kind that can rest on weak grounds is checked.
  - **Costs:** It departs from the ruling on reach; a spec that wants only decisions checked lowers R003 as a whole, or writes a reason on every requirement.
  - **Shape** (summary):

    ```toml
    [review]
    weak_below = "medium"
    ```


- **Answer:** open

### <a id="review-q005"></a>REVIEW-Q005 What reports a wait on an item that does not exist

> Which diagnostic reports a wait whose event names an item that does not exist?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A deferral or a review point can wait on an event that names an item, such as a spike being finished. When that item does not exist, the wait can never come back, and spottor reports it only as a chain of events with no date at its end.

**Overview.**

A **point** is when something comes back: a date, or an **event**. An event can name an item: `MODEL-S007:finished`, `EV-007:written`, `MODEL-A001:medium`. Every chain of events has to end in a **backstop**, a date sure to fire (REVIEW-D025); `R002 chain-without-backstop` reports one that does not, a warning by default. A link to an item that does not exist is `M001 broken-link`, an error the configuration cannot lower (MODEL-R009).

What spottor does today: the items named in points are not among the links M001 checks. A missing item has no review point to bound it, so R002 reports the chain, with its general reason. The rendered views mark the item as missing.

**Suggested:** m001. A missing id is a broken reference wherever it is written; the error refuses the `defer` that names it, before anything is written.

**Why you:** it trades an error that cannot be lowered, which turns the spec red when an item is erased later, against a level each spec sets (F42).

**Detail.**

**Scenario**, tried in a copy of this spec:

```text
spottor defer REVIEW-R010 --act build --until MODEL-S077:finished --reason "The spike decides it."
```

MODEL-S077 does not exist. `defer` wrote and exited 0; `check` exited 0 with one warning: "its deferred build of REVIEW-R010 waits on MODEL-S077 reaching finished, a chain of events that ends in no backstop: no event in it is bounded by a date". The view's Deferred line read "MODEL-S077 (missing)".

The same comes from a hand edit, from an item erased later, or from an old id typed after a `move`: inside a point the old id is not followed to the new one.

**Hard cases.**
- An area's deferrals live in `area.json`, outside the item checks.
- Two diagnostics for one wait is noise; one at a warning can be missed.

**Comparable tools.** make stops with "No rule to make target" when a prerequisite names nothing; a GitHub Actions job whose `needs:` names a missing job fails when the workflow loads. toulmin 0.6.0 reported a reference to a missing item as an error, wherever it was written.

**Record.**

F40 and session 2, batches 5 and 6 (2026-11-25) set that nothing deferred may be forgotten, so every chain ends in a backstop. A later review of the code widened M001 to more fields that name items, and left points out, since which code names the problem needs a ruling (RV-RULE-13).

- **Refers to:** [REVIEW-D025](../areas/REVIEW.md#review-d025) Where the bound of a wait sits; [REVIEW-R005](../areas/REVIEW.md#review-r005) Every chain ends in a backstop; [MODEL-R009](../areas/MODEL.md#model-r009) No broken link; [REVIEW-D009](../areas/REVIEW.md#review-d009) Which events a wait can name

- **Option** `m001`: M001, as a broken link: items named in points count as links, so a missing one is an error that cannot be lowered, and R002 skips that chain.
  - **Gains:** The typo is caught at `defer`; one rule for every id in a file; the help can name what replaced a moved id.
  - **Costs:** R002 has to know what M001 reported; an item erased later turns the spec red until each wait on it is fixed; area deferrals need a pass of their own.
  - **Shape** (summary):

    ```text
    error[M001]: REVIEW-R010 waits on MODEL-S077, which does not exist (broken-link)
    ```

- **Option** `own-code`: A code of its own: a new model check for an event that names a missing item, an error by default with a level the configuration sets.
  - **Gains:** It names the problem exactly, and each spec chooses its level.
  - **Costs:** One more code, close to M001, with a requirement to state it; R002 has to skip such chains.
  - **Shape** (summary):

    ```text
    error[M0xx]: REVIEW-R010 waits on MODEL-S077, which does not exist
    ```

- **Option** `r002`: R002 alone, as it stands: a chain through a missing item is one more chain with no backstop, reported with the general reason.
  - **Gains:** No new code and no second diagnostic; the level stays each spec's to set.
  - **Costs:** The message does not say the item is missing, so the author looks for a missing date; at the default warning the `defer` is written and `check` passes.
  - **Shape** (summary):

    ```text
    warning[R002]: ... waits on MODEL-S077 reaching finished, a chain of events that ends in no backstop
    ```

- **Option** `r002-cause`: R002, naming the cause: as r002, but the reason says that the item does not exist, as it does for an undeclared named event.
  - **Gains:** The author sees the real cause in one diagnostic, with a change to a message only.
  - **Costs:** Still a warning by default, so the write goes through and `check` passes; a broken reference is filed under a check of timing.
  - **Shape** (summary):

    ```text
    warning[R002]: ... waits on MODEL-S077, which does not exist, so the chain ends in no backstop
    ```


- **Answer:** open

### <a id="review-q006"></a>REVIEW-Q006 What spottor does when a report's markdown does not read

> What does spottor do when the markdown file of a report cannot be read?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A report's text lives in a markdown file beside its JSON, and an edit to that file brings back the items that cite the report. When the file is missing or does not read, spottor treats the report as having no text, and says nothing.

**Overview.**

A **report** (EV-001 and so on) is evidence: a JSON item and a markdown file with its text. A review records a hash of the markdown, and when the file changes, the items that cite the report are **due**: brought back for review.

What spottor does today: a markdown file that does not read, because it was moved, renamed or lost, counts as no text. The report is then neither due for an edit, nor re-hashed by a review, which leaves the old hash as it was. Only a context that quotes the report says "the markdown of EV-002 does not read". A trial in a copy of this spec, with the markdown of EV-002 moved away, gave the same `check` output as before: no error.

The review pass found the wider rule unstated: content that does not read is an error, never an absence.

**Suggested:** error. A report whose text is gone backs nothing, and a missing file is almost always a rename or a loss, which an error finds at once.

**Why you:** an error blocks every write in the spec until the file is back, which is a level of strictness for you to weigh (F42, F43).

**Detail.**

**Scenarios.**
- An author renames `research-02-time.md` and forgets the JSON. Every decision that rests on EV-005 still cites it as if nothing happened.
- A clone without the large research files: every report reads as empty.

**Hard cases.**
- A file that exists but is not valid text.
- A review run while the file is missing: it should not record an empty text as reviewed.

**The shapes:**

```text
error:  error[M0xx]: the markdown of EV-002 (briefing-01b-subjects.md) does not read
due:    warning[R001]: MODEL-D004 is due: the markdown of EV-002 does not read
as-is:  (nothing)
```

- **Refers to:** [EV-002](../needs.md#ev-002) Briefing 1b: the subject of a requirement; [REVIEW-R001](../areas/REVIEW.md#review-r001) A changed citation is due

- **Option** `as-is`: Leave it as it is: a markdown file that does not read counts as no text, and nothing is reported.
  - **Gains:** Nothing to build; a clone or a tool that leaves the files out still checks clean.
  - **Costs:** A lost or renamed report goes unseen, and the items resting on it keep citing text that no longer exists.
  - **Shape** (summary):

    ```text
    (no output)
    ```

- **Option** `due`: The items that cite the report come due, as for an edit, with a reason that says the markdown does not read.
  - **Gains:** The items that rest on the report are brought back where they are read; no new code; the level follows the due items.
  - **Costs:** A warning by default, so a write goes through; the report itself is not named as broken, and a review could record its text as empty.
  - **Shape** (summary):

    ```text
    warning[R001]: MODEL-D004 is due: the markdown of EV-002 does not read
    ```

- **Option** `error`: An error that names the file: a report whose markdown does not read is a broken spec, as a broken link is.
  - **Gains:** The rename or loss is found on the next run; one rule for any content that does not read.
  - **Costs:** A write anywhere in the spec is refused until the file is back or the report fixed; a clone without the files is red.
  - **Shape** (summary):

    ```text
    error[M0xx]: the markdown of EV-002 (briefing-01b-subjects.md) does not read
    ```


- **Answer:** open

### <a id="review-q007"></a>REVIEW-Q007 When an author hears of a due item in another area

> When should spottor show an author who works in one area an item that has come due in another area?

- **Status:** proposed since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Deferred:** decide until 2027-01-25: Deferred by nikessel on 2026-11-25, with no research, to a review, or sooner if the churn itself becomes the reminder.
- **Last write:** 2026-11-27 deferred at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel

**Summary.**

Items come due in areas an author is not working on, and switching to them costs focus (F44). This asks when the author is told of such an item: at once, as a count, at a review session, or when someone next works in its area.

**Overview.**

An item is **due** when something brings it back for review: an item it cites changed, a grade fell, a review point or a deferral came (REVIEW-D004, REVIEW-D005). Every `check` lists every due item in the spec, in every area, as a warning (REVIEW-D018); `check --base REV` reports only what is new against a commit.

What a due item blocks (REVIEW-Q008) and how spottor knows the areas in focus (REVIEW-Q009) are asked apart.

**Suggested:** at-once. `--base` already hides what was due before the change, and an author can defer or snooze an item; build more once the churn shows.

**Why you:** it turns on your working habits, and you deferred it yourself until it is a real problem.

**Detail.**

**Scenarios.**
- An author works on the views. An assumption in the item model reaches its review point. Every `check` of the views shows it.
- A report is rewritten, and twelve requirements in four areas come due in one run.
- Nobody works on the language area for two months; its due items pile up.

**The shapes:**

```text
at-once:     warning[R001]: MODEL-A001 is due: its review point 2026-12-25 came   (one line per item)
count:       VIEW: 2 due (shown in full)      MODEL: 3 due      LANG: 1 due
session:     spottor check --due              # run on a schedule, say weekly
next-touch:  LANG-R004 due since 2026-11-01, overdue past 30 days: shown everywhere
```

**Record.**

nikessel raised F44 on 2026-11-25, after the session 2 check-in. Session 2, batch 8 (2026-11-25), question 1 asked when an author hears of a due item in another area, with these four options. nikessel deferred it unanswered, with no research, until it is a real problem, with a review on 2027-01-25.

It was first held with the other two questions of batch 8 as REVIEW-Q001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point; [REVIEW-D018](../areas/REVIEW.md#review-d018) How due items weigh on a check; [REVIEW-Q001](../areas/REVIEW.md#review-q001) Due items from other areas (retired); [REVIEW-Q008](../areas/REVIEW.md#review-q008) What a due item in another area blocks; [REVIEW-Q009](../areas/REVIEW.md#review-q009) How spottor knows which areas are in focus

- **Option** `at-once`: At once: every check lists every due item, in every area, as a warning.
  - **Gains:** Nothing to build and nothing hidden; the author chooses when to run spottor.
  - **Costs:** A session in one area shows due items from every area, and the agent judges alone how long to leave them.
- **Option** `count`: In full for the areas in focus, and one line with a count for each other area.
  - **Gains:** The author stays aware of other areas without being pulled over.
  - **Costs:** A notion of focus to build, and the count is easy to read past.
- **Option** `next-touch`: When someone next works in its area, and everywhere once it is overdue past a grace period.
  - **Gains:** Each due item reaches an author already in its context, where settling it costs least.
  - **Costs:** An area nobody works in hides its due items until the grace period runs out.
- **Option** `session`: At a review session on a schedule, say weekly; ordinary checks hold due items back.
  - **Gains:** One planned switch of context a week instead of many small ones.
  - **Costs:** What is cheap to settle at once waits for the session; a session nobody holds lets items wait.

- **Answer:** open

### <a id="review-q008"></a>REVIEW-Q008 What a due item in another area blocks

> What should a due item block when it is in an area that a change leaves alone?

- **Status:** proposed since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Deferred:** decide until 2027-01-25: Deferred by nikessel on 2026-11-25, with no research, to a review, or sooner if the churn itself becomes the reminder.
- **Last write:** 2026-11-27 deferred at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel

**Summary.**

A gate is a check that has to pass before a change is pushed. This asks whether a due item in an area the change does not touch should fail that gate, so that an author is not held up by work elsewhere, without letting that work wait for good.

**Overview.**

An item is **due** when something brings it back for review (REVIEW-D004, REVIEW-D005). Every `check` reports each due item as a warning, and the levels configuration decides whether due items fail a gate (REVIEW-D018). toulmin 0.6.0's strict gate failed on any due item in the spec, whatever area the change touched.

When an author hears of such an item (REVIEW-Q007) and how spottor knows the areas in focus (REVIEW-Q009) are asked apart.

**Suggested:** any, as the levels set. Due items are warnings by default, so nothing blocks unless a spec asks for it.

**Why you:** it sets what holds your pushes back, and you deferred it yourself until it is a real problem.

**Detail.**

**Scenarios.**
- An author fixes a typo in a view's guide. An assumption in the item model came due yesterday. Should the push wait?
- An area nobody works in collects due items for months.

**Hard cases.**
- A due item in an area the change depends on: it may matter to the work at hand.
- An agent working alone: holding back too much stops it on the human.

**Record.**

Session 2, batch 8 (2026-11-25), question 2 asked what a due item blocks: any; only in areas the change touches; nothing; or touched areas, plus anything overdue past a grace period everywhere. nikessel deferred it unanswered, with no research, until it is a real problem, with a review on 2027-01-25.

It was first held with the other two questions of batch 8 as REVIEW-Q001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [REVIEW-D005](../areas/REVIEW.md#review-d005) Which grades have a review point; [REVIEW-D018](../areas/REVIEW.md#review-d018) How due items weigh on a check; [REVIEW-Q001](../areas/REVIEW.md#review-q001) Due items from other areas (retired); [REVIEW-Q007](../areas/REVIEW.md#review-q007) When an author hears of a due item in another area; [REVIEW-Q009](../areas/REVIEW.md#review-q009) How spottor knows which areas are in focus

- **Option** `any`: Any due item, as the levels configuration sets, whatever area it is in.
  - **Gains:** Nothing to build; one rule for every area, set in one place.
  - **Costs:** A spec that makes due items fail its gate holds a change back for work in an area it does not touch.
- **Option** `nothing`: Nothing: a due item never fails a gate.
  - **Gains:** No push is ever held back by a review.
  - **Costs:** Due items rest on the author's will alone, and pile up unseen.
- **Option** `touched`: Only due items in the areas the change touches.
  - **Gains:** An author is held up only by work in the areas at hand.
  - **Costs:** An area nobody works in never blocks, so its due items can wait for good.
- **Option** `touched-overdue`: Due items in the areas the change touches, and anything overdue past a grace period everywhere.
  - **Gains:** Focus is kept, and the grace period is the backstop for an area nobody works in.
  - **Costs:** A grace period to build and set, and a notion of which areas a change touches.

- **Answer:** open

### <a id="review-q009"></a>REVIEW-Q009 How spottor knows which areas are in focus

> How should spottor know which areas an author is working on?

- **Status:** proposed since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Deferred:** decide until 2027-01-25: Deferred by nikessel on 2026-11-25, with no research, to a review, or sooner if the churn itself becomes the reminder.
- **Last write:** 2026-11-27 deferred at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel

**Summary.**

Some answers to when an author hears of a due item, and what it blocks, need the areas in **focus**: those the author is working on. This asks where spottor learns them: from the change, from the author, from both, or not at all.

**Overview.**

A change against a base touches some files, and each file belongs to an area through the items that govern it. An author may also be working on an area the change has not reached yet, or start a new area with no items.

It matters only if an answer to REVIEW-Q007 or REVIEW-Q008 needs a focus; with the answers as they stand, spottor has no notion of focus.

**Suggested:** none, until an answer to the other two needs one.

**Why you:** it rests on how you work across areas, and you deferred it yourself until it is a real problem.

**Detail.**

**Shapes.**

```text
change:    spottor check --base main        # the areas of the files changed
declared:  spottor check --focus VIEW,MODEL
both:      the areas of the change, widened by --focus
```

**Hard cases.**
- A change that spans several areas, or starts a new one with no items yet.
- An agent that works on one area but edits a shared file.

**Record.**

Session 2, batch 8 (2026-11-25), question 3 asked how spottor knows the focus: from the change; declared; or both. nikessel deferred it unanswered, with no research, until it is a real problem, with a review on 2027-01-25. No focus was an option of none of the three; it is how spottor works without one.

It was first held with the other two questions of batch 8 as REVIEW-Q001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [REVIEW-Q001](../areas/REVIEW.md#review-q001) Due items from other areas (retired); [REVIEW-Q007](../areas/REVIEW.md#review-q007) When an author hears of a due item in another area; [REVIEW-Q008](../areas/REVIEW.md#review-q008) What a due item in another area blocks

- **Option** `both`: From the change, widened by what the author declares.
  - **Gains:** Works with nothing declared, and covers the area not yet changed.
  - **Costs:** Two sources to build and explain.
- **Option** `change`: From the change: the areas of the files and items changed against the base.
  - **Gains:** Nothing to declare; it follows the work as it is done.
  - **Costs:** An area the author starts on but has not changed yet is not in focus.
- **Option** `declared`: Declared by the author, with a flag or a setting.
  - **Gains:** The author says exactly what is in focus, before any file changes.
  - **Costs:** One more thing to set, and a declaration left stale hides due items.
- **Option** `none`: No notion of focus: every area is treated the same.
  - **Gains:** Nothing to build, set or explain.
  - **Costs:** No answer to the other two questions can tell areas in focus from the rest.

- **Answer:** open

## Retired

- <a id="review-d001"></a>REVIEW-D001 How much of a spec can be deferred: retired 2026-11-27 (split into REVIEW-D023 and REVIEW-D024)
- <a id="review-d003"></a>REVIEW-D003 How a wait on an event is kept from waiting for good: retired 2026-11-27 (split into REVIEW-D025 and REVIEW-D026)
- <a id="review-d006"></a>REVIEW-D006 Whether an item on weak grounds has to wait or say why: retired 2026-11-27 (split into REVIEW-D027 and REVIEW-D028)
- <a id="review-d019"></a>REVIEW-D019 How a person's review of an item is held: retired 2026-11-27 (split into REVIEW-D029 and REVIEW-D030)
- <a id="review-d021"></a>REVIEW-D021 When a human last saw an item: retired 2026-11-27 (split into REVIEW-D031 and REVIEW-D032)
- <a id="review-q001"></a>REVIEW-Q001 Due items from other areas: retired 2026-11-27 (split into REVIEW-Q007, REVIEW-Q008 and REVIEW-Q009)
