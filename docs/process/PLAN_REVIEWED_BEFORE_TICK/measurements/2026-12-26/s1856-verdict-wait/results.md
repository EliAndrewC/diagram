# Whether a hand-in should wait for its plan review's verdict (S1856, 2026-12-26)

S1856 asked that a change of 50 code lines or more be handed in without its verdict, a BLOCKED one becoming the repair of that change.

## The answer

**Declined: the hand-in goes on waiting.** Not waiting saves at most 60 minutes of builders' time a day and turns about 25 verdicts a day
into repairs, each of which needs a new builder.

| | since the review runs beside the work (12-23T20Z to 12-26T05Z) | 12-18T05Z to 12-26T05Z |
|---|---|---|
| reviews, of hand-ins | 480 of 295 | 836 of 562 |
| verdicts a builder waited for | 175 | 322 |
| that wait, a day | 60 min | 44 min |
| that wait, a hand-in | 29 s | 38 s |
| BLOCKED, of the verdicts waited for | 60 (34%), 25.3 a day | 94 (29%), 11.8 a day |
| wait saved for each of those blocks | 2.4 min | 3.8 min |
| its own builder's mend, block to next review, median | 3.1 min | 4.8 min |

- **Where it would pay.** Only if a new builder mended a block in under 5.5 minutes, the 3.1 its own builder takes and the 2.4 saved.
  Or, a new builder taking the 21.9 minutes below, if under 4% of the verdicts waited for were BLOCKED: 49 s saved for each verdict against
  18.8 minutes more for each block.
- **What a new builder takes**, from its tree to its hand-in, since 12-23T20Z: 21.9 minutes at the median for a change under ten code lines
  and 9.4 for the quickest tenth; for work with no code 12.9 and 5.6. No repair of this sort exists to be timed, so these stand for it. At
  21.9 minutes the 25 repairs cost about 475 minutes a day more than their own builders' mends, against the 60 saved.
- **Everything behind waits too.** `develop` must not take a change ruled BLOCKED, and a promotion stops short of a change that waits for its
  repair, so each block would hold every later hand-in for as long as the repair takes.
- **The builder handing in first and reading the verdict after** saves no builder's time: it waits as long, after the hand-in and not before.

## How it was measured

`verdict_wait.py`, its output in `verdict_wait.txt`, over the plan reviews and hand-ins that S1836 took from the transcripts and the pool's
log (`docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-26/s1836-review-by-size/`: `hand_ins.py`, and the `audit.py` it names). A review belongs to the
hand-in of the tree it was sent from. The wait runs from the end of the builder's last call that was work to the verdict, counted where it is
over 5 s; `make wait-reply`, a sleep and the dispatch itself are no work.

## Limits

- The wait is the most it can be: a builder thinking or writing meanwhile is counted as waiting.
- It holds no minutes for checks run again after a late verdict, which not waiting would not take away for a change that is mended.
- Reviews of changes under 50 lines, which owe none since S1836, are left out.
