// The steps a builder's runs held, from the event logs' `Phase` lines: a check's wait on a build slot, its compile and its tests, by the
// category `make task-time` books each to (`columns::category`); and the steps it books to none, a check's own, which
// [`super::parts::held`] tells by name.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::events::{or_s, ts, Event, Word};
use super::super::where_time::columns::{category, scratch_wait};
use super::read::written;

// The bytes first read from a log's end, then eight times as many until they reach back far enough. GUESS: a busy log grows by some 2 MB
// an hour, and a task takes one to three.
// PROCESS: NONE (a record's reading, no process decision)
const TAIL: u64 = 8 << 20;

#[derive(Debug, Clone, PartialEq)]
pub struct Phase {
    pub sid: String,
    // The tree it ran in.
    pub tree: PathBuf,
    pub span: (f64, f64),
    // None for a check's step that `make task-time` books to its run.
    pub cat: Option<&'static str>,
    // Its name and the make target it ran under; no name for a step told by none ([`named`]).
    pub step: Word,
    pub make: Word,
    // The process that ran it; none where the line does not say.
    pub run: Option<u64>,
}

// The span over which the shared cache served a build: it holds the build and the tests after it, and is no work of its own.
const SERVED: &str = "shared-build";

// Whether a step is told by its name: those of a check's own run, and none of a hand-in, whose steps stand inside each other.
fn named(src: &str, step: &str) -> bool {
    ["rust", "check", "gate"].contains(&src) && step != SERVED
}

// The text of `file` from a line written before `since` on, or the whole of it.
fn tail(file: &Path, since: f64, first: u64) -> Option<String> {
    let mut f = std::fs::File::open(file).ok()?;
    let len = f.metadata().ok()?.len();
    let mut take = first;
    loop {
        let from = len.saturating_sub(take);
        f.seek(SeekFrom::Start(from)).ok()?;
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes).ok()?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        // the first line may be cut, so the second says how far back the tail reaches
        let oldest = text.lines().skip(1).find_map(time);
        if from == 0 || oldest.is_some_and(|t| t < since) {
            return Some(text);
        }
        take *= 8;
    }
}

// A log line's time.
fn time(line: &str) -> Option<f64> {
    let row: Value = serde_json::from_str(line).ok()?;
    ts(row["t"].as_str()?).ok()
}

// A line's phase, where it is one of a category or a step told by its name.
fn phase(line: &str) -> Option<Phase> {
    let fields: serde_json::Map<String, serde_json::Value> = serde_json::from_str(line).ok()?;
    let run = fields.get("run").and_then(Value::as_u64);
    let row = Event::from(fields);
    let at = |k: &str| ts(&or_s(&row, k)).ok();
    if scratch_wait(&row) {
        return None;
    }
    let (cat, step) = (category(&row), or_s(&row, "step"));
    if cat.is_none() && !named(&or_s(&row, "src"), &step) {
        return None;
    }
    Some(Phase {
        sid: or_s(&row, "sid"),
        tree: or_s(&row, "clone").into(),
        span: (at("t0")?, at("t1")?),
        cat,
        step: step.as_str().into(),
        make: or_s(&row, "make").as_str().into(),
        run,
    })
}

// Every phase under the git common directory `common` that ended at or after `since`.
pub fn load(common: &Path, since: f64) -> Vec<Phase> {
    load_by(common, since, TAIL)
}

fn load_by(common: &Path, since: f64, first: u64) -> Vec<Phase> {
    let logs = std::fs::read_dir(common.join("l7r-events"));
    let mut out = Vec::new();
    for file in logs.into_iter().flatten().flatten().map(|e| e.path()) {
        if file.extension().is_none_or(|x| x != "jsonl") || written(&file) < since {
            continue;
        }
        let text = tail(&file, since, first).unwrap_or_default();
        let lines = text.lines().filter(|l| l.contains("\"Phase\""));
        out.extend(lines.filter_map(phase).filter(|p| p.span.1 >= since));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use l7r_os::tempdir::TempDir;

    #[test]
    fn a_log_is_read_back_from_its_end_to_the_time_asked() {
        let dir = TempDir::new("usage-phases");
        let logs = dir.join("l7r-events");
        std::fs::create_dir_all(&logs).unwrap();
        let line = |m: u32, step: &str, more: &str| {
            format!("{{\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"{step}\",\"t0\":\"2026-12-19T10:{m:02}:00Z\",\"t1\":\"2026-12-19T10:{m:02}:30Z\",\"t\":\"2026-12-19T10:{m:02}:30Z\",\"clone\":\"/t/b2\",\"sid\":\"s1\"{more}}}")
        };
        let text = [
            line(0, "build", ""),
            line(10, "build", ""),
            "{\"ev\":\"Phase\",\"t\":\"2026-12-19T10:11:00Z\"}".to_owned(),
            line(20, "slot-wait", ",\"scratch\":true"),
            line(20, "slot-wait", ""),
            line(30, "test", ",\"make\":\"rust-test\""),
            line(31, "shared-build", ""),
            line(32, "format", ",\"make\":\"builder-checks\",\"run\":7"),
            line(33, "settle", "").replace("\"rust\"", "\"hand-in\""),
            "cut \"Phase\"".to_owned(),
        ];
        std::fs::write(logs.join("494-x.jsonl"), text.join("\n")).unwrap();
        std::fs::write(logs.join("notes.log"), text.join("\n")).unwrap();
        let since = ts("2026-12-19T10:05:00Z").unwrap();
        for first in [10, 900, TAIL] {
            let got = load_by(&dir, since, first);
            let cats: Vec<_> = got
                .iter()
                .map(|p| (p.cat, p.step.as_str(), p.make.as_str()))
                .collect();
            // the cache's span and a hand-in's step are none
            let want = [
                (Some("compile"), "build", ""),
                (Some("waiting on a build slot"), "slot-wait", ""),
                (Some("tests"), "test", "rust-test"),
                (None, "format", "builder-checks"),
            ];
            assert_eq!(cats, want, "{first}");
        }
        let one = load(&dir, since).pop().unwrap();
        assert_eq!(one.run, Some(7));
        assert_eq!((one.sid.as_str(), one.tree), ("s1", "/t/b2".into()));
        assert!((one.span.1 - one.span.0 - 30.0).abs() < f64::EPSILON);
        // a log last written before the time asked is not read, and none at all is none
        assert_eq!(load(&dir, l7r_os::iso::now() + 60.0), []);
        assert_eq!(load(&dir.join("none"), since), []);
    }
}
