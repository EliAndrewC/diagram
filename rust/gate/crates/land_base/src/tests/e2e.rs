// What only the real git does: it runs a hook, and a merge driver.

use super::git;
use crate::unfinished::merge_tree;

// Catches a fixture's hook that acts more than once.
#[test]
fn a_fixture_s_hook_acts_once() {
    let (_dir, root) = crate::testkit::repo("base-hook");
    crate::testkit::hook(
        &root,
        "post-commit",
        "once",
        "echo acted >> \"$(git rev-parse --git-common-dir)/acted\"",
    );
    std::fs::write(root.join(".git/once"), "").unwrap();
    git(&root, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let acted = std::fs::read_to_string(root.join(".git/acted")).unwrap();
    assert_eq!(acted, "acted\n");
}

// A merge driver's words, read as one text with git's answer, were taken for a tree's id or a conflict's stage (2026-12-24).
#[test]
fn a_merge_s_answer_holds_no_word_of_a_driver() {
    let (_dir, root) = crate::testkit::repo("base-merge");
    let driver = "merge.loud.driver=echo left to git >&2; true %O %A %B";
    let side = |name: &str, files: &[(&str, &str)]| {
        for (path, text) in files {
            std::fs::write(root.join(path), text).unwrap();
        }
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", name]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let base = side(
        "base",
        &[
            (".gitattributes", "loud merge=loud\n"),
            ("loud", "0\n"),
            ("code", "0\n"),
        ],
    );
    let ours = side("ours", &[("loud", "1\n")]);
    git(&root, &["checkout", "-q", "--detach", &base]);
    let theirs = side("theirs", &[("loud", "2\n")]);
    let clean = merge_tree(&root, &[driver], None, [&ours, &theirs]).unwrap();
    assert_eq!((clean.rc, clean.stages.as_str()), (0, ""));
    assert_eq!(clean.said, "left to git\n");
    let tree = format!("{ours}^{{tree}}");
    assert_eq!(clean.tree, git(&root, &["rev-parse", &tree]));
    let one = side("theirs too", &[("code", "2\n")]);
    git(&root, &["checkout", "-q", "--detach", &ours]);
    let two = side("ours too", &[("code", "1\n")]);
    let met = merge_tree(&root, &[driver], Some(&base), [&two, &one]).unwrap();
    assert_eq!((met.rc, met.stages.lines().count()), (1, 3));
    assert!(met.stages.lines().all(|l| l.ends_with("\tcode")));
}
