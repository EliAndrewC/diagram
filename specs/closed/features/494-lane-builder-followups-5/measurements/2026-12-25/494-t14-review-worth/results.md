# Is the plan review worth its cost? (494 T14, 2026-12-25)

The GM asked on 2026-12-17 whether the plan reviewer needs a small tweak or should be ripped out. This covers every plan review since
2026-12-01, and the batch review that ran in its place until 2026-12-09. No source was changed.

## The answer

**Keep the plan review, for every kind of task. Make two small changes, filed as S131 and S132.**

- **It changes what gets built.** 212 of 1,533 reviews blocked the plan (14%). After 102 of the 180 blocks that could be followed, the
  builder edited source before asking again.
- **Nothing later would have caught those.** In 40 blocks read by hand, none was about wording or format, and
  38 were about what the work left out, put off or decided against the GM's words. Lint, tests and coverage check the work the builder chose to do, not the part left out.
- **It is cheap.** Builders spend 2.3% of their time waiting on it, and it uses 1.5% of the tokens.
- **No kind of task is safe to exempt.** Every kind is still blocked at least 9% of the time.

| what we could do | saves | costs |
|---|---|---|
| drop the review | 19 h of builders' waiting and 108 M tokens in 7 days | 185 blocks in those 7 days, over half of them changing source |
| drop it for the least-blocked kinds (docs, local, speed) | 15.9 of the 30.7 h | 80 of the 212 blocks, 49 of them changing source |
| drop second reviews | 5.1 of the 30.7 h | 32 of the 212 blocks |
| ask about left-out cases first (S131) | up to 173 first-round blocks in 13 days | one more line in every plan section |
| send a third round to the reviewer, not the arbiter (S132) | about half of 14.3 M tokens in 13 days | more third rounds blocked |

The first three rows are declined. The hours are time a builder waits.

## What the blocks were about

40 of the 212 blocks, drawn at random and read by hand (`sample.tsv`):

| what blocked | blocks |
|---|---|
| a case, form or part of the task left out, or an exemption drawn too wide | 30 |
| a defect found and put off, or its follow-up ordered too late | 5 |
| the GM's own words or figure overridden by the session's | 3 |
| tests or figures that do not add up | 2 |
| wording or format | 0 |

- **After them:** 18 led to a source edit before the next review, 3 to a filed task, 15 to a change of the plan's text alone, and 4 could not be followed.
- **Would a later stage have caught it?** For 39, no: no check compares the work with what was asked. The other, 491 T17, was a count of
  kept tests that did not add up, which a check might have found. This is a judgment from the review's text, not a test.
- **The plan is often reviewed after the code.** In 776 of 1,062 builders, source was written before the first review. So a block usually means rework.

## By kind and by round

| | reviews | blocked | source changed | hours |
|---|---|---|---|---|
| mechanism | 170 | 42 (25%) | 19 | 4.4 |
| structural | 73 | 15 (21%) | 4 | 2.3 |
| local | 573 | 61 (11%) | 44 | 11.8 |
| speed | 113 | 12 (11%) | 4 | 2.3 |
| docs, tooling | 64 | 6 (9%) | 1 | 1.4 |
| docs, map | 11 | 1 (9%) | not followed | 0.5 |
| no kind found | 529 | 75 (14%) | 38 | 8.2 |
| first round | 1,240 | 173 (14%) | 92 | 24.4 |
| second round | 250 | 32 (13%) | 16 | 5.1 |
| third round or later | 43 | 7 (16%) | 2 | 1.2 |

"Source changed" here is the looser count, 110 in all; the stricter one is 102. Of the 20 sampled blocks the looser one counts, 2 were wrong.

**The round arbiter.** From the third round a plan goes to the arbiter. It ruled on 68 and accepted 67. Reviews that did run at the
third round or later blocked 7 of 43, but 5 of those 7 were asked by the session's own agents, so the two groups are not alike. An arbiter pass costs 0.22 M tokens, a plan review 0.11 M.

**The tweak the GM suggested**, his own words where they are meant to be and are not. In 77 of the 1,533 reviews (5%) the reviewer's reply
says the request held none of his words on the task, and it judged by the session's task line instead. That is a floor: a reply that does
not say so is not counted. 28 of the 77 were blocked. Some of those tasks never came from him, and how many was not counted. No task is
filed for it: `make decide` already refuses a task line that quotes him with words the request lacks, as it did for this task.

## The batch review, off since 2026-12-09

The review of a whole batch at promotion made 351 findings over 1,022 changes from 12-01 to 12-09.

| class | findings | fixed before main | filed as a task | the fault had already happened |
|---|---|---|---|---|
| edge case | 212 | 36 | 130 | 31 |
| wording | 77 | 46 | 0 | 48 |
| scope | 38 | 17 | 10 | 24 |
| the mechanism redone | 18 | 9 | 2 | 10 |
| an interface others use | 6 | 2 | 1 | 4 |
| all | 351 | 110 | 143 | 117 |

It cost 20.7 h and 350 M tokens over 337 passes, its fix-up checks included: 1.4 M tokens for each finding fixed or filed. The plan review
costs 1.6 M for each block that changed source. The two find different things: this one mostly edge cases in the code, the plan review
mostly parts left out. These figures give no reason to turn it back on.

## Cost

| | passes | hours | median | tokens |
|---|---|---|---|---|
| plan reviews in the ledger, since 12-01 | 2,050 | 41.0 | 45 s | 220 M |
| of these, since 12-19 | 1,222 | 19.0 | 41 s | 108 M |

- **Builders' time:** 1,063 builders worked 993 h. 23.2 h of it was waiting on the review.
- **After a block:** the next review came a median 428 s later, 26.9 h over 135 blocks. That holds the fix and its checks, so it is the most the rework can be.
- **Writing the plan section:** at least 7.6 h. Thinking time before the writing is not in it.

## Limits

- **What the review misses was not measured.** Whether the trial of reviewing at the builder pays overall is for its check-ins, 492 T07 and T08, both overdue.
- An edit after a block is not proof that the block caused it.
- Transcripts are kept from 2026-12-12 on, 1,533 against the ledger's 2,050 reviews. The tables by kind and round rest on them; the cost table on the ledger.
- 32 blocks were asked for by the session's agents and not followed. 7 verdicts could not be read. "No kind found" is a third of the reviews.

## How it was measured

    python3 docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-18/489-t82-task-reviews/audit.py 2026-12-08T00:00:00Z 2026-12-25T08:00:00Z <dir>   # 3 to 4 min
    python3 figures.py <dir> 40 <sample file>     # by kind and round, builders' time, the sample
    python3 builders.py <dir>                     # the stricter count of source edits, plan writing
    python3 words.py <dir>                        # replies saying the request held none of the GM's words
    python3 arbiter.py                            # the arbiter's cost
    python3 ledger.py /diagram/.git/l7r-lane      # the ledger, the batch findings, the arbiter's rulings

Run from a tree's root, each script by its path here; each one's output is the `.txt` of its name.
