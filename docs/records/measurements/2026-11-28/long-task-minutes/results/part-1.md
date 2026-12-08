# Where the long tasks' minutes go (measured 2026-11-28, from the record, no new build) - part 1 of 2

Part 1 of [results.md](../results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## What every figure here is a figure OF

- **Builder-clock minutes**: wall time from a brief's arrival to that builder's final report, each second booked once, summed
  over a task's builders. They are blocking minutes for that task. It reconciles with `tt.txt` (transcript wall = its `builder
  minutes` + its `stopped minutes`) for all five landed tasks: T104 89.1 against 67.4 + 21.6; T107 64.6 = 57.6 + 7.0; T129 52.0 =
  45.1 + 6.9; T101 123.8 against 86.7 + 37.0; T143 75.5 against 68.2 + 7.9.
- **NOT the same thing, and never added to it**: (1) `tt.txt`'s `minutes` column - machine minutes, overlapping, read back before
  the window (T104: 111.5 there, 89.1 on the builders' clock, and "inside the window 0.0": its builders ran 11:56 to 14:12Z, the
  window opens 15:15Z; so the brief's "42%" and "75%" divide some minutes that are not the window's by the window's 1,699);
  (2) **gate minutes** of the landing tier, on no builder's clock; (3) **elapsed minutes**, first brief to landed on main, which
  hold the gaps between builders and the time in the lane; (4) a reviewer's own minutes - a review is on the builder's clock only as
  the seconds the builder waited.
- **Steps are assigned by rule, not by hand** (`walk.py classify`): 25 transcripts were too many for hand bounds. Run on the floor
  record's six hand-bounded tasks, the rule agrees within 0.7 min a task on steps 4, 7, 8 and 9 and on step 6 for five of six
  (T147: 8.9 against 3.8, a second code round after a CLEAR review that the rule books to the review step); it does NOT separate
  reading, red-first, code and plan-section writing reliably (their SUM agrees within 0.7 min for five of six). So below: **red-first
  is not separable** (it sits in "code and tests"), and "read" means "before the first tracked edit".
- **Step 4 here is wider than the floor record's**: everything from a builder's first check run to its plan section - the check
  runs, the fixes their reds forced, coverage runs, hook suites, `make guard-messages`, and any code written after.
- **A red's cost** is minutes from the red run's result to the NEXT first-tier run's result (the fix and the re-run): an upper
  bound, other work done meanwhile is inside it. 12 of 90 runs showed no outcome in the transcript ("unseen"); T152's build half
  ended red by its own report, so its three unseen runs are reds the count misses.
- **BLOCK classifications and mechanism counts are one reader's judgment**, from the reviewer's verdict text and the builder's report.

## The sample, and what it cannot show

Nine tasks of feature 461 (the landing lane), 25 builders, 717.9 builder-clock minutes: the landed T104, T107, T101, T129, T143 and
the then-unlanded T120 (with T155 in its tree), T152, T130, T153 (T130 landed 21:07Z, T153 21:44Z; T120 and T152 not by 21:46Z).

- **The two longest tasks of the window are not in it**: 462 T559 (194.3 `minutes`, 29.4 builder minutes, one builder) and T565.
  T559's length is not builder time at all; this record says nothing about it.
- All nine change the SAME crates and the SAME record files (one feature's `plan.md`, `plan-review.json`, `tasks.md`), on an evening
  when the lane was being rebuilt under itself (T101, T153 change the lane). Conflicts and cross-task holds are probably
  over-represented against an ordinary evening.
- The container was destroyed and recreated 12:58 to 13:17Z (the GM's own need); T104's 47.7-minute gap is that, not the coordinator.
- No counterfactual: the record shows what a BLOCK cost after the code was built, not what an earlier review would have cost.
- The advisor's replies are encrypted; what its 62 minutes bought cannot be read.

## 1. Each task: builder clock by step (minutes; all its builders summed)

| task | builders | read (to first edit) | code and tests (red-first inside) | checks, re-runs, fixes | plan section | decide + plan review | hand-in | report, handoff | all |
|---|---|---|---|---|---|---|---|---|---|
| T104 | 2 | 14.9 | 14.0 | 24.2 | 13.6 | 11.8 | 9.6 | 1.0 | 89.1 |
| T107 | 2 | 7.4 | 11.7 | 17.7 | 3.9 | 15.8 | 7.5 | 0.6 | 64.6 |
| T101 | 5 | 16.6 | 24.8 | 31.6 | 2.4 | 33.5 | 10.5 | 4.1 | 123.6 |
| T129 | 3 | 5.8 | 16.8 | 17.2 | 2.2 | 4.2 | 3.9 | 1.8 | 52.0 |
| T143 | 3 | 6.8 | 15.2 | 36.4 | 3.0 | 10.6 | 1.8 | 1.6 | 75.5 |
| T120 (+T155) | 3 | 14.1 | 31.3 | 27.2 | 7.8 | 25.8 | 2.6 | 3.8 | 112.6 |
| T152 | 3 | 7.0 | 11.1 | 53.1 | 6.9 | 1.9 | 1.3 | 2.1 | 83.4 |
| T130 | 2 | 7.6 | 15.3 | 15.9 | 9.2 | 8.3 | 13.9 | 0.5 | 70.7 |
| T153 | 2 | 10.9 | 6.7 | 8.8 | 0.3 | 13.8 | 5.5 | 0.4 | 46.4 |
| median | 3 | 7.6 | 15.2 | 24.2 | 3.9 | 11.8 | 5.5 | 1.6 | 75.5 |
| range | 2-5 | 5.8-16.6 | 6.7-31.3 | 8.8-53.1 | 0.3-13.6 | 1.9-33.5 | 1.3-13.9 | 0.4-4.1 | 46.4-123.6 |
| sum (share of 717.9) | 25 | 91.1 (13%) | 147.0 (20%) | 232.1 (32%) | 49.3 (7%) | 125.7 (18%) | 56.6 (8%) | 16.0 (2%) | |
| largest task's share of the row | | 18% | 21% | 23% | 28% | 27% | 25% | 26% | |

(claims-triage, 1.2 min in all, is inside "decide + plan review". No row is dominated by one task.)

**Two columns hold another kind of minute, because the rule stays in a step until the next marker**: 37.0 of the checks column's
232.1 fall between a BLOCKED verdict and the round-2 dispatch (T152 13.0, T104 9.0, T143 7.2, T101 4.2, T153 3.5) - rework a
review asked for, counted again in 3(b); and T101's review column holds 15.0 min of its integrate builder waiting for another
task (T77) to land. So "32% checks" is NOT a finding: the column is check runs, their fixes, post-BLOCK rework and later code
together, and section 3 takes them apart.

The same clock by what it was doing (sum; median a task): model deciding and writing 227.9 (32%; 20.2); foreground `make` 207.3
(29%; 23.1); waiting with the turn ended - a background run, a review, a wait loop - 118.6 (17%; 7.9); other foreground shell and
edits 102.0 (14%; 10.7); the advisor call 62.0 (9%; 5.1), 34 calls, median 1.7, largest 3.3. So **46% of the builders' clock is
waiting on a machine or a reviewer**, and inside "checks, re-runs, fixes" it is 140.5 of 232.1.

## 2. Each task: builders, why each new one, the gaps, the size

Elapsed = first brief to landed on main. "In the lane" = first successful hand-in (or the last builder's stop where the coordinator
handed in) to landed. Lines are the landed commit's added lines (`git show --numstat`): code + tests / prose (md, json, tsv, html).

| task | builders, and why each new one | gaps between builders (min) | check runs: red / all (red kinds) | plan-review rounds | lines: code + tests / prose | mechanisms (judgment) | builder clock | elapsed | in the lane |
|---|---|---|---|---|---|---|---|---|---|
| T104 | 2: the first hit the context cap (307k) just after its BLOCK; a closing half finished the prose and handed in | 47.7 (the container down 12:58 to 13:17Z, the dispatch 28 min after the session resumed) | 2 / 5 (test 2, lint, format) | BLOCKED, CLEAR | 417 / 401 | 3 | 89.1 | 235 | 99 |
| T107 | 2: handed in whole; the lane ejected it on a carry conflict (r13) and a repair builder integrated it. Ejected twice more with no builder of its own (r18: ANOTHER task's open arbiter fix; r22: one test red under the coverage run in `crates/task`, `builder_tree/tests/lane.rs`) | 218.8 (139 in the lane to the ejection, 80 to the dispatch) | 1 / 5 (lint + format) | CLEAR x3 (two block rounds, one section), CLEAR at the repair | 427 / 462 | 4 | 64.6 | 397 | 350 |
| T101 | 5: a `fix` builder found the task was two pieces (the lane half; `make land` over several features) and stopped at 20 min; closing half 1 built the second piece and hit the cap (319k); closing half 2 did the paperwork, took the BLOCK, changed code, and its hand-in was REFUSED on another task's open arbiter fix; an integrate builder merged it onto T125 and waited 15.0 min for T77 to land; a re-apply builder repaired a hand-in committed on a stale base | 0.8, 0.5, 3.9, 4.7 | 2 / 15, 5 unseen (lint 2, format) | BLOCKED, CLEAR, delta CLEAR | 1,746 / 459 | 6 | 123.6 | 179 | 72 |
| T129 | 3: build half, closing half (the planned split), then a builder for three message cuts after the message check | 2.3, 1.2 | 2 / 6 (one run red in test, lint, format and audit register at once; format) | CLEAR | 880 / 335 | 3 | 52.0 | 74 | 27 |
| T143 | 3: build half, closing half, one message wording after the message check | 0.4, 4.2 | 6 / 17 (lint 4, format 2, test, audit register) | BLOCKED, CLEAR | 1,868 / 542 | 3-4 | 75.5 | 100 | 20 |
| T120 (+T155) | 3: build half (ended at the cap, 304k), closing half, then T155 in the same tree, which ended near the cap with its review BLOCKED | 2.3, 0.7 | 6 / 12 (lint 4, format 3, test, audit register) | T120: BLOCKED, CLEAR (+ blocks CLEAR, one block CLEAR); T155: BLOCKED, open | 903 / 57 (build half only) | 5+ | 112.6 | over 137, unlanded | - |
| T152 | 3: build half (the cap's wrap-up band refused its last fixes: handed over RED), closing half, one message wording | 1.5, 1.8 | 4 / 17, 3 unseen (coverage 2, lint, test) | BLOCKED, CLEAR | 1,747 / 641 | 6 (two of them, the stale-hold wake and T158, added by the BLOCK) | 83.4 | over 135, unlanded | - |
| T130 | 2: whole in one builder (55.2 min, to the cap, 309k; its hand-in met a Makefile conflict `make` itself could not finish through: 10.4 min); ejected for ONE uncovered line, a repair builder | 17.2 (a 17.4-minute gate, then 1.5 to the dispatch) | 1 / 5, 3 unseen (lint) | CLEAR, delta CLEAR | 1,248 / 299 | 4 | 70.7 | 99 | 44 |
| T153 | 2: whole in one builder; ejected for TWO uncovered lines, a repair builder | 39.7 (in the lane; 0.4 to the dispatch) | 2 / 8 (format; test) | BLOCKED, CLEAR | 935 / 256 | 2 | 46.4 | 92 | 55 |

- **Builders**: 25 for nine tasks (median 3, range 2 to 5). The 16 successors, by why: the planned build-half / closing-half split 4;
  a message-check wording 3; a conflict or a stale base 3 (T107 r13, T101 x2); a coverage ejection 2; the context cap 2 (T104, T101);
  the task found to be two pieces 1 (T101); the next task in the tree 1 (T155). Six of 25 builders ended at the cap (297k to 326k
  at their last turn); four said it stopped them short (T104, T101's closing half 1, T152's build half, T155).
- **Coordinator turnaround** (a builder's stop to the next one's start, the 12 gaps that are the coordinator's): sum 24.3 min,
  median 1.7, largest 4.7. It is not where the time went. The other four gaps are T104's 47.7 (the restart, then 28 minutes
  that are the coordinator's or the queue's - the record does not say which) and the lane (218.8, 17.2, 39.7).
- **Elapsed, the seven landed**: median 100 min (74 to 397; sum 1,176; T107 is 34% of the sum). Their builder clock: median 70.7.
  Their time in the lane: median 55 (20 to 350; sum 667; T107 is 52% of it). The two overlap and are not to be added: the time in the lane CONTAINS the
  repair builders' own clock (T107 17.3, T101 22.6, T130 15.5, T153 9.2). What can be said: on the measure to prefer, time after
  the first hand-in is of the same order as the building, and T107 shows how - three ejections: a conflict, another task's
  hold, and a test in a crate its report does not name as changed (the lane-tree test 462 T567 fixed as flaky that evening);
  none is shown to be a defect in T107's code, and the third was not checked further.
- **Size**: these are not small tasks done slowly. A median 935 added lines of code and tests (417 to 1,868) and 3 to 4 distinct
  mechanisms each, against the floor sample's 33 to 550 lines. Prose is a median 430 added lines over the eight with a closing commit (256 to 641), 0.2 to 1.1
  lines of prose a line of code. Builder minutes per 100 added code lines fall with size: T104 21, T107 15, the rest 4.0 to 7.1 - on
  this clock the large tasks were the CHEAPER ones a line, which argues against splitting them (change 3 below).
