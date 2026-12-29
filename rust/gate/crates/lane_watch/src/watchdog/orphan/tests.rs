// A held tree with no live builder: said past the limit, once a hold, and only where no process stands in the tree and no running
// agent's brief names it.

use std::path::{Path, PathBuf};

use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::Tree;
use serde_json::{json, Value};

use super::{by_hand, named, on_hold, orphaned, said, standing, unread};

fn held(tree: &str, since: &str) -> Tree {
    Tree {
        tree: PathBuf::from(tree),
        feature: "477".to_owned(),
        tasks: vec!["T440".to_owned()],
        since: since.to_owned(),
    }
}

// `b4`, held since 13:57Z with its builder gone, is said at 14:40Z, past the ten minutes. It is not said at 14:00Z, nor while its
// builder lives, nor again once said; and a free tree or a hold whose time does not parse is never said.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_hold_past_the_ceiling_with_no_live_builder_is_said_once() {
    let at = |s: &str| l7r_os::iso::parse(s).unwrap();
    let b4 = held("/w/b4", "2026-12-13T13:57:00Z");
    let free = Tree {
        tasks: Vec::new(),
        ..held("/w/b5", "2026-12-13T10:00:00Z")
    };
    let torn = held("/w/b6", "yesterday");
    let trees = [b4.clone(), free, torn];
    let dead = |_: &Path| false;
    let late = at("2026-12-13T14:40:00Z");
    assert_eq!(orphaned(&trees, late, 600.0, &dead, &[]), [b4.clone()]);
    assert!(orphaned(&trees, at("2026-12-13T14:00:00Z"), 600.0, &dead, &[]).is_empty());
    let b4_lives = |p: &Path| p == Path::new("/w/b4");
    assert!(orphaned(&trees, late, 600.0, &b4_lives, &[]).is_empty());
    let told = [("/w/b4".to_owned(), "2026-12-13T13:57:00Z".to_owned())];
    assert!(orphaned(&trees, late, 600.0, &dead, &told).is_empty());
    // a new hold of the same tree is a new hold
    let again = [("/w/b4".to_owned(), "2026-12-13T09:00:00Z".to_owned())];
    assert_eq!(orphaned(&trees, late, 600.0, &dead, &again), [b4]);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_process_whose_cwd_is_in_the_tree_is_a_live_builder() {
    let t = TempDir::new("lane-watchdog-orphan-proc");
    let proc = t.path().join("proc");
    let tree = t.path().join("b1");
    std::fs::create_dir_all(tree.join("rust")).unwrap();
    std::fs::create_dir_all(proc.join("self")).unwrap();
    std::fs::create_dir_all(proc.join("12")).unwrap();
    assert!(standing(&proc, &tree).is_empty());
    std::os::unix::fs::symlink(t.path(), proc.join("12/cwd")).unwrap();
    assert!(standing(&proc, &tree).is_empty());
    std::fs::create_dir_all(proc.join("13")).unwrap();
    std::os::unix::fs::symlink(tree.join("rust"), proc.join("13/cwd")).unwrap();
    assert!(!standing(&proc, &tree).is_empty());
    // b10 is not b1
    assert!(standing(&proc, &t.path().join("b")).is_empty());
    assert!(standing(&t.path().join("none"), &tree).is_empty());
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_running_brief_naming_the_tree_is_a_live_builder() {
    let b1 = Path::new("/diagram/.worktrees/b1");
    let brief = |s: &str| vec![s.to_owned()];
    assert!(named(
        &brief("BUILDER-BRIEF 477 T5 KIND=fix TREE=/diagram/.worktrees/b1\nBlocks: none"),
        b1
    ));
    assert!(named(&brief("in /diagram/.worktrees/b1"), b1));
    assert!(named(&brief("cd /diagram/.worktrees/b1 && make"), b1));
    assert!(!named(&brief("TREE=/diagram/.worktrees/b10"), b1));
    assert!(!named(&brief("TREE=/diagram/.worktrees/b1-x"), b1));
    assert!(!named(&brief("TREE=/diagram/.worktrees/b2"), b1));
    assert!(!named(&[], b1));
}

#[test]
fn the_holds_said_are_read_from_the_wake_lines() {
    let lines = [
        json!({"event": "start"}),
        json!({"event": "wake", "found": [
            {"kind": "pick", "evidence": {"picks": ["477 T5"]}},
            {"kind": "orphan", "evidence": {"trees": [{"tree": "/w/b4", "since": "s1"}, {"tree": 3}]}},
        ]}),
        json!({"event": "stop", "found": [{"kind": "orphan", "evidence": {"trees": [{"tree": "/w/b9", "since": "s9"}]}}]}),
    ];
    assert_eq!(said(&lines, 0.0), [("/w/b4".to_owned(), "s1".to_owned())]);
    // once, then hourly: a wake older than `after` no longer counts as having said its hold
    let old = [
        json!({"event": "wake", "t": 100.0, "found": [{"kind": "orphan", "evidence": {"trees": [{"tree": "/w/b4", "since": "s1"}]}}]}),
    ];
    assert_eq!(said(&old, 100.0).len(), 1);
    assert!(said(&old, 100.5).is_empty());
}

// The STATE line of a hold's report is read where the report was written since the hold. An earlier run's report, one with no
// STATE line, or no report gives none.
#[test]
fn a_hold_s_report_state_line_is_read_where_written_since_the_hold() {
    let t = TempDir::new("orphan-state");
    let common = t.path();
    std::fs::create_dir_all(common.join("l7r-reports")).unwrap();
    std::fs::write(
        common.join("l7r-reports/501-T01.md"),
        "# 501 T01\n\n  STATE: 501 T01; NOT met: conflict: specs/501/plan-review.json\nmore\n",
    )
    .unwrap();
    let hold = |feature: &str, since: &str| Tree {
        tree: PathBuf::from("/w/b4"),
        feature: feature.to_owned(),
        tasks: vec!["T09".to_owned(), "T01".to_owned()],
        since: since.to_owned(),
    };
    let state = |t: &Tree| super::state(common, t);
    assert_eq!(
        state(&hold(
            "501-lane-builder-followups-8",
            "2026-12-21T15:31:09Z"
        ))
        .as_deref(),
        Some("STATE: 501 T01; NOT met: conflict: specs/501/plan-review.json")
    );
    assert_eq!(state(&hold("501", "2999-01-01T00:00:00Z")), None);
    assert_eq!(state(&hold("501", "not a time")), None);
    assert_eq!(state(&hold("502", "2026-12-21T15:31:09Z")), None);
    std::fs::write(common.join("l7r-reports/501-T01.md"), "no state\n").unwrap();
    assert_eq!(state(&hold("501", "2026-12-21T15:31:09Z")), None);
}

// A tree waits under `make pool-hold` where each of its tasks is held, by a feature's number or its directory's name; one briefed for
// a repair only where that repair is held.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_tree_waits_where_all_it_is_held_for_is_on_hold() {
    let hold = |names: &[&str]| -> Vec<l7r_lane::pool_hold::Held> {
        let one = |n: &&str| l7r_lane::pool_hold::Held {
            name: (*n).to_owned(),
            reason: "until T39 lands".to_owned(),
            utc: "2026-12-13T14:00:00Z".to_owned(),
            until: None,
            on: Vec::new(),
            covers: None,
        };
        names.iter().map(one).collect()
    };
    let mut b9 = held("/w/b9", "2026-12-13T13:57:00Z");
    assert!(!on_hold(&[], &[], &[], &b9));
    assert!(on_hold(&hold(&["477 T440"]), &[], &[], &b9));
    let brief = json!({"utc": "2026-12-13T13:57:00Z", "event": "brief", "tree": "/w/b9", "detail": "477 T440", "repair": "r7"});
    let pool = [brief];
    assert!(!on_hold(&hold(&["477 T440"]), &[], &pool, &b9));
    assert!(on_hold(&hold(&["r7"]), &[], &pool, &b9));
    b9.feature = "477-lane".to_owned();
    b9.tasks.push("T441".to_owned());
    assert!(!on_hold(&hold(&["477 T440"]), &[], &[], &b9));
    assert!(on_hold(&hold(&["477 T440", "477 T441"]), &[], &[], &b9));
    // a tree held for a repair by its id, and a free tree
    b9.feature = "main".to_owned();
    b9.tasks = vec!["r7".to_owned()];
    assert!(on_hold(&hold(&["r7"]), &[], &[], &b9));
    b9.tasks.clear();
    assert!(!on_hold(&hold(&["r7"]), &[], &[], &b9));
}

