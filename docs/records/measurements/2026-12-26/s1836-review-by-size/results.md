# What the plan review finds, by the size of the change (S1836, 2026-12-26)

The GM asked how large a change has to be before its plan review finds something often enough, and set the bar: serious faults in 5% or
more of the reviews keep it, edge cases alone in 20% or more ("I'd put minor edge cases at a 20% threshold", 2026-12-26T05:00Z).

## The answer

**A change under 50 code lines owes no plan review.** Its reviews found a serious fault in 2% and an edge case in 5%, far under both bars,
and no place in the code is an exception: in the guards, the runner and the git and landing code the two are 2% and 6%.

| code lines | reviews | serious | edge case | paperwork alone |
|---|---|---|---|---|
| 1-4 | 50 | 1 (2%) | 0 | 1 |
| 5-9 | 50 | 1 (2%) | 2 (4%) | 3 |
| 10-24 | 119 | 1 (1%) | 7 (6%) | 6 |
| 25-49 | 141 | 4 (3%) | 10 (7%) | 5 |
| **under 50** | **360** | **7 (2%)** | **19 (5%)** | **15** |
| 50-99 | 216 | 6 (3%) | 22 (10%) | 9 |
| 100 and more | 620 | 49 (8%) | 100 (16%) | 32 |
| all | 1,196 | 62 (5%) | 141 (12%) | 56 |

- **Why 50 and not 100.** From 50 to 99 lines the reviews are under both bars as counted, but a change grows when its review finds
  something: the size at the hand-in is more than what the reviewer was sent. With every change that was blocked and then edited taken at
  half its lines, 50 to 99 goes to 7% serious, over the bar, and under 50 stays at 2% and 9%. At a quarter, under 50 stands at 5% and 12%,
  on the bar itself. How much they really grew was not measured.
- **By place**, under 50 lines: guards, runner, git and landing code 5 serious and 15 edge cases of 257; the rest 2 and 4 of 103. The two
  bands under ten lines hold 29 and 21 reviews a place, too few to be read alone.
- **What it saves**: 540 reviews of changes under 50 lines in 8 days (the 360, and 180 of changes to tests alone, 7 of them
  blocked): 422 minutes of builders' waiting and 54 M tokens. On 2026-12-25 alone it was 226 reviews.
- **What it gives up**: about one serious fault a day and two or three edge cases, by the 8 days' 7 and 19.

## How it was measured

1. `hand_ins.py`: each hand-in from 2026-12-18T05Z to 12-26T05Z (1,712), with its code lines: the larger of lines added and lines taken
   out in `.rs` and `.sh` files, with tests, comments and blank lines left out.
2. `audit.py` of `docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-18/489-t82-task-reviews/`: every plan review of those days (1,612).
3. `join.py`: a review belongs to the hand-in of the tree it was sent from, between that tree's take and its hand-in: 1,445 joined, 1,196 of
   them of a change with code. It writes the 259 blocked replies out in a shuffled order.
4. `show2.py`: each reply was read by S1836's builder, who wrote none of the changes, with its size not shown. `classes.py` holds the class
   given, written before the sizes were looked at; `blocks.tsv` sets the two side by side.
5. `rates.py`: the tables; its output is `rates.txt`, and after it that of `costs.py`: the minutes and tokens. Its busiest day is an Eastern one.

The classes: **serious** - work stopped, a wrong result, something lost, or a guard or gate that lets through what it must refuse;
**edge case** - a case or part of the task left out, a saving not reached, a fault found and not filed; **paperwork alone** - an answer, a
figure, a missing record or test-first run. In doubt between the first two a block was put with the serious, which keeps the review longer.

## Limits

- One reader classed them, from about 800 characters of each reply.
- A review that passed what was wrong is not seen here.
- 12 reviews' verdicts could not be read, and count as finding nothing. 167 reviews joined no hand-in and are left out.
