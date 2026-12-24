// A task that must wait on another, ended from its builder's own tree. The hand-in (`rust/gate/crates/land_hand_in/src/hand_in/waiting.rs`)
// writes the wait onto `staging`; this gives it the queue's text with the wait in it, and is its end: the work kept for the task's next
// tree, the tree released, the tasks' starts in it ended.

use l7r_gate_core::Reply;

use super::Found;
use crate::builder_queue::waits_on::{self, Written};

impl Found {
    // The feature's queue as revision `rev` holds it, with the tasks' wait on `waits` (`T<n>` or `<feature>:T<n>`, a list) written in it.
    //
    // # Errors
    // Why the wait cannot be written: words that name no task to wait on, one with no box, the task's own, or a queue that cannot be read.
    pub fn waits_on(&self, waits: &str, rev: &str) -> Result<Written, String> {
        let kind = self.kind();
        let task = (self.feature.as_str(), self.held.as_slice(), kind.as_deref());
        waits_on::written(&self.p, task, waits, rev)
    }

    // The tree freed, its work since commit `since` kept: what was kept ("" for none) and the release's reply.
    //
    // # Errors
    // Why the work could not be kept, the tree still held.
    pub fn freed_to_wait(&self, since: &str) -> Result<(String, Reply), String> {
        let env = (self.doors.env)();
        let freed = (self.doors.wait)(&self.p, (&self.hold(), since), &env)?;
        let common = &self.p.common;
        let _ended =
            l7r_records::features::marks::end_in(common, &self.tree, &self.feature, &self.held);
        Ok(freed)
    }
}
