# LANG: Controlled language

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The words a statement may use, the shapes of statements by kind, and the checks of each text against them.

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

### <a id="lang-r001"></a>LANG-R001 Only known words

> IF a statement holds a word that is in no dictionary and no vocabulary, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D002](../areas/LANG.md#lang-d002) Which words a statement may use; [LANG-D009](../areas/LANG.md#lang-d009) Whether a non-goal says that the check of statements reads English alone
- **Terms:** `dictionary`, `spottor`, `statement`, `vocabulary`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::word` (before:autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::unknown` (before:autonomous), `src/lang/lexicon.rs::<Lexicon<'a>>::new` (autonomous), `src/lang/check.rs::check` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_word_in_no_dictionary_and_no_vocabulary_is_an_error` (before:autonomous), test: `tests/lang.rs::ids_numbers_code_and_quoted_literals_are_not_words` (before:autonomous), test: `tests/lang.rs::an_unreadable_vocabulary_is_an_error` (before:autonomous), test: `src/lang/token.rs::tests::ids_numbers_spans_and_keywords_are_not_words` (before:autonomous), test: `src/lang/token.rs::tests::inner_hyphens_and_apostrophes_stay_in_the_word` (before:autonomous), test: `tests/lang.rs::an_unreadable_vocabulary_holds_back_only_unknown_words` (before:autonomous)

**Summary.**

A word that no list holds has no fixed meaning to look up, so the check refuses it rather than let a statement read two ways (NEED-017).

**Overview.**

It covers every text read word by word: statements, rulings and the reasons of a decision, a dimension's meaning, an assumption's signpost, a spike's aim, and definitions. Titles, context and options are prose and are not held to it.

A word is known when it is a term of the spec's dictionary or of the item's area, in any of its forms; a built-in word; the product or a declared system; or a plain word of the vocabulary.

**Detail.**

Not words: item ids, numbers, and spans in backticks or double quotes. A word with an inner hyphen is known when each part is; a possessive `'s`, and a capital at the start of a sentence, are read past. A letter outside ASCII ends a word.

When the vocabulary file does not read, L014 reports it, and unknown words are held back until it does; every other check runs.

- **Refers to:** [NEED-017](../needs.md#need-017) Each statement reads one way; [LANG-D002](../areas/LANG.md#lang-d002) Which words a statement may use

### <a id="lang-r002"></a>LANG-R002 A limit on length

> IF a statement holds more words than its spec allows, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) How the length and the wording of a statement are held
- **Terms:** `spec`, `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::count` (before:autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::sentences` (before:autonomous), `src/lang/check.rs::limits` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_statement_over_the_word_limit_is_an_error` (before:autonomous)

**Summary.**

A long statement tends to carry more than one claim, so a statement has a maximum length, set per spec (25 words in this one).

**Overview.**

Every token but punctuation counts, ids, numbers and code spans included. A requirement's or a need's statement is counted whole. A ruling, and the statement of a non-goal or an assumption, are held to the limit sentence by sentence. Prose has no limit. The limit is `settings.word_limit` in `spec.json`.

### <a id="lang-r003"></a>LANG-R003 The pattern of a requirement

> IF a requirement does not follow the pattern of a requirement, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Terms:** `spottor`
- **Implemented in:** `src/lang/ears.rs::parse` (before:autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::statement` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_requirement_off_the_pattern_of_a_requirement_is_an_error` (before:autonomous), test: `src/lang/ears.rs::tests::each_legal_pattern_parses_with_its_subject` (before:autonomous), test: `src/lang/ears.rs::tests::a_statement_off_the_pattern_is_refused_with_why` (before:autonomous)

**Summary.**

A requirement in one fixed pattern says when it applies, who acts and what is done, so every requirement reads the same way.

**Overview.**

The pattern, EARS: `[WHERE <feature>,] [WHILE <state>,] [WHEN <event>, \| IF <condition>, THEN] <subject> SHALL [NOT] <response>.` One sentence, one `SHALL`, the clauses in that order, each at most once and closed by a comma. A need has a pattern of its own (LANG-R015). The error says what is wrong: no `SHALL`, a clause out of order, or a clause after `SHALL`.

- **Refers to:** [LANG-R015](../areas/LANG.md#lang-r015) The pattern of a need

### <a id="lang-r004"></a>LANG-R004 A declared subject

> IF the subject of a requirement is declared neither for the whole spec nor for its own area, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-12-02; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D010](../areas/LANG.md#lang-d010) Which subjects a requirement may name
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::subject` (autonomous), `src/lang/lexicon.rs::<Lexicon<'a>>::is_system` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_subject_the_spec_does_not_declare_is_an_error` (before:autonomous), test: `tests/lang.rs::a_subject_an_area_declares_holds_in_that_area_alone` (autonomous)

**Summary.**

A subject the spec has not declared may be a second name for a part, so a reader could take one part for two.

**Overview.**

The declared subjects: the product, by its name in `spec.json` (`subjects.product`) with no "the"; and each system, written as "the &lt;system&gt;", that `spec.json` lists in `subjects.systems`, that the requirement's own `area.json` lists in `subjects` (LANG-R014), or that a dictionary the requirement reads defines as a term of kind system. A system that only another area declares is not a subject here. "the spottor" is refused with a hint to drop "the". The error lists what is declared and where to declare more. A need's subject is read the same way (LANG-R017).

- **Refers to:** [LANG-D010](../areas/LANG.md#lang-d010) Which subjects a requirement may name; [LANG-R014](../areas/LANG.md#lang-r014) Subjects of an area; [LANG-R017](../areas/LANG.md#lang-r017) The subject of a need

### <a id="lang-r005"></a>LANG-R005 One act for each response

> IF the response of a requirement or of a need joins two acts, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D006](../areas/LANG.md#lang-d006) How a response that joins two acts is reported
- **Terms:** `spottor`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::acts` (before:autonomous), `src/model/allow.rs::Allows` (before:autonomous), `src/diag/registry.rs::<Registry>::run` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_response_that_joins_two_acts_is_a_warning_unless_the_item_allows_it` (before:autonomous), test: `src/model/allow.rs::tests::an_allow_reads_by_id_or_name_and_writes_by_id` (before:autonomous), test: `src/model/allow.rs::tests::an_unknown_code_or_an_empty_reason_does_not_read` (before:autonomous)

**Summary.**

Two acts in one response are two claims, and a failing test does not say which broke, so a joined response is reported.

**Overview.**

It reads the response, after `SHALL`, for "and" or "or" outside a phrase of a term. Needs take a requirement's pattern, so it reads them too. It reads words, not meaning, so "each file and directory" is reported as well. An allow on the item names L005 with its reason: 17 of this spec's 32 needs allow it, with the shared reason `@one-aim` (the joined words name parts of one aim).

### <a id="lang-r006"></a>LANG-R006 No modal word

> IF a statement holds a modal word, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) How the length and the wording of a statement are held
- **Terms:** `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::keywords` (before:autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::word` (before:autonomous), `src/lang/builtin.rs::MODAL_WORDS` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_modal_word_in_a_statement_is_an_error` (before:autonomous), test: `tests/commands.rs::a_modal_or_vague_word_in_a_non_goal_or_an_assumption_is_reported` (before:autonomous)

**Summary.**

Only `SHALL` says how strongly a statement holds: "should" or "can" would turn a demand into a wish.

**Overview.**

The modal words: may, must, should, would, could, can, cannot, might, will, shall and ought, and `MUST`, `SHOULD` and `MAY` in upper case. They are errors in the statements of requirements and needs, and of non-goals and assumptions. In rulings and prose a modal in lower case is plain English; one in upper case is a warning (LANG-R013).

**Detail.**

In a non-goal's or an assumption's statement, `MUST` in upper case is reported as L011, a warning, while "must" in lower case is L006, an error.

- **Refers to:** [LANG-R013](../areas/LANG.md#lang-r013) Normative words in prose

### <a id="lang-r007"></a>LANG-R007 Vague words are warnings

> IF a statement holds a vague word, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) How the length and the wording of a statement are held; [MODEL-D008](../areas/MODEL.md#model-d008) Whether a parent requirement may be broad
- **Terms:** `spottor`, `statement`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::word` (before:autonomous), `src/lang/builtin.rs::VAGUE_WORDS` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_vague_word_in_a_statement_is_a_warning` (before:autonomous), test: `tests/commands.rs::a_modal_or_vague_word_in_a_non_goal_or_an_assumption_is_reported` (before:autonomous)

**Summary.**

A vague word such as "fast" or "appropriate" says less than it seems, so a statement holding one is hard to judge as met.

**Overview.**

The list is built in: adequate, appropriate, efficient, fast, flexible, robust, simple, user-friendly and some twenty more. They are warnings, not errors, since a measure beside the word can make it precise. They are read in the statements of requirements, needs, non-goals and assumptions; not in rulings or prose.

### <a id="lang-r008"></a>LANG-R008 A deprecated term names its replacement

> IF a text uses a deprecated term, THEN spottor SHALL report a warning that names its replacement.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D002](../areas/LANG.md#lang-d002) Which words a statement may use
- **Terms:** `spottor`, `term`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::entry` (before:autonomous), `src/lang/lexicon.rs::<TermRef<'_>>::replacement` (before:autonomous), `src/cli/commands/term.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_deprecated_term_in_use_is_a_warning_that_names_its_replacement` (before:autonomous), test: `tests/lang.rs::a_term_deprecated_through_the_command_warns_with_its_replacement` (before:autonomous)

**Summary.**

A deprecated term still reads, but its meaning has moved to another term, so each use is reported with the term to write instead.

**Overview.**

It reads every text the check reads, prose included. `spottor term deprecate` marks a term with its replacement, which has to be defined where the dictionary is read (L015). Deprecating changes no revision, so the items that use the term do not come due (LANG-R009); they warn until reworded.

Five texts are never read: a non-goal's guards, the reason of a later parent, a named event's `how_you_will_know`, the criticality's cost and the spec's title. An open question of the review pass.

- **Refers to:** [LANG-R009](../areas/LANG.md#lang-r009) A new definition brings users back

### <a id="lang-r009"></a>LANG-R009 A new definition brings users back

> WHEN a term gets a new definition, spottor SHALL make each item that uses it due for review.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-018](../needs.md#need-018) A citation stays correct
- **Cites:** [LANG-D008](../areas/LANG.md#lang-d008) What a new definition of a term does to the items that use it
- **Terms:** `due`, `review`, `spottor`, `term`
- **Implemented in:** `src/lang/terms.rs::record_terms` (before:autonomous), `src/lang/terms.rs::stale_terms` (before:autonomous), `src/lang/check.rs::term_records` (before:autonomous), `src/write/mod.rs::<Transaction<'a,Opened>>::apply` (before:autonomous), `src/review/due.rs::current` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_new_definition_makes_each_item_using_the_term_due` (before:autonomous), test: `tests/lang.rs::a_term_redefined_through_the_command_makes_its_users_due` (before:autonomous), test: `tests/review.rs::a_changed_term_makes_each_item_using_it_due` (before:autonomous), test: `tests/lang.rs::a_new_definition_makes_a_need_using_the_term_due` (before:autonomous)

**Summary.**

A statement means what its terms mean, so a new definition can change an item whose text did not change; the item comes back to be read against it.

**Overview.**

Each requirement, decision, need and non-goal records the revision of each term its statement or ruling uses, on every write and review. A term whose revision has changed is L009 and makes the item due. Built-in terms are not recorded.

Assumptions, questions, spikes, dimensions and groups record no terms, so they never come due for one: an open question of the review pass.

**Detail.**

A revision is a hash of the term's kind and definition, so `term define` and `term inflect` change it, and `term deprecate` does not. A term used but not recorded is L013, cleared by the next write or review. A recorded term that no dictionary the item reads defines any more makes it due as well.

```json
"cites": {"terms": {"author": "a87df090d4a3", "spec": "ccc01e7f959b"}}
```

A decision keeps them in `grounds.terms`, a need or a non-goal in `terms`.

- **Refers to:** [LANG-D008](../areas/LANG.md#lang-d008) What a new definition of a term does to the items that use it; [NEED-018](../needs.md#need-018) A citation stays correct

### <a id="lang-r010"></a>LANG-R010 Terms of another area

> IF an item uses a term that only another area defines, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D001](../areas/LANG.md#lang-d001) Which terms the texts of an area read
- **Terms:** `spottor`, `term`
- **Implemented in:** `src/lang/lexicon.rs::Lexicon::elsewhere` (before:autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::unknown` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_term_only_another_area_defines_is_an_error` (before:autonomous)

**Summary.**

An area's words are meant to be read only within it (F38), so a term that only another area defines has no meaning where it is used.

**Overview.**

It reads the texts held to their words, not prose. A spec-wide item, such as a need, reads no area's terms, so every area's terms count as another's. The error names the areas that define the word. In this spec no area defines a term, so it never fires.

It finds another area's term word by word, and only for a word no list holds: a term of several plain words passes, and the message names one word, not the term. An open question of the review pass.

- **Refers to:** [LANG-D001](../areas/LANG.md#lang-d001) Which terms the texts of an area read

### <a id="lang-r011"></a>LANG-R011 One text checked alone

> spottor SHALL let an author check one text against the language of a spec without a write.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Terms:** `author`, `spec`, `spottor`
- **Implemented in:** `src/cli/commands/lint_text.rs::run` (before:autonomous), `src/lang/text.rs::analyse` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::lint_text_checks_one_text_and_writes_nothing` (before:autonomous)

**Summary.**

An author, usually an agent, can test a sentence before writing it, rather than learn of an error from a refused write.

**Overview.**

`spottor lint-text TEXT` reads the text as a requirement's statement by default, or `--as need\|ruling\|statement\|definition\|prose`, in the spec's scope or an area's (`--area`). It reads the dictionaries and the vocabulary, writes nothing, and exits 1 on an error.

### <a id="lang-r012"></a>LANG-R012 A built-in term defined again

> spottor SHALL let a spec give a built-in term a definition of its own.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D003](../areas/LANG.md#lang-d003) Whether a spec can give a built-in term its own meaning
- **Terms:** `spec`, `spottor`, `term`
- **Implemented in:** `src/lang/lexicon.rs::<Lexicon<'a>>::new` (autonomous), `src/lang/builtin.rs::terms` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_spec_may_define_a_built_in_term_again` (before:autonomous), test: `src/lang/builtin.rs::tests::the_kinds_of_item_are_built_in_terms` (before:autonomous)

**Summary.**

A spec whose domain gives a built-in word another meaning would otherwise be read by spottor's meaning, not its own (F48).

**Overview.**

The built-in terms are the ten kinds of item, `confidence` and `likelihood`. A term of the same name in the spec's dictionary, or an area's, wins in the texts that read it. This spec defines `confidence` again, as the IPCC measure.

Items do not record built-in terms, so once a spec defines one again, each item using it warns (L013) until its next write or review.

- **Refers to:** [LANG-D003](../areas/LANG.md#lang-d003) Whether a spec can give a built-in term its own meaning

### <a id="lang-r013"></a>LANG-R013 Normative words in prose

> IF a prose text holds a normative keyword, THEN spottor SHALL report a warning.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D007](../areas/LANG.md#lang-d007) How the length and the wording of a statement are held
- **Terms:** `spottor`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::keywords` (before:autonomous), `src/lang/token.rs::<Keyword>::is_normative` (before:autonomous)
- **Enforced in:** test: `tests/lang.rs::a_normative_keyword_in_prose_is_a_warning` (before:autonomous)

**Summary.**

An upper-case `MUST` or `SHOULD` outside a statement reads as an obligation that no requirement holds, so it is reported.

**Overview.**

The normative keywords: `SHALL`, `MUST`, `SHOULD`, `MAY`, `REQUIRED`, `RECOMMENDED` and `OPTIONAL`, in upper case. Every text but a requirement's or a need's statement is read for them: rulings, the statements of non-goals and assumptions, definitions, titles, context and options. Lower case is plain English and passes.

Five texts are never read: a non-goal's guards, the reason of a later parent, a named event's `how_you_will_know`, the criticality's cost and the spec's title. An open question of the review pass.

### <a id="lang-r014"></a>LANG-R014 Subjects of an area

> WHERE an area declares subjects in its `area.json`, spottor SHALL accept them as subjects of the requirements of that area.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D010](../areas/LANG.md#lang-d010) Which subjects a requirement may name
- **Terms:** `spottor`
- **Implemented in:** `src/lang/lexicon.rs::<Lexicon<'a>>::new` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_subject_an_area_declares_holds_in_that_area_alone` (autonomous)

**Summary.**

A part that one area alone talks about is declared beside the requirements that name it, not in the list every area reads (LANG-D010).

**Overview.**

`area.json` takes `subjects`, a list of systems written as in `spec.json`. A requirement of that area may name each as "the &lt;system&gt;"; a requirement of another area may not, and gets L004 (LANG-R004). A system that requirements of several areas name goes in `spec.json`.

- **Refers to:** [LANG-D010](../areas/LANG.md#lang-d010) Which subjects a requirement may name; [LANG-R004](../areas/LANG.md#lang-r004) A declared subject

### <a id="lang-r015"></a>LANG-R015 The pattern of a need

> IF a need does not follow the pattern of a need, THEN spottor SHALL report an error.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-016](../needs.md#need-016) Items are written right the first time
- **Cites:** [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement
- **Terms:** `spottor`
- **Implemented in:** `src/lang/ears.rs::parse_need` (autonomous), `src/lang/text.rs::<Scan<'_,'a,'_>>::need` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_need_says_which_group_needs_its_subject_to_do_what` (autonomous), test: `src/lang/ears.rs::tests::each_legal_need_parses_with_its_group_and_subject` (autonomous), test: `src/lang/ears.rs::tests::a_need_off_the_pattern_is_refused_with_why` (autonomous)

**Summary.**

A need has a pattern of its own, apart from a requirement's, so a reader never takes one for the other (LANG-D011).

**Overview.**

The pattern: `[WHERE <feature>,] [WHILE <state>,] [WHEN <event>, \| IF <condition>, THEN] <user group> needs <subject> [never \| not] to <response>.` "need" serves a group named in the plural. One sentence, with no `SHALL`. The verb is the first "need" or "needs" that the clauses before it allow, so a clause may name a need. Off the pattern, a need gets L016, which says what is missing.

- **Refers to:** [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement; [LANG-R003](../areas/LANG.md#lang-r003) The pattern of a requirement

### <a id="lang-r016"></a>LANG-R016 The user group of a need

> IF the user group a need names is not a user group the spec declares, THEN spottor SHALL report an error.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::stakeholder` (autonomous), `src/lang/lexicon.rs::<Lexicon<'a>>::is_group` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_need_names_a_user_group_the_spec_declares` (autonomous)

**Summary.**

A need names who needs it with the name of one of the spec's user groups, so a need and the groups it serves share one set of names (LANG-D011).

**Overview.**

The user group is the words before "needs". They name a group that is not retired when they equal its title, each without a leading "a", "an" or "the", and with the first letter in either case: "An author" names "The author". Otherwise the need gets L012, whose help lists the groups. Renaming a group rewords the needs that name it. The check does not ask that the group be one the need serves.

- **Refers to:** [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement; [GROUP-001](../needs.md#group-001) The author

### <a id="lang-r017"></a>LANG-R017 The subject of a need

> IF the subject of a need is neither the product nor a system the spec declares, THEN spottor SHALL report an error.

- **Status:** active since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/lang/text.rs::<Scan<'_,'a,'_>>::subject` (autonomous)
- **Enforced in:** test: `tests/lang.rs::a_need_names_the_product_or_a_declared_system_as_its_subject` (autonomous)

**Summary.**

A need names what it needs to act, the product or a declared system, as a requirement names its subject (LANG-D011).

**Overview.**

The subject is the words between "needs" and "to". It is read as a requirement's subject (LANG-R004): the product by its name alone, or "the &lt;system&gt;" for a system that `spec.json` declares or a dictionary defines as a term of kind system. A need is spec-wide, so a system that only an area declares is not one here. Otherwise the need gets L004.

- **Refers to:** [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement; [LANG-R004](../areas/LANG.md#lang-r004) A declared subject; [LANG-D010](../areas/LANG.md#lang-d010) Which subjects a requirement may name

## Decisions

### <a id="lang-d001"></a>LANG-D001 Which terms the texts of an area read

> An area reads its own terms and the terms of the spec, and a dependency on another area brings in none of its terms.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `term`

**Summary.**

Which dictionary terms the texts of an area may use: its own, the spec's, and perhaps those of the areas it depends on. A **term** is a word or phrase whose one meaning a dictionary fixes, so this sets where a word's meaning is looked up, and whether one word can mean two things in one spec.

**Overview.**

An **area** groups the items of one part of a spec under a code (`MODEL`, `LANG`) and lists the areas it **may depend on**: those whose items its own items may cite. A spec has one dictionary, and each area may have one of its own.

The case behind it (F38): in db2, nikessel's example, "commit" meant committing a transaction in the part modelled on Postgres, and creating and hashing objects in the part modelled on git. The git part depended on the Postgres part, and both defined the word.

It touches:
- every check of a word (LANG-R001) and the error for a term of another area (LANG-R010);
- the record of the terms an item uses, which looks each term up where the item reads it (LANG-D008);
- where a term is defined: in the spec, in an area, or built in.

**Detail.**

**Scenario.** Area `GIT` may depend on area `PG`, and both define `commit`. A requirement of `GIT` reads "IF a commit fails, THEN ...". Which definition does a reader take, and what does the check say?

**Hard cases.**
- A word that only `PG` defines, used in `GIT`: an error, a plain word, or a term `GIT` reads?
- Moving a term from an area to the spec, or back, changes which texts may use it.
- A word with one meaning in every area belongs in the spec; a word with two meanings needs a qualifier, such as "Postgres commit", on at least one side.
- A spec-wide item, such as a need, sits in no area: it reads the spec's terms, and the question is which area terms, if any, it may use.

**What 0.6.0 did.** An area read the terms of the areas it may depend on, and one word defined in two of them was reported as a clash. So two areas could define a word differently only if neither could depend on the other.

**Comparable practice.** Domain-driven design gives each bounded context its own language, and translates at the boundary between two contexts rather than sharing words.

**Record.**

F38 was raised in session 2, batch 3 (2026-11-24): areas stay, partly because each area has its own words, with db2's "commit" as the case. Where terms live, and how an area's definition relates to the spec's, was left to the session on language.

Asides of 2026-11-25 added to it:
- batch 5: an area names another area's word so the two are told apart, such as "Postgres commit", and may rename its own to "git commit". Ideally a word has one meaning in the spec; where it cannot, a word might have a base meaning and refinements for its contexts, perhaps held in the type system.
- batch 6: qualifying is enforced on both sides. Within one area, if "Postgres commit" exists, bare "commit" may not stand for git's commit.
- batch 9: a word goes in the spec's dictionary unless it needs more than one definition; an area defines a word only where it is ambiguous across areas.

Draft SG-LANG-02 of the draft spec (EV-006, 2026-11-25) put the question.

- **Refers to:** [LANG-R010](../areas/LANG.md#lang-r010) Terms of another area; [LANG-R001](../areas/LANG.md#lang-r001) Only known words; [LANG-D008](../areas/LANG.md#lang-d008) What a new definition of a term does to the items that use it; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Which terms may the text of an area use?

- **Option** `inherit`: An area reads its own terms, the spec's, and those of every area it may depend on; one word defined in two of them is a clash.
  - **Gains:** A term defined once is usable wherever its area is depended on, with no copy; the list of dependencies says which words an area reads.
  - **Costs:** Two areas that both need a word, one depending on the other, cannot both define it, as in db2; an area's words reach into every area that depends on it.
  - **Shape** (summary):

    ```text
    GIT may depend on PG  ->  GIT reads GIT, PG and spec terms; "commit" in GIT and PG is a clash
    ```

- **Option** `own`: An area reads its own terms and the spec's; depending on an area brings in none of its terms.
  - **Gains:** A term means one thing wherever it is read, and each area's words stay its own, as db2 needed.
  - **Costs:** A word defined only in an area it depends on cannot be used until this area defines it too, or the term moves to the spec; a shared meaning has to sit in the spec.
  - **Shape** (summary):

    ```text
    "commit" in a GIT text reads GIT's definition, else the spec's; never PG's
    ```

- **Option** `refine`: The spec holds a base meaning of a word, and each area a refinement of it, perhaps held in the type system.
  - **Gains:** One word keeps one core meaning across the spec, and each part says only how its use differs.
  - **Costs:** A further kind of definition, and a rule for how a refinement relates to its base; db2's two senses of "commit" share no core to refine.
  - **Shape** (summary):

    ```text
    spec: commit = make a change final;  PG: of a transaction;  GIT: of objects
    ```


- **Chosen:** `own`. Because: A term means one thing where it is read, and a word that means two things is then qualified. The words of an area are meant to be read only within it (`F38`).
- **Rejected:** `inherit`. Because: A word could then mean two things in one area. An area that relies on another does not take in its words, which the old tool did.
- **Rejected:** `refine`. Because: The two uses in the case behind it have no common core. A qualified word such as "Postgres commit" tells them apart with no other kind of definition.

### <a id="lang-d002"></a>LANG-D002 Which words a statement may use

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `dictionary`, `statement`, `term`, `vocabulary`

**Summary.**

Which words spottor accepts in a statement and the other texts it checks word by word. It decides whether each word's meaning can be looked up, and so whether a reader reads each statement one way (NEED-017), and how much an author has to declare before writing.

**Overview.**

A **statement** is the one main sentence of an item: the demand, the act or the claim it makes. Some other texts, such as a decision's ruling, may be checked the same way.

The words in play:
- **terms**: words or phrases whose one meaning a dictionary of the spec or of an area fixes, each with its kind (noun, verb, adjective, proper noun, system) and its inflections;
- **built-in words**: the function words of English (the, of, each), the keywords of the pattern (`SHALL`, `WHEN`), and a few built-in terms such as the kinds of item;
- **plain words**: common words with no special meaning in the spec, kept in a **vocabulary** file that several specs of a repository may share.

It touches LANG-R001 (unknown words), which terms an area reads (LANG-D001), and every write, since spottor refuses a write that adds an error (CLI-R001).

**Detail.**

**Scenario.** An agent writes "IF the lock is stale, THEN spottor SHALL reclaim it." `reclaim` is in no list. With a closed list, the write stops until someone adds `reclaim` as a plain word or defines it as a term. With an open list it passes, and nothing asks whether "stale" means here what it means elsewhere.

**Terms against plain words.** The line between them is the author's: a word with a meaning special to the spec is a term, any other word is plain. F26 made "spec file" and "content file" two terms after one need was misread. A kind and its inflections let one entry cover `report`, `reports`, `reported` and `reporting`.

**Hard cases.**
- A word used both plainly and in a special sense.
- A shared vocabulary: a plain word added for one spec is accepted in every spec that reads the file.
- The cost of entry: a spec moved from another tool meets every word it uses at once.

**Comparable tools** (from memory, not checked). ASD Simplified Technical English keeps a dictionary of approved words, each with one meaning, and lets a project add its own technical names and verbs. Attempto Controlled English reads content words from a closed lexicon, with the function words built in.

**Record.**

Session 1, batch 1, question 2 (2026-11-23) went through 0.6.0's groups of needs. For "trust in the text" it offered three paths: keep the language as it was, keep a lighter check with no dictionary of parts of speech, or drop the dictionary and check only the structure. nikessel asked to see the old needs one by one instead; the agent's notes on them kept "a reader reads each statement one way" as a need and left how far the language is checked to session 3. It became NEED-017.

F15 (2026-11-23): the old need 001 said only that the tool reports drift, and "drift" was no term of the old dictionary, so what it meant sat in the title and the rationale.

Draft SG-LANG-01 of the draft spec (EV-006, 2026-11-25) put the question.

- **Refers to:** [NEED-017](../needs.md#need-017) Each statement reads one way; [LANG-R001](../areas/LANG.md#lang-r001) Only known words; [LANG-D001](../areas/LANG.md#lang-d001) Which terms the texts of an area read; [CLI-R001](../areas/CLI.md#cli-r001) A write that adds an error; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Which words may a statement use?

- **Option** `both`: Every word is a term of a dictionary, a built-in word, or a plain word of the vocabulary; any other word is an error.
  - **Gains:** Each word with a special meaning has one definition to look up, and a word nobody declared is caught at the write.
  - **Costs:** An author adds each new plain word or term before the statement passes; two lists to keep, and the line between a term and a plain word is a judgment.
  - **Shape** (summary):

    ```text
    dictionary.json: terms with kind and definition;  words.json: plain words
    ```

  - **Shape** (detail):

    ```json
    // dictionary.json
    {"spec file": {"kind": {"noun": {"plural": "spec files"}}, "definition": "A file of a spec ...", "status": "approved"}}
    // words.json, shared by the specs of a repository
    {"words": ["file", "files", "read", "reads", "..."]}
    ```

- **Option** `free`: Any English word is accepted; the check covers the pattern, the length and modal words only.
  - **Gains:** Nothing to declare: an author writes in their own words, and no list grows or goes stale.
  - **Costs:** A word with two meanings, or a special meaning nobody wrote down, goes unseen; the old need's "drift" would pass.
  - **Shape** (summary):

    ```text
    spottor SHALL reclaim a stale lock.   -> no word is looked up
    ```

- **Option** `lighter`: One flat list of terms and plain words with no kinds of word: each form is listed as it is written.
  - **Gains:** One list, easy to read and to add to, with no grammar to learn.
  - **Costs:** Each inflection is its own entry, so one meaning is split over several, and a new definition has to find them all; a term is told from a plain word only by a mark.
  - **Shape** (summary):

    ```json
    {"report": "term: ...", "reports": "term: ...", "reported": "term: ...", "file": "plain"}
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Each word of a statement is a term of a dictionary, a built-in word, or a plain word of the vocabulary of the repository.

- **Chosen:** `both`. Because: It did well in the old tool, and it keeps the meaning of each domain word in one place.
- **Rejected:** `free`. Because: A word that means two things would then go unseen.
- **Rejected:** `lighter`. Because: Kinds let each form of a term be written once with it, and the old tool showed that this works.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="lang-d003"></a>LANG-D003 Whether a spec can give a built-in term its own meaning

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`, `term`

**Summary.**

spottor builds in a few terms, such as the kinds of item, so every spec can use them without a dictionary entry. The question is whether a spec that means something else by one of them can define it again, so that its statements are read by its own meaning (NEED-017).

**Overview.**

A **built-in term** is one spottor defines for every spec: the kinds of item (need, requirement, decision, ...) and the two words of a grade, `confidence` and `likelihood`. A spec's own **dictionary** defines the rest.

The case (F48): 0.6.0 defined `likelihood` for every spec as a plain scale of how probable an assumption is. This spec means the IPCC likelihood, given only at high confidence or above (MODEL-D030). `term add likelihood` was refused, so MODEL-R001 cited a definition that said something else, and the generated dictionary showed the built-in one.

It touches the record of the terms each item uses (LANG-D008), and LANG-R012.

**Detail.**

**Scenario.** A medical spec means by "report" a filing to a regulator, not spottor's kind of item. With the built-ins fixed, it writes around its own word ("filing"), or its statements are read by spottor's meaning. With a definition of its own, they read its way.

**Hard cases.**
- A redefined term no longer means what a reader of another spec expects; the generated dictionary has to show which definition holds.
- When a release of spottor changes a built-in definition, a spec that defined the term again keeps its own; one that did not reads the change.
- An area that defines the word again, under a spec that also did.

**The other way out**, which F48 names too: keep the built-ins so few and generic that no spec needs another meaning.

**Record.**

F48 was raised by the agent on 2026-11-25 while writing the MODEL decisions with 0.6.0, when `term add likelihood` was refused. Until it was settled, the IPCC meaning was carried in the definitions of `grade` and `confidence` and in MODEL-D011. F48 named two ways out: a spec defines a core term again, recorded as its own, or the core terms are few and generic enough that none needs it.

Draft SG-LANG-03 of the draft spec (EV-006, 2026-11-25) put the question.

- **Refers to:** [NEED-017](../needs.md#need-017) Each statement reads one way; [MODEL-D030](../areas/MODEL.md#model-d030) Which measures a graded claim carries; [MODEL-R001](../areas/MODEL.md#model-r001) No likelihood below high confidence; [LANG-D008](../areas/LANG.md#lang-d008) What a new definition of a term does to the items that use it; [LANG-R012](../areas/LANG.md#lang-r012) A built-in term defined again; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Can a spec give a built-in term a definition of its own?

- **Option** `never`: Built-in terms are fixed, and kept so few and generic that no spec needs another meaning.
  - **Gains:** Every spec reads a built-in term the same way, so a reader moving between specs is never misled; no rule is needed for which definition wins.
  - **Costs:** A spec whose domain uses one of the words writes around it, or cites a definition that says something else, as MODEL-R001 did under 0.6.0.
  - **Shape** (summary):

    ```text
    spottor term add likelihood ...   -> refused: a built-in term
    ```

- **Option** `override`: A spec, or an area, defines a built-in term again in its own dictionary; its texts read that definition and record it.
  - **Gains:** A spec says what it means by its own words, and the definition shows in its dictionary like any other term.
  - **Costs:** One word means different things in different specs; a reader who knows spottor's meaning can misread a spec that changed it; a later change of the built-in no longer reaches that spec.
  - **Shape** (summary):

    ```json
    dictionary.json: {"likelihood": {"kind": {"noun": {}}, "definition": "The IPCC likelihood ...", "status": "approved"}}
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A spec can give a built-in term its own definition, recorded as its own, so that its statements read by that meaning.

- **Chosen:** `override`. Because: A spec that means another thing by a built-in word is otherwise misread.
- **Rejected:** `never`. Because: The spec of spottor already needed another meaning of a built-in term, the likelihood of a grade.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="lang-d006"></a>LANG-D006 How a response that joins two acts is reported

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

A requirement's **response** is what follows `SHALL`. One that joins two acts with "and" or "or" holds two claims, and a failing test does not say which broke. The question is how firmly spottor holds a response to one act.

**Overview.**

It applies to the responses of requirements, and of needs: what follows "to" (LANG-D011). An **allow** is an entry on an item that names a diagnostic code and the reason it does not apply there.

The hard part: "and" and "or" do not always join acts. "Each file and directory", or "read or written", can name one aim. A check that reads words, not meaning, cannot tell these apart.

A **warning** is reported and passes unless the configuration makes warnings fail; an **error** fails the check, and spottor refuses a write that adds one.

It touches LANG-R005, the allows on items, and NEED-017 (each statement reads one way).

**Detail.**

**Scenario.** "spottor SHALL refuse the write and name the errors it adds." One act or two? Split, it is two requirements, each with its own test. Kept, a test that fails on the second half shows as a failure of the whole.

**What 0.6.0 did.** It warned on a joined response, and an item could carry an allow with its reason. Under it, 17 of this spec's needs carried such an allow.

**Record.**

Draft SG-LANG-06 of the draft spec (EV-006, 2026-11-25) put it, as a rule of 0.6.0. No session asked it.

- **Refers to:** [LANG-R005](../areas/LANG.md#lang-r005) One act for each response; [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement; [NEED-017](../needs.md#need-017) Each statement reads one way; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** How should spottor report a response that joins two acts?

- **Option** `error`: A joined response is an error, and a write that adds one is refused.
  - **Gains:** No requirement holds two claims: each act gets its own statement and its own test.
  - **Costs:** A single aim that needs two words joined has to be split or reworded, with no way to record why.
  - **Shape** (summary):

    ```text
    error: the response joins acts with "and"
    ```

- **Option** `warn`: A joined response is a warning, unless an allow on the item gives the reason.
  - **Gains:** The author is told, and can keep a joined aim with its reason on record.
  - **Costs:** A warning can be ignored where warnings pass, and an allow with a weak reason silences it for good.
  - **Shape** (summary):

    ```json
    "allow": {"L005": "The joined words name parts of one aim."}
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A response that joins acts is a warning, unless an allow on the item gives the reason.

- **Chosen:** `warn`. Because: Two acts in one requirement hide which one fails, so a joined response is reported, and an allow keeps a joined aim with its reason.
- **Rejected:** `error`. Because: Some single aims need two words joined.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="lang-d007"></a>LANG-D007 How the length and the wording of a statement are held

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`

**Summary.**

Three checks on how a statement is worded: a maximum number of words, no modal word but `SHALL`, and vague words reported. Each guards against a statement read more than one way, or one that claims less than it seems, so together they set how far the language holds NEED-017.

**Overview.**

A **modal word** says how strongly something holds: may, must, should, would, can, will. A **vague word** says less than it seems: fast, easy, appropriate, user-friendly. A **normative keyword** is a modal in upper case, such as `MUST` or `SHOULD`, as RFC 2119 uses them.

Each check has its own questions: how long is too long, which words count as modal or vague, and which texts are held to it. A **statement** is the one main sentence of an item; other texts, such as a decision's ruling, its context or a title, may be held to less.

It touches LANG-R002, R006, R007 and R013, the limit in the spec's settings, and MODEL-D008 (a requirement is specific at every level).

**Detail.**

**Scenario.** "spottor SHALL report drift quickly where it can." "quickly" gives nothing to test; "can" makes the demand optional. A statement that also lists its exceptions grows past what one reading holds.

**Strictness by text.** A statement could be held to all three checks; a ruling to its words and the length of each sentence; prose, such as titles and context, only to deprecated terms and normative keywords. 0.6.0 had three levels like these.

**Hard cases.**
- A vague word with a measure beside it ("fast: under one second") is precise, yet a word list flags it.
- A modal inside a quoted literal or a code span names a word, not an obligation.
- A limit set per spec lets one spec allow what another refuses.

**Comparable rules** (from memory, not checked). ASD Simplified Technical English caps a procedural sentence at 20 words and a descriptive one at 25. RFC 2119 fixes what `MUST`, `SHOULD` and `MAY` mean in a specification. Prose linters such as Vale flag weasel words.

**Record.**

Draft SG-LANG-07 of the draft spec (EV-006, 2026-11-25) put it, drawing on 0.6.0's rules. No session asked it.

- **Refers to:** [NEED-017](../needs.md#need-017) Each statement reads one way; [MODEL-D008](../areas/MODEL.md#model-d008) Whether a parent requirement may be broad; [LANG-R002](../areas/LANG.md#lang-r002) A limit on length; [LANG-R006](../areas/LANG.md#lang-r006) No modal word; [LANG-R007](../areas/LANG.md#lang-r007) Vague words are warnings; [LANG-R013](../areas/LANG.md#lang-r013) Normative words in prose; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Is a statement held to a length, with no modal word and no vague word?

- **Option** `checked`: A statement has at most the words its spec allows (25 by default), no modal word but `SHALL`, and each vague word is a warning.
  - **Gains:** Each statement makes one claim in words that can be tested, and an agent's first draft is caught before it is written.
  - **Costs:** Lists of modal and vague words to keep; a precise statement that needs 26 words is split; a measured "fast" still warns.
  - **Shape** (summary):

    ```json
    spec.json: "settings": {"word_limit": 25}
    ```

- **Option** `loose`: No limits: how long a statement is, and which modal or vague words it holds, is left to the author and the guide.
  - **Gains:** Nothing to tune or allow; an author writes the clearest sentence, however long.
  - **Costs:** A long statement can carry two claims, "should" makes a demand optional, and "fast" passes as if it were a measure.
  - **Shape** (summary):

    ```text
    spottor SHALL report drift quickly where it can.   -> passes
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A statement has at most the words its spec allows and no modal word, and each vague word in it is a warning.

- **Chosen:** `checked`. Because: Each makes a statement harder to read one way.
- **Rejected:** `loose`. Because: Long statements in the old spec held two claims.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="lang-d008"></a>LANG-D008 What a new definition of a term does to the items that use it

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `due`, `revision`, `term`

**Summary.**

A statement means what its terms mean, so a new definition can change what an item says without a word of it changing. The question is whether spottor notices, and how: by recording which definition each item was read against, by telling whoever changes the term, or not at all.

**Overview.**

A term's **revision** is a short hash of its kind and its definition. An item is **due** when something it rests on has changed: it comes back until someone reviews it, that is, reads it again and records that it still holds. REVIEW-D004 does this for the items an item cites.

The case: this spec defines `author` as the person who writes the items of a spec and edits them later. Define it as "a person or an agent", and every item that names an author claims something else.

It touches NEED-018 (a citation keeps leading to what it meant), the commands `term define` and `term deprecate`, and the format of each kind of item that would record terms.

**Detail.**

**Hard cases.**
- A definition reworded with the same meaning brings its users back for nothing.
- A hand edit of `dictionary.json`, or a merge that changes a definition, runs no command.
- Deprecating a term for another changes no meaning; its uses can be reported where they stand.
- Built-in terms change with a release of spottor, not in the spec.
- Which kinds record: a kind whose text uses terms but holds no record cannot come back.

**What 0.6.0 did.** It recorded the terms that requirements used, and no other kind's (review brief RV-FMT-01).

**Record.**

Draft SG-LANG-08 of the draft spec (EV-006, 2026-11-25) put it, as REVIEW-D004 applied to terms. No session asked it. F43 (nikessel, 2026-11-25) asks that defaults lean strict: "a few false positives over one missed review".

- **Refers to:** [NEED-018](../needs.md#need-018) A citation stays correct; [REVIEW-D004](../areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back; [LANG-R009](../areas/LANG.md#lang-r009) A new definition brings users back; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** What happens to the items that use a term when the term gets a new definition?

- **Option** `due`: Each item records the revision of each term it uses, on every write and review; a new definition makes those items due.
  - **Gains:** A changed meaning brings back exactly the items that read it, however the definition changed: by a command, a hand edit or a merge.
  - **Costs:** A field on every kind that records terms, kept up to date on each write; a reworded definition with the same meaning brings every user back.
  - **Shape** (summary):

    ```json
    "terms": {"author": "a87df090d4a3", "spec": "ccc01e7f959b"}
    ```

- **Option** `notice`: No record: `term define` and `term deprecate` list, in their output, the items whose text uses the term.
  - **Gains:** No field in the format; whoever changes the term sees what to read again, at the moment it matters.
  - **Costs:** Nothing is kept, so the list is gone once the output scrolls past; a hand edit or a merge prints nothing, and the items never show as due.
  - **Shape** (summary):

    ```text
    term `author` defined again; these items use it: NEED-003, MODEL-A001, GROUP-001, ...
    ```

- **Option** `silent`: Terms change freely; nothing records which definition an item was read against.
  - **Gains:** Nothing to record or keep, and a dictionary can be tidied without bringing anything back.
  - **Costs:** A statement can change its meaning with nobody seeing it, and a citation (NEED-018) can lead to something it did not mean.
  - **Shape** (summary):

    ```text
    spottor term define author --definition "..."   -> nothing else changes
    ```


<details><summary>The choice, which no human has seen yet</summary>

> Each item records the revision of each term it uses, and a new definition makes those items due.

- **Chosen:** `due`. Because: A statement means what its terms mean, so a new definition can change it.
- **Rejected:** `notice`. Because: Nothing is kept, so a hand edit or a merge that changes a definition goes unseen.
- **Rejected:** `silent`. Because: A statement could then change its meaning unseen.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="lang-d009"></a>LANG-D009 Whether a non-goal says that the check of statements reads English alone

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `statement`, `tool`

**Summary.**

spottor's check of statements is built for English: its function words, its inflections and the keywords of the pattern are English. The question is whether that limit is written down as a **non-goal**, an item naming something a builder would likely add unasked, or left to the decision alone.

**Overview.**

A non-goal guards against work nobody asked for. F16 says it names something a builder, in practice the agent, is very likely to raise or build unless told not to; it is not a record of every option rejected in design, which belongs to decisions.

So the question turns on how likely it is that a builder of spottor adds other natural languages to the check unasked. A non-goal also reaches further than a decision: a builder reads it, and its guards name what it blocks.

It touches LANG-R001 (the words a statement may use) and the two non-goals of this spec (files of earlier builds, the network).

**Record.**

Session 1, batch 1, question 3 (2026-11-23) listed "natural languages other than English" among candidate non-goals. Batch 7, question 1 rated it low, together with issue trackers, an editor and items shared across repositories, and nikessel judged the candidates on 2026-11-24 (F33). Draft SG-LANG-09 of the draft spec (EV-006, 2026-11-25) listed it again, as a non-goal for nikessel to strike.

- **Refers to:** [LANG-R001](../areas/LANG.md#lang-r001) Only known words; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Is the check of statements in English alone written down as a non-goal?

- **Option** `english`: The check reads English alone, and the spec holds no non-goal for it; the decision records the limit.
  - **Gains:** The list of non-goals stays short, holding only what a builder would likely add, so each one is read.
  - **Costs:** A builder who wants another language finds no item that blocks it, only a decision to read.
  - **Shape** (summary):

    ```text
    non-goals/: 001 files of earlier builds, 002 the network   (no entry for languages)
    ```

- **Option** `non-goal`: A non-goal says the check reads English alone, with a guard naming what it blocks.
  - **Gains:** A builder sees the limit where the spec lists what not to build, and the guard says what to leave alone.
  - **Costs:** It guards against something no builder is likely to try, which F16 asks non-goals not to do, and a long list of non-goals is read less.
  - **Shape** (summary):

    ```text
    NG: The spec has no need for spottor to check statements in a language other than English.
    guard: A builder adds dictionaries and grammar for other languages.
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The tool checks statements in English only, and the spec holds no non-goal for it.

- **Chosen:** `english`. Because: A builder is unlikely to add other languages, so a non-goal says nothing. An agent given the spec would ask before it built any of these, other than code for old files (`F33`).
- **Rejected:** `non-goal`. Because: A non-goal is for what a builder would add unasked.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="lang-d010"></a>LANG-D010 Which subjects a requirement may name

> `spec.json` names the subjects of every area, each `area.json` adds the subjects of its own area, and a requirement names one of them.

- **Status:** active since 2026-12-02
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-002](../needs.md#ev-002) Briefing 1b: the subject of a requirement; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Summary.**

The **subject** of a requirement is the noun phrase before `SHALL`: who does the act. The question is which subjects spottor accepts, how a spec names them, and whether spottor checks them. It decides whether a reader can tell which part answers for a behaviour, and whether two names for one part go unseen.

**Overview.**

In "spottor SHALL hold each item in a file of its own", the subject is spottor, the **product**. A larger spec may name a part instead: "the index SHALL ...". Such a named part is a **system**.

Session 1 settled the form (see the record): the product by its proper name with no "the", or a system, subsystem or area, as fits the requirement. What is left is how subjects are declared and checked.

It touches:
- the shape of a need's statement, whose subject is also read (LANG-D011);
- the dictionary, where a system may be a term;
- every requirement of this spec: all 171 name spottor, so they stay valid under every option.

**Detail.**

**Scenario.** One author writes "the cache SHALL drop an entry whose file changed", another "the parse cache SHALL ..." about the same part. With no check, a reader thinks there are two parts. The other way round, a rule too strict forces "spottor SHALL" onto a statement about one part, and a spec at component level reads less precisely.

**Research** (EV-002, for session 1):
- EARS wants one explicit system name in each statement, not a vague "the system".
- The INCOSE guide to writing requirements (rule R3) makes the subject the entity at the requirement's level: system, subsystem or component. A requirement at the wrong level moves.
- Ivy Hooks calls a system spec full of subsystem subjects the "subject trap".
- GEARS (2025, for specs that drive AI coding) accepts any noun.

**toulmin 0.6.0** accepted only `the <system>`, a dictionary term of kind system. Its spec said "the tool" everywhere, and `toulmin SHALL` was refused.

**Hard cases.**
- A part that several areas talk about.
- A requirement that refines another requirement, one level down: the product or the part?
- Renaming a part rewrites every statement that names it.

**Record.**

F13 (nikessel, 2026-11-23): "the" should not be forced, so `toulmin SHALL ...` is possible; one system or one per area is perhaps a setting per project.

Session 1, batch 1, question 4 (2026-11-23) offered systems: one, "the tool"; several by role; one per deliverable; or systems with human roles as terms. nikessel first asked "what promotes the most understanding?" and wanted research (EV-002). Batch 2 put it again along four axes: how many entities (one, one per level, per area, any declared); the form; fixed or a setting; and whether the tool checks only that the subject is declared, or also that it fits the level.

Answered on 2026-11-24: a requirement's subject is "either the product, by its proper name with no 'the', or a system, subsystem or area, as fits the requirement". How spottor declares and checks subjects was left to the session on language. Batch 9, question 1 (2026-11-24) kept 0.6.0's "The tool SHALL" as a stopgap, since 0.6.0 refused "spottor SHALL".

Draft SG-LANG-04 of the draft spec (EV-006, 2026-11-25) put the question, and its index listed it for nikessel's closer look. The blind brief RV-LANG-D004 (2026-11-26) put it with four options.

The agent first took it for nikessel as LANG-D004 (2026-11-25), which ruled for `declared`. nikessel answered it afresh in batch 3 of the queue (2026-12-02), shown the options without the agent's choice, with an option of their own: `spec-and-area`. This decision supersedes LANG-D004.

- **Refers to:** [EV-002](../needs.md#ev-002) Briefing 1b: the subject of a requirement; [LANG-D004](../areas/LANG.md#lang-d004) Which subjects a requirement may name (retired); [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-002](../needs.md#ev-002) Briefing 1b: the subject of a requirement: "GEARS, a 2025 offshoot aimed at specs for AI coding, generalises the slot to any noun: system, component, service, agent, function or artifact."

**Question.** Which subjects may a requirement name, and does spottor check them?

- **Option** `declared`: `spec.json` names the product, and each system is declared, there or as a term of kind system; any requirement may name any of them, and any other subject is an error that lists them.
  - **Gains:** A second name for a part is caught, and a spec with one product needs no setup beyond its name.
  - **Costs:** Nothing checks that the subject fits the level, so a requirement under a need may name "the index"; declaring a part is one more step, and renaming one rewrites its statements.
  - **Shape** (summary):

    ```json
    "subjects": {"product": "spottor", "systems": ["index"]}
    ```

  - **Shape** (detail):

    ```text
    spottor SHALL ...        accepted: the product, by its name alone
    the index SHALL ...      accepted: a declared system
    the cache SHALL ...      error: not a declared subject; name one of: spottor, the index
    ```

- **Option** `free`: Any noun phrase may be the subject, as GEARS allows; only the usual check of words applies.
  - **Gains:** No setup: an author writes "the parser SHALL" the moment it helps.
  - **Costs:** Synonyms and near duplicates go unseen, and a reader cannot list the parts the spec talks about.
  - **Shape** (summary):

    ```text
    the parse cache SHALL ...   -> accepted, if each word is known
    ```

- **Option** `per-area`: Each area lists its subjects, and a check applies INCOSE's rule R3: a requirement under a need names the product, one under a requirement a part from its area's list.
  - **Gains:** The strictest reading, and it catches the subject trap.
  - **Costs:** The most setup and rules to learn; a part that several areas use is declared in each; a spec with one subject gains nothing from it.
  - **Shape** (summary):

    ```json
    area.json: "subjects": ["index", "cache"]
    ```

- **Option** `product`: Every requirement names the product, as in `spottor SHALL`; there are no systems to declare.
  - **Gains:** Nothing to set up, one reading everywhere, and the one explicit name EARS asks for.
  - **Costs:** A requirement about one part cannot name it, so a large product reads as one block; it narrows the session 1 answer, which allowed a system.
  - **Shape** (summary):

    ```json
    "subjects": {"product": "spottor"}
    ```

- **Option** `spec-and-area`: `spec.json` declares the product and the systems every area may name; an area may declare more in its `area.json`, which only its own requirements may name. Any other subject is an error that lists them.
  - **Gains:** A part is declared beside the requirements that name it, or once for every area; a second name for a part is caught.
  - **Costs:** Nothing checks that the subject fits the level; a subject may sit in two places, so a reader looks in both; a part a second area starts to name moves to `spec.json`.
  - **Shape** (summary):

    ```json
    spec.json: "subjects": {"product": "spottor", "systems": ["index"]}
    areas/STORE/area.json: "subjects": ["cache"]
    ```

  - **Shape** (detail):

    ```text
    STORE-R020: the cache SHALL ...   accepted: declared by STORE
    LANG-R020: the cache SHALL ...    error: not a declared subject; name one of: spottor, the index
    ```


- **Chosen:** `spec-and-area`. Because: A part is declared where it is named: in its area, or once for the whole spec.
- **Rejected:** `declared`. Because: Every subject would then be in one list, though most parts are named by one area only.
- **Rejected:** `free`. Because: Two names for one part could then go unseen.
- **Rejected:** `per-area`. Because: It asks the most of an author, and a part that several areas name would be declared in each.
- **Rejected:** `product`. Because: It allows less than the answer of session 1, which lets a requirement name a system as its subject.

### <a id="lang-d011"></a>LANG-D011 The shape of a need's statement

> A need names a declared user group, then `needs`, the product or a declared system, `to` and its response, and has no `SHALL`.

- **Status:** active since 2026-12-02
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings; [EV-007](../needs.md#ev-007) Research: the shape of a need's statement

**Summary.**

A **need** says why something matters to a user group; a **requirement** says how the product meets it. The question is the grammar of a need's one sentence. It decides which checks a need gets, what an agent writes the first time (NEED-016), and whether a reader can tell a need from a requirement at a glance.

**Overview.**

A need is spec-wide (`NEED-017`) and serves one or more **user groups** (here GROUP-001, the author, and GROUP-002, open-source users). A requirement belongs to an area, refines a need, and is anchored to code. F15 drew the line: a need says why something matters to a user, a requirement says how the tool meets it.

**EARS** is the template requirements follow: optional clauses (WHERE, WHILE, WHEN, IF ... THEN), then `<subject> SHALL <response>`. The **controlled language** checks every statement: known words, at most 25 words in this spec, and no modal word but `SHALL`.

The **systems-engineering standard** (INCOSE's guide to writing requirements, EV-007) gives needs a pattern of their own, `The <stakeholders> need the <entity> to <response>`, with no "shall", so a need is never read as a requirement.

It touches the subject rule (LANG-D010), the guide on needs, the 32 needs of this spec, and the requirements under them, which come back for a short review if the needs are reworded.

**Detail.**

**Two real needs** are written each way in the options' shapes: NEED-003 (what the agent wrote) and NEED-020 (a misread file).

**History of the needs.** They were first written with toulmin 0.6.0, whose check forced its `The tool SHALL ...` form on them. Their titles were written freely and read from the user's side ("A reader can tell built from planned").

**Hard cases.**
- A need with no natural actor: NEED-020 is about a check that does not pass on a misread file.
- A need that joins several parts of one aim. Under 0.6.0, which read needs as requirements, 17 needs carried an allow of its warning on joined acts.
- The users the needs name ("a reader", "a builder", "a developer") are not the two declared groups.
- The 25-word limit bites on a longer form.
- With one main group, most needs start the same way, as "As a user" does in stories.

**Other forms** (EV-007). The older stakeholder form, `<stakeholder> shall be able to <capability>` (Hull, Jackson and Dick), names the user but keeps "shall". Job stories (`When ..., I want to ..., so I can ...`) are longer than user stories and as much a wish. Outcome statements (`Minimize the time it takes to ...`) fit only a need about time or likelihood.

**Record.**

F15 (nikessel, 2026-11-23, on reading the old needs in full): the old need 001 said only that the tool reports drift, which nobody could act on. A need says why something matters to a user; a requirement says how the tool meets it.

The agent's second draft of the needs (session 1, 2026-11-23) wrote each as `spottor SHALL let <a user> <act>`, marked as a draft form (F13). Batch 9, question 1 (2026-11-24) kept 0.6.0's `The tool SHALL ...` as a stopgap until spottor could check its own spec.

Draft SG-LANG-05 of the draft spec (EV-006, 2026-11-25) put the question, and its index listed it for nikessel's closer look. The blind brief RV-LANG-D005 (2026-11-26) put four shapes, each with NEED-003 and NEED-020 written in it. The agent first took it for nikessel as LANG-D005 (2026-11-25), which ruled for `keep`.

Batch 3 of the queue (2026-12-02) put the four options to nikessel. They saw pros and cons in each, clearly liked none, and asked for research online, more discussion, and the agent's view. The agent gathered EV-007 and put the question again in chat on 2026-12-02 with a fifth option, `stakeholder-needs`, which it put first; nikessel took it. This decision supersedes LANG-D005.

- **Refers to:** [EV-007](../needs.md#ev-007) Research: the shape of a need's statement; [LANG-D005](../areas/LANG.md#lang-d005) The shape of a need's statement (retired); [LANG-D010](../areas/LANG.md#lang-d010) Which subjects a requirement may name; [NEED-016](../needs.md#need-016) Items are written right the first time; [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote; [NEED-020](../needs.md#need-020) A check never passes on a misread file; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-007](../needs.md#ev-007) Research: the shape of a need's statement: "To tell them from requirements, need statements do not include "shall" or another word that marks a requirement."

**Question.** In what shape should the statement of a need be written?

- **Option** `free`: One free sentence, checked like a decision's ruling: known words, length, no modal; no pattern and no fixed subject.
  - **Gains:** The author picks the clearest wording, the why fits in the sentence, and no further pattern is built.
  - **Costs:** Nothing checks that a need names a user or stays about why, so mechanism can creep back in (F15); needs read unlike each other.
  - **Shape** (summary):

    ```text
    NEED-003: How much of each item the agent wrote stays visible to an author, who judges and compares the parts later.
    NEED-020: A check that passes has read every spec file whole and right.
    ```

- **Option** `group`: The user as the subject, `<a user> <does something>`, in the present tense, since "can" is a refused modal; the subject is checked against declared users.
  - **Gains:** It reads from the user's side, as the titles do, and cannot be taken for a requirement; it puts F15's line into the grammar.
  - **Costs:** A second pattern to build and teach; it reads as a fact rather than a need; a need with no natural actor (NEED-020) reads strained.
  - **Shape** (summary):

    ```text
    NEED-003: An author sees how much of each item the agent wrote, to judge and compare the parts later.
    NEED-020: An author never sees a check pass on a spec file that spottor read wrong or only in part.
    ```

- **Option** `keep`: The shape of a requirement: EARS with the product as subject, and `let <a user> <act>` where a user acts.
  - **Gains:** One grammar and one parser for needs and requirements, with every check of the language; needs on the product's side fit as easily as those on the user's.
  - **Costs:** A need looks like a requirement, so the line between why and how rests on the reader and the guide; a vague need such as "spottor SHALL report drift" stays writable.
  - **Shape** (summary):

    ```text
    NEED-003: spottor SHALL let an author see how much of each item the agent wrote, to judge and compare the parts later.
    NEED-020: spottor SHALL NOT pass a check on a spec file that it read wrong or only in part.
    ```

- **Option** `stakeholder-needs`: The standard's need pattern: the optional clauses of EARS, then `<user group> needs <subject> to <response>`, or `never to` and `not to`; the group is checked against the declared groups, the subject as a requirement's, and there is no `SHALL`.
  - **Gains:** It names who needs what, from the user's side, and reads well where the user does not act; with no `SHALL` it is never read as a requirement; a reader from systems engineering knows it.
  - **Costs:** One more pattern to parse and teach; every need is reworded and the requirements under them reviewed; most needs start "An author needs spottor to"; renaming a group rewords its needs.
  - **Shape** (summary):

    ```text
    NEED-003: An author needs spottor to show how much of each item the agent wrote, to judge and compare the parts later.
    NEED-020: An author needs spottor never to pass a check on a spec file that it read wrong or only in part.
    ```

- **Option** `story`: A user story, the agile form: "As a &lt;group&gt;, I want &lt;goal&gt;, so that &lt;reason&gt;".
  - **Gains:** The why is part of the sentence, and the group is named and checkable against the groups; most developers know the form.
  - **Costs:** Longer, so the 25-word limit bites; a third pattern, in the first person; "want" states a wish, which is harder to judge as met.
  - **Shape** (summary):

    ```text
    NEED-003: As an author, I want to see how much of each item the agent wrote, so that I judge and compare the parts later.
    NEED-020: As an author, I want no check to pass on a misread spec file, so that a passing check means the spec was read whole.
    ```


- **Chosen:** `stakeholder-needs`. Because: It names who needs what with no `SHALL`, so a need is never read as a requirement, and it is the form of the standard.
- **Rejected:** `free`. Because: Nothing would then check that a need names a user or stays about why.
- **Rejected:** `group`. Because: It reads as a fact rather than a need, and it strains where the user does not act.
- **Rejected:** `keep`. Because: A need would still read as a requirement, so the line between why and how would rest on the reader.
- **Rejected:** `story`. Because: It is about a third longer, so the limit of words binds sooner, and what a user wants is harder to test.

## Questions

### <a id="lang-q001"></a>LANG-Q001 Which kinds of item record the terms they use

> Which kinds of item record the revisions of the terms they use, so that a new definition brings them back?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

LANG-D008 and LANG-R009 say a new definition of a term brings back each item that uses it. Only requirements, decisions, needs and non-goals record which definitions they read, so an assumption, a question, a spike, a dimension or a user group never comes back for a term.

**Overview.**

A **term** is a word or phrase whose one meaning a dictionary fixes; its **revision** is a short hash of its kind and definition. An item is **due** when something it rests on has changed.

An item comes due for a term only if its file records the term's revision:
- a requirement in `cites.terms`, from its statement;
- a decision in `grounds.terms`, from its ruling;
- a need or a non-goal in `terms`, from its statement.

Assumptions, questions, spikes, dimensions and groups have no such field. Their text is still checked against the dictionary; what is missing is a record of which definition it was read against.

**Suggested:** every. LANG-D008 then holds as written. F43 asks defaults to lean strict, and F23 owes no compatibility, so the field costs a converter run, not a migration.

**Why you:** it either narrows a decision taken for you, or changes the file format of five kinds.

**Detail.**

**Scenario.** This spec defines `author` as the person who writes the items of a spec and edits them later. GROUP-001 reads "The author of a spec, who designs software with spottor"; MODEL-A001 assumes the only users of spottor are its author. Run `spottor term define author --definition "A person or an agent who writes ..."`: every requirement and decision whose statement or ruling uses `author` comes due. GROUP-001 and MODEL-A001 do not, though the group now takes in agents and the assumption claims something else. MODEL-D021 cites MODEL-A001 by revision, so it does not come back either: the assumption's own text did not change.

**A narrower gap.** A decision records the terms of its ruling only; its question and its reasons are not read for terms.

**Size.** This spec has 2 groups, 3 dimensions, 1 assumption, 8 questions and no spike, against 171 requirements and 136 decisions.

**Effort.** `every`: a `terms` field on five kinds in `src/model/kinds.rs`, `recorded_text` (`src/lang/terms.rs`) and `pinned` (`src/review/due.rs`) extended, the converter, and a test per kind. `four`: two statements reworded. `notice`: a list in the output of two commands.

**Record.**

Found by the fidelity review of the build (finding 17, 2026-11-25): a redefined term did not make every user due. The review fixed it for needs and non-goals, which gained a `terms` field in its batch F, and left the other five kinds, since a field on each is a format change. Written up as RV-FMT-01 in `docs/drafts/review/05-format.md` (2026-11-26). Checked against the code at code/spottor 22e5f7f: unchanged. toulmin 0.6.0 recorded the terms of requirements only.

- **Refers to:** [LANG-D008](../areas/LANG.md#lang-d008) What a new definition of a term does to the items that use it; [LANG-R009](../areas/LANG.md#lang-r009) A new definition brings users back; [GROUP-001](../needs.md#group-001) The author; [MODEL-A001](../areas/MODEL.md#model-a001) Only the author uses spottor; [MODEL-D021](../areas/MODEL.md#model-d021) The risk of the MODEL and REVIEW areas before spottor has users

- **Option** `every`: Assumptions, questions, spikes, dimensions and groups each get a `terms` map, filled from their statement, question, aim, meaning or description on each write and review.
  - **Gains:** LANG-D008 holds as written; one rule covers every kind, so no reader has to ask which kinds are covered.
  - **Costs:** A field on five more kinds, with the converter and a test for each; on the first `check`, L013 warns on each such item until it is reviewed once (14 here); each new definition brings back more items.
  - **Shape** (summary):

    ```json
    groups/001.json: {"description": "The author of a spec, ...", "terms": {"author": "a87df090d4a3"}}
    ```

- **Option** `four`: Requirements, decisions, needs and non-goals record terms; the other five kinds do not, and LANG-D008 and LANG-R009 are reworded to name the four.
  - **Gains:** No format change, and fewer items come due at each new definition; in a typical spec the four kinds hold nearly all the text.
  - **Costs:** A new definition can change an assumption's claim or a group's members unseen, and the decisions resting on that assumption with it; a rule with exceptions; a decision taken for you is narrowed.
  - **Shape** (summary):

    ```text
    LANG-R009: WHEN a term gets a new definition, spottor SHALL make each requirement, decision, need and non-goal that uses it due for review.
    ```

- **Option** `notice`: No further field: `term define` and `term deprecate` list, in their output, the items of the five kinds whose text uses the term.
  - **Gains:** No format change; whoever changes the term sees what else to read again, at the moment it matters.
  - **Costs:** Nothing is recorded, so the list is gone once the output scrolls past; a hand edit of `dictionary.json`, or a merge that changes a definition, prints nothing; the items never show as due.
  - **Shape** (summary):

    ```text
    term `author` defined again; not recorded, read these again: GROUP-001, MODEL-A001
    ```


- **Answer:** open

### <a id="lang-q002"></a>LANG-Q002 Which texts of a spec the language check reads

> Which of the five fields that the check never reads should it read, and as which kind of text?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

LANG-R013 and LANG-R008 hold every text to the check for normative keywords and deprecated terms, but five texts are never read: a non-goal's guards, the reason of a later parent, a named event's `how_you_will_know`, the cost of the spec's criticality, and the spec's title.

**Overview.**

spottor reads each text at one of five strictnesses: a requirement's or a need's statement (everything); a ruling (every word, the length of each sentence); another statement, such as a non-goal's (a ruling's checks, and no modal or vague word); a definition (every word); and prose (only deprecated terms and normative keywords such as `MUST`).

The texts left out:
- a **guard**: a sentence of a non-goal naming what a builder would likely add unasked, which the non-goal blocks;
- the **reason** that each parent of a requirement after the first holds;
- `how_you_will_know` of a **named event**, an event fired by hand;
- the `cost` sentence of the spec's **criticality**;
- the spec's `title`.

A deprecated term or a `MUST` in any of them goes unreported.

**Suggested:** by-role. Each is read like the text it resembles, and this spec's own texts already pass that reading.

**Why you:** it sets how much of what you write the language binds, against narrowing two requirements.

**Detail.**

**Where it is.** `item_texts` and `setup_texts` in `src/lang/check.rs` list the texts read; none of the five is listed. Review notes, the reasons given for going ahead on weak grounds, and the notes of context reviews are not read either. They record what someone said, so every option leaves them as they are.

**In this spec.** The two guards, the criticality's cost and the title `spottor` pass even when read as rulings, and the spec has no later parent and no named event. So no option adds an error here.

**By role**, the reading each would get:

\| text \| read as \|
\|---\|---\|
\| guard \| statement, like its non-goal's \|
\| reason of a later parent \| ruling, like a decision's reason \|
\| criticality `cost` \| ruling \|
\| `how_you_will_know` \| prose \|
\| spec `title` \| prose, like every title \|

**Effort.** Reading them is a few lines in `item_texts` and `setup_texts` and a test per text. `reword` changes two statements and no code.

**Record.**

Found by the fidelity review of the build (finding 44, 2026-11-25, rated low). Listed in `least-confident.md` under spec rewordings, since reading the texts then reported errors in this spec's own text, and the other way is a rewording. No brief was written. Checked against the code at code/spottor 22e5f7f: the five texts are still not read, and this spec's texts in them no longer give an error at any strictness.

- **Refers to:** [LANG-R013](../areas/LANG.md#lang-r013) Normative words in prose; [LANG-R008](../areas/LANG.md#lang-r008) A deprecated term names its replacement; [MODEL-R016](../areas/MODEL.md#model-r016) A non-goal names its guards

- **Option** `by-role`: Read each like the text it resembles: a guard as a statement, a later parent's reason and the criticality's cost as rulings, `how_you_will_know` and the title as prose.
  - **Gains:** The sentences that steer a builder or explain a link get the word check a decision's reasons get; every text is read at least as prose.
  - **Costs:** Three strictnesses to choose and test; a spec whose guards use words outside its lists gets errors at its next check, and a write that adds one is refused.
  - **Shape** (summary):

    ```rust
    ("guards", TextKind::Statement, g)   ("parents", TextKind::Ruling, reason)   ("title", TextKind::Prose, title)
    ```

- **Option** `prose`: Read all five as prose: only deprecated terms and normative keywords are reported in them.
  - **Gains:** LANG-R013 and LANG-R008 hold as written, with one line of code per text and no error added to any spec.
  - **Costs:** A guard or a reason still takes any word at any length, though a reader takes it as part of the rule it explains.
  - **Shape** (summary):

    ```rust
    out.extend(n.guards.iter().map(|g| ("guards", TextKind::Prose, g.as_str())));
    ```

- **Option** `reword`: Leave the five unread, and reword LANG-R013 and LANG-R008 to name the texts they cover.
  - **Gains:** No code change, and the statements match what spottor does; free text such as a guard stays free.
  - **Costs:** A deprecated term or a `MUST` in a guard or a reason goes unreported; the texts covered are listed in two statements, which have to follow every further field.
  - **Shape** (summary):

    ```text
    LANG-R013: IF a title, a context, an option or a ruling holds a normative keyword, THEN spottor SHALL report a warning.
    ```


- **Answer:** open

### <a id="lang-q003"></a>LANG-Q003 How a term of another area made of several words is caught

> How does spottor check a term of several words that only another area defines?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

LANG-R010 reports an item that uses a term only another area defines. spottor looks this up word by word, so a term of several words whose words are each plain passes unseen, and where one is caught, the message names a single word, not the term.

**Overview.**

An area reads its own terms and the spec's, never another area's (LANG-D001). A term may be a phrase: the spec's dictionary holds 18, such as `code record` and `activity log`.

How the check finds another area's term: each word of each form of another area's terms is listed with the areas that define it, and a word is looked up there only when no dictionary and no vocabulary the text reads holds it. So:
- if `AUTO` defined `code record` and a `LANG` text wrote "code record", both words are plain, and nothing is reported;
- if `AUTO` defined `rung record`, L010 reports "`rung` is a term only area AUTO defines", naming the word, not the term;
- a term of one word that is also a plain word passes the same way.

**Suggested:** phrase. It matches F38: an area's words are read only within it, so another area meets them only qualified.

**Why you:** it decides whether plain words can be refused because another area gave them a meaning, a rule about words you set in F38.

**Detail.**

**In this spec.** No area defines a term: every area's dictionary is empty, so L010 never fires here, and neither option changes a result today.

**Where it is.** `Lexicon::new` in `src/lang/lexicon.rs` fills `elsewhere` one word at a time; `Scan::unknown` in `src/lang/text.rs` looks there only for a word that is otherwise unknown. The area's own phrases are matched first, longest first; another area's are not matched at all. The one test uses a term of one word.

**Effort.** `phrase`: another area's forms go into the tables of words and phrases as entries of their own, read before plain words, and the message names the term and its areas; a test with a term of two words. `reword`: a clearer message that names each term the word belongs to, and a reworded statement.

**Record.**

Found by the fidelity review of the build (finding 45, 2026-11-25, rated low). Listed in `least-confident.md` under spec rewordings, since fixing the lookup changes which words a spec may use across areas. No brief was written. Checked against the code at code/spottor 22e5f7f: unchanged. F38's asides of 2026-11-25 (session 2, batches 5 and 6) say an area names another area's word so that the two are told apart, and that qualifying is enforced on both sides.

- **Refers to:** [LANG-R010](../areas/LANG.md#lang-r010) Terms of another area; [LANG-D001](../areas/LANG.md#lang-d001) Which terms the texts of an area read

- **Option** `phrase`: Read another area's terms as whole forms, phrases first and before plain words; any use of one is L010, naming the term and its areas.
  - **Gains:** LANG-R010 holds as written, a reader never meets another area's term bare, and the message names what was used.
  - **Costs:** A plain word or phrase becomes an error in every other area once one area defines it, so a definition in one area can break statements in another, which then defines it too or says it otherwise.
  - **Shape** (summary):

    ```text
    error[L010]: `code record` is a term only area AUTO defines, and this text does not read it
    ```

- **Option** `reword`: Keep the lookup word by word, reword LANG-R010 to a word that only another area's terms hold and the text does not know, and name the terms in the message.
  - **Gains:** No change to which texts pass: a plain word stays usable everywhere, whatever another area defines; the message gets clearer.
  - **Costs:** Another area's term passes whenever its words are plain, so a reader can meet it bare, with the meaning that area gave it; the statement falls short of F38.
  - **Shape** (summary):

    ```text
    IF an item uses a word that only another area's terms hold, THEN spottor SHALL report an error.
    ```


- **Answer:** open

## Retired

- <a id="lang-d004"></a>LANG-D004 Which subjects a requirement may name: retired 2026-12-02 (superseded by [LANG-D010](../areas/LANG.md#lang-d010) Which subjects a requirement may name)
- <a id="lang-d005"></a>LANG-D005 The shape of a need's statement: retired 2026-12-02 (superseded by [LANG-D011](../areas/LANG.md#lang-d011) The shape of a need's statement)
