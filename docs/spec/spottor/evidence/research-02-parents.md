# Research: one parent or several

Gathered 2026-11-24 for session 2 (item model). Facts only; nothing here is a decision for spottor.

Items marked *(unverified)* come from a search summary or memory, not from a page that was read.

## 1. Standards and handbooks

- **ISO/IEC/IEEE 29148:2018** allows several. The definition of requirements traceability (3.1.23,
  note 1) says: "One or more requirements upward from which a requirement is derived are called
  parent requirements. A requirement downward that is derived from one or more parent requirements
  is called a child requirement." The note on derived requirement (3.1.10) uses the singular: "The
  next higher level requirement is referred to as a 'parent' requirement". The 2011 edition's
  "Traceable" characteristic says a requirement traces up to "specific documented stakeholder
  statement(s) of need, higher tier requirement, or other source", and "all parent-child
  relationships for the requirement are identified".
- **INCOSE Guide for Writing Requirements.** The wording changed between versions.
  - v2.1 (2017), attribute A4: traceability lets you check that "all children requirements have one
    parent, and all children requirements have the correct parents". Whether "one" means "exactly
    one" is not stated. The same text says a requirement traces to "one or more entity need(s) or
    higher-level allocated parent requirement".
  - v3 (2019): "all children requirements have at least one parent". Read in a third-party copy.
  - v4 (2022) defines a requirement as "the result of a formal transformation of one or more needs
    or parent requirements". It defines siblings as "common children of a single parent
    requirement", and asks that children allocated to different elements, which depend on each
    other, be linked to each other.
- **INCOSE SE Handbook and Needs and Requirements Manual:** not read (paywalled or blocked).
  A 2026 INCOSE webinar by Lou Wheatcraft reportedly says each trace of a child to several parents
  must be assessed for validity *(unverified: the PDF returned 403)*.
- **NASA SE Handbook (SP-2016-6105 Rev 2)** says nothing explicit on the count. Its glossary uses
  the singular: trace "any given requirement/expectation to its parent requirement/expectation and
  to its allocated children". The requirements management text uses the plural: check that the
  trace "fully addresses its parent requirements". If it does not, "some other requirement(s)
  should complete fulfillment of the parent requirement". A requirement with no parent that is not
  "an acceptable self-derived requirement" is treated as a flawed trace or "gold plating".
  "Duplication between levels should be resolved."
- **NASA SWE-052** (software handbook) reportedly advises: list a requirement once and show all its
  higher-level relationships; do not duplicate requirements in the matrix *(unverified: 403)*.
- **DO-178C** says nothing explicit on the count, as far as found. Low-level requirements must be
  traceable to high-level requirements. Derived requirements are ones not directly traceable to
  higher-level requirements, or that specify behaviour beyond them. They need a stated "reason for
  their existence" and go to the safety assessment. Trace data must be bidirectional (§11.21).
  Source: AdaCore's change summary; the RTCA text itself was not read.
- **ECSS-E-ST-10C Rev.1** defines requirement traceability as an attribute "that links each single
  requirement to its higher level requirements" (plural). Its note says this "enables the
  derivation of a requirement tree". Annex N requires each requirement to link "to at least one
  requirement of a lower level element".
- **ISO 26262-8:2018, 6.4.3.2** reportedly requires traceability to "each source of a safety
  requirement at the next upper hierarchical level", and it calls the set "hierarchical"
  *(unverified: from secondary sites; the standard is paywalled)*.
- **SysML 1.4** has both shapes. Containment builds a tree, and "precludes reusing requirements in
  different contexts since a given model element can only exist in one namespace". For reuse it
  adds a read-only «copy» with its own id. «deriveReqt» is a separate dependency to a source
  requirement, and it has no limit on how many.

## 2. Requirements-engineering literature

- **Hull, Jackson and Dick, *Requirements Engineering*:** "Some people refer to the relationship
  between requirements induced by recording satisfaction between layers as a requirements
  hierarchy, but in reality the many-to-many relationship forms a graph or heterarchy." This was
  read in a course text that cites the book (HULL2010). The book itself was not read.
- **Rich traceability (Dick 2002):** a satisfaction argument joins one higher requirement to its
  children with AND (all are needed) or OR (any one is enough). A thesis that reuses the book's
  figures says: "Rich traceability is a many-to-many relationship". Some system requirements "flow
  into more than one SA, meaning that these system requirements satisfy more than one UR".
