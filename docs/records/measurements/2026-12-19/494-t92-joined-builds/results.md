# A builder's check with its builds joined in one cargo call (494 T92, 2026-12-19): not built, it saves nothing

Load this file when: you are about to join `make builder-checks`' test builds or dependents' checks in one cargo call, or to price
one wide build against several in the small lane.

**The answer.** Joined, the builds compile the same units in the same time, 158.5 s against 158.2 over six pairs. The waits the task
counted were the crate-by-crate builds told wide; 489 T47 gives those the small lane. Joined, they go back to a wide slot. At no
gain in speed the replay has the runs 85 minutes longer over the window and every other build waiting 190 minutes more.

## The replay

`joined.py`, over the `Phase` lines of 2026-12-19 01:35Z to 13:35Z: 89 runs, 2,258 builds and checks, 851 minutes of compile with the
waits out. CLOSED LOOP: a run's next build starts the observed gap after the one before it ends (489 T47's replay held arrivals fixed).
Told as T47 tells, four wide places, two of the lane. Joined is one wide call a step and family. Minutes:

| | speed of a joined build | runs, wall summed | their waits | every other build's waits |
|---|---|---|---|---|
| crate by crate | - | 1,198 | 66 | 234 |
| joined | 1 | 1,284 | 151 | 424 |
| joined | 1.1 | 1,195 | 131 | 370 |
| joined | 1.5 | 963 | 83 | 275 |
| joined only where a build of the group is wide already | 1 | 1,229 | 96 | 391 |

So it breaks even for the runs at about 1.1 times the speed, and the others still wait longer. At three wide places joined loses by far
more (`out.txt`). Observed before T47: 980 minutes of slot waits under `builder-checks`.

## The speed

Live, an edit stood in by a `touch`, each arm under a wide slot and the token pool, timed once the slot was held. `ab-pairs.sh`, both
arms of a pair under one hold, the order alternating:

| crates | separate s | joined s |
|---|---|---|
| 9 (`task` and what builds on it) | 34.2 | 34.1 |
| 4 (`lane_tier` ...) | 15.0 | 17.2 |
| 9 | 47.0 | 45.2 |
| 4 | 14.9 | 12.2 |
| 9 | 34.7 | 37.4 |
| 4 | 12.4 | 12.4 |
| sum | 158.2 | 158.5 |

CPU seconds were the same in each pair to within 2. Left out: the first pair, whose separate arm compiled 30 units for 8 (it paid for a
`touch` of the round before). After a joined build the crate-by-crate one compiled nothing, tests and checks both, so the units are the same.

Why no faster: not measured. GUESS: the crates of a group build on one another, so most of the work is a chain either way, and a lone
crate's library and tests already compile side by side.

Round 1 (`ab.sh`), each arm waiting for a slot of its own, cannot settle it: the same arm took 32 and 128 s as the load moved. Its eight
ratios run from 0.92 to 3.97, median 1.17. Its 37-crate pairs, taken once each: tests 256.4 s separate and 236.7 joined, checks 44.7 and 38.9.

Memory: peak anonymous of the whole container (looked at every 2 s) was 2.9 to 4.2 GiB over both arms of the six pairs; the pool bounds the rustc either way.

## Limits

- The 37-crate group, 177 of the window's test-build minutes after joining, has one pair in round 1 and none in round 2.
- The gate family alone was timed. A `touch` moves no content; an edit that moves an interface rebuilds the same units.
- The replay charges nothing for tokens or memory, and no window after T47 existed to check it against.
- A crate with nothing to compile still costs a cargo call: 37 of them 20.9 s (tests) and 14.4 s (checks) in round 1. Joining would
  save those; they are inside the separate arms above.

## Run again

From a tree's root: 489 T47's `phase.py <scratch> <from> <to>`, then `joined.py <scratch>`; `ab-pairs.sh <out file>` (it takes wide slots).
