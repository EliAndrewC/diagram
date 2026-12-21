// The lane's log, wakes and holds, the tiers and switches, and the pool's hold (494 T40, one of the five crates `l7r_shared` was split
// into), read by the lane, the hand-in and the Stop rules.

// GUARD_EDIT_OK: feature 499 T82 - adding an operation, the files that keep the coordinator's tree behind staging
pub mod behind;
// GUARD_EDIT_OK: feature 470 T108 - adding an operation, the handout's base refusal recorded for the pool-idle Stop
// GUARD_EDIT_OK: feature 461 T231 - adding an operation, the builder count the sampler steps
pub mod builder_auto;
// GUARD_EDIT_OK: feature 451 T334 - adding an operation, the builder brief's marker
pub mod builder_brief;
// GUARD_EDIT_OK: feature 477 T133 - adding an operation, the handout's refusal for the clone's own commits recorded for the pool-idle Stop
pub mod clone_refused;
pub mod context;
// GUARD_EDIT_OK: feature 462 T626 - adding an operation, the coordinator's kept files the guard and file-staged share
pub mod coordinator;
// GUARD_EDIT_OK: feature 494 T75 - adding an operation, what an open tooling fix holds while its task is worked
pub mod fix_task;
// GUARD_EDIT_OK: feature 470 T59 - adding an operation, the coordinator handover record (its Stop rule and make coordinator-handover)
pub mod handover;
// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the lane's recorded hold (make lane-hold, make lane-release, the Stop rule)
pub mod lane_hold;
// GUARD_EDIT_OK: feature 477 T750 - adding an operation, a recorded hold or pause read as a deliberate stop
pub mod deliberate;
// GUARD_EDIT_OK: feature 461 T63 - the lane's computed states, one reading the lane crate and the Stop rule share
pub mod lane_log;
// GUARD_EDIT_OK: feature 461 T20 - adding an operation, the lane's read mark (make lane-wait and the prompt hook)
pub mod lane_wake;
// GUARD_EDIT_OK: feature 477 T697 - adding an operation, the map-work switch's reader
pub mod map_work;
// GUARD_EDIT_OK: feature 470 T114 - adding an operation, the owed list's due rule shared with make lane-wait
pub mod owed_due;
// GUARD_EDIT_OK: feature 468 T130 - adding an operation, the pool's hold for the GM's go (make pool-hold, the policy's skip)
pub mod pool_hold;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod repair_type;
// GUARD_EDIT_OK: feature 494 T91 - adding an operation, the coordinator's restart record the runner writes and its start hook reads
pub mod respawn;
pub mod switches;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod task_refs;
pub mod tiers;
// GUARD_EDIT_OK: feature 489 T08 - adding an operation, the validation switch's reader
pub mod validation;
// GUARD_EDIT_OK: feature 477 T397 - adding an operation, the conditional waiter's conditions (make wait-for, make owe's WHEN=)
pub mod wait_for;
