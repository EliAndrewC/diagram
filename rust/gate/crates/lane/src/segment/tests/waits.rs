// 494 T52: while a hand-in built on an ejected change holds promotion for that change's repair, the status line and `make lane` name
// the repair and where it stands. From 02:08Z to 03:02Z 2026-12-19 nothing was promoted and both said a bare `19 queued`.

use std::path::Path;

use serde_json::json;

use super::{hand_in, lines, segment};
use l7r_gate_core::ci::fixtures::{git, put, repo};

const CHANGE: &str = "cd9d5727f486198c3b6c70fb60aacc3d06a271b0";
const ON: &str = "e01cbedf49b24e2e94a6a67d40b582e4fd27c0bb";

// Two hand-ins on `staging` past `develop`, and the tier's `waits` line of the first, waiting on `repair`, then `more` lines.
fn waiting(root: &Path, repair: &str, more: &[serde_json::Value]) {
    let d = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", "refs/heads/develop", &d]);
    super::queued::staged(root);
    hand_in(root, "494 T1");
    hand_in(root, "494 T2");
    git(root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let mut all = vec![
        json!({"utc": "2026-12-19T02:07:06Z", "event": "waits", "tier": "check", "change": CHANGE, "on": ON, "revert": "rev", "repair": repair, "cut": d}),
    ];
    all.extend_from_slice(more);
    lines(root, &all);
}

fn lane(root: &Path) -> String {
    let said = crate::lane::tests::ask(&["status"], root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    said.stdout
}

#[test]
fn a_wait_names_its_repair_and_builder_on_the_status_line_and_in_make_lane() {
    let dir = repo("lane-segment-waits");
    let root = dir.path();
    waiting(root, "r634", &[]);
    let said = segment(root);
    let want = "promotion: 2 queued (stuck - ejected change: r634 queued) · ";
    assert!(said.starts_with(want), "{said}");
    let said = lane(root);
    let want = "; it waits for repair r634 (r634 queued)\n";
    assert!(said.contains(want), "{said}");
    // its builder at work in the tree its brief names
    let tree = root.join("b8").to_string_lossy().into_owned();
    let registry =
        json!({"trees": [{"tree": tree, "feature": "489", "tasks": ["T99"], "since": "x"}]});
    put(root, ".git/builder-pool.json", &registry.to_string());
    let brief = json!({"utc": "2026-12-19T01:56:45Z", "event": "brief", "tree": tree, "detail": "489 T99", "repair": "r634"});
    // beside the hand-ins' own lines
    let log = root.join(".git/builder-pool.log");
    let done = std::fs::read_to_string(&log).unwrap();
    put(root, ".git/builder-pool.log", &format!("{done}{brief}\n"));
    let said = segment(root);
    let want = "promotion: 2 queued (stuck - ejected change: r634 running) · ";
    assert!(said.starts_with(want), "{said}");
    let said = lane(root);
    let want = format!("lane: promotion waits: hand-in cd9d5727f4 was built on e01cbedf49, ejected since; it waits for repair r634 (r634 running, its builder's tree {tree})\n");
    assert!(said.contains(&want), "{said}");
}

#[test]
fn a_wait_on_a_change_the_arbiter_holds_names_the_arbiter() {
    let dir = repo("lane-segment-waits-arbiter");
    let root = dir.path();
    waiting(root, "", &[]);
    let said = segment(root);
    let want = "promotion: 2 queued (stuck - ejected change: arbiter asked) · ";
    assert!(said.starts_with(want), "{said}");
    let said = lane(root);
    let want = "; it waits for the round arbiter's ruling on it\n";
    assert!(said.contains(want), "{said}");
}

// 497 T61: a red change whose revert could not be made waits for its own repair, and was built on nothing ejected.
#[test]
fn a_red_change_that_could_not_be_reverted_is_said_to_wait_for_its_own_repair() {
    let dir = repo("lane-segment-waits-on-top");
    let root = dir.path();
    let own = json!({"event": "waits", "tier": "check", "change": CHANGE, "on": CHANGE, "revert": "", "repair": "r660",
        "cut": git(root, &["rev-parse", "HEAD"])});
    waiting(root, "r634", &[own]);
    let said = lane(root);
    let want = "lane: promotion waits: hand-in cd9d5727f4 is red and could not be reverted; it waits for repair r660 (r660 queued)\n";
    assert!(said.contains(want), "{said}");
}

#[test]
fn a_wait_that_ended_is_named_no_more() {
    let dir = repo("lane-segment-waits-ended");
    let root = dir.path();
    // the snapshot that took the dependent ended the wait; what is queued since waits for nothing
    let took = [
        json!({"event": "snapshot", "tier": "check", "id": "check-9", "snapshot": "develop", "changes": [CHANGE]}),
        json!({"event": "moved", "tier": "check", "id": "check-9"}),
    ];
    waiting(root, "r634", &took);
    let said = segment(root);
    assert!(said.starts_with("promotion: 2 queued · "), "{said}");
    assert!(!lane(root).contains("promotion waits"));
    // nothing queued: nothing held
    waiting(root, "r634", &[]);
    git(
        root,
        &["update-ref", "refs/heads/develop", "refs/heads/staging"],
    );
    let said = segment(root);
    assert!(said.starts_with("promotion queue empty · "), "{said}");
    assert!(!lane(root).contains("promotion waits"));
}

// Moved from `segment/tests.rs`, at its 1,000 lines (494 T52).
#[test]
fn a_directory_in_no_repository_prints_nothing() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-segment-nowhere");
    assert_eq!(segment(dir.path()), "");
}
