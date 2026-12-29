// The priority's names looked up in a repository: one moved, closed, in a tree, on a ref or nowhere, and what each look changes.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_tree::told::{repo, Told};
use karo_lane::pool_hold::{named, run};
use karo_text::names::STAGING;
use serde_json::json;

use super::{fate, swept, Fate, EVERY_S, FILE, GONE};

const UTC: &str = "2026-12-26T00:00:00Z";
const HOME: &str = "specs/open/standalone-tasks";

fn own(id: &str) -> String {
    format!("---\nid: {id}\ntitle: own\ntype: Lane\n---\n")
}

// A repository whose `staging` holds 9001's T01 open and T02 ticked, S1 open and S2 closed, and the map's move of 9001 T03 to S1.
fn world(tag: &str) -> (Told, PathBuf) {
    let dir = repo(tag);
    let root = dir.path();
    karo_gate_core::ci::fixtures::tasks(root, "specs/open/features/9001-x", &["T01 a"]);
    karo_gate_core::ci::fixtures::tasks_done(root, "specs/open/features/9001-x", &["T02 b"]);
    put(root, "specs/open/features/9001-x/spec.md", "# X\n");
    put(root, &format!("{HOME}/S1.md"), &own("S1"));
    put(root, "specs/closed/standalone-tasks/S2.md", &own("S2"));
    put(root, "specs/task-map.tsv", "9001 T03\tS1\t2026-12-25\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the tasks"]);
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &tip]);
    let common = root.join(".git");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    (dir, common)
}

// A commit with `path` holding `text`, on the ref `to` alone: neither the tree nor `staging` holds it after.
fn on_ref(root: &Path, to: &str, path: &str, text: &str) {
    let was = git(root, &["rev-parse", "HEAD"]);
    put(root, path, text);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "on a ref"]);
    let tip = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", to, &tip]);
    git(root, &["reset", "-q", "--hard", &was]);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_name_is_open_moved_closed_or_nowhere_and_a_tree_or_a_ref_that_holds_its_box_keeps_it() {
    let (dir, common) = world("priority-fate");
    let root = dir.path();
    let of = |name: &str| fate(&common, name);
    assert_eq!(of("9001 T01"), Fate::Stands);
    assert_eq!(of("standalone S1"), Fate::Stands);
    assert_eq!(of("9001 T03"), Fate::Moved("standalone S1".to_owned()));
    assert_eq!(of("9001 T02"), Fate::Closed);
    assert_eq!(of("standalone S2"), Fate::Closed);
    // no ref but the branches yet, and a feature there is none of
    for gone in ["9001 T04", "standalone S3", "9009 T01"] {
        assert_eq!(of(gone), Fate::Nowhere, "{gone}");
    }
    on_ref(
        root,
        "refs/heads/task/9001-T01",
        "specs/open/features/9001-x/tasks.md",
        "# Tasks\n\n- [ ] T04 filed by a builder\n",
    );
    on_ref(
        root,
        "refs/karo/hand-in/x",
        "specs/open/features/9001-x/tasks/F9001.T05.md",
        &own("F9001.T05"),
    );
    on_ref(
        root,
        "refs/karo/keep/y",
        &format!("{HOME}/S3.md"),
        &own("S3"),
    );
    for kept in ["9001 T04", "9001 T05", "standalone S3"] {
        assert_eq!(of(kept), Fate::Stands, "{kept}");
    }
    assert_eq!(of("standalone S4"), Fate::Nowhere);
    // filed in a tree and not yet committed
    put(root, &format!("{HOME}/S4.md"), &own("S4"));
    assert_eq!(of("standalone S4"), Fate::Stands);
}

// Nothing is known where git answers nothing.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_repository_that_cannot_be_read_takes_no_name_for_gone() {
    let nowhere = karo_os::tempdir::TempDir::new("priority-unread");
    assert_eq!(fate(&nowhere.path().join(".git"), "9001 T01"), Fate::Stands);
    assert!(super::on_refs(nowhere.path(), "9001", "T01"));
}

