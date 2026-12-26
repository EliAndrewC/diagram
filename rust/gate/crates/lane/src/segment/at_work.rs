// Whether the correctness tier's runner has a check running now. An `owed` line alone does not say that promotion is stuck: the
// runner may owe one red's repair and go on to place the snapshot's other reds, or ask an open red again on `staging`'s tip, and
// the log says nothing of such a run until it ends. The machine's processes do.

use std::path::Path;

use crate::dispatch::builder::descendants_outside;
use serde_json::Value;

use crate::snapshot::GOAL;

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.stuck_means_idle
// Whether a check's `make` stands directly under the runner that the newest `start` of the tier's lines `ours` (newest first)
// names, among the processes of `proc` (`/proc`). A builder of the runner's that runs a check of its own does not count.
pub(super) fn checks(ours: &[Value], proc: &Path) -> bool {
    let start = ours.iter().find(|x| x["event"] == "start");
    let pid = start.and_then(|x| u32::try_from(x["pid"].as_u64()?).ok());
    pid.is_some_and(|p| !descendants_outside(proc, p, &|c| !is_check(proc, c)).is_empty())
}

// Whether process `pid` is the `make` of a check, as `snapshot::command` starts it.
fn is_check(proc: &Path, pid: u32) -> bool {
    let line = std::fs::read(proc.join(pid.to_string()).join("cmdline")).unwrap_or_default();
    let mut words = line.split(|b| *b == 0);
    words.next().is_some_and(|w| w.ends_with(b"make")) && words.any(|w| w == GOAL.as_bytes())
}
