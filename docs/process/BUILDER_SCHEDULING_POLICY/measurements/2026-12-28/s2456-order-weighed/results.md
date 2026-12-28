# What order of the queue would have served us (S2456, 2026-12-28)

**The answer.** The smallest order that did well is five classes, each by task number, with no sum and no knob:

1. `[blocking]` work, then what the GM names, as now.
2. Bugs that have happened and lost work or gave a wrong result nobody was told of.
3. Every task that says it saves time, whatever its kind and whatever the size it says.
4. Every other bug that has happened.
5. The rest, theoretical bugs among them.

A filing that names a cost in minutes is asked whether its work would save them, whatever its kind; S2277 and S2278 were not.
In the replay a task that saves time also went first within classes 1 and 2. By number alone there, the reader found, the minutes lost are the same and
serious bugs wait 5 tasks at the middle, not 4.

Left out: the size of the saving, the cost of the task, its age, its type and its tokens.

**What it is worth.** In the replay it loses 59 to 165 builders' minutes to waiting for 100 tasks finished, where the order that stands loses 156 to 275.
That is about 1 minute a task finished, some 3% of what builders worked in the window. It is worth building small, and not worth building large.

## 1. The goal

Written before any replay, in `goal.md`, with its bar for a part. **G1**: a task's saving for one task finished, times the tasks finished
while it waited, summed, for 100 tasks finished. An order moves only when a saving begins, so this is all that it can change in minutes.
**G2**: how long a bug that harms unseen waits, in tasks finished, since minutes do not show it.

## 2. What the order cost us

The population: 1,318 standalone tasks open between 2026-12-25T22:00Z and 2026-12-28T14:34Z, 785 of all standalone tasks being finished in
that time. Tasks of features, 2026-12-23 to 25, are left out: standalone files begin on the 25th, 663 of them filed in one commit, so an
earlier filing time is not in the record. Kinds on hold (the map, research) are left out where they never started.

| group | tasks | middle wait, in tasks finished | never started | builders' minutes spent |
|---|---|---|---|---|
| `[blocking]` | 24 | 2 | 0 | 559 |
| saving of 20 min/day or more | 71 | 3 | 3 | 4,175 |
| saving under 20 | 66 | 8 | 15 | 2,029 |
| bug, lost work or a wrong result unseen | 36 | 282 | 7 | 809 |
| bug, cost time | 375 | 262 | 40 | 9,528 |
| bug, small or theoretical | 93 | 300 | 12 | 2,036 |
| the rest | 695 | 615 | 450 | 8,612 |

The groups overlap, so the columns are not to be added. Bugs were sorted by a program that is often wrong (section 4).

- **1,604 builders' minutes lost to waiting** in the window, by the savings as said; 204 for 100 tasks finished. Two tasks hold 28% of it: S2278
  (249) and S2277 (205), which waited 151 tasks with no saving written on them. Next S1820 148, S972 131, S1749 111, S2261 100, S2226 51.
