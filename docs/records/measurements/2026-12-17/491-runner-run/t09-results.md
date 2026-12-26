# 491 T09: the lane's run closed - its kept tests, its branch figure and its unit tests without git and make (measured 2026-12-26)

T09 closes the module `runner::run`, now `run.rs` and `run/` of the crates `lane_batch` and `lane_snapshot`. T03 to T08, T11 and T13 to T16
moved its tests onto values. This record holds the three figures plan D5 and SC-001 ask of the module, and what they do not show.

## Method

- **The tree.** Pool tree b6 on `c3cae505da`, with this task's tests in it for the second run.
- **Branches.** No make target runs `cargo llvm-cov --branch`, so it ran directly, the hook's override naming plan D5. In `rust/`:
  `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<a scratch target> cargo llvm-cov --branch --json --ignore-run-fail -j 8 -p l7r_gate_lane_batch -p
  l7r_gate_lane_snapshot --lib -- --skip e2e:: --skip run::tests::`. Every `e2e::` test is left out, and so are the 29 real-git tests of
  `run::tests::snapshot`.
- **The figure.** `t09-branch-arms.py <report>` counts an arm once over a generic function's instantiations, as 491 T21's script does, and
  names each arm missed (`line:column true|false`). `t09-branch-before.tsv` and `t09-branch-after.tsv` are its two tables.
- **No `git` or `make`.** The two test binaries of the second run, the same tests skipped, started under `env -i HOME=$HOME PATH=<a
  directory linking every program of /usr/bin but git* and make>`.

## Figures

| | before | after |
|---|---|---|
| `lane_batch`, branch arms reached | 965 of 1,090 | 1,020 of 1,078 |
| `lane_snapshot`, branch arms reached | 503 of 690 | 565 of 694 |
| both | 1,468 of 1,780 | 1,585 of 1,772 |
| unit tests run, all passing | 377 and 238 | 405 and 256 |

- **Without `git` and `make`:** 656 of the 661 unit tests pass, in 0.43 and 0.09 s by libtest's report (one run, 2026-12-26T10:33Z, 1-minute
  load 33). SC-001 asks for all of them, so it is not met. The five that fail each start `git` or `make` themselves:
  `run::flaky::tests::the_wrapper_narrows_the_red_by_the_tree_s_own_run`,
  `run::snapshot_base::hunks::tests::a_carry_takes_head_s_side_of_a_conflict_and_leaves_a_path_as_it_was`,
  `run::form::tests::a_hand_in_that_names_its_base_waits_on_the_unanswered_change_the_base_holds`,
  `run::snapshot::claims_owed::tests::a_candidate_with_no_engine_holds_nothing` and
  `run::snapshot::rows_again::tests::a_row_over_the_fix_up_s_own_delta_ejects_no_change`. S1903 holds them.
- **The five kept tests:** 25.0 s one after another (`layout` 3.0, `placed` 12.9, `review` 2.6, `fixup` 2.7, `stream` 3.9; the second run's
  binary, `--test-threads=1`, one run, 2026-12-26T10:41Z, 1-minute load 20).
- **The tests removed:** 330 of the map's 366 are in T02's census of 2026-12-17, 470.5 s there in all. These are the old tests' seconds, not a
  saving timed after the change: T10's census is that.
- **T13's two figures.** The functions it made miss no arm: `taken_up` 2 of 2, `repairs_in` 6 of 6, `drop_fixup` 2 of 2 and `exited` 2 of 2,
  while `overtook`, `come_to` and `filed_as` hold no branch that LLVM counts. Its `readied` is now part of `rounds.rs`, 16 of 16.
  `run::snapshot::spent::tests` starts no `git`, `make`, `sh` or `bash`: 5 tests run with stand-ins on `PATH` that log each call, 0 logged.

## The arms left: 187

- `lane_batch`, 58. By reading, each follows the answer of a `git`, `make`, file or lock call in the function that makes it (`attempt`, `bring`,
  `carry`, `fixup`, `fixup/head`, `fixup/late`, `gate_lock`, `last_wrote`, `orphan`, `snapshot_base/hunks`, `stream`, `unowned/*`). One no path
  reaches: `spec_taken.rs` 49 asks again what `is_part` has settled, a part's place directly under its series' directory.
- `lane_snapshot`, 129. Most are such arms too. Not all: `run.rs`, `snapshot.rs`, `snapshot/out.rs`, `red/bisect/ahead.rs`,
  `red/bisect/rows.rs` and `review.rs` still join a decision to such an answer, so no unit test reaches it. FR-002's every branch of
  decision code is therefore not shown for them. S1905 holds them.

The end-to-end tests are not counted here, so an arm left is one no unit test reaches, not one that nothing tests.

## The kept tests

- **Five for the module's run**, in `run::tests::e2e::` of `lane_snapshot`: `fixup`, `layout`, `placed`, `review` and `stream`. Each file's
  header says why no description stands in. `lane_batch` compiles them again as `tests::whole_run`.
- **Eleven more in the submodules' own `e2e`:** `snapshot::red` 6, `snapshot::out` 3, `snapshot::recheck` 1 and `repeat` 1. Counted by
  submodule, `snapshot::red` is one past the 5 of plan D4; counted as one module, the run keeps 16.
- **Twenty-nine real-git tests outside any `e2e`:** `run::tests::snapshot::{ahead 11, held_out 2, rows_again 3, seams 13}`. S1354 holds 12 of
  `seams`, S1903 the other 17.

## What the arms found

- `spec_taken.rs` `spec_file` read a bare directory (`specs/465-a/archive/tasks-done/`) as a spec file: `feature_of` drops the closing slash
  before the test for it. Its test failed on the old code.
- `repeat.rs` `guard` and `fixup/late.rs` `settled` and `put` held arms nothing could reach. They are gone.
- `unowned/foreign.rs`: whether a foreign red is bisected or ends its batch sat behind a read of `develop`, so no unit test could tell the
  two apart. It is `bisected` now, asked on values.
