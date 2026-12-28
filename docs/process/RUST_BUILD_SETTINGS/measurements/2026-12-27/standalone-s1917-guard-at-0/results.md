# The guard's eight crates at opt-level 0, over the 36 hours after (S1917, read 2026-12-28T01:35Z)

S1594 (11:09Z) and S1906 (12:37Z, 2026-12-26) took the optimizing out of the guard's test builds. Does what the suites lose outweigh what the
builds save, which would put the crates back at 2?

**Answer.** No, they stay at 0. In processor time the builds from nothing saved about 315 minutes in 36.5 hours; the suites cost about 7 more
by S1906's trial, and 139 at the very most, by the dearest reading of the trial of 2026-12-23.

## The windows

| pool trees' test builds, waits taken out | before: 12-25T22:30Z, 12.6 h | first half day: 12-26T13:00Z, 12.5 h | last day: 12-27T01:30Z, 24 h |
|---|---|---|---|
| all: count, minutes | 3,559, 2,070 | 3,466, 1,911 | 1,459, 359 |
| over 5 min: count, minutes, share | 92, 730, 35% | 56, 430, 22% | 3, 64, 18% |
| unit-minutes, all crates | 2,667 | 2,977 | 590 |
| the guard's eight crates | 559, 21% | 187, 6% | 23, 4% |
| guard suites: runs, wall minutes | 290, 23.1 | 331, 32.5 | 98, 16.2 |
| builds holding a guard crate from nothing | 104 | 87 | 30 |
| guard test builds truly compiled from nothing | 115 | 107 | 27 |

- For 2026-12-24 S148 had 158 long builds of 2,481, 53% of the minutes.
- The last day was a quiet one: next to nothing ran from 02:43Z to 14:18Z. The half day before it is the one like S148's window in length and
  in number of builds, so it bears the comparison. The settings that moved meanwhile are below.
- Of the last day's three long builds one is a build of `land_hand_in` (S2173) that ran 47 minutes, compiled nothing and ended red: S2204.
  Without it: 2 builds, 17 minutes, 6%.
- 12 of the last day's 16.2 suite minutes are three runs of a replay S2099 wrote as a test for its own trial. They are no part of the suite.

## The weighing, in processor time

The logs hold wall seconds under a changing load, so each count is multiplied by the trials' processor seconds.

| 2026-12-26T13:00Z to 12-28T01:30Z | count | each, processor s | minutes |
|---|---|---|---|
| saved: guard test builds compiled from nothing at 0 | 134 | 141 | 315 |
| lost: suite runs, by S1594's and S1906's trials | 429 | 1.0 | 7 |
| lost: suite runs, by the dearest reading of 2026-12-23 | 429 | 19.5 | 139 |

- 141 is (1,185 + 130 - 170 - 18) / 8. 1.0 is (57 + 11.4 - 50 - 10.4) / 8. 19.5 is (346 - 190) / 8. A run of chosen tests counts as a
  whole run, which makes the loss too large. Rebuilds after an edit are left out: the trials found them about even.
- A crate is built from nothing once in 3.2 suite runs (134 to 429), where the trial of 2026-12-23 kept the level at 2 below one in five to nine.
- The wall time of a whole suite: middle 2.7 s before (129 runs), 3.3 s after (116). `make how-sure MATTERS=1`: +0.6, -0.3 to +1.3, CANNOT
  TELL. The answer does not rest on it: all the suite minutes together, 49, are under a sixth of what the builds saved.

## What else moved

S1947 (17:07Z, 2026-12-26) and S2033 (21:32Z) have trees take unchanged libraries from a cache, and S2118 (16:31Z, 2026-12-27) gives up a tree's own
copies. They account for part of the fall in long builds, and it is not split here. The saving above does not rest on them: it counts only what
was compiled all the same.

What it should take: 134 crates from nothing at the trials' 23.5 s (188 / 8) are 52 minutes. The log has 79 unit-minutes for them, their
libraries counted with them, 1.5 times that, wall seconds on a loaded machine.

## Method

`sh read.sh <scratch dir> <name> <from> <to>` runs S148's scripts and `suites.py` over the event logs of one window. Run over S148's window
it gives S148's figures again (92 long builds, 730 minutes, 559 unit-minutes, 290 runs, 23.1 minutes). All of it is read from `Phase` lines of
pool trees `b<N>`; promotion's own builds are left out.
