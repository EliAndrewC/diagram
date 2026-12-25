# Promotion's figures for feature 525, faster promotions

For the talk with the GM that sets the strategy; no spec, plan or build of 525 before that. The GM's request stands in `specs/524-lane-builder-followups-15/request.md` (copy: `/diagram/.git/l7r-handoffs/525-faster-promotions-request.md`). Measured 2026-12-24 from `lane.jsonl` and the attempts' logs; the scripts were in the session's `promo-night24` and `ttt-days24`. Times ET.

## One night, 1 to 7 AM on 12-24: 35 batches, 29 green, 6 red

| minutes | mean | p10 | p50 | p90 | longest |
|---|---|---|---|---|---|
| green batch (29) | 6.3 | 0.6 | 4.8 | 11.9 | 23.4 |
| red batch (6) | 24.6 | - | 22.3 | - | 41.2 |
| staging to develop | 32.7 | 4.8 | 25.2 | 65.1 | 86.4 |

- The reds took 45% of all batch time. Of the 32.7 minutes a change waited, 15.1 were in batches that went red, 8.9 before a batch began, 8.7 in the batch that carried it.
- Whole night, minutes: compiling alone 161.5, compiling and testing at once 34.8, testing alone 43.6, own tools 22.9, waiting for a compile place 7.3, sorting out results 18.4, unrecorded 41.5. Retesting after a red: 67.9, all in the six reds.
- Of the 6 reds, 2 came of chance tests; the others were real faults, one missing table entry behind three of them (77 minutes).

## Full days: 12-22 1:34 PM to 12-23 1:34 PM, against 12-23 2:58 PM to 12-24 2:00 PM

| | before | after |
|---|---|---|
| green / red / cut off | 132 / 6 / 5 | 119 / 28 / 4 |
| green minutes, mean p50/p90 | 7.0, 3/16 | 5.6, 4/12 |
| red minutes, mean p50/p90 | 26, 26/40 | 16, 17/28 |
| staging to develop, p50/p90 | 31/160 | 25/72 |
| compiling, minutes in all | 608 | 570 |
| testing alone | 174 | 114 |
| retesting after a red | 14 | 167 |
| own tool builds | 60 | 76 |
| waiting for a compile place | 63 | 40 |
| unrecorded or moving | 185 | 148 |
| no batch in work, hand-ins waiting | 174 | 140 |

- The largest single cut (inferred, an upper bound): had the 28 reds taken a green's mean time, about 300 minutes saved.
- The second: compiling, the largest part of a green batch; no single change is seen that removes it.

## The day of 12-24, after the count

- check-3876, 3881 and 3882 were red by chance tests alone (a 0.05 s lock wait, a zero time limit). Each held everything until a session moved the batch by hand. Both causes are mended.
- The runner stood 21.8 minutes in 24 hours waiting for develop's tools to be rebuilt; that wait is taken out (on develop 12-24).
- Promotion compiled its own copy of the tools for each batch until a209f79190 (first batch without: check-3881, 1:30 PM).

## Ideas on the table, none decided

1. A failed test is run again on the spot, alone, before any change is blamed (the GM's question; the first task of 525).
2. A failure is told as it happens, not when the batch ends.
3. One bad change does not hold the others: the good part of a batch goes on first.
4. A red batch retests only what failed.
5. Finer crates, so that a batch compiles less.

## Added 2026-12-24, 4:13 PM ET

**A cheap failure told last (check-3890).** 36.5 minutes, red on one test of `rust/gate/crates/core` that reads the crates' manifests against a table and takes seconds. It ran last, after every compile. Failures of this kind (tables, lists, manifests) could be told in the first minute. Mended and moved to develop by hand; the mend's own test waited about 12 minutes to compile.

**Tool builds (builds / minutes).**

| who | Dec 22 | Dec 23 | Dec 24 to about 3 PM |
|---|---|---|---|
| builders changing that tool or a library of it | 401 / 1889 | 247 / 1620 | 10 / 72 |
| builders changing neither, or unknown | 33 / 117 | 14 / 98 | 1 / 8 |
| develop's shared copy | 75 / 267 | 180 / 967 | 114 / 339 |
| coordinator, research, review and fix folders | 28 / 191 | 72 / 371 | 36 / 252 |
| promotion | 4 / 17 | 40 / 106 | 20 / 44 |
| all | 541 / 2480 | 553 / 3162 | 181 / 716 |

The shared copy takes about 3 minutes each time: how often it is rebuilt is a question for the talk.

## Measured the evening of 2026-12-24 (8 to 11 PM ET), beside the night before (11 PM to 8 AM)

Three hours only, so the counts are small. Times in minutes.

| what | the night before | this evening |
|---|---|---|
| A hand-in, the call that reaches staging: mean | 5.9 (98 of them) | **1.3** (39) |
| A hand-in, from its first call: median, mean | 8.3, 23.9 | 1.5, 5.6 |
| The hand-in's conflict check: caught, gave up | 13, 63 | 9, 0 |
| A green batch, snapshot to `develop`: median, mean | 4.3, 6.2 (42) | **15.9, 14.6** (7) |
| Changes in a batch, mean | 14 | 36 |
| Red batches | 11 of 55 | 2 of 10 |
| A change's wait from staging to `develop`: median | 20 | **34** |
| Shared tool builds: count, median | 81 in 9 h, 2.0 | 9 in 3 h, 5.8 |

- **Promotion is now the slow part, not the hand-in.** Tonight's batches took in changes to the crates others build on (lane, core, the guard's base), so 26 to 30 crates were tested each time.
- **Most of a batch is compiling.** In check-3911 (16.4 minutes, 26 crates) the crates' own test times add up to about 3.5 minutes even one after another; in check-3912 (15.9 minutes, 30 crates) to about 3.
- **By the hour the green batches fell**: 22.6, 18.8, then 10.4 minutes; a change that came at 10 PM waited 18 minutes. Too few to call a trend.
- **The two reds**: check-3907, a test disturbed by the tests beside it (31 minutes to a hand move); check-3910, a number written in a test that a change had made wrong (35 minutes to the next green).
- **A batch tests the crates it changes, not those that use them.** Such a red shows one or two batches late, on changes that did not cause it (check-3894, 3901, 3902).
- **No shared tool build followed a move of `develop` without a Rust change** (0 of 33 in 12 hours).
- Longest builder waits: five of 19 to 29 minutes, 1.85 hours together, all on compiling; three were builders building the guards for themselves, which the change of 10:11 PM ends.
