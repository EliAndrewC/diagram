# Where the line for no plan review lies, each change by its own size (S1978, 2026-12-27)

The GM, 2026-12-26: "we also should not presume that we are checking in 50-line buckets [...] it could also be that we could increase it
further, and then maybe it is 125 lines is still under 5%". His bars: serious faults in 5% of the reviews, edge cases in 20%.

## The answer

**The limit does not go up, and the data cannot tell 100 from 75.** A change of about 100 lines is where the share of serious faults reaches
5%. At 125 it is past it. The edge cases never decide: they reach 20% only from about 340 lines on.

| what is read | serious reaches 5% at | drawn again 2,000 times, 95% of the draws |
|---|---|---|
| at a size, smooth curve (two widths) | 97 and 84 lines | 3 to 164 |
| at a size, logistic line | 112 | 38 to 373 |
| at a size, steps that never fall | 89 | 49 to 193 |
| the same four, each blocked change at its size when the block came | 74, 60, 91, 80 | 1 to 755 |
| **under** the limit, all changes below it together | 483 (307 at the size of the block) | 190 up, and in 41% of the draws never |

- **The last row is the trap the GM's question avoids.** Many small changes with few faults hide a bad stretch above them: under 300 lines
  the share is 4.2%, while at 300 lines it is 8.7%.
- **The largest limit that stays under both bars by both shares** is about 90 lines at the sizes handed in, and about 75 at the sizes the
  changes had when they were blocked. Both ranges hold 100.
- **125 lines**: 6.5% serious at that size by the smooth curve (4 to 9), 5.2% by the logistic line (4 to 7); 7.5% and 5.3% at the sizes of the
  block. No reading puts it under 5%.
- **50 to 99 lines apart**, as S1972 asked: 6 serious of 216 (2.8%) and 22 edge cases (10%) as handed in; 4.8% and 11% at the sizes of the
  block. Just under the bar. Its upper part is the weak one: 75 to 99 lines, 4 of 91 as handed in, about 8 of 92 at the sizes of the block.
- **Facts, not the limit**: the smallest change with a serious fault had 4 lines. The largest with none had 48,994.

The whole table by size is in `curve.txt`.

## How much a change grows after a block

S1836 had to assume it, and took a half. **Measured, a change blocked for a serious fault already held 85% of its final lines when the block
came** (the middle of 30; the mean 80%), one blocked for an edge case 94% (60), one for paperwork all of them (24).

`growth.py` looks for each code line of the commit in what its builder had typed before the block and after. Only blocks sent after a check of
the whole tree count, since many reviews are sent before the work is written. Of the 259 blocks, 178 were; 126 of these had seven lines in
ten found. 12 of the 126 are left out: most of their lines came after the block, so the change was still unwritten or was written anew. The
other 145 blocks take a share drawn from their own class.

## What was found later

From 2026-12-26T05:40Z on a small change has no review. `make bug-origins`, run to 12-28T03:10Z, says which change brought each bug that was
mended. Counted here: a bug mended within 24 hours of the hand-in, for changes handed in from 12-25T00:00Z to 12-27T03:10Z.

| code lines | when | review | changes | brought a bug | taken out of `staging` as red |
|---|---|---|---|---|---|
| under 100 | before the line | reviewed | 129 | 12 (9%) | 2 |
| under 100 | since | none, small change | 212 | 5 (2%; 1% to 5%) | 1 |
| 100 and more | before the line | reviewed | 127 | 35 (28%) | 3 |
| 100 and more | since | reviewed | 61 | 22 (36%) | 3 |

- **No sign that leaving the review out let more through.** The larger changes, reviewed all along, brought no fewer bugs since, so the fall
  under 100 lines is no quieter day. With every change under 100 lines counted, whatever its review, it is 13 of 172 before and 11 of 257
  since, which chance alone could make (p 0.20): the sure reading is "not more", not "fewer".
- **The five, as the index gives them**: three left out the same mark in a record (S1265, S1309, S1310), one filed a task twice (S1312), one gave a wrong
  figure in a measuring script (S1749). None stopped work or lost anything. All five are under 50 lines.
- **The one taken out as red** is S2037, of 93 lines. Of the 49 unreviewed changes of 50 to 99 lines none brought a bug mended within the day.

## The sample to be reviewed after landing: not taken yet

To tell a true share of 2% from the bar of 5% takes **260** changes, and 340 where it is 2.3%, the share found under 100 lines (95% sure, four
chances in five of seeing it). 244 under 100 lines had been handed in without review by 12-28T03:50Z, 60 of them of 50 to 99 lines. A smaller sample would
settle nothing: 30 with no fault still allow 10%. A builder may send no reviewers either. So it waits for the second reading, S2260.

`make how-sure` was asked first and cannot size it: it compares middle values, and the middle of a list of yes and no is 0 on both
sides, so it calls 57 of 188 and 5 of 212 THE SAME. The sizes above are exact binomial sums; the tool's fault is filed as S2262.

## How to get the figures again

1. The 1,196 reviews, their sizes and classes: `docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-26/s1836-review-by-size/`. Its
   `hand_ins.py`, `join.py` and `classes.py` make `<dir>`, kept at `l7r-tmp-kept/top/standalone-s1836-m/` of the shared git directory.
2. `growth.py <dir> <growth.json>` (as a table: `growth.tsv`), then `curve.py <dir> <growth.json>`: `curve.txt`. It needs numpy.
3. `make bug-origins`, `hand_ins.py` with its window moved, `later.py <hand-ins before> <hand-ins since> <later.json>`, then
   `later_show.py <later.json> 2026-12-27T03:10`: `later.txt`. Each change stands in `later.tsv`.

## Limits

- The classes are S1836's: one reader, from about 800 characters of each reply. 62 serious faults are few, and the wide ranges come from that.
- The growth of 145 blocks is drawn from the others. One in three code lines looked for was not found as typed (a formatter breaks lines).
- A day is a short time for a bug to be found. The reader behind `make bug-origins` is a small model that is sometimes wrong, and it could name no
  change for 63 of the 274 bugs read in this run.
- An unreviewed change is one whose builder called it small, so the kinds of work on the two sides may differ.
- Sizes count `.rs` and `.sh` lines alone, as S1836 did; the hand-in's own count takes every file that lands code.
