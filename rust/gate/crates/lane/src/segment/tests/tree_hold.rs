// 470 T156: a hold of the lane's tree with no batch formed reads `rebuilding tools since H:MM`. At ~01:30Z 2026-12-06 `make lane`
// said "the lane's tree is held by the lane's runner (pid 10431), forming a batch" and "the runner (pid 10431) is the build of
// 12e3c302f2; develop is at 4c7b99f06a ... the runner starts again on that build before its next batch", while the segment read a
// bare `validation: 5 waiting`: the runner brings the lane's tree and builds its tools under that hold before it writes its
// `rebuild` line, so 470 T134's reading of the log named nothing.

use std::path::Path;

use serde_json::json;

use super::{lines, local, segment, AT};
use crate::segment::tree_hold;
use crate::tree_lock;
use l7r_gate_core::ci::fixtures::{git, repo};

// Five hand-ins on develop, none on main, the lane runner started on an older build and no batch formed.
fn five_waiting(root: &Path) {
    for k in 1..=5 {
        super::hand_in(root, &format!("470 T{k}"));
    }
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &tip]);
    git(root, &["update-ref", "refs/heads/staging", &tip]);
    lines(
        root,
        &[
            json!({"utc": "2026-12-06T01:08:52Z", "event": "landed", "batch": "lane-220", "landed": []}),
            json!({"utc": "2026-12-06T01:09:00Z", "event": "start", "pid": 10431, "why": "make lane-start", "built": "12e3c302f2"}),
        ],
    );
}

// The lock taken by `who`, its file's time set to `at` (the time its holder named itself).
fn hold(root: &Path, who: &str, at: &str) -> tree_lock::Held {
    let common = root.join(".git");
    let who = who.replace("PID", &std::process::id().to_string());
    let held = tree_lock::take(&common, &who).unwrap().unwrap();
    let said = std::process::Command::new("date")
        .args(["-d", at, "+%s"])
        .output()
        .unwrap();
    let secs: u64 = String::from_utf8_lossy(&said.stdout)
        .trim()
        .parse()
        .unwrap();
    let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs);
    std::fs::File::options()
        .write(true)
        .open(tree_lock::path(&common))
        .unwrap()
        .set_modified(when)
        .unwrap();
    held
}

#[test]
fn the_lane_runner_holding_its_tree_forming_a_batch_reads_rebuilding_tools_since_its_hold() {
    let dir = repo("lane-segment-tree-hold");
    let root = dir.path();
    five_waiting(root);
    assert_eq!(
        segment(root),
        "promotion queue empty · validation: 5 queued\n"
    );
    let held = hold(root, "the lane's runner (pid PID), forming a batch", AT);
    let want = format!(
        "promotion queue empty · validation: 5 queued (rebuilding tools since {})\n",
        local(AT)
    );
    assert_eq!(segment(root), want);
    // let go: the queue's words alone again
    drop(held);
    assert_eq!(
        segment(root),
        "promotion queue empty · validation: 5 queued\n"
    );
}

#[test]
fn any_other_hold_of_the_lane_tree_with_no_batch_formed_reads_the_same_and_a_rebuild_line_keeps_its_own_start(
) {
    let dir = repo("lane-segment-tree-hold-any");
    let root = dir.path();
    five_waiting(root);
    let since = local(AT);
    for who in [
        "the correctness tier's runner (pid PID), comparing its build with the lane's tree's tool",
        "the correctness tier's start (pid PID), building the lane's tree's tool",
        "the lane's start (pid PID), resetting and building the lane's tree",
    ] {
        let held = hold(root, who, AT);
        assert_eq!(
            segment(root),
            format!(
                "promotion queue empty · validation: 5 queued (rebuilding tools since {since})\n"
            ),
            "{who}"
        );
        drop(held);
    }
    // the runner's own `rebuild` line under the hold: said once, from that line
    let text = std::fs::read_to_string(root.join(".git/l7r-lane/lane.jsonl")).unwrap();
    let rebuild = json!({"utc": "2026-12-06T01:33:00Z", "event": "rebuild", "pid": 10431});
    l7r_gate_core::ci::fixtures::put(
        root,
        ".git/l7r-lane/lane.jsonl",
        &format!("{text}{rebuild}\n"),
    );
    let _held = hold(root, "the lane's runner (pid PID), forming a batch", AT);
    assert_eq!(
        segment(root),
        format!(
            "promotion queue empty · validation: 5 queued (rebuilding tools since {})\n",
            local("2026-12-06T01:33:00Z")
        )
    );
}

#[test]
fn an_open_batch_reads_its_own_state_under_the_hold() {
    let dir = repo("lane-segment-tree-hold-open");
    let root = dir.path();
    five_waiting(root);
    let text = std::fs::read_to_string(root.join(".git/l7r-lane/lane.jsonl")).unwrap();
    let batch = json!({"utc": AT, "event": "batch", "batch": "lane-221", "changes": ["x"]});
    l7r_gate_core::ci::fixtures::put(
        root,
        ".git/l7r-lane/lane.jsonl",
        &format!("{text}{batch}\n"),
    );
    let _held = hold(
        root,
        "the lane's batch lane-221, resumed (runner pid PID)",
        AT,
    );
    assert_eq!(
        segment(root),
        format!(
            "promotion queue empty · 1 validating since {} (gate), 5 queued\n",
            local(AT)
        )
    );
}

