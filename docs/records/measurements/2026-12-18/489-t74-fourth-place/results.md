# A fourth place for wide builds, on trial: the before half (2026-12-18)

Load this file when: you are judging the fourth wide place (`L7R_BUILD_SLOTS_ROOM`, `rust/gate/crates/rustc/src/rustc/slot/room.rs`),
or measuring the trial's after half.

489 T56's replay (`docs/records/measurements/2026-12-18/slot-queuing/results.md`) gave a fourth place that takes any build 69% less
waiting for a slot, charging nothing for memory or for builds slowed by sharing. The place is open since 489 T74. This is the
window before it, so the same script on a window after it says what it cost.

    python3 -I trial.py 2026-12-17T21:00:00Z 2026-12-18T15:05:00Z      # before.txt

## What changed

- The room slots past the two counted ones are two by default, not one: four wide builds at once.
- The shell's tool builds take the room slots too. Until now they took the two counted ones alone, so the replay's "any build" was
  not true of the third place either. The 439 tool builds of the window had a median of 20 s and a 90th percentile of 170 s.

## Before: 2026-12-17 21:00Z to 12-18 15:05Z, 18.1 h

| figure | before |
|---|---|
| waiting for a slot | 28,770 s (1,591 s an hour), 666 waits, median 20.8 s |
| waiting for a compiler token, the slot already held | 17,080 s (945 s an hour), 1,082 waits, median 4.5 s |
| waits matched to no build | 3,161 s, 34 waits |
| anonymous memory, all samples | median 2.8, 90th 4.3, peak 6.0 GiB |
| anonymous memory with three wide builds running | median 3.9, 90th 4.9, peak 6.0 GiB (1,474 samples) |
| OOM kills | 0 |

| wide builds, from taking the place to the end | builds | median | 90th |
|---|---|---|---|
| test build | 1,374 | 7.9 s | 54.9 s |
| test run and dependents' check (`check`) | 1,104 | 1.9 s | 20.1 s |
| coverage build | 125 | 88.9 s | 184.9 s |
| tool build | 439 | 20.3 s | 170.3 s |
| pre-warm | 1,229 | 6.3 s | 40.6 s |

**The token wait is the figure to watch.** The replay counted the wait for a slot alone. Eight compiler tokens are shared by every
build, two of them kept for the critical path, so an ordinary build has six to ask for. The four wide places and the express lane's
two can now hold all six, and a fourth build may only trade a wait for a slot for a wait for a token. The trial is judged on the two
waits together.

Sharing already shows before the change: a test build that started alone took 2.9 s at the median, one that found two others running
10.8 s, one that found three 32.6 s (25 builds). Builds that meet others are also the busier hours' larger ones, so this is not all
slowdown.

## Reading the after half

Run `trial.py` on at least one working day with the fourth place open, and set it beside `before.txt`. The place goes back
(`L7R_BUILD_SLOTS_ROOM=1`, then the default) on any of these; the numbers are GUESSes:

- an OOM kill, or anonymous memory over 8 GiB with four wide builds running;
- slot and token waits together, an hour, less than a quarter below the 2,536 s before, in hours as busy;
- the median of test, coverage or tool builds up by more than a quarter, for more seconds in all than the waits saved.

Compare hours with like numbers of builds: the before window holds a quiet night, and the hours differ several-fold
(2026-12-18 13:00Z to 17:00Z: 4,778 s an hour for a slot, 842 for a token).

## Limits

- The after half is not measured: the place opens only when this lands and the trees take it up.
- The memory limit was 10 GiB throughout. The GM means to lower it to 8 at times (489 T76); these figures do not carry over.
- A hold's end is its build's `Phase` line, joined by tree, step and crates; 136 of 5,842 holds found none and are left out of the
  seconds and the counts of builds running. A wait is for a slot where it ends within 3 s of a hold, for a token where it starts there.
- The slot wait is 28,770 s here, over every tree; 489 T56's 24,001 s is the wide builds' part of it.
