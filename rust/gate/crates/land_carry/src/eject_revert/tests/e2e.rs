// The ejection where a hook of the clone's acts, on the real git: the repository in memory runs no hook. And the record put
// back where a merge stopped on it, git's own index and files.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_base::testkit::{hook, repo};

use super::super::eject;
use super::super::put_back::put_back;
use super::{World, NOW};

#[test]
fn a_revert_whose_end_does_not_verify_moves_nothing() {
    // Asserts RED_CHANGE_TAKEN_OFF_STAGING.unverified_moves_nothing.
    // a hook leaves a path staged once the revert is committed, so the end does not verify
    let w = World::of(repo("eject-not-verified"), &[]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    let act = "echo staged > rust/staged.rs && git add rust/staged.rs";
    hook(&w.root, "post-commit", "standing", act);
    std::fs::write(w.common().join("standing"), "").unwrap();
    let tip = w.staging();
    let why = eject(&w.tree, NOW, &w.ejection(&c)).unwrap_err();
    let opens = format!(
        "NOT VERIFIED - the revert of {} on {}: ",
        &c[..10],
        &tip[..10]
    );
    let said = why.starts_with(&opens) && why.contains("staged path(s)");
    assert!(said, "{why}");
    assert!(why.ends_with(" - where another writer was in the tree, nothing is owed: the runner's next step makes it again (make lane-start, where the runner stopped); where it ends so again, the tool is at fault: file it with these words (make task-add BUGFIX=\"showstopper <day>\")"), "{why}");
    assert_eq!(
        (w.staging(), git(&w.tree, &["rev-parse", "HEAD"])),
        (tip.clone(), tip)
    );
    // the other writer gone (the hook acts once), the next step makes the revert
    assert!(eject(&w.tree, NOW, &w.ejection(&c)).is_ok());
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
#[test]
fn each_path_put_back_stands_as_the_tip_has_it_unmerged_or_a_directory_now() {
    let (_dir, root) = repo("eject-put-back");
    let commit = |subject: &str| {
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", subject]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let gone = |path: &str| std::fs::remove_file(root.join(path)).unwrap();
    let paths = [
        "specs/both",
        "specs/deleted",
        "specs/[a]*",
        "specs/was-file",
        "specs/was-dir/f",
        "specs/added",
        "specs/was-file/new/f",
        "specs/was-dir",
    ];
    for path in &paths[..5] {
        put(&root, path, "tip\n");
    }
    put(&root, "specs/a", "tip\n");
    let tip = commit("the tip");
    put(&root, "specs/both", "theirs\n");
    put(&root, "specs/added", "theirs\n");
    gone("specs/deleted");
    let theirs = commit("theirs");
    git(&root, &["checkout", "-q", "--detach", &tip]);
    for path in ["specs/both", "specs/added", "specs/deleted"] {
        put(&root, path, "ours\n");
    }
    gone("specs/was-file");
    put(&root, "specs/was-file/new/f", "a directory now\n");
    gone("specs/was-dir/f");
    std::fs::remove_dir(root.join("specs/was-dir")).unwrap();
    put(&root, "specs/was-dir", "a file now\n");
    put(&root, "specs/[a]*", "edited\n");
    commit("ours");
    let (rc, _) = super::super::git(&root, &["merge", "-q", &theirs]).unwrap();
    assert_eq!(rc, 1);
    // edited and not named: it stays so, though one of the paths read as a pattern would take it in
    put(&root, "specs/a", "edited\n");
    put_back(&root, &tip, &paths.map(str::to_owned)).unwrap();
    assert_eq!(git(&root, &["diff", "--cached", "--name-status", &tip]), "");
    assert_eq!(git(&root, &["diff", "--name-only"]), "specs/a");
    assert_eq!(git(&root, &["ls-files", "--others"]), "");
}
