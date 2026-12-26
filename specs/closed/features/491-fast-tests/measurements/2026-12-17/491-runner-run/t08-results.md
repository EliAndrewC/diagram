# 491 T08: the carried batch and its forming behind the seam (measured 2026-12-19)

T08 put the rest of the lane's run behind T03's seam (reader, decider, actor) in `rust/gate/crates/lane_batch/src/run/`: which set of a
carried batch runs next and what each attempt's end means (`sets/step.rs`, its actor `sets.rs`), and the step that forms a batch
(`form/step.rs`, its actor `form.rs`), with `attempt.rs`, `flaky.rs`, `held.rs`, `bring.rs`, `gate_lock.rs`, `disk_floor.rs`, `names.rs` and
`eject.rs` split where `git`, `make` or the lock has been read. The group, the rest of `runner::run::tests`, had 115 tests: 108 are removed,
7 left on real `git` and none kept of its own. The map, one row a test, is `specs/491-fast-tests/plan/map-runner-run.tsv` (plan D4).

## Figures

- **The group's serial seconds.** T02's census (`tests-over-100ms.tsv` here, taken 2026-12-17 under the `lane` crate's names) holds 98 of
  the 108 removed tests, 88.4 s, the slowest 4.4 s, and all 7 left, 7.7 s. Ten removed tests are not in it. Method: the map's rows from
  line 254 on joined to the census by test name, its fifth column summed by the row's status. These are the old tests' seconds, not a
  saving measured after the change: the census after the landing is T10's.
- **No `git` or `make` (SC-001).** The 83 unit tests of `run::{attempt, form, sets, carry, eject, flaky, bring, gate_lock, disk_floor,
  held, names}::` and `left::`, run from the test binary under `env -i HOME=$HOME PATH=<a directory holding cat, flock, install and sh
  alone>`: 83 passed, 0 failed, finished in 0.08, 0.15 and 0.27 s by libtest's report (three runs, 2026-12-19T10:31Z, 1-minute load
  29). The 10 of `run::unowned::tests` the same way: 10 passed, 0.01 s. Some of these drive an actor whose `git` call fails at once.
- **The kept test.** `run::tests::fixup::e2e`, T06's, which now runs a second batch for T08: 2.65, 2.69 and 2.11 s by libtest's report
  (three runs, 2026-12-19T10:31Z, no other work of this task running, 1-minute load 33 falling to 31 from other work on the host's 22
  processors). T02's census has its older one-batch form at 1.38 s. Earlier the same day it took 13.43, 11.23 and 13.28 s while the
  1-minute load rose from 32 to 80: those show the load, not the test's cost.
- **Behavior.** Before any old test was cut, old and new ran together: 535 ran, 532 passed, every old test among them (`make rust-test`,
  ONLY `run::`, 2026-12-19). The 3 failures were new tests with a wrong expectation, corrected since. The library code has changed since
  that run only in its comments.
- **After the cut.** `make builder-checks` over `lane_batch` and `lane_base` ran the tests that reach the change, 425 of 499 and 26 of 89:
  0 failed (2026-12-19).

## Not measured

Line and branch coverage were not run: since 489 T69 a builder runs none, and the landing tier measures the lines. The removed tests
were chosen by reading, so a coverage red at the landing is possible here. The module's branch figure is T09's.

## What the kept test took over

The second batch of `run::tests::fixup::e2e` asserts what only `git` shows of the removed tests: a hand-in kept on its task branch landed
and the branch deleted, a change in conflict ejected as an `integrate` repair with the lane's tree put back, a hand-in `main` already
holds by a hand push read landed, no box ticked, and the tree's lock held under the batch's name while it lands.
