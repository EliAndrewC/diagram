# The question list for token efficiency

Load this file when: your task's type is Token-efficiency, or you judge someone's answers for one.

Written on 2026-12-25 (S1816), after the sign-off, on the GM's word that it should be a type of task: "Is `token-efficiency` a type of task
and/or feature label? It should be, because it is the main motivation for splitting that Makefile." He has not read this page.
`make task-add` writes its questions into each new task of the type, and `make decide` and the hand-in ask for the answers.

Token efficiency is work that leaves the outcome as it was and lets a session or an agent spend fewer tokens on it
([types.md](types.md)): a file split so that one part is read, a message made shorter, a turn or an agent that is no longer needed. Work
that makes something faster is a Speed-up, and work that does both has both types. There are seven questions.
Question 7 came on 2026-12-28 (S2676), at the GM's word.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. The rules are in [answering.md](answering.md). A bar
marked GUESS has not been measured.

| # | The question | When | Any work |
|---|---|---|---|
| 1 | Whose tokens are they, and how often are they read? | before | yes |
| 2 | Need it be read at all? | before | yes |
| 3 | Has this been done already, tried, or ruled on? | before | yes |
| 4 | What did the same reads cost before, and what do they cost after? | both | yes |
| 5 | What is lost where less is read? | both | yes |
| 6 | Are the tokens gone, or spent somewhere else? | after | yes |
| 7 | Does what the launches share stand first, and is it in the cache when they start? | both | yes |

**Work of two types is not asked the same thing twice.** For a task that is a Speed-up too, question 3 here is question 4 of
[speed-ups.md](speed-ups.md): one answer serves both, and the second place names the first.

# The questions

## 1. Whose tokens are they, and how often are they read?

- **SETTLED BY**: who reads it (the coordinating session, every builder, one kind of agent), how many times on a recent ordinary day, and
  the tokens each time, counted from the transcripts or the guard log. A text that stays in a session is read again at every later turn, so
  say how many turns it stays. Then its share of all that reader spends.
- **DEEPER WHEN**: the count is a guess, comes from a quiet day, or the share is under 1% (GUESS). For the first two, count a busy day. For
  the third, say why this comes before something larger.
- **What happened**: the hooks' messages were to be made shorter, all of them. Their words were 0.7% of what was spent, and the extra turns
  that the refusals forced cost three times as much (`docs/process/audits/hook-output-cost.md`).
- **It would have caught**: that plan, before any message was reworded. The measurement did, and fifteen messages were chosen instead.

## 2. Need it be read at all?

- **SETTLED BY**: one sentence on what the reader does with it, and one on what would go wrong if it never came: whether a program could do
  that part, an index or a search name the place, or the thing be said once and not each time.
- **DEEPER WHEN**: nothing would go wrong, or the reader acts on it less than one time in twenty (GUESS). Then the task is to stop it, and
  not to shorten it.
- **What happened**: a notice of 489 tokens was shown 109 times a day, and the next turn acted on it 1.4% of the time (S139).
- **It would have caught**: that notice, when it was written.

## 3. Has this been done already, tried, or ruled on?

- **SETTLED BY**: one search of the GM's rulings, the reviewer notes and `docs/process/audits/` (the options turned down are its
  `declined` pages): the words searched for and what they found.
- **DEEPER WHEN**: the search finds the same idea, turned down or taken back. Then read that entry whole, its `falsifier` line first, and
  say what is different now. If nothing is, stop.

## 4. What did the same reads cost before, and what do they cost after?

- **SETTLED BY**: before, a set of real past reads (which commands, by whom, on which days) and what they cost, by a command that is written
  down. After, the same reads made on the new form, by the same command, every new part and index counted with them. For a file that is
  split: the whole read, the search and the listing are each a read of their own.
- **DEEPER WHEN**: the reads after are not those before, or less than half of what was expected came (GUESS). Then make the same reads
  again, or say what the readers do in place of them. If neither can be had, say the saving was not shown.

## 5. What is lost where less is read?

- **SETTLED BY**: before, what the shorter form leaves out, and which reader needed it at least once; and one thing beside the tokens that must
  not get worse, minutes or faults let through say, with its figure now (`NO_SINGLE_MEASURE_IS_THE_AIM.second_thing_named`). After, that
  figure again, and one past case that the long form got right, tried on the short one.
- **DEEPER WHEN**: a reader needed what is left out, or the past case goes wrong. Then say where that reader now finds it, and that
  something sends them there. If nothing does, put it back.
- **What happened**: a builder may read only so much of a file in one call, to save tokens. The bar then refused the very rules that every
  builder is told to read whole (S1506).
- **It would have caught**: that refusal, had one builder's start been tried under the bar.
- **From**: S1506. Answers RN-134.

## 6. Are the tokens gone, or spent somewhere else?

- **SETTLED BY**: the reader's whole beside the part that shrank: the turns, the further reads and the agents started, before and after, over
  like work. Then where the figures and the decision are written, and the date someone looks again.
- **DEEPER WHEN**: the part shrank and the whole did not, or there is a turn, a read or an agent more. Then count that too, and take it off
  the saving. If nothing is left, take the change back.

## 7. Does what the launches share stand first, and is it in the cache when they start?

- **SETTLED BY**: where the work changes neither what an agent or a session opens with nor how it is started, that, in one sentence. Else: what
  its launches share; whether anything that changes (a date, a path, a count, a tree) stands before it; whether several start at once, and if
  so what holds the rest for the first (`AGENT_SHARED_PROMPT_IN_FILE.first_of_a_wave_alone`); and the tokens the first call read from the cache
  and wrote to it, before the work and after.
- **DEEPER WHEN**: the first call reads less than the launches share, or writes again what an earlier one wrote. Then find which it is, a cache
  that ran out, a text that differs or launches at one time, with `firstcalls.py` in
  `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/s2676-cold-starts/`, and mend that one.
- **What happened**: trials of the check agents were started several in one second, and each wrote the same opening of up to 12,600 tokens (S2676).
- **It would have caught**: those trials, when their scripts were written.
