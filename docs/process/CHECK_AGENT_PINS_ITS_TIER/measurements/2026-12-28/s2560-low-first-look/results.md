# Builders at low effort: the first look (S2560, 2026-12-28, 23:00Z)

`.settings/sheets/model-and-effort.md`, filled in at 78 finished tasks on low (the look was due at 40). Side 1 is the 776 tasks finished in the
2.7 days before low, all at medium. Every figure is `look.py`'s, printed again by, from the root of a tree:

`python3 docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2560-low-first-look/look.py 2026-12-26T00:00:00Z..2026-12-28T17:00:00Z 2026-12-28T17:00:00Z..2026-12-28T23:00:00Z:low draw 40`

**Verdict**: low stands. It is cheaper by more than the 15% that counts, faster, and no kind of trouble is shown to be worse. What is not
known yet: bugs that take a day or more to be found. The next look, once each of these tasks has had its three days, is the task filed beside this one.

## The seven questions

1. **Figures.** Price in fresh tokens, all a task's builders and reviews.

   | | before, medium | low |
   |---|---|---|
   | tasks finished | 776 | 78 |
   | price, middle | 835 k | 636 k |
   | typical price at the same sizes | | -23.7%, 95% range -30.6% to -15.2% |
   | minutes from start to hand-in, middle | 24 | 14 |
   | a second builder | 122, 15.7% | 6, 7.7%; 11.8 expected at their sizes |
   | put out of promotion for a red | 13, 1.7% | 2, 2.6%; 1.4 expected |
   | named by a bug filed within an hour | 81 of 776, 10.4% | 3 of 54, 5.6%; 6.0 expected |

   Against the 14 tasks on medium the same evening the price is -23.3% at the same sizes, range -40.6% to -2.2%: the same answer, less sure.
   All bugs filed so far, 176 against 7, are not alike: the older tasks had up to three days to be filed against, these at most six hours.
2. **What causes the trouble.** Size, as before low (tables below). Of the low tasks under 280 lines on `develop` none had a second builder. By
   type and place no cell on low holds enough to tell; the largest differences are a second builder in 3 of 10 `Review` tasks, against 1 of 64, and in 2
   of 6 in `crates/plan`, against 6 of 42. Those cases, read in the lane's log: S2587 waited for the GM's yes, S2625 for a verdict its launch might not
   ask for, S2633 (2,358 lines) passed the context cap. No place is shown to have begun to give trouble with low.
3. **Better words.** Nothing was found to have been missed for want of them, so none are changed. The reds and the bugs are read below.
4. **One thing changed.** No: the count of builders moved between 6 and 12 and the compiler places from 7 to 9 that evening, which move the minutes and not the
   price. Sonnet's tasks (S2596) are in neither side. So the minutes are partly the machine's; the price is not.
5. **Ahead of its trial.** Yes, at the GM's word.
6. **Repairs.** At the session's effort still, and in neither side.
7. **Before.** Never below medium for builders.

## The trouble on low, each case read

- **Reds, 2 of 78.** S2658: a scan whose table was taken out no longer said anything over a tree with no source, and an older test of its own crate told so:
  broken behavior, caught in time. S131: `builder-step-check` refused the step the task added, a judgment of its worth and no broken code.
- **Bugs, 7 tasks named by 6 bugs.** One is a fault of the task's own: S2657 of S2609, read in the code and never seen to happen, so theoretical and
  not counted as trouble. S2715 names S2121, S2612 and S2642, and S2700 names S2397, as cases of a cost that was there before; S2593 and S2594 (one text,
  filed twice) tell of a hold set too late after S2583's filings, no fault of its code; S2673 looked at S2647 and cleared it.
- **Second builders, 6.** Beside the three above: S2621 waited for a verdict, S2605 (1,684 lines) passed the context cap, S2635 had handed in and
  was started again.

## Forty older bugs, told apart

