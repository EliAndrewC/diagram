# What the long test builds of the pool trees compile, and why (S148, 2026-12-26)

494 T36 found that on 2026-12-24 a few test builds over 5 minutes held half of the pool trees' compile minutes, and left their causes unread.

**Answer.** Two causes hold nearly all of it, about even in the long builds: an edit in a crate that some 50 others are built on, and crates
of which the tree kept no build. The largest part a setting can take away is the optimizing of the guard's eight crates, 30% of the long
builds' compiler time and 21% of all. S1594 took it from the costliest crate, S1906 has the other seven.

## The builds, waits taken out

| test builds of pool trees | 2026-12-24T08Z to 12-25T08Z | 2026-12-25T22:30Z to 12-26T11:05Z |
|---|---|---|
| all: count, minutes | 2,481, 2,571 | 3,558, 2,065 |
| over 5 min: count, minutes, share | 158, 1,350, 53% | 92, 730, 35% |
| over 10 min: count, minutes, share | 40, 510, 20% | 18, 236, 11% |

The build lines of the first day name no crates (they do since S1590, 2026-12-25), so its 158 could not be read for causes. The second window
is read in their place. It is 12.6 h, not a day, and holds several landings that changed features and paths and so built much once.

## Why each crate was compiled, by cargo's reason

Compiler minutes, each crate's own seconds summed, so crates compiled side by side count apart. 90 of the 92 long builds name their crates.

| | builds over 5 min | all builds |
|---|---|---|
| a crate below it moved | 472 | 1,397 |
| the tree kept no build of it | 510 | 1,046 |
| its own edit | 10 | 198 |
| any other reason | 7 | 21 |
| **sum** | **999** | **2,663** |
| of the sum, the guard's eight crates at opt-level 2 | 298 | 559 |

In 50 of the 90 the first cause is the larger, in 40 the second.

- **A crate below moved.** Where one file set it off, `l7r_text` did for 416 minutes and `l7r_records` for 247. The edits of `l7r_text` are
  spread over some 65 tasks, the most for one 41 minutes: most are a base that moved, not the task's own work. Cutting the shared
  crates further was modeled at 5% of the lines at the most and declined (`docs/process/audits/shared-crate-cuts.md`); nothing here reopens it.
- **No build kept.** 383 of the 1,046 minutes are the guard's crates at level 2.
- **The guard's crates.** 114 of their test builds were from nothing, to 290 runs of their suites, which took 23 minutes in all: one to
  2.5, where the trial of 2026-12-23 kept them at 2 unless it was over one to five to nine. This is a second reading of what S1594 found.

## What was not done

A trial of the eight crates at 0 was started and stopped once S1906 was seen to be at work on it; it gave no figure. The effect
over a day after is S1917's.

## Method

`phases.py <from> <to>` keeps the window's `Phase` lines under `/tmp`; `long_builds.py <that file>` prints the builds and each long one's
crates; `causes.py` and `guard_builds.py` read the second window's file. A wait inside a build is taken out of it, overlapping waits once.
A crate's seconds run on a loaded machine, so they are not processor time.
