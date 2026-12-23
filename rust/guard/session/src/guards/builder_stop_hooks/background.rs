// GUARD_EDIT_OK: 489 T78 - the rule holds every agent and names the kill of a run that will never end
// AN AGENT DOES NOT STOP ON ITS OWN BACKGROUND WORK (feature 464 T83, a builder's; every agent's since 489 T78, below; the GM 2026-11-30: "I'm still seeing a LOT of chatter in
// this session for stuff like > Agent ... is waiting on its own background work ... Is that not a change we've made yet?"). WHY: a
// builder that starts a check, census or profile in the background and ends its turn stops for nothing - each interim stop wakes the
// coordinating session, and the background run's notification wakes the builder again (tonight's T617, T214, T219, r58 and T621);
// 464 T68 put the checks in the foreground by the brief alone.
//
// THE SIGNAL, both halves the harness's own: the builder's transcript names each background shell it launched - a Bash result
// `Command running in background with ID: <id>. Output is being written to: <dir>/tasks/<id>.output`, or a foreground call the
// harness moved there (`... moved to the background (ID: <id>) ... Output is being written to: ...`) - and `/proc` says whether the
// shell still runs: a live process whose fd 1 or 2 is that file (`Procs::output_writer`). A launch whose shell has ended, or whose
// file nothing holds, is no live work, so the notification's lag (it comes after the shell ends) never holds a stop.
//
// THE WAIT IT NAMES: `timeout 170 tail --pid=<pid> -f /dev/null` in the foreground, repeated until it returns before its 170 s. NOT
// a Bash timeout of 600000 ms alone: a subagent's foreground call is moved to the background at 180 s whatever its timeout (measured
// 2026-11-29 over the session's last 400 subagent transcripts: 93 moves, every one at 180 s, 79 of them with `timeout` 600000), so a
// longer wait becomes background work of its own.
//
// EVERY AGENT (489 T78): on 2026-12-18 a measure-reader's first command, a `find` piped into `head`, hung; the agent reported and
// ended at 15:26Z with it running, and the GM saw it "waiting on a shell command" until about 17:00Z. So an ad-hoc agent, a defined
// one and an agent's own helper are held as a builder is, and the refusal names the kill of the shell's whole tree beside the wait:
// a hung run has no end to wait for, and killing the shell alone leaves what hangs under it.
//
// THE EXITS: [`TOKEN`] with a reason in the final message (no other: a builder whose next step needs only the run's end waits for
// it in the foreground), recorded; past the context cap, recorded (its calls but the handoff are refused, so it cannot wait).
//
// PROCESS: `BUILDER_STOPS_READY_TO_LAND`

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use l7r_guard_run_state::guards::finished_run_hooks::runs::Procs;

// PROCESS: BUILDER_STOPS_READY_TO_LAND.escapes_apart
// The escape: its own token, not the not-ready rule's `STOP_OK`.
pub(super) const TOKEN: &str = "BACKGROUND_STOP_OK";

// PROCESS: BUILDER_STOPS_READY_TO_LAND.background_held
// How long one wait runs: under a subagent's 180 s foreground cap, so the wait itself is never moved to the background.
const WAIT_S: u32 = 170;

static OUTPUT: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(
        r#"Output is being written to: ([^\s"\\]+/tasks/([A-Za-z0-9]+)\.output)"#,
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// One background shell of the agent's still running: its task id, the pid to wait on and its whole tree, children first.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Live {
    pub id: String,
    pub pid: u32,
    pub tree: Vec<u32>,
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.background_held
// Each background shell the agent's transcript `own` launched that a live process still writes, in launch order.
pub(super) fn live(own: &Path, procs: &Procs) -> Vec<Live> {
    let text = std::fs::read_to_string(own).unwrap_or_default();
    let mut seen: Vec<(String, PathBuf)> = Vec::new();
    for row in text
        .lines()
        .filter(|l| l.contains("Output is being written to: "))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let content = row.pointer("/message/content").and_then(Value::as_array);
        for b in content.into_iter().flatten() {
            if b.get("type").and_then(Value::as_str) != Some("tool_result") {
                continue;
            }
            let said = b.get("content").map(Value::to_string).unwrap_or_default();
            // both groups are required by the pattern, so every match holds both
            let found = OUTPUT
                .captures_iter(&said)
                .map_while(Result::ok)
                .filter_map(|cap| cap.get(1).zip(cap.get(2)));
            for (path, id) in found {
                if !seen.iter().any(|(i, _)| i == id.as_str()) {
                    seen.push((id.as_str().to_owned(), PathBuf::from(path.as_str())));
                }
            }
        }
    }
    seen.into_iter()
        .filter_map(|(id, path)| {
            procs.output_writer(&path).map(|pid| Live {
                id,
                pid,
                tree: procs.tree(pid),
            })
        })
        .collect()
}

// PROCESS: BUILDER_STOPS_READY_TO_LAND.background_held
// The block: what still runs, and the foreground wait for each.
pub(super) fn refusal(live: &[Live]) -> String {
    let runs = live
        .iter()
        .map(|l| format!("{} (pid {})", l.id, l.pid))
        .collect::<Vec<_>>()
        .join(", ");
    let waits = live
        .iter()
        .map(|l| format!("`timeout {WAIT_S} tail --pid={} -f /dev/null`", l.pid))
        .collect::<Vec<_>>()
        .join(", then ");
    let kills = live
        .iter()
        .map(|l| {
            let pids: Vec<String> = l.tree.iter().map(u32::to_string).collect();
            format!("`kill {}`", pids.join(" "))
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "builder-stop: your own background work still runs: {runs}. Stopping now only wakes the coordinating session for nothing. \
         Wait for it in the foreground - {waits} as a Bash call (timeout 600000), repeated until it returns before {WAIT_S} s - then \
         read its result and finish. End one that is hung or no longer needed: {kills}.\nAn agent that must stop with it running ends its final message with {TOKEN}=\"<reason, two words or more>\".\n"
    )
}
