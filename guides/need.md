# Need

## What it is

A need says what a user group must be able to do, and why that matters to them. It is spec-wide
(`NEED-NNN`), it serves one or more user groups, and requirements refine it. A need is the reason a
requirement exists: a requirement no need explains is a requirement no one asked for.

## Rules for writing one

- Write one sentence in the pattern of a need: `[WHERE ...] [WHILE ...] [WHEN ...] [IF ... THEN]
  <user group> needs <subject> [never | not] to <response>`, as in "An author needs spottor to
  show what each item rests on." The group is a user group the spec declares, by its title with
  `a`, `an` or `the` before it as reads best (`L012 undeclared-stakeholder`). The subject is the
  product or a system the spec declares (`L004 undeclared-subject`). A need has no SHALL: what
  SHALL be is a requirement (`L016 not-a-need-pattern`).
- Say why, not how. If the sentence names a mechanism, the mechanism belongs in a requirement.
- Serve at least one group (`M009 need-without-group`), each link with a grade: how sure you are
  that the group has this need, and when that comes back (`M008 ungraded-group-link`).
- Give a likelihood only at high confidence or above (`M003 likelihood-below-high`).
- Keep the title short; the statement carries the meaning, and only the statement is part of the
  revision.
