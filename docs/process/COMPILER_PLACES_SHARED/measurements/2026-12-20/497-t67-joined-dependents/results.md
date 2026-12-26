# The dependents' test step of a builder's check: where its minutes go (497 T67, 2026-12-20)

Load this file when: you are judging or re-measuring the joined run of `test --dependents` (`rust/gate/crates/rustc/src/rustc/kept/joined.rs`).

**The answer.** The step asked one run of the tool a crate. A quarter of it was neither compiling nor testing: each run read the tree's
files and code views again. Joining the builds alone compiles little faster; one run over every crate takes out the reading and the waits.

## The step, read from the logs

`gaps.py`, over the `Phase` lines of two checks on 2026-12-20:

| run | crates | wall s | builds s, waits in them | of it waiting s | tests s | neither s | ahead of a crate's telling s |
|---|---|---|---|---|---|---|---|
| r659 (b7), from 07:20:31Z | 26 | 1,325 | 800 | 111 | 179 | 340 | 324 |
| 498 T02 (b1), 07:23Z to 08:04Z | 37 | 2,508 | 1,673 | 253 | 334 | 497 | 488 |

The gap ahead of a telling is read in the code as the run's own start: the run lock, the tree's content ids, the code views. Its parts
were not timed apart.

## The compile, joined against crate by crate

`ab.sh`, 494 T92's pairs again now that idle tokens are lent (494 T22), both arms of a pair under one hold, the order alternating:

| crates | separate s | joined s |
|---|---|---|
| 9 (`task` and what builds on it) | 60.1 | 44.2 |
| 17 (`plan` and what builds on it) | 78.9 | 78.1 |
| 9 | 54.2 | 40.8 |
| 17 | 178.4 | 184.0 |
| sum | 371.6 | 347.1 |

The same units in each pair (18 and 34). 1.07 times as fast over all, under the 1.1 at which T92 set its break-even; but T92 priced a
joined build's wait for a wide place, and there are no places now.

## After a joined build, what a crate's own build compiles

`guard.sh`: one joined test build of the guard's 9 crates compiled 17 units; each crate's own build after it compiled none
(`guard-out.txt`). So the features one call turns on over that family are the ones each crate's own call asks. The gate's: 494 T92 saw
the same.

## Limits

- Four pairs, on a machine other builders were using (load 12 to 71); the last pair met the highest load. A `touch` stood in for the edit.
- One hold a pair leaves out the waits crate by crate, the 8 to 10% of the step in the table above.
- NOT MEASURED: the step after the change. The task's falsifier reads it over a day: its minutes, waits counted, not lower.

## Run again

From a tree's root: `gaps.py <git common dir> <from> <to> <tree>`; `ab.sh <out file>` and `guard.sh <out file>` (each takes a slot and the machine's tokens).
