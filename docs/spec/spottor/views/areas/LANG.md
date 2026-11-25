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
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D002](../areas/LANG.md#lang-d002) A dictionary and a vocabulary; [LANG-D009](../areas/LANG.md#lang-d009) English only
- **Terms:** `dictionary`, `spottor`, `statement`, `vocabulary`
- **Implemented in:** `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::word`, `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::unknown`, `src/lang/lexicon.rs::&lt;Lexicon&lt;'a&gt;&gt;::new`, `src/lang/check.rs::check`
- **Enforced in:** test: `tests/lang.rs::a_word_in_no_dictionary_and_no_vocabulary_is_an_error`, test: `tests/lang.rs::ids_numbers_code_and_quoted_literals_are_not_words`, test: `tests/lang.rs::an_unreadable_vocabulary_is_an_error`, test: `src/lang/token.rs::tests::ids_numbers_spans_and_keywords_are_not_words`, test: `src/lang/token.rs::tests::inner_hyphens_and_apostrophes_stay_in_the_word`, test: `tests/lang.rs::an_unreadable_vocabulary_holds_back_only_unknown_words`
- **Code mode:** autonomous

### <a id="lang-r002"></a>LANG-R002 A limit on length

> IF a statement holds more words than its spec allows, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) Length, modal words and vague words
- **Terms:** `spec`, `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::count`, `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::sentences`, `src/lang/check.rs::limits`
- **Enforced in:** test: `tests/lang.rs::a_statement_over_the_word_limit_is_an_error`
- **Code mode:** autonomous

### <a id="lang-r003"></a>LANG-R003 The pattern of a requirement

> IF a requirement does not follow the pattern of a requirement, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [LANG-D005](../areas/LANG.md#lang-d005) Needs keep the shape of a requirement
- **Terms:** `spottor`
- **Implemented in:** `src/lang/ears.rs::parse`, `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::statement`
- **Enforced in:** test: `tests/lang.rs::a_requirement_off_the_pattern_of_a_requirement_is_an_error`, test: `src/lang/ears.rs::tests::each_legal_pattern_parses_with_its_subject`, test: `src/lang/ears.rs::tests::a_statement_off_the_pattern_is_refused_with_why`
- **Code mode:** autonomous

### <a id="lang-r004"></a>LANG-R004 A declared subject

> IF the subject of a requirement is not a subject that its spec declares, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D004](../areas/LANG.md#lang-d004) The subject of a requirement
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::subject`, `src/lang/lexicon.rs::&lt;Lexicon&lt;'a&gt;&gt;::is_system`
- **Enforced in:** test: `tests/lang.rs::a_subject_the_spec_does_not_declare_is_an_error`
- **Code mode:** autonomous

### <a id="lang-r005"></a>LANG-R005 One act for each response

> IF the response of a requirement joins two acts, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D006](../areas/LANG.md#lang-d006) One act for each response
- **Terms:** `spottor`
- **Implemented in:** `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::acts`, `src/model/allow.rs::Allows`, `src/diag/registry.rs::&lt;Registry&gt;::run`
- **Enforced in:** test: `tests/lang.rs::a_response_that_joins_two_acts_is_a_warning_unless_the_item_allows_it`, test: `src/model/allow.rs::tests::an_allow_reads_by_id_or_name_and_writes_by_id`, test: `src/model/allow.rs::tests::an_unknown_code_or_an_empty_reason_does_not_read`
- **Code mode:** autonomous

### <a id="lang-r006"></a>LANG-R006 No modal word

> IF a statement holds a modal word, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) Length, modal words and vague words
- **Terms:** `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::keywords`, `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::word`, `src/lang/builtin.rs::MODAL_WORDS`
- **Enforced in:** test: `tests/lang.rs::a_modal_word_in_a_statement_is_an_error`, test: `tests/commands.rs::a_modal_or_vague_word_in_a_non_goal_or_an_assumption_is_reported`
- **Code mode:** autonomous

### <a id="lang-r007"></a>LANG-R007 Vague words are warnings

