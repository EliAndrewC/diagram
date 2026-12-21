// 477 T417: the builders active are the held builders' trees whose holder wrote an event-log line within `LIVE_S` - in its own
// feature's file, or in any for a repair's tree; a stale line, another feature's, a file not written lately and a torn line count
// for none.

use std::path::Path;
use std::time::{Duration, SystemTime};

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::json;

use super::super::active::{count, LIVE_S, TAIL};

// `secs` before now as the event log stamps it (`2026-12-12T20:11:03.516Z`), asked of `date`.
fn stamp(secs: u64) -> String {
    let at = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        - secs;
    let done = std::process::Command::new("date")
        .args(["-u", "-d", &format!("@{at}"), "+%Y-%m-%dT%H:%M:%S.000Z"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

// A tool call's line of `task`, `secs` ago.
fn line(task: &str, secs: u64) -> String {
    json!({"t": stamp(secs), "ev": "PreToolUse", "tool": "Bash", "task": task}).to_string() + "\n"
}

// The event log's file `name` under the repository's git directory, holding `text`.
fn events(root: &Path, name: &str, text: &str) {
    put(root, &format!(".git/l7r-events/{name}"), text);
}

// The builders active now, none of them the lane's own, no process under the fake `/proc` (`proc`, absent until a test makes it).
fn now(root: &Path) -> usize {
    let logs = l7r_lane::lane_wake::Reading::new(root.join(".git"));
    let a = count(
        &logs,
        &root.join("proc"),
        SystemTime::now(),
        &std::collections::BTreeSet::new(),
    );
    assert_eq!(a.outside, [0; 3]);
    a.counted
}

#[test]
fn a_held_tree_is_active_only_where_its_task_wrote_a_recent_line_in_its_feature_s_file() {
    let dir = repo("lane-segment-active");
    let root = dir.path();
    // no tree held: none, whatever the log holds
    events(root, "470-x.jsonl", &line("T1", 5));
    assert_eq!(now(root), 0);
    super::pool(root, "HEAD");
    // 470 T1 wrote a line 5 s ago; 468 T2 none
    assert_eq!(now(root), 1);
    // 468 T2's line in another feature's file, a line with no task, a torn line and a file not of the log count for nothing
    let stale = LIVE_S + 60;
    events(
        root,
        "471-y.jsonl",
        &format!(
            "{}{{\"t\":\"x\",\n{}",
            line("T2", 5),
            json!({"t": stamp(5), "ev": "Stop"})
        ),
    );
    events(root, "468-z.txt", &line("T2", 5));
    assert_eq!(now(root), 1);
    // 468 T2's own line, but older than LIVE_S
    events(root, "468-z.jsonl", &line("T2", stale));
    assert_eq!(now(root), 1);
    // and a recent one after it
    events(
        root,
        "468-z.jsonl",
        &format!("{}{}", line("T2", stale), line("T2", 30)),
    );
    assert_eq!(now(root), 2);
    // a file last written before the window is not opened, its lines whatever they say
    let old = SystemTime::now() - Duration::from_secs(LIVE_S * 2);
    let f = std::fs::File::options()
        .write(true)
        .open(root.join(".git/l7r-events/468-z.jsonl"))
        .unwrap();
    f.set_modified(old).unwrap();
    assert_eq!(now(root), 1);
}

#[test]
fn a_repair_s_tree_is_active_by_its_task_s_line_in_any_feature_s_file() {
    let dir = repo("lane-segment-active-repair");
    let root = dir.path();
    let registry = json!({"trees": [
        {"tree": format!("{}/b1", root.display()), "feature": "main", "tasks": ["r5"], "since": "x"},
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    assert_eq!(now(root), 0);
    events(root, "477-lane.jsonl", &line("r5", 5));
    assert_eq!(now(root), 1);
}

#[test]
fn only_the_end_of_a_long_file_is_read_its_first_cut_line_dropped() {
    let dir = repo("lane-segment-active-tail");
    let root = dir.path();
    super::pool(root, "HEAD");
    // the recent line first, then more than TAIL bytes of other lines: the read starts past it
    let pad = line("T9", 5);
    let mut text = line("T1", 5);
    while u64::try_from(text.len()).unwrap() <= TAIL + 10 {
        text.push_str(&pad);
    }
    events(root, "470-x.jsonl", &text);
    assert_eq!(now(root), 0);
    // the recent line last: read
    text.push_str(&line("T1", 5));
    events(root, "470-x.jsonl", &text);
    assert_eq!(now(root), 1);
}

// 477 T745: a make run's line names its tree (`clone`) - a repair's and a session's in-process builder's runs among them, whose
// tool lines carry no task of the tree's - so a recent line naming the tree counts it, whatever its task.
#[test]
fn a_held_tree_is_active_by_a_recent_line_naming_it_as_its_clone() {
    let dir = repo("lane-segment-active-clone");
    let root = dir.path();
    super::pool(root, "HEAD");
    let named = |tree: &str, secs: u64| {
        json!({"t": stamp(secs), "ev": "Phase", "make": "builder-checks", "clone": format!("{}/{tree}", root.display()),
               "task": "r9"})
        .to_string()
            + "\n"
    };
    // a free tree's and a stale line count for nothing
    events(
        root,
        "_unassigned.jsonl",
        &(named("b3", 5) + &named("b1", LIVE_S + 60)),
    );
    assert_eq!(now(root), 0);
    // b1 named 5 s ago, in a file of no feature of its own
    events(root, "_unassigned.jsonl", &named("b1", 5));
    assert_eq!(now(root), 1);
}

// 492 T02: a session's in-process builder between its make runs - its tool line filed under the session's own feature and task, its
// process the session's - counts its tree by the `tree` its brief named, which the event log's writer puts on each of its lines.
#[test]
fn a_held_tree_is_active_by_a_recent_line_carrying_it_as_its_builder_s_tree() {
    let dir = repo("lane-segment-active-tree");
    let root = dir.path();
    super::pool(root, "HEAD");
    let carried = |tree: &str, secs: u64| {
        json!({"t": stamp(secs), "ev": "PreToolUse", "tool": "Read", "task": "T99", "by": "a1",
               "tree": format!("{}/{tree}", root.display())})
        .to_string()
            + "\n"
    };
    // the session's own feature's file: a free tree's, a stale line and another tree's name count for nothing
    events(
        root,
        "477-lane.jsonl",
        &(carried("b3", 5) + &carried("b1", LIVE_S + 60) + &carried("b1x", 5)),
    );
    assert_eq!(now(root), 0);
    // b2's builder read a file 5 s ago, its line under the session's T99
    events(root, "477-lane.jsonl", &carried("b2", 5));
    assert_eq!(now(root), 1);
}

// 477 T745: a live process whose working directory lies in a held tree counts it - a headless builder's own `claude -p`, a long
// compile writing no line; a process's in a free tree or none, and an entry not a pid's, count for nothing.
#[test]
fn a_held_tree_is_active_where_a_live_process_works_in_it() {
    let dir = repo("lane-segment-active-cwd");
    let root = dir.path();
    super::pool(root, "HEAD");
    let cwd = |pid: &str, to: &Path| {
        std::fs::create_dir_all(root.join("proc").join(pid)).unwrap();
        std::os::unix::fs::symlink(to, root.join("proc").join(pid).join("cwd")).unwrap();
    };
    cwd("10", &root.join("b3"));
    cwd("self", &root.join("b1"));
    std::fs::create_dir_all(root.join("proc/11")).unwrap();
    assert_eq!(now(root), 0);
    // b2's process works in a directory under it; b20 is not b2
    cwd("12", &root.join("b2/rust/gate"));
    cwd("13", &root.join("b20"));
    assert_eq!(now(root), 1);
}

// 497 T21: on 2026-12-19 at 22:08Z the line read `7 / 6` with six builders alive: b7's builder had ended and its tree still wrote
// recent lines. The line counts as the runner does - a tree whose restart is under review is its task's place, one held idle (its
// review's STOP) none.
#[test]
fn a_tree_under_restart_review_is_counted_and_one_held_idle_is_not() {
    let dir = repo("lane-segment-active-restart");
    let root = dir.path();
    let registry = json!({"trees": [
        {"tree": format!("{}/b1", root.display()), "feature": "470", "tasks": ["T1"], "since": "2026-12-19T17:00:00Z"},
        {"tree": format!("{}/b7", root.display()), "feature": "497", "tasks": ["T07"], "since": "2026-12-19T17:57:00Z"},
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    events(root, "470-x.jsonl", &line("T1", 5));
    events(root, "497-y.jsonl", &line("T07", 5));
    let b7 = format!("{}/b7", root.display());
    let mut lane = vec![
        json!({"utc": "2026-12-19T21:11:27Z", "event": "move", "move": "run-dispatch", "task": "497 T07", "agent_log": "/l/a.log", "builder": b7}),
        json!({"utc": "2026-12-19T22:08:07Z", "event": "move", "move": "restart-review", "task": "497 T07", "of": "/l/a.log"}),
        json!({"utc": "2026-12-19T22:08:07Z", "event": "move", "move": "run-ended", "task": "497 T07", "agent_log": "/l/a.log"}),
    ];
    let write = |lane: &[serde_json::Value]| {
        let text: String = lane.iter().map(|l| l.to_string() + "\n").collect();
        put(root, ".git/l7r-lane/lane.jsonl", &text);
    };
    write(&lane);
    // its review open: b7 is a builder's place
    assert_eq!(now(root), 2);
    // its review's STOP: held idle, no builder active, as the runner fills the place
    lane.push(json!({"utc": "2026-12-19T22:10:00Z", "event": "move", "move": "restart-verdict", "verdict": "STOP", "of": "/l/a.log"}));
    write(&lane);
    assert_eq!(now(root), 1);
}
