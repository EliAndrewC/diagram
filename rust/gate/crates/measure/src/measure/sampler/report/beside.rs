//! WHAT THE CLONE'S LOGS SAY BESIDE THE SAMPLES (461 T163), so the builder-count question is answered by one command where 461
//! T35 needed a script of its own (`dev/measurements/2026-11-28/t35-builders/t35-analyze.py`):
//!
//! - each BRIEF's kind, by its holder (the pool's log, `<git common dir>/builder-pool.log`, its `brief` lines: `detail`, `kind`),
//!   so a sample's held trees are split into code builders and measurements - a measurement's tree compiles nothing of its own;
//! - each HAND-IN (the pool's log, its `done` lines), at its time;
//! - each SLOT WAIT of a pool tree (`Phase` lines whose `step` is `slot-wait`, not a `scratch` wait, from a tree the pool's log
//!   briefed - so neither the clone's nor the lane's own waits), its start and its seconds. Only the event logs written since a day
//!   before the window's first sample are read (`<git common dir>/l7r-events/*.jsonl`; the samples' folder is not descended), and
//!   of them only the lines holding `"slot-wait"` are parsed: the logs are about 150 MB, the waits a few thousand lines.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::Value;

/// What the report sets beside the samples.
#[derive(Default)]
pub struct Beside {
    /// Each brief: when, its holder (`461 T163`), its kind (`fix`, `measurement`, ...), in the order written.
    pub briefs: Vec<(f64, String, String)>,
    /// Each hand-in's time.
    pub dones: Vec<f64>,
    /// Each pool tree's slot wait: its start and its seconds.
    pub waits: Vec<(f64, f64)>,
}

impl Beside {
    /// The kind of `holder`'s brief at `at`: its latest brief at or before it; none where it has none.
    #[must_use]
    pub fn kind(&self, holder: &str, at: f64) -> Option<&str> {
        self.briefs
            .iter()
            .rfind(|(t, h, _)| *t <= at && h == holder)
            .map(|(_, _, k)| k.as_str())
    }
}

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn at(v: &Value, key: &str) -> Option<f64> {
    let t = l7r_shared::checks::arbiter::epoch_iso(v.get(key)?.as_str()?);
    (t > 0.0).then_some(t)
}

/// The logs of the clone whose git common directory is `common`, from `from` (epoch seconds) less a day.
#[must_use]
pub fn read(common: &Path, from: f64) -> Beside {
    let mut out = Beside::default();
    let pool =
        std::fs::read_to_string(common.join(l7r_shared::builder_queue::LOG)).unwrap_or_default();
    let mut trees = BTreeSet::new();
    for v in pool
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let Some(t) = at(&v, "utc") else { continue };
        match field("event").as_str() {
            "brief" => {
                trees.insert(name(&field("tree")));
                out.briefs.push((t, field("detail"), field("kind")));
            }
            "done" => out.dones.push(t),
            _ => {}
        }
    }
    let since = UNIX_EPOCH + Duration::from_secs_f64((from - 86_400.0).max(0.0));
    let logs = std::fs::read_dir(common.join("l7r-events"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .filter(|p| {
            p.metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|m| m >= since)
        });
    for log in logs {
        let Ok(bytes) = std::fs::read(&log) else {
            continue;
        };
        for line in bytes.split(|b| *b == b'\n') {
            if !line.windows(11).any(|w| w == b"\"slot-wait\"") {
                continue;
            }
            let clean: Vec<u8> = line.iter().copied().filter(|b| *b != 0).collect();
            let Ok(v) = serde_json::from_slice::<Value>(&clean) else {
                continue;
            };
            let is = |k: &str, want: &str| v.get(k).and_then(Value::as_str) == Some(want);
            let scratch = v
                .get("scratch")
                .is_some_and(|s| s.as_bool() != Some(false) && !s.is_null());
            let tree = name(v.get("clone").and_then(Value::as_str).unwrap_or(""));
            if !is("ev", "Phase") || !is("step", "slot-wait") || scratch || !trees.contains(&tree) {
                continue;
            }
            if let (Some(a), Some(b)) = (at(&v, "t0"), at(&v, "t1")) {
                out.waits.push((a, (b - a).max(0.0)));
            }
        }
    }
    out.waits.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}
