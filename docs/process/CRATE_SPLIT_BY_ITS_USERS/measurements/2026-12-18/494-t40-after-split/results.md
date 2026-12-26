# l7r_shared as five crates: compile memory and rebuilds, before and after (494 T40)

Measured 2026-12-18 23:46Z to 2026-12-19 00:28Z on a copy of T40's finished tree over staging's `e18d67e121`, toolchain 1.87.0, the tree's own
profile. "Before" is 494 T16's record (`../494-t16-shared-guard-split/results.md`), the same passes the same day. GB is GiB.

## The harnesses, built clean

| crate | lines | library, two samples | test harness, two samples |
|---|---|---|---|
| l7r_shared, before | 107k | 0.84, 0.84 GB | 1.45, 1.45 GB |
| l7r_base | 15.4k | 0.30, 0.29 GB | 0.38, 0.38 GB |
| l7r_records | 38.2k | 0.40, 0.40 GB | 0.64, 0.64 GB |
| l7r_hooks | 4.2k | 0.19, 0.19 GB | 0.22, 0.22 GB |
| l7r_lane | 14.9k | 0.27, 0.27 GB | 0.37, 0.36 GB |
| l7r_queue | 35.8k | 0.43, 0.43 GB | 0.66, 0.66 GB |

The largest harness is 0.66 GB, 55% under the one crate's 1.45. T16 projected 0.63; 477 T740's real split also came in over the fit.

## After one body edit of `builder_queue.rs`, two samples

| | before | after |
|---|---|---|
| the edited crate's library | 0.61, 0.59 GB | 0.34, 0.34 GB |
| the edited crate's test harness | 1.04, 1.04 GB | 0.49, 0.48 GB |
| its test build, `-j 1` | 54, 62 s | 21, 18 s |
| units the workspace recompiles | 36, 36 | 25, 25 |
| that rebuild, `-j 3` | 129, 102 s | 43, 41 s |

## Crates compiled a commit

`replay.py`, its output `replay.txt`: 32 before, a mean of 27.9 after, over the 383 commits since 2026-12-04 that touched a library file. T16
counted 396 in the same window; the 13 were not looked into.

## What it shows

1. The split is the memory lever T16 projected: no harness of the five passes 0.66 GB.
2. `l7r_guard`, not split here, is now the largest harness of the six: 1.09 and 1.11 GB clean (1.05 and 1.09 before). 494 T41 is its split.
3. An edit of the queue, the most edited piece (192 of the 383 commits), no longer recompiles the crates that name only the others.

## Limits

- The wall times were taken beside other builders, at load 16 to 48 here and 24 to 48 before. `sharedt`'s before ran at a higher load (28 to 48
  against 16 to 21), so part of its fall is the machine's. The peaks and the unit counts do not depend on load.
- The edit is of the queue, the top piece. An edit of `l7r_base` still recompiles every crate on it (35 of them, `replay.txt`).
- A call's time limit cut both clean passes after some libraries. `rest1` and `rest2` finished them with nothing wiped, so each
  rustc still ran clean, but no wall of a whole clean pass was taken.

## To rerun

Copy the tree's files to `<W>/src`, `run.sh` and `wrap.sh` beside it; `run.sh <W> warm`; then `drive.sh <W>`, run again until it prints
`ALL-DONE` (it runs `run.sh` at the path `<W>/run.sh`). `all.sh <W>`, every pass in one go, was not used: a call here ends at 10 minutes.
