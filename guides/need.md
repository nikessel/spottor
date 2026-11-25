# Need

## What it is

A need says what a user group must be able to do, and why that matters to them. It is spec-wide
(`NEED-NNN`), it serves one or more user groups, and requirements refine it. A need is the reason a
requirement exists: a requirement no need explains is a requirement no one asked for.

## Rules for writing one

- Name the group and what it can do, as a ruling-strength sentence: "A developer can explain, from
  the spec, what the product does and why." Do not write it as "The tool SHALL ..."; that is a
  requirement.
- Say why, not how. If the sentence names a mechanism, the mechanism belongs in a requirement.
- Serve at least one group (`M009 need-without-group`), each link with a grade: how sure you are
  that the group has this need, and when that comes back (`M008 ungraded-group-link`).
- Give a likelihood only at high confidence or above (`M003 likelihood-below-high`).
- Keep the title short; the statement carries the meaning, and only the statement is part of the
  revision.
