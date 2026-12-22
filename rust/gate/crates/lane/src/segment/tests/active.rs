// 477 T417, 501 T68: the builders active are the held builders' trees a live builder works in - a `claude` process in the tree, or an
// event-log line carrying it within `LIVE_S`; a line of its task alone, a stale line, a file not written lately and any other process
// there count for none, and the tree is named as empty.

use std::path::Path;
use std::time::{Duration, SystemTime};

use l7r_gate_core::ci::fixtures::{put, repo};
use l7r_queue::handout::idle::at_work::LIVE_S;
use serde_json::json;

use super::super::active::{count, Active};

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

// A tool call's line `secs` ago of the in-process builder of the tree `name` under `root`, filed under its session's own task.
fn line(root: &Path, name: &str, secs: u64) -> String {
    let tree = format!("{}/{name}", root.display());
    json!({"t": stamp(secs), "ev": "PreToolUse", "tool": "Read", "task": "T99", "by": "a1", "tree": tree}).to_string() + "\n"
}

// A process `pid` of the fake `/proc` running `program`, its working directory `to`.
fn process(root: &Path, pid: &str, program: &str, to: &Path) {
    let p = root.join("proc").join(pid);
    std::fs::create_dir_all(&p).unwrap();
    std::fs::write(p.join("cmdline"), format!("{program}\0-p\0")).unwrap();
    std::os::unix::fs::symlink(to, p.join("cwd")).unwrap();
}

// The event log's file `name` under the repository's git directory, holding `text`.
fn events(root: &Path, name: &str, text: &str) {
    put(root, &format!(".git/l7r-events/{name}"), text);
}

// The builders active now, none of them the lane's own, by the processes of the fake `/proc` (absent until a test makes one).
fn read(root: &Path) -> Active {
    let logs = l7r_lane::lane_wake::Reading::new(root.join(".git"));
    let a = count(
        &logs,
        &root.join("proc"),
        SystemTime::now(),
        &std::collections::BTreeSet::new(),
    );
    assert_eq!(a.outside, [0; 3]);
    a
}

fn now(root: &Path) -> usize {
    read(root).counted
}

// 492 T02: a session's in-process builder's process is the session's own, so its lines carry its tree.
#[test]
fn a_held_tree_is_active_by_a_recent_line_carrying_it() {
    let dir = repo("lane-segment-active-tree");
    let root = dir.path();
    // no tree held: none, whatever the log holds
    events(root, "477-lane.jsonl", &line(root, "b1", 5));
    assert_eq!(read(root), Active::default());
    super::pool(root, "HEAD");
    assert_eq!(now(root), 1);
    // a free tree's, a stale line and another tree's name count for nothing
    let text = line(root, "b3", 5) + &line(root, "b1", LIVE_S + 60) + &line(root, "b1x", 5);
    events(root, "477-lane.jsonl", &text);
    assert_eq!(now(root), 0);
    // nor does a recent line of its task, or one naming the tree as its `clone` (501 T68: a stopped builder's own last lines)
    let own = json!({"t": stamp(5), "ev": "Phase", "clone": format!("{}/b1", root.display()), "task": "T1"});
    events(root, "470-x.jsonl", &format!("{own}\n"));
    assert_eq!(now(root), 0);
    // a file last written before the window is not opened, its lines whatever they say
    events(root, "477-lane.jsonl", &line(root, "b2", 5));
    assert_eq!(now(root), 1);
    let file = root.join(".git/l7r-events/477-lane.jsonl");
    let f = std::fs::File::options().write(true).open(file).unwrap();
    f.set_modified(SystemTime::now() - Duration::from_secs(LIVE_S * 2))
        .unwrap();
    assert_eq!(now(root), 0);
}

// 501 T68: on 2026-12-22 the line said 6 builders with 3 at work, a stopped builder's tree counted for any process left in it.
#[test]
fn a_held_tree_is_active_where_a_live_claude_works_in_it() {
    let dir = repo("lane-segment-active-cwd");
    let root = dir.path();
    super::pool(root, "HEAD");
    process(root, "10", "claude", &root.join("b3"));
    process(root, "11", "rustc", &root.join("b1"));
    assert_eq!(now(root), 0);
    // b2's works in a directory under it; b20 is not b2
    process(root, "12", "claude", &root.join("b2/rust/gate"));
    process(root, "13", "claude", &root.join("b20"));
    assert_eq!(now(root), 1);
}

// 501 T68: the held trees with no builder are named, but one whose builder is being started.
#[test]
fn a_held_tree_with_no_builder_is_named_once_its_brief_is_past_the_grace() {
    let dir = repo("lane-segment-active-empty");
    let root = dir.path();
    let tree = |name: &str| format!("{}/{name}", root.display());
    let held = |name: &str, task: &str, secs: u64| json!({"tree": tree(name), "feature": "491", "tasks": [task], "since": stamp(secs)});
    let registry = json!({"trees": [
        held("b1", "T35", 9000), held("b2", "T36", 9000), held("b3", "T44", 9000), held("b4", "T58", 10), held("b5", "T59", 9000),
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    process(root, "12", "claude", &root.join("b2"));
    let brief = |name: &str, secs: u64| json!({"utc": stamp(secs), "event": "brief", "tree": tree(name), "hand": true});
    let gone = root.join("gone.jsonl");
    let end = json!({"utc": stamp(20), "event": "builder-ended", "tree": tree("b5"), "started": stamp(90), "transcript": gone});
    let log = [
        brief("b1", 8000),
        brief("b3", 8000),
        brief("b3", 30),
        brief("b5", 100),
        end,
    ];
    let text: String = log.iter().map(|l| format!("{l}\n")).collect();
    put(root, ".git/builder-pool.log", &text);
    let a = read(root);
    // b3 was briefed again 30 s ago, b4 taken 10 s ago; b5's builder ended though its brief is recent
    assert_eq!(
        (a.counted, a.empty),
        (1, vec!["b1".to_owned(), "b5".to_owned()])
    );
}

// 497 T21: on 2026-12-19 at 22:08Z the line read `7 / 6` with six builders alive: b7's builder had ended and its tree still wrote
// recent lines. 501 T68: a tree whose restart is under review has no builder in it either, so both that and one its review stopped are
// named, not counted.
#[test]
fn a_tree_under_restart_review_or_held_idle_is_named_not_counted() {
    let dir = repo("lane-segment-active-restart");
    let root = dir.path();
    let registry = json!({"trees": [
        {"tree": format!("{}/b1", root.display()), "feature": "470", "tasks": ["T1"], "since": "2026-12-19T17:00:00Z"},
        {"tree": format!("{}/b7", root.display()), "feature": "497", "tasks": ["T07"], "since": "2026-12-19T17:57:00Z"},
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    events(root, "470-x.jsonl", &line(root, "b1", 5));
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
    let b7_empty = || {
        let a = read(root);
        assert_eq!((a.counted, a.empty), (1, vec!["b7".to_owned()]));
    };
    b7_empty();
    lane.push(json!({"utc": "2026-12-19T22:10:00Z", "event": "move", "move": "restart-verdict", "verdict": "STOP", "of": "/l/a.log"}));
    write(&lane);
    b7_empty();
}