> IF a statement holds a vague word, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) Length, modal words and vague words; [MODEL-D008](../areas/MODEL.md#model-d008) Specific at every level
- **Terms:** `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::word`, `src/lang/builtin.rs::VAGUE_WORDS`
- **Enforced in:** test: `tests/lang.rs::a_vague_word_in_a_statement_is_a_warning`, test: `tests/commands.rs::a_modal_or_vague_word_in_a_non_goal_or_an_assumption_is_reported`
- **Code mode:** autonomous

### <a id="lang-r008"></a>LANG-R008 A deprecated term names its replacement

> IF a text uses a deprecated term, THEN spottor SHALL report a warning that names its replacement.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D002](../areas/LANG.md#lang-d002) A dictionary and a vocabulary
- **Terms:** `spottor`, `term`
- **Implemented in:** `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::entry`, `src/lang/lexicon.rs::&lt;TermRef&lt;'_&gt;&gt;::replacement`, `src/cli/commands/term.rs::run`
- **Enforced in:** test: `tests/lang.rs::a_deprecated_term_in_use_is_a_warning_that_names_its_replacement`, test: `tests/lang.rs::a_term_deprecated_through_the_command_warns_with_its_replacement`
- **Code mode:** autonomous

### <a id="lang-r009"></a>LANG-R009 A new definition brings users back

> WHEN a term gets a new definition, spottor SHALL make each item that uses it due for review.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [LANG-D008](../areas/LANG.md#lang-d008) A changed term brings its users back
- **Terms:** `due`, `review`, `spottor`, `term`
- **Implemented in:** `src/lang/terms.rs::record_terms`, `src/lang/terms.rs::stale_terms`, `src/lang/check.rs::term_records`, `src/write/mod.rs::&lt;Transaction&lt;'a,Opened&gt;&gt;::apply`, `src/review/due.rs::current`
- **Enforced in:** test: `tests/lang.rs::a_new_definition_makes_each_item_using_the_term_due`, test: `tests/lang.rs::a_term_redefined_through_the_command_makes_its_users_due`, test: `tests/review.rs::a_changed_term_makes_each_item_using_it_due`
- **Code mode:** autonomous

### <a id="lang-r010"></a>LANG-R010 Terms of another area

> IF an item uses a term that only another area defines, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D001](../areas/LANG.md#lang-d001) An area reads its own words and the words of the spec
- **Terms:** `spottor`, `term`
- **Implemented in:** `src/lang/lexicon.rs::Lexicon::elsewhere`, `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::unknown`
- **Enforced in:** test: `tests/lang.rs::a_term_only_another_area_defines_is_an_error`
- **Code mode:** autonomous

### <a id="lang-r011"></a>LANG-R011 One text checked alone

> spottor SHALL let an author check one text against the language of a spec without a write.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Terms:** `author`, `spec`, `spottor`
- **Implemented in:** `src/cli/commands/lint_text.rs::run`, `src/lang/text.rs::analyse`
- **Enforced in:** test: `tests/lang.rs::lint_text_checks_one_text_and_writes_nothing`
- **Code mode:** autonomous

### <a id="lang-r012"></a>LANG-R012 A built-in term defined again

> spottor SHALL let a spec give a built-in term a definition of its own.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D003](../areas/LANG.md#lang-d003) A spec can define a built-in term again
- **Terms:** `spec`, `spottor`, `term`
- **Implemented in:** `src/lang/lexicon.rs::&lt;Lexicon&lt;'a&gt;&gt;::new`, `src/lang/builtin.rs::terms`
- **Enforced in:** test: `tests/lang.rs::a_spec_may_define_a_built_in_term_again`, test: `src/lang/builtin.rs::tests::the_kinds_of_item_are_built_in_terms`
- **Code mode:** autonomous

### <a id="lang-r013"></a>LANG-R013 Normative words in prose

> IF a prose text holds a normative keyword, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) Length, modal words and vague words
- **Terms:** `spottor`
- **Implemented in:** `src/lang/text.rs::&lt;Scan&lt;'_,'a,'_&gt;&gt;::keywords`, `src/lang/token.rs::&lt;Keyword&gt;::is_normative`
- **Enforced in:** test: `tests/lang.rs::a_normative_keyword_in_prose_is_a_warning`
- **Code mode:** autonomous

## Decisions

### <a id="lang-d001"></a>LANG-D001 An area reads its own words and the words of the spec

> An area reads its own terms and the terms of the spec, and a dependency on another area brings in none of its terms.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `own`: Own terms and spec terms only. Because: A term means one thing where it is read, and a word that means two things is then qualified.
- **Rejected:** `inherit`: Terms flow with dependencies. Because: A word could then mean two things in one area.
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `term`

Ruled by nikessel in session 2 (F38). Draft SG-LANG-02.


### <a id="lang-d002"></a>LANG-D002 A dictionary and a vocabulary

> Each word of a statement is a term of a dictionary, a built-in word, or a plain word of the vocabulary of the repository.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `both`: A dictionary of terms and a vocabulary of plain words. Because: It did well in the old tool, and it keeps the meaning of each domain word in one place.
- **Rejected:** `free`: Any English word. Because: A word that means two things would then go unseen.
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `dictionary`, `statement`, `term`, `vocabulary`
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-LANG-01.


### <a id="lang-d003"></a>LANG-D003 A spec can define a built-in term again

> A spec can give a built-in term its own definition, recorded as its own, so that its statements read by that meaning.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `override`: A recorded definition of its own. Because: A spec that means another thing by a built-in word is otherwise misread.
- **Rejected:** `never`: Built-in terms are fixed. Because: The spec of spottor already needs another meaning of likelihood.
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`, `term`
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

Raised as F48. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-LANG-03.


### <a id="lang-d004"></a>LANG-D004 The subject of a requirement

> A spec declares its subjects, the product by its name and each system as a term, and each requirement names one of them.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `declared`: Declared subjects, checked. Because: A reader then knows which part does the act.
- **Rejected:** `free`: Any noun as the subject. Because: Two names for one part could then go unseen.
- **Lock-in:** costly
- **Grounds:** [EV-002](../needs.md#ev-002) Briefing 1b: the subject of a requirement; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `term`
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

Session 1 ruled that the subject is the name of the product or a system. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-LANG-04.


### <a id="lang-d005"></a>LANG-D005 Needs keep the shape of a requirement

> Needs keep the shape of a requirement, with the product as the subject that lets a user act.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `keep`: Keep the shape of a requirement for needs. Because: No ruling asked for a change, and a new shape rewrites the thirty needs.
- **Rejected:** `group`: Write a need with its user group as the subject. Because: It rewrites each need, which nikessel has not asked for.
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Taken on behalf of:** nikessel (low, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with low confidence that nikessel agrees (F47).

The agent is least sure of this one among the language items. Decided by the agent for nikessel on 2026-11-25, confidence low; draft SG-LANG-05.


### <a id="lang-d006"></a>LANG-D006 One act for each response

> A response that joins acts is a warning, unless an allow on the item gives the reason.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `warn`: A warning, with an allow for a real reason. Because: Two acts in one requirement hide which one fails.
- **Rejected:** `error`: An error. Because: Some single aims need two words joined.
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-LANG-06.


### <a id="lang-d007"></a>LANG-D007 Length, modal words and vague words

> A statement has at most the words its spec allows and no modal word, and each vague word in it is a warning.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `checked`: Limits on length, modal words and vague words. Because: Each makes a statement harder to read one way.
- **Rejected:** `loose`: No limits. Because: Long statements in the old spec held two claims.
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-LANG-07.


### <a id="lang-d008"></a>LANG-D008 A changed term brings its users back

> Each item records the revision of each term it uses, and a new definition makes those items due.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `due`: A new definition makes its users due. Because: A statement means what its terms mean, so a new definition can change it.
- **Rejected:** `silent`: Terms change freely. Because: A statement could then change its meaning unseen.
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `due`, `revision`, `term`
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-LANG-08.


### <a id="lang-d009"></a>LANG-D009 English only

> The tool checks statements in English only, and the spec holds no non-goal for it.

- **Status:** active since 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `english`: English only, with no non-goal. Because: A builder is unlikely to add other languages, so a non-goal says nothing.
- **Rejected:** `non-goal`: A non-goal against other languages. Because: A non-goal is for what a builder would add unasked.
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`, `tool`
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-LANG-09.
