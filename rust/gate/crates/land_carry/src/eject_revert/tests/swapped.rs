// A swap lost by an ejection's commit: laid on the tip that stands as it is where the move touched none of its files, and made anew where
// the move touched one, a feature it changes, or the tick of the ejected task.

use std::cell::RefCell;
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};

use super::super::{eject, swapped::laid};
use super::{events, parent, reverted, seam, unseam, World, NOW};

const OTHER: &str = "docs/other.md";
const TICKED: &str = "specs/open/features/451-x/tasks/closed/F451.T2.md";
const OPEN: &str = "specs/open/features/451-x/tasks/F451.T2.md";

// Moves `staging` by a hand-in of `files` made in the clone's own tree, so that the ejection's tree is left as it stands.
fn moved_by(w: &World, files: &[(&str, &str)]) -> String {
    git(&w.root, &["checkout", "-q", "--detach", super::STAGING]);
    for (rel, text) in files {
        if text.is_empty() {
            std::fs::remove_file(w.root.join(rel)).unwrap();
        } else {
            put(&w.root, rel, text);
        }
    }
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "another hand-in"]);
    git(&w.root, &["update-ref", super::STAGING, "HEAD"]);
    w.staging()
}

// A file of 20 lines, the lines `n` of `edits` reading as each says.
fn text(edits: &[(usize, &str)]) -> String {
    let line = |n: usize| edits.iter().find(|(at, _)| *at == n).map(|(_, t)| *t);
    (0..20)
        .map(|n| line(n).map_or_else(|| format!("line {n}\n"), |t| format!("{t}\n")))
        .collect()
}

// Would catch: a revert built whole again for each hand-in that touches other files, which lost three swaps running on 2026-12-27 and
// stopped the promotion runner. An edit left in the tree and read at the next swap shows which was done: building the revert again resets
// the tree.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_revert_whose_files_the_move_left_alone_is_laid_on_the_new_tip_as_it_is() {
    let w = Rc::new(World::new("eject-laid", &[(OTHER, "one\n")]));
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let world = Rc::clone(&w);
    let read = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&read);
    seam(move |n| {
        let edit = std::fs::read_to_string(world.tree.join(OTHER)).unwrap();
        seen.borrow_mut().push(edit);
        if n < 3 {
            moved_by(&world, &[(&format!("rust/m{n}.rs"), "fn m() {}\n")]);
            put(&world.tree, OTHER, "left standing\n");
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(w.at(&revert, "rust/c.rs"), None);
    for m in ["rust/m1.rs", "rust/m2.rs"] {
        assert_eq!(w.at(&revert, m).as_deref(), Some("fn m() {}\n"), "{m}");
    }
    let subject = git(&w.root, &["log", "-1", "--format=%s", &revert]);
    assert!(subject.starts_with("eject: revert"), "{subject}");
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), revert);
    assert_eq!(events(&w), ["revert", "eject"]);
    assert_eq!(
        *read.borrow(),
        ["one\n", "left standing\n", "left standing\n"]
    );
}

// Would catch: a revert laid over a move of its own file, whose lines nobody then checked against the later work.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_revert_is_built_again_where_the_move_touched_one_of_its_files() {
    let w = Rc::new(World::new(
        "eject-anew",
        &[(OTHER, "one\n"), ("rust/s.rs", &text(&[]))],
    ));
    let c = w.on_staging("451 T2: c", &[("rust/s.rs", &text(&[(2, "red")]))]);
    let world = Rc::clone(&w);
    let read = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&read);
    seam(move |n| {
        let edit = std::fs::read_to_string(world.tree.join(OTHER)).unwrap();
        seen.borrow_mut().push(edit);
        if n == 1 {
            let both = text(&[(2, "red"), (17, "later")]);
            moved_by(&world, &[("rust/s.rs", &both)]);
            put(&world.tree, OTHER, "left standing\n");
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(w.at(&revert, "rust/s.rs"), Some(text(&[(17, "later")])));
    assert_eq!(*read.borrow(), ["one\n", "one\n"], "the tree was reset");
}

// Would catch: a task left ticked over work taken out, its tick having reached the branch between the revert and its swap.
// Asserts TASK_TICK_BRANCH.eject_unticks.
#[test]
fn a_tick_that_comes_with_the_move_is_taken_back_with_the_work() {
    let open = "---\nid: F451.T2\ntitle: a task\ntype: Lane\n---\n\nWhy.\n";
    let done = open.replace("type: Lane\n", "type: Lane\nverify: DONE. seen\n");
    let w = Rc::new(World::new("eject-tick-late", &[(OPEN, open)]));
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let world = Rc::clone(&w);
    seam(move |n| {
        if n == 1 {
            moved_by(&world, &[(OPEN, ""), (TICKED, &done)]);
        }
    });
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    unseam();
    let revert = w.staging();
    assert_eq!(got, Ok(reverted(&revert, "r1", Vec::new())));
    assert_eq!(w.at(&revert, OPEN).as_deref(), Some(open));
    assert_eq!(w.at(&revert, TICKED), None);
    assert_eq!(w.log()[1]["unticked"], "T2");
}

// Would catch: a commit laid into a feature's old folder after the move closed the feature, or laid where the trees do not merge.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_commit_is_not_laid_beside_a_move_in_its_feature_or_one_it_does_not_merge_with() {
    // on the real git: the repository in memory merges a file and a folder of one name
    let w = World::of(karo_gate_land_base::testkit::repo("eject-not-laid"), &[]);
    let old = w.staging();
    let made = |files: &[(&str, &str)]| {
        git(&w.tree, &["checkout", "-q", "--detach", &old]);
        for (rel, text) in files {
            put(&w.tree, rel, text);
        }
        git(&w.tree, &["add", "-A"]);
        git(&w.tree, &["commit", "-qm", "made"]);
        git(&w.tree, &["rev-parse", "HEAD"])
    };
    let a = made(&[("specs/open/features/451-x/a.md", "a\n")]);
    let b = made(&[("specs/open/features/451-x/b.md", "b\n")]);
    assert_eq!(laid(&w.tree, &a, &old, &b), Ok(None), "one feature");
    let file = made(&[("docs/d", "a file\n")]);
    let folder = made(&[("docs/d/e.md", "in a folder\n")]);
    assert_eq!(laid(&w.tree, &file, &old, &folder), Ok(None), "no merge");
    let other = made(&[("specs/open/features/452-y/a.md", "a\n")]);
    let again = laid(&w.tree, &a, &old, &other).unwrap().unwrap();
    assert_eq!(parent(&w, &again), other);
}
