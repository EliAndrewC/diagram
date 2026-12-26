# The waits for a compiler place, two days after the longest waiter goes first (S1276, 2026-12-26)

Load this file when: you are judging `COMPILER_PLACES_SHARED.longest_waiter_first` (511 T81), or asking why a build that came later was served first.

**The answer.** Waits over 30 minutes fell from 24 to 8 in two days, the longest from 5,540 s to 2,726 s, and later-come waits served first
fell by half. The waiting itself hardly fell (314,870 s to 291,613 s): it moved to waits of 3 to 30 minutes, as 502 T47 said it would.
All 8 long waits were still passed. For 29 of their 76 passes a reason shows; for 47 none does, because no log line says which line a
build stood in. So whether a build is still passed by a later one of its own kind, the decision's reopening test, cannot be told.

## The windows

- Before: 2026-12-21T13:00Z to 12-23T13:00Z, 502 T47's own. `spread.py` run again on it prints 502 T47's table to the figure.
- After: 2026-12-24T00:00Z to 12-26T00:00Z. 511 T81 was committed at 12-23T23:07Z; the Rust half of the line had come at 19:12Z (511 T22).
- Every `slot-wait` line of a builder tree in the event log was read, none sampled: 2,382 waits before, 1,874 after.
- A builder's check waits on each of these waits. Whether a landing waited on that builder was not measured.

## The spread

| wait | waits, before / after | seconds, before / after | later-come waits of other trees that ended first: median, most, before / after | passed at least once, before / after |
|---|---|---|---|---|
| under 60 s | 1,601 / 1,000 | 24,937 / 19,424 | 0, 4 / 0, 2 | 9% / 4% |
| 60 to 170 s | 403 / 399 | 41,042 / 42,583 | 0, 6 / 0, 4 | 41% / 14% |
| 170 to 600 s | 261 / 353 | 81,082 / 116,746 | 1, 19 / 1, 7 | 69% / 51% |
| 600 to 1,800 s | 93 / 114 | 96,177 / 95,204 | 4, 48 / 3, 10 | 82% / 89% |
| over 1,800 s | 24 / 8 | 71,632 / 17,656 | 13, 32 / 9, 18 | 96% / 100% |

Passes over the waits of 170 s or more: 1,520 before, 768 after. Moving the after window five hours later leaves the 8 and their 17,656 s as they are.
From 2026-12-25T03:00Z to 12-26T05:00Z no wait passed 30 minutes.

## Who passed the eight

`passers.py` finds the compiler token each wait ended in, and the slot its build then ran in, from the slots' marks (`holds.jsonl`). A pass
is one later-come wait served before one long wait, so one build can pass several.

| what the marks show of the later build | passes |
|---|---|
| a short build, on the short builds' own token or in their lane: by right | 10 |
| begun under another count of places | 19 |
| the same count, no reason shown | 47 |

- **Another count of places.** A waiter keeps the count it began with, and stands in line only with builds that began with the same one
  (`slot/pool.rs`, `of` and `kind`). The setting was changed nine times on 2026-12-24. Tree b4 began to wait at 14:49:06Z under 4 places and
  waited 2,170 s; the setting then stood at 8, 5 and 8, and 16 builds begun under those counts went first. The other 3 passed b1, begun under 2.
- **No reason shown.** A prioritized task's build goes first by right (up to 8 names at once), and leaves no mark of it. In the two waits of
  2026-12-25T00:15Z the two that were passed ended in the order they began, which fits two lines, a prioritized and an ordinary one.
  That is a guess: the list of names is written over, so who was on it then cannot be read.
- The other causes that could hide in the 47: a run of a tool built before the line (it takes any free token), a further critical build, or a fault.

## What it does not show

- The two windows differ in more than the line: the places stood between 2 and 10 in the second, and since 12-24T01:01Z a run waits once for
  all its builds, which makes fewer and longer waits. The fall is not the line's alone.
- A wait still going on at a window's end is not in it.

## Run again

`python3 docs/process/CHECK_OUTLIVES_ITS_CALL/measurements/2026-12-23/502-t47-cut-waits/spread.py <from UTC> <to UTC>`, and
`python3 passers.py <from UTC> <to UTC> [<how many of the longest to list>]`. The marks go back three to four days only.
Since S1860 the waits name their line, and `passers.py` tells a pass by it where both do; on the window above it prints the table's figures still.

Filed: S1860, the line a build stood in written on its `slot-wait` line; S1862, a waiter reads the count of places again at each look.
