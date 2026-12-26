# Where a change under ten code lines spends its time (S1831, 2026-12-25)

The aim is about three minutes from start to staging: the GM, the evening of 2026-12-25, on the ten minutes first aimed at, "10 minutes is a
lot!" (told by the coordinating session). Twelve changes were read call by call from their builders' transcripts (`reds.py`), 42 were counted
(`rounds.py`, `parts.py`: every hand-in under ten code lines from 2026-12-24T05Z to 12-26T03:46Z), and refusals were counted over 614 builders
from 2026-12-25T05Z to about 12-26T04Z (`refusals.py`, `moved.py`).

## How long they took

From the take of the tree to the hand-in, which reaches staging at once (`hand_ins.py`):

| changes | median, minutes |
|---|---|
| the twelve read call by call, named in `reds.py` | 17.9 |
| the 29 timed under ten code lines, 2026-12-25T05Z to 12-26T03:46Z | 21.6 |
| the 12 timed under five, the same hours | 21.4 |

S1831 was filed with 21 to 22 as the twelve's own figure; it is that of the other two groups.

## What the change itself needs

| step | aimed at (GUESS) | median of the twelve, by an automatic labeling of the calls |
|---|---|---|
| read the place, find the cause | 0.5 min | 1.4 |
| write the change and its test | 0.5 | 1.2 |
| compile and run the covering tests once | 1 | 2.0 (compile 1.0, tests and checks 1.0) |
| hand in | 0.5 | 0.9 |

## Whether each other step changed the outcome

| step | in the twelve | over more | changed an outcome? |
|---|---|---|---|
| `make builder-checks` red because documents moved while it ran | S13, T29 | 69 reds; 254 min in all to each builder's next green, 1.7 at the median (64 of them had one) | no: the code tested was the code handed in |
| `make decide` refusing the section | every one but S1554 and S1182, whose refusals came from `plan-delta` | 689 in 446 of 614 builders; 454 name a count with no label, 242 a figure | not in the refusals read |
| `make plan-delta F=standalone` refusing | S1769, S1554, S1182, S1069, S107, S13 | 82 that name a file: 45 name other tasks' files alone | no |
| a second review round | S1770, S1588, S1606, S1650 | 42 small changes: 10 with a BLOCKED reply | S1606's found a second loop with the same fault; S1770's and S1650's corrected answers alone, and S1588's followed a CLEAR, for three corrections to figures and words; 7 of the 10 edited code after it, which is not proof that it was the cause |
| the hand-in refused for an unanswered question | T29, 4 min | 18 followed to their hand-in: 1.7 min at the median, 50 in all | not in T29 |
| timing old code against new | S1728, 64 min | - | no: its test had counted the work gone |
| repairing a suite red at the base | T29, about 25 min | - | yes, though not for its own change |
| reading the builders' rules | all | 30,786 characters and 2.8 min to the first edit, medians of 42 | not measured |

## What was done, and what is left

- **Done here**: a green stands where only documents moved, and the checks that compile nothing are asked again in the same run.
- **Filed**: `plan-delta` on the held task alone (S1835), the review beside the work and not waited for (S1836), no timing where a count
  shows the work gone (S1837), no question answers and no labels (S1839), one short page to start from (S1840).

## Limits

- The minutes to the next green include whatever else the builder did meanwhile, so 254 is the most this fix can save.
- "Code edited after" a BLOCKED reply is found by pattern, and three of the reviews were read in full.
- `hand_ins.py` writes the list the others read, to `/tmp`; `reds.py` names its twelve transcripts by hand.
