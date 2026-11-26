# LANG: Controlled language

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The words a statement may use, the shapes of statements by kind, and the checks of each text against them.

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

### <a id="lang-r001"></a>LANG-R001 Only known words

> IF a statement holds a word that is in no dictionary and no vocabulary, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D002](../areas/LANG.md#lang-d002) A dictionary and a vocabulary; [LANG-D009](../areas/LANG.md#lang-d009) English only
- **Terms:** `dictionary`, `spottor`, `statement`, `vocabulary`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::word` (autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::unknown` (autonomous), `src/lang/lexicon.rs::<Lexicon<'a>>::new` (autonomous), `src/lang/check.rs::check` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_word_in_no_dictionary_and_no_vocabulary_is_an_error` (autonomous), test: `tests/lang.rs::ids_numbers_code_and_quoted_literals_are_not_words` (autonomous), test: `tests/lang.rs::an_unreadable_vocabulary_is_an_error` (autonomous), test: `src/lang/token.rs::tests::ids_numbers_spans_and_keywords_are_not_words` (autonomous), test: `src/lang/token.rs::tests::inner_hyphens_and_apostrophes_stay_in_the_word` (autonomous), test: `tests/lang.rs::an_unreadable_vocabulary_holds_back_only_unknown_words` (autonomous)

### <a id="lang-r002"></a>LANG-R002 A limit on length

> IF a statement holds more words than its spec allows, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) Length, modal words and vague words
- **Terms:** `spec`, `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::count` (autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::sentences` (autonomous), `src/lang/check.rs::limits` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_statement_over_the_word_limit_is_an_error` (autonomous)

### <a id="lang-r003"></a>LANG-R003 The pattern of a requirement

> IF a requirement does not follow the pattern of a requirement, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [LANG-D005](../areas/LANG.md#lang-d005) Needs keep the shape of a requirement
- **Terms:** `spottor`
- **Implemented in:** `src/lang/ears.rs::parse` (autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::statement` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_requirement_off_the_pattern_of_a_requirement_is_an_error` (autonomous), test: `src/lang/ears.rs::tests::each_legal_pattern_parses_with_its_subject` (autonomous), test: `src/lang/ears.rs::tests::a_statement_off_the_pattern_is_refused_with_why` (autonomous)

### <a id="lang-r004"></a>LANG-R004 A declared subject

> IF the subject of a requirement is not a subject that its spec declares, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D004](../areas/LANG.md#lang-d004) The subject of a requirement
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::subject` (autonomous), `src/lang/lexicon.rs::<Lexicon<'a>>::is_system` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_subject_the_spec_does_not_declare_is_an_error` (autonomous)

### <a id="lang-r005"></a>LANG-R005 One act for each response

> IF the response of a requirement joins two acts, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D006](../areas/LANG.md#lang-d006) One act for each response
- **Terms:** `spottor`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::acts` (autonomous), `src/model/allow.rs::Allows` (autonomous), `src/diag/registry.rs::<Registry>::run` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_response_that_joins_two_acts_is_a_warning_unless_the_item_allows_it` (autonomous), test: `src/model/allow.rs::tests::an_allow_reads_by_id_or_name_and_writes_by_id` (autonomous), test: `src/model/allow.rs::tests::an_unknown_code_or_an_empty_reason_does_not_read` (autonomous)

### <a id="lang-r006"></a>LANG-R006 No modal word

> IF a statement holds a modal word, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) Length, modal words and vague words
- **Terms:** `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::keywords` (autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::word` (autonomous), `src/lang/builtin.rs::MODAL_WORDS` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_modal_word_in_a_statement_is_an_error` (autonomous), test: `tests/commands.rs::a_modal_or_vague_word_in_a_non_goal_or_an_assumption_is_reported` (autonomous)

### <a id="lang-r007"></a>LANG-R007 Vague words are warnings

> IF a statement holds a vague word, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) Length, modal words and vague words; [MODEL-D008](../areas/MODEL.md#model-d008) Specific at every level
- **Terms:** `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::word` (autonomous), `src/lang/builtin.rs::VAGUE_WORDS` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_vague_word_in_a_statement_is_a_warning` (autonomous), test: `tests/commands.rs::a_modal_or_vague_word_in_a_non_goal_or_an_assumption_is_reported` (autonomous)

### <a id="lang-r008"></a>LANG-R008 A deprecated term names its replacement

> IF a text uses a deprecated term, THEN spottor SHALL report a warning that names its replacement.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D002](../areas/LANG.md#lang-d002) A dictionary and a vocabulary
- **Terms:** `spottor`, `term`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::entry` (autonomous), `src/lang/lexicon.rs::<TermRef<'_>>::replacement` (autonomous), `src/cli/commands/term.rs::run` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_deprecated_term_in_use_is_a_warning_that_names_its_replacement` (autonomous), test: `tests/lang.rs::a_term_deprecated_through_the_command_warns_with_its_replacement` (autonomous)

### <a id="lang-r009"></a>LANG-R009 A new definition brings users back

> WHEN a term gets a new definition, spottor SHALL make each item that uses it due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [LANG-D008](../areas/LANG.md#lang-d008) A changed term brings its users back
- **Terms:** `due`, `review`, `spottor`, `term`
- **Implemented in:** `src/lang/terms.rs::record_terms` (autonomous), `src/lang/terms.rs::stale_terms` (autonomous), `src/lang/check.rs::term_records` (autonomous), `src/write/mod.rs::<Transaction<'a,Opened>>::apply` (autonomous), `src/review/due.rs::current` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_new_definition_makes_each_item_using_the_term_due` (autonomous), test: `tests/lang.rs::a_term_redefined_through_the_command_makes_its_users_due` (autonomous), test: `tests/review.rs::a_changed_term_makes_each_item_using_it_due` (autonomous), test: `tests/lang.rs::a_new_definition_makes_a_need_using_the_term_due` (autonomous)

### <a id="lang-r010"></a>LANG-R010 Terms of another area

> IF an item uses a term that only another area defines, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D001](../areas/LANG.md#lang-d001) An area reads its own words and the words of the spec
- **Terms:** `spottor`, `term`
- **Implemented in:** `src/lang/lexicon.rs::Lexicon::elsewhere` (autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::unknown` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_term_only_another_area_defines_is_an_error` (autonomous)

### <a id="lang-r011"></a>LANG-R011 One text checked alone

> spottor SHALL let an author check one text against the language of a spec without a write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Terms:** `author`, `spec`, `spottor`
- **Implemented in:** `src/cli/commands/lint_text.rs::run` (autonomous), `src/lang/text.rs::analyse` (autonomous)
- **Enforced in:** test: `tests/lang.rs::lint_text_checks_one_text_and_writes_nothing` (autonomous)

### <a id="lang-r012"></a>LANG-R012 A built-in term defined again

> spottor SHALL let a spec give a built-in term a definition of its own.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D003](../areas/LANG.md#lang-d003) A spec can define a built-in term again
- **Terms:** `spec`, `spottor`, `term`
- **Implemented in:** `src/lang/lexicon.rs::<Lexicon<'a>>::new` (autonomous), `src/lang/builtin.rs::terms` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_spec_may_define_a_built_in_term_again` (autonomous), test: `src/lang/builtin.rs::tests::the_kinds_of_item_are_built_in_terms` (autonomous)

### <a id="lang-r013"></a>LANG-R013 Normative words in prose

> IF a prose text holds a normative keyword, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) Length, modal words and vague words
- **Terms:** `spottor`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::keywords` (autonomous), `src/lang/token.rs::<Keyword>::is_normative` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_normative_keyword_in_prose_is_a_warning` (autonomous)

## Decisions

### <a id="lang-d001"></a>LANG-D001 An area reads its own words and the words of the spec

> An area reads its own terms and the terms of the spec, and a dependency on another area brings in none of its terms.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `term`

**Overview.**

Ruled by nikessel in session 2 (F38). Draft SG-LANG-02.

- **Option** `inherit`: Terms flow with dependencies.
- **Option** `own`: Own terms and spec terms only.

- **Chosen:** `own`. Because: A term means one thing where it is read, and a word that means two things is then qualified.
- **Rejected:** `inherit`. Because: A word could then mean two things in one area.

### <a id="lang-d002"></a>LANG-D002 A dictionary and a vocabulary

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `dictionary`, `statement`, `term`, `vocabulary`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-LANG-01.

- **Option** `both`: A dictionary of terms and a vocabulary of plain words.
- **Option** `free`: Any English word.

<details><summary>The choice, which no human has seen yet</summary>

> Each word of a statement is a term of a dictionary, a built-in word, or a plain word of the vocabulary of the repository.

- **Chosen:** `both`. Because: It did well in the old tool, and it keeps the meaning of each domain word in one place.
- **Rejected:** `free`. Because: A word that means two things would then go unseen.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="lang-d003"></a>LANG-D003 A spec can define a built-in term again

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`, `term`

**Overview.**

Raised as F48. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-LANG-03.

- **Option** `never`: Built-in terms are fixed.
- **Option** `override`: A recorded definition of its own.

<details><summary>The choice, which no human has seen yet</summary>

> A spec can give a built-in term its own definition, recorded as its own, so that its statements read by that meaning.

- **Chosen:** `override`. Because: A spec that means another thing by a built-in word is otherwise misread.
- **Rejected:** `never`. Because: The spec of spottor already needs another meaning of likelihood.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="lang-d004"></a>LANG-D004 The subject of a requirement

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-002](../needs.md#ev-002) Briefing 1b: the subject of a requirement; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `term`

**Overview.**

Session 1 ruled that the subject is the name of the product or a system. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-LANG-04.

- **Option** `declared`: Declared subjects, checked.
- **Option** `free`: Any noun as the subject.

<details><summary>The choice, which no human has seen yet</summary>

> A spec declares its subjects, the product by its name and each system as a term, and each requirement names one of them.

- **Chosen:** `declared`. Because: A reader then knows which part does the act.
- **Rejected:** `free`. Because: Two names for one part could then go unseen.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="lang-d005"></a>LANG-D005 Needs keep the shape of a requirement

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

The agent is least sure of this one among the language items. Decided by the agent for nikessel on 2026-11-25, confidence low; draft SG-LANG-05.

- **Option** `group`: Write a need with its user group as the subject.
- **Option** `keep`: Keep the shape of a requirement for needs.

<details><summary>The choice, which no human has seen yet</summary>

> Needs keep the shape of a requirement, with the product as the subject that lets a user act.

- **Chosen:** `keep`. Because: No ruling asked for a change, and a new shape rewrites the thirty needs.
- **Rejected:** `group`. Because: It rewrites each need, which nikessel has not asked for.
- **Taken on behalf of:** nikessel (low, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with low confidence that nikessel agrees (F47).

</details>

### <a id="lang-d006"></a>LANG-D006 One act for each response

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-LANG-06.

- **Option** `error`: An error.
- **Option** `warn`: A warning, with an allow for a real reason.

<details><summary>The choice, which no human has seen yet</summary>

> A response that joins acts is a warning, unless an allow on the item gives the reason.

- **Chosen:** `warn`. Because: Two acts in one requirement hide which one fails.
- **Rejected:** `error`. Because: Some single aims need two words joined.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="lang-d007"></a>LANG-D007 Length, modal words and vague words

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-LANG-07.

- **Option** `checked`: Limits on length, modal words and vague words.
- **Option** `loose`: No limits.

<details><summary>The choice, which no human has seen yet</summary>

> A statement has at most the words its spec allows and no modal word, and each vague word in it is a warning.

- **Chosen:** `checked`. Because: Each makes a statement harder to read one way.
- **Rejected:** `loose`. Because: Long statements in the old spec held two claims.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="lang-d008"></a>LANG-D008 A changed term brings its users back

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `due`, `revision`, `term`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-LANG-08.

- **Option** `due`: A new definition makes its users due.
- **Option** `silent`: Terms change freely.

<details><summary>The choice, which no human has seen yet</summary>

> Each item records the revision of each term it uses, and a new definition makes those items due.

- **Chosen:** `due`. Because: A statement means what its terms mean, so a new definition can change it.
- **Rejected:** `silent`. Because: A statement could then change its meaning unseen.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="lang-d009"></a>LANG-D009 English only

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`, `tool`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-LANG-09.

- **Option** `english`: English only, with no non-goal.
- **Option** `non-goal`: A non-goal against other languages.

<details><summary>The choice, which no human has seen yet</summary>

> The tool checks statements in English only, and the spec holds no non-goal for it.

- **Chosen:** `english`. Because: A builder is unlikely to add other languages, so a non-goal says nothing.
- **Rejected:** `non-goal`. Because: A non-goal is for what a builder would add unasked.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>