// A tree waits too where each task not under `make pool-hold` is held off by a run-early hold that names what it waits for; a hold
// for the bound alone names nothing, and a tree briefed for a repair is never held off so.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_tree_held_off_until_what_it_names_waits_too() {
    let off = |name: &str, named: bool| l7r_queue::builder_queue::policy::early::Early {
        name: name.to_owned(),
        why: "held off until 477 T439 lands".to_owned(),
        named,
    };
    let mut b9 = held("/w/b9", "2026-12-13T13:57:00Z");
    assert!(on_hold(&[], &[off("477 T440", true)], &[], &b9));
    assert!(!on_hold(&[], &[off("477 T440", false)], &[], &b9));
    assert!(!on_hold(&[], &[off("477 T441", true)], &[], &b9));
    let brief = json!({"utc": "2026-12-13T13:57:00Z", "event": "brief", "tree": "/w/b9", "detail": "477 T440", "repair": "r7"});
    assert!(!on_hold(&[], &[off("477 T440", true)], &[brief], &b9));
    b9.tasks.push("T441".to_owned());
    assert!(!on_hold(&[], &[off("477 T440", true)], &[], &b9));
    assert!(on_hold(
        &[],
        &[off("477 T440", true), off("477 T441", true)],
        &[],
        &b9
    ));
}

