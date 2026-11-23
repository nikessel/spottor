# Session 1: the agent's suggested needs for spottor

nikessel asked for these on 2026-11-23, after the recommendations on the old needs
(`session-01-old-needs-recommendations.md`) and the answers that followed them. They are
suggestions to go through together. The wording is plain; each one goes through the controlled
language when it becomes an item. 0.6.0 forces `the <system> SHALL`, so `spottor SHALL` here is a
draft form (F13).

Sources in brackets: an old need by number, or a finding (F).

## A. Understanding and ownership

- **N1. A developer can explain the software from its spec.** spottor SHALL let a developer
  read, for each thing the software does, what it does and why. [F4, purpose]
- **N2. The autonomy is set before the first item.** spottor SHALL let an author record how far
  the agent goes, as a default for the spec and for each area or kind of item, before the first
  item is written. [026, F1, F8]
- **N3. Each item records how it was written.** spottor SHALL let an author record the mode of
  each item: how much of it the agent wrote. Tracked, not enforced. [026, F6]
- **N4. Risk is recorded relative to what holds it.** spottor SHALL let an author record the risk
  of a spec, of each area within the spec, and of each requirement within its area. [F6]
- **N5. The human is checked on what was built.** spottor SHALL tell the agent when the work done
  since the last check-in calls for another. [F5]
- **N6. The agent's options come before the human's answer.** spottor SHALL let an author record
  the agent's options for a question before the human answers it. *Need, or guide only (F7)?*
  [F11]

## B. Decide before the code

- **N7. A requirement can be in force before its content exists.** spottor SHALL let an author
  put a requirement in force before any code or other content meets it. This is the intended way
  of working, not a tolerated one. [013, confirmed 2026-11-23]
- **N8. Unbuilt requirements are shown as unbuilt.** spottor SHALL show each requirement in force
  that nothing meets yet, and how many there are. [013, 017] *Old title: "a plan never reads as a
  product".*
- **N9. Each item shows its grounds.** spottor SHALL show what each item rests on: evidence,
  assumptions with how likely they are, and decisions. [004]
- **N10. A decision keeps its rejected options.** spottor SHALL let an author record, for each
  decision, each option rejected and why. [purpose: defend decisions]
- **N11. A claim is checked again.** WHEN a claim's review date has passed, spottor SHALL report
  the claim. [006]
- **N12a. A commitment rests on a solid basis, or accepts the risk.** spottor SHALL let an author
  record, for a decision without solid grounds, that no more solid basis can be had, or that the
  risk of going on without one is accepted. [F24]
- **N12. Non-goals stop what a builder would add unasked.** spottor SHALL let an author record
  each thing a builder is likely to build unasked that the spec does not want. [005, F16]

## C. Spec and content in step

- **N13. Changed code is caught.** WHEN code tied to an item changes after the item was last
  reviewed, spottor SHALL report the item. [001]
- **N14. A changed item is caught.** WHEN an item changes after its code was last reviewed,
  spottor SHALL report the code. [001]
- **N15. A change reaches what rests on it.** WHEN an item changes, spottor SHALL report each item
  that rests on it. [old hash per link, F18]
- **N16. Unspecified code is shown.** spottor SHALL show the code, within the bounds an author
  sets, that no item is tied to. [016]
- **N17. The items for a file are found.** spottor SHALL list the items tied to a given file, and
  the items near it. [018]
- **N18. Any content, any part of it.** spottor SHALL let an author tie an item to a file, to a
  range of lines in a file, or to a named part of a file in each language it supports. [010, F14,
  F21]
- **N18a. A shift is not a change.** WHEN text is added before an anchored range, spottor SHALL
  not report the range as changed. [F21]

## D. Precise text

- **N19. The agent knows the rules before it writes.** spottor SHALL show the agent the rules for
  an item, and the way of working, before it writes the item. [007, F1]
- **N20. Each word has one meaning.** spottor SHALL keep each word of a spec to one meaning. [008]

## E. Identity and change

- **N21. An id is never given twice.** spottor SHALL never give an id to a second item, even after
  the first is deleted. [002, F10]
- **N22. A rephrase keeps the purpose.** spottor SHALL let an author rephrase an item, or add to
  it, with a command meant only for changes that keep its purpose. [F18]
- **N23. A change of purpose is a new item.** spottor SHALL let an author replace an item with a
  new one under a new id, recording why. [F18, F10]
- **N24. An item can be deleted.** spottor SHALL let an author delete an item, recording why and
  leaving a tombstone. [F10]
- **N25. Retired items stay out of the way.** spottor SHALL keep each retired item (tombstones,
  superseded items, and other kinds later) out of the main files of a spec, and still read it.
  Retired is one concept, reused. [F10]

## F. Files, configuration and versions

- **N26. Hand edits to the spec's own files are safe.** IF one of the spec's own files is
  malformed, for example by a half-finished merge, spottor SHALL report the file rather than load
  the part that parses. Anchored content is not meant here; it may be read in part (N18). [012]
- **N27. Other tools read a spec.** spottor SHALL write files that other programs parse with
  common parsers, and that read clearly in a diff. [019]
- **N28. Any directory, many specs.** spottor SHALL work in any directory of a repository, with
  several specs in one repository. [015, F19]
- **N29. Configuration cascades.** spottor SHALL read the configuration of the current directory
  and of each directory above it, up to the top of the repository, the nearer winning. [F19]
- **N30–N34 apply from the first release on crates.io** (F23).
- **N30. Versions say what they break.** spottor SHALL mark each change to its files as compatible
  or breaking, by semantic versioning from 0.1. [020, F17]
- **N31. A spec records the version that wrote it.** spottor SHALL record, at the top of each
  spec, the version of spottor that last wrote it. [F17]
- **N32. A breaking gap is caught before reading.** IF a spec was written by a version whose files
  this version cannot read, spottor SHALL say so before it reads the spec. [020, F17]
- **N33. Migration is automatic where it can be.** spottor SHALL move a spec forward to its own
  version wherever that can be done without a person. [F17]
- **N34. Migration is guided where it cannot be.** spottor SHALL give the agent the steps to move
  a spec forward with the human, wherever it cannot be done alone. [F17]

## G. Use

- **N35. Answers at once.** spottor SHALL answer each command within a set time, on a spec of a
  set size. The numbers come in session 12. [021, F12]
- **N36. Existing code can be specified.** spottor SHALL let an author write a spec for code that
  already exists, each item saying where it was read from. [027]
- **N35a. Each file is read once.** spottor SHALL read each file from disk at most once in a run,
  apart from the files it writes. [F21] *Need, or a requirement under N35?*
- **N35b. Long output goes to a file.** WHEN its output would pass a set length, spottor SHALL
  write the output to a file and print where it is. [F22]
- **N37. A person reads the whole spec.** spottor SHALL render a spec as documents a person reads
  end to end. [022]

## Non-goals so far

- **NG1. No compatibility on disk before the first release.** Until spottor is published on
  crates.io, it reads only files that its own build writes. [F23]

## Dropped

003 (one reason per requirement), 009 (waivers), 011 (conditions), 014 (measurements), 023–025
(server, lenses, password).

## Open, from this list

- N6 and the disagreement setting (F4): needs in the types, or guide only?
- N25: where do withdrawn items go?
- N32: does a hand-set pin in the config (old 020) stay as well as the record the tool writes?
- Who should not use spottor: an item, or advice in the guide?
