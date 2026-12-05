# Briefing 2: the item model

Source: `lumi-docs/toulmin-internal` at `a3aba30` (toulmin 0.6.0): its `guide <kind>` texts, its
`new` and `status` help, its model types under `src/model/`, and its own spec under
`docs/spec/toulmin`. Comparable tools are described from their public documentation. Facts only;
nothing here is a decision for spottor.

## The kinds in 0.6.0

0.6.0 has ten kinds of item, plus areas, which hold items but are not items themselves.

| Kind | What it is (0.6.0's own words, shortened) | Where it lives | In 0.6.0's own spec |
|---|---|---|---|
| need | what a user of a product asks of it, in one statement | spec | 27 |
| non-goal | a thing a builder is likely to add, which the spec has no use for | spec | 17 |
| requirement | what a system of a spec does | area | 246 |
| decision | a choice, the options it rejects, and why | area | 49 |
| assumption | a statement about the world held true without proof, with a likelihood | area | 30 |
| question | a choice that no decision has made yet | area | 6 |
| spike | an experiment that answers a question with evidence | area | 4 |
| measurement | a number that is measured, with the method that gets it | area | 0 |
| waiver | the product does not hold one requirement in one place, for now | area | 0 |
| dimension | one way the world of a running system can differ, with its degrees | spec | 2 |
| area | one subject inside a spec, with its own requirements and decisions | spec | 18 |

Besides these, dictionary terms have a status of their own (approved, or deprecated with a term to
use instead), and the evidence directory holds markdown reports that items cite but that have no
status. Ids show the kind and, for area items, the area: `NEED-001`, `WONT-001`, `DIM-001`,
`GRND-R003`, `GRND-D001`, `GRND-A001`, and so on.

## Statuses, per kind

Each kind has its own set of statuses. Every ending records a date and a reason.

- **need:** proposed → active; ends as superseded (by another need) or withdrawn. Separately, a
  *horizon*: now, anticipated ("likely later, and hard to retrofit if the foundation ignores
  it"), or promoted (was anticipated, now needed). An anticipated need must rest on an assumption,
  and its requirements are called provisions. All 27 of 0.6.0's own needs are `now`.
- **requirement:** proposed → active; ends as superseded or withdrawn. While active it is either
  planned or implemented (with its anchors). `unimplement` takes it back to planned.
- **decision:** proposed ("recommended, not ruled") → accepted; ends as superseded or withdrawn.
- **question:** open → answered once an accepted decision cites it; or dropped ("no longer worth
  answering").
- **assumption:** held; ends as confirmed (by evidence; what rested on it then cites the evidence),
  refuted, or withdrawn.
- **spike:** planned → running → concluded (with a report) or abandoned.
- **measurement:** valid until invalidated; a measurement with no result is "planned", which is
  not a status but the absence of a result.
- **non-goal:** active until lifted (the spec needs it after all).
- **waiver:** active until ended.
- **dimension:** active until withdrawn.

Proposed needs, requirements and decisions, planned requirements and open questions each record
since when they have waited and when they are next due, so a wait nobody looks at comes due.

## One standing across kinds

Over the per-kind statuses, 0.6.0 derives a *standing* that is never stored: pending (proposed,
open, planned), live (active, accepted, valid, concluded) or retired (superseded, withdrawn,
dropped, invalidated, abandoned, confirmed, refuted, lifted). A retired item may name a successor.
Retired items stay in the main files.

Superseded and withdrawn items (needs, requirements, decisions, assumptions, dimensions) may carry
a typed *cause*: the text was imprecise, the enforcer missed a mistake, an assumption was refuted,
the need changed, a better design was found, scope was cut, clerical (a duplicate or a move,
left out of the totals), or unknown. `causes` totals them. Files written before causes existed
leave it out.

## Levels and parents

- A requirement refines exactly one parent and has one of two levels:
  - **system:** refines a need, or a non-goal (then it is a *guard*);
  - **component:** refines a need, a non-goal or a system requirement.
- In 0.6.0's own spec, 225 requirements are system and 21 component.
- Needs refine nothing and cite no other need, requirement or decision. Decisions, assumptions,
  questions and evidence are not parents; they are cited as grounds or links (`depends-on`,
  `decisions`, `assumes`, `evidence`, `answers`).
- Areas declare which areas their requirements may depend on.

## The links as a graph

Added after batch 1, once several parents per requirement were chosen.

- **Where a link lives:** every link is stored once, in the file of the item that cites it, and
  points up or toward grounds. The reverse links, what a change reaches and the cycles are derived
  when the spec is read (`src/graph.rs`, 445 lines with tests).
- **Links already carry data:** most links record the target's revision as last reviewed. That
  includes a requirement's link to its parent, its `depends-on` links, its decisions and its
  grounds. When the target changes, the link is stale and the citing item is due for review.
  Links to an answered question, a spike awaited, and a successor record no revision.
- **One generic edge in the code:** the stored fields are typed per kind, but the graph holds one
  `Edge` record (citing item, kind, cited item, optional revision) with an `EdgeKind` enum of 13
  kinds: refines, depends-on, decision, evidence, assumes, recheck, meter, enforcer, answers,
  awaits, produced, successor, waives. Four of them (meter, enforcer, produced, waives) concern
  measurements and waivers, which are dropped.
- **No graph library:** adjacency is two `BTreeMap`s (outgoing and incoming), chosen, in its own
  comment, because a spec has hundreds to a few thousand items and sorted iteration keeps every
  output deterministic. Cycles are found by its own Tarjan implementation, about 75 lines plus
  tests.
- **petgraph** (0.8.3, September 2025): the common Rust graph crate. It needs `fixedbitset`,
  `hashbrown` and `indexmap`; `serde` and `rayon` are optional. Nodes and edges carry any data.
  `Graph` and `StableGraph` address nodes by an index, so a map from item id to index sits beside
  them; `GraphMap` uses the node value as its key, but allows only one edge per ordered pair of
  nodes. It provides Tarjan's and Kosaraju's components, cycle detection, topological sort,
  depth- and breadth-first walks, a reversed view, filtered views by edge, and Graphviz output.
  Iteration follows insertion order, so output is deterministic if items are inserted in a fixed
  order.

## How the code holds the kinds

- One Rust type per kind, each with its own status enum, and an `ItemRef` / `ItemId` enum with ten
  variants that views of "any item" match on. `src/item.rs` alone has 13 ten-armed matches.
- One `edit` command covers every kind and refuses, at run time, the flags that do not fit the
  item's kind.
- Measurements and waivers have their own types, checks and commands, and no item of either
  exists in 0.6.0's own spec.

## Comparable tools

- **Doorstop:** one item type for everything. Items are YAML files grouped in documents; each
  document has a prefix and one parent document, so the documents form a tree, and items link to
  items of the parent document. Fields such as `active`, `normative` and `derived` are flags, not
  statuses.
- **sphinx-needs:** one generic object ("need") with a type field. A project declares its own types
  (the defaults are requirement, specification, implementation and test case), its own statuses
  (free text unless the project restricts them) and its own kinds of link.
- **StrictDoc:** each document declares a grammar: the element types it allows and the fields of
  each. Status is a field. Relations are parent, child and file links.
- **OpenFastTrack:** one kind of specification item with an artifact type (such as feature,
  requirement, design, implementation, test). The id carries the type, a name and a revision
  number, and an item says which artifact types must cover it. Statuses are approved, proposed,
  draft and rejected.
- **ReqIF / DOORS:** generic objects whose types are defined by the project, each type with its
  own attribute definitions.
- **Architecture decision records (Nygard's form):** a decision has the statuses proposed,
  accepted, deprecated and superseded.

## Likelihood, and what areas check

- **Likelihood:** an assumption has one of four words from the IPCC likelihood scale, weakest
  first: about as likely as not (33 to 66 percent), likely (66 to 90), very likely (90 to 99) and
  virtually certain (99 and above). There is no word below even odds: an assumption that is
  unlikely is not held. Needs have no grade of their own.
- **What an area may cite:** an area lists the areas it may depend on, and that list may not form
  a loop. Only a requirement's "depends on" link is checked against it. A link from a requirement
  to a decision, assumption or report in another area is not checked. A question left to another
  area is checked the same way (conditions).
- **What an area may say:** an area reads its own terms, the spec's terms, and the terms of the
  areas it may depend on. The same word defined in two of these is reported as a clash, so two
  areas may define one word differently only if neither may depend on the other.

Added after batch 4, from the IPCC's guidance note for its fifth assessment report (Mastrandrea
et al., 2010, <https://www.ipcc.ch/site/assets/uploads/2017/08/AR5_Uncertainty_Guidance_Note.pdf>).

- **Two measures, not one.** The IPCC grades a finding with two separate measures:
  - **Confidence:** very low, low, medium, high or very high. It is judged from the evidence
    (limited, medium or robust: its type, amount, quality and consistency) and from how far the
    sources agree (low, medium or high). It is qualitative, and the guidance says it is not to be
    read as a probability.
  - **Likelihood:** a probability that an outcome holds, given only where the evidence allows it:
    virtually certain (99 to 100 percent), extremely likely (95 to 100), very likely (90 to 100),
    likely (66 to 100), more likely than not (over 50), about as likely as not (33 to 66),
    unlikely (0 to 33), very unlikely (0 to 10), extremely unlikely (0 to 5) and exceptionally
    unlikely (0 to 1). The ranges overlap: "likely" covers everything from 66 percent up.
- A finding given a likelihood is taken to have high or very high confidence unless the text says
  otherwise. Where the evidence is limited and the sources disagree, only the evidence and
  agreement words are given, with no confidence and no likelihood.
- 0.6.0 takes four of the likelihood words and gives them ranges of its own that do not overlap
  (likely is 66 to 90 percent). The words below even odds are left out.

## Strain worth deciding on purpose

- Ten kinds fanned out as ten-armed matches, and one `edit` command that rejects flags at run time.
- Two kinds (measurement, waiver) with machinery and no items; spikes and questions used a handful
  of times.
- Each kind has its own words for the same few states: active, accepted, held, valid, concluded
  all mean "in force".
- Questions and proposed decisions overlap: both are a choice not yet ruled.
- Six needs stayed proposed while requirements under them were built.
- The horizon (now, anticipated, promoted) sits beside the status, and is unused in 0.6.0's own
  spec.
