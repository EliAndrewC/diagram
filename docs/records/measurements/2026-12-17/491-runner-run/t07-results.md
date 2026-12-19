# 491 T07: the running gate's readings behind the seam (measured 2026-12-19)

T07 put what the lane does beside a running gate behind T03's seam (reader, decider, actor) in `rust/gate/crates/lane_batch/src/run/`:
the readings, the held wake and main's move (`stream/step.rs`) on a clock the watch starts at 0, and the lint head start
(`fixup/head/step.rs`), with the late reply, the early owed line and a killed runner's attempt split where the ref, the tree or the
lock has been read (`fixup/late.rs`, `fixup.rs`, `orphan.rs`). The group `tests::stream` had 44 tests: 43 are removed (4 of them used no
`git` and moved whole beside their code) and one is kept end to end, `run::tests::stream::e2e`. The map, one row a test, is
`specs/491-fast-tests/plan/map-runner-run.tsv` (plan D4).

## Figures

- **The group's serial seconds.** T02's census (`tests-over-100ms.tsv` here, taken 2026-12-17 under the `lane` crate's names) gives 41
  of the 44 tests, 62.0 s; the kept one is 1.2 s of it, so the 40 removed ones it holds sum to 60.8 s, the slowest 12.5 s. Method:
  `awk -F'\t'` over the rows whose third column opens `runner::run::tests::stream::`, the fifth column summed. These are the old tests'
  seconds, not a saving measured after the change: the census after the landing is T10's. The task line's 51.7 s over 35 tests is the
  2026-12-16 record's.
- **No `git` or `make` (SC-001).** The 106 unit tests of `run::stream::`, `run::fixup::` and `run::orphan::` (T06's and older ones among
  them), run from the test binary under `env -i HOME=$HOME PATH=<a directory holding cat, flock, install, sh, sleep and true alone>`:
  106 passed, 0 failed, finished in 0.53, 0.49 and 0.53 s by libtest's report (three runs, 2026-12-19T06:50Z, 1-minute load 26).
- **The kept test.** 2.59, 2.61 and 2.07 s by libtest's report (three runs, 2026-12-19T06:50Z, 1-minute load 23 to 25): it now runs two
  batches.
- **Behavior.** The 44 old tests, put back over the finished code, ran with the new ones and the neighboring groups: 163 ran, 0 failed
  (`make rust-test`, ONLY `run::tests::stream:: run::tests::snapshot::review:: run::tests::fixup:: run::fixup:: run::stream::
  run::orphan::`, 2026-12-19).
- **After the cut.** The same filter: 120 ran, 0 failed.

## Not measured

Line and branch coverage were not run: since 489 T69 a builder runs none, and the landing tier measures the lines. The removed tests
were chosen by reading, so a coverage red at the landing is possible here. The module's branch figure is T09's.

## What the kept test took over

`unbriefed::a_lint_red_beside_the_review_the_head_start_fixes_whole_starts_no_builder` now also asserts what only a real run shows of the
removed ones: a killed runner's gate adopted by a resume once it lets the lane's tree go, a coverage red joined while the gate runs, a
resume stopped on a log it cannot read, and a late reply's second commit made one with the first.
