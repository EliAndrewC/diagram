// How often each hook ran in the last day, hour by hour: what its slow runs are a share of.
//
// The guards that run are fixed by a call's event and tool, and the event logs hold a line for each call with both. So a guard's runs are the
// calls of that event and tool, and no hook has to write a row of its own for a quick run. A hook that the transcript alone holds is counted
// from its records there.
//
// PROCESS: STOP_HOOKS_TIME_BUDGET.slow_hook_said

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

// The runs under each name, by the hour they were in, as its stamp to the hour (`2026-12-26T01`).
pub type Hours = BTreeMap<String, BTreeMap<String, u32>>;

fn hour(at: f64) -> String {
    super::super::stamp(at)[..13].to_owned()
}

// One run at `at` of what is counted under `name`.
pub fn add(hours: &mut Hours, at: f64, name: &str) {
    let named = hours.entry(hour(at)).or_default();
    *named.entry(name.to_owned()).or_default() += 1;
}

// The hours that ended before `since` go.
pub fn forget(hours: &mut Hours, since: f64) {
    let first = hour(since);
    hours.retain(|h, _| *h >= first);
}

// All runs of what is counted under `name`.
pub fn of(hours: &Hours, name: &str) -> u32 {
    hours.values().filter_map(|named| named.get(name)).sum()
}

// Adds the hook calls that the event logs in `events` hold after `from`, up to `to`. Only the end of a log is read, and only a line of that
// time is parsed.
pub fn count(hours: &mut Hours, events: &Path, (from, to): (f64, f64)) {
    let first = super::super::stamp(from);
    let recent = |p: &Path| {
        let written = super::super::find::last_write(Some(p));
        p.extension().is_some_and(|e| e == "jsonl") && written.is_some_and(|t| t >= from)
    };
    let files = std::fs::read_dir(events).into_iter().flatten().flatten();
    for path in files.map(|f| f.path()).filter(|p| recent(p)) {
        for line in super::tail(&path).lines() {
            let utc = line.strip_prefix("{\"t\":\"").and_then(|l| l.get(..19));
            if utc.is_none_or(|t| t < &first[..19]) {
                continue;
            }
            let v: Value = serde_json::from_str(line).unwrap_or_default();
            let at = v["t"].as_str().and_then(karo_os::iso::parse);
            let (Some(at), Some(event)) = (at, v["ev"].as_str()) else {
                continue;
            };
            if at > from && at <= to {
                let tool = v["tool"].as_str().unwrap_or_default();
                add(hours, at, &super::on(event, tool));
            }
        }
    }
}
