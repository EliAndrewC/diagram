# The share of all rounds in which the rule's part alone changed the work, held to the GM's bars (S2561, 2026-12-28)

**Under both bars, so one change in five is judged.** Of the 490 rounds before S2592, the rule's part alone found a serious fault in some 9 to 13,
about 2 to 3%, and an edge case in some 13 to 20, 3 to 4%. The bars are 5% and 20% (`PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds`).
In the 50 rounds of `rule-check` since, it found no serious fault and 4 edge cases. The lot saves some 11 to 13 M of price a day (GUESS).

## The rounds before S2592: 293 tasks, 490 rounds of a reviewer

`group.py` groups them; the arbiter's and the tool's rows are left out. "Serious" and "edge case" are S1836's: work stopped, a wrong result, something
lost, or a guard that lets through what it must refuse; and a case left out, or a saving not reached. In doubt, serious.

| blocked on | tasks | read | serious, the rule's part alone | an edge case | serious in all, by that share |
|---|---|---|---|---|---|
| the rule, a reason or "no rule" | 71 | 20 (S2565) | 2 to 3: S2348, 503 T77, in doubt S1577 | 2 to 4: S2345; S1776, S2187, a card's line; S1577 | 7 to 11 |
| attempts, one asking more of the work | 14 | all 14 | 2: S2090, S2312 | 6: S1677, S2363, S2465, S2518, S2212, 503 T70 | 2 |
| attempts, none asking more, or not said | 72 | 12 (S2565) | 0 | 0 | 0 |
| nothing | 136 | - | 0 | 0 | 0 |

- **S2090**: the README guard let a merge by where the call named the repository by `--git-dir`. **S2312**: a history cut short before its parts were staged,
  as S1237 had ruled out. Of the other six, S2074, S2173, S2236 and S2497 had the same asked by the plan's own part; S2197 and S2203 changed words.
- By tasks and not rounds it is 3 to 4%, still under.
- **S2565's 4 of 20 were changes of what was built, of any weight.** Its near 2% in the task's line divided them by all 523 rounds and left out the 14.

## The rounds since S2592: 33 tasks, 50 rounds of `rule-check`, 17 blocked

`blocks.py sonnet` prints them. All 17 were read, and for those that ask more, what the builder did next.

| what the rule's part led to | tasks |
|---|---|
| a serious fault, asked by the plan's own part as well | S2632 (a write let through), S2658 (an escape's record gone in silence) |
| an edge case, by the rule's part alone | S2625 (a sum's part with no number refused), S2635, S2665 (a card that contradicts), 532 T06 (a rule on no card) |
| names and reasons alone | S1280, S2605, S2609, S2616, S2617, S2717, 532 T10, 532 T14 |

## The landed changes judged for a rule: 212

One of 58 whose field changes or adds a rule asked more of the work, and 9 of 154 others, which S2587 lets off now. None named a harm.

## What it saves

`s2568-after/runs.py 2026-12-28T18:54:00 2026-12-29T00:45:00`: `rule-check` on Sonnet took 3.82 M of price in 49 runs on tasks before their hand-in, in 5.9 hours.
At that pace it is 15.7 M a day, and four fifths 12.5 M. By the task (0.12 M) and the 117 tasks first judged on 2026-12-28 it is 11 M. The landed changes
come on top and were not priced.

## What it does not hold

- **One reader's judgment**, from the verdict and the edits after it, checked by nobody else.
- **2 or 3 of 20 is few.** By chance alone (Wilson, 95%) it may be 3 to 36%, so the serious ones may be 4 to 28 of 490 rounds: at the top 5.6%, over the bar.
- 0 of 50 rounds on Sonnet allows up to 7%. What Sonnet lets by, S2592's second reads count.
- The draw goes by the task's number: of the four serious ones, S2090 divides by five and would be judged; S2312, S2348 and 503 T77 would have gone by.
- S2203's first verdict was not found; its report says what was asked.
