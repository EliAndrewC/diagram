# A builder's step judged the same in every run (S2625, 2026-12-28)

**Answer.** Fifteen steps, six runs each on Sonnet 5.6 and on Opus at medium effort: 180 verdicts, every step the same in all its twelve runs, and each
the one the key gives (`key.md`, `runs.txt`). Before, four Opus runs split on five of eight steps (S2582).

## What changed between the two

- A program weighs the figures (`worth.rs`): the faults a day times the minutes each costs, against the minutes builders wait.
- The reader is asked two questions of fact, with the row's words in its prompt: is each counted thing the fault, and was the step taken out before. It answers them before it opens a file.
- It then reads the pages, and notes what the same builder is told twice and what is for few. A note moves no verdict; those of a step it adopts are filed as a task.
- A run on the eight takes 53 s at the median on Sonnet and 32 on Opus, 58 at the most, in 3 to 5 turns, and costs $0.19 and $0.27.
  On Sonnet it reads some 59,000 tokens over its turns, 28,000 to 37,000 of them from the cache, and writes 7,100 to 9,600. Without the notes it took 12 s, in one turn of some 9,300 tokens read and 1,600 written, for $0.03 to $0.07. An Opus run of the old check on `rust format`
  and `rust comments` alone cost $0.96 to $1.11.

## The wordings tried

| wording | runs a model | what split |
|---|---|---|
| first | 1, Sonnet | `common.md` against the key: the limit in its `catches` was passed over. The steps out were told with two of the eight among them, a fault of the prompt |
| second: a limit in `catches` is looked for first | 5 | `builder-report-format.md` on Sonnet, refused in 4 of 5: other words for the same fault taken for another fault |
| third: other words, a form of it or what leads to it count as it, and a doubt is YES | 6 | nothing |
| fourth: the notes added | 6 | `fix.md`: Sonnet refused it in 6 of 6 and Opus adopted it in 6 of 6. Sonnet had read the page and argued from it, not from the row |
| fifth, kept: both answers settled before a file is opened | 6 | nothing |

The key of the eight was written before any run. Five more were written before the second wording's results were seen, and two before the third's.

## The ten steps refused so far

| step | rightly refused? | why |
|---|---|---|
| `repair.md` | yes | its count was of briefs, not of a fault. Out since (S2534) |
| `common.md` | yes, as its row was argued | a guard told of each of the 1,761 it counts |
| `common-end.md` | yes | the 325 refused filings came with the page in force. Out since (S2532) |
| `fix.md` | yes | no figure for what a fault costs, and three things said twice. Cut since (S2535) |
| `rust comments` | yes | at most 10 compiles spared in under three days, for 4 minutes a day |
| `builder-done: usage` | yes by the rule | it catches no fault. It costs 0.1 minutes a day: no harm either way |
| the plan stub's line | yes, for want of a figure | how many blocks it would save was not known. But its refusal stopped a promotion (check-4554), which it was not worth |
| `rust format` | not settled | 39 reds at 26 s are 17 minutes a day, against 8 by its row and 24.7 by one reader's timing. S2501 has it |
| `builder-report-format.md` | not settled | 5 silent reports in 40 are real; what one costs was never counted |
| `brief` | no | the round arbiter adopted it over two readers, on FR-005 |

## `light.md`, which Opus adopted and Sonnet refused

S2582 took Opus's word as the right one. By the question put here it is the other: the 62 tasks its row counts were turned back by their builder, as the page asks, so
they are no case of its fault, and the row counts none. Both models refuse it now, in 12 of 12 runs. Its standing `adopt` stays till the row asks more, since no old verdict is
changed here: it costs 0.4 to 2.3 minutes a day. Its row then has to count a light tree's builder that wrote code or handed in documents alone.

Of the ten above: seven rightly, one wrongly, two that the figures of the day do not settle.

## How far to trust it

- **The words of `faults.what` for the eight are this task's**, taken from what each row's `seen` said. A row whose author words it otherwise is another case.
- **All six runs of a leg read one prompt.** Agreement in 12 of 12 leaves room for a split now and then: up to some 22% of runs on one step, by the 95% bound; over all 180, under 2%.
- **The reader's steady answer is not the whole verdict.** It adopts `common-end.md` in 12 of 12 runs, whose counted faults came with the page in force. The row did not say so.
  A row says it now (`when`), and the program refuses such a one before any reader is asked. An author who says `caught` of such faults is not found out.
- **The figures are the author's.** The program sees that the file named holds them, not who counted them.
- **The notes are not counted alike**: each run named some on each of the five long or narrow pages, but from 1 to 8 on `builder-report-format.md`, say. So they file a task and move no verdict.
- **A wait the author left out** is no longer looked for before landing. The day's telling measures it the day after (`day_told`).

## Again

`python3 -I prompt.py <the list at a92706e287> rows.json a92706e287 > <prompt>`, then `bash trial.sh <prompt> <folder> sonnet|opus <n>`; the same with `held-out.json` and the list as it stands.
