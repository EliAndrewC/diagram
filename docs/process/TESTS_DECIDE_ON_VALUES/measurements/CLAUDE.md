- The tests in each `e2e` module and the modules past the cap, by a run's `count.sh`.
- The bounds: a count of tests says nothing of their time. That is a census of every test, one at a time, by the scripts of
  `docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-21/test-census/`; it needs a build of every crate. A test that starts a program outside an `e2e`
  module is not seen by the count.
- The real `git` each test program starts, its processor seconds, and three crates before and after they were mended:
  `docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-28/git-starts/`. Where the time of `lane`'s
  tests goes, step by step, is its `lane-tests.md`.
- The real `git` that `lane_batch`'s tests start, by group, before and after S2314, then S2346:
  `docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-28/lane-batch-starts/`.
- The programs that two tests of `lane` start, before and after S2347:
  `docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-28/lane-child-programs/`.
