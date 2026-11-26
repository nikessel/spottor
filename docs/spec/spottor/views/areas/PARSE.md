# PARSE: Parsers

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How each type of content file is read: as bytes, by the built-in Rust parser, or by a custom parser.

- **Risk:** low
- **May depend on:** [ANCHOR](../areas/ANCHOR.md) Governed content, [MODEL](../areas/MODEL.md) Item model, [STORE](../areas/STORE.md) Storage
- **Autonomy:** default options:human_first, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area STORE handles this dimension for this area. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area STORE handles this dimension for this area. |
| [DIM-003](../needs.md#dim-003) Malformed files | applies |

## Requirements

### <a id="parse-r001"></a>PARSE-R001 A parser for each extension

> spottor SHALL read each content file with the parser that the configuration maps to its extension.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D001](../areas/PARSE.md#parse-d001) A parser for each file type
- **Terms:** `content file`, `parser`, `spottor`
- **Implemented in:** `src/parse/mod.rs::<ParserMap>::from_config` (autonomous), `src/parse/mod.rs::<ParserMap>::for_path` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_file_is_read_with_the_parser_its_extension_maps_to` (autonomous), test: `tests/parse.rs::a_changed_parser_program_parses_each_file_again` (autonomous)

### <a id="parse-r002"></a>PARSE-R002 Bytes by default

> spottor SHALL read each content file with no mapped parser as bytes.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D001](../areas/PARSE.md#parse-d001) A parser for each file type; [PARSE-D003](../areas/PARSE.md#parse-d003) No formatter run by the tool
- **Terms:** `content file`, `parser`, `spottor`
- **Implemented in:** `src/parse/mod.rs::<ParserMap>::for_path` (autonomous), `src/parse/mod.rs::<Session<'a>>::parts` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_file_with_no_parser_is_read_as_bytes` (autonomous)

### <a id="parse-r003"></a>PARSE-R003 A Rust symbol by its path

> spottor SHALL locate a named part of a Rust file by its path within the file.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D005](../areas/PARSE.md#parse-d005) syn reads Rust
- **Terms:** `spottor`
- **Implemented in:** `src/parse/rust.rs::parts` (autonomous), `src/parse/rust.rs::merge_same_paths` (autonomous), `src/anchor/resolve.rs::find_part` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_rust_symbol_is_found_by_its_path_within_the_file` (autonomous), test: `src/parse/rust.rs::tests::each_named_part_is_found_by_its_path` (autonomous), test: `src/parse/rust.rs::tests::definitions_of_one_path_under_each_cfg_are_one_part` (autonomous)

### <a id="parse-r004"></a>PARSE-R004 A formatter run is never drift

> IF a change to a Rust symbol only changes what rustfmt changes, THEN spottor SHALL report no drift.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [PARSE-D002](../areas/PARSE.md#parse-d002) Rust drift is in its tokens
- **Terms:** `drift`, `spottor`
- **Implemented in:** `src/parse/tokens.rs::normalize` (autonomous), `src/parse/tokens.rs::render` (autonomous), `src/parse/tokens.rs::fixed_text` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_formatter_run_is_never_drift` (autonomous), test: `src/parse/tokens.rs::tests::what_rustfmt_adds_does_not_count` (autonomous)

### <a id="parse-r005"></a>PARSE-R005 Comments never drift

> IF a change to a Rust symbol only changes its comments, THEN spottor SHALL report no drift.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [PARSE-D002](../areas/PARSE.md#parse-d002) Rust drift is in its tokens
- **Terms:** `drift`, `spottor`
- **Implemented in:** `src/parse/tokens.rs::lex` (autonomous), `src/parse/tokens.rs::fixed_text` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_comment_change_is_never_drift` (autonomous), test: `tests/parse.rs::a_lint_level_change_on_a_symbol_is_never_drift` (autonomous), test: `src/parse/tokens.rs::tests::layout_comments_and_docs_do_not_count` (autonomous), test: `src/parse/tokens.rs::tests::lint_levels_do_not_count_but_other_attributes_do` (autonomous), test: `src/parse/tokens.rs::tests::a_change_of_meaning_counts` (autonomous)

### <a id="parse-r006"></a>PARSE-R006 A file that does not parse

> IF a Rust file does not parse, THEN spottor SHALL report its anchors as unreadable.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-020](../needs.md#need-020) A check never passes on a misread file
- **Cites:** [PARSE-D005](../areas/PARSE.md#parse-d005) syn reads Rust
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/parse/rust.rs::parts` (autonomous), `src/anchor/checks.rs::check_anchor` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_rust_file_that_does_not_parse_makes_its_anchors_unreadable` (autonomous), test: `src/parse/rust.rs::tests::a_file_that_does_not_parse_is_an_error_with_its_line` (autonomous)

### <a id="parse-r007"></a>PARSE-R007 What counts as a test

> spottor SHALL count a function as a test only when an attribute whose last segment is test marks it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [PARSE-D004](../areas/PARSE.md#parse-d004) No logic for test files or features; [PARSE-D006](../areas/PARSE.md#parse-d006) What counts as a test and a lint
- **Terms:** `spottor`, `test`
- **Implemented in:** `src/parse/rust.rs::is_test` (autonomous), `src/anchor/checks.rs::enforcer_kind` (autonomous), `src/cli/commands/anchor.rs::check_enforcer` (autonomous)
- **Enforced in:** test: `tests/parse.rs::only_a_function_with_a_test_attribute_is_a_test` (autonomous), test: `src/parse/rust.rs::tests::a_test_is_a_function_whose_attribute_ends_in_test` (autonomous)

### <a id="parse-r008"></a>PARSE-R008 A lint enforcer is denied

> IF a lint enforcer names a lint that the manifest does not deny, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [PARSE-D006](../areas/PARSE.md#parse-d006) What counts as a test and a lint
- **Terms:** `enforcer`, `manifest`, `spottor`
- **Implemented in:** `src/parse/cargo.rs::lint_level` (autonomous), `src/parse/cargo.rs::<LintLevel>::denies` (autonomous), `src/anchor/checks.rs::enforcer_kind` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_lint_enforcer_the_manifest_does_not_deny_is_an_error` (autonomous), test: `src/parse/cargo.rs::tests::a_lint_level_is_read_from_lints_then_workspace_lints` (autonomous)

### <a id="parse-r009"></a>PARSE-R009 A custom parser runs once

> spottor SHALL start each custom parser at most once in each run.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [PARSE-D007](../areas/PARSE.md#parse-d007) How a custom parser runs
- **Terms:** `custom parser`, `spottor`
- **Implemented in:** `src/parse/custom.rs::parts` (autonomous), `src/parse/custom.rs::PARSERS` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_custom_parser_is_started_at_most_once_in_a_run` (autonomous)

### <a id="parse-r010"></a>PARSE-R010 A custom parser is allowed first

> IF the user has not allowed a custom parser, THEN spottor SHALL refuse to run it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D007](../areas/PARSE.md#parse-d007) How a custom parser runs
- **Terms:** `custom parser`, `spottor`
- **Implemented in:** `src/parse/trust.rs::is_allowed` (autonomous), `src/parse/trust.rs::allow` (autonomous), `src/parse/custom.rs::ensure_allowed` (autonomous), `src/cli/commands/allow_parser.rs::run` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_custom_parser_runs_only_once_the_user_allowed_it` (autonomous)

### <a id="parse-r011"></a>PARSE-R011 A failing parser is stopped

> IF a custom parser fails on several files in a row, THEN spottor SHALL stop it for the run.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [PARSE-D007](../areas/PARSE.md#parse-d007) How a custom parser runs
- **Terms:** `custom parser`, `spottor`
- **Implemented in:** `src/parse/custom.rs::parts` (autonomous), `src/parse/custom.rs::FAILURES_TO_STOP` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_custom_parser_that_fails_on_several_files_in_a_row_is_stopped` (autonomous)

### <a id="parse-r012"></a>PARSE-R012 The protocol of a custom parser

> spottor SHALL speak to a custom parser in lines of JSON over its standard streams.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** one-way
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D007](../areas/PARSE.md#parse-d007) How a custom parser runs
- **Terms:** `custom parser`, `spottor`
- **Implemented in:** `src/parse/custom.rs::start` (autonomous), `src/parse/custom.rs::ask` (autonomous), `src/parse/custom.rs::send` (autonomous), `src/parse/custom.rs::receive` (autonomous)
- **Enforced in:** test: `tests/parse.rs::a_custom_parser_is_spoken_to_in_lines_of_json` (autonomous)

## Decisions

### <a id="parse-d001"></a>PARSE-D001 A parser for each file type

> The configuration maps file extensions to parsers: bytes, a built-in parser, or a custom program, with Rust built in.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `parser`

**Overview.**

Ruled by nikessel on 2026-11-25. Extensions are the keys, by the agent. Draft SG-RUST-06.

- **Option** `map`: A map of file types to parsers.
- **Option** `rust-only`: Rust only.
- **Option** `tree-sitter`: Grammars loaded at run time.

- **Chosen:** `map`. Because: The product then reads any language, and reads Rust well.
- **Rejected:** `rust-only`. Because: A spec could then not govern code in other languages.
- **Rejected:** `tree-sitter`. Because: It needs a dependency written in another language.

### <a id="parse-d002"></a>PARSE-D002 Rust drift is in its tokens

> A Rust symbol has drift when its tokens change, and a change by rustfmt, to a comment or to a lint level is no drift.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `drift`, `lint level`

**Overview.**

Ruled by nikessel on 2026-11-25, with the spike of the parser protocol. Draft SG-RUST-03.

- **Option** `bytes`: Any change to the bytes.
- **Option** `tokens`: The tokens, without what rustfmt changes.

- **Chosen:** `tokens`. Because: Drift then means that the code does something else.
- **Rejected:** `bytes`. Because: A formatter run would then drift every anchor.

### <a id="parse-d003"></a>PARSE-D003 No formatter run by the tool

> The tool runs no formatter, and the guide recommends one before the tool reads a file as bytes.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 status at recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `tool`

**Overview.**

Ruled by nikessel on 2026-11-25. Draft SG-RUST-07.

- **Option** `filter`: A formatter as a filter.
- **Option** `none`: No formatter.

- **Chosen:** `none`. Because: A check then runs no tool of the user and writes no file.
- **Rejected:** `filter`. Because: It runs a process for each file that changed.

### <a id="parse-d004"></a>PARSE-D004 No logic for test files or features

> The tool has no logic of its own for which files hold tests or which features a test needs.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `test`, `tool`

**Overview.**

Ruled by nikessel on 2026-11-25. Draft SG-RUST-02.

- **Option** `none`: A parser says which parts are tests, and nothing more.
- **Option** `tree`: The module tree, as the old tool built it.

- **Chosen:** `none`. Because: Nothing else in the spec needs more.
- **Rejected:** `tree`. Because: It rebuilt the logic of the compiler.

### <a id="parse-d005"></a>PARSE-D005 syn reads Rust

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `parser`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-RUST-04.

- **Option** `syn`: syn, once for each file.
- **Option** `tree-sitter`: tree-sitter.

<details><summary>The choice, which no human has seen yet</summary>

> The built-in Rust parser reads each file with syn, once for each run, cached by content hash.

- **Chosen:** `syn`. Because: syn is pure Rust and reads the full language.
- **Rejected:** `tree-sitter`. Because: It needs a dependency written in another language.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="parse-d006"></a>PARSE-D006 What counts as a test and a lint

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `enforcer`, `manifest`, `test`

**Overview.**

Decided by the agent for nikessel on 2026-11-25, confidence high; draft SG-RUST-05.

- **Option** `attribute`: The attribute and the manifest.
- **Option** `doctests`: Doctests count too.

<details><summary>The choice, which no human has seen yet</summary>

> A test enforcer is a function with an attribute whose last segment is test, and a lint enforcer is a lint the manifest denies.

- **Chosen:** `attribute`. Because: Both can be read from the files alone.
- **Rejected:** `doctests`. Because: A doctest is an example, not a test of the requirement.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="parse-d007"></a>PARSE-D007 How a custom parser runs

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `custom parser`

**Overview.**

From the spike of the parser protocol. Decided by the agent for nikessel on 2026-11-25, confidence medium; draft SG-RUST-06.

- **Option** `daemon`: A daemon.
- **Option** `once`: Once for each run, allowed first, stopped on failures.

<details><summary>The choice, which no human has seen yet</summary>

> A custom parser runs once for each run, after the user allowed it, and is stopped after it fails on several files in a row.

- **Chosen:** `once`. Because: The spike showed that a process for each file costs five times as much.
- **Rejected:** `daemon`. Because: No parser yet shows the need.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>
