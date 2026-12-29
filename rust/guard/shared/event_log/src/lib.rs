// The event log's guard and the agent readers it books a line by. The builder queue (`karo_queue`), the guard and the gate's crates
// build on it. The agent readers stand here and not in the queue's crate, so that the event log does not depend on the queue.

pub mod agents;
pub mod own;
pub mod waiter;

// The event log's guard, whose place in the fixed order `karo_guard` names.
pub mod guards {
    pub mod event_log_hooks;
}