// A builder that ended with a question for the session asked at its report's time, until a later brief of its tree answers it; a report
// with nothing owed, or none, asked nothing.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_question_for_the_session_stands_until_the_tree_is_briefed_again() {
    let t = TempDir::new("orphan-asked");
    let common = t.path();
    let file = common.join("l7r-reports/477-T440.md");
    std::fs::create_dir_all(common.join("l7r-reports")).unwrap();
    let b4 = held("/w/b4", "2026-12-13T13:57:00Z");
    assert_eq!(super::asked(common, &[], &b4), None);
    std::fs::write(
        &file,
        "STATE: stopped\nFOR THE SESSION: which of the two?\n",
    )
    .unwrap();
    let brief = |tree: &str, utc: &str| json!({"event": "brief", "tree": tree, "utc": utc});
    let pool = [
        brief("/w/b4", "2026-12-13T13:57:00Z"),
        brief("/w/b5", "2999-01-01T00:00:00Z"),
    ];
    assert!(super::asked(common, &pool, &b4).is_some());
    let again = [brief("/w/b4", "2999-01-01T00:00:00Z")];
    assert_eq!(super::asked(common, &again, &b4), None);
    std::fs::write(&file, "STATE: stopped\nFOR THE SESSION: nothing owed\n").unwrap();
    assert_eq!(super::asked(common, &pool, &b4), None);
}

// Catches a tree called abandoned in the minutes between its builder's end and the runner's reading of it (503 T101, 2026-12-25), and
// one left unsaid once the runner has had its time.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn an_end_the_runner_has_yet_to_read_is_told_by_its_builder_s_last_sign() {
    let secs = |s: &str| l7r_os::iso::parse(s).unwrap();
    let out = "/agents/run-477-T531.log";
    let mv = |utc: &str, name: &str| json!({"utc": utc, "event": "move", "move": name, "task": "477 T531", "agent_log": out, "builder": "/w/b1"});
    // sent just before the hold's `since`
    let sent = [mv("2026-12-14T18:36:57Z", "run-dispatch")];
    let held = Tree {
        tree: std::path::PathBuf::from("/w/b1"),
        feature: "477".to_owned(),
        tasks: vec!["T531".to_owned()],
        since: "2026-12-14T18:37:06Z".to_owned(),
    };
    let none = |_: &str| None;
    let asked = |lines: &[Value], at: &str, written: &dyn Fn(&str) -> Option<f64>| {
        unread(lines, &held, (secs(at), 600.0), written)
    };
    // just sent, its process perhaps not up yet
    assert!(asked(&sent, "2026-12-14T18:38:00Z", &none));
    // long at work, then its last words written, or ended by the runner
    let late = "2026-12-14T18:59:00Z";
    assert!(!asked(&sent, late, &none));
    let wrote = |p: &str| (p == out).then(|| secs("2026-12-14T18:58:30Z"));
    assert!(asked(&sent, late, &wrote));
    assert!(!asked(&sent, "2026-12-14T19:10:00Z", &wrote));
    let reaped = [sent[0].clone(), mv("2026-12-14T18:58:00Z", "reap")];
    assert!(asked(&reaped, late, &none));
    // its end read, or a tree the runner sent no builder into
    let ran = [sent[0].clone(), mv("2026-12-14T18:59:41Z", "run-ended")];
    assert!(!asked(&ran, "2026-12-14T19:00:00Z", &wrote));
    assert!(!asked(&[], late, &wrote));
}

// Catches a tree called abandoned seconds after its hand-briefed builder ended, or between a hand brief and its builder's start
// (525 T05 in b1, 2026-12-28, the times below), and one left unsaid once the session has had its time.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_hand_briefed_builder_s_tree_is_given_its_moment_after_a_brief_and_after_an_end() {
    let secs = |s: &str| l7r_os::iso::parse(s).unwrap();
    let held = held("/w/b1", "2026-12-28T00:02:29Z");
    let brief = |utc: &str, hand: bool| json!({"utc": utc, "event": "brief", "tree": "/w/b1", "hand": hand});
    let ended = json!({"utc": "2026-12-28T00:17:09Z", "event": "builder-ended", "tree": "/w/b1",
        "started": "2026-12-28T00:02:42.918Z"});
    let mut pool = vec![brief("2026-12-28T00:02:29Z", true), ended];
    let asked = |pool: &[Value], at: &str| by_hand(pool, &held, (secs(at), 600.0));
    assert!(asked(&pool, "2026-12-28T00:17:13Z"));
    assert!(!asked(&pool, "2026-12-28T00:27:10Z"));
    // briefed again, its builder not up yet
    pool.push(brief("2026-12-28T00:17:17Z", true));
    assert!(asked(&pool, "2026-12-28T00:17:18Z"));
    assert!(!asked(&pool, "2026-12-28T00:27:18Z"));
    // the run list's brief, no brief at all, and another tree's lines
    pool.push(brief("2026-12-28T00:17:19Z", false));
    assert!(!asked(&pool, "2026-12-28T00:17:20Z"));
    assert!(!asked(&[], "2026-12-28T00:17:13Z"));
    assert!(!by_hand(
        &pool[..2],
        &self::held("/w/b2", "2026-12-28T00:02:29Z"),
        (secs("2026-12-28T00:17:13Z"), 600.0)
    ));
}
