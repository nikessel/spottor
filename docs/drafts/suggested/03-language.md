# 03. Controlled language

How statements are written and checked. Rulings so far: spec words by default, an area's own word
only where a word is ambiguous across areas, and both sides qualified (F38); the subject is the
product's proper name or a system (session 1, Q4); "spec file" and "content file" (F26). The needs
it serves: NEED-016 (written right the first time) and NEED-017 (one reading).

## SG-LANG-01. A dictionary, a plain vocabulary, and nothing else
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: very high
- lock-in: costly
- findings: F38

Every word of a statement is a term of the spec's or an area's dictionary, a built-in word, or a
plain word of the repository's vocabulary. Terms have kinds (noun, verb, adjective, proper noun,
system) and their inflections are written once, with the term. As 0.6.0, which worked.

## SG-LANG-02. An area reads only its own words and the spec's
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F38

Ruled in batch 4 to 9: depending on an area does not bring its words in. A word defined in two
places is qualified on both sides ("git commit", "Postgres commit"), and the check refuses the bare
word in an area where a qualified form exists.

## SG-LANG-03. A spec can redefine any built-in term
- kind: decision
- area: LANG
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F48

Built-in terms are few (the kinds of item, SHALL, the EARS keywords) and a spec may give any of
them its own definition, recorded as an override, so that its statements read by its own meaning.
Grades (`confidence`, `likelihood`) become spottor's built-in terms with the IPCC meaning, since
the item model now holds them.

## SG-LANG-04. The subject of a statement
- kind: decision
- area: LANG
- triage: review
- risk: medium
- confidence: medium
- lock-in: costly
- findings: F13

A spec declares its subjects: the product, by its proper name and used with no "the" ("spottor
SHALL"), and any systems or subsystems as dictionary terms of kind system ("the index SHALL"). An
area may name the subjects it uses; a requirement's subject is checked against them. One subject
per spec is a setting a spec may turn on.

## SG-LANG-05. Statement shapes by kind
- kind: decision
- area: LANG
- triage: review
- risk: medium
- confidence: low
- lock-in: cheap
- findings: F15

Requirements keep EARS (`[WHERE|WHILE|WHEN|IF … THEN] <subject> SHALL <response>`). Needs change:
a need says why something matters to a user group, so it is written as a ruling-strength sentence
naming the group ("A developer can explain…"), not as `The tool SHALL let…`. Today's needs already
read that way in their titles. Non-goals stay `<subject> SHALL NOT…` with the inference a builder
would draw. Decisions and terms are rulings: words and length, no EARS.

This rewrites the 30 needs' statements (same meaning, same ids, F18).

## SG-LANG-06. One act per response
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A response with `and` or `or` is a warning (split it, or justify it with an allow that names the
reason). Kept from 0.6.0.

## SG-LANG-07. Length and words
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

At most 25 words per statement by default, set per spec. Modal words other than SHALL (may, must,
should, would, can, cannot) are refused in statements. A list of vague words (fast, easy, simple,
user-friendly, appropriate…) is a warning in statements. Prose (rationale, context) is checked only
for deprecated terms and normative keywords: three strictness levels, as 0.6.0.

## SG-LANG-08. A changed term brings its users back
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

Each item records the revision of every term it uses; redefining a term makes those items due
(REVIEW-D004 applied to terms). Deprecating a term makes its uses warnings with the replacement.

## SG-LANG-09. English only
- kind: non-goal
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

spottor checks English statements only. A builder adding i18n of the controlled language is
unlikely, so this is perhaps not worth a non-goal (F16); listed for you to strike.
