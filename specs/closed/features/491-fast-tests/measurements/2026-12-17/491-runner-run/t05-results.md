# 491 T05: the rest of the snapshot batch behind the seam (measured 2026-12-19)

T05 put the rest of the snapshot batch behind T03's seam (reader, decider, actor) in `rust/gate/crates/lane_batch/src/run/`: the spec
parts taken from `staging` (`spec_taken/state.rs`), the batch of develop's own commits (`snapshot/alone/step.rs`), a filings tip's road
(`snapshot/filings.rs`), and the stalled taking, the rows no change owns, the wait on `develop` and the stale stop, split where the tip
or the files have been read (`snapshot/stalled.rs`, `unowned.rs`, `unowned/develop.rs`, `unowned/past.rs`). The rest of
`tests::snapshot` had 72 tests: 60 are removed and 12 left real-git, filed as T14. The map, one row a test, is
`specs/491-fast-tests/plan/map-runner-run.tsv` (plan D4).

## Figures

- **The group's serial seconds.** T02's census (`tests-over-100ms.tsv` here, taken 2026-12-17 under the `lane` crate's names) gives 66 of
  the 72 tests, 52.1 s: the removed ones it holds sum to 40.4 s (54 tests, the slowest 2.1 s), the left ones to 11.7 s (12 tests).
  Method: `awk -F'\t'` over the rows whose third column opens `runner::run::tests::snapshot::` but not `red::` or `review::`, the fifth
  column summed, each set by the map's status; four tests renamed since the census were matched by hand. These are the old tests'
  seconds, not a saving measured after the change: the census after the landing is T10's.
- **No `git` or `make` (SC-001).** The 65 unit tests of `run::spec_taken::`, `run::snapshot::{alone, filings, pending, stalled, tests}::`
  and `run::unowned::`, run from the test binary under `env -i HOME=$HOME PATH=<a directory holding cat, flock, install and sh alone>`:
  65 passed, 0 failed, finished in 0.02, 0.02 and 0.03 s by libtest's report (three runs, 2026-12-19T08:30Z, 1-minute load 9). A first
  form of 9 of them still needed `git` or `make`; the plan review of 2026-12-19 refused it, and what they read is now given to them.
  Some of the 65 drive an actor on a bare directory, where its `git` call fails at once, installed or not; no repository is made.
  With the usual `PATH`, `git` installed, the 65 finished in 0.05 s (one run, 2026-12-19T08:29Z, 1-minute load 10).
- **The kept test.** `a_placed_red_holds_its_change_out_fixed_on_top_and_staging_keeps_it` took 1.50, 1.68 and 1.71 s by libtest's report
  (three runs, 2026-12-19T08:29Z, 1-minute load 10); it now runs three batches, and T02's census has it at 1.03 s with one. Three runs
  at 08:16Z, at load 57 to 77 from other work on the machine, took 16.01, 8.80 and 3.82 s: they show the load, not the test.
- **Behavior.** The old tests of `run::tests::snapshot::`, put back whole over the finished code, ran with none failing: 125 ran (`make
  rust-test`, ONLY `run::tests::snapshot::`, 2026-12-19T08:45Z), the red and review groups' present tests among them. Four of the
  72 were left out of that run: they called functions now private and use no repository, and stand whole beside those functions.
- **After the cut.** `make builder-checks`: 492 of the crate's tests ran, 0 failed, and those of the three crates built on it that
  reach the change, 153 ran, 0 failed.

## Not measured

Line and branch coverage were not run: since 489 T69 a builder runs none, and the landing tier measures the lines. The removed tests
were chosen by reading, so a coverage red at the landing is possible here. The module's branch figure is T09's.

## What the kept test took over

`a_placed_red_holds_its_change_out_fixed_on_top_and_staging_keeps_it` now also asserts what only a real run shows of the removed ones:
a filings batch fast-forwarded onto main, then engine code with no hand-in gated by `make done` and landed alone, the mirror
refreshed from the coordinator's tree, `staging` holding the new main, and nothing more to do after.
