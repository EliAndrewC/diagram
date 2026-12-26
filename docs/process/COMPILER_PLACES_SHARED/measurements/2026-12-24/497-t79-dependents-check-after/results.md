# The dependents' compile step a day after it was joined (497 T79, 2026-12-24)

Load this file when: you are judging what 497 T76's joined `check --dependents` was worth, or whether a compile over many crates in
`make builder-checks` is worth joining again.

**The answer.** Lower: T76's falsifier did not fire. Over the day after it reached develop, a step of five or more crates took 123 s, waits
counted, against 346 s over the day before. Nothing goes back to one call a crate, and nothing is left to go back: 516 T19 took the step
itself out of `make builder-checks` on 2026-12-23.

## What was read

T76 (`a633fc0992`) reached develop at 2026-12-20T10:35:35Z (develop's reflog: the first entry holding it). `steps.py`
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t76-dependents-check/`) cut the steps, unchanged; `joined.py` here runs it and sums those of five
or more crates, all of them read, none sampled. The builder waits on the whole step, its check being in the foreground.

| day | steps | crates | wall s | waiting s | cargo s | wall a step s | wall a crate s | waiting a crate s | cargo a crate s |
|---|---|---|---|---|---|---|---|---|---|
| before, to 2026-12-20T09:50Z | 178 | 2,892 | 61,603 | 37,595 | 23,785 | 346 | 21.3 | 13.0 | 8.2 |
| after, to 2026-12-21T10:35Z | 136 | 3,068 | 16,786 | 5,458 | 11,077 | 123 | 5.5 | 1.8 | 3.6 |
| the second day, to 2026-12-22T10:35Z | 91 | 2,197 | 16,322 | 5,305 | 10,665 | 179 | 7.4 | 2.4 | 4.9 |

The before is T76's own, read again to the second (`before.txt`; the day after in `after.txt`). Of the 136 steps after, 123 made a joined
call: 14,606 s over 2,862 crates, 5.1 s a crate. Of the 13 that made none, 10 compiled nothing (40 s in all).

The three sizes, wall seconds a crate, before and after: 5 to 9 crates 27.0 and 9.6; 10 to 19, 25.8 and 5.5; 20 and over, 18.2 and 4.9.

## With T75's reading

The same checks' next step, the dependents' tests, fell from 72.5 s a crate to 19.7 over nearly the same days
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-21/497-t75-dependents-tests-after/results.md`). It too has left the builder's check (516 T03).

## Limits

- Not T76's alone: 497 T96's ninth token reached develop at 2026-12-20T17:02Z and cuts waits, and the other builders' load differs by day.
  Waits are 11.2 of the 15.8 s a crate that fell. Cargo's own seconds, which no wait is in, fell by more than half, where T76's four
  pairs on one machine load gave 1.20 times: so the day's load, or what was owed, is in that fall too. How much is T76's was not measured.
- One day against one day, not pairs.

## Run again

From a tree's root: `python3 -I joined.py <steps.py> <git common dir> <from> <to>`, the days being 2026-12-19T09:50Z to 2026-12-20T09:50Z,
then 2026-12-20T10:35:35Z and 2026-12-21T10:35:35Z, a day each.
