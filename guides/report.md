# Report

## What it is

A report is evidence: research, a measurement, the result of a spike. It is a markdown file beside
a small sidecar that holds its grade and the hash of its content when last reviewed. Spec-wide
reports are `EV-NNN`; an area's are `AREA-ENNN`. Decisions, requirements and assumptions cite
reports.

## Rules for writing one

- Say where each finding comes from, so a reader can check it.
- Grade it: how sure the findings are, with a likelihood only at high confidence or above
  (`M003 likelihood-below-high`), and the point at which the grade comes back.
- When the markdown changes, review the report, so the sidecar's content hash matches what was
  reviewed; the items that cite it come back.
