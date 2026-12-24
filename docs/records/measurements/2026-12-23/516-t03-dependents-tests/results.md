# The tests of the crates built on a changed one, in builders' checks (516 T03)

2026-12-23. Question: in `make builder-checks`, how much of the building repeats work, and what do the tests of the dependents (the
crates built on a changed one) cost and catch? The window is 2026-12-22T14:45Z to 2026-12-23T14:45Z: 182 runs of the checks.

**Answer.** Building the dependents' tests took 792 minutes, 715 of them net of waits for a compile place, and running them 268 more. That
is as much building as the builders' own crates took (725). Exact repeats are small. 40 of the 65 red tests were in two crates and came
back in task after task.

Method: `python3 -I split.py 2026-12-22T14:45 2026-12-23T14:45`, over the event log's `Phase` lines of `make builder-checks`.

| step | whose crates | lines | minutes | less waits | crates compiled | red lines |
|---|---|---|---|---|---|---|
| test build | the builder's own | 429 | 1,596 | 725 | 1,730 | 12 |
| test build | dependents | 2,078 | 792 | 715 | 2,507 | 6 |
| test run | the builder's own | 391 | 221 | 221 | - | 30 |
| test run | dependents | 1,952 | 970 | 970 | - | 65 |
| `cargo check` | dependents | 662 | 160 | 132 | 1,945 | 0 |

The minutes add each line's span. Tests run side by side, so the dependents' runs stood 268 minutes on the wall, not 970 (the union of
their spans in each run; 119 for the builder's own). A `cargo check` took about 4 s a crate compiled, a test build about 17 s.

## The repeats

The builder-steps audit of the same day (`/diagram/.git/l7r-handoffs/builder-steps-audit-2026-12-23.md`, part 3) counted the builds of a
crate set the same task had built before: 474 minutes, most of them after a source edit. 28 to 67 minutes, 2% to 5%, followed no edit it
could see. Its edits are read from transcripts, so this is a GUESS. How much of that a staging merge or a cut call caused was not
measured: a `Phase` line carries no hash of the sources. The same dependents compiled in a second form, `cargo check` beside the test
build, are the 132 minutes above, which 516 T19 takes out.

## What the dependents' tests caught

65 red lines. `lane_dispatch` was red for 18 tasks and `measure_time` for 16, 40 lines between them; `lane` for 8; eight other crates for
1 to 3 tasks each. The names of the red tests are kept for the last 50 reds alone, so only those from 14:12Z on could be read. There, the
same two `lane_dispatch` tests and the same `measure_time` test were red in the trees of unrelated tasks: staging's own faults, met again
by each builder. No count of the reds a builder's own change caused could be made for the whole window.

Of the reds read by name from 14:12Z to 20:20Z, those that came from the builder's change were tests that read the whole tree or the
Makefile (`lane_tier`, `task_brief` and `checks`, tasks T01 and T19), and perhaps three of T07's in `land_run` and `queue`.
