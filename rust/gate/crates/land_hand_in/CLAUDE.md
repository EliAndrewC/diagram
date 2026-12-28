# `land_hand_in`: the hand-in, `make builder-done`

<!-- PROCESS: FLOW_TEST_EXTENDED_WITH_LANE.lane_change_extends_flow -->
A file's head comment says how it works and why. A changed hand-in extends the flow test's cases in `lane_flow/src/flow/tests/`.

`src/hand_in.rs` holds the steps in order and calls the rest. A feature's
report, written when its last tasks close, is `task_add`'s `closing_report.rs`.
In `src/hand_in/`:

**The base and the move**

- `based.rs`, `staged.rs`: which base, and the hand-in onto `staging`.
- `since_base.rs`: commits already in the tree. `scratch.rs`: scratch files set aside. `late.rs`: a note filed on the task while its
  builder worked.
- `kept_work.rs`: the work kept as a commit before anything else, which the hand-in then lays on `staging`: it is not staged and committed twice.
  <!-- PROCESS: BUILDER_STEP_WEIGHED.row_judged -->
- `committed.rs`: the first pass, the tick, the commit and the move of the branch.
- `past_filing.rs`: the move lost to a filing, made again without the rest.
- `onto_staging.rs`: `ONTO_STAGING=1`, the work brought onto the tip and no further.

**The builder's options when a conflict was resolved by hand**

- `relocated.rs`: `MOVED=`. `reverted.rs`: `REVERTED=`. `waived.rs`: `RULED=`. `rerun.rs`: the command printed to run it again.

**Asked before the hand-in**: `foreseen.rs`, the conflict with `staging` it would stop on (`scripts/gates/meets-staging.sh`).

**What it refuses**

<!-- PROCESS: BUILDER_STEP_WEIGHED.row_judged -->
Each ask holds up every builder, so it has a row in `checks/builder-steps.json`; four were taken out by S2276.

- `confirmed.rs`: work with no green `make builder-checks` over it. The hand-in tests, builds and checks nothing itself.
- `light.rs`: code from a documentation tree.
- `also_elsewhere.rs`: an `ALSO=` task that another builder's tree holds, or one of another feature that no tick could close.
- `process_exits.rs`: a changed refusal or setting with no answer for its process decision.
- `record.rs`: a measurement with no record.
- `procedure.rs`: a procedure's task with questions unanswered.

**What it writes into the commit**

- `formatted.rs`: whether a redone commit skips the formatting hook.
- `own_tick.rs`: the task's tick. `section_built.rs`: the tasks built inside it.
- `plan.rs`, `plan/stubs.rs`: long files cut into parts, and empty plan stubs dropped.
- `generated.rs`, `page.rs`: `refs.json`, the claims' moved rows, the make-targets page. `own_check.rs`: whose
  program writes them. `kept_times.rs`: file times kept, so nothing is built twice. `rows.rs`: the review ledger's rows.

**What it only says**: `claims_owed.rs`, `copied.rs`, `unreviewed.rs`, `unclosed.rs` (a feature left with no task and not closed).

**The other ends**

- `already_built.rs`: `ALREADY_BUILT=`, and a moot repair. `waiting.rs`: `WAITS=`.
- `closing.rs`: a process decision's conversion, whose close-out is a task of its own.
- `integrate.rs`: a repair of a merge or a revert.
- `fixup.rs` and `fixup/`: a red batch's fix-up. `later.rs` waits for all the gate's failures, `merge.rs` merges the batch into `staging`,
  `ended.rs` takes one whose batch is gone, `claims.rs` refuses a message that says it closes a task.
