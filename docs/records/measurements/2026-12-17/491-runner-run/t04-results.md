# 491 T04: the snapshot batch's review, re-check and spent steps behind the seam (measured 2026-12-18)

T04 put three more of the snapshot batch's steps behind T03's seam (reader, decider, actor): the tier review
(`rust/gate/crates/lane_batch/src/run/snapshot/review/step.rs`, with the gated attempt's reading in `review/gate.rs`), the re-check on
`staging`'s tip (`recheck/step.rs`) and the spent end (`spent/step.rs`). The module moved from the `lane` crate to `lane_batch`
meanwhile (494 T35). The group `tests::snapshot::review` had 40 real-git tests: 28 are removed, one is kept end to end and 11 are left
for T13. The map, one row a test, is `specs/491-fast-tests/plan/map-runner-run.tsv` (plan D4).

## Figures

- **The group's serial seconds.** T02's census (`tests-over-100ms.tsv` here, taken 2026-12-17 under the `lane` crate's names) gives 38
  of the 40 tests, 76.1 s; the two disk-floor tests are not in it. Of the 28 removed it holds 27, which sum to 56.1 s; the 11 others it
  holds (the kept one and 10 left) sum to 20.1 s. Method: `awk -F'\t'` over the rows whose third column opens
  `runner::run::tests::snapshot::review::`, the fifth column summed by whether the map names the test `removed`. These are the old
  tests' seconds, not a saving measured after the change: the census after the landing is T10's.
- **No `git` or `make` (SC-001).** The 30 unit tests of the four new files and one added to `run/landed/tests.rs`, run from the test
  binary `make builder-checks` built, under `env -i HOME=$HOME PATH=<an empty directory>`: 31 passed, 0 failed, finished in 0.00 s by
  libtest's report (one run, 2026-12-19T01:27Z, 1-minute load 22).
- **Behavior.** Before any old test but one was cut, the old tests ran on the new code: 91 passed before the change, 121 after it (old
  and new together), 0 failed (`make rust-test ONLY="run::snapshot:: run::seam:: run::tests::snapshot::review::"`, 2026-12-18). The one
  not run on it, `an_owed_line_already_written_is_not_written_again_and_the_review_s_units_go_out_by_change`, called helpers the
  change removed, so it could not compile there; what it checked is now
  `review::step::tests::an_owed_line_asks_its_own_batch_s_review_or_its_own_fix_up_s_check` and
  `review::gate::tests::a_red_review_s_units_go_out_by_change`.
- **After the cut.** `make builder-checks CRATE=rust/gate/crates/lane_batch` green, 2026-12-19T01:25:28Z to 01:26:21Z.

## Not measured

Line and branch coverage were not run: since 489 T69 a builder runs none, and the landing tier measures the lines. The 28 removed tests
were chosen by reading which actor lines each alone reaches. T03's like cut left 61 lines no test reached, so a coverage red at the
landing is possible here; the `left` rows name the arms already found. The module's branch figure is T09's.

## What the kept test took over

`a_red_review_joins_the_gate_s_one_pass_reds_to_one_fix_up...` now also asserts what only a real run shows of the removed ones: what
each gate is told and that a reply runs no second gate, the `took` and minutes of both `run` lines, and a fix-up check refused under
another commit and recorded under the commit's first ten characters.
