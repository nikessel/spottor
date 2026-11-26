# Decision

## What it is

A decision (`AREA-DNNN`) records a choice: the ruling in one sentence, the option chosen and why,
the options rejected and why, how hard it is to undo, and what it rests on. Requirements cite the
decisions they carry out. A decision may answer a question.

## Rules for writing one

- Title it by what is decided, not by the answer: the title is shown before the answer, and the
  ruling states it ("Where the mode of code is recorded", not "A record per piece of code holds
  its mode").
- State the ruling as one sentence a reader can act on.
- Ask the question in plain words and weigh 2 to 5 options, each with its gain and its cost; reject
  every option but the one chosen, each with why (`M015 missing-context`). The option that is
  there now, or that the old way took, is one of them unless there is none, and so is every option
  that was weighed. When the options answer only part of the question, or need more than five,
  the decision asks two questions: split it.
- Cite the assumptions and reports it rests on; when they change, the decision comes back.
- When the agent decides for a human, record `on_behalf`: whom for, a grade of how sure the agent
  is that the human would have chosen the same, and one sentence on why.
- Set lock-in honestly: a format or a public name is costly or one-way, a setting is cheap.
