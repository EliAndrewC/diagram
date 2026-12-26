# The dependents' test step a day after it was joined (497 T75, 2026-12-21)

Load this file when: you are judging whether 497 T67's joined `test --dependents` (`rust/gate/crates/rustc/src/rustc/kept/joined.rs`)
stays, or re-reading the step's minutes.

**The answer.** Lower: T67 stays. Over the day after it reached develop, the step took 19.7 s a crate, waits counted, against 72.5 s
over the day before, on the checks with five or more dependents.

## What was read

T67 (`40f50fc562`) reached develop at 2026-12-20T10:13:18Z (develop's reflog: the first entry holding it). `steps.py` read every
`make builder-checks` `Phase` line in the event logs from then to 2026-12-21T10:13:18Z, and the day before it the same way. A check is
cut where its format step opens; its dependents' test step is its `build`, `test` and slot lines after its last dependents' compile
(`check`), kept where they name five or more crates and run a test. The split is `gaps.py`'s (`2026-12-20/497-t67-joined-dependents`),
but waiting counts the short lane's waits (`slot-small`) beside `slot-wait`. Every such check in both days was read, none sampled.
`before.tsv` and `after.tsv` hold one row a step.

| day | steps | crates | wall s | builds s | of it waiting s | tests s | neither s | wall a crate s |
|---|---|---|---|---|---|---|---|---|
| before, to 2026-12-20T10:13Z | 78 | 1,205 | 87,375 | 67,854 | 37,173 | 6,346 | 13,072 | 72.5 |
| after, to 2026-12-21T10:13Z | 54 | 786 | 15,496 | 8,761 | 1,570 | 2,767 | 3,774 | 19.7 |

The 52 steps after with a joined build (the tree held T67's code) took 14,454 s over 762 crates, 19.0 s a crate. Steps of 20 crates or
more: 26 before, 52,729 s over 758 crates (69.6 a crate); 13 after, 7,185 s over 412 (17.4 a crate). The task's own befores, read the
same way: r659's step reads 1,358 s here (1,325 by `gaps.py`, which starts at the tree's first line); 498 T02's run is not cut out here,
as it has no `check` line.

## Limits

- Not T67's alone: T76 joined the dependents' compiles 22 minutes after it (10:35Z) and 497 T96's ninth token reached develop at
  17:02Z, both cutting the waits. Most of the fall is in the builds and their waits, 56.3 s a crate to 11.1; the reading T67 took out,
  "neither", fell 10.8 to 4.8, and the tests 5.3 to 3.5.
- A check whose dependents' compile was kept green writes no `check` line, so its step is not cut out: 23 such checks before, 41 after.
  Read whole, those testing five crates or more took 862 s on average before and 249 s after: the same way.
- The load of each day differs (other builders, the lane's gates); one day each, not pairs.

## Run again

From the git common directory's parent: `python3 -I steps.py <git common dir> <from> <to> [<least crates>]`.
