// The looks at process changes (529 T06): `make process-looks` started every [`EVERY_S`] as a process of its own, so that a slow command never
// holds up the watch, by the session's watchdog and the stand-in alike. What such a run asks of an agent is started in `asked.rs`. Two
// findings come of it:
//
// - [`DAMAGE`]: a figure marked as ongoing damage is far past its line. Its task is filed already, so it is logged and wakes nobody
//   (`kept.rs`).
// - [`KIND`]: the runs asked for have had no good end for [`STALE_S`], whether they fail, are killed or hang. It is said once, then hourly.

use std::path::Path;

use serde_json::{json, Value};

use super::{desk, lines, stall, Finding};

pub mod asked;

pub const KIND: &str = "looks-untaken";
pub const DAMAGE: &str = "look-damage";
// How often the looks are asked for.
// PROCESS: GUESS
const EVERY_S: f64 = 600.0;
// How long the asked runs may go without a good end.
// PROCESS: GUESS
const STALE_S: f64 = 7_200.0;
// When a run was last asked for, and since when none has ended well, in the lane's directory. The two others are written by the run
// (`process_checks`' `looks/take.rs`): its last good end, and the damage it found.
const ASKED: &str = "looks-asked.json";
const DONE: &str = "looks.json";
const DAMAGES: &str = "looks-damage.jsonl";

// One step at `now`: a run started by `start` where one is due, and what is found, `log` being the watchdog's and `again` the seconds before
// a stall is said again.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at
pub fn step(common: &Path, log: &[Value], now: f64, again: f64, start: &dyn Fn()) -> Vec<Finding> {
    let dir = karo_text::names::lane_dir(common);
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
    let time = |text: &str, key: &str| {
        let v = serde_json::from_str::<Value>(text).unwrap_or(Value::Null);
        v[key].as_f64()
    };
    let (asked, done) = (read(ASKED), time(&read(DONE), "done"));
    let last = time(&asked, "asked");
    // the wait for a good end starts at the first asking after the last one
    let since = time(&asked, "since")
        .filter(|s| done.is_none_or(|d| d < *s))
        .unwrap_or(now);
    if last.is_none_or(|t| now - t >= EVERY_S) {
        // written first: where it cannot be, the next check asks again
        let _ = std::fs::write(
            dir.join(ASKED),
            json!({"asked": now, "since": since}).to_string(),
        );
        start();
    }
    let mut out: Vec<Finding> = read(DAMAGES)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| !stall::said(log, DAMAGE, l["key"].as_str().unwrap_or_default()))
        .map(|l| Finding {
            kind: DAMAGE,
            line: l["line"].as_str().unwrap_or_default().to_owned(),
            evidence: json!({"key": l["key"]}),
        })
        .collect();
    let stale = stall::period(since, now, STALE_S, again).map(|n| stall::key(since, n));
    if let Some(key) = stale.filter(|k| !stall::said(log, KIND, k)) {
        out.push(Finding {
            kind: KIND,
            line: format!(
                "watchdog: the looks at process changes have not been taken since {}: run make process-looks and mend what stops it",
                super::stamp(since)
            ),
            evidence: json!({"key": key}),
        });
    }
    out
}

// [`step`] over the live clone, the run started detached from the coordinator's tree, and the agent a run asks for started by `env`.
pub fn live(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: f64,
    again: f64,
) -> Vec<Finding> {
    let agent = |agent: &str, prompt: &str| desk::live(common, env, agent, prompt);
    asked::step(common, &crate::real::proc(), now, &agent);
    let tree = karo_text::layout::Layout::from_common(common).coordinator();
    let start = || {
        // `setsid -f` ends at once and leaves the run on its own; a run that cannot start has no good end, which is said
        let _ = std::process::Command::new("setsid")
            .args(["-f", "make", "-s", "process-looks"])
            .current_dir(&tree)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    };
    step(common, &lines(common), now, again, &start)
}

#[cfg(test)]
mod tests;
