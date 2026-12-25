# Where the sampler's line on another container's CPU belongs (S168, 2026-12-25)

Load this file when: you are setting or judging the setting `other-cpu-cores`, or measuring again what another container costs our builds.

Window: every sample that carries a CPU reading of another container, 2026-12-16T06:44Z to 2026-12-25T16:11Z: 48,223 samples about 10 s
apart, five containers, none left out. The builds and slot waits are the `build` and `slot-wait` lines of the event logs in that
window. The steps are the sampler log's, from 2026-11-26. The host has 22 cores.

- `other-cpu.py`: the reader; `python3 other-cpu.py <git common dir>/l7r-events 2026-12-25T16:11:42Z` prints `tables.txt`. The samples
  files are rotated, so a later run reads fewer days.
- `steps.txt`: the 31 steps down that named another container.

The reading of 2026-12-21 (501 T10) was not found, so this one was taken again.

## What another container uses

The highest reading of a sample: median 0.12 cores, 95th percentile 0.28, 99th 0.83, 99.9th 1.62, peak 7.11. Over five minutes the
highest mean was 1.71 cores, so nothing in the window stayed over 2.

| line, cores | samples over | bursts | longest burst, s | steps it would take | hours held one down |
|---|---|---|---|---|---|
| 1 | 309 | 86 | 281 | 68 | 6.67 |
| 2 | 28 | 12 | 70 | 9 | 0.88 |
| 3 | 5 | 4 | 43 | 4 | 0.35 |
| 4 | 1 | 1 | 0 | 1 | 0.08 |

The last two columns are worked out with today's waits of 300 s, not observed.

## What it costs our builds

Clock hours with four or more trees held. A build is one that passed and took 20 s or more.

| line, cores | hours under, over | trees held | slot wait, min a tree-hour, median | build, median s |
|---|---|---|---|---|
| 1 | 116, 31 | 7.0, 7.9 | 14.8, 17.6 | 73, 98 |
| 2 | 143, 4 | 7.2, 7.3 | 15.5, 15.4 | 77, 64 |
| 3 | 144, 3 | 7.2, 7.8 | 15.2, 21.1 | 77, 77 |
| 4 | 146, 1 | 7.2, 9.5 | 15.2, 32.6 | 77, 78 |

At 2 cores neither reading is worse over the line. Under it both rise with the trees held, so the rows at 1 do not show that the other
container was the cause.

## The line

The steps taken on CPU fall in two groups: ten at 2.06 to 3.70 cores, and five at 5.73 to 11.45. One wide build of ours used a mean of
7.3 to 7.4 cores (`docs/records/measurements/2026-11-30/build-slots/results.md`), so the upper group is the size of a build. **4** lies just
above the highest reading of the lower group. Nothing measured supports going higher.

## How far to trust it

- Only 4 hours passed 2 cores and 1 passed 4. They show no slowdown; they cannot rule out a small one.
- The builders were one fewer for part of those hours, since the sampler had stepped down, which could hide a cost.
- What a build in another container costs ours is not measured: the samples of the upper group's days are gone but for one reading.
