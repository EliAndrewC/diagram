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

## The night of 2026-12-24/25, added as it goes (all times ET)

- check-3919: 33 minutes, 21 changes, on an overloaded machine. check-3920: 23 minutes, 30 changes. check-3921: 19.7 minutes, 11 changes, green, then moved by hand at 1:08 AM: a text conflict of the session's own making.
- check-3916: one bad change (523 T47) held 14 to 22 others back for 12 minutes.
- check-3922 (17 changes): at 25 minutes no failure and still compiling, one rustc at a time on `rust/guard/shared/queue` (28,066 lines), with nothing else of the batch running beside it at that moment.
- check-3922: 33 minutes in the end, 27 changes counted at its promotion, green. check-3923 (from 1:46 AM): 25 minutes with no failure; its log shows two waits for a compiler token, of 2 to 3 and 1 to 2 minutes, while builders held all 8: promotion takes its turn with the builders for compile slots.
- check-3923 (from 1:46 AM, 31 changes): RED after 37 minutes, at 2:23, on two checks with one cause (citations of new process decisions in common.md counted as rules; a test seeking a paragraph by its first words). The size check itself takes seconds and ran LAST, after 36 minutes of compiling. Several changes shared the cause, so the runner could name none and began testing prefixes. Moved by hand at 3:00 AM; nothing reached develop from 1:43 to 3:00. A second red already waited on staging behind it (491 T25 rewrote a line the lane's flow test seeks; that builder ran its own crate's tests alone).
- After the hand move of check-3923 (3:00 AM), two batches were cut short of the mend that stood later on staging, each at a hand-in marked blocking, which goes first: check-3924 (45 changes, to 527 T73; stopped by hand at 3:15) and check-3925 (22 changes, to 524 T71; red at 3:26 after 8.3 minutes on the same two checks, two innocent changes named as candidates, none ejected). develop itself was red. The mend was put straight onto develop at 3:27 AM on its own tests (about 6 minutes; a first try at 3:19 stopped at once on a wrong crate name of mine). Cost: about 27 more minutes without a promotion. Lesson: a hand move of a red batch must carry its mend along.
- check-3926 (3:33 AM, 120 changes, everything that waited): red at 3:49 after 16.6 minutes on ONE test of thousands: three agent files hold generated copies of a page that 527 T79 had changed at 2:22 AM. The runner named the right change from its record at 3:54. A builder (498 T40) had mended it on staging at 3:51 without being asked. Moved by hand 3:56 AM with the mend beside it. Nothing had reached develop by promotion since 1:43 AM: 2 h 13 min, over three causes, none of them a fault in what a tool does: a size counted wrongly, a test seeking a line by its words, a generated copy left stale.
- The mend's own test (one crate, one filter) waited about 8 minutes for a compile slot: the shared tools' rebuild and one builder held all 8. Marked critical, it still waited.
- CAUTION on times between about 3:30 and 4:20 AM: standalone S8 measured the slow conflict check by loading the shared disk (4 writers, runs of up to about 2 minutes; its report says so). check-3926's 16.6 minutes and check-3928's first minutes fall in it, so they may read high.
- 498 T16 (on staging 4:26 AM, live after the next promotion): only new task, standalone-task and feature files go onto develop at once; a changed spec, plan or request waits for the promotion (649 of 696 such filings of 12-22 to 12-25 went at once before). A slow promotion then holds up paperwork as well as code.
- check-3928 (4:12 AM, green, develop 4:29 AM): 17 minutes from snapshot to develop. check-3929 (4:31 AM, green, develop 4:39 AM): 7.8 minutes. The first two batches since 1:43 AM to pass untouched.
- check-3930 (4:41 AM, 28 changes, green): 10 minutes. 3928 carried 89 changes in 17 minutes, 3929 49 in 7.8.
- 3931 to 3944 (4:53 AM to 5:57 AM): fourteen batches, id: minutes/changes: 3931 5/20, 3932 6/3, 3933 5/9, 3934 2/3, 3935 1/2, ..., 3940 6/2, 3941 3/7, 3942 0/2, 3943 2/1, 3944 0/1 (3936 to 3939 to be read from the log at 7 AM). Once the backlog was gone, batches were small and took 0 to 6 minutes: the long ones of the night were long because of what had piled up behind a stall.

## Measured at about 6:25 AM ET, 2026-12-25: the whole night, and the fast-tests idea (493 T40) again

