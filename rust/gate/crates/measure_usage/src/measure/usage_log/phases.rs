// The steps a builder's runs held, from the event logs' `Phase` lines: a check's wait on a build slot, its compile and its tests, by the
// category `make task-time` books each to (`columns::category`); and the steps it books to none, a check's own, which
// [`super::parts::held`] tells by name. And when each tool call began, from the hooks' `PreToolUse` lines: a transcript dates a call by the
// message that sent it, so one sent behind a `make` in one message would be booked the whole wait for it.

use std::collections::HashMap;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::events::{or_s, ts, Event, Word};
use super::super::where_time::columns::{category, scratch_wait};
use super::read::{written, Agent};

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

// What the event logs say of the work: the steps, and when each tool call began, by its id.
#[derive(Debug, Default)]
pub struct Logged {
    pub phases: Vec<Phase>,
    pub starts: HashMap<String, f64>,
}

impl Logged {
    // `agents`, each call begun when its hook saw it: one the logs do not hold keeps its message's time.
    // PROCESS: TASK_USAGE_LOGGED.spend_by_rule
    pub fn started(&self, agents: &[Agent]) -> Vec<Agent> {
        let mut out = agents.to_vec();
        for call in out.iter_mut().flat_map(|a| &mut a.calls) {
            let end = call.t1.unwrap_or(f64::MAX);
            if let Some(&at) = self.starts.get(&call.id) {
                call.t0 = at.min(end).max(call.t0);
            }
        }
        out
    }
}

// A `PreToolUse` line's call and time.
fn start(line: &str) -> Option<(String, f64)> {
    let row: Value = serde_json::from_str(line).ok()?;
    let at = ts(row["t"].as_str()?).ok()?;
    let id = row["id"].as_str().filter(|_| row["ev"] == "PreToolUse")?;
    Some((id.to_owned(), at))
}

// What the logs under the git common directory `common` hold that ended at or after `since`.
pub fn load(common: &Path, since: f64) -> Logged {
    load_by(common, since, TAIL)
}

fn load_by(common: &Path, since: f64, first: u64) -> Logged {
    let logs = std::fs::read_dir(common.join("karo-events"));
    let mut out = Logged::default();
    for file in logs.into_iter().flatten().flatten().map(|e| e.path()) {
        if file.extension().is_none_or(|x| x != "jsonl") || written(&file) < since {
            continue;
        }
        let text = tail(&file, since, first).unwrap_or_default();
        let lines = text.lines().filter(|l| l.contains("\"Phase\""));
        out.phases
            .extend(lines.filter_map(phase).filter(|p| p.span.1 >= since));
        let lines = text.lines().filter(|l| l.contains("\"PreToolUse\""));
        out.starts
            .extend(lines.filter_map(start).filter(|(_, at)| *at >= since));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use karo_os::tempdir::TempDir;

    // Asserts TASK_USAGE_LOGGED.spend_by_rule.
    #[test]
    fn a_log_is_read_back_from_its_end_to_the_time_asked() {
        let dir = TempDir::new("usage-phases");
        let logs = dir.join("karo-events");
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
            let got = load_by(&dir, since, first).phases;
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
        let one = load(&dir, since).phases.pop().unwrap();
        assert_eq!(one.run, Some(7));
        assert_eq!((one.sid.as_str(), one.tree), ("s1", "/t/b2".into()));
        assert!((one.span.1 - one.span.0 - 30.0).abs() < f64::EPSILON);
        // a log last written before the time asked is not read, and none at all is none
        assert_eq!(load(&dir, karo_os::iso::now() + 60.0).phases, []);
        assert_eq!(load(&dir.join("none"), since).phases, []);
    }

    // Asserts TASK_USAGE_LOGGED.spend_by_rule. A read sent beside a `make` in one message began when the `make` ended.
    #[test]
    fn a_call_begins_when_its_hook_saw_it_and_not_when_its_message_was_sent() {
        let dir = TempDir::new("usage-starts");
        let logs = dir.join("karo-events");
        std::fs::create_dir_all(&logs).unwrap();
        let line = |ev: &str, id: &str, t: &str| {
            format!("{{\"ev\":\"{ev}\",\"id\":\"{id}\",\"t\":\"2026-12-19T{t}Z\"}}")
        };
        let text = [
            line("PreToolUse", "queued", "10:02:00"),
            line("PostToolUse", "queued", "10:02:01"),
            line("PreToolUse", "early", "09:59:00"),
            line("PreToolUse", "late", "10:30:00"),
            "cut \"PreToolUse\"".to_owned(),
        ];
        std::fs::write(logs.join("494-x.jsonl"), text.join("\n")).unwrap();
        let at = |t: &str| ts(&format!("2026-12-19T{t}Z")).unwrap();
        let call = |id: &str| super::super::read::Call {
            id: id.to_owned(),
            t0: at("10:00:00"),
            t1: Some(at("10:02:01")),
            ..Default::default()
        };
        let agent = Agent {
            head: super::super::read::Head::Other,
            kind: String::new(),
            sid: String::new(),
            turns: Vec::new(),
            calls: ["queued", "early", "late", "unlogged"].map(call).to_vec(),
        };
        let got = load(&dir, at("09:00:00")).started(&[agent]);
        let began: Vec<f64> = got[0].calls.iter().map(|c| c.t0).collect();
        let want = ["10:02:00", "10:00:00", "10:02:01", "10:00:00"].map(at);
        assert_eq!(began, want);
    }
}
