# `lane/src/flow/` - the flow test

<!-- PROCESS: FLOW_TEST_EXTENDED_WITH_LANE.lane_change_extends_flow -->
The real hand-in, filing, promotion, landing, ejection and tick, run on a scratch repository. A change to one of those steps extends its
case, or adds one (`scripts/container/builder/common.md`). `tests.rs` makes the repository the cases share and names each case's
module; a file's first lines say what its case shows. A case that crosses two steps is under the one it tests.

| the step | the cases, in `tests/` |
|---|---|
| the hand-in | `hand_in.rs` first; `hand_in_green.rs` the builder's green confirmed, `cut_call.rs` a call cut at its time limit, `built_times.rs` a source's time kept to the next handout, `onto_staging.rs` a tree brought onto `staging` and no further, `archive_rollover.rs` the base's archive rolled over meanwhile, `direct.rs` a [blocking] one that moves code into tooling, held for the promotion, `fix.rs` an arbiter's tooling fix, ejected again once promoted, `claims_owed.rs` a check owed, `closing.rs` a conversion with its close-out, `last_check.rs` a green check not run again, `hand_in_build.rs` nothing of its own work built, `relaid.rs` a tree cut before the features moved, `own_home.rs` the transcripts of its own home read |
| a filing | `filing.rs` first; `replay.rs` two writers of `staging`, `moved.rs` a task named by its old feature, `priority.rs` one put first as it is filed, `owed_pass.rs` one stopped on a check pass a day old |
| the coordinator's tick | `tick.rs`; `tick_lookup.rs` one that leaves its feature only a lookup |
| promotion | `promotion.rs` first, a feature closed without its report held there too; `develop_fix.rs` a fix put onto `develop` ahead of the change before it, `lock_wait.rs` a wait on a lock, `stray.rs` a prefix red on another case of its suite, `again.rs` a test that passed when run again, filed as a task, `watched.rs` what the watchdog found that only has to be filed, `standalone.rs` a standalone task, handed in and promoted or ejected, `specs_move.rs` the move of `specs/` put onto both branches, a day's work after it, and its undoing |
| the landing | `accepted.rs` first, the hand-in's walk through to it; `merge_back.rs` main taken back, `bisect.rs` a red searched, `rows_again.rs` two refused changes, `fixup_merge.rs` a fix-up in conflict, `host_red.rs` a red of the machine, no change ejected, `old_history.rs` work on the history main's rewrite replaced, refused |
| an ejection | `eject.rs` first; `repair.rs` its repair handed in, and that repair ejected in its turn (left on `develop`, or reverted and repaired again), `dispatch.rs` its repair's builder with no room for it, `shelved.rs` a hand-in that closed its feature and moved it, taken back, and one that left its research to standalone tasks |
| the run list and its builders | `ends.rs` a builder's end read, `draft.rs` a report written early, `run_stop.rs` one stopped, `stopped.rs` one at its context cap, `withdrawn.rs` a task withdrawn, `held_idle.rs` a held tree with no builder, `light.rs` a light task, `halves.rs` a closing half after its build half, `run_dry.rs` a listed task held until a time, `soft_cap.rs` the weekly pause, `in_promotion.rs` builders started beside promotion's checks, `waits.rs` a task that waits on another |
| the status line's builder count | `briefing.rs` a tree whose brief is being made |
