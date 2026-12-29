use std::io::Write as _;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::events::Lines;
use super::super::load;
use super::*;

fn event(v: &Value) -> Event {
    v.as_object().unwrap().clone().into()
}

// Red if a line that a table reads were let go: a category's, a counted run's, another tool's, or one of a check read by its spans; or if one
// that a reader after the runs asks for were left to the runs alone.
#[test]
fn only_a_line_no_table_reads_is_let_go() {
    let phase = |more: Value| {
        let mut v = json!({"ev": "Phase", "src": "rust", "step": "format"});
        v.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        event(&v)
    };
    for gone in [json!({}), json!({"step": "slot-tell"})] {
        assert!(unread(&phase(gone)));
    }
    for tied in [json!({"step": "slot-wait"}), json!({"step": "build"})] {
        let p = phase(tied);
        assert!(!unread(&p) && runs_alone(&p), "{p:?}");
    }
    for kept in [
        json!({"ev": "BgEnd"}),
        json!({"src": "land"}),
        json!({"step": "lint"}),
        json!({"make": book::tier::CHECK_GOAL}),
        json!({book::lane::TAG: "lane-1"}),
    ] {
        let p = phase(kept);
        assert!(!unread(&p) && !runs_alone(&p), "{p:?}");
    }
}

// Three logs whose lines interleave, two of them with lines of the same times: calls, a soft cap's stop, and set-aside lines past the window.
fn logs(dir: &TempDir) -> Vec<(String, PathBuf)> {
    ["450-x", "451-y", "452-z"]
        .iter()
        .enumerate()
        .map(|(n, feature)| {
            let path = dir.join(format!("{feature}.jsonl"));
            let mut log = std::fs::File::create(&path).unwrap();
            for i in 0..40 {
                let t = format!("2026-12-23T10:{:02}:{:02}Z", i, n / 2);
                let sid = format!("s{}", i % 3);
                let call = json!({"t": t, "sid": sid, "ev": "PreToolUse", "tool": "Read", "id": format!("{n}-{i}")});
                let step = ["build", "format", "lint"][i % 3];
                let phase = json!({"t": t, "sid": sid, "ev": "Phase", "src": "rust", "step": step, "run": i});
                let cap = json!({"t": t, "sid": sid, "ev": "Phase", "src": "soft-cap", "step": "stop"});
                for v in [call, phase, cap] {
                    writeln!(log, "{v}").unwrap();
                }
            }
            ((*feature).to_owned(), path)
        })
        .collect()
}

// Red if a line read through a file were lost, moved among those of its time, or changed otherwise than the same line of a list.
#[test]
fn lines_prepared_in_files_are_the_lists_changed_in_place() {
    let dir = TempDir::new("prepared");
    let logs = logs(&dir);
    let task = |lines: &mut [Event]| {
        for e in lines.iter_mut().filter(|e| is(e, "sid", "s1")) {
            e.insert("task", &json!("T1"));
        }
    };
    for until in ["2026-12-23T10:30:00Z", ""] {
        let since = "2026-12-23T10:02:00Z";
        let mut held = load(&logs, since, until).unwrap();
        let written = read(&logs, since, until).unwrap();
        assert_eq!(written.sids, ["s0", "s1", "s2"]);
        let (got, every) = written.prepared(&task, &task).unwrap();
        task(&mut held.stream);
        task(&mut held.aside);
        held.aside.retain(|p| !unread(p));
        let all = |lines: Lines| lines.each().map(std::borrow::Cow::into_owned).collect();
        let (stream, aside): (Vec<Event>, Vec<Event>) =
            (all((&got.stream).into()), all((&every).into()));
        assert!(stream.len() > 150 && stream == held.stream, "{until}");
        assert!(aside.len() > 100 && aside == held.aside, "{until}");
        assert_eq!(got.window, held.window);
        // each feature's first line stays, whoever reads it, for the features they name
        let mut seen = HashSet::new();
        held.aside
            .retain(|p| seen.insert(or_s(p, "feature")) || !runs_alone(p));
        assert!(got.aside == held.aside && got.aside.len() < aside.len());
    }
    assert!(read(&logs, "no time", "").is_err());
}
