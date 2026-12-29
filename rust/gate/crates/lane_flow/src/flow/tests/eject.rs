// A TASK'S LATER COMMITS EJECTED WITH ITS HAND-IN are its one repair's, laid back with it in their order. The ejection is the land crate's
// (`eject_revert::eject`), in the lane's tree. The ejection of a promoted task, its revert read whole, is `fix.rs`'s walk.

use karo_gate_core::ci::fixtures::git;
use karo_gate_land_base::testkit::hook;
use karo_gate_land_carry::eject_revert::{eject, Ejected, Ejection};

use super::{World, STAGING, WORK};

// A hand-in and its task's three later commits are reverted as one, so one repair names all four: with a repair apiece, each later commit's
// repair would hold a part that does not apply without the ones before it. Its handout's applies, each stacked in the order named, stand at
// the tree the eject took out.
#[test]
fn a_task_s_later_commits_ejected_with_its_hand_in_are_laid_back_by_its_one_repair() {
    use karo_gate_core::ci::fixtures::put;
    use karo_gate_land_carry::carry::apply::{apply, Applied};

    let w = World::new("flow-eject-rounds");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let commit = |subject: &str, file: &str, text: &str| {
        put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        let sha = git(&lane, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &sha]);
        sha
    };
    let mut changes = vec![commit("900 T01: converted", WORK, "one\ntwo\nthree\n")];
    // another task's commit between, on a file of its own: it stays
    commit("900 T02: other", "notes/other.txt", "other\n");
    changes.push(commit("900 T01: round 1", WORK, "One\ntwo\nthree\n"));
    changes.push(commit("900 T01: round 1 facts", WORK, "One\nTwo\nthree\n"));
    changes.push(commit("900 T01: round 2", WORK, "One\nTwo\nThree\n"));
    let whole = w.tip(&format!("{STAGING}^{{tree}}"));
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: changes[0].clone(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: w.tip(STAGING),
        batch: "check-3375".to_owned(),
        why: "red".to_owned(),
        units: vec!["hooks-changed".to_owned()],
        ..Ejection::default()
    };
    eject(&lane, "2026-12-20T11:11:46Z", &e).unwrap();
    let tree = w.tip(&format!("{STAGING}^{{tree}}"));
    assert_ne!(tree, whole);
    // one open repair, the task's own, naming every commit in its order
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0].tasks, ["T01"]);
    assert_eq!(open[0].changes, changes);
    // the handout's applies of them (`keep=pick:`), on staging's tip
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    for (i, sha) in open[0].changes.iter().enumerate() {
        let got = apply(&lane, sha, i > 0).unwrap();
        assert!(matches!(got, Applied::Verified { .. }), "{sha}: {got:?}");
    }
    assert_eq!(git(&lane, &["write-tree"]), whole);
}

// A task that moved a folder of the record, and changed code with it, is ejected: the code goes, and each file of the folder stays where the
// task put it, however many they are.
#[test]
fn the_folder_of_the_record_a_task_moved_stays_moved_when_the_task_is_ejected() {
    use karo_gate_core::ci::fixtures::put;

    let w = World::new("flow-eject-moved-record");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let commit = |subject: &str| {
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        let sha = git(&lane, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &sha]);
        sha
    };
    let old = |n: usize| format!("specs/open/features/900-flow/old/{n}.md");
    let new = |n: usize| format!("specs/open/features/900-flow/new/{n}.md");
    for n in 0..12 {
        put(&lane, &old(n), &format!("record {n}\nof the flow\n"));
    }
    commit("900 T02: the record");
    std::fs::create_dir_all(lane.join("specs/open/features/900-flow/new")).unwrap();
    for n in 0..12 {
        std::fs::rename(lane.join(old(n)), lane.join(new(n))).unwrap();
    }
    put(&lane, WORK, "red\n");
    let change = commit("900 T01: moved");
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: change.clone(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: change.clone(),
        batch: "check-4180".to_owned(),
        why: "red".to_owned(),
        units: vec!["rust-changed".to_owned()],
        ..Ejection::default()
    };
    eject(&lane, "2026-12-26T14:42:48Z", &e).unwrap();
    let changed = ["diff", "--name-only", &change, STAGING];
    assert_eq!(git(&w.root, &changed), WORK);
}

// A hand-in reaches `staging` while the revert of a red one is made: the revert goes on top of it and takes out the red one's work alone.
// Would catch an ejection that gives up, or takes the later hand-in out with the red one, where the branch moves under it.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_hand_in_that_moves_staging_under_an_ejection_stays_and_the_revert_goes_on_top_of_it() {
    use karo_gate_core::ci::fixtures::put;

    let w = World::new("flow-eject-moved");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let before = w.tip(&format!("{STAGING}^{{tree}}"));
    let commit = |file: &str| {
        put(&lane, file, "handed in\n");
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", file]);
        git(&lane, &["rev-parse", "HEAD"])
    };
    let change = commit("notes/red.txt");
    git(&w.root, &["update-ref", STAGING, &change]);
    let beside = commit("notes/beside.txt");
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: change.clone(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: change.clone(),
        batch: "check-4225".to_owned(),
        why: "red".to_owned(),
        units: vec!["hooks-changed".to_owned()],
        ..Ejection::default()
    };
    // the hand-in lands between the revert's commit and its swap, once
    let act = format!("git update-ref {STAGING} {beside} {change}");
    hook(&w.root, "post-commit", "standing", &act);
    std::fs::write(w.common.join("standing"), "").unwrap();
    let out = eject(&lane, "2026-12-27T02:22:46Z", &e);
    assert!(matches!(out, Ok(Ejected::Reverted { .. })), "{out:?}");
    assert_eq!(w.tip(&format!("{STAGING}^1")), beside);
    let changed = git(&w.root, &["diff", "--name-only", &before, STAGING]);
    assert_eq!(changed, "notes/beside.txt");
}
