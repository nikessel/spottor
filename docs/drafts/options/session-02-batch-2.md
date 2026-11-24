# Session 2, batch 2: the agent's options and recommendations, committed before nikessel answers

Topic: the parent links as a graph, after batch 1 ruled several parents per requirement (F37). The
facts are in `../../spec/spottor/evidence/briefing-02-item-model.md` ("The links as a graph") and
`../../spec/spottor/evidence/research-02-parents.md`. Q1 to Q3 are judgements about purpose, so
nikessel answers first (F25). Q4 and Q5 follow from rulings already made or are mechanics, so
their recommendation is given up front.

## Q1. Which parent links carry a reason

- **A. Every parent link:** each link to a parent says why, even when it is the only one.
- **B. All parents equal, reasons once there are several:** a requirement with one parent needs
  no reason; with two or more, every one of its parent links needs one.
- **C. One home parent, plus extra parents:** the home parent is the part of the spec the
  requirement mainly belongs to; it places the requirement in the rendered tree and needs no
  reason. Each extra parent link needs one. Coverage counts home and extra parents alike.
- **D. Reasons optional:** any parent link may carry a reason; the review lists extra links that
  have none.

**Recommendation:** C. It is what "why each extra link exists" asks for. Most requirements have
one parent (all 246 in 0.6.0's own spec), and for those a reason would only repeat "it refines
this need", so A writes hundreds of empty reasons. The home lets the rendered view show each
requirement once, with its other parents as cross-references, which avoids the repeated node the
research names as a cost of drawing a graph as a tree. The type can hold C: an extra link without
a reason does not load. B's "a reason once there are two" is a rule checked at run time, and
adding a second parent forces a reason onto the first. D lets the reason be skipped, which is the
"relationship convergence" the practitioners warn about. C is not a second kind of link: batch 1
Q4 D was rejected because its extra links were not counted, and here they are.

## Q2. How requirements with several parents are reviewed (any number of these)

- **A. At the write:** a write that adds an extra parent without a reason is refused.
- **B. A view:** the rendered spec lists every requirement with several parents, each extra link
  with its reason, so a reader can audit them as a set.
- **C. A standing notice:** `check` reports each requirement with several parents until someone
  marks it reviewed.
- **D. Through the link's revision:** each parent link records the parent's revision as last
  reviewed, as 0.6.0 does. When any parent changes, the requirement is due for review against that
  parent, and the reason is part of what is read again.
- **E. A query:** a command lists them on demand, filtered by area or parent.

**Recommendation:** A, B and D. A is the review at the moment the link is made, which is when
the author knows why. B gives the audit as a set without a new command, and D brings a link back
when what it points at moves, at no new cost. C reports a state that is allowed and explained, so
it stays on every run and teaches readers to skip `check`'s output. E repeats B for a list that
stays short; it can come later if specs grow.

## Q3. Which item holds a link

- **A. The citing item, as 0.6.0:** a link is stored once, in the file of the item that points up
  or toward its grounds; the reverse links are derived when the spec is read.
- **B. Links as records of their own:** links live in their own files, apart from the items, and
  items hold none.
- **C. Both ends:** each link is stored in the files of both items.

**Recommendation:** A. Each file is written atomically and a command as a whole is not (F35), so a
new requirement with its parents and their reasons is one atomic write only under A. Under B it
is two files, and a crash between them leaves a requirement with no parent or a link to nothing;
the reason also sits away from the item it explains. C keeps two copies that can disagree, and
every new link writes into the parent's file too.

## Q4. How links are typed (recommendation up front)

Following Q5 of batch 1 (a type per kind) and nikessel's "links are types too":

- In the items: each link kind is its own type, holding the target's id type (so a requirement's
  parent can only be a need, a non-goal or a requirement), the target's revision as last
  reviewed, and data of its own (an extra parent's reason). These are the stored links.
- In the graph: one enum with a variant per link kind, borrowing that data, for the walks that
  do not care which kind a link is (impact, cycles). The graph cannot type the two ends itself,
  since a graph library addresses nodes by index; the item types already did that when loading.
- The link kinds once measurements and waivers are gone: refines, depends on, rests on (decisions,
  assumptions, evidence), answers, recheck on, awaits, supersedes. Whether "rests on" is one kind
  or three is session 4 (grounds).

## Q5. petgraph (recommendation up front)

**Recommendation:** use `petgraph::Graph`, built once each time the spec is read, items inserted
in id order so output is deterministic, with the map from item id to node index kept private to
the graph module. It gives cycles (Tarjan), the reverse walk for impact, filtered views per link
kind and topological order, which 0.6.0 wrote and tested itself. Its cost is three small
dependencies and the index map. `GraphMap` is rejected: it allows one link per pair of items, and
needs ids that are `Copy`. The final call goes with the dependency budget in session 12.

## Answers (2026-11-24)

- **Q1 (reasons):** the first parent link explains itself; each later one requires a reason. Held
  as types, not as an optional field: optional for the first parent, required for the rest. It
  should not be possible to write an extra parent without a reason at all. **Recommendation C,
  unchanged:** the answer is C. The command that adds an extra parent takes the reason with it, so
  one without is refused when the arguments are read, and a file without one does not load.
- **Q2 (review):** a write without a reason is refused (and cannot be expressed, Q1); the rendered
  spec lists every requirement with several parents and their reasons; a requirement comes back
  for review when any of its parents changes. No standing notice in `check`: once the reason is
  written, the link has been reviewed. No command of its own: listing them belongs to a general
  command that shows the spec or parts of it, with filters (session 11). **Recommendation A, B
  and D, unchanged:** the answer is the same, and E is folded into the general command.
- **Q3 (which file holds a link):** the citing item's file, since each link belongs to that one
  item; links would get files of their own only if several items shared one. **Recommendation A,
  unchanged.** nikessel asked whether any link is shared: none is. Two items citing the same target
  hold two links, each with its own revision and reason. What 0.6.0 does share is a dimension's
  "shared reason", a text written once and cited by several areas; that is session 7.
- **Q4 (link types):** the sketch matches.
- **Q5 (petgraph):** use petgraph. Recorded as the choice; session 12's dependency budget counts it.
