# Changelog

All notable changes to spottor are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and spottor follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## 0.1.0 - 2026-12-12

The first release on crates.io.

### Added

- TypeScript and JavaScript are read part by part with no setup: `.ts`, `.tsx`, `.mts`, `.cts`,
  `.js`, `.jsx`, `.mjs` and `.cjs` files are parsed by a built-in parser,
  `{ builtin = "typescript" }`. Anchors name functions, classes, types, members and top-level
  variables by their path; a Prettier run or a comment change is not drift, a change of types or
  of JSX and template text is.
- A call of `it` or `test` in such a file is a test enforcer, named by the `describe` calls
  around it.

### Changed

- Building spottor needs Rust 1.98 or later (was 1.88), for the TypeScript parser.