// A look turns a moved name and takes off a closed one at once, and one found nowhere at the second look; between two looks nothing is
// asked. The mark of a lost task stays until a wake has told of it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_look_keeps_the_list_true_and_a_lost_mark_is_told_before_it_goes() {
    let (_dir, common) = world("priority-swept");
    let sweep = |log: &[serde_json::Value], now: f64| swept(&common, log, now, UTC);
    // no list, nothing to ask
    assert_eq!(sweep(&[], 0.0).0, Vec::<String>::new());
    let names = [
        "r9",
        "9001 T03",
        "standalone S2",
        "standalone S3",
        "9001 T01",
    ]
    .map(str::to_owned);
    run::write_priority(&common, &names, UTC).unwrap();
    for (name, words) in [
        ("9001 T03", "first"),
        ("9001 T02", "b"),
        ("standalone S4", "do it"),
    ] {
        named::set(&common, name, words, UTC).unwrap();
    }
    // a hold gives the ranking a reason to leave a name out, and the name is looked up all the same
    karo_lane::pool_hold::set(&common, &["standalone S3".to_owned()], "later", UTC).unwrap();
    let marks = || -> Vec<String> { named::read(&common).into_iter().map(|m| m.name).collect() };
    let list = || run::standing_priority(&common);
    assert_eq!(sweep(&[], EVERY_S - 1.0).0, Vec::<String>::new());
    assert_eq!(list(), names);
    let (told, lost) = sweep(&[], EVERY_S);
    assert_eq!(
        told,
        [
            "lane: 9001 T03 is standalone S1 now, and is a priority under that name",
            "lane: standalone S2 is off the priority's list: its box is closed",
        ]
    );
    assert_eq!(lost, []);
    assert_eq!(list(), ["r9", "standalone S1", "standalone S3", "9001 T01"]);
    // the mark follows the move; a ticked task's stays while its work is on the way
    assert_eq!(marks(), ["standalone S1", "9001 T02", "standalone S4"]);
    let (told, lost) = sweep(&[], EVERY_S * 2.0);
    assert_eq!(
        told,
        ["lane: standalone S3 is off the priority's list: its box is on no branch and in no tree"]
    );
    assert_eq!(list(), ["r9", "standalone S1", "9001 T01"]);
    let [f] = &lost[..] else { panic!("{lost:?}") };
    assert_eq!(f.kind, GONE);
    assert!(
        f.line
            .contains("standalone S4, a priority of the GM's (\"do it\")"),
        "{}",
        f.line
    );
    // said again at each check until a wake holds it, and the mark with it
    assert_eq!(sweep(&[], EVERY_S * 2.0 + 60.0).1.len(), 1);
    assert!(marks().contains(&"standalone S4".to_owned()));
    let wake =
        json!({"event": "wake", "found": [{"kind": GONE, "line": f.line, "evidence": f.evidence}]});
    assert_eq!(sweep(&[wake], EVERY_S * 2.0 + 120.0).1.len(), 0);
    assert_eq!(marks(), ["standalone S1", "9001 T02"]);
}

// A list that cannot be written is left as it is, and nothing is told of it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_list_that_cannot_be_written_is_told_as_unchanged() {
    let (_dir, common) = world("priority-unwritten");
    run::write_priority(&common, &["9001 T03".to_owned()], UTC).unwrap();
    let scratch = format!("{}.{}.tmp", run::PRIORITY_FILE, std::process::id());
    std::fs::create_dir(common.join(scratch)).unwrap();
    assert_eq!(swept(&common, &[], 0.0, UTC).0, Vec::<String>::new());
    assert_eq!(run::standing_priority(&common), ["9001 T03"]);
    // a look's own file that does not parse is read as none made
    std::fs::write(karo_text::names::lane_dir(&common).join(FILE), "{").unwrap();
    assert_eq!(swept(&common, &[], 0.0, UTC).0, Vec::<String>::new());
}
