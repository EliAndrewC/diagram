// The event log's guard and the agent readers it books a line by (497 T93, out of `l7r_queue`, one of the five crates `l7r_shared`
// was split into by 494 T40). It builds on `l7r_base`, `l7r_records`, `l7r_hooks` and `l7r_lane`; the queue, the guard and the
// gate's crates build on it.

// GUARD_EDIT_OK: feature 497 T93 - the agent readers moved out of `set_down_hooks/builders.rs`, so the event log needs no queue
pub mod agents;

// A guard of the guard's fixed order, which names it through its own `guards` module (451 T58).
pub mod guards {
    pub mod event_log_hooks;
}