**Three findings for the decision**
1. Compiling is where the time goes: 221 of 316 batch minutes last night (70%) were compiling with no test running, and testing alone was 17 (5%).
2. Running only tests under 100 ms would have saved about 17.5 of 475 batch minutes since 8 PM (4%, an estimate). It would have missed 23 of the 31 real test reds since 12-22.
3. The long waits came from the stall: a code change waited a median 58 minutes before 4:12 AM and 9 after. 16 of those 23 missed reds are tests that read the repository itself (tables, size bars, pointers), so a fast tier would need to keep them.

**Part 1: 11 PM to 6:30 AM ET** (from `lane.jsonl`, promotion's `Phase` events and the reflogs of staging and develop)

| | all | before 4:12 | after | night before (file, 11 PM-8 AM) |
|---|---|---|---|---|
| batches finished: green / red | 30 / 3 | 6 / 3 | 24 / 0 | 44 / 11 |
| batch minutes, median / p90 / longest | 4.2 / 23 / 58.5 | 21.4 / 38 / 58.5 | 3.2 / 9 / 17 | green median 4.3, mean 6.2 |
| changes in green batches | 379 | 132 | 247 | mean 14 per batch |
| staging to develop, median / p90 | 32 / 89 | 44 / 97 | 12 / 22 | median 20 |

- **Green batches:** median 3.7, p90 19.8, longest 33.1 minutes. Red: 21.4, 9.2 and 58.5.
- **Not in the counts:** check-3924 and 3927 were cut off, and 3952 was still running. 3916 (red) started at 10:58 PM.
- **Moved by hand:** 3921 (1:08, counted green), 3923 (3:00) and 3926 (3:56), as your file records.
- **Nothing reached develop by promotion:** 1:43 to 4:29 (167 minutes), with no promotion in the 2 AM or 3 AM hours. Hand moves and filings did reach it; the longest gap with no develop move at all was 40 minutes (1:52-2:32).

| staging to develop, median / p90 minutes (count) | before 4:12 | after |
|---|---|---|
| code | 58 / 103 (135) | 9 / 18 (32) |
| no code (documents, data) | 38 / 83 (196) | 12.5 / 22 (119) |

These count every staging move, filings included, not only builders' hand-ins. "Code" means a move touching Rust, shell, Python, a manifest or a Makefile. 7 had not reached develop yet.

| where batch minutes went | green (226) | red (89) | all (316) | 1-7 AM on 12-24 |
|---|---|---|---|---|
| compiling only | 72% | 65% | 70% | 49% |
| compiling and testing | 4% | 4% | 4% | 11% |
| testing only | 6% | 4% | 5% | 13% |
| waiting for a compile place | 5% | 2% | 4% | 2% |
| other (no step logged; 12-24 includes tool builds) | 12% | 26% | 16% | 25% |

- **How split:** each instant of a batch is assigned by which `build`, `test` or `slot-wait` step was open in promotion's tree. A wait that overlaps a compile counts as compiling; all slot waits summed come to 23 minutes.
- **Red "other":** this includes retests run outside promotion's tree.
- **Lock waits, not explained:** the runner logged 21 waits of 2 minutes or more on builders' `guard.lock`, 129 minutes in all. 83 of them overlapped compiling or testing. I could not tell how much they held anything up; one, 12:19-12:29, fell largely between batches. This is worth a look.

| green batches by changes | count | median / longest | by crates compiled | count | median / longest |
|---|---|---|---|---|---|
| 1-2 | 12 | 1.6 / 5.8 | 0-4 | 13 | 1.6 / 2.9 |
| 3-9 | 8 | 3.4 / 9.8 | 5-12 | 10 | 5.4 / 33 |
| 10-30 | 8 | 18.4 / 33.1 | 13-24 | 3 | 9.6 / 9.8 |
| 31 or more | 2 | 12.5 / 17 | 25 or more | 4 | 18.4 / 33.1 |

**The reds**
- **3916 (just before the window):** `every_guard_has_its_row`; a new guard had no row. The change was wrong.
- **3923:** `what_a_light_tree_is_sent_to_run` and the builder-steps size check. New citations were counted as rules, and a test sought a paragraph by its first words. It failed every time, so not chance; the fault was in the counting and the test.
- **3925:** the same two checks. develop was already red, so the batch's changes were not at fault.
- **3926:** `every_agent_file_carries_its_sources`; generated copies were left stale by 527 T79. A generated-file failure.

**Part 2: the fast-tests idea**
- **Count now:** 10,865 tests in 88 crates (latest pass counts in the batch logs), against 9,507 on 12-16.

| serial time, 12-21 census | tests | seconds |
|---|---|---|
| under 100 ms | 6,233 | 119 (3%) |
| 100 ms to 1 s | 3,435 | 1,245 |
| 1 to 5 s | 985 | 1,987 |
| over 5 s | 96 | 960 |

- **Age of that table:** it is 4 days old, predates many of 491's rewrites, and was taken at load 44-112 (its author expects about half the times on a quiet machine). I did not re-time the whole set: promotion's folder was in use, and the load was 31-38.
- **Today's records:** they cover only the slow programs of 8 crates, run in parallel at load 55-115. Of 2,020 tests: 844 under 100 ms, 694 to 1 s, 275 to 5 s, 207 over 5 s. These are not comparable with the table.
- **Saving:** 17.5 of 475 minutes since 8 PM (green batches 13.9 of 328; per batch median 0.3, most 1.7). Last night alone: 13 of 316.
- **How estimated:** each crate's test step was cut to at most 2 s, and the time no other step covered was counted (a 5 s cap gives 15.3). It ignores compiles starting sooner as places free up. Removing testing altogether would save at most the 25 test-only minutes.

**What the idea gives up** (51 red runs since 12-22; 42 were failed tests)
- **Sorting:** I judged 11 of the 42 as chance or environment (3590, 3728, 3812, 3815, 3873, 3876, 3881, 3882, 3894, 3902, 3907). That is my reading of the logs, not a recorded label.
- **Of the 31 real:** 23 were caught only by tests over 100 ms, 6 had a fast test that caught them (3854, 3870, 3872, 3910, 3916, 3926), and 2 are undecided (3650, 3759).
- **Missed, reading the repository (16):** closure tables 3772, 3773, 3810, 3811, 3890; file-size bar 3729, 3788, 3802, 3813; research pointers 3671, 3672; review-ledger readers 3579, 3716; md links 3863; light tree 3923, 3925.
- **Missed, others (7):** 3527, 3580, 3584, 3804, 3808, 3874, 3901.
- **Times used:** the 12-21 census, or today's records for tests it lacks.
- **Single tests I ran:** a few, to fill gaps, from already built programs in builder folders b2, b4, b6 and b9. Nothing was compiled, and I did not check whether those trees were in use.

Scripts are in `/home/agent/.claude/jobs/dee7e504/tmp/m525/` (`a.py` for the night and the saving, `r.py` for the reds).

- check-3953 (6:29 AM, red at 6:42 after 13.1 minutes, the first red since 3:49 AM): (1) the builder-steps check: 527 T09's new words for builders name `make builder-next`, which its row in docs/settings/builder-steps.json lacks; (2) a chance failure of a test written the night before. The builder-steps check has now stopped three batches in one night (3923, 3925, 3953). It takes under a second, but only promotion runs it: a builder that changes scripts/container/builder/ learns of it an hour later. Running it at the hand-in of such a change is a new builder step, so it is the GM's to approve.
- For the talk: 528 T96 says promotion runs no changed hook's suite though the GM ruled that it does: `check-tier-checks` in docs/settings/switches.json is `rust-changed` alone since 12-21, "held until 501 T01 lands", and 501 T01 has landed. Restoring it adds time to each batch that changes a hook; how much is not measured.
- The builder-steps check stays at promotion: BUILDER_STEP_WEIGHED's card says it never runs in a builder, and its history weighed the hand-in and rejected it. Its three reds of the night were two faults. The cure is that a change to scripts/container/builder/ updates its row in the same change.
- check-3953, corrected and followed on: the mend of its named fault (6f5dafac1c, one clause) stood on staging at 6:47 AM, 5 minutes after the red. The runner bisected until 7:02, then took out BOTH the change (527 T09) and its mend, since they touch the same words, and gave the change to a fresh builder (repair r715, 7:03). check-3954 (15 changes) and 3955 passed without them, but 11 later changes, 526 T41 the oldest, waited on r715 from 7:23. So a one-clause fault with its cure at hand held promotion for over 40 minutes. Testing the change together with a mend already on staging would have ended it at about 6:55 (a guess: one batch's run).
- check-3957 (7:47 AM, red 7:54, one guard message past its length budget from 527 T37): the runner found the change and moved the 1 before it by 8:01, then stood idle for T37's repair r716 (briefed 8:13, 12 minutes after; still in work at 8:27) with about 16 later changes waiting, 498 T20 and T43 among them, most touching nothing of T37's. Second time in the morning: r715 did the same from 7:25 to 7:39. The rule at work: the runner cuts its next batch only as far as the first later change that rests on the ejected one (event `waits`), so everything after it waits as well. Leaving out only the changes that rest on the ejected one, and promoting the rest, is a candidate for the strategy.
- The night's full promotion report (1 to 7 AM, against the night before): /home/agent/.claude/jobs/dee7e504/tmp/promo-1225.md
