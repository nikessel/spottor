# The queue: what to ask nikessel, in what order

After the spec was written autonomously (2026-11-26), about 330 things waited for nikessel across
five lists in the spec viewer: 109 blind briefs, 35 open questions, 3 questions in a report, 73
decisions taken for nikessel and 100 suggestions. Many were the same thing twice. That was too much
(nikessel, 2026-11-27). `queue.json` replaces those lists with one ranked queue, asked in batches.
The viewer shows the next batch on its home page, and the old lists under "Everything else".

## How batches are asked

These rules come from the earlier sessions (docs/drafts/options/, and the session transcripts):

- **Four to six questions to think about in a batch.** The first batch of session 1 had 14 and took
  26 minutes to answer. Quick batches (one line each, "agree" or "object") may hold about ten.
- **Numbered, and answerable in one dictation.** nikessel answers by speech-to-text as they read, so
  every batch also has a single box for answering all of it at once ("1. B, 2. agree, ...").
  Transcription slips are corrected silently.
- **One theme per batch.** Switching between unrelated areas costs nikessel the most (F44).
- **Blind first for decisions.** A decision is shown with its context, question and options; the
  choice is shown after nikessel picks. A question shows its Suggested, as decide items do.
- **Defer is an answer.** "Not now, until <date or event>" is recorded like any other answer.
- **nikessel sets the size.** The right size changes with the day; a remark on a batch changes the
  next ones.

## How the order is chosen

What nikessel asked for on 2026-11-25: the higher the risk, the lower the agent's confidence that
nikessel agrees, and the harder to undo, the sooner it is asked; the rest is automated. Here, an
entry ranks by what an answer is worth per minute of nikessel's time:

- **How much it settles.** A rule that settles many items at once (a policy) comes before any
  single item. Batch 1 is all policies.
- **What a wrong answer costs.** Lock-in (`one_way` > `costly` > `cheap`), and how central the
  subject is: the record of modes and the file format come before command names, because a second
  project will depend on them soon.
- **How likely nikessel disagrees.** Low confidence before medium. Decisions with high or very high
  confidence (32) are not asked; they stay under "Everything else".
- **The minutes it takes.** A batch to think about costs about two minutes an entry; a quick one
  about thirty seconds.

What is left out: REVIEW-Q001 (deferred to 2027-01-25), the 32 high-confidence decisions, the 100
suggestions (the spec now holds what they became). The blind briefs are the same questions and
decisions; the queue shows a decision blind itself.

## Answers

Every pick, "agree", "object", "skip", note and dictation is saved by the viewer as a comment of
kind `answer` or `batch` in `/root/spottor-build/comments/comments.jsonl`
(`curl -s localhost:8180/api/comments`). For an answer, `target` is the item id, or
`<doc>#<heading anchor>/<n>` for a numbered question in a document; `batch` is the batch id.

The agent applies a batch's answers in the spec, then sets `"applied": "<date>"` on the batch in
`queue.json` and may reply in place (POST a comment with `author: "agent"`). It re-ranks the batches
still to come when an answer changes them. A batch with `"settled_by": "agent"` is the agent's to settle once the
batches in its `after` are applied; the viewer shows it as the agent's and does not count it as
waiting for nikessel.

## For nikessel to decide

1. **Who settles the 29 low-stakes open questions.** Batches 6 to 9 hold 29 of the 35 open
   questions in the spec. Each is a gap between a ruling and the code (the code does less, or
   other, than the ruling says), with a Suggested and a cheap fix if it turns out wrong. They were
   left to you because each touches one of your rulings. The other six are in batches 2 to 5.

   **Question:** how should these 29 be settled?
   - A. **The agent takes each Suggested for you.** Each is recorded as decided on your behalf, at
     medium confidence, with a review on 2027-01-25, and joins "Decided for you". Batches 6 to 9
     drop out. Cost: 29 changes to your rulings that you never read.
   - B. **You skim them.** Each shows on one line with its Suggested; you agree or object. Cost:
     about 20 minutes.
   - C. **Each as a full question,** like batches 2 to 5. Cost: about 70 minutes.

   **Suggested:** B. You still see every change to your rulings, at less than a third of the time of
   C. **Why you:** it decides how far the agent may change your rulings without you seeing them.

   **Answer (nikessel, 2026-11-27):** A, after batches 2 to 5. The agent re-derives each Suggested
   from those answers, settles the low-risk ones for nikessel, and asks again about any that is not
   low risk. Batches 6 to 9 are marked the agent's (`"settled_by": "agent"`) and moved to the end.
