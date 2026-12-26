// `make task-move T= F= TO=`: one task moved, the rest of its feature and the feature itself as they were.

use super::{put, read, words};
use crate::held::repo;
use l7r_gate_core::ci::fixtures::git;
use l7r_gate_task_tree::told::Told;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const HOME: &str = "specs/open/standalone-tasks";

fn task(id: &str, title: &str, more: &str) -> String {
    let own = id.rsplit('.').next().unwrap();
    format!(
        "---\nid: {id}\ntitle: {title}\nkind: local/tooling\n{more}---\n\n### {own} (why)\n\nIt.\n"
    )
}

// A repository of a feature 9001 of four tasks that wait on each other in every form, another, 9002, and two standalone tasks.
fn world(tag: &str) -> (Told, PathBuf) {
    let dir = repo(tag);
    let root = crate::tests::root_of(&dir);
    put(&root.join("specs/9001-x/tasks.md"), "# Tasks\n");
    put(&root.join("specs/9002-y/tasks.md"), "# Tasks\n");
    put(
        &root.join("specs/9002-y/spec.md"),
        "# Y\n\n**Status**: Draft\n",
    );
    for (id, title, more) in [
        ("T05", "five, after T06", "waits-on: F9001.T07\n"),
        ("T06", "six, lands before T08", ""),
        ("T07", "seven, after T05", "waits-on: S1\n"),
        ("T08", "eight", "waits-on: F9001.T05, S1\n"),
    ] {
        let at = root.join(format!("specs/9001-x/tasks/F9001.{id}.md"));
        put(&at, &task(&format!("F9001.{id}"), title, more));
    }
    let far = task("F9002.T03", "three", "waits-on: F9001.T05\n");
    put(&root.join("specs/9002-y/tasks/F9002.T03.md"), &far);
    let lone = task("S1", "one, beside S2", "waits-on: F9001.T05, S2\n");
    put(&root.join(HOME).join("S1.md"), &lone);
    let lone = task("S2", "two", "waits-on: S1\n");
    put(&root.join(HOME).join("S2.md"), &lone);
    put(
        &root.join("specs/9001-x/queue.txt"),
        "# waits=T05\nT05,T06 fix waits=T07,GM note=waits=T05\nT08 fix waits=T05\nT07 fix\n",
    );
    put(
        &root.join("specs/9002-y/queue.txt"),
        "T03 fix waits=9001:T05,T04 files=-\n",
    );
    put(
        &root.join(HOME).join("queue.txt"),
        "S1 fix waits=S2\nS2 fix waits=9001:T05\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the features"]);
    (dir, root)
}

fn moved(root: &Path, a: &[&str]) -> crate::Reply {
    let all = [&["--one"], a].concat();
    super::super::cli_with(&words(&all), root, &crate::tests::env_of(&[]))
}

fn common(root: &Path) -> PathBuf {
    l7r_text::layout::common_dir(root).unwrap()
}

