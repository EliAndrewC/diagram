// The claims on a clone's uncommitted files: two tasks mid-edit beside each other, another feature's task of the same number, a landed
// task's line, and the lines that claim nothing.

use serde_json::json;
use std::collections::BTreeSet;

use super::{claims, dirty_of, truthy, World};

const NOW: &str = "2026-11-27T10:00:00Z";
const DIRTY: [&str; 11] = [
    "rust/mine/src/lib.rs",
    "rust/other/src/lib.rs",
    "docs/shared.md",
    "docs/landed.md",
    "rust/mine/src/new.rs",
    "rust/other/src/extra.rs",
    "docs/bash.md",
    "docs/sed.md",
    "docs/failed.md",
    "docs/both.md",
    "docs/reverted.md",
];

fn at(text: &str) -> f64 {
    karo_os::iso::parse(text).unwrap()
}

fn edit(t: &str, path: &str, task: &str, more: &str) -> String {
    format!("{{\"t\":\"{t}\",\"ev\":\"PostToolUse\",\"tool\":\"Edit\",\"cat\":\"edit\",\"path\":\"/c/{path}\",\"task\":\"{task}\"{more}}}\n")
}

fn bash(ev: &str, t: &str, writes: &str, task: &str) -> String {
    format!("{{\"t\":\"{t}\",\"ev\":\"{ev}\",\"tool\":\"Bash\",\"cat\":\"other tool\",\"writes\":[{writes}],\"task\":\"{task}\"}}\n")
}

// The clone: the five base files committed 100 s before the edits, 451-x's T77 and T78 landed 60 s after them.
fn world(log: &str) -> World<'_> {
    let n = NOW;
    let later = "2026-11-27T10:00:30.000Z";
    let mine = [
        edit(n, "rust/mine/src/lib.rs", "T86", ""),
        edit(n, "rust/other/src/lib.rs", "T84", ""),
        edit(n, "docs/shared.md", "T84", ""),
        edit(n, "docs/shared.md", "T86", ""),
        // a landed task's old line, a fallback line's, a PreToolUse line: none claims its file
        edit("2020-01-01T00:00:00.000Z", "docs/landed.md", "T50", ""),
        edit(n, "docs/bash.md", "T84", ",\"fallback\":true"),
        edit(n, "docs/bash.md", "T84", "").replace("PostToolUse", "PreToolUse"),
        // a line whose time does not parse, one with no task, one that is not JSON: none claims a file
        edit("never", "docs/bash.md", "T84", ""),
        edit(n, "docs/bash.md", "", ""),
        "{\"writes\": not json\n".to_owned(),
        // a Bash call's end and a failed end name their writes; a directory, a path outside the clone and a number claim nothing
        bash(
            "PostToolUse",
            n,
            "\"/c/docs/sed.md\",\"/c/rust/mine\",\"/elsewhere/docs/both.md\",7",
            "T84",
        ),
        bash("PostToolUseFailure", n, "\"/c/docs/failed.md\"", "T84"),
        // a Bash call's start names its writes too, and claims nothing
        bash("PreToolUse", n, "\"/c/docs/bash.md\"", "T84"),
        bash("PostToolUse", n, "\"/c/docs/both.md\"", "T84"),
        bash("PostToolUse", n, "\"/c/docs/both.md\"", "T86"),
        // newer than the file's last commit, older than its own task's landing: claims nothing
        bash("PostToolUse", later, "\"/c/docs/reverted.md\"", "T77"),
    ]
    .concat();
    World {
        root: "/c",
        feature: "451",
        dirty: DIRTY.iter().map(|s| (*s).to_owned()).collect(),
        log,
        events: vec![
            (
                "449-y".to_owned(),
                edit(n, "rust/other/src/extra.rs", "T86", ""),
            ),
            ("451-x".to_owned(), mine),
        ],
        now: at(NOW),
    }
}

// The clone's log: the landing newest, then the base commit with its five files.
fn log() -> String {
    let now = at(NOW);
    format!(
        "@{} 451-x: T77 T78 ticked (make land)\n\n@{} base\n\nrust/mine/src/lib.rs\nrust/other/src/lib.rs\ndocs/shared.md\ndocs/landed.md\ndocs/reverted.md\n",
        now + 60.0,
        now - 100.0
    )
}

// Each claimed file as `<path>: <task>@<feature> ...`.
fn claimed(w: &World) -> Vec<String> {
    claims(w)
        .iter()
        .map(|(rel, cs)| {
            let named: Vec<String> = cs.iter().map(|(f, t)| format!("{t}@{f}")).collect();
            format!("{rel}: {}", named.join(" "))
        })
        .collect()
}

// It would catch a line that claims a file it should not (a landed task's, a fallback's, a call's start), and a claim lost or given to
// the same task number of another feature.
#[test]
fn a_file_is_claimed_by_every_task_whose_edit_is_newer_than_its_last_commit_and_the_task_s_landing()
{
    let log = log();
    assert_eq!(
        claimed(&world(&log)),
        [
            "docs/both.md: T84@451-x T86@451-x",
            "docs/failed.md: T84@451-x",
            "docs/sed.md: T84@451-x",
            "docs/shared.md: T84@451-x T86@451-x",
            "rust/mine/src/lib.rs: T86@451-x",
            "rust/other/src/extra.rs: T86@449-y",
            "rust/other/src/lib.rs: T84@451-x",
        ]
    );
    // with no log, T77's line is after no landing and T50's still older than the window
    let unlogged = claimed(&world(""));
    assert!(unlogged.contains(&"docs/reverted.md: T77@451-x".to_owned()));
    assert!(!unlogged.iter().any(|c| c.starts_with("docs/landed.md")));
}

#[test]
fn the_status_s_paths_and_python_s_truth() {
    let got = dirty_of("R  new.md\0old.md\0 M a.rs\0C  copy.md\0orig.md\0?? b.md\0\0");
    let want: BTreeSet<String> = ["new.md", "a.rs", "copy.md", "b.md"]
        .map(str::to_owned)
        .into();
    assert_eq!(got, want);
    let truth = [
        json!(null),
        json!(true),
        json!(false),
        json!(0),
        json!(2),
        json!(""),
        json!("x"),
        json!([]),
        json!([1]),
        json!({}),
        json!({"a": 1}),
    ];
    assert_eq!(
        truth.map(|v| truthy(&v)),
        [false, true, false, false, true, false, true, false, true, false, true]
    );
}
