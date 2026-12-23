# `land_hand_in`: the hand-in, `make builder-done`

A file's head comment says how it works and why. A changed hand-in extends the flow test's cases in `lane/src/flow/tests/`.

`src/hand_in.rs` holds the steps in order and calls the rest; `src/closing_report.rs` writes a feature's report when its last boxes close.
In `src/hand_in/`:

**The base and the move**

- `based.rs`, `staged.rs`: which base, and the hand-in onto `staging`.
- `since_base.rs`: commits already in the tree. `scratch.rs`: scratch files set aside. `late.rs`: a note filed on the task while its
  builder worked.
- `kept_work.rs`: the work kept as a commit before anything else. `turn.rs`: one hand-in at a time from the tip to the move,
  or, where the work builds its own tools, at the move alone.
- `committed.rs`: the first pass, the tick, the commit and the move of the branch.
- `past_filing.rs`: the move lost to a filing, made again without the rest.
- `onto_staging.rs`: `ONTO_STAGING=1`, the work brought onto the tip and no further.
- `direct.rs`: a `[blocking]` change of tests or scripts landed on main at once.

**The builder's options when a conflict was resolved by hand**

- `relocated.rs`: `MOVED=`. `reverted.rs`: `REVERTED=`. `waived.rs`: `RULED=`. `rerun.rs`: the command printed to run it again.

**What it refuses**

- `light.rs`: code from a documentation tree.
- `crossed.rs` and `crossed/`: code that no longer compiles beside what `staging` gained.
- `spec_lint.rs`, `md_size.rs`, `comment_form.rs`, `audit_register.rs`, `process_idents.rs`: one check each; `own_check.rs` picks the build
  that runs them.
- `process_exits.rs`: a changed refusal or setting with no answer for its process decision.
- `decisions.rs`, `completes.rs`, `record.rs`: what a commit message or a measurement lacks.
- `procedure.rs`, `review_again.rs`, `wording.rs`: what a procedure's task, a repair or a wording-only section owes.

**What it writes into the commit**

- `own_tick.rs`: the task's tick. `section_built.rs`: the tasks built inside it.
- `plan.rs`, `plan/stubs.rs`: long files cut into parts, and empty plan stubs dropped.
- `generated.rs`, `page.rs`: `refs.json`, the claims' moved rows, the make-targets page. `kept_times.rs`: file times kept, so nothing is
  built twice. `rows.rs`: the review ledger's rows.

**What it only says**: `claims_owed.rs`, `copied.rs`, `unreviewed.rs`. `used.rs` logs the task's usage.

**The other ends**

- `already_built.rs`: `ALREADY_BUILT=`, and a moot repair.
- `closing.rs`: a process decision's conversion, whose close-out is a task of its own.
- `integrate.rs`: a repair of a merge or a revert.
- `fixup.rs` and `fixup/`: a red batch's fix-up. `later.rs` waits for all the gate's failures, `merge.rs` merges the batch into `staging`,
  `ended.rs` takes one whose batch is gone, `claims.rs` refuses a message that says it closes a task.