// Catches a task moved whose waits, or the waits on it, are read as met: what it waited on is open where it was, and what waited on it, by
// its header, a queue or its words, waits on it where it is now. And a queue entry of two tasks lost to the one that stays.
// Asserts FEATURE_TASK_CAP.one_task_moved.
#[test]
fn a_feature_s_task_becomes_a_standalone_one_and_the_rest_stay() {
    let (_dir, root) = world("one-out");
    let hold =
        json!({"tasks": [{"name": "9001 T05"}], "run": {"tasks": ["9001 T05:2", "9001 T06"]}});
    put(&common(&root).join("pool-hold.json"), &hold.to_string());
    let listed = json!({"tasks": ["9001 T05", "9001 T06"], "joined": ["9001 T05"], "utc": "u"});
    put(
        &common(&root).join("pool-priority.json"),
        &listed.to_string(),
    );
    let marked = json!([{"name": "9001 T05", "words": "first", "utc": "u"}]);
    put(&common(&root).join("pool-named.json"), &marked.to_string());
    let d = root.join("specs/9001-x");
    let review = json!({"tasks": {"T05": {"verdict": "CLEAR"}, "T06": {"verdict": "CLEAR"}}});
    l7r_records::features::testkit::review(&d, review.to_string());
    let done = moved(&root, &["T5", "9001", "standalone"]);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stdout.contains("9001 T05 -> S3\n"), "{}", done.stdout);
    let home = root.join(HOME);
    assert_eq!(
        read(&home.join("S3.md")),
        "---\nid: S3\ntitle: five, after 9001 T06\nkind: local/tooling\nwaits-on: F9001.T07, F9001.T06\nmoved-from: F9001.T05\n---\n\n### S3 (why)\n\nIt.\n"
    );
    // taken out, not closed, and the others open
    assert!(!d.join("tasks/F9001.T05.md").exists() && !d.join("tasks/closed").exists());
    assert_eq!(
        read(&d.join("tasks/F9001.T06.md")),
        task("F9001.T06", "six, lands before T08", "")
    );
    let waits = |at: &Path, says: &str| {
        let text = read(at);
        assert!(text.contains(&format!("\nwaits-on: {says}\n")), "{text}");
    };
    waits(&d.join("tasks/F9001.T07.md"), "S1, S3");
    waits(&d.join("tasks/F9001.T08.md"), "S3, S1");
    waits(&root.join("specs/9002-y/tasks/F9002.T03.md"), "S3");
    waits(&home.join("S1.md"), "S3, S2");
    assert_eq!(
        read(&d.join("queue.txt")),
        "# waits=T05\nT06 fix waits=T07,GM note=waits=T05\nT08 fix waits=standalone:S3\nT07 fix\n"
    );
    assert_eq!(
        read(&root.join("specs/9002-y/queue.txt")),
        "T03 fix waits=standalone:S3,T04 files=-\n"
    );
    assert_eq!(
        read(&home.join("queue.txt")),
        "S1 fix waits=S2\nS2 fix waits=S3\nS3 fix waits=9001:T07,GM note=waits=9001 T05\n"
            .replace("9001 T05", "S3")
    );
    // the priority's list and the GM's marks follow the task too
    let of =
        |file: &str| -> Value { serde_json::from_str(&read(&common(&root).join(file))).unwrap() };
    assert_eq!(
        of("pool-priority.json"),
        json!({"tasks": ["standalone S3", "9001 T06"], "joined": ["standalone S3"], "utc": "u"})
    );
    assert_eq!(
        of("pool-named.json"),
        json!([{"name": "standalone S3", "words": "first", "utc": "u"}])
    );
    let hold: Value = serde_json::from_str(&read(&common(&root).join("pool-hold.json"))).unwrap();
    let held = json!({"tasks": [{"name": "standalone S3"}], "run": {"tasks": ["standalone S3:2", "9001 T06"]}});
    assert_eq!(hold, held);
    let left: Value =
        serde_json::from_str(&l7r_records::features::review_record::text(&d).unwrap()).unwrap();
    assert_eq!(left["tasks"], json!({"T06": {"verdict": "CLEAR"}}));
    // all of it staged, for the filing
    assert_eq!(git(&root, &["diff", "--name-only"]), "");
    let staged = git(&root, &["diff", "--cached", "--name-only"]);
    assert!(staged.contains("specs/task-map.tsv") && staged.contains("tasks/F9001.T05.md"));
    // named again by its old id, it is said where it went
    let again = moved(&root, &["T05", "9001", "9002"]);
    assert_eq!(again.code, 2);
    assert!(
        again
            .stderr
            .contains("9001 T05 was moved already: it is S3"),
        "{}",
        again.stderr
    );
}

// Catches a standalone task's own id left behind in its text, its waits, a ruling or the waits on it, and its id given to the next task
// filed, which every old reference would then reach.
// Asserts FEATURE_TASK_CAP.one_task_moved.
#[test]
fn a_standalone_task_goes_into_a_feature_and_its_id_is_not_given_again() {
    let (_dir, root) = world("one-in");
    let home = root.join(HOME);
    let ruling = json!({"trigger": "ask:standalone-S2-hour", "why": "S2 is held, S1 not"});
    put(&home.join("arbiter.jsonl"), &format!("{ruling}\n"));
    let mut said = read(&home.join("S2.md"));
    said += "\nS2, S1, S2.md, S2-D1 and standalone S2.\n";
    put(&home.join("S2.md"), &said);
    let done = moved(&root, &["S2", "9002", "9001"]);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout.contains("task-move: S2 -> 9001 T10\n"),
        "{}",
        done.stdout
    );
    let d = root.join("specs/9001-x");
    let now = read(&d.join("tasks/F9001.T10.md"));
    assert!(
        now.contains("waits-on: S1\nmoved-from: S2\n---\n\n### T10 (why)\n"),
        "{now}"
    );
    assert!(
        now.contains("\n9001 T10, S1, S2.md, S2-D1 and 9001 T10.\n"),
        "{now}"
    );
    assert!(read(&home.join("S1.md")).contains("title: one, beside S2\n"));
    assert!(read(&home.join("S1.md")).contains("waits-on: F9001.T05, F9001.T10\n"));
    assert_eq!(read(&home.join("queue.txt")), "S1 fix waits=9001:T10\n");
    assert!(read(&d.join("queue.txt")).ends_with("T10 fix waits=T05\n"));
    assert!(l7r_records::features::rulings::text(&d).contains("9001 T10 is held, S1 not"));
    assert!(read(&root.join(super::super::MAP)).contains("S2\t9001 T10\t"));
    assert_eq!(super::super::next_standalone(&root, &home), "S3");
    // from the one feature into the other, and back out of it: an id of each is past the one that left
    assert_eq!(moved(&root, &["T10", "9001", "9002"]).code, 0);
    assert_eq!(super::super::next_id(&d).unwrap(), "T11");
    let at = l7r_records::features::lookup::At::Tree(&root);
    let found = l7r_records::features::lookup::task(at, "S2").unwrap();
    assert_eq!(found.path, "specs/9002-y/tasks/F9002.T04.md");
}

