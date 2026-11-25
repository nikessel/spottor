# 05. Governed content (anchors and drift)

How items are tied to content and how a change is noticed. Most of this was ruled in session 1 and
2 (F14, F21, F28, F31); those items are `auto`. Needs: NEED-007 (built or planned), NEED-012 (in
step), NEED-013 (nothing ungoverned unnoticed), NEED-014 (from file to items), NEED-015 (any
content).

## SG-CONT-01. What an anchor selects
- kind: decision
- area: CONTENT
- triage: auto
- risk: medium
- confidence: very high
- lock-in: costly
- findings: F14, F21, F28

A directory (always recursive), a file, a range of lines, or a structure in a file (a Rust symbol,
a markdown heading). An item's anchors form a git tree, one entry each, so a report names the
anchor that changed (F28).

## SG-CONT-02. Git's hashes, through low-level gix crates
- kind: decision
- area: CONTENT
- triage: auto
- risk: medium
- confidence: very high
- lock-in: costly
- findings: F28

Tree and blob hashes, SHA-1 and SHA-256, git's filters applied, the reviewed hash committed in the
spec files, current hashes in spottor's own index in the git directory, keyed by spec. All ruled.

## SG-CONT-03. A markdown heading anchors its section
- kind: decision
- area: CONTENT
- triage: review
- risk: low
- confidence: medium
- lock-in: costly

`FILE#heading-slug` selects the heading and everything up to the next heading of the same or a
higher level. A renamed heading is a moved anchor when the section's text is unchanged
(`check --fix` rewrites it), as a relocated range is. This is the structure anchor for documents
(F14's privacy policy).

## SG-CONT-04. A range that moves is found again
- kind: decision
- area: CONTENT
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F21, F31

On a mismatch, the block is searched for in the file; found once, it is reported as moved and
`check --fix` records the new place; found twice, it is reported and not guessed. Ruled.

## SG-CONT-05. Implementation and enforcers
- kind: decision
- area: CONTENT
- triage: auto
- risk: medium
- confidence: high
- lock-in: costly

A requirement anchors what implements it and, apart from that, what enforces it. Enforcer classes,
strongest first: construction, analysis (a lint), test, inspection; each weaker one says why a
stronger one cannot. An enforcer's content is sealed: a change to it is drift to review. Kept from
0.6.0, minus measurements (SG-GRND-01).

## SG-CONT-06. Fences: governed directories
- kind: decision
- area: CONTENT
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap
- findings: F19

A spec names, in its configuration, the directories it governs. In them, every content file is
governed by an item or listed as excluded with a reason, or `check` warns (NEED-013). This replaces
0.6.0's `root` command and its line-count baselines: the list is plain configuration, and a new
file nobody governs shows at once.

## SG-CONT-07. No spec ids in code
- kind: decision
- area: CONTENT
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

Kept from 0.6.0: a spec id written in a content file is an error, since links run from the spec to
the content and an id in code goes stale unseen. `which FILE` (SG-CONT-08) is the way from code to
spec. Against: a comment naming the requirement helps a reader without the tool. Suggested: keep
the ban; it is what makes the spec the one place links live.

## SG-CONT-08. From a file to its items
- kind: decision
- area: CONTENT
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

`which FILE[:LINE]` lists the items that govern the file or that line, and what each does there;
for a file no item governs, the items that govern its neighbours (NEED-014).

## SG-CONT-09. A drift report shows what changed
- kind: decision
- area: CONTENT
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

Where the reviewed content is still in git's object store (it usually is, since its hash is git's),
the report shows the diff from the reviewed version to the current one, not only that the hash
moved. This is the most useful thing a reviewer sees, and it costs nothing in storage.

## SG-CONT-10. Renames as git finds them
- kind: decision
- area: CONTENT
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F28

An exact rename, once staged or committed, is reported as a moved anchor and fixed by
`check --fix`. No better than git. Ruled.
