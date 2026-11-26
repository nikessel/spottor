# Blind briefs

Each brief here is one choice the agent made, or a point the review pass left open, written so
that nikessel decides it before seeing what spottor does. A brief gives the context, the question
and the options; only its `### Chosen` part says which option spottor took, why, and the code and
tests that do it.

| File | Briefs | What they are |
| --- | --- | --- |
| `01-automation.md` | 6 | the automation decisions the agent was least sure of |
| `02-other-decisions.md` | 7 | the other decisions with low confidence, or medium and hard to undo |
| `03-rulings-a.md`, `04-rulings-b.md` | 13 | the rulings the review pass left open (`least-confident.md`) |
| `05-format.md` | 7 | the format changes the review pass left open |

## Reading them blind

The spec viewer's `/review` page shows one brief at a time with its `### Chosen` part hidden, and
the ids above it shown as plain text, since an id's title or preview gives the answer
away. Pick an option (or write your own), then reveal and compare. Picks and notes stay in the
browser; "Copy my answers" gives them as markdown to paste back to the agent. Reading these files
directly shows the answer under each brief.

## The format

```
## RV-<ID>. <Title: names the subject, never the answer>
- about: <ids the brief reviews>
- group: decision | ruling | format
- confidence: low | medium | high      (when recorded)
- lock-in: cheap | costly | one-way    (when recorded)
- risk: low | medium | high | critical (when recorded)

### Context      150 to 400 words: what the terms mean, what is at stake, a concrete case
### Question     one sentence
### Options      - **A. Name.** what it means in practice. **Gain:** ... **Cost:** ...
### Chosen       - chosen: <letter>, then what spottor does and why,
                 - code: `<selector>`, ...  and  - tests: `<selector>`, ...
```

`<ID>` is the decision's id (`RV-AUTO-D009`); a ruling or format change with no decision of its
own is `RV-RULE-NN` or `RV-FMT-NN`. Nothing above `### Chosen` hints at the answer, every option
is argued at its best with its real cost, and the chosen letters are spread (A 10, B 8, C 12, D 3).

These are drafts for the review, not spec: the decisions and rulings they cover live in the spec
and in `least-confident.md`.