- **KAOS (goal-oriented RE):** the Respect-IT tutorial says: "A KAOS goal model is a directed graph
  (which is more general than a simple tree), which means that a given goal can appear on different
  diagrams to refine different higher-level goals". Goals form "directed, acyclic graphs". Van
  Lamsweerde (RE'01): AND-refinement means all subgoals together suffice; OR-refinement means one
  alternative suffices. Alternative system versions can share common goals in one graph.
- **Crosscutting (aspect-oriented RE):** van den Berg et al. define scattering as one source element
  mapped to several targets, and tangling as one target mapped from several sources. Crosscutting
  needs both, so it only appears in a many-to-many mapping. Security, safety and similar concerns
  are the usual examples in that literature.
- **Empirical:** no study was found that compares trees with many-to-many links. Related findings:
  - Mäder and Egyed (2015): 71 subjects with traceability were on average 24% faster and gave
    about 50% more correct solutions on maintenance tasks. Figures come from a mapping study and a
    search summary, not from the paywalled paper.
  - Tian et al. (2021 mapping study, 63 studies): easing change management is the main benefit;
    "establishing and maintaining traceability links is the main cost".

## 3. Tools

| Tool | Parents per item | Notes from the docs |
|------|------------------|---------------------|
| Doorstop | several | `links` is "a list of links to parent item(s)". Each document has one parent document, so documents form a tree. Derived items need no parent link. A changed parent marks the link suspect. |
| StrictDoc | several | "A requirement may reference multiple parent or child requirements". Cycles are errors. Parent links can carry roles such as `Refines`. |
| sphinx-needs | several | `links` can point to "one or several other needs". Custom link types are configured with their own incoming and outgoing names. |
| OpenFastTrace | several | `Covers` takes a list. An item is covered when, for each needed artifact type, "at least one item exists that covers the original item". It also flags "overcovered" items. |
| IBM DOORS Next | several *(unverified)* | Has the link type "Satisfies / Satisfied by", and link rules limit which artifact types may link. Docs say a vision statement can be satisfied by "one or more" requirements. No limit on parents was found. |
| Jama Connect | not stated | Upstream and downstream relationships; "for coverage" rules flag missing coverage; a change upstream makes links suspect. No limit on upstream count was found. |
| Polarion | several *(unverified)* | Default roles: "parent" for structure within one type, "refines" for more detailed requirements. A thesis reports requirements with zero, one or several parents. |

## 4. Trade-offs as sources describe them

- **For one parent:**
  - One DOORS forum poster (2009) calls several parents "relationship convergence": the child is
    "not very atomic", or the parents duplicate each other. Such links "should be treated as
    suspect until they can be proven otherwise".
  - Another poster: "In functional decomposition, a parent may have many children, but a child can
    have only one parent". Traceability "can be one-to-one, one-to-many, many-to-one, or
    many-to-many".
  - ArgonDigital: performance and interface requirements "generally will link to a single parent".
    INCOSE v4 defines sibling sufficiency against "a single parent requirement".
- **For several parents:** several stakeholders state the same need; one derived requirement meets
  several "-ilities" or overlapping standards (ArgonDigital); shared components such as a power
  supply, and overlapping laws at system level (DOORS forum). One team will "allow as many parents
  as necessary". Lorit (2026): "The number itself is not a quality criterion".
- **Coverage computation:** OFT counts a need as covered once any covering item exists, per
  artifact type. Rich traceability and KAOS make coverage depend on the AND/OR argument, not on
  link count. A TestLink bug double-counted coverage because counters ran "once per requirement
  link" instead of once per distinct item; the cause was many-to-many links.
- **Change impact:** Doorstop and Jama mark links suspect when the parent changes. Hull et al.
  reportedly mark satisfaction suspect after a change at either level *(unverified)*. With several
  parents, verifying the child "is a prerequisite to the verification of all the parents"
  (ArgonDigital).
- **Duplication when only one parent is allowed:** SysML containment cannot share a requirement,
  so it copies one with «copy» under a new id. A NASA/University of Maryland patent says trees that
  repeat a node per parent hide the other relationships: the user "may not be aware that multiple
  nodes exist which correspond to the same systems requirement". NASA says to resolve duplication
  between levels.
- **Readability:** ECSS calls the result a "requirement tree". Hull et al. call the hierarchy a
  simplification of a graph. KAOS shows one goal on several diagrams.
- **How many-to-many is handled when it appears:**
  - Separate link types: tree-forming containment versus «deriveReqt»/«satisfy» (SysML), or
    "parent" versus "refines" (Polarion).
  - Split a non-atomic child (DOORS forum).
  - Record why each multi-parent link exists; report all children with several parents for
    review (ArgonDigital).
  - Mark the requirement derived, with a stated reason and no parent (DO-178C, Doorstop).
  - Link dependent siblings to each other (INCOSE v4).

## Sources

- https://cdn.standards.iteh.ai/sist-preview/72089/62bb2ea1ef8b4f33a80d984f826267c1/ISO-IEC-IEEE-29148-2018.pdf
- https://nirmt.com/storage/uploads/E-BOOK_BE-INDUSTRIAL-AND-SAFETY/29148-2011%20-%20ISOIECIEEE%20International%20Standard%20-%20Systems%20and%20software%20engineering%20--%20Life%20cycle%20processes%20--Requirements.pdf
- https://moodle.insa-toulouse.fr/pluginfile.php/121422/mod_folder/content/0/INCOSE%20Guide%20for%20Writing%20Requirements.pdf (v2.1, 2017)
- https://dokumen.pub/incose-guide-for-writing-requirements-2019.html (v3, third-party copy)
- https://moodle.insa-toulouse.fr/pluginfile.php/121422/mod_folder/content/0/INCOSE_RWG_Guide_to_Writing_Requirements_V3.1_041822.pdf (v4, 2022)
- https://www.incose.org/wp-content/uploads/2026/01/webinar_177_traceabillity_wheatcraft.pdf (not readable)
- https://www.nasa.gov/wp-content/uploads/2018/09/nasa_systems_engineering_handbook_0.pdf
- https://swehb.nasa.gov/display/SWEHBVD/SWE-052+-+Bidirectional+Traceability (not readable)
- https://www.adacore.com/uploads/books/DO178C-ED12C-Changes_and_Improvements-Sep2012.pdf
- https://ecss.nl/wp-content/uploads/2017/02/ECSS-E-ST-10C-Rev.1(15February2017).pdf
- https://www.functionalsafetyengineer.com/autonomous3/ (ISO 26262, secondary)
- https://sysml.org/.res/docs/specs/OMGSysML-v1.4-15-06-03.pdf
- https://gyires.inf.unideb.hu/GyBITT/07/ch02.html (cites Hull, Jackson and Dick)
- https://openrepository.aut.ac.nz/server/api/core/bitstreams/111979fd-99fa-4284-b01c-75c8c871d8f0/content
- https://www.researchgate.net/publication/239560722_Rich_Traceability
- https://www.objectiver.com/fileadmin/download/documents/KaosTutorial.pdf
- https://webperso.info.ucl.ac.be/~avl/files/RE01.pdf
- http://soft.vub.ac.be/events/eiwas2005/Papers/EIWAS2005-Klaas%20van%20den%20Berg.pdf
- https://link.springer.com/article/10.1007/s10664-014-9314-z
- https://arxiv.org/pdf/2108.02133
- https://doorstop.readthedocs.io/en/latest/reference/item.html
- https://github.com/doorstop-dev/doorstop/issues/499
- https://github.com/strictdoc-project/strictdoc/blob/main/docs/strictdoc_01_user_guide.sdoc
- https://sphinx-needs.readthedocs.io/en/latest/directives/need.html
- https://github.com/itsallcode/openfasttrace/blob/main/doc/user_guide/use_cases/writing_a_specification.md
- https://github.com/itsallcode/openfasttrace/blob/3.0.0/doc/user_guide.md
- https://github.com/itsallcode/openfasttrace/blob/main/doc/terminology.md
- https://www.ibm.com/docs/en/SSUVLZ_7.0.2/pdf/doorsnext_master_702.pdf
- https://help.jamasoftware.com/ah/en/manage-content/coverage-and-traceability/relationships.html
- https://webthesis.biblio.polito.it/38117/1/tesi.pdf (Polarion, not read)
- https://jazz.net/doors-general/html/1585%20-%20Should%20requirement%20be%20limited%20to%20ONE%20parent.html
- https://argondigital.com/blog/product-management/traceability-multiple-parent-requirements/
- https://lorit-consultancy.com/en/2026/10/effective-requirements-traceability-systems-engineering/
- https://github.com/sebiboga/testlink-upgraded/issues/1969
- https://patents.google.com/patent/US7877737B2/en