Drawn evenly by hand-in from the 176 tasks before low that a bug names (`look.py ... draw 40`), the first bug of each; titles read, and judged by one reader
with S2665's words. S2032, S2036, S2087 and others stand for more than one task, so these are 40 tasks and 31 bugs.

| | showstopper | critical | major | minor | theoretical | all |
|---|---|---|---|---|---|---|
| a fault of the named task, or its aim not reached | 0 | 0 | 3 | 3 | 1 | 7 |
| the task named as a case, a victim or the finder | 1 | 1 | 25 | 6 | 0 | 33 |

- The seven: S1947 (S2034), S1991 (S2032) and S2221 (S2309), whose aim was not reached, major; S1836 (S1912), S1413 (S2156) and S2403 (S2530), minor; S2087
  (S2612), theoretical. S1413 and S2403 are the two that broke something others rely on, a suite's two cases and a check's reading.
- The showstopper is S2327 (S2289 the victim), the critical one S2196 (S2159 counted twice).
- So `bug filed` counts mostly tasks that a bug mentions: 33 of 40. **The rate the first bar stands on**: a showstopper or critical fault of a task's own
  making, 0 of 40, so at most some 7% of the 176, or 1.6 of a hundred tasks (95%). On low, 0 of 78 so far. The bar of 1 more of a hundred is finer than either
  side can show yet; each such case is read by itself.

## Ten finished tasks, read

The code outside tests of S2658, S2633, S1280, S2605, S2635, S2108, S2665, S2621, S2674 and S1283, with S2570's beside them: the largest, and the lane, the guards and the
shared libraries (S2658 by its scan alone, its other 150 files being comments). No fault was found. Each names its cause, states its limits and what it left, and keeps the
house's forms. Read by a builder that itself ran at low effort, by the added lines and their reports, with no test run: a fault that shows only when run would not be seen.

## Tables

| lines | second builder, side 1 | second builder, side 2 | red, side 1 | red, side 2 | bug filed, side 1 | bug filed, side 2 |
|---|---|---|---|---|---|---|
| not on develop | 13/81 | 0/8 | 2/81 | 0/8 | 21/81 | 0/8 |
| 1 to 89 | 8/123 | 0/6 | 0/123 | 0/6 | 16/123 | 0/6 |
| 90 to 279 | 12/247 | 0/29 | 1/247 | 1/29 | 50/247 | 4/29 |
| 280 to 579 | 23/167 | 2/20 | 7/167 | 0/20 | 41/167 | 0/20 |
| 580 to 1299 | 32/109 | 2/11 | 0/109 | 0/11 | 32/109 | 3/11 |
| 1300 and more | 34/49 | 2/4 | 3/49 | 1/4 | 16/49 | 0/4 |
| all | 122/776 | 6/78 | 13/776 | 2/78 | 176/776 | 7/78 |

| type | second builder, side 1 | second builder, side 2 | red, side 1 | red, side 2 | bug filed, side 1 | bug filed, side 2 |
|---|---|---|---|---|---|---|
| Lane | 35/203 | 0/30 | 9/203 | 0/30 | 64/203 | 3/30 |
| Task handling | 12/104 | 1/12 | 2/104 | 1/12 | 16/104 | 0/12 |
| Review | 1/64 | 3/10 | 1/64 | 0/10 | 15/64 | 1/10 |
| Hook | 14/129 | 1/10 | 1/129 | 0/10 | 26/129 | 0/10 |
| Measurement | 16/48 | 0/6 | 0/48 | 0/6 | 7/48 | 1/6 |
| Check | 16/157 | 1/5 | 0/157 | 1/5 | 34/157 | 1/5 |
| Token-efficiency | 0/0 | 0/3 | 0/0 | 0/3 | 0/0 | 0/3 |
| Rule text | 10/28 | 0/2 | 0/28 | 0/2 | 4/28 | 1/2 |
| those with one on side 2 | 0/0 | 0/0 | 0/0 | 0/0 | 0/0 | 0/0 |

