# Where the process-slot step-down line belongs (499 T09, 2026-12-20)

Load this file when: you are setting or judging `l7r_base::pids::DOWN_FRAC` (the sampler's builder step-down on process slots) or
`REFUSE_FRAC` (the tree handout's refusal), or re-measuring the container's process count under load.

Window: every sample of the repository's sampler from 2026-12-15T01:32Z to 2026-12-20T14:31Z, 44,408 samples at about 10 s
(`<git common dir>/l7r-events/samples/mem-samples*.jsonl`, the five files), each sample's `pids.current`, `held` (the pool trees
held) and `pid_top`. The steps are the sampler log's (`samples/sampler.log`). Limit: `pids.max` 2,048 throughout.

How far to trust it: a sample every 10 s sees no burst shorter than that, so a peak between two samples is unseen. The one direct
reading of a fork failing is the cgroup's `pids.events` `max` counter, read 0 at 14:31Z, with the container's PID 1 started
2026-12-17 13:15Z: no fork has failed on the limit in the 3 days and 1 hour since.

## How many processes a full load reaches

| pool trees held | samples | median | 99th | peak |
|---|---|---|---|---|
| 0 | 1,740 | 120 | 338 | 481 |
| 2 | 7,148 | 187 | 459 | 670 |
| 4 | 4,081 | 255 | 533 | 764 |
| 5 | 5,494 | 311 | 612 | 814 |
| 6 | 9,824 | 451 | 773 | 1,261 |
| 7 | 6,068 | 489 | 822 | 1,163 |
| 8 | 1,831 | 511 | 769 | 990 |

Over all samples: median 312, 90th 526, 99th 721, 99.9th 892, peak 1,261 (62% of the limit, 2026-12-20T11:00:16Z). Seven samples
passed 1,024; none passed 1,262. The nearest any came to 2,048 is 787 tasks short of it.

## What the samples over 1,024 were

Each was one or two samples of a burst, gone within 20 to 40 s, of `bash` and `git` processes (a hand-in's or landing's git
fan-out), never a level that held:

| time | before (10 s earlier) | the sample | next | the leading names |
|---|---|---|---|---|
| 05:52:55Z | 618 | 1,080 | - | bash leading |
| 10:47:00Z to 10:47:23Z | - | 1,025, 1,093, 1,051 | 891, 923, 693 | bash 144, git 75 |
| 11:00:16Z | 715 | 1,261 | 1,033, 874, 836 | bash 218, git 115 |
| 14:15:05Z | 615 | 1,163 | - | claude 263 leading |

The largest rise between two samples was 548 tasks (14:14:55Z 615 to 14:15:05Z 1,163; 11:00:04Z 715 to 11:00:16Z 1,261 is 546).

## What the 0.5 line did

It stepped the builders 6 -> 5 three times on 2026-12-20 (05:52:55Z at 1,080, 10:47:00Z at 1,025, 14:15:05Z at 1,163), each given
back 10 to 10.5 minutes later at 440, 502 and 482. Each step answered a burst already over by the next sample or two, so it relieved
nothing: the burst was gone before a builder could be withheld, and the builder was lost for the 10 minutes of `PIDS_UP_S`.

## The line

A fork fails at 2,048. The line a step-down should guard is the sustained count from which one more burst of the largest seen still
fits: 2,048 - 548 = 1,500, or 0.73 of the limit. **0.7 (1,434 at 2,048) is the line this record sets** (GUESS, measured: under it by
one largest burst, 1,434 + 548 = 1,982; no sample of the window passed it, so none of the three steps would have fired). Half is
not right: the full load's peak sits at 62%, its 99th at 40%, and every pass of 50% was a burst of seconds, not a level.

`REFUSE_FRAC` 0.75 (1,536) stays: the handout's refusal reads a single sample, and 1,536 + 548 = 2,084 is past the limit, so a
burst at that level could fail a fork; it stands above the step-down line, as the step-down's own reasoning wants.

The change itself (`DOWN_FRAC` 0.5 -> 0.7 in `rust/guard/shared/base/src/pids.rs`, its GUESS comment citing this record, and the
tests that render `0.5 of pids.max (1024)`: `sampler/adjust/tests/pids.rs`, `sampler/adjust/tests/reasons.rs`) is code, left to a
Rust builder; `docs/process/audits/builder-count-auto.md`'s threshold line names the knob's value and follows it.

Reopen it if: `pids.events` `max` rises (a fork failed), or a sample passes 1,434 and holds there, or a rise between two samples
passes 614 (2,048 - 1,434).