- **Tokens**: a builder at work uses 0.2 million a minute (`replay.py`'s 0.202), so at most 320 million. An upper bound: a builder that
  waits uses few, and S2278's minutes are waiting.
- **The order was not kept to.** The rules that stand, replayed, lose 134 where 204 was lost. What came between them (run lists, holds, trees
  that could not take a task) is not told apart here.

## 3. The orders, replayed

`replay.py` gives out the same builder minutes at the same times, light and Rust trees apart, each task costing what it really cost (the middle of its
kind where it was not done). An order sees only what the filing said. For S2277, S2278, S2274, S2275, S2409 and S2417 the saving was read
from the minutes in their text by hand, afterwards, as an ask at filing would have got it.

A replay that scores an order by the figure it sorts by flatters it. So the score draws each task's true saving from the 33 pairs of section 4, and keeps S2277
and S2278 as counted. First the savings alone (`truth.txt`), minutes lost for 100 tasks finished, with the 90% range of the difference:

| order | minutes lost | against the order that stands |
|---|---|---|
| the order that stands | 157 | |
| what happened | 221 | +40% (+11 to +89) |
| the number alone, oldest first | 615 | +298% (+174 to +534) |
| by chance | 415 | +165% (+82 to +321) |
| the largest saving, divided by cost | 57 | -63% (-76 to -40) |
| the same, on savings in the header alone | 117 | -25% (-45 to -10) |
| the same, without the six read from their text | 55 of 94 | -41% (-57 to -23) |

**That table leaves the bugs out**, since no bug says what it costs. If each bug that happened costs 3 minutes a day, savings first with bugs last
does no better than today (+19%, -13 to +64), and at 5 it is worse (+49%, +13 to +93). So a bug that happened needs a class of its own.

Then the answer whole, with parts taken off it or added to it (`final.txt`), at what a bug is taken truly to cost, in minutes a day. The last column
takes the size said to tell nothing at all. `goal.md` said that each part would be added alone to the simplest order. That was done for the
parts that are in (the second group); the parts that are out were added to the whole.

| part | 0 | 1 | 5 | 1, size tells nothing | ruling |
|---|---|---|---|---|---|
| the answer, minutes lost | 59 | 80 | 165 | 81 | |
| the order that stands | +159% | +117% | +63% | +82% | |
| without a saving asked of all | +94% | +69% | +34% | +9% | in |
| of the six, S2277 and S2278 alone asked | +5% | +3% | +2% | +4% | these two are nearly all of it |
| without a class for bugs that happened | 0% | +56% | +133% | +55% | in |
| without serious bugs first | -7% | -5% | -1% | -6% | in, by G2: they wait 4 tasks and not 98, 51 at the longest and not 231 |
| with theoretical bugs counted as bugs | 0% | +6% | +14% | +6% | short of the bar but at 5; in on the GM's word (9:35 AM ET), at no cost |
| without the GM's names first | -13% | -14% | -16% | -16% | in, by their word; this is its price |
| savings in two bands, at 60 | -1% | 0% | 0% | +2% | out |
| savings in three bands, at 20 and 60 | +2% | +1% | +1% | +4% | out |
| the saving said exactly | +58% | +39% | +14% | +62% | out: a small saving said falls behind the bugs, though it came out as large |
| divided by the task's cost | 0% | 0% | -1% | 0% | out |
| age, 1 minute a day for 100 tasks waited | +1% | +7% | +14% | +6% | out |
| age, 20 | +396% | +317% | +213% | +264% | out |
| measurements raised | 0% | +3% | +6% | +3% | out |
| bugs that cost tokens raised | 0% | 0% | 0% | 0% | out |

| added alone to savings first | 0 | 1 | 5 |
|---|---|---|---|
| savings first, then the number: minutes lost | 46 | 114 | 385 |
| and the GM's names | 56 | 125 | 401 |
| and serious bugs | 52 | 115 | 371 |
| and a class for bugs that happened | 45 | 63 | 134 |

The whole 90% range against the order that stands lies above 0 in all four columns (+51 to +306, +47 to +223, +27 to +115, +33 to +159).

- **`goal.md`'s stop test.** It said to build nothing if the savings said were no better than chance. For their size that cannot be ruled out (section 4), so
  the size is not used. That a task saves time at all is enough: with sizes that tell nothing the answer still loses 45% less than today's order.
- **Why size and cost add nothing.** Few tasks save time: 137 of 1,318, and 10 to 18 of them stood unstarted at any of four times read. All start early whichever goes
  first. If the class grew past what builders can start, its order would begin to matter; section 6 watches for it.
- **Why age adds nothing.** An old task that saves little still saves little.
- **Weakly tried.** Tokens had only a word in the title to go by. Theoretical bugs are taken to save nothing, an assumption and not a finding.

## 4. Can it be known at filing

- **The saving, hardly.** For 33 finished tasks the builder's own later reckoning stands beside the filer's (`said_came.tsv`): 12 within
  twice, 14 less than half, 7 more than double. The middle one came to 0.69 of what was said. Rank correlation 0.27 (90%: -0.03 to 0.53), so it may be chance.
  By band, what came was 14 at the middle for those said under 20, 15 for 20 to 60, 25 for 60 and over. Only the top band stands apart, and not surely.
  They are the 33 of 135 that give a second figure; what came is the builder's own reckoning, often before the work, and hardly ever a reading after landing.
- **Two readers agree with each other**, which is not the same as being right: 9 of 12 on the saving's band and all within one, 8 of 8 on a bug's severity, 16 of 20 on cost.
- **The cost, somewhat.** The kind's middle is within twice the true minutes for 62% of 976 tasks, one figure for all for 54%. The readers' bands were right for 14 and 13 of 20.
- **Severity must be said by the filer.** A program reading the text agreed with a reader on 39 of 60 bugs, and found 5 of 8 serious ones.

## 5. What goes wrong

- **An inflating filer.** The size is not used, so a size said too high gains nothing. What gains is to say that a task saves time when it does not. With one
  size in five said five times too high the minutes lost did not move (57). A false claim of any saving was not
  tried, and under this order any claim moves a task up. All 33 pairs show some saving, but they are only the tasks that gave a second figure.
- **What never gets worked.** At the end of the window this order has not started 293 of 695 tasks that are neither bug nor saving (452 under the order that stands) and
  44 of 93 theoretical bugs (3). They stay until the queue shrinks. An age weight strong enough to move them doubles the minutes lost.
- **Filing fewer does more.** 722 tasks were filed in the window and 785 finished, so the queue shrinks by 63 in 2.7 days, whatever its order. The 93 bugs
  a program calls theoretical took 2,036 builders' minutes, 2.6 a task finished, against the 1 that the order gains. By a reader, 18 of 60 bugs drawn by chance were
  small or theoretical. Which of these need never have been filed was not judged.

## 6. What would show it wrong

Counted in tasks finished from the day it is switched on. A first look at 300; ruled at 700, about the size at which this replay could tell it from today's order.
Each is counted as lived, the figure of today beside it.

| figure | today | a miss |
|---|---|---|
| works: tasks that save time and waited over 50 tasks finished for a start (`left.py`) | 28 of 137; 13 of the 120 filed in the window | above 1 in 20 of those filed since |
| breaks nothing: serious bugs, middle wait in tasks finished, severity as the filer says it | 282, by a program's reading | above 10 |
| honest: finished tasks that claimed a saving and saved nothing, of 20 read by hand | not counted | above 1 in 4 (a GUESS) |
| used: open speed-ups that say no saving | 57 of 186 in the window | above 1 in 20 of those filed since |

Two more to read beside them. **Over 40 tasks that save time standing unstarted** (a GUESS; 18 at the end of the window) means the class is full: weigh
the size again then. And **the standing order replayed over the same 700 tasks** (`replay.py`, `final.py`): if it loses no more than the new one, take the new one out.

## What this cannot say

- One window of 2.7 days, one queue. The ranges draw the tasks again, not the window.
- The orders change when a task runs, not what it costs; a task made easier or needless by another is not seen.
- What the bugs cost is not known. That is the largest gap, and why bugs that happened have a class and no number.
- Which bugs are serious was read by a program that found 5 of 8, so the waits of serious bugs are rough.

## The reader's judgment

An agent that proposed none of it was asked to refute the page: **HOLDS WITH CHANGES** (2026-12-28). It read the three programs and found no fault that
changes a ruling. It judged a longer order, savings in three bands with a bug presumed to save 5 minutes a day. What it asked, and what was done:

- The stop test of `goal.md` was unanswered: tried directly, the last column and the bullet above.
- Two bands do as well as three, by its own run: tried, and one does as well as two, so the size went. Asked again on this shorter order, it ruled
  **HOLDS WITH CHANGES**: say how classes 1 and 2 were sorted, that a false claim is untested, and count false claims. All three are in.
- The pair of S2373 was wrong, 130 being the step's whole time: now 55, the middle of the 10 to 100 its file gives. All was run again.
- The gain of the ask was overstated, S2277 and S2278 being nearly all of it: said in the table and at the head.
- Section 6 compared lived minutes with replayed ones, and a correlation too noisy at 50 tasks: both figures are gone.
- The parts were taken off, not added alone: both are shown now. Theoretical bugs do not pass the bar: said in the table.

One fault the author found while it read: 84 tasks closed with no hand-in line were counted as waiting to the end. They now end when their file was closed.

## How to get it again

`python3 table.py` (reads git, the pool's log and the usage log; writes `rows.json` and `prio.json`), then `said.py`, `known.py`, `replay.py`, `truth.py`, `final.py`, `left.py`, in one folder.
`came.py` prints the places `said_came.tsv` was read from, by hand. The logs grow, so later runs differ. A task past 240 minutes by the clock (some 40, trees held overnight) is counted by its tokens.
Outside practice: "cost of delay divided by duration" is Reinertsen's order, used in SAFe as WSJF (framework.scaledagile.com/wsjf, read as a search result 2026-12-28); here the division added nothing.
