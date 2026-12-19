// The builders' queue and its policy, the handout, and the two guards that read them - the event log and the set-down (494 T40, one of
// the five crates `l7r_shared` was split into). It builds on the other four; only the guard and the gate's crates build on it.

// GUARD_EDIT_OK: feature 451 T313 - adding an operation, the builders' queue
pub mod builder_queue;
// GUARD_EDIT_OK: feature 470 T157 - adding an operation, the handout's refusal decided once for make builder-tree and the pool-idle Stop
pub mod handout;
// GUARD_EDIT_OK: feature 470 T158 - adding an operation, a SCHED_OK's pass kept until its pick changes, outside pool-hold.json
pub mod sched_pass;

// Each a guard of the guard's fixed order, which names it through its own `guards` module (451 T58).
pub mod guards {
    pub mod event_log_hooks;
    pub mod set_down_hooks;
}