#[test]
fn a_hold_is_a_standing_name_whose_pid_lives_and_the_release_clears_it() {
    let dir = repo("lane-segment-tree-hold-name");
    let common = dir.path().join(".git");
    let proc = dir.path().join("proc");
    std::fs::create_dir_all(proc.join("10431")).unwrap();
    // a poll past any hold taken in this test: its holds read as standing
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
    // a file no one ever took, or no directory at all, reads no hold
    assert_eq!(tree_hold::since(&common, &proc, later), None);
    assert_eq!(
        tree_hold::since(&dir.path().join("nowhere"), &proc, later),
        None
    );
    let held = tree_lock::take(&common, "the lane's runner (pid 10431), forming a batch")
        .unwrap()
        .unwrap();
    assert!(tree_hold::since(&common, &proc, later).is_some_and(|t| t.starts_with('@')));
    // its pid gone (a holder killed before its drop), or a name with no pid: no hold
    std::fs::remove_dir(proc.join("10431")).unwrap();
    assert_eq!(tree_hold::since(&common, &proc, later), None);
    drop(held);
    let held = tree_lock::take(&common, "a hand landing").unwrap().unwrap();
    assert_eq!(tree_hold::since(&common, &proc, later), None);
    // let go: the name cleared, while the file stays
    drop(held);
    assert_eq!(tree_lock::holder(&common), "");
    assert!(tree_lock::path(&common).is_file());
}

// 470 T161: the runner takes the tree's lock on every poll, before it knows there is a batch to form, and lets go at once where there
// is none - a hold younger than a poll reads the queue's words alone, so an ordinary poll never reads as a rebuild.
#[test]
fn a_hold_younger_than_a_poll_reads_the_queue_words_alone() {
    let dir = repo("lane-segment-tree-hold-young");
    let root = dir.path();
    five_waiting(root);
    let who = format!(
        "the lane's runner (pid {}), forming a batch",
        std::process::id()
    );
    let _held = tree_lock::take(&root.join(".git"), &who).unwrap().unwrap();
    assert_eq!(
        segment(root),
        "promotion queue empty · validation: 5 queued\n"
    );
}

// 470 T161: the threshold itself - a hold reads as one from a whole poll (5 s) after its file's time, never before, nor at a `now`
// before that time (a clock set back).
#[test]
fn a_hold_stands_from_a_whole_poll_after_its_time() {
    let dir = repo("lane-segment-tree-hold-age");
    let common = dir.path().join(".git");
    let proc = dir.path().join("proc");
    std::fs::create_dir_all(proc.join("10431")).unwrap();
    let _held = tree_lock::take(&common, "the lane's runner (pid 10431), forming a batch")
        .unwrap()
        .unwrap();
    let at = std::fs::metadata(tree_lock::path(&common))
        .unwrap()
        .modified()
        .unwrap();
    let secs = std::time::Duration::from_secs;
    assert_eq!(tree_hold::since(&common, &proc, at), None);
    assert_eq!(tree_hold::since(&common, &proc, at + secs(4)), None);
    assert_eq!(tree_hold::since(&common, &proc, at - secs(60)), None);
    assert!(tree_hold::since(&common, &proc, at + secs(5)).is_some_and(|t| t.starts_with('@')));
}

// 489 T87 (the GM 2026-12-18: "I don't want to see the same information represented in two places"): the correctness tier's runner
// builds the lane's tree's tool under the tree's lock, so its one rebuild read in both stages; promotion's phrase says it, and
// validation's only where promotion's does not.
#[test]
fn the_tier_s_runner_s_rebuild_under_the_tree_s_lock_is_said_by_promotion_alone() {
    let dir = repo("lane-segment-tree-hold-once");
    let root = dir.path();
    five_waiting(root);
    let pid = std::process::id();
    let log = std::fs::read_to_string(root.join(".git/l7r-lane/lane.jsonl")).unwrap();
    let since = local(AT);
    let reads = |by: u32, more: &str| {
        let rebuild = json!({"utc": AT, "event": "rebuild", "tier": "check", "pid": by});
        l7r_gate_core::ci::fixtures::put(
            root,
            ".git/l7r-lane/lane.jsonl",
            &format!("{log}{rebuild}\n{more}"),
        );
        segment(root)
    };
    let _held = hold(
        root,
        "the correctness tier's runner (pid PID), comparing its build with the lane's tree's tool",
        AT,
    );
    assert_eq!(
        reads(pid, ""),
        format!("promotion queue empty (rebuilding tools since {since}) · validation: 5 queued\n")
    );
    // another process's hold is another rebuild
    assert_eq!(
        reads(pid + 1, ""),
        format!("promotion queue empty (rebuilding tools since {since}) · validation: 5 queued (rebuilding tools since {since})\n")
    );
    // a taking of main in conflict holds no promotion (494 T60): promotion's phrase says the rebuild, and no other
    let conflict = json!({"event": "take-main", "main": "abc", "conflict": ["a.rs"]});
    assert_eq!(
        reads(pid, &format!("{conflict}\n")),
        format!("promotion queue empty (rebuilding tools since {since}) · main change waiting on its conflict's repair · validation: 5 queued\n")
    );
}
