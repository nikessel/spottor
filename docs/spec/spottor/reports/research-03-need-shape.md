# Research: the shape of a need's statement

Research for LANG-D005, put to nikessel on 2026-12-02 after batch 3 of the queue. Facts only;
nothing here is a decision for spottor.

## What the sources say

- **INCOSE Guide to Writing Requirements** (GtWR, v3.1 of 2022, and v4 of 2023) gives needs a
  pattern of their own, apart from requirements:
  - a need: "The <stakeholders> need the <entity> to …", as in "The stakeholders need the system
    to process data received from XYZ";
  - a requirement transformed from it: "The <entity> shall …".

  The entity the need names becomes the subject of the requirements written from it. The entity
  is the system at its level, a subsystem one level down, or another party such as the project
  team. Goals have a variant: "The stakeholders would like the system to …". The guide's rules
  apply to both needs and requirements; some are only recommended for needs and are compulsory
  for requirements (v4 webinar).
- **SEBoK, "Stakeholder Needs Definition"**, citing GtWR 2023: needs are written in structured
  natural language, from the stakeholders' side, on what they need the system of interest to do.
  To tell them from requirements, need statements do not include "shall" or another word that
  marks a requirement. An INCOSE paper adds that a need does not say how it will be met.
- **The older form.** GtWR 2017 and Hull, Jackson and Dick (*Requirements Engineering*) write
  stakeholder requirements as "The <stakeholder> shall be able to <capability>". It names the
  stakeholder but keeps "shall", so it reads as a requirement.
- **Job stories** ("When <situation>, I want to <motivation>, so I can <outcome>") serve product
  discovery. They are longer than a user story ("As a <role>, I want <goal>, so that <reason>")
  and state a wish as much as it does.
- **Ulwick's outcome statements** (outcome-driven innovation, "jobs to be done"): a direction, a
  measure and an object, as in "Minimize the time it takes to …". They fit a need about time or
  likelihood. NEED-002 (the author sets how far the agent goes) has neither.

## What it means for the options

The four options LANG-D005 weighed were: keep the requirement's shape; the user as subject, in
the present tense; a user story; or one free sentence. INCOSE's pattern is a fifth. It names the
stakeholder, as a story does, and the entity, as a requirement does, with no "shall".

Written in it, NEED-003 reads "An author needs spottor to show how much of each item the agent
wrote, to judge and compare the parts later", and NEED-020 "An author needs spottor never to pass
a check on a spec file that it read wrong or only in part". The GtWR examples have no negative
form; "never to" and "not to" are spottor's own.

## Sources

- [SEBoK, Stakeholder Needs Definition](https://sebokwiki.org/wiki/Stakeholder_Needs_Definition)
- [INCOSE GtWR v3.1](https://moodle.insa-toulouse.fr/pluginfile.php/121422/mod_folder/content/0/INCOSE_RWG_Guide_to_Writing_Requirements_V3.1_041822.pdf)
  (the need pattern, its levels and goals)
- [INCOSE webinar on GtWR v4](https://www.incose.org/wp-content/uploads/2026/01/webinar_168_wheatcraft_guide_to_writing_requirements_version_4.pdf)
  (rules per need or requirement)
- [Job stories](https://www.scrumexpert.com/knowledge/using-job-stories-instead-of-user-stories/)
- [Ulwick's outcome statements](https://strategyn.com/jobs-to-be-done-template/)
