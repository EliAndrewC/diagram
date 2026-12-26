// THE BUILD LINES of the event logs (`l7r-events/*.jsonl`), read once a look: what each build compiled and why, each wait for a place at the
// compiler, each tool built and each test run.

use std::io::{BufRead as _, BufReader};
use std::path::Path;

use serde_json::Value;

// How far before the last look a line is still read: a task finished since may have begun before it, and whether a crate had been compiled
// elsewhere is asked of the day before.
// PROCESS: GUESS
pub const BACK_S: f64 = 86_400.0;

// One line of the Rust builds: the log it stands in, whose name opens with the feature's, and its start and end.
pub struct Line {
    pub log: String,
    pub from: f64,
    pub to: f64,
    pub v: Value,
}

impl Line {
    #[must_use]
    pub fn is(&self, step: &str) -> bool {
        self.v["step"] == step
    }

    #[must_use]
    pub fn took(&self) -> f64 {
        (self.to - self.from).max(0.0)
    }

    // Whether it was run in a tree of the pool: `b<n>`, or `light<n>`.
    #[must_use]
    pub fn in_pool(&self) -> bool {
        let clone = self.v["clone"].as_str().unwrap_or_default();
        let tree = clone.rsplit_once("/.worktrees/").map_or("", |(_, t)| t);
        let number = tree
            .strip_prefix("light")
            .or_else(|| tree.strip_prefix('b'));
        number.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    }

    // Whether promotion's own test of `staging` ran it.
    #[must_use]
    pub fn in_promotion(&self) -> bool {
        self.v["make"] == "check-tier"
    }

    // The crates it compiled, each with its seconds.
    pub fn units(&self) -> impl Iterator<Item = (&Value, f64)> {
        let all = self.v["units"].as_array().into_iter().flatten();
        all.filter_map(|u| Some((u, u["secs"].as_f64().filter(|s| *s > 0.0)?)))
    }
}

// Whether a log stands there to be read.
#[must_use]
pub fn readable(common: &Path) -> bool {
    let dir = std::fs::read_dir(common.join("l7r-events"));
    let mut files = dir.into_iter().flatten().flatten().map(|f| f.path());
    files.any(|f| f.extension().is_some_and(|e| e == "jsonl") && std::fs::File::open(f).is_ok())
}

// The steps a figure is read from.
const STEPS: [&str; 4] = ["build", "test", "slot-wait", "tool-build"];

// Whether `line` may be one of [`STEPS`] begun at `day` or later, told by its text: a parse of each line took most of a look's time.
fn wanted(line: &[u8], day: &str) -> bool {
    // the fields stand first, and a line's tail may be long
    let head = String::from_utf8_lossy(&line[..line.len().min(400)]);
    let after = |key: &str| head.split_once(key).map(|(_, rest)| rest);
    let step = after("\"step\":\"").and_then(|r| r.split('"').next());
    step.is_some_and(|s| STEPS.contains(&s))
        && after("\"src\":\"").is_some_and(|r| r.starts_with("rust\""))
        && after("\"t0\":\"").is_some_and(|r| r >= day.trim_end_matches('Z'))
}

// The lines of `common` that began from `since` to `until`, the oldest first. A log untouched since then is not opened, and a line of anything
// else is passed over by its text, unread: the logs hold over a gigabyte.
#[must_use]
pub fn read(common: &Path, (since, until): (f64, f64)) -> Vec<Line> {
    let mut out = Vec::new();
    let day = super::utc(since);
    let dir = std::fs::read_dir(common.join("l7r-events"));
    for file in dir.into_iter().flatten().flatten() {
        let at = file.path();
        let moved = file.metadata().and_then(|m| m.modified()).ok();
        let old = moved.is_none_or(|t| {
            t.duration_since(std::time::SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64()
                < since
        });
        if old || at.extension().is_none_or(|e| e != "jsonl") {
            continue;
        }
        let log = file.file_name().to_string_lossy().into_owned();
        let Ok(open) = std::fs::File::open(&at) else {
            continue;
        };
        for line in BufReader::new(open).split(b'\n').map_while(Result::ok) {
            if !wanted(&line, &day) {
                continue;
            }
            let v: Value = serde_json::from_slice(&line).unwrap_or_default();
            let time = |k: &str| v[k].as_str().and_then(l7r_os::iso::parse);
            if let (Some(from), Some(to)) = (time("t0"), time("t1")) {
                if since <= from && from < until {
                    out.push(Line {
                        log: log.clone(),
                        from,
                        to,
                        v,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.from.total_cmp(&b.from));
    out
}
