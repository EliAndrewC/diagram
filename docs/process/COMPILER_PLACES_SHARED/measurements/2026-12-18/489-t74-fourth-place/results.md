# A fourth place for wide builds, on trial: before and after (2026-12-18 and 19)

Load this file when: you are judging the fourth wide place (`L7R_BUILD_SLOTS_ROOM`, `rust/gate/crates/rustc/src/rustc/slot/room.rs`),
or measuring the trial's after half.

489 T56's replay (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-18/slot-queuing/results.md`) gave a fourth place that takes any build 69% less
waiting for a slot, charging nothing for memory or for builds slowed by sharing. The place is open since 489 T74. This is the
window before it, and the same script on a window after it ("The after half", below: the place is kept).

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

## The after half: 2026-12-18 18:15Z to 12-19 13:00Z, 18.8 h (489 T81)

    python3 -I trial.py 2026-12-18T18:15:00Z 2026-12-19T13:00:00Z      # after.txt
    python3 -I raw.py 2026-12-17T12:00:00Z 2026-12-18T18:00:00Z > before.json
    python3 -I raw.py 2026-12-18T19:00:00Z 2026-12-19T13:00:00Z > after.json
    python3 -I match.py before.json after.json                         # matched.txt

**Kept.** Hours as busy waited 44% less a build, and no line on memory or on slower builds was crossed. The evidence is thin: see
"How far this holds".

| whole windows, not matched | before | after |
|---|---|---|
| holds, an hour | 323 | 406 |
| waiting for a slot, an hour | 1,591 s | 7,486 s |
| waiting for a compiler token, an hour | 945 s | 2,255 s |
| waits matched to no build, an hour | 175 s | 1,494 s |
| anonymous memory, peak | 6.0 GiB | 7.3 GiB, with four wide builds running |
| OOM kills | 0 | 0 |
| median test, coverage, tool build | 7.9, 88.9, 20.3 s | 27.8, 107.7, 42.8 s |

The after window has no quiet hour, so these rows compare a busy day with a half-quiet one. The rule (T81's line) pairs each whole hour
after with the hours before of the same mean rustc count and judges the two waits a build. "Same" is taken as within 0.2, a GUESS; 0.1
and 0.3 give 43 to 51% lower. The cold-cache hours, 12-17 18:00Z, 19:00Z and 20:00Z, are left out (the hold marks begin at 18:18Z); the memory limit was 10 GiB throughout.

| hours with mean rustc at least | hours after paired | slot and token waits a build | lower in |
|---|---|---|---|
| 4.0 | 9 of 18 | 36.6 to 20.7 s (-44%) | 9 of 9 |
| 4.5 | 9 of 18 | 36.6 to 20.7 s (-44%) | 9 of 9 |
| 5.0 | 8 of 17 | 40.2 to 22.4 s (-44%) | 8 of 8 |
| 5.3 | 7 of 16 | 42.5 to 24.3 s (-43%) | 7 of 7 |

- With the waits matched to no build counted too, 43 to 45% lower.
- Builds in the paired hours: the median test build went from 17.1 to 24.7 s (up 44%), its mean from 39.6 to 43.6 s: about 4,000 s over
  1,000 builds, against about 64,000 s of waits saved over the 4,001 holds. From 5.0 up the test median fell. Tool builds and coverage
  builds rose by no more than a quarter at the median at any cut-off. The short `check` builds' median rose from 4.0 to 5.5 s (at 5.3,
  3.0 to 5.5), their mean from 13.7 to 14.4 s: about 600 s over 900 builds.

**How far this holds.**

- 7 of the 9 paired hours rest on 12-18 16:00Z, six of them on it alone: an hour of 193 holds waiting 43.8 s each.
  It was not a cold-cache hour (`cold.py`: 17 of its 18 test builds repeated crates already built in their tree), but its builds were
  few and large, 135 s at the median, and large builds keep the others waiting longer. Without it 3 hours
  pair at 4.0, 31% lower, and one at 5.3, with no change.
- Half the hours after are busier than any hour before and have no pair.
- Pooled instead of paired, the sign changes with the cut-off: 56% higher at 4.0, 7% higher at 4.5, 19% lower at 5.0, 21% lower at 5.3.
- AN HOUR, the paired waits rose 11 to 22%: more builds were asked for. The first falsifier below was worded by the hour and would
  have fired; T81's line replaced it with waits a build.
- The fourth place itself raises the rustc count the hours are matched by, and 489 T57, T61, T79 and T80 landed around the same time.
- A firm answer needs the setting alternated (`L7R_BUILD_SLOTS_ROOM` 1 and 2) over like hours.

## Limits

- The memory limit was 10 GiB throughout. The GM means to lower it to 8 at times (489 T76); these figures do not carry over.
- A hold's end is its build's `Phase` line, joined by tree, step and crates; 136 of 5,842 holds found none and are left out of the
  seconds and the counts of builds running. A wait is for a slot where it ends within 3 s of a hold, for a token where it starts there.
- The slot wait is 28,770 s here, over every tree; 489 T56's 24,001 s is the wide builds' part of it.
