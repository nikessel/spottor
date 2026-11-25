# 01. The areas

The map of the whole spec: which areas there are, and which may depend on which. MODEL and REVIEW
exist. Everything else in this draft is placed in one of the areas below.

## SG-AREA-01. The areas of the spec
- kind: area
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

Ten areas, each with its own words where it needs them (F38):

| code | name | holds |
|---|---|---|
| MODEL | Item model | kinds, links, lifecycle, grades, user groups (exists) |
| REVIEW | Review | revisions, due items, events, deferral, backstops (exists) |
| LANG | Controlled language | dictionary, vocabulary, statement shapes, lint |
| CONTENT | Governed content | anchors, hashing, spottor's index, drift, fences, `which` |
| RUST | Rust profile | symbols, tests and lints of Rust code |
| STORE | Storage | layout, format, writes, lock, configuration, version record |
| CLI | Command line | commands, output, diagnostics and their levels |
| VIEW | Views | the rendered markdown |
| GUIDE | Guidance | the guide texts the binary prints |
| AUTO | Automation | modes, ceilings, risk, activity log, check-ins (see SG-AREA-02) |

Dependencies, lowest first: MODEL; REVIEW, LANG, STORE on MODEL; CONTENT on MODEL and STORE; RUST
on CONTENT; AUTO on MODEL and REVIEW; VIEW on all of those; CLI and GUIDE on everything.

Dimensions (conditions) get no area of their own: see SG-COND-01.

**Why you:** a wrong split is cheap to fix (`move`), but it decides which words are shared.

## SG-AREA-02. Automation is an area of its own
- kind: area
- area: AUTO
- triage: session
- risk: medium
- confidence: low
- lock-in: cheap

You said this is open. For an area: modes, ceilings, risk, the activity log and check-ins share
one subject (how far the agent goes and what that costs, F45), have their own words (mode, rung,
ceiling, active), and are what a non-agent user of spottor could switch off as a whole. Against:
modes sit on every kind of item, so AUTO's types reach into MODEL, and an area that every other
area cites is close to being part of the model.

- **A.** AUTO as its own area, MODEL holding only a slot for the mode.
- **B.** Modes in MODEL; the activity log and check-ins in their own small area.
- **C.** All of it in MODEL.

**Suggested:** none here. Automation is led by you at `options:human_first`, so the agent's pick is
committed in the automation batch's options file before you answer (F11), not shown here.
**Why you:** part of the automation topic, which you lead.

## SG-AREA-03. One crate, library and binary, one module per area
- kind: decision
- area: CLI
- triage: review
- risk: low
- confidence: high
- lock-in: cheap

One package `spottor` with a library (all logic, one module per area) and a thin binary (argument
parsing and output). No workspace until a second crate is needed (for example a viewer). Edition
2024; the MSRV is the stable Rust of the first release, raised on purpose only.