| place | second builder, side 1 | second builder, side 2 | red, side 1 | red, side 2 | bug filed, side 1 | bug filed, side 2 |
|---|---|---|---|---|---|---|
| not on develop | 13/81 | 0/8 | 2/81 | 0/8 | 21/81 | 0/8 |
| rust/gate/crates/plan | 6/42 | 2/6 | 4/42 | 1/6 | 13/42 | 2/6 |
| rust/gate/crates/checks | 9/34 | 2/6 | 0/34 | 1/6 | 7/34 | 1/6 |
| docs/process | 6/35 | 0/4 | 0/35 | 0/4 | 4/35 | 1/4 |
| rust/guard/session | 1/7 | 0/4 | 0/7 | 0/4 | 0/7 | 0/4 |
| rust/gate/crates/rustc | 5/34 | 0/3 | 0/34 | 0/3 | 13/34 | 0/3 |
| rust/gate/crates/lane_dispatch | 1/12 | 0/3 | 1/12 | 0/3 | 0/12 | 0/3 |
| rust/gate/crates/trials | 1/2 | 0/3 | 0/2 | 0/3 | 0/2 | 1/3 |
| rust/gate/crates/process_checks | 4/27 | 0/3 | 0/27 | 0/3 | 5/27 | 0/3 |
| rust/gate/crates/measure_usage | 2/3 | 0/3 | 0/3 | 0/3 | 0/3 | 0/3 |
| rust/gate/crates/lane_watch | 3/16 | 0/3 | 1/16 | 0/3 | 2/16 | 0/3 |
| rust/gate/crates/land_hand_in | 7/24 | 0/2 | 1/24 | 0/2 | 7/24 | 0/2 |
| rust/guard/shared/queue | 6/22 | 1/2 | 1/22 | 0/2 | 3/22 | 0/2 |
| rust/gate/crates/task_add | 3/9 | 0/2 | 1/9 | 0/2 | 5/9 | 0/2 |
| rust/guard/run_state | 0/6 | 0/2 | 0/6 | 0/2 | 2/6 | 0/2 |
| rust/gate/crates/land_carry | 1/9 | 0/2 | 0/9 | 0/2 | 0/9 | 0/2 |
| rust/guard/shared/text | 1/2 | 0/2 | 0/2 | 0/2 | 1/2 | 0/2 |
| rust/gate/crates/owed | 0/1 | 0/2 | 0/1 | 0/2 | 1/1 | 0/2 |
| those with one on side 2 | 17/138 | 1/18 | 0/138 | 0/18 | 41/138 | 2/18 |

second builder: expected on side 2 at side 1's rate by size 11.8, found 6
red: expected on side 2 at side 1's rate by size 1.4, found 2
bug filed: expected on side 2 at side 1's rate by size 18.2, found 7

| filed within | side 1 | side 2 | side 2 expected by size |
|---|---|---|---|
| 1 h | 81/776, 10.4% | 3/54, 5.6% | 6.0 |
| 2 h | 110/776, 14.2% | 3/31, 9.7% | 4.7 |
| 3 h | 131/776, 16.9% | 1/17, 5.9% | 3.2 |
| 4 h | 147/776, 18.9% | 1/11, 9.1% | 2.1 |

| lines | price, middle: side 1 | side 2 | minutes start to hand-in, middle: side 1 | side 2 |
|---|---|---|---|---|
| not on develop | 266 k | 401 k | 8 | 10 |
| 1 to 89 | 513 k | 353 k | 15 | 8 |
| 90 to 279 | 702 k | 536 k | 20 | 12 |
| 280 to 579 | 1169 k | 801 k | 29 | 19 |
| 580 to 1299 | 1864 k | 927 k | 46 | 20 |
| 1300 and more | 2528 k | 3101 k | 79 | 52 |

typical price, side 2 against side 1 at the same sizes: -23.7%, 95% range -30.6% to -15.2%
