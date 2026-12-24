# `lane/src/flow/` - the flow test

The real hand-in, filing, promotion, landing, ejection and tick, run on a scratch repository. A change to one of those steps extends its
case, or adds one (`scripts/container/builder/common.md`). `tests.rs` makes the repository the cases share and names each case's
module; a file's first lines say what its case shows. A case that crosses two steps is under the one it tests.

| the step | the cases, in `tests/` |
|---|---|
| the hand-in | `hand_in.rs` first; `hand_in_green.rs` the builder's green confirmed, `cut_call.rs` a call cut at its time limit, `onto_staging.rs` a tree brought onto `staging` and no further, `archive_rollover.rs` the base's archive rolled over meanwhile, `fix.rs` an arbiter's tooling fix, `claims_owed.rs` and `unreviewed.rs` a check or a review owed, `closing.rs` a conversion with its close-out, `last_check.rs` a green check not run again |
| a filing | `filing.rs` first; `replay.rs` two writers of `staging`, `moved.rs` a task named by its old feature, `priority.rs` one put first as it is filed |
| the coordinator's tick | `tick.rs` |
| promotion | `promotion.rs` first; `stop_one.rs` the other runner stopped, `lock_wait.rs` a wait on a lock, `stray.rs` a prefix red on another case of its suite |
| the landing | `landing.rs` first; `merge_back.rs` main taken back, `bisect.rs` a red searched, `filed_red.rs` a red from a filing's line, `rows_again.rs` two refused changes, `held_out.rs` a change held out, `fixup_merge.rs` a fix-up in conflict, `parked.rs` a batch whose step fails |
| an ejection | `eject.rs` first; `repair.rs` its repair handed in, `dispatch.rs` its repair's builder started once |
| the run list and its builders | `ends.rs` a builder's end read, `draft.rs` a report written early, `run_stop.rs` and `restart.rs` one stopped, `stopped.rs` one at its context cap, `withdrawn.rs` a task withdrawn, `held_idle.rs` a held tree with no builder, `light.rs` a light task, `run_dry.rs` the list running dry, `soft_cap.rs` the weekly pause |
| the status line's builder count | `briefing.rs` a tree whose brief is being made, `run_repair.rs` a repair's builder |
