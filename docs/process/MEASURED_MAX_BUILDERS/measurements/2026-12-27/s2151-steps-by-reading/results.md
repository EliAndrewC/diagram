# What could be limited in place of the builders the sampler takes away (S2151, 2026-12-27)

Load this file when: you are changing what `MEASURED_MAX_BUILDERS.stepped_by_sampler` answers, or asking what fills the process slots.

Window: every step the sampler logged, 2026-11-30T09:17Z to 2026-12-28T03:52Z: 271 steps down, none left out. The samples (about 10 s
apart) go back to 2026-12-19T04:24Z only, so 12 of the 46 steps below have no sample left. The host has 22 cores.

- `steps.py <git common dir> <end, UTC>`: the reader; it printed `steps.txt`. The samples rotate, so a later run reads fewer days.
- `limit.py` (memory by compilers at work) and `threads.py` (a program's threads, started on its own): `limit-and-threads.txt`.

## What each reading cost

A builder-hour is one builder fewer than the recorded count for an hour. The recorded count came to 3,943 builder-hours in the window.

| reading | steps down | builder-hours | median, min | what used the thing up |
|---|---|---|---|---|
| the process slots | 26 | 6.0 | 11.5 | bursts of `bash`, `git` and headless Chromium over a standing load of `claude` threads |
| a lowered memory limit | 5 | 5.9 | 80 | the compilers |
| another container | 15 | 3.6 | 10 | the other container's own work |
| readings no longer used | 225 | 234.2 | | memory in use 173.1, build-slot waits 43.9, another container's io 12.4, the host's io 4.9 |

The three readings still in force took 15.5 builder-hours, 0.4% of the count's. In the steps with samples, as many trees were held as the
count left nearly all the time, so a builder was really kept out; the step of 2026-12-27 is the exception, with 2 trees held of 11. Trees
held for repairs are in that figure, so it is the most it can be.

## The process slots

- **8 of the 26 answered the old line of half the limit** and would not be taken today. The other 18: 15 on 2026-12-22, and one each on
  2026-12-04 (no sample left), 2026-12-23 and 2026-12-28.
- **The standing load is `claude`**: 24 threads a process, 450 to 755 at the steps since 2026-12-22, a third to a half of the line of 1,433. It is the largest name
  at 21 of the 23 steps with a sample. It is the work itself, and hardly rises at a step.
- **What rose on 2026-12-22**: Chromium at 6 of the 15 steps (49 to 240 threads more than in the ten minutes before), `git` at 4 (51 to 195),
  `bash` at 4 (48 to 137), nothing at 1. No one action explains them all.
- **They were short**: the middle one stood 54 slots over the line, and all were back under it within 143 s, 9 of the 15 within 30 s. The builder was gone for
  10 to 27 minutes.
- **2026-12-23**: one test program of the landing crate (`l7r_gate_land_r...`) ran as 859 processes, 1,043 a minute later. A fault, seen once.
- **Since 2026-12-25 it is the compiler cache.** Each run starts an `sccache` server of its own, with 46 threads; up to 23 stood at once, 908
  threads. Of the 294 samples over 1,433 slots since then, 9 would still be over it without them. They stepped nothing, because the
  container's limit was 4,096 (from 2026-12-23T01:03Z). It has been **2,048 again since 2026-12-27T10:49Z**, and the step of 2026-12-28T03:50Z
  came with 299 such threads of 1,558, while the builders were starting again after a quiet night.
- No fork has failed on the limit in the container that began 2026-12-27 (`pids.events`, `max 0`).

What a limit on the action would give, each tried by itself:

| action | threads now | limited | how |
|---|---|---|---|
| `sort` (this container's is uutils') | 24 | 3 | `--parallel=1`; `RAYON_NUM_THREADS` changes nothing |
| an `sccache` server | 46 | 22 | started on 4 cores or fewer; it only reads and writes the cache |
| Chromium | 12 a process, 5 to 24 processes | not tried | a number of browsers at once |

## A lowered memory limit

The compilers are what filled it. On 2026-12-22, with the limit at 8 GiB and 5 the margin:

| compilers at work | samples | GiB, median | GiB, most | over the margin |
|---|---|---|---|---|
| 0 | 144 | 3.84 | 4.89 | 0 |
| 1 to 4 | 381 | 4.50 | 5.79 | 45 |
| 5 to 8 | 143 | 4.99 | 6.29 | 71 |
| 9 or more | 100 | 5.56 | 7.61 | 69 |

Something limits them already: `COMPILER_PLACES_SHARED.limit_lowers_places` cuts the places to 4 at the same moment. So the builders are
taken away beside it, for what it is there to do. But on that day it did not hold: 10 to 14 compilers ran at once in nine of the ten stretches of
80 samples. Why is not known. Since S1862 (2026-12-26) a waiting build reads the count again at each look; no lowering under load has
come since, so whether 4 places now hold is **not seen**.

## Another container

Nothing of ours uses it up, so there is no action of ours to limit but the compiles, 7 or 8 at a time in the steps with samples. S168
(`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-25/s168-other-cpu/`) found no slower build while another container used 2 to 4 cores. Its line is 4 now, and 10 of the 15 steps were under that.

## What follows

1. The step on a lowered limit can go once 4 places are seen to hold: S2244.
2. The step on another container has no loss it is known to prevent: S2244.
3. The slots: limit the `sccache` servers' threads, `sort`'s and the browsers at once, then judge whether the step is still needed: S2242.
4. The container's own limit back at 4,096 would have left one step of the 17 since 2026-12-22, the fault of 2026-12-23. It is set outside
   this repository.

## How far to trust it

- A sample names five programs. A name outside them counts here as the fifth's threads, so each rise is the least it can be. What a `bash` or
  `git` was run for is not recorded.
- Four of 271 steps ended with no event in the logs that says why; 26 more were taken to end where the sampler ended or a count was set by hand.
- Nothing here says that a builder more would have landed more in those hours.
