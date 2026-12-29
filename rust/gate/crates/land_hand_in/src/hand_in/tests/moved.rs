// A hand-in resumed once its conflict is resolved, where other work has landed on its base meanwhile. Committed on the base it had
// stopped on, it would leave the lane's carry to meet its files again. So a resume that ends verified reads the hand-in base again and,
// where that moved, applies the work as resolved onto the base as it is now.

use std::cell::Cell;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::{none as clear, Asked};
use super::{
    commit, done, files, handed_at_head, handed_out, holds, landed, nothing_done, pool, pushed,
    DONE, SCRATCH,
};

// A hand-in onto `staging` stopped on a conflict in rust/lib.rs, `staging` then moved by a commit of `later`, and the conflict resolved
// by hand.
fn resolved_on_a_staging_that_moved(
    tag: &str,
    later: &[(&str, &str)],
) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    pushed(&root, "main's", &[("rust/lib.rs", "fn main_s() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    put(&tree, "rust/own.rs", "fn own() {}\n");
    let said = handed_at_head(&tree, &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    pushed(&root, "a later landing", later);
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    (dir, root, tree)
}

#[test]
fn a_resumed_hand_in_whose_base_moved_is_re_applied_onto_the_base_as_it_is_now() {
    let later = [("rust/later.rs", "fn later() {}\n")];
    let (_dir, root, tree) = resolved_on_a_staging_that_moved("hand-in-moved", &later);
    let main = git(&root, &["rev-parse", "HEAD"]);
    let resumed = handed_at_head(&tree, &clear);
    landed(&resumed);
    has(
        &resumed.stdout,
        "hand-in: the base moved since this hand-in stopped (",
    );
    // the commit stands on `staging` as it is now, holding the work as the builder resolved it and nothing of the later landing
    let names = "rust/lib.rs\nrust/own.rs".to_owned();
    assert_eq!(done(&root), (main, names));
    let lib = git(&root, &["show", &format!("{DONE}:rust/lib.rs")]);
    assert_eq!(lib, "fn both() {}");
    assert!(!holds(&root, SCRATCH));
    assert!(!files(&tree).exists());
}

// A resume onto a base that moved lays the commit the run kept the work in, and makes another only where a path was left for its rule to
// resolve, which the kept work could not hold. Would catch the work staged and committed twice in one run, and a kept commit taken
// without what the rule then wrote.
#[test]
fn a_resume_makes_a_second_commit_only_where_a_rule_still_had_a_path_to_resolve() {
    const LOG: &str = "docs/log.md";
    for ruled in [false, true] {
        let (_dir, root, tree) = pool("hand-in-moved-once");
        let union = (".gitattributes", "docs/log.md merge=union\n");
        pushed(&root, "a log", &[union, (LOG, "first\n")]);
        handed_out(&root, &tree);
        let theirs = [
            ("rust/lib.rs", "fn main_s() {}\n"),
            (LOG, "first\ntheirs\n"),
        ];
        pushed(&root, "main's", &theirs[..1 + usize::from(ruled)]);
        put(&tree, "rust/lib.rs", "fn builder() {}\n");
        put(&tree, LOG, "first\nours\n");
        let said = handed_at_head(&tree, &clear);
        nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
        let unmerged = git(&tree, &["diff", "--name-only", "--diff-filter=U"]);
        assert_eq!(unmerged.contains(LOG), ruled, "{unmerged}");
        pushed(&root, "later", &[("rust/later.rs", "fn later() {}\n")]);
        put(&tree, "rust/lib.rs", "fn both() {}\n");
        git(&tree, &["add", "--", "rust/lib.rs"]);
        let made = Rc::new(Cell::new(0));
        let told = Rc::clone(&made);
        let seen = move |cmd: &Command, _: &str| {
            let has = |w: &str| cmd.get_args().any(|x| x == w);
            // the kept commit is of a message in words, the tree's own of one in a file
            told.set(told.get() + usize::from(has("commit-tree") && has("-F")));
            None
        };
        karo_os::spawn::answering(Some(Rc::new(seen)));
        let resumed = handed_at_head(&tree, &clear);
        karo_os::spawn::answering(None);
        landed(&resumed);
        has(&resumed.stdout, "hand-in: the base moved since ");
        assert_eq!(made.get(), usize::from(ruled));
        let log = git(&root, &["show", &format!("{DONE}:{LOG}")]);
        assert_eq!(
            (log.contains("ours"), log.contains("theirs")),
            (true, ruled)
        );
        let lib = git(&root, &["show", &format!("{DONE}:rust/lib.rs")]);
        assert_eq!(lib, "fn both() {}");
    }
}

#[test]
fn a_re_applied_hand_in_stops_on_what_is_new_alone_and_resumes_from_there() {
    // the later landing changes the very file the builder resolved, and a file of the work's own
    let later = [
        ("rust/lib.rs", "fn main_s() {}\nfn later() {}\n"),
        ("rust/own.rs", "fn theirs() {}\n"),
    ];
    let (_dir, root, tree) = resolved_on_a_staging_that_moved("hand-in-moved-again", &later);
    let main = git(&root, &["rev-parse", "HEAD"]);
    let said = handed_at_head(&tree, &clear);
    nothing_done(
        &root,
        &said,
        2,
        "hand-in: the base moved since this hand-in stopped (",
    );
    has(&said.stderr, "hand-in: STOPPED - nothing committed: ");
    has(&said.stderr, "rust/own.rs (");
    // the tree stands on main as it is now, the work as resolved kept at the scratch ref
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), main);
    let kept = git(&root, &["show", &format!("{SCRATCH}:rust/lib.rs")]);
    assert_eq!(kept, "fn both() {}");
    put(&tree, "rust/lib.rs", "fn both() {}\nfn later() {}\n");
    put(&tree, "rust/own.rs", "fn ours_and_theirs() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs", "rust/own.rs"]);
    let resumed = handed_at_head(&tree, &clear);
    landed(&resumed);
    assert!(!resumed.stdout.contains("the base moved"));
    assert_eq!(done(&root).0, main);
}

