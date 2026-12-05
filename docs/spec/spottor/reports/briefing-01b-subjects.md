# Briefing 1b: the subject of a requirement

Research for session 1, question 4. Facts only; nothing here is a decision for the new tool.

## What the sources say

- **EARS** (Mavin et al., Rolls-Royce, 2009): every pattern has exactly one system name, as in
  "the <system name> shall <response>". The name should be explicit: "the engine control system",
  not "the system". The authors make no claim that EARS fits every level of decomposition, and
  say it suits high-level stakeholder requirements best. At lower levels, event and
  unwanted-behaviour requirements grow rare.
- **INCOSE Guide to Writing Requirements**, rule R3 (Accuracy/Subject): the subject is the entity
  at the level the requirement sits at:
  - "The <business> shall …" and "The <stakeholder> shall …";
  - "The <system> shall …", "The <subsystem> shall …" and "The <component> shall …".

  Each entity has its own set of requirements. A requirement stated at the wrong level moves to
  the entity it is about. Rule R2 (active voice) puts the responsible entity in the subject.
- **Ivy Hooks, "Writing Good Requirements"** (1993) names the "subject trap": a system spec filled
  with requirements whose subject is a subsystem.
- **Practice:**
  - projects write "the <component name> shall" for component requirements (Dronology);
  - model-based work maps the subject to model elements at any level (SysML blocks and ports);
  - GEARS, a 2025 offshoot aimed at specs for AI coding, generalises the slot to any noun:
    system, component, service, agent, function or artifact.

## What the old tool does

- The check refuses a statement whose words before `SHALL` are not `the <system>` (L05), where the
  system is a dictionary term of kind system. `Tool SHALL report drift.` fails;
  `The tool SHALL report drift.` passes.
- A requirement is either system level (it refines a need or non-goal) or component level (it
  refines a requirement). Both use the same subject rule; the old spec uses "the tool" throughout.
- A proper name (e.g. `toulmin SHALL`) is not accepted as a subject, because of the `the`.

## The axes the question spans

- **One entity, or one per level or area.** Is the subject the whole product, or the part an area
  or a level is about?
- **Form.** Is the subject `the <term>`, or a proper name with no article, or both?
- **Fixed or a setting.** Is the choice fixed by the tool, or set by each project?
- **Who checks it.** Does the tool check that the subject fits the level, as R3 asks, or only that
  the subject is a declared system?

## Sources

- Mavin, EARS: https://alistairmavin.com/ears/
- Mavin, INCOSE RWG slides, 2022: https://www.incose.org/docs/default-source/working-groups/requirements-wg/rwg_iw2022/mav_ears_incoserwg_jan22.pdf
- INCOSE Guide to Writing Requirements V3.1: https://moodle.insa-toulouse.fr/pluginfile.php/121422/mod_folder/content/0/INCOSE_RWG_Guide_to_Writing_Requirements_V3.1_041822.pdf
- Hooks, Writing Good Requirements: https://spacese.spacegrant.org/uploads/Requirements-Writing/Writing%20Good%20Requirements.pdf
- GEARS: https://dev.to/sublang/gears-the-spec-syntax-that-makes-ai-coding-actually-work-4f3f
- Dronology requirements: https://dronology.info/requirements/
