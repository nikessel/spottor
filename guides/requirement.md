# Requirement

## What it is

A requirement (`AREA-RNNN`) says what the product does, in one sentence a test or a reader can
check. It lives in an area, refines a need, a non-goal or another requirement, names how it is
enforced, and is anchored to the content that implements and enforces it.

## Rules for writing one

- Write one EARS sentence: `[WHERE ...] [WHILE ...] [WHEN ...] [IF ... THEN] <subject> SHALL
  <response>`, with one act in the response. The subject is the product by its proper name, or
  "the <system>" for a system that `spec.json` declares, that the requirement's own area declares
  in its `area.json`, or that a dictionary it reads names as a term of kind system
  (`L004 undeclared-subject`).
- Refine at least one parent. The first parent needs no reason; each later one says why the
  requirement also refines it (`M005 parent-without-reason`). Parents never form a cycle
  (`M004 parent-cycle`).
- Put it in an area that exists (`M006 requirement-without-area`), and cite only what its area may
  depend on (`M007 citation-across-areas`).
- Cite the decisions, assumptions and reports it rests on. A requirement no release can undo
  (lock-in `never`) rests on an accepted decision (`M012 never-without-decision`).
- Name the strongest enforcer that can hold it: construction, then analysis, then test, then
  inspection. A weaker class says why a stronger one cannot hold this requirement in particular.
  A reason that holds for many requirements alike is written once, as a shared reason in
  `spec.json`, and named `@key` (`amend item ID --why test:@key --shared TEXT` adds it); a reason
  written out then marks a requirement whose case is its own.
- Set risk relative to the rest of the area (the policy of its level reaches it too), and lock-in
  by the kind of release that can undo it: `patch`, `minor`, `major` or `never`. A requirement the
  owner has locked (`amend item ID --locked WHY`) needs a release of that kind to change.
- Say how, not why: the why belongs in its parent need or in its context.
- A broad practice, such as "parse, don't validate", is too loose for a requirement: record it as a
  decision. Each rule a lint checks under it is a requirement that cites that decision and states
  exactly what the lint flags, its configuration included. Where a type can make the breach
  impossible, construction holds it, not the lint.

## Building one

- Build a requirement in full: the code anchored to it does everything its statement says. A
  requirement anchored as built while the code does less reads as done and is not.
- When only part is built, anchor what exists and say what is missing:
  `spottor anchor ID --impl SELECTOR --unbuilt TEXT`. `check` warns about it
  (`C013 requirement-partly-built`) until the rest is built and the note cleared with `--built`,
  or its build is deferred.
- When the code shows the statement says more than the product needs, amend the statement
  instead; do not leave a requirement claiming what no code does.