#[test]
fn a_resume_follows_staging_s_tip() {
    // `staging` moved between the stop and the resume: the base is its tip as it is now
    let (_dir, root, tree) = pool("hand-in-moved-clone");
    commit(&root, "the clone's", &[("rust/lib.rs", "fn clone() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    let said = handed_at_head(&tree, &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    commit(&root, "later", &[("rust/later.rs", "fn later() {}\n")]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    landed(&handed_at_head(&tree, &clear));
    assert_eq!(done(&root), (head, "rust/lib.rs".to_owned()));
}

#[test]
fn a_resume_holding_nothing_the_base_lacks_is_not_re_applied() {
    // refused by its first pass with nothing the base lacks, then the base moves: no scratch commit of nothing is tried
    let (_dir, root, tree) = pool("hand-in-moved-empty");
    commit(&root, "the same", &[("rust/held.rs", "fn held() {}\n")]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let owed = |_: &Asked| vec!["owed".to_owned()];
    let said = handed_at_head(&tree, &owed);
    nothing_done(&root, &said, 2, "hand-in: refused by the first pass");
    commit(&root, "later", &[("rust/later.rs", "fn later() {}\n")]);
    let again = handed_at_head(&tree, &clear);
    nothing_done(&root, &again, 2, "hand-in: nothing to hand in - the base ");
    assert!(!again.stderr.contains("the base moved"));
}

#[test]
fn a_tree_moved_off_its_recorded_base_is_still_refused_never_resumed() {
    // a base file is there, but the tree's HEAD is not the base the stop left it on
    let (_dir, root, tree) = pool("hand-in-off-base");
    commit(&root, "the clone's", &[("rust/lib.rs", "fn clone() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    let said = handed_at_head(&tree, &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    git(&tree, &["checkout", "-q", "-f", "--detach", "HEAD^"]);
    let again = handed_at_head(&tree, &clear);
    nothing_done(
        &root,
        &again,
        2,
        "hand-in: refused - nothing done: refs/karo/hand-in/9001-T01 stands",
    );
    assert!(holds(&root, SCRATCH));
}
