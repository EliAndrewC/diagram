// What the clone's logs say beside the samples, so that one command answers how many builders fit:
//
// - Each brief's kind, by its holder (the pool's log, `<git common dir>/builder-pool.log`, its `brief` lines: `detail`, `kind`), so
//   that a sample's held trees are split into code builders and measurements, whose trees compile nothing of their own.
// - Each hand-in (the pool's log, its `done` lines), at its time.
// - Each slot wait of a pool tree, its start and its seconds: the `Phase` lines whose `step` is `slot-wait`, not a `scratch` wait,
//   from a tree the pool's log briefed, so neither the clone's nor the lane's own waits.
// - Each work span of a pool tree: a `Phase` line of a briefed tree whose step is a build, test, lint or cover one ([`WORK`]), so
//   that a sample can be keyed by the trees at work over it as well as by the trees held.
//
// The event logs (`<git common dir>/l7r-events/*.jsonl`, the samples' folder not descended) hold hundreds of megabytes and the
// lines wanted are a few thousand. So only the logs written since a day before the window's first sample are read, and of them only
// the lines that hold `"slot-wait"`, or `"step":"` and a work step, are parsed.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::Value;

// What the report sets beside the samples.
#[derive(Default)]
pub struct Beside {
    // Each brief: when, its holder (`461 T163`), its kind (`fix`, `measurement`, ...), in the order written.
    pub briefs: Vec<(f64, String, String)>,
    // Each hand-in's time.
    pub dones: Vec<f64>,
    // Each pool tree's slot wait: its start and its seconds.
    pub waits: Vec<(f64, f64)>,
    // Each pool tree's work span, a `Phase` line whose step is [`WORK`]'s: its start, its end and its tree, by start.
    pub work: Vec<(f64, f64, String)>,
    // The longest work span's seconds, so a sample's spans are searched from its time less it.
    longest: f64,
}

// The steps a tree is at work in; `cover-build` and `cover-run` count by their prefix. Left out: `tool-build` (the gate's own
// tools, built once a machine), the slot steps (a wait is no work), `format` and `prewarm`.
pub const WORK: [&str; 4] = ["build", "test", "lint", "cover"];

// Whether `step` is a work step ([`WORK`]).
fn working(step: &str) -> bool {
    WORK.iter()
        .any(|w| step == *w || (*w == "cover" && step.starts_with("cover-")))
}

impl Beside {
    // The kind of `holder`'s brief at `at`: its latest brief at or before it; none where it has none.
    #[must_use]
    pub fn kind(&self, holder: &str, at: f64) -> Option<&str> {
        self.briefs
            .iter()
            .rfind(|(t, h, _)| *t <= at && h == holder)
            .map(|(_, _, k)| k.as_str())
    }

    // The pool trees at work at `at`: those with a [`WORK`] span over it. None where no work span was read at all, as for a log
    // older than the event logs.
    #[must_use]
    pub fn at_work(&self, at: f64) -> Option<u64> {
        if self.work.is_empty() {
            return None;
        }
        let from = self.work.partition_point(|w| w.0 < at - self.longest);
        let to = self.work.partition_point(|w| w.0 <= at);
        let trees: BTreeSet<&str> = self.work[from..to]
            .iter()
            .filter(|w| w.1 >= at)
            .map(|w| w.2.as_str())
            .collect();
        u64::try_from(trees.len()).ok()
    }
}

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn at(v: &Value, key: &str) -> Option<f64> {
    let t = l7r_check_rounds::checks::arbiter::epoch_iso(v.get(key)?.as_str()?);
    (t > 0.0).then_some(t)
}

// The logs of the clone whose git common directory is `common`, from `from` (epoch seconds) less a day.
#[must_use]
pub fn read(common: &Path, from: f64) -> Beside {
    let mut out = Beside::default();
    let pool = std::fs::read_to_string(common.join(l7r_base::names::POOL_LOG)).unwrap_or_default();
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
            let wait = line.windows(11).any(|w| w == b"\"slot-wait\"");
            if !wait && !work_line(line) {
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
            if !is("ev", "Phase") || scratch || !trees.contains(&tree) {
                continue;
            }
            let (Some(a), Some(b)) = (at(&v, "t0"), at(&v, "t1")) else {
                continue;
            };
            if is("step", "slot-wait") {
                out.waits.push((a, (b - a).max(0.0)));
            } else if working(v.get("step").and_then(Value::as_str).unwrap_or("")) {
                out.longest = out.longest.max(b - a);
                out.work.push((a, b, tree));
            }
        }
    }
    out.waits.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.work.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

// Whether a raw line may be a work `Phase` line: it writes `"step":"` and a [`WORK`] step after it. The cheap test before a parse,
// as `"slot-wait"` is for a wait.
fn work_line(line: &[u8]) -> bool {
    const KEY: &[u8] = b"\"step\":\"";
    line.windows(KEY.len())
        .position(|w| w == KEY)
        .is_some_and(|i| {
            let rest = &line[i + KEY.len()..];
            WORK.iter().any(|w| rest.starts_with(w.as_bytes()))
        })
}
