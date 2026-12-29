// A builder that ends without its own `make builder-done`, stopped at its context cap or killed, leaves its reversal rows, and no
// sweep of its own ever comes. So any builder's hand-in sweeps the rows whose author shows no life: neither the row nor the
// author's transcript written for [`karo_check_rounds::checks::arbiter::ENDED_S`].

use std::fs::File;
use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::super::append;
use super::clone;
use super::reversal::rounds_on;
use karo_check_rounds::checks::arbiter::{owed, ENDED_S};
use karo_check_rounds::checks::{common_dir, with_owed};
use karo_os::iso::now;

// With no `HOME` to look in, the hand-in of `b2` sweeps its own row alone. With one, the hand-in of `b5` sweeps its own, the old
// row of `b1`, whose transcript is gone, and that of `b3`, whose transcript is old. The row of `b4`, whose transcript was written
// just now, stays, and so does the session's own old row, which has no `by`.
#[test]
fn a_hand_in_sweeps_the_reversals_of_builders_that_ended() {
    let d = clone("reversal-ended");
    // pages that some check has rounds on, or their reversals would owe no ruling and leave no row; `page` is each one's file,
    // `short` its key here
    rounds_on(&d, &["q:0001"]);
    let page = |x: &str| format!("/research/questions/0001-{}.html", &x[1..]);
    let short = |k: &str| {
        k.replace("/research/questions/0001-", "/")
            .replace(".html", "")
    };
    let home = d.join("home");
    let session = home.join(".claude/projects/p/s1/subagents");
    std::fs::create_dir_all(&session).unwrap();
    let old = SystemTime::now() - Duration::from_secs_f64(ENDED_S + 60.0);
    for (by, at) in [("b3", old), ("b4", SystemTime::now())] {
        File::create(session.join(format!("agent-{by}.jsonl")))
            .unwrap()
            .set_modified(at)
            .unwrap();
    }
    let edit = |by: &str, file: &str, old: &str, new: &str| json!({"hook_event_name": "PreToolUse", "session_id": "s1", "agent_id": by, "cwd": d.to_string_lossy(), "tool_name": "Edit", "tool_input": {"file_path": file, "old_string": old, "new_string": new}});
    for (n, (by, file)) in [
        ("b1", "/f"),
        ("b2", "/g"),
        ("b3", "/h"),
        ("b4", "/i"),
        ("b5", "/j"),
        ("", "/k"),
    ]
    .into_iter()
    .enumerate()
    {
        append(
            &edit(by, &page(file), "A", "B"),
            &format!("{n}a"),
            &d,
            &none,
        )
        .unwrap();
        append(
            &edit(by, &page(file), "B", "A"),
            &format!("{n}b"),
            &d,
            &none,
        )
        .unwrap();
    }
    with_owed(&common_dir(&d), &mut |state| {
        for (key, row) in state.as_object_mut().unwrap() {
            if short(key) != "reversal:/j" {
                row["t"] = json!(now() - ENDED_S - 60.0);
            }
        }
        true
    })
    .unwrap();
    let keys = || {
        let mut k: Vec<String> = owed(&d).keys().map(|k| short(k)).collect();
        k.sort();
        k
    };
    let done = |by: &str| json!({"hook_event_name": "PostToolUse", "session_id": "s1", "agent_id": by, "cwd": d.to_string_lossy(), "tool_name": "Bash", "tool_input": {"command": "make builder-done T=T1 F=9 MSG=\"s\""}});
    append(&done("b2"), "7", &d, &none).unwrap();
    assert_eq!(
        keys(),
        [
            "reversal:/f",
            "reversal:/h",
            "reversal:/i",
            "reversal:/j",
            "reversal:/k"
        ]
    );
    let env = |k: &str| (k == "HOME").then(|| home.to_string_lossy().into_owned());
    append(&done("b5"), "8", &d, &env).unwrap();
    assert_eq!(keys(), ["reversal:/i", "reversal:/k"]);
}

fn none(_: &str) -> Option<String> {
    None
}

// The sweep itself: a `projects` root that is no directory judges no one ended, and a row with no time of its own is as old as
// can be.
#[test]
fn no_projects_root_sweeps_nothing_and_a_row_with_no_time_is_old() {
    let d = clone("reversal-ended-root");
    let common = common_dir(&d);
    let rows = json!({
        "reversal:/f": {"kind": "reversal", "sid": "s1", "by": "b1"},
        "reversal:/g": {"kind": "reversal", "sid": "s1", "by": "b2", "t": now()},
        "cascade@1": {"kind": "cascade", "by": "b1"},
    });
    std::fs::write(
        common.join(karo_check_rounds::checks::OWED),
        rows.to_string(),
    )
    .unwrap();
    let left = || -> Vec<String> {
        let mut k: Vec<String> = owed(&d).keys().cloned().collect();
        k.sort();
        k
    };
    karo_check_rounds::checks::arbiter::sweep_ended(&common, &d.join("no/projects"), now())
        .unwrap();
    assert_eq!(left().len(), 3);
    std::fs::create_dir_all(d.join("projects")).unwrap();
    karo_check_rounds::checks::arbiter::sweep_ended(&common, &d.join("projects"), now()).unwrap();
    assert_eq!(left(), ["cascade@1", "reversal:/g"]);
    assert!(karo_check_rounds::checks::arbiter::sweep_ended(
        Path::new("/proc/nonexistent/x"),
        &d.join("projects"),
        now()
    )
    .is_err());
}
