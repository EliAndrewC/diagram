// A tool that a builder built though its task had not changed it. The launchers take a kept build there (`tools_spare_build` in
// `scripts/hooks/lib/tool-source.sh`), so such a build is a path past that rule, and the bar is none. On 2026-12-25 there were 52 in eight
// hours, and nobody saw them until the GM asked. Each build's `Phase` line in the event logs says it, by the end of its `kept_why`.
//
// A build its builder gave a reason for (`OWN_BUILD_OK=`) ends otherwise and is never said: `make tool-builds` counts those apart.
//
// Found once: a check reads the builds that ended since the last line of the watchdog's log that holds any, and [`WINDOW_S`] back at most. It
// wakes nobody: what took the build past the kept one is a task's to find, and promotion's runner files that task ([`super::filing`]).
//
// PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;

use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::{filing, Finding};

// The finding's kind in the watchdog's log.
pub const KIND: &str = "needless-tool-build";
// How the launchers end the `kept_why` of a build no reason was given for (`tools_unchanged_why` in `scripts/hooks/lib/tool-source.sh`); `make tool-builds` reads the same words.
const UNCHANGED: &str = " (tool unchanged)";
// GUESS: how far back the first check reads: two hours, past any gap between two watches of a working day.
// PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
pub const WINDOW_S: f64 = 7_200.0;
// GUESS: how much of each log is read from its end. The busiest gains about 1 MB an hour.
// PROCESS: NONE - a read's size
const TAIL: u64 = 4 << 20;
// PROCESS: NONE - the builds one line names before it counts the rest
const SHOWN: usize = 4;

// The end of a file, a cut first line among it; empty where it cannot be read.
fn tail(file: &Path) -> String {
    let read = || -> std::io::Result<String> {
        let mut f = std::fs::File::open(file)?;
        let from = f.metadata()?.len().saturating_sub(TAIL);
        f.seek(SeekFrom::Start(from))?;
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    read().unwrap_or_default()
}

// The needless builds of the logs under `events` that ended after `since`, by their end.
fn builds(events: &Path, since: f64) -> Vec<(f64, String)> {
    let logs = std::fs::read_dir(events).into_iter().flatten().flatten();
    let moved = logs.filter(|e| {
        let at = e.metadata().and_then(|m| m.modified());
        at.is_ok_and(|t| {
            t.duration_since(UNIX_EPOCH)
                .is_ok_and(|d| d.as_secs_f64() >= since)
        })
    });
    let mut out: Vec<(f64, String)> = Vec::new();
    for log in moved {
        for line in tail(&log.path())
            .lines()
            .filter(|l| l.contains("\"Phase\"") && l.contains(UNCHANGED))
        {
            let v: Value = serde_json::from_str(line).unwrap_or_default();
            let text = |key: &str| v[key].as_str().unwrap_or_default();
            let (Some(from), Some(to)) = (
                karo_os::iso::parse(text("t0")),
                karo_os::iso::parse(text("t1")),
            ) else {
                continue;
            };
            let Some(why) = text("kept_why").strip_suffix(UNCHANGED) else {
                continue;
            };
            if to <= since {
                continue;
            }
            let tree = text("clone").rsplit('/').next().unwrap_or_default();
            let task = if v["task"].is_string() {
                text("task")
            } else {
                "no task named"
            };
            let (name, secs) = (text("name"), to - from);
            out.push((to, format!("{name} in {tree} ({task}), {secs:.0} s: {why}")));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.dedup();
    out
}

// The finding at `now`, where such a build ended since `log`, the watchdog's, last said one.
#[must_use]
pub fn found(events: &Path, log: &[Value], now: f64) -> Option<Finding> {
    let said = log
        .iter()
        .filter_map(|l| {
            l["found"].as_array()?.iter().find(|f| f["kind"] == KIND)?["evidence"]["to"].as_f64()
        })
        .fold(now - WINDOW_S, f64::max);
    let got = builds(events, said);
    let (to, _) = got.last()?;
    let mut named: Vec<&str> = got.iter().take(SHOWN).map(|(_, l)| l.as_str()).collect();
    let rest = got.len().saturating_sub(SHOWN);
    let more = format!("{rest} more");
    if rest > 0 {
        named.push(&more);
    }
    let builds = named.join("; ");
    let own = Filing {
        key: format!("{KIND} {}", super::stamp(*to)),
        mark: KIND.to_owned(),
        hook: String::new(),
        title: "a builder built a tool its task had not changed, which a kept build should have spared: what took it past the kept build \
                is found and mended"
            .to_owned(),
        note: format!("a tool its task had not changed was built: {builds}"),
        asks: "Each build is a `tool-build` row of the event logs, its `kept_why` the reason the launcher gave (`tools_spare_build` in \
               `scripts/hooks/lib/tool-source.sh`); the day's count is `make tool-builds`. Find what took it past the kept build, and mend \
               that and every other place that shares it."
            .to_owned(),
        benefit: String::new(),
        ..Filing::default()
    };
    Some(Finding {
        kind: KIND,
        line: format!(
            "watchdog: a builder built a tool its task had not changed, which a kept build should have spared - {builds} - promotion's \
             runner files it; the day's count: make tool-builds"
        ),
        evidence: filing::with(json!({"to": to, "builds": got.len()}), &[own]),
    })
}

#[cfg(test)]
mod tests;
