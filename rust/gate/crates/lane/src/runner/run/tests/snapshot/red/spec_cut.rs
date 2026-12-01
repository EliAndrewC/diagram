//! A BISECTION'S PREFIX REFUSED ON A SPEC ROW A LATER CHANGE OF THE BATCH FIXED (465 T16, lane-53's finding f88): lane-50's attempt 5
//! ran the prefix [96a8fa5480] of a bisection, and its first pass refused `.../archive/tasks-done/039-T168-T168.md:3: task id T168 is
//! taken` - a duplicate part the snapshot's own later commit bfc151cb1a removes, so the batch's candidate never held it. The row named
//! no change, the tree stood off the batch's ref, and the runner stopped. Such a row is no red of the prefix: the prefix is gated
//! alone and never pushed, as a prefix's first-pass hold or refusal is (464 T12), and the bisection goes on.

use super::*;

const PART: &str = "specs/461-x/archive/refuse.md";

const ROW: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  push-checks: /specs/461-x/archive/refuse.md:3: task id T01 is taken (030-T01-T01.md:3) - file a task with `make task-add F=<n> TITLE=...`, which takes the next free id
";

/// A staged hand-in of `task` whose one commit removes `file`, on `develop`'s tip ([`World::on_develop`]'s other half).
fn removed_on_develop(w: &World, task: &str, file: &str) -> String {
    let sha = w.on_develop(task, "rm.txt", "r\n");
    let tree = w.dir.path().join(format!("s-{task}-rm.txt"));
    git(&tree, &["rm", "-q", file]);
    git(&tree, &["commit", "-q", "--amend", "--no-edit"]);
    let amended = git(&tree, &["rev-parse", "HEAD"]);
    for b in ["refs/heads/staging", "refs/heads/develop"] {
        git(&w.clone, &["update-ref", b, &amended]);
    }
    git(
        &w.clone,
        &["update-ref", &format!("refs/l7r/done/461-{task}"), &amended],
    );
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, text.replace(&sha, &amended)).unwrap();
    amended
}

#[test]
fn a_prefix_refused_on_a_spec_row_a_later_change_fixed_is_gated_alone_and_the_bisection_goes_on() {
    let w = bad_world("lane-snapshot-spec-cut");
    let one = w.on_develop("T01", "a.txt", "a\n");
    w.filing(PART, ROW);
    let two = removed_on_develop(&w, "T02", PART);
    let three = w.on_develop("T03", "c.txt", "c\n");
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.owed());
    // the prefix [T01, the filing] refused on the part, gated alone (make done) and green, never pushed
    let gated: Vec<(Value, Value)> = of(&w, "run")
        .into_iter()
        .filter(|x| x["gate"] == "done")
        .map(|x| (x["k"].clone(), x["code"].clone()))
        .collect();
    assert_eq!(gated, [(json!(2), json!(0))]);
    assert!(of(&w, "spec-taken").is_empty());
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert_eq!(landed[0]["ejected"], json!([three]));
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!tree_holds(&w, "origin/main", PART));
    assert!(tree_holds(&w, "origin/main", "a.txt"));
}
