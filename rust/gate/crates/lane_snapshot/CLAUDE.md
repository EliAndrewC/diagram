# `rust/gate/crates/lane_snapshot/` - the `lane_snapshot` crate

Cut from `lane_batch` along its module graph (499 T99): the batch step and the develop-to-main tier's snapshot batch, over the run
`lane_batch` holds. The index - every crate, what each builds on - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this
crate's `src/` unless it says otherwise, `lane_<x>/src/...` another lane crate's. One entry a line (468 T03), as there.

| part | its rows |
|---|---|
| this file | every other row |
| [`guide/01-run-snapshot-rows.md`](guide/01-run-snapshot-rows.md) | the `run/snapshot` rows (`run/snapshot.rs`, `run/snapshot/`), moved here from `lane_batch` with the modules |

| crate | look here when | builds on |
|---|---|---|
| `lane_snapshot` | the batch step (`run.rs`'s `step`, `form.rs`), a resumed batch (`resume`), a fix-up's poll (`run/fixup_poll.rs`) and the snapshot batch (`run/snapshot.rs`); the end-to-end tests of the run (`run/tests/`) | lane_base, lane_batch, lane_dispatch, lane_tier, core, land_base, land_carry, land_run, reviews, rustc_base, task_base, task_tree |
|  | `run.rs` (499 T99): `l7r_gate_lane_batch::run::*` read by glob, so a module moved between the two crates keeps its paths (`super::Lane`, `crate::run::seam`); what `lane_batch`'s own modules read of the snapshot (the hold-out's line, the candidate's ref, the review's wait, a fix-up's hunks) is its `run/snapshot_base.rs`, re-imported by `run/snapshot/red.rs`, `review.rs` and `out.rs` under their old names; the test helpers are `lane_batch`'s `run::bare` under its `testkit` feature |  |
