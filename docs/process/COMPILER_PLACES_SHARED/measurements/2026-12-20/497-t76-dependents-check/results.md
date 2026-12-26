# The dependents' compile step of a builder's check: what its crate-by-crate calls cost (497 T76, 2026-12-20)

Load this file when: you are judging or re-measuring the joined run of `check --dependents` (`rust/gate/crates/rustc/src/rustc/kept/joined.rs`).

**The answer.** A joined call pays. Waiting was 61% of the step, and joined the compile itself was 1.20 times as fast.

## The step over a day, from its `Phase` lines

`steps.py`, every `make builder-checks` from 2026-12-19T09:50Z to 2026-12-20T09:50Z (`steps-out.txt`):

| crates in the step | steps | wall s | waiting s | cargo s |
|---|---|---|---|---|
| 1 | 19 | 1,474 | 1,214 | 260 |
| 2 to 4 | 31 | 3,379 | 2,035 | 1,343 |
| 5 to 9 | 81 | 16,248 | 9,449 | 6,766 |
| 10 to 19 | 37 | 12,363 | 8,522 | 3,820 |
| 20 and over | 60 | 32,993 | 19,624 | 13,199 |
| all | 228 | 66,456 | 40,843 | 25,388 |

Median step 210 s, the 90th percentile 607. 1,465 waits passed half a second. 225 s lay between the crates: the step reads the tree once
already, so the start-up that 497 T67 took out of the tests' step is not here.

## One wait a family, estimated

`lanes.py` (`lanes-out.txt`): the waits as they were, against one wait for each family with two or more crates to compile, priced at the
common tokens' mean wait (low) and at that family's own longest wait (high). No forecast: other builds would have stood elsewhere.

| window | waits as they were s | one a family, low s | high s |
|---|---|---|---|
| the day | 40,843 | 10,208 | 24,460 |
| from 07:00Z on 2026-12-20, no places (494 T22) | 4,570 | 2,046 | 2,801 |

## The compile, joined against crate by crate

`pairs.sh` (`out.txt`), both arms of a pair under one slot hold, the order alternating, a `touch` standing in for the edit. The joined arm
counts each crate's own `cargo check` after the joined call, as the step runs it:

| crates | separate s | joined s (call + own after) |
|---|---|---|
| 9 (`task` and what builds on it) | 23.1 | 25.6 (24.0 + 1.6) |
| 17 (`plan` and what builds on it) | 44.8 | 32.9 (29.5 + 3.4) |
| 9 | 25.6 | 27.1 (24.9 + 2.2) |
| 17 | 41.4 | 26.9 (23.2 + 3.7) |
| sum | 134.9 | 112.5 |

The gain is the 17-crate pairs'; the 9-crate pairs lost 2.5 and 1.5 s. The same units in each pair (18 and 34), and every own check
after a joined call compiled none.

## The joined step, live once

This task's own check, 2026-12-20T09:59:46Z to 10:00:21Z, 8 crates: one wait of 6.1 s, one call of 21.4 s, then each crate's own check,
each compiling none. No run of the old step on the same change to set beside it.

## Limits

- Four pairs, on a machine other builders were using (load 22 to 33). A second copy of the script ran for 20 s of the warm-up, which
  is in no figure here.
- The guard's family was not timed, nor what its crates' own checks compile after a joined one; where one compiles more, its own check
  still judges it.
- NOT MEASURED: the step after the change. The audit entry's falsifier reads it over a day.

## Run again

From a tree's root: `steps.py <git common dir> <from> <to>`, `lanes.py` with the same words, `pairs.sh <out file>` (takes a slot and the
machine's tokens).
