# The builds a crate's added dependency leaves behind, 2026-12-22

How got: the built rule (`sweep/dead.rs`, its (d)) as the guard's own `--scratch-sweep dead-dry` and `dead` from tree b2, UTC times. The
host session's figures are `host-summary.jsonl`, written by its `diagram-dead-builds.py` (07:32 local time) before the rule existed.
Sizes are blocks on disk, decimal GB.

| figure | value |
|---|---|
| the host session's script | 95.7 GB, 3,935 of 14,475 units, 41 profiles; the rule before this task finds 0.5 GB of it |
| the dry run (`dry-run.txt`) | 96.9 GB in 38 profiles; 1,735 s at load 40 to 60, the cache's disk saturated, partly by this task's own copies |
| the real run (`real-run.txt`), 14:21 to 14:41 | 82.2 GB removed; free space 25.4 to 107.0 GB |

By tree, GB, the dry run and then the host session: check 13.2 and 12.5 in the task line (13.2 in `host-summary.jsonl`), b3 13.2 and 13.1,
b1 12.7 and 12.7, b5 11.8 and 11.8, b7 11.4 and 11.4, b6 11.3 and 11.2, b2 10.4 and 10.4, land 5.4 and 5.4, b4 5.0 and 5.0,
coordinator 2.1 and 2.1; light2 0.3, diagram 0.2 and b9 0.1.

## A copy of one profile

b2's `tool` profile (478 units, 6.0 GB) copied twice, one copy swept: 111 units and 2,992.5 MB went (`swept-units.txt`), the very units
the host session's script lists there. Then `cargo build --profile tool -p l7r_guard -p l7r_gate` in each, one after the other:

| copy | units compiled | seconds |
|---|---|---|
| unswept (`compiled-control.txt`) | 59 | 494 |
| swept (`compiled-swept.txt`) | the same 59, and 3 more | 463 |

The 3 are `l7r_guard_upkeep` and the 2 of `l7r_guard`: cargo's log gives as its reason that `scratch_sweep_hooks.rs` changed, which this
task's builder edited between the two builds. None of the units compiled is one the sweep took. The seconds are one run each on a
loaded machine, so they show no difference either way. The builds ran cargo outside `make`, from a script.

## The real run

Builds ran in b4, b5, b6, b7, check and land as it was started. Left for the next start: most of `b3/debug`, part of `check/debug`, and
all of `b6/tool` and `check/tool`, 659 units of the host session's lists. That a build held them, or their tree's files moved, is
inferred from the rule: the sweep does not say which.

After it, b2's next build of the guard took 161 s, waits included, and compiled 3 units, the ones edited since. No earlier figure for
the same build was taken. Of the units the host session listed, none outside those four profiles stands again, so no build in any
tree had needed one back (looked at once, within minutes of the run's end).
