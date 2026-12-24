// What a make target has actually been costing, from the recorded runs.
//
// A cost typed into a message goes out of date and nothing says so. So whatever states one asks here, and says nothing when the log
// cannot answer. Only green runs count: a failed gate's elapsed time measures where it stopped, not what it costs.

use std::path::Path;

use serde_json::Value;

use super::{json_files, median, reply};

// PROCESS: TARGET_TIME_RATCHETED.done_on_the_median
const RECENT: usize = 25;

// PROCESS: TARGET_TIME_RATCHETED.full_runs_only
// The last [`RECENT`] green runs of `target` in the class asked, oldest first, an incremental run left out. Every tree of the
// checkout writes to the one store of the git common directory (`l7r_records::records`), so they are the runs of all of them.
fn runs(root: &Path, target: &str, scope: Option<&str>, cache: Option<&str>) -> Vec<Value> {
    let log = l7r_records::records::log_dir(root, l7r_records::records::RUN);
    let mut all: Vec<Value> = json_files(&log)
        .iter()
        .filter_map(|path| {
            serde_json::from_str::<Value>(&std::fs::read_to_string(path).unwrap_or_default()).ok()
        })
        .filter(|rec| {
            rec["target"] == target
                && rec["result"] == "green"
                && rec["mode"] != "incremental"
                && scope.is_none_or(|s| rec["scope"] == s)
                && cache.is_none_or(|c| rec["cache"] == c)
        })
        .collect();
    all.sort_by_key(|r| r["utc"].as_str().unwrap_or_default().to_owned());
    let start = all.len().saturating_sub(RECENT);
    all.split_off(start)
}

// PROCESS: GUARD_FIRINGS_LOGGED.no_typed_duration
// The median of recent green runs, of one roll-cache class when asked: "recent" means the last 25 of that class.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Python's int() of a duration in seconds"
)]
#[must_use]
pub fn median_seconds(
    root: &Path,
    target: &str,
    scope: Option<&str>,
    cache: Option<&str>,
) -> Option<i64> {
    let mut seconds: Vec<f64> = runs(root, target, scope, cache)
        .iter()
        .map(|r| r["seconds"].as_f64().unwrap_or(0.0))
        .collect();
    if seconds.is_empty() {
        return None;
    }
    Some(median(&mut seconds) as i64)
}

// PROCESS: TARGET_TIME_RATCHETED.warm_and_cold_apart
// How many recent green runs the class holds: what the ratchet's below-sample rule reads.
#[must_use]
pub fn class_count(root: &Path, target: &str, scope: Option<&str>, cache: Option<&str>) -> usize {
    runs(root, target, scope, cache).len()
}

// `l7r-gate measure gatecost <target> [scope] [cache] | --count <target> [scope] [cache]`. A median is printed only where the log
// can answer; `--count` prints 0 where it cannot.
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    let (count, words) = match args.first().map(String::as_str) {
        Some("--count") => (true, &args[1..]),
        _ => (false, args),
    };
    let Some(target) = words.first() else {
        return reply(String::new(), String::new(), 0);
    };
    let scope = words.get(1).map(String::as_str);
    let cache = words.get(2).map(String::as_str).filter(|c| !c.is_empty());
    let text = if count {
        format!("{}\n", class_count(root, target, scope, cache))
    } else {
        median_seconds(root, target, scope, cache).map_or_else(String::new, |m| format!("{m}\n"))
    };
    reply(text, String::new(), 0)
}

#[cfg(test)]
mod tests;