// Catches a task moved from under its builder, into a feature that takes none, or a refusal that has written.
// Asserts FEATURE_TASK_CAP.one_task_moved.
// Asserts FEATURE_TASK_CAP.closed_takes_none.
#[test]
fn a_task_that_cannot_move_is_refused_with_nothing_written() {
    let (dir, root) = world("one-refused");
    let trees =
        json!({"trees": [{"tree": "/x/b1", "feature": "9001-x", "tasks": ["T06"], "since": ""}]});
    put(&common(&root).join("builder-pool.json"), &trees.to_string());
    put(
        &root.join("specs/9001-x/tasks.md"),
        "# Tasks\n\n- [ ] T10 a line\n",
    );
    put(
        &root.join("specs/9001-x/tasks/closed/F9001.T11.md"),
        &task("F9001.T11", "done", ""),
    );
    put(
        &root.join("specs/9004-z/spec.md"),
        "# Z\n\n**Status**: Done (2026-12-01)\n",
    );
    put(&root.join("specs/9004-z/tasks.md"), "# Tasks\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "more"]);
    for (a, why) in [
        (&["T05", "9001", "9001"][..], "T05 is in 9001 already"),
        (&["T05", "9001", "9099"], "no single feature `9099`"),
        (&["T05", "9001", ""], "no single feature ``"),
        (&["T05", "9098", "9002"], "no single feature `9098`"),
        (
            &["T06", "9001", "9002"],
            "a hand-in on the lane holds 9001 T06",
        ),
        (
            &["T10", "9001", "9002"],
            "9001 T10 is no open task that is a file",
        ),
        (&["T11", "9001", "9002"], "9001 T11 is closed"),
        (&["S9", "standalone", "9002"], "S9 is no open task"),
        (
            &["T05", "9001", "9004"],
            "task-move: refused, nothing written - 9004-z's spec Status closes it",
        ),
        (&["T05", "9001"], "usage: make task-move"),
    ] {
        let no = moved(&root, a);
        assert_eq!(no.code, 2, "{a:?}");
        assert!(no.stderr.contains(why), "{a:?}: {}", no.stderr);
    }
    let wait = crate::tests::env_of(&[("L7R_TASK_ADD_LOCK_WAIT", "0")]);
    dir.held_lock(0, usize::MAX, || {});
    let a = words(&["--one", "T05", "9001", "9002"]);
    let locked = super::super::cli_with(&a, &root, &wait);
    assert!(locked.stderr.contains("still holds"), "{}", locked.stderr);
    dir.held_lock(0, 0, || {});
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
    assert!(super::super::unclaimed("z-2").unwrap_err().contains("z-2"));
}

// The move of a feature's last open task closes the feature in the same command, its report written; one whose close cannot be settled says
// so, the move standing.
// Asserts FEATURE_CLOSES_WITH_REPORT.last_task_moved_away.
// Asserts FEATURE_TASK_CAP.one_task_moved.
#[test]
fn moving_a_feature_s_last_open_task_away_closes_it() {
    let (_dir, root) = world("one-last");
    let done = root.join("specs/9002-y/tasks.md");
    put(&done, "# Tasks\n\n- [x] T01 done\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "one done"]);
    let said = moved(&root, &["T03", "9002", "standalone"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("task-move: 9002-y closed: its last open task moved away\n"),
        "{}",
        said.stdout
    );
    assert!(root.join("specs/9002-y/report.md").is_file());
    assert_eq!(git(&root, &["diff", "--name-only"]), "");
    // the next feature's record cannot be read
    put(&root.join("specs/9003-w/tasks.md"), "- [x] T01 done\n");
    put(&root.join("specs/9003-w/measurements.json"), "5");
    put(
        &root.join("specs/9003-w/tasks/F9003.T02.md"),
        &task("F9003.T02", "two", ""),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "another"]);
    let said = moved(&root, &["T02", "9003", "standalone"]);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr
            .contains("the move stands; whether 9003-w closes could not be settled"),
        "{}",
        said.stderr
    );
}
