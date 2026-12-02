# PARSE: Parsers

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How each type of content file is read: as bytes, by the built-in Rust parser, or by a custom parser.

- **Risk:** low
- **May depend on:** [ANCHOR](../areas/ANCHOR.md) Governed content, [MODEL](../areas/MODEL.md) Item model, [STORE](../areas/STORE.md) Storage
- **Autonomy:** default autonomous, ceiling autonomous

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
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D012](../areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language; [PARSE-D013](../areas/PARSE.md#parse-d013) What picks the parser of a file
- **Terms:** `content file`, `parser`, `spottor`
- **Implemented in:** `src/parse/mod.rs::<ParserMap>::from_config` (before:autonomous), `src/parse/mod.rs::<ParserMap>::for_path` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_file_is_read_with_the_parser_its_extension_maps_to` (before:autonomous), test: `tests/parse.rs::a_changed_parser_program_parses_each_file_again` (before:autonomous)

**Summary.**

Each file type is read by the parser its users chose, so a spec can govern named parts in any language, with Rust read out of the box.

**Overview.**

The key is the extension after the last dot, as written: `rs` and `RS` are two keys, and a file with no extension, such as a `Makefile`, is read as bytes. `rs` reads with the built-in Rust parser unless the configuration maps it to something else. An entry that is not `"bytes"`, `{ builtin = "rust" }` or `{ custom = ... }` is an error in the configuration. The parse cache is keyed by the parser, and for a custom parser by its program files, so a changed parser reads each file again.

**Detail.**

```toml
[parsers]
rs  = { builtin = "rust" }                                              # the default
py  = { custom = ["tools/spottor-python", "--fast"], timeout_ms = 5000 }
txt = "bytes"                                                           # also the default
```

- **Refers to:** [PARSE-D012](../areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language; [PARSE-D013](../areas/PARSE.md#parse-d013) What picks the parser of a file

### <a id="parse-r002"></a>PARSE-R002 Bytes by default

> spottor SHALL read each content file with no mapped parser as bytes.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 unlinked at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D003](../areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes; [PARSE-D012](../areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language
- **Terms:** `content file`, `parser`, `spottor`
- **Implemented in:** `src/parse/mod.rs::<ParserMap>::for_path` (before:autonomous), `src/parse/mod.rs::<Session<'a>>::parts` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_file_with_no_parser_is_read_as_bytes` (before:autonomous)

**Summary.**

A file type nobody wrote a parser for can still be governed, so no content is out of reach (NEED-015).

**Overview.**

Every extension but `rs` is read as bytes unless the configuration maps it. Such a file can be anchored whole, by a range of lines or by a markdown heading, each hashed as git stores the file (ANCHOR-R026), so a change of layout drifts it. It has no named parts: a selector such as `notes.txt::intro` is refused, with a hint to map a parser in `[parsers]`.

spottor runs no formatter first (PARSE-D003); the method guide recommends that the user runs one (GUIDE-R009).

- **Refers to:** [PARSE-D003](../areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes; [NEED-015](../needs.md#need-015) Any content can be specified, not only code; [GUIDE-R009](../areas/GUIDE.md#guide-r009) The guide recommends a formatter for files read as bytes; [ANCHOR-R026](../areas/ANCHOR.md#anchor-r026) Content as git would store it

### <a id="parse-r003"></a>PARSE-R003 A Rust symbol by its path

> spottor SHALL locate a named part of a Rust file by its path within the file.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D005](../areas/PARSE.md#parse-d005) What reads Rust files
- **Terms:** `spottor`
- **Implemented in:** `src/parse/rust.rs::parts` (before:autonomous), `src/parse/rust.rs::merge_same_paths` (before:autonomous), `src/anchor/resolve.rs::find_part` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_rust_symbol_is_found_by_its_path_within_the_file` (before:autonomous), test: `src/parse/rust.rs::tests::each_named_part_is_found_by_its_path` (before:autonomous), test: `src/parse/rust.rs::tests::definitions_of_one_path_under_each_cfg_are_one_part` (before:autonomous)

**Summary.**

A named part keeps its selector through edits elsewhere in its file, which a range of lines does not, so Rust code is anchored by its path within the file.

**Overview.**

The path is within the file, not the crate (PARSE-D004). `Type::method` also finds a method in an impl block of `Type`, an inherent impl before a trait impl, and generic arguments may be left out. A path that two parts share is refused as ambiguous, never guessed. Definitions of one path under different `cfg`s are one part, from the first one's first line to the last one's last line, and a test only if each is.

**Detail.**

```text
src/store/lock.rs::Lock                    a struct
src/store/lock.rs::Lock::path              a field
src/store/lock.rs::<Lock>::acquire         a method of the inherent impl
src/store/lock.rs::<Lock as Drop>::drop    a method of a trait impl
src/store/lock.rs::stale::is_stale         a function in an inline module
src/store/lock.rs::Kind::Shared            an enum variant
```

- **Refers to:** [PARSE-D004](../areas/PARSE.md#parse-d004) How spottor tells test code from product code; [PARSE-D005](../areas/PARSE.md#parse-d005) What reads Rust files

### <a id="parse-r004"></a>PARSE-R004 A formatter run is never drift

> IF a change to a Rust symbol only changes what rustfmt changes, THEN spottor SHALL report no drift.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [PARSE-D002](../areas/PARSE.md#parse-d002) What change to a Rust part counts as drift
- **Terms:** `drift`, `spottor`
- **Implemented in:** `src/parse/tokens.rs::normalize` (before:autonomous), `src/parse/tokens.rs::render` (before:autonomous), `src/parse/tokens.rs::fixed_text` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_formatter_run_is_never_drift` (before:autonomous), test: `src/parse/tokens.rs::tests::what_rustfmt_adds_does_not_count` (before:autonomous)

**Summary.**

A `cargo fmt` run changes no behaviour, so it should bring no anchor back for review; otherwise reviews of drift become routine and are waved through.

**Overview.**

A part is hashed over its tokens in a **fixed form**, which undoes what rustfmt adds or removes: trailing commas, the commas between match arms, braces round a single expression after `=>` or `\|`, the `;` after a final `return`, `break` or `continue`, the order of `use` and `mod x;` runs, and braces round a single import. The form has a version, `rust-1`, which keys the parse cache.

Some default rewrites of rustfmt are not undone, such as merged derives and nested parentheses, so the statement promises more than the code holds; an open question.

**Detail.**

```rust
// one hash
fn f() -> u8 { loop { return 1 } }
fn f() -> u8 {
    loop {
        return 1;
    }
}
```

- **Refers to:** [PARSE-D002](../areas/PARSE.md#parse-d002) What change to a Rust part counts as drift

### <a id="parse-r005"></a>PARSE-R005 Comments never drift

> IF a change to a Rust symbol only changes its comments, THEN spottor SHALL report no drift.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step
- **Cites:** [PARSE-D002](../areas/PARSE.md#parse-d002) What change to a Rust part counts as drift
- **Terms:** `drift`, `spottor`
- **Implemented in:** `src/parse/tokens.rs::lex` (before:autonomous), `src/parse/tokens.rs::fixed_text` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_comment_change_is_never_drift` (before:autonomous), test: `tests/parse.rs::a_lint_level_change_on_a_symbol_is_never_drift` (before:autonomous), test: `src/parse/tokens.rs::tests::layout_comments_and_docs_do_not_count` (before:autonomous), test: `src/parse/tokens.rs::tests::lint_levels_do_not_count_but_other_attributes_do` (before:autonomous), test: `src/parse/tokens.rs::tests::a_change_of_meaning_counts` (before:autonomous)

**Summary.**

Comments explain code without changing what it does, so rewording one brings no anchor back for review.

**Overview.**

Comments are not tokens, so they never enter the fixed form. Doc comments are left out too, and so are lint attributes (`#[allow]`, `#[warn]`, `#[deny]`, `#[forbid]`, `#[expect]`) and `#[rustfmt::..]` and `#[clippy::..]` attributes. The statement names comments alone; the anchored tests cover lint attributes as well. Every other attribute, such as `#[cfg(test)]`, counts.

- **Refers to:** [PARSE-D002](../areas/PARSE.md#parse-d002) What change to a Rust part counts as drift

### <a id="parse-r006"></a>PARSE-R006 A file that does not parse

> IF a Rust file does not parse, THEN spottor SHALL report its anchors as unreadable.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-020](../needs.md#need-020) A check never passes on a misread file
- **Cites:** [PARSE-D005](../areas/PARSE.md#parse-d005) What reads Rust files
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/parse/rust.rs::parts` (before:autonomous), `src/anchor/checks.rs::check_anchor` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_rust_file_that_does_not_parse_makes_its_anchors_unreadable` (before:autonomous), test: `src/parse/rust.rs::tests::a_file_that_does_not_parse_is_an_error_with_its_line` (before:autonomous)

**Summary.**

A Rust file that does not parse has no parts to compare, so its anchors are reported, never taken as unchanged or as drifted (NEED-020).

**Overview.**

`check` reports P001 `unreadable-anchor` for each anchor into the file, with the line where syn stopped. The whole file is unreadable, not only the broken part, since syn reads a file whole (PARSE-D005). A file that is not UTF-8 is reported the same way, and so is a file whose custom parser failed on it or was stopped (PARSE-R011).

- **Refers to:** [PARSE-D005](../areas/PARSE.md#parse-d005) What reads Rust files; [PARSE-R011](../areas/PARSE.md#parse-r011) A failing parser is stopped; [NEED-020](../needs.md#need-020) A check never passes on a misread file

### <a id="parse-r007"></a>PARSE-R007 What counts as a test

> spottor SHALL count a function as a test only when an attribute whose last segment is test marks it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 unlinked at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [PARSE-D004](../areas/PARSE.md#parse-d004) How spottor tells test code from product code; [PARSE-D008](../areas/PARSE.md#parse-d008) What a Rust part must be to count as a test enforcer
- **Terms:** `spottor`, `test`
- **Implemented in:** `src/parse/rust.rs::is_test` (before:autonomous), `src/anchor/checks.rs::enforcer_kind` (before:autonomous), `src/cli/commands/anchor.rs::check_enforcer` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::only_a_function_with_a_test_attribute_is_a_test` (before:autonomous), test: `src/parse/rust.rs::tests::a_test_is_a_function_whose_attribute_ends_in_test` (before:autonomous)

**Summary.**

"Enforced by a test" is what a reader trusts, so a named part counts as a test only when the code itself marks it as one (NEED-007).

**Overview.**

The rule holds for a test enforcer that names a part: it has to be a function whose attribute ends in `test` (`#[test]`, `#[tokio::test]`). `anchor` refuses any other part, and `check` reports P002 `not-a-test` once the attribute goes. A whole file, a directory or a range of lines is taken as it is, unchecked. A part from a custom parser is always refused, whatever its `test` flag says; what a test is outside Rust is an open question.

- **Refers to:** [PARSE-D008](../areas/PARSE.md#parse-d008) What a Rust part must be to count as a test enforcer; [PARSE-R012](../areas/PARSE.md#parse-r012) The protocol of a custom parser; [NEED-007](../needs.md#need-007) A reader can tell built from planned

### <a id="parse-r008"></a>PARSE-R008 A lint enforcer is denied

> IF a lint enforcer names a lint that the manifest does not deny, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 unlinked at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [PARSE-D009](../areas/PARSE.md#parse-d009) Where a lint must be denied to count as an enforcer
- **Terms:** `enforcer`, `manifest`, `spottor`
- **Implemented in:** `src/parse/cargo.rs::lint_level` (before:autonomous), `src/parse/cargo.rs::<LintLevel>::denies` (before:autonomous), `src/anchor/checks.rs::enforcer_kind` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_lint_enforcer_the_manifest_does_not_deny_is_an_error` (before:autonomous), test: `src/parse/cargo.rs::tests::a_lint_level_is_read_from_lints_then_workspace_lints` (before:autonomous)

**Summary.**

A lint that only warns lets the build pass, so it enforces nothing; a lint enforcer has to fail the build when broken.

**Overview.**

spottor reads the level from the root manifest's `[lints]`, then `[workspace.lints]`, as a string or a table with `level`. `deny` and `forbid` pass; `allow`, `warn` or no entry is P003 `lint-not-denied` in `check`, and `anchor` refuses the enforcer. A level set in the source (`#![deny(..)]`) or only through a group such as `clippy::pedantic` is not read, so such a lint cannot be an enforcer.

- **Refers to:** [PARSE-D009](../areas/PARSE.md#parse-d009) Where a lint must be denied to count as an enforcer

### <a id="parse-r009"></a>PARSE-R009 A custom parser runs once

> spottor SHALL start each custom parser at most once in each run.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 unlinked at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives
- **Terms:** `custom parser`, `spottor`
- **Implemented in:** `src/parse/custom.rs::parts` (before:autonomous), `src/parse/custom.rs::PARSERS` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_custom_parser_is_started_at_most_once_in_a_run` (before:autonomous)

**Summary.**

Starting a process for each file cost about five times as much in the spike, so a custom parser is started once and kept open for the run (NEED-025).

**Overview.**

A run is one process of spottor. Each parser, by repository and command, starts on the first file it is asked for and serves every later one; one that failed to start, or was stopped, is not started again in that run. Answers are cached in `.git/spottor/cache/parse/` by the file's blob id and the parser's program files, so a warm run starts no parser unless one of its files changed.

- **Refers to:** [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives; [NEED-025](../needs.md#need-025) It is fast enough to run on every edit

### <a id="parse-r010"></a>PARSE-R010 A custom parser is allowed first

> IF the user has not allowed a custom parser, THEN spottor SHALL refuse to run it.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 unlinked at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D011](../areas/PARSE.md#parse-d011) Whether the user must allow a custom parser before it runs
- **Terms:** `custom parser`, `spottor`
- **Implemented in:** `src/parse/trust.rs::is_allowed` (before:autonomous), `src/parse/trust.rs::allow` (before:autonomous), `src/parse/custom.rs::ensure_allowed` (before:autonomous), `src/cli/commands/allow_parser.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_custom_parser_runs_only_once_the_user_allowed_it` (before:autonomous)

**Summary.**

Checking a cloned repository must never run its code unasked, so a custom parser runs only once the user has allowed it.

**Overview.**

`spottor allow-parser EXT` records the repository root, the extension, the command and a hash of each program file the command names, in `$XDG_CONFIG_HOME/spottor/allowed-parsers.json`, outside every repository; `--revoke` withdraws it. A changed command or program has to be allowed again. An anchor into a file whose parser is not allowed is P004 `parser-not-allowed`. The allowance is per root, so it does not cover the copy of the base commit that `check --base` reads.

- **Refers to:** [PARSE-D011](../areas/PARSE.md#parse-d011) Whether the user must allow a custom parser before it runs

### <a id="parse-r011"></a>PARSE-R011 A failing parser is stopped

> IF a custom parser fails on several files in a row, THEN spottor SHALL stop it for the run.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 unlinked at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives
- **Terms:** `custom parser`, `spottor`
- **Implemented in:** `src/parse/custom.rs::parts` (before:autonomous), `src/parse/custom.rs::FAILURES_TO_STOP` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_custom_parser_that_fails_on_several_files_in_a_row_is_stopped` (before:autonomous)

**Summary.**

A parser that fails or hangs on every file would cost a timeout per file, hours on a large repository, so spottor stops it after a few failures (NEED-025).

**Overview.**

Three failures in a row stop a parser for the rest of the run: an error answer, a malformed answer, no answer within its timeout (10 s by default, `timeout_ms` in `[parsers]`), or an exit. A success resets the count. A parser that fails to start, or answers the hello with another protocol version, is stopped at once. Its remaining files are reported unreadable, and when it exits, the end of what it wrote on standard error is shown.

- **Refers to:** [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives; [NEED-025](../needs.md#need-025) It is fast enough to run on every edit

### <a id="parse-r012"></a>PARSE-R012 The protocol of a custom parser

> spottor SHALL speak to a custom parser in lines of JSON over its standard streams.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** one-way
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code
- **Cites:** [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives
- **Terms:** `custom parser`, `spottor`
- **Implemented in:** `src/parse/custom.rs::start` (before:autonomous), `src/parse/custom.rs::ask` (before:autonomous), `src/parse/custom.rs::send` (before:autonomous), `src/parse/custom.rs::receive` (before:autonomous)
- **Enforced in:** test: `tests/parse.rs::a_custom_parser_is_spoken_to_in_lines_of_json` (before:autonomous)

**Summary.**

Lines of JSON over standard streams let a parser be written in any language with no library from spottor; the format is a public promise to every parser author.

**Overview.**

Version 1 opens with a handshake, then sends one `read` request per file, each with an id. An answer gives the parts (path, first and last line, a `test` flag, tokens) or an error. A part's hash is the blob id of its tokens, one per line, so the parser decides what counts for drift. An answer with another id, late from a request that timed out, is skipped. A file that is not UTF-8 is never sent.

**Detail.**

```text
-> {"hello":{"protocol":1}}
<- {"hello":{"protocol":1}}
-> {"read":{"id":1,"path":"tools/a.py","text":"def main():\n    pass\n"}}
<- {"id":1,"parts":[{"path":["main"],"first_line":1,"last_line":2,"test":false,"tokens":["def","main","(",")",":","pass"]}]}
<- {"id":2,"error":"line 3: unexpected indent"}
```

The spike's protocol also had a `lints` request; version 1 leaves it out, so a language read by a custom parser has no lint enforcers. The `test` flag is read but accepts no test enforcer yet (PARSE-R007).

- **Refers to:** [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives; [PARSE-R007](../areas/PARSE.md#parse-r007) What counts as a test

## Decisions

### <a id="parse-d002"></a>PARSE-D002 What change to a Rust part counts as drift

> A Rust symbol has drift when its tokens change, and a change by rustfmt, to a comment or to a lint level is no drift.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `drift`, `lint level`

**Summary.**

When a change to an anchored Rust part, such as a function, counts as **drift**: a change since its last review, which brings the anchor back for someone to look at. Too wide, and every formatter run brings reviews nobody needs; too narrow, and a change in behaviour passes unseen.

**Overview.**

An **anchor** ties a requirement to content and records a hash of that content when someone reviews it. F28 ruled that spottor hashes with git's algorithms: a directory by its tree, a file by its blob, and a part of a file as a blob of the part's content. A drifted anchor stays drifted until someone records the new hash (`spottor anchor ID --review`).

The question is what the content of a Rust part is: its bytes as written, or its **tokens** (the words and symbols the compiler reads) in one fixed layout, with some of them left out.

It touches:
- whether the spec and the code stay in step without noise (NEED-012);
- files of other types, which drift on their bytes unless a parser reads them (PARSE-D003), and the tokens a custom parser sends (PARSE-D010);
- rustfmt, Rust's standard formatter, which many projects run on every save.

**Detail.**

**Scenario.** `Lock::acquire` is anchored. In one week:
1. `cargo fmt` breaks a long match arm onto several lines, wraps it in braces and adds a trailing comma;
2. someone rewords a `//` comment, and the doc comment above the function;
3. someone adds `#[allow(clippy::too_many_lines)]`;
4. someone changes `tries - 1` to `tries`.

Hashed as bytes, all four drift. Hashed as tokens without comments, doc comments and lint attributes, the second and third do not; the first does not only if what rustfmt adds is left out too.

**What rustfmt adds.** rustfmt adds and removes tokens, not only spaces, when it breaks a line: a trailing comma, a `;` after a final `return`, braces round a match arm. A hash of tokens alone still drifts on a plain `cargo fmt` run. Leaving rustfmt's changes out means spottor imitates each rewrite rustfmt makes, and keeps up with new ones.

**Doc comments.** A doc comment often says what a function promises its callers, close to what a requirement says. A changed promise over unchanged code is a reason to look; a fixed typo is not.

**Attributes.** `#[allow]`, `#[deny]` and the like change what the compiler reports, not how the code behaves. Other attributes, such as `#[cfg(test)]`, change what is compiled, and count under every option.

**Comparable tools.** toulmin 0.6.0 hashed a symbol's tokens, leaving out whitespace, comments, doc comments and lint attributes. Git compares bytes, and ignores layout only when asked (`git diff -w`).

**Record.**

F28 (nikessel, 2026-11-23, refined 2026-11-24) ruled that anchors use git's hashes, and that a part of a file is hashed with git's blob algorithm over its content. Read literally, a `rustfmt` run, a reworded comment or a moved blank line then makes every anchor in a file drift.

The spec the agent drafted on 2026-11-25 (EV-006) put the question as draft SG-RUST-03, with three options: any change to the bytes; a change to the tokens, as 0.6.0 did; or the tokens with doc comments counting. On the same day the spike of the parser protocol (draft SG-RUST-06) found that 0.6.0's walk over tokens drifts on a plain `cargo fmt` run, because rustfmt adds tokens when it breaks a line.

- **Refers to:** [NEED-012](../needs.md#need-012) The spec and the content it governs stay in step; [PARSE-D003](../areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes; [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "0.6.0's token walk drifts on a plain `cargo fmt` run, since rustfmt adds tokens when it breaks a line (trailing commas, `;`, braces round a match arm)."

**Question.** What change to an anchored Rust part counts as drift?

- **Option** `bytes`: Any change to the part's bytes, as F28 reads literally.
  - **Gains:** The simplest rule: the hash is git's blob of the bytes as written, nothing is imitated, and no change at all goes unseen.
  - **Costs:** A formatter run, a reworded comment or a moved blank line drifts every anchor in the file, so reviews of drift become routine and are waved through.
  - **Shape** (summary):

    ```text
    hash = blob_id(bytes of src/store/lock.rs, lines 13-25)
    ```

- **Option** `docs`: Tokens as in the option before, except that a change to a doc comment drifts.
  - **Gains:** A doc comment often states what the code promises, which is what a requirement is about, so a changed promise comes back for review.
  - **Costs:** Every typo fixed in documentation drifts, and a doc comment on a type drifts every anchor that covers the type.
  - **Shape** (summary):

    ```rust
    /// Returns the lock, or an error after `tries` attempts.   // counts for drift
    ```

- **Option** `tokens`: A change to the part's tokens, leaving out comments, doc comments, lint attributes and what rustfmt adds or removes.
  - **Gains:** Drift means the code behaves differently; formatter runs and comment edits stay quiet; the fixed text is still hashed as a git blob, so F28 holds.
  - **Costs:** spottor imitates each rewrite rustfmt makes, and one it misses drifts; a reworded doc comment that changes a promise passes unseen.
  - **Shape** (summary):

    ```text
    hash = blob_id(fixed_text(tokens - comments - docs - lint attributes - rustfmt's additions))
    ```

  - **Shape** (detail):

    ```rust
    // these two give one hash
    match x { Some(v) => { v } None => 0, }
    match x {
        Some(v) => v,   // rustfmt's layout
        None => 0,
    }
    ```


- **Chosen:** `tokens`. Because: Drift then means that the code does something else. The agent put this option first, since 0.6.0 hashed tokens too.
- **Rejected:** `bytes`. Because: A formatter run would then drift every anchor.
- **Rejected:** `docs`. Because: A comment above a function states what it should do, not what it does; drift is kept to a change in what the code does.

### <a id="parse-d003"></a>PARSE-D003 Whether spottor runs a formatter before it hashes

> The tool runs no formatter, and the guide recommends one before the tool reads a file as bytes.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `tool`

**Summary.**

A file that no parser reads is hashed as its bytes, so a change of layout alone makes its anchors drift. A formatter run before hashing would hide that in any language; the question is whether spottor runs one itself, and how, or leaves it to the user.

**Overview.**

A file type with no parser is read as **bytes**: its anchors (the whole file, a range of lines, a heading) are hashed as written (PARSE-D012). That does no harm where a **deterministic formatter**, one that always writes the same text for the same code (black, prettier, gofmt), runs before spottor, since two layouts of the same code end as the same bytes.

It touches:
- what a check may write: `check` is read-only, and fixes are written only under `check --fix` (F21, F31);
- whether a check runs a program that the repository names, the same question of safety as for a custom parser (PARSE-D011);
- the speed of a check on every edit (NEED-025).

**Detail.**

**Scenario.** Python files are read as bytes. A requirement is anchored to `tools/move.py:10-30`. The author's editor reflows one long line in that range. The anchor drifts, and someone reviews a change that changed nothing.

**Ways spottor could run it.**
- *As a filter:* the configuration names a formatter that reads a file on standard input and writes it formatted to standard output (`black -`, `rustfmt --emit stdout`, `prettier --stdin-filepath`). spottor hashes what comes out; the file on disk is never touched. black takes about 0.1 s to start.
- *In place:* spottor formats the anchored files and writes them before it checks, as a pre-commit hook does.
- *Over the repository:* one command, such as `cargo fmt`, before each check.

**Hard cases.**
- A new release of a formatter that lays code out differently moves every hash it touches, with no change by anyone.
- A file open in an editor is rewritten under it.
- CI and every author need the same formatter at the same version for the hashes to agree.

**Comparable tools.** pre-commit runs formatters that rewrite files in place before a commit. CI jobs commonly run a formatter in check mode (`cargo fmt --check`) and fail on a difference.

**Record.**

The question came from the ruling on parsers per file type (draft SG-RUST-06, 2026-11-25): a file type without a parser is hashed as bytes, which does no harm where a deterministic formatter runs first. nikessel then raised that spottor could run that formatter itself, on the files it checks or on the whole repository. The agent put it the same day as draft SG-RUST-07, with four options: a filter for each file type, a run in place before a check, one command over the repository, or none, with the guide telling the user to run the formatter first, in a hook or in CI.

Built in full on 2026-11-27, when nikessel asked for each ruling to be built (batch 1). spottor ran no formatter already; the guide did not yet recommend one. The method guide now has a section on files read as bytes, anchored by GUIDE-R009.

- **Refers to:** [PARSE-D012](../areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language; [PARSE-D011](../areas/PARSE.md#parse-d011) Whether the user must allow a custom parser before it runs; [NEED-025](../needs.md#need-025) It is fast enough to run on every edit

**Question.** Does spottor run a formatter before it hashes a file, and how?

- **Option** `filter`: A formatter for each file type, run as a filter: spottor pipes each anchored file through it and hashes the output.
  - **Gains:** The result of a formatter run without writing anything; any language whose formatter reads standard input; only anchored files, cached by content.
  - **Costs:** A process for each file that changed; the formatter has to be installed, at one version, wherever the spec is checked; a new version moves hashes.
  - **Shape** (summary):

    ```toml
    py = { format = ["black", "-q", "-"] }   # a fourth kind beside the parsers
    ```

- **Option** `in-place`: spottor runs the formatter on the anchored files and writes them back, before each check.
  - **Gains:** The files on disk match their hashes, and authors see the formatted code without running anything.
  - **Costs:** A check writes the user's files, even under an open editor, so it is no longer safe to run in a hook or in CI.
  - **Shape** (summary):

    ```text
    spottor check   # runs black on each anchored .py file and writes it, then hashes
    ```

- **Option** `none`: spottor runs no formatter; the guide tells the user to run one first, in a hook or in CI, or to use a parser.
  - **Gains:** A check runs no program of the user and writes nothing; no formatter version to keep in step across machines.
  - **Costs:** Where the user runs no formatter, layout changes drift files read as bytes; the result rests on a habit spottor cannot check.
  - **Shape** (summary):

    ```text
    .git/hooks/pre-commit:   black -q . && spottor check
    ```

- **Option** `repo`: One configured command over the whole repository, such as `cargo fmt`, before each check.
  - **Gains:** The simplest to configure: one line naming the formatter the project already uses.
  - **Costs:** The slowest of the four; it writes files the user may not want changed, anchored or not.
  - **Shape** (summary):

    ```toml
    [check]
    before = ["cargo", "fmt"]
    ```


- **Chosen:** `none`. Because: A check then runs no tool of the user and writes no file. The agent put the filter first.
- **Rejected:** `filter`. Because: It runs a process of the user for each file that changed, and a new version of the formatter moves hashes. The agent put this option first.
- **Rejected:** `in-place`. Because: A check would then write the files of the user, which a check never does.
- **Rejected:** `repo`. Because: It is the most slow, and it writes files that the user may not want changed.

### <a id="parse-d004"></a>PARSE-D004 How spottor tells test code from product code

> The tool has no logic of its own for which files hold tests or which features a test needs.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `test`, `tool`

**Summary.**

Whether spottor works out which Rust files and items are test code, and which cargo features a test needs. toulmin 0.6.0 did, by rebuilding part of the compiler's logic, and the plan for spottor named that the strained part of reading Rust.

**Overview.**

A **feature** is a named switch of a Rust crate that turns code on or off (`#[cfg(feature = "watch")]`). **Test code** is compiled only for `cargo test`: files under `tests/`, and items under `#[cfg(test)]`, including whole modules declared elsewhere as `#[cfg(test)] mod tests;`.

To know this for any layout, 0.6.0 built each crate's module tree: it followed `mod` declarations from the crate root, with `#[path]` and the `cfg` on each declaration. It used the answer to count lines of product code for density budgets, and to run tests.

An anchor names a part within its file (`src/store/lock.rs::Lock::acquire`) under every option; that is not in question.

It touches what a test enforcer is (PARSE-D008), and the scope of spottor, which runs no tests and no build (F33).

**Detail.**

**Scenario.** `src/store/mod.rs` declares `#[cfg(test)] mod tests;`, and `src/store/tests.rs` holds the tests, with no attribute of its own.
- Built from the module tree, `tests.rs` is test code.
- Read file by file, it looks like product code unless it starts with `#![cfg(test)]`; `check` could say so and name the line to add.
- Asked of the compiler, it is test code, after a build.
- With no notion of test code, the question does not arise: a test enforcer that names `tests::grows` is judged by its own attributes (PARSE-D008).

**What would use the answer.**
- Counting lines of product code, for budgets of how much code a requirement may govern.
- Running the tests that enforce a requirement.
- Saying which feature a test needs, so that a test that runs only under `--features watch` is not taken for one that always runs.

**Hard cases.** `#[path = "..."]` moves a module's file; a `cfg` on a `mod` declaration; build scripts that generate modules; workspaces of many crates. The module tree has to follow each, and a Rust release may add another.

**Record.**

The plan for spottor named the module and `cfg` logic of 0.6.0 as the strained part of its Rust profile. The spec the agent drafted on 2026-11-25 (EV-006) put the question as draft SG-RUST-02, with three options: from each file alone; from the crate's module tree, as 0.6.0; or by asking the compiler which files a test build reads. The draft noted that the answer fixes what an author writes in Rust files for spottor to read them.

- **Refers to:** [PARSE-D008](../areas/PARSE.md#parse-d008) What a Rust part must be to count as a test enforcer; [NEED-007](../needs.md#need-007) A reader can tell built from planned; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** How does spottor tell test code from product code, and which features a test needs?

- **Option** `compiler`: Ask the compiler: compare the files cargo reads for a test build with those it reads for a normal one.
  - **Gains:** Exact for any layout, with no rules of spottor's own to keep in step with Rust.
  - **Costs:** Each answer needs a build, far slower than a check of the spec; it runs the project's build scripts; Rust only.
  - **Shape** (summary):

    ```text
    files(cargo test --no-run) - files(cargo build) = test code
    ```

- **Option** `file`: From each file alone: a file under `tests/`, `benches/` or `examples/`, one that starts with `#![cfg(test)]`, or an item under `#[cfg(test)]`.
  - **Gains:** Simple and fast; features come from attributes in the same file; the one case it misses is reported with the line to add.
  - **Costs:** A test module declared in another file counts as product code until its file says otherwise, so authors add a line for spottor; still logic for Rust alone.
  - **Shape** (summary):

    ```rust
    #![cfg(test)]   // first line of src/store/tests.rs, added for spottor
    ```

- **Option** `none`: No notion of test code: a parser marks which parts are tests, and spottor reads nothing more.
  - **Gains:** No compiler logic to rebuild or keep in step with Rust; the same in every language; nothing for authors to add.
  - **Costs:** spottor cannot count product code, run tests or name the feature a test needs; a capability 0.6.0 had is gone, and adding it later means choosing again.
  - **Shape** (summary):

    ```rust
    #[test] fn grows() { .. }   // a test, wherever its file sits
    ```

- **Option** `tree`: Each crate's module tree, followed from its root with `#[path]` and `cfg`, as 0.6.0 did.
  - **Gains:** Exact for any layout, including a test module declared in another file; features come with it.
  - **Costs:** It rebuilds part of the compiler's logic, which has to follow each change to Rust; Rust only; it strained 0.6.0.
  - **Shape** (summary):

    ```text
    src/lib.rs -> mod store; -> src/store/mod.rs -> #[cfg(test)] mod tests; -> src/store/tests.rs: test
    ```


- **Chosen:** `none`. Because: Nothing else in the spec needs more: spottor counts no lines of code for a limit and runs no tests.
- **Rejected:** `compiler`. Because: Each answer needs a build, which is much more slow than a check of the spec.
- **Rejected:** `file`. Because: It keeps rules for Rust alone, for uses that nothing in the spec has. The agent put this option first.
- **Rejected:** `tree`. Because: It rebuilt the logic of the compiler, for Rust alone.

### <a id="parse-d005"></a>PARSE-D005 What reads Rust files

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `parser`

**Summary.**

The built-in Rust parser needs a library that turns a file into its items, so that spottor can find a named part and the tokens its hash covers. The choice sets how much of Rust is understood, what a file with a syntax error gives, and what spottor depends on.

**Overview.**

Two libraries were weighed:
- **syn**, a Rust crate that parses the whole Rust language into a typed tree; procedural macros use it, and toulmin 0.6.0 read Rust with it;
- **tree-sitter**, a library written in C that builds a looser syntax tree and keeps going past syntax errors; editors use it for many languages.

Under both, a file is parsed once per run and the result is cached by the file's content hash, so an unchanged file is not parsed again (NEED-025, NEED-026).

It touches the paths that name a part (PARSE-R003), what a file that does not parse gives (PARSE-R006, NEED-020), the budget of dependencies (VIEW-D006), and whether one mechanism could read other languages too (PARSE-D012).

**Detail.**

**Scenario.** An agent is halfway through an edit to `src/store/lock.rs`, and a brace is missing. With syn, the whole file fails to parse, and every anchor in it is reported unreadable until the brace is back: an error, never a pass and never a false drift. With tree-sitter, the parts outside the broken one are still found and hashed.

**The tree.** syn gives typed items: functions, impl blocks with their trait and type, trait items, attributes, and the span of each. Paths such as `<Lock as Drop>::drop`, and the attributes that mark a test, come straight from it. tree-sitter gives a concrete tree of typed nodes, read through queries; the same paths are built from node kinds and their text.

**Tokens.** syn sits on proc-macro2, which splits a span into tokens: the input of the fixed layout that drift is measured on (PARSE-D002).

**Speed.** In the spike of the parser protocol (2026-11-25), a Rust reader on syn read 0.6.0's 169 source files (2 MB) in about 0.22 s, about 1.3 ms per file.

**Upkeep.** syn follows new Rust syntax with new releases; a tree-sitter grammar follows on its own schedule.

**Record.**

The spec the agent drafted on 2026-11-25 (EV-006) listed it as draft SG-RUST-04, triaged for review: a proposal for nikessel to strike or amend, with syn and tree-sitter as the two options. No session put it to nikessel as a question.

- **Refers to:** [PARSE-D012](../areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language; [PARSE-D002](../areas/PARSE.md#parse-d002) What change to a Rust part counts as drift; [VIEW-D006](../areas/VIEW.md#view-d006) Which crates spottor may depend on; [NEED-020](../needs.md#need-020) A check never passes on a misread file; [NEED-025](../needs.md#need-025) It is fast enough to run on every edit; [NEED-026](../needs.md#need-026) It stays fast on a very large repository

**Question.** What does spottor use to read a Rust file?

- **Option** `syn`: syn, the Rust crate that parses the full language, run once per file and cached by content hash.
  - **Gains:** A typed tree of all of Rust, from which paths and test attributes come directly; pure Rust; the parser 0.6.0 used, so its naming carries over.
  - **Costs:** A file with one syntax error gives no parts at all until it is fixed; a large crate to compile; it reads Rust and nothing else.
  - **Shape** (summary):

    ```toml
    syn = { version = "2", default-features = false, features = ["full", "parsing", "printing"] }
    ```

- **Option** `tree-sitter`: tree-sitter with its grammar for Rust, run once per file and cached by content hash.
  - **Gains:** It keeps going past syntax errors, so a half-edited file still gives its other parts; one library could read other languages too.
  - **Costs:** A dependency written in C; a looser tree, in which items are found by queries; the grammar may lag new syntax.
  - **Shape** (summary):

    ```text
    (function_item name: (identifier) @name)   ; a query that finds functions
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The built-in Rust parser reads each file with syn, once for each run, cached by content hash.

- **Chosen:** `syn`. Because: syn is pure Rust and reads the full language. The agent put it first.
- **Rejected:** `tree-sitter`. Because: It needs a dependency written in another language, and its tree says less of the code.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="parse-d008"></a>PARSE-D008 What a Rust part must be to count as a test enforcer

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `enforcer`, `test`

**Summary.**

When an anchored Rust function counts as a test. A reader takes "enforced by a test" as a reason to believe a requirement holds, so too loose a rule lets a helper with no assertions pass as a test, and too strict a rule leaves real tests out.

**Overview.**

An **enforcer** is what keeps a requirement true, in one of four classes: construction (the types), analysis (a lint), test, and inspection (a person reads). A test enforcer is anchored like any content, for instance `test:src/lib.rs::tests::grows`.

spottor reads files only; it builds and runs nothing (PARSE-D004, F33). So what makes a part a test has to be visible in the file itself.

It touches what counts as drift (PARSE-D002), the rule for lint enforcers (PARSE-D009), and whether a reader can tell built from planned (NEED-007).

**Detail.**

**Scenario.** `src/lib.rs` has a `mod tests` with three functions: `grows`, marked `#[test]`; `grows_async`, marked `#[tokio::test]`; and `setup`, a helper with no attribute. An author anchors each as a test enforcer.

**Hard cases.**
- `#[rstest]` and `#[test_case(..)]` do not end in `test`, though common crates use them to mark tests.
- A **doctest** is an example in a doc comment that `cargo test` compiles and runs. Doc comments do not count for drift (PARSE-D002), so a changed doctest brings nothing back.
- A helper in `mod tests` runs only when a test calls it.
- A whole test file, or a range of lines, says nothing about which function in it is a test.

**Comparable tools.** toulmin 0.6.0 took a function with an attribute ending in `test` as a test.

**Record.**

The spec the agent drafted on 2026-11-25 (EV-006) listed it as draft SG-RUST-05, together with what a lint enforcer must be, triaged auto: a proposal that follows from rulings already made, written unless its title read wrong. Its first version also reported a test that runs only under a feature; that part went when the draft on test code (SG-RUST-02) was dropped the same day. On 2026-11-26, writing its context showed that PARSE-D006 answered two questions, with options weighed for this half only; it was split, and this is the first.

- **Refers to:** [PARSE-D002](../areas/PARSE.md#parse-d002) What change to a Rust part counts as drift; [PARSE-D004](../areas/PARSE.md#parse-d004) How spottor tells test code from product code; [PARSE-D009](../areas/PARSE.md#parse-d009) Where a lint must be denied to count as an enforcer; [NEED-007](../needs.md#need-007) A reader can tell built from planned; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** What must a named Rust part be to count as a test enforcer?

- **Option** `attribute`: A test is a function with an attribute whose last path segment is `test`, such as `#[test]` or `#[tokio::test]`.
  - **Gains:** Read from the file alone, with no build; the common runners all count; a helper with no attribute cannot pass as a test.
  - **Costs:** Tests marked by other attributes (`#[rstest]`) do not count, and a doctest cannot be an enforcer.
  - **Shape** (summary):

    ```rust
    #[tokio::test]
    async fn grows() { /* test:src/lib.rs::tests::grows is a test enforcer */ }
    ```

- **Option** `doctests`: As in the option before, and a doctest, an example in a doc comment that `cargo test` runs, counts as a test too.
  - **Gains:** An example that runs checks behaviour beside the code it documents; authors who test by examples need no separate test.
  - **Costs:** Doc comments do not count for drift, so a changed doctest brings nothing back; an example shows use, not edge cases; it has no name of its own to anchor.
  - **Shape** (summary):

    ```rust
    /// ```
    /// assert_eq!(add(1, 2), 3);   // a doctest
    /// ```
    pub fn add(a: u8, b: u8) -> u8 { a + b }
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A named Rust part counts as a test enforcer when it is a function with an attribute whose last path segment is test.

- **Chosen:** `attribute`. Because: It can be read from the file alone, and a function with no attribute does not pass as a test.
- **Rejected:** `doctests`. Because: A doctest is an example, not a test of the requirement.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47), as half of PARSE-D006; it split PARSE-D006 on 2026-11-26.

</details>

### <a id="parse-d009"></a>PARSE-D009 Where a lint must be denied to count as an enforcer

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 status at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `enforcer`, `manifest`

**Summary.**

When a lint counts as an enforcer of a requirement. A lint stops a build only when set to deny or forbid, and Rust lets that level be set in several places; this decides which of them spottor reads.

**Overview.**

An analysis enforcer names a lint, such as `analysis:lint:clippy::unwrap_used`. At `deny` or `forbid` a broken lint fails the build; at `warn` it prints and the build passes, so it keeps nothing true.

The level can be set in the **manifest** (`Cargo.toml`), under `[lints]` or `[workspace.lints]`; in the source, with `#![deny(..)]` at a crate root; or for a whole group, such as `clippy::pedantic`. spottor reads files only and builds nothing (PARSE-D004).

It touches what a test enforcer must be (PARSE-D008) and whether a reader can tell built from planned (NEED-007).

**Detail.**

**Scenario.** A requirement says no code may panic on a missing value, and is enforced by `clippy::unwrap_used`. Three packages set it in three ways:
- `Cargo.toml` has `[lints.clippy] unwrap_used = "deny"`;
- `src/lib.rs` starts with `#![deny(clippy::unwrap_used)]`;
- `Cargo.toml` denies `clippy::restriction`, the group that holds it.

**Hard cases.**
- Any of these can be lowered for one item with `#[allow(..)]`, wherever the level was set; only `forbid` cannot be.
- A package can have several crate roots: a library, binaries, tests, examples.
- Which lints a group holds is known to clippy, and changes between Rust releases.
- A command line or a CI script can pass `-D` flags that no file shows.

**Comparable tools.** toulmin 0.6.0 checked that a lint enforcer was denied in the manifest.

**Record.**

The spec the agent drafted on 2026-11-25 (EV-006) listed it as draft SG-RUST-05, together with what a test enforcer must be, triaged auto: a proposal that follows from rulings already made, written unless its title read wrong. Its options weighed the test half only. On 2026-11-26, writing its context showed that PARSE-D006 answered two questions; it was split, this is the second, and the options other than the manifest were written then.

- **Refers to:** [PARSE-D004](../areas/PARSE.md#parse-d004) How spottor tells test code from product code; [PARSE-D008](../areas/PARSE.md#parse-d008) What a Rust part must be to count as a test enforcer; [PARSE-R008](../areas/PARSE.md#parse-r008) A lint enforcer is denied; [NEED-007](../needs.md#need-007) A reader can tell built from planned; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Where must a lint be denied for it to count as a lint enforcer?

- **Option** `groups`: As in the first option, and a lint counts when a group that holds it, such as `clippy::restriction`, is denied in the manifest.
  - **Gains:** A package that denies a whole group gets every lint in it as a possible enforcer, without naming each one.
  - **Costs:** Which lints a group holds is known to clippy, not written in any file of the repository, and changes between Rust releases.
  - **Shape** (summary):

    ```toml
    [lints.clippy]
    restriction = { level = "deny", priority = -1 }
    ```

- **Option** `manifest`: The lint is set to deny or forbid in the root manifest, under `[lints]` or `[workspace.lints]`.
  - **Gains:** One file to read for the whole package, with no build; a lint that only warns cannot pass as an enforcer.
  - **Costs:** A lint denied only in the source, or only through a group, cannot be an enforcer until the manifest names it.
  - **Shape** (summary):

    ```toml
    [lints.clippy]
    unwrap_used = "deny"   # analysis:lint:clippy::unwrap_used is an enforcer; "warn" is not
    ```

- **Option** `source`: As in the option before, and a lint denied at a crate root in the source, with `#![deny(..)]` or `#![forbid(..)]`, counts too.
  - **Gains:** Packages that set their levels in `lib.rs`, as was common before the manifest's `[lints]`, need no change.
  - **Costs:** Every crate root has to be found and read, and a level set in one root holds for that crate only, so a lint can be denied in the library and not in a binary.
  - **Shape** (summary):

    ```rust
    // src/lib.rs
    #![deny(clippy::unwrap_used)]
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A lint counts as an enforcer when the manifest denies it.

- **Chosen:** `manifest`. Because: The manifest is one place that holds for every crate of the package, and it can be read with no build.
- **Rejected:** `groups`. Because: Which lints a group holds is not written in the repository's files.
- **Rejected:** `source`. Because: A level set in one crate root does not hold for the other crates of the package.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47), as half of PARSE-D006; it split PARSE-D006 on 2026-11-26.

</details>

### <a id="parse-d010"></a>PARSE-D010 How long a process of a custom parser lives

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `custom parser`, `rest`, `spottor`

**Summary.**

How long spottor keeps a **custom parser** running: a program a user names to read a language spottor has no parser for. It decides how fast a check is with one, how far a bug in it can spread, and the form of the protocol every parser author writes to.

**Overview.**

A custom parser is any executable named in the configuration for a file extension, such as `py = { custom = "tools/spottor-python" }` (PARSE-D012, PARSE-D013). spottor sends it a file's text as a line of JSON on its standard input, and reads the file's parts (lines, whether each is a test, its tokens) from its standard output. Answers are cached by the file's git hash, so a warm run sends only the files that changed.

Left open by that: when the program starts, and how many files it serves before it exits.

It touches speed and robustness (NEED-025, NEED-026), whether the user must allow the program first (PARSE-D011), and the protocol (PARSE-R012), a public promise whose version is fixed once parsers exist.

**Detail.**

**Speed.** The spike of the protocol (2026-11-25) measured about 0.3 ms per file over an open process. For a parser of Python over 575 files, a process for each file took about 30 ms per file, against about 6 ms with one process kept open.

**Robustness.** A parser has a bug and fails or hangs on every file. With 2,000 Python files and a timeout of 10 seconds each, one check takes over five hours unless spottor stops asking it (PARSE-R011).

**Hard cases.**
- A parser that keeps state can carry a bug from one file to the next.
- A parser that answers after spottor gave up on a file must not have that answer taken for the next file.
- A process that outlives the run keeps running after spottor is upgraded, and may speak an older protocol.

**Comparable tools.** git's filters come in both forms: a command per file, and a long-running filter process started once per git command. Language servers stay up across many requests, and Bazel's persistent workers across builds.

**Record.**

On 2026-11-25 nikessel ruled that a further language is read through a parser per file type, one kind being a program spottor runs (draft SG-RUST-06). The agent's spike of the program option, the same day, ran one process per run, and listed a way to stop a parser that hangs as an open point. Draft SG-RUST-06 then listed how the program runs as points for nikessel to review.

F33 (nikessel, 2026-11-24): git is fast without a daemon because it skips work, and a daemon or file watcher is likely wanted later, as a deferred need and not a non-goal.

PARSE-D007 is on the list of the least sure decisions (`least-confident.md`), with blind brief RV-PARSE-D007 (2026-11-26). Writing its context that day showed it answered two questions, how long the parser lives and whether the user allows it; it was split, and this is the first.

- **Refers to:** [PARSE-D012](../areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language; [PARSE-D011](../areas/PARSE.md#parse-d011) Whether the user must allow a custom parser before it runs; [PARSE-R011](../areas/PARSE.md#parse-r011) A failing parser is stopped; [PARSE-R012](../areas/PARSE.md#parse-r012) The protocol of a custom parser; [NEED-025](../needs.md#need-025) It is fast enough to run on every edit; [NEED-026](../needs.md#need-026) It stays fast on a very large repository; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "The protocol adds about 0.3 ms per file; starting a process per file would cost about 5 times as much, so one per run."

**Question.** Does spottor start a custom parser for each file, once for each run, or once for many runs?

- **Option** `daemon`: A process that outlives the run: started on first use, left running, and reused by later runs over a socket.
  - **Gains:** No start cost on any run; the parser keeps its own index in memory; suits very large repositories.
  - **Costs:** A process lifetime to manage, stale processes after an upgrade, sockets that differ by operating system, harder debugging; F33's deferred need, which no parser shows yet.
  - **Shape** (summary):

    ```text
    $XDG_RUNTIME_DIR/spottor/parser-py.sock   # reused by every later run
    ```

- **Option** `once`: One process per run, started when first needed and kept open for every later file of that run; after several failures in a row it is stopped for the run.
  - **Gains:** The start cost is paid once per run; a broken parser costs a few timeouts, not thousands; nothing is left running after spottor exits.
  - **Costs:** The protocol needs a handshake and an id on each request; a parser with state can carry a bug across files; a cold run still pays one start per parser.
  - **Shape** (summary):

    ```text
    -> {"hello":{"protocol":1}}
    <- {"hello":{"protocol":1}}
    -> {"read":{"id":1,"path":"tools/a.py","text":"..."}}
    -> {"read":{"id":2,"path":"tools/b.py","text":"..."}}   # the same process, for the run
    ```

- **Option** `per-file`: A process for each file: the program reads one file's text, answers with its parts, and exits.
  - **Gains:** The simplest contract for a parser author, a script that reads standard input; a crash affects one file; no state carries between files.
  - **Costs:** About five times the cost per file on a cold run, more for a language slow to start such as Python; a parser that hangs costs a timeout per file unless failures are counted.
  - **Shape** (summary):

    ```text
    tools/spottor-python < {"path": "tools/a.py", "text": "..."}   # started once per file
    ```


<details><summary>The choice, which no human has seen yet</summary>

> A custom parser runs as one process for each run of spottor, kept open for the rest of it.

- **Chosen:** `once`. Because: The spike showed that a process for each file costs five times as much. No parser yet shows a need for one that outlives the run.
- **Rejected:** `daemon`. Because: No parser yet shows the need.
- **Rejected:** `per-file`. Because: The spike showed that a process for each file costs about five times as much as one kept open.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47), as part of PARSE-D007; it split PARSE-D007 on 2026-11-26.

</details>

### <a id="parse-d011"></a>PARSE-D011 Whether the user must allow a custom parser before it runs

- **Status:** active since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `custom parser`, `spottor`

**Summary.**

A **custom parser** is a program that a repository's configuration names, which spottor runs to read a language it has no parser for. This decides whether checking a repository from someone else can run that program unasked, and what a user does before a check with one.

**Overview.**

A custom parser is named per file extension in `spottor.toml`, such as `py = { custom = "tools/spottor-python" }` (PARSE-D012, PARSE-D013). The program is usually kept in the same repository, so whoever writes the repository writes the program.

`spottor check` reads files and builds nothing (PARSE-D004). A user runs it on a branch under review, in CI, or on a repository fetched from elsewhere.

It touches how long the parser lives (PARSE-D010), whether a formatter named in the configuration is run (PARSE-D003), and safety and speed of a check (NEED-025).

**Detail.**

**Scenario.** You clone a stranger's repository and run `spottor check`. Its `spottor.toml` names `tools/parse.py` as the parser for `py`. If spottor runs it, a check meant to read files runs the stranger's code.

**Hard cases.**
- The program changes after the user allowed it, in a commit pulled later.
- An allowance kept for one repository does not cover a copy of it elsewhere, such as the tree of a base commit that a check compares against.
- In CI each job starts from a fresh machine, so an allowance kept outside the repository has to be given again in each job.
- A repository's own developers wrote the parser, and an extra step for them guards against nothing.

**Comparable tools.** direnv runs a directory's `.envrc` only after `direnv allow`, and asks again after each change to it. Cargo runs a crate's `build.rs` with no question asked, and so does any build of code fetched from elsewhere.

**Record.**

On 2026-11-25 nikessel ruled that a further language is read through a parser per file type, one kind being a program spottor runs (draft SG-RUST-06). The agent's spike of the program option, the same day, listed a step to allow a command named in a cloned repository as an open point. Draft SG-RUST-06 then listed how the program runs as points for nikessel to review.

PARSE-D007 is on the list of the least sure decisions (`least-confident.md`), with blind brief RV-PARSE-D007 (2026-11-26). Writing its context that day showed it answered two questions, how long the parser lives and whether the user allows it; it was split, and this is the second.

- **Refers to:** [PARSE-D012](../areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language; [PARSE-D003](../areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes; [PARSE-D004](../areas/PARSE.md#parse-d004) How spottor tells test code from product code; [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives; [PARSE-R010](../areas/PARSE.md#parse-r010) A custom parser is allowed first; [NEED-025](../needs.md#need-025) It is fast enough to run on every edit; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Should spottor run a custom parser that a repository's configuration names only after the user has allowed it?

- **Option** `allow`: The user allows each parser once per repository, and again when its command or program changes; until then its files are reported unreadable.
  - **Gains:** A check of a repository from someone else never runs its code unasked; a changed program is caught before it runs.
  - **Costs:** One more command, and a step in CI and on each new clone; the allowance is kept outside the repository, where a reviewer does not see it.
  - **Shape** (summary):

    ```text
    spottor allow-parser py   # once per repository, and again when the program changes
    ```

- **Option** `trusted`: No allowance: the configuration is taken as it stands, as Cargo takes a crate's `build.rs`, and the parser runs on the first check.
  - **Gains:** No extra step in CI or on a new clone, and nothing kept outside the repository; the authors of a repository are not asked about their own program.
  - **Costs:** `spottor check` on an unknown repository runs its code, so a check is no longer safe to run anywhere.
  - **Shape** (summary):

    ```text
    git clone <stranger> && spottor check   # runs tools/parse.py at once
    ```


<details><summary>The choice, which no human has seen yet</summary>

> spottor runs a custom parser named in a repository only after the user has allowed it, and again after its program changes.

- **Chosen:** `allow`. Because: A check is meant to be safe to run on any repository, and the program is written by whoever wrote the repository.
- **Rejected:** `trusted`. Because: A check of a repository from someone else would run its code unasked.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47), as part of PARSE-D007; it split PARSE-D007 on 2026-11-26.

</details>

### <a id="parse-d012"></a>PARSE-D012 How spottor reads the parts of files in each language

> A file is read as bytes, by the parser built into spottor for Rust, or by a custom program that the configuration names.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 context at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** one-way
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `parser`, `spottor`

**Summary.**

How spottor finds the named parts of a file, such as a function or a class, in each language, so that a requirement can be tied to one part rather than a whole file. It decides which languages a spec can govern part by part, and what a user does to add one.

**Overview.**

An **anchor** ties a requirement to the content that carries it out, through a **selector**: a file, a range of lines, a markdown heading, or a named part such as `src/store/lock.rs::Lock::acquire`. A **parser** reads one type of file and gives its named parts, each with its lines, whether it is a test, and the text its hash covers.

Without a parser, a file can still be anchored whole, by lines or by heading. But a range of lines shifts with every edit above it, and any change inside it counts.

spottor is meant to govern any content, not only code (NEED-015). toulmin 0.6.0, the tool it replaces, found named parts in Rust alone.

It touches what counts as drift in a part (PARSE-D002) and as a test (PARSE-D008); how Rust itself is read (PARSE-D005), and how a program a user names is run (PARSE-D010) and allowed (PARSE-D011); the budget of dependencies (VIEW-D006). Which parser a file gets is asked apart (PARSE-D013).

**Detail.**

**Scenario.** A repository holds Rust in `src/` and Python in `tools/`. An author wants to anchor a requirement to `tools/move.py::Mover.run`, a method of a Python class.
- With Rust alone, the method can be anchored only by its lines, which shift as the file grows.
- With a grammar, spottor loads a Python grammar and a file of queries, shipped or added by the user.
- With a program, the user names one that reads Python and answers with its parts.

**What a parser has to say.** Where each named part is; which parts are tests; which tokens count for drift, so that layout and comments need not. The last two differ by language: pytest takes a function whose name starts with `test_` as a test, JUnit marks one with `@Test`, and each language has its own comments and its own formatter.

**Hard cases.**
- A language's own tools know its tests and lints better than a generic grammar does.
- A file type nobody wrote a parser for drifts on any change of layout (PARSE-D003).
- Whatever form a user writes a parser in becomes a public promise once parsers exist.

**Comparable tools.** Neovim, Helix and GitHub's code navigation read most languages through tree-sitter grammars and query files. A language server is a program for one language, spoken to over a protocol. toulmin 0.6.0 read Rust with syn and every other file whole.

**Record.**

The plan for spottor asked whether Rust is the only language spottor reads by parts, or sits behind a boundary that other languages can use. The spec the agent drafted on 2026-11-25 (EV-006) put it as draft SG-RUST-01, proposing that Rust and a plain text profile ship first, with other languages as later work behind the same boundary.

On 2026-11-25 the question went on to how a further language is added (draft SG-RUST-06), with four options: a tree-sitter grammar and query file named in the configuration; a program spottor runs, answering a small JSON protocol; languages added to spottor itself, by contribution; or grammars for common languages that ship, with programs for the rest. The same day the agent tried the program option in a spike: a Python parser in Python took 219 lines, and the protocol added about 0.3 ms per file.

It was first ruled together with what picks the parser of a file, as PARSE-D001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [NEED-015](../needs.md#need-015) Any content can be specified, not only code; [PARSE-D002](../areas/PARSE.md#parse-d002) What change to a Rust part counts as drift; [PARSE-D003](../areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes; [PARSE-D005](../areas/PARSE.md#parse-d005) What reads Rust files; [PARSE-D008](../areas/PARSE.md#parse-d008) What a Rust part must be to count as a test enforcer; [PARSE-D010](../areas/PARSE.md#parse-d010) How long a process of a custom parser lives; [PARSE-D011](../areas/PARSE.md#parse-d011) Whether the user must allow a custom parser before it runs; [VIEW-D006](../areas/VIEW.md#view-d006) Which crates spottor may depend on; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings; [PARSE-D001](../areas/PARSE.md#parse-d001) How spottor reads the parts of files in each language (retired); [PARSE-D013](../areas/PARSE.md#parse-d013) What picks the parser of a file

**Question.** How does spottor find the named parts of a file in each language?

- **Option** `both`: Tree-sitter grammars for common languages ship inside spottor, and a program the user names reads any other language.
  - **Gains:** Common languages work with no setup, and any other can still be added by its users.
  - **Costs:** Two ways to add a language, both to document and keep stable, and the dependency written in C besides.
- **Option** `map`: Three kinds of parser: bytes, a parser built into spottor (Rust), or a program the user names.
  - **Gains:** Any language can be read by parts, with the parser its users prefer; Rust works with no setup; a file type with no parser still works as bytes.
  - **Costs:** spottor runs programs a repository names, so it needs a protocol kept stable and a trust step; someone has to write a parser for each further language.
- **Option** `rust-only`: Rust is the only language read by parts; every other file is read whole, by lines or by heading; a further language is added inside spottor.
  - **Gains:** Nothing promised to outside parsers, nothing run that a repository names, and one parser to test and keep.
  - **Costs:** A spec cannot govern the parts of code in any other language, and a user waits for a release of spottor to add one, which may never come.
- **Option** `tree-sitter`: A tree-sitter grammar and a query file for each language, named in the configuration and loaded at run time.
  - **Gains:** Grammars exist for most languages and editors already read code this way; queries say which nodes are parts, tests and comments.
  - **Costs:** A dependency written in C; a grammar a user adds is a compiled library loaded at run time, or WebAssembly with a heavier runtime; a generic grammar knows less of a language's tests than its own tools.

- **Chosen:** `map`. Because: The product then reads any language, and reads Rust well.
- **Rejected:** `both`. Because: It needs two ways to add a language and a dependency written in another language; which languages ship can wait until one is wanted.
- **Rejected:** `rust-only`. Because: A spec could then not govern code in other languages, and a user would wait for a release to add one.
- **Rejected:** `tree-sitter`. Because: It needs a dependency written in another language.

### <a id="parse-d013"></a>PARSE-D013 What picks the parser of a file

> The configuration maps file extensions to parsers.

- **Status:** active since 2026-11-27
- **Last seen by a human:** 2026-11-27
- **Last write:** 2026-11-27 status at before:recommend:agent_first by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `parser`

**Summary.**

How the configuration says which parser reads which file: by the file's extension, or by a pattern of paths. It sets how a repository with two kinds of file under one extension is read, and how short the configuration stays.

**Overview.**

A **parser** reads one type of file and gives its named parts; spottor has one built in for Rust and runs a program a user names for any other language (PARSE-D012). A file with no parser is read as bytes.

Something has to pick the parser of each file:
- an **extension**, such as `py`, mapped once for the whole repository;
- a **pattern of paths**, such as `tools/**/*.py`, which can give two directories of the same extension two parsers.

It touches the `[parsers]` section of the configuration, which becomes a public format once parsers exist, and the requirements on reading each file (PARSE-R001, PARSE-R002).

**Detail.**

**Shapes.**

```toml
[parsers]                     # by extension
rs = { builtin = "rust" }
py = { custom = ["tools/parse-py"] }

[[parsers]]                   # by pattern
paths = "tools/**/*.py"
custom = ["tools/parse-py"]
```

**Hard cases.**
- **One extension, two languages:** `.h` holds C or C++; `.md` holds plain markdown or a dialect with its own parts.
- **A file with no extension**, such as `Makefile` or a script with a shebang line.
- **Patterns that overlap:** with patterns, two rules can match one file, and an order or a priority has to settle it.

**Comparable tools.** Editors pick a grammar by extension, with a pattern or a first line as an override; `.gitattributes` maps patterns of paths to filters and diff drivers.

**Record.**

The agent proposed the map by extension in draft SG-RUST-06 (2026-11-25), as part of how a further language is added, and it was kept with that ruling. No pattern of paths was put to nikessel as an option; the area writers named it as a hard case of the map on 2026-11-26.

It was first ruled together with how spottor reads the parts of files, as PARSE-D001, and split from it on 2026-11-27 at nikessel's request (batch 1 of the queue).

- **Refers to:** [PARSE-D001](../areas/PARSE.md#parse-d001) How spottor reads the parts of files in each language (retired); [PARSE-D012](../areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language; [PARSE-R001](../areas/PARSE.md#parse-r001) A parser for each extension; [PARSE-R002](../areas/PARSE.md#parse-r002) Bytes by default

**Question.** What in the configuration picks the parser that reads a file?

- **Option** `extension`: Each file extension maps to one parser for the whole repository.
  - **Gains:** One short line per language, read at a glance; a file's parser follows from its name alone.
  - **Costs:** Two kinds of file under one extension cannot get two parsers, and a file with no extension gets none.
  - **Shape** (summary):

    ```toml
    [parsers]
    py = { custom = ["tools/parse-py"] }
    ```

- **Option** `pattern`: Patterns of paths map to parsers, as `.gitattributes` maps them to filters.
  - **Gains:** Two directories of the same extension can get two parsers, and a file with no extension can still get one.
  - **Costs:** Rules can overlap, so an order has to settle which one wins; a longer configuration for the common case.
  - **Shape** (summary):

    ```toml
    [[parsers]]
    paths = "tools/**/*.py"
    custom = ["tools/parse-py"]
    ```


- **Chosen:** `extension`. Because: It keeps the configuration to one line for each language, and one parser for each extension is enough for the code in sight.
- **Rejected:** `pattern`. Because: Rules that overlap need an order, for a case that no code in sight has.

## Questions

### <a id="parse-q001"></a>PARSE-Q001 What a test enforcer is in a language read by a custom parser

> In a language read by a custom parser, what does spottor accept as a test enforcer?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

In Rust, a test enforcer that names a part has to be a function marked as a test. For a language read by a custom parser, no rule says what a test is, and spottor refuses every named part, so a Python test can be anchored only by file or by lines.

**Overview.**

An **enforcer** keeps a requirement true: construction, analysis (a lint), test or inspection. It is anchored through a **selector**: a whole file (`tests/test_move.py`), a range of lines (`tests/test_move.py:4-5`) or a named part (`tests/test_move.py::test_move`).

For Rust, a named part is a test if it is a function with an attribute whose last segment is `test` (PARSE-R007). A **custom parser**, a program the user allows, answers each part with a `test` flag, which protocol version 1 carries. spottor does not read it: every part from a custom parser has the kind "other", the check wants a function, so `anchor` refuses every named part as a test enforcer. Files and ranges are taken unchecked, in every language.

**Suggested:** flag. The user already trusts the parser to say where parts are and which tokens count; whether a part is a test is one more fact of the same kind, and the protocol carries it already.

**Why you:** it sets what "enforced by a test" means outside Rust, which a reader trusts (NEED-007), and makes the flag part of the promise to parser authors.

**Detail.**

**Scenario.** A Python project's parser answers `test_move` with `"test": true` and `helper` with `"test": false`. The author runs:

```text
spottor anchor MOVE-R001 --enforcer test:tests/test_move.py::test_move
spottor anchor MOVE-R001 --enforcer test:tests/test_move.py::helper
spottor anchor MOVE-R001 --enforcer test:tests/test_move.py:4-5    # the lines of helper
```

spottor refuses the first two, saying that a test is a function with an attribute whose last segment is `test`, which means nothing in Python. It takes the third unchecked.

**Why it matters.** Too loose, and a helper with no assertions counts as a test. Too strict, and a real test can be anchored only by file or range, which hold more than the test and drift with nearby edits.

**What a parser knows.** pytest takes a function whose name starts with `test_`; JUnit marks one with `@Test`; Go takes `func TestX(t *testing.T)`. A parser written for its language knows this; spottor does not.

**Effort.** Trusting the flag is a small change to the two places that check a test enforcer (`enforcer_kind` in `check`, `check_enforcer` in `anchor`), with tests. Checking ranges too would be more work under any option.

**Record.**

The fidelity review after the build (2026-11-25, finding 18) noted that with a custom parser, test enforcers are never checked, and that a range is accepted unchecked. The review pass on 2026-11-26 found it holds differently: the flag and ranges go unchecked, but a named part is refused. It left the ruling to nikessel as RV-RULE-05 (`docs/drafts/review/03-rulings-a.md`), and `least-confident.md` lists it. Checked against the code on 2026-11-26: unchanged.

- **Refers to:** [PARSE-R007](../areas/PARSE.md#parse-r007) What counts as a test; [PARSE-D008](../areas/PARSE.md#parse-d008) What a Rust part must be to count as a test enforcer; [PARSE-R012](../areas/PARSE.md#parse-r012) The protocol of a custom parser; [NEED-007](../needs.md#need-007) A reader can tell built from planned

- **Option** `any`: No check outside Rust: any named part, range or file from a custom parser's language is taken as a test.
  - **Gains:** Nothing is blocked, a test is anchored by its own name, and there is no rule to explain.
  - **Costs:** The test class means less in a custom language than in Rust, and `helper` passes as a test; the parser's flag goes unused.
  - **Shape** (summary):

    ```text
    spottor anchor MOVE-R001 --enforcer test:tests/test_move.py::helper   # taken
    ```

- **Option** `flag`: Trust the parser's flag: a named part counts as a test when the parser marks it `"test": true`. Files and ranges are taken as they are, as in Rust.
  - **Gains:** Works in every language, and the parser knows its language's ways (pytest's `test_` prefix, JUnit's `@Test`); the flag the protocol carries gets a use.
  - **Costs:** The check is only as good as a program the user wrote: a parser that marks every part as a test passes everything, and the flag becomes a promise.
  - **Shape** (summary):

    ```rust
    Some((PartKind::Function, true)) | Some((PartKind::Other, true)) => a test
    ```

- **Option** `refuse`: Only Rust's parts are checked; a named part from a custom parser is refused as a test enforcer. Files and ranges are taken as they are.
  - **Gains:** spottor claims nothing it cannot back, and nothing has to change in the code.
  - **Costs:** A Python test can be anchored only by file or range, which are coarse and drift with nearby edits; a range round a helper still passes; the refusal speaks of Rust attributes.
  - **Shape** (summary):

    ```text
    error: tests/test_move.py::test_move is not a test: a test is a function with an attribute whose last segment is `test`
    ```


- **Answer:** open

### <a id="parse-q002"></a>PARSE-Q002 The rustfmt rewrites that the fixed form of Rust does not undo

> What does spottor do about the rustfmt rewrites that its fixed form of Rust does not undo?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

A Rust part is hashed over its tokens in a **fixed form** that undoes what rustfmt adds or removes, so that a formatter run is never drift (PARSE-R004). Some default rewrites of rustfmt are not undone, so a `cargo fmt` run can still drift an anchor.

**Overview.**

**Drift** is a change to anchored content since its last review; a drifted anchor comes back for someone to review. PARSE-D002 rules that a change by rustfmt, Rust's standard formatter, is no drift, and PARSE-R004 states it.

The fixed form undoes trailing commas, the commas between match arms, braces round a single expression after `=>` or `\|`, the `;` after a final `return`, `break` or `continue`, the order of `use` and `mod x;` runs, and braces round a single import. `docs/format.md` concludes that a formatter run is never drift.

rustfmt 1.9.0 with its defaults also makes these rewrites, which the fixed form does not undo:
- `((a + b))` becomes `(a + b)`;
- `#[derive(Debug)]` above `#[derive(Clone)]` becomes `#[derive(Debug, Clone)]`;
- a bare `extern` becomes `extern "C"`;
- a leading `\|` in a match arm goes;
- a run of `extern crate` lines is sorted.

**Suggested:** extend. A few rules keep the ruling true, and F23 owes no compatibility before the first release.

**Why you:** it decides whether your ruling holds with exceptions, and how much code that imitates rustfmt spottor keeps.

**Detail.**

**Scenario.** An agent writes a struct with `#[derive(Debug)]` above `#[derive(Clone, PartialEq)]`, and anchors a construction enforcer to it. Before committing, the human runs `cargo fmt`, which merges the two lines. `spottor check` reports drift. Someone has to look and run `spottor anchor ID --review`, though the struct behaves as before. Each false drift costs a review, and trains readers to wave drift through.

**How often.** Rarely. Hand-written code seldom has stacked derives, doubled parentheses or leading pipes, and spottor's own `src/` has none of them.

**What a new form costs.** The fixed form has a version, `rust-1`, which keys spottor's parse cache in the git directory, so a new version parses every Rust file once more. A stored hash changes only for parts whose text holds a pattern the new form rewrites. Those anchors drift once after the upgrade, unless the same change hashes them again.

**Related.** toulmin 0.6.0 hashed tokens without whitespace, comments, doc comments and lint attributes, and undid no rustfmt rewrite. F43: churn is cheaper when an agent runs the tool, so defaults lean to "a few false positives over one missed review". PARSE-D003 rules that spottor runs no formatter, which bears on running rustfmt itself.

**Record.**

The fidelity review after the build (2026-11-25, finding 42) found the nested parentheses and the merged derives, and left the fix open because it needs a new version of the form; its note said a new form hashes every Rust anchor again, while in the code the version keys only the parse cache. The review pass on 2026-11-26 named the bare `extern` as a likely third, untested, and left the choice to nikessel as RV-FMT-05 (`docs/drafts/review/05-format.md`). Writing this question on 2026-11-26, the agent ran rustfmt 1.9.0 with its defaults on a sample: it confirmed all three and found two more, the leading `\|` and the order of `extern crate`. That the fixed form misses them was read in the code, not run.

- **Refers to:** [PARSE-R004](../areas/PARSE.md#parse-r004) A formatter run is never drift; [PARSE-D002](../areas/PARSE.md#parse-d002) What change to a Rust part counts as drift; [PARSE-D003](../areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes

- **Option** `extend`: Undo the five rewrites in the fixed form, move it to `rust-2`, and in the same change hash again the anchors whose text they alter.
  - **Gains:** The ruling holds for every default rewrite of rustfmt known so far, and nobody reviews a false drift after the upgrade.
  - **Costs:** More code that imitates rustfmt, and each rustfmt release may add a rewrite to chase; a one-off hashing again of the anchors affected.
  - **Shape** (summary):

    ```rust
    const RUST_FORM: &str = "rust-2";   // ((x)) -> (x), stacked derives merged, extern -> extern "C", ...
    ```

- **Option** `narrow`: Keep `rust-1`; `format.md` and the guide list the rewrites that still drift, and PARSE-R004 is narrowed to those the form undoes.
  - **Gains:** Nothing to build or migrate, for a case that rarely occurs; the spec stops promising more than the code does.
  - **Costs:** An occasional false drift after `cargo fmt`; the ruling holds with exceptions, and users learn which rewrites count.
  - **Shape** (summary):

    ```text
    docs/format.md: "These rustfmt rewrites still drift: nested parentheses, merged derives, ..."
    ```

- **Option** `rustfmt`: Run rustfmt on each part's text before hashing, so the fixed form is whatever rustfmt makes of it.
  - **Gains:** An exact match with rustfmt, with no list of rewrites to keep in step.
  - **Costs:** rustfmt at one version wherever the spec is checked; an upgrade of it, or a `rustfmt.toml`, moves hashes; a process per file; spottor runs a formatter, which PARSE-D003 rules out.
  - **Shape** (summary):

    ```text
    hash = blob_id(rustfmt --emit stdout < part text)
    ```


- **Answer:** open

## Retired

- <a id="parse-d001"></a>PARSE-D001 How spottor reads the parts of files in each language: retired 2026-11-27 (split into PARSE-D012 and PARSE-D013)
- <a id="parse-d006"></a>PARSE-D006 What counts as a test and a lint: retired 2026-11-26 (split into PARSE-D008 and PARSE-D009)
- <a id="parse-d007"></a>PARSE-D007 How a custom parser runs: retired 2026-11-26 (split into PARSE-D010 and PARSE-D011)
