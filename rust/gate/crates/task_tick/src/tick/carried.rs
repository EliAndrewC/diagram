// WHAT A HOST'S HAND-IN BUILT WITH IT, TICKED AFTER IT (495 T73): `make tick` of a task whose hand-ins carried others under `make
// builder-done ALSO=` (`l7r_gate_plan::plan::carried`, the pool log's `done` lines) ticks each still open after it, as built inside
// it. A procedure task's hand-in leaves its own box open for its close-out, and what it built with it waits for that tick (the land
// crate's `hand_in/own_tick.rs`'s `waiting`); its tick asks the host's close-out row, so it passes once the host's does. WHY: 495
// T68's hand-in on 2026-12-20 was refused for ALSO=T05, and the session withdrew T05 by hand.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use std::fmt::Write as _;
use std::path::Path;

use super::refusal::{Ask, Env};
use crate::Reply;

// `said`, the host's own tick of `host` in `dir` of `root` (passed through untouched where it refused), with each open task its
// hand-ins carried ticked after it under `note`: their words appended, the first refusal ending it with its words and exit 2.
pub(super) fn after(
    root: &Path,
    dir: &Path,
    host: &str,
    note: &str,
    env: Env,
    said: Reply,
) -> Reply {
    if said.code != 0 {
        return said;
    }
    let mut out = said;
    for task in l7r_gate_plan::plan::carried(dir, host) {
        let text = l7r_records::features::tasks::all_text(dir).unwrap_or_default();
        if l7r_records::features::tasks::archived(&text, &task) {
            continue;
        }
        let why = format!(
            "built in full by {host}'s hand-in (make builder-done ALSO=), ticked after it: {note}"
        );
        let got = super::tick(&Ask::with_env(root, dir, &task, &why, env), false, false);
        out.stdout.push_str(&got.stdout);
        out.stderr.push_str(&got.stderr);
        if got.code != 0 {
            let _ = writeln!(
                out.stderr,
                "tick: {host} stands ticked; {task}, built by its hand-in, was refused - answer it, then make tick T={task}"
            );
            out.code = got.code;
            return out;
        }
    }
    out
}
