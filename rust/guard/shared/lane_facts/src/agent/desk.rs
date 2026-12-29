// The coordinating session's desk, as its agents' processes are known: a hook that runs in one reads the marker the runner gave it.

use super::ENV;

// The helper of the coordinating session's desk and the reader that judges the desk (`lane_watch`'s `watchdog/desk.rs`): each one's agent type,
// and its value of [`ENV`].
// PROCESS: `COORDINATOR_KEPT_AWAKE.desk_answers_first`
pub const DESK: &str = "session-desk";
pub const DESK_READER: &str = "desk-read";

// The variable that names the folder made for one helper's scratch as it started, and for no other's.
// PROCESS: `COORDINATOR_KEPT_AWAKE.desk_deletes_nothing`
pub const SCRATCH: &str = "KARO_DESK_SCRATCH";

// Whether this process (a hook) runs in a session of the desk's.
// PROCESS: `COORDINATOR_KEPT_AWAKE.desk_deletes_nothing`
#[must_use]
pub fn of_desk() -> bool {
    karo_text::env::opt(ENV).is_some_and(|v| [DESK, DESK_READER].contains(&v.trim()))
}

#[cfg(test)]
mod tests;
