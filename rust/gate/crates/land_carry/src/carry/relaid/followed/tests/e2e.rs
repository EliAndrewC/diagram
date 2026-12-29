// The cases on the real git: the one held in memory pairs no moved file by likeness, which is the fault.

use karo_gate_core::ci::fixtures::{git, repo};

use super::super::super::super::apply::{apply_onto, Applied};
use super::*;

// Would catch: S1523's fault, lines for a task that closed meanwhile written into the finished file of a likelier one.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
#[test]
fn an_edit_of_a_task_closed_meanwhile_goes_into_that_task_s_own_file() {
    let (_dir, root, base) = based(repo("followed-closed"));
    let edited = stub("S2").replace("---\n\n###", "---\n\nS2's answers.\n\n###");
    // the heading stands on both sides: an edit beside a passage the base wrote over stops the carry (S1587)
    let section =
        "### S1 (<why>)\n\nAll of it written over.\n\nMany words of what was built, and why.\n";
    let done = task(
        "S2",
        "title: the work of S2\ntype: Lane\nverify: DONE.",
        section,
    );
    let first = stub("S1").replace("type: Lane", "type: Lane\nwithdrawn: built");
    let later = [
        (open("S1"), String::new()),
        (closed("S1"), first.clone()),
        (open("S2"), String::new()),
        (closed("S2"), done.clone()),
    ];
    let later: Vec<(&str, &str)> = later.iter().map(|(p, t)| (&**p, &**t)).collect();
    let work: &Files = &[(&open("S2"), &edited), ("a", "1\n")];
    let (sha, tip) = both(&root, &base, work, &later);
    // git left to itself writes them into S1's, with no conflict
    let tree = git(&root, &["merge-tree", "--write-tree", &tip, &sha]);
    let misled = git(&root, &["show", &format!("{tree}:{}", closed("S1"))]);
    assert!(misled.contains("S2's answers."), "{misled}");
    // the hand-in's apply, and the lane's pick
    git(&root, &["checkout", "-q", "--detach", &sha]);
    let applied = apply_onto(&root, &sha, &tip, false).unwrap();
    assert!(
        matches!(applied, Applied::Verified { files: 1, .. }),
        "{applied:?}"
    );
    let want = done.replace("---\n\n###", "---\n\nS2's answers.\n\n###");
    let holds = |root: &Path| {
        assert_eq!(at(root, &closed("S2")), want);
        assert_eq!(at(root, &closed("S1")), first);
        assert!(!root.join(open("S2")).exists());
    };
    holds(&root);
    git(&root, &["reset", "-q", "--hard"]);
    let names = picked(&root, &base, work, &later).unwrap();
    assert_eq!(names, format!("A\ta\nM\t{}", closed("S2")));
    holds(&root);
}

// Would catch: an edit of a task the base has nowhere written into a file like it.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
#[test]
fn an_edit_of_a_task_the_base_lacks_stops_at_its_own_path() {
    let (_dir, root, base) = based(repo("followed-gone"));
    let edited = stub("S2").replace("<the exits>", "S2's own");
    let first = stub("S1").replace("type: Lane", "type: Lane\nwithdrawn: built");
    let later: &Files = &[
        (&open("S1"), ""),
        (&closed("S1"), &first),
        (&open("S2"), ""),
    ];
    let stopped = picked(&root, &base, &[(&open("S2"), &edited)], later);
    assert_eq!(stopped, Err(vec![open("S2")]));
    // written again it stays as it is
    let (sha, tip) = both(&root, &base, &[(&open("S2"), &edited)], later);
    let laid = onto(&root, &sha, &tip).unwrap();
    assert_ne!(laid, sha);
    assert_eq!(onto(&root, &laid, &tip).unwrap(), laid);
}
