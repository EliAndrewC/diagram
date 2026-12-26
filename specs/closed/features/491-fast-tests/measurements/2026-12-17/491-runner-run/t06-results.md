# 491 T06: the one-pass red's fix-up behind the seam (measured 2026-12-18 and 2026-12-19)

T06 put the batch's one fix-up behind T03's seam (reader, decider, actor) in `rust/gate/crates/lane_batch/src/run/`: what a red attempt
owes it (`fixup/step.rs`) and a waiting batch's step (`fixup/poll.rs`), with the log and ref readings (`fixup/state.rs`) and a red's
reading into ejections and halvings (`red.rs`) as pure functions. The group `tests::fixup` had 42 tests: 41 are removed (4 of them used
no `git` and moved whole beside their code) and one is kept end to end, `run::tests::fixup::e2e`. The map, one row a test, is
`specs/491-fast-tests/plan/map-runner-run.tsv` (plan D4).

## Figures

- **The group's serial seconds.** T02's census (`tests-over-100ms.tsv` here, taken 2026-12-17 under the `lane` crate's names) gives 38
  of the 42 tests, 64.8 s; the kept one is 1.4 s of it, so the 37 removed ones it holds sum to 63.4 s, 25.6 s of that the one test paced
  in real time. Method: `awk -F'\t'` over the rows whose third column opens `runner::run::tests::fixup::`, the fifth column summed.
  These are the old tests' seconds, not a saving measured after the change: the census after the landing is T10's. The task line's
  56.5 s is the 2026-12-16 record's.
- **No `git` or `make` (SC-001).** The 62 unit tests of `run::fixup::`, `run::red::` and `run::attempt::` (9 of them older than T06), run
  from the test binary under `env -i HOME=$HOME PATH=<a directory holding flock alone>`: 62 passed, 0 failed, finished in 0.10, 0.04 and
  0.05 s by libtest's report (three runs, 2026-12-19T05:29Z, 1-minute load 35). Under an empty `PATH`, T04's form, 61 passed and one
  failed after its lock's 30 s wait (05:27Z): `fold::tests::the_next_fix_up_takes_a_superseded_one_s_review_finding...` writes the
  repairs file, whose lock runs `flock(1)`. The test T06 added to `fixup_carry/tests.rs` is not among the 62, nor is the kept one:
  both need `git`.
- **Behavior.** Before any old test was cut, the old tests ran on the new code with the new ones: 178 ran, 0 failed (`make rust-test`,
  ONLY `run::tests::fixup:: run::fixup:: run::red:: run::seam:: run::flaky:: run::tests::flaky:: run::tests::halving::
  run::tests::mixed:: run::tests::stream:: run::snapshot::red:: run::snapshot::review::`, 2026-12-18).
- **After the cut.** 90 ran, 0 failed (ONLY `run::tests::fixup:: run::fixup:: run::red:: run::attempt:: fixup_carry::`).

## Not measured

Line and branch coverage were not run: since 489 T69 a builder runs none, and the landing tier measures the lines. The removed tests
were chosen by reading, and T03's like cut left 61 lines no test reached, so a coverage red at the landing is possible here. The
module's branch figure is T09's.

## What the kept test took over

`a_batch_red_only_in_lines_no_test_reaches_ejects_nothing_waits_frozen_and_lands_whole_on_its_fix_up` now also asserts what only a real
run shows of the removed ones: a start's resume taking the builder's commit, a carry refused on the lane's own tree keeping it, and what
each landing is told to keep.
