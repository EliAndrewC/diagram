# The compile places a promotion's test run takes (502 T51, 2026-12-22)

Load this file when: you are judging or re-measuring the joined test builds of the correctness tier's `rust-changed`
(`rust/gate/crates/rustc/src/rustc/kept/joined.rs`).

**The answer.** In the day to 2026-12-22 21:55Z the tier waited 69 minutes for compile places, 56 of them at a build past its crate
family's first. One cargo call a family makes those later builds in the first one's place, so those 56 minutes are what can go.

## The day

`waits.py 2026-12-21T21:55Z 2026-12-22T21:55Z`, over the `Phase` lines of the tier's tree (`out.txt`, every run a row):

| what | figure |
|---|---|
| runs | 89, the last still going at the window's end |
| builds asked, and those that compiled something | 1,229 and 975 |
| time in builds, their waits counted | 40,067 s |
| waiting for a place | 4,143 s |
| of it, at a build past its family's first in the run | 3,346 s |

The waits are uneven: 18 of the 89 runs hold all of the 3,346 s, and the two longest waits past a first build are 753 s
(from 23:21Z) and 649 s (from 01:03Z). check-3587, the run the task names, is the row of 20:12:29: 15 builds, 369 s waiting, 348 of them past a family's first.

## What it does not show

- The saving after the change is NOT MEASURED: the change is not in the tier's tree yet. The 3,346 s is the most it can take off a
  day like this one, and a day with fewer builders beside the tier waits less.
- Whether a joined build compiles faster was not timed again. 497 T67 timed it at 347 s against 372 over four pairs
  (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t67-joined-dependents/results.md`).
- A run is told from the next by the lane log's tier events and by a crate built twice, so a run cut short and begun again on other
  crates between two events would read as one.

## Run again

`python3 waits.py <from UTC> <to UTC>`. After the change a family's joined call is one `build` line naming several crates, and each
crate's own line after it reads `compiled` 0.
