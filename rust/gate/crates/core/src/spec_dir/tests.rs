use std::path::Path;
use std::process::Command;

use super::*;
use crate::checks::scratch;

fn mk(root: &Path, rel: &str) {
    std::fs::create_dir_all(root.join(rel)).unwrap();
    std::fs::write(root.join(rel).join("tasks.md"), "- [ ] T1 a\n").unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

// Catches a caller sent to `specs/<name>` where the feature moved to `open/features/`.
#[test]
fn a_feature_is_found_in_either_layout() {
    let t = scratch("spec-dir-either");
    let root = t.path();
    mk(root, "specs/451-x");
    mk(root, "specs/open/features/498-y");
    mk(root, "specs/closed/features/12-z");
    assert_eq!(dir(root, "451-x"), root.join("specs/451-x"));
    assert_eq!(dir(root, "498-y"), root.join("specs/open/features/498-y"));
    assert_eq!(rel(root, "12-z"), "specs/closed/features/12-z");
    assert_eq!(rel(root, "451-x"), "specs/451-x");
    // none stands: today's layout's place, so a caller's `is_dir()` is false as before
    assert_eq!(dir(root, "7-gone"), root.join("specs/7-gone"));
    assert_eq!(rel(root, "7-gone"), "specs/7-gone");
    assert_eq!(
        one(root, "498"),
        Some(root.join("specs/open/features/498-y"))
    );
    assert_eq!(one(root, "451-x"), Some(root.join("specs/451-x")));
    assert_eq!(one(root, "9"), None);
    let names: Vec<String> = all(root).iter().map(|d| name(d)).collect();
    assert_eq!(names, ["12-z", "451-x", "498-y"]);
    assert_eq!(
        matching(root, "498"),
        [root.join("specs/open/features/498-y")]
    );
    assert_eq!(matching(root, "451-x"), [root.join("specs/451-x")]);
    assert!(matching(root, "45").is_empty());
    assert_eq!(name(Path::new("/")), "");
    assert_eq!(root_of(root), root.join("specs"));
    let moved = root.join("specs/open/features/498-y");
    assert_eq!(tree_of(&moved), (root.to_path_buf(), root.join("specs")));
    assert_eq!(tree_of(&root.join("specs/451-x")).1, root.join("specs"));
    assert_eq!(
        file(root, "498-y", "a.md"),
        root.join("specs/open/features/498-y/a.md")
    );
    assert_eq!(
        file_rel(root, "498-y", "a.md"),
        "specs/open/features/498-y/a.md"
    );
    assert_eq!(
        resolve(root, "specs/498-y/kept.jsonl"),
        root.join("specs/open/features/498-y/kept.jsonl")
    );
    assert_eq!(resolve(root, "specs/451-x/k"), root.join("specs/451-x/k"));
    assert_eq!(resolve(root, "specs/7-gone/k"), root.join("specs/7-gone/k"));
    assert_eq!(resolve(root, "docs/a.md"), root.join("docs/a.md"));
    assert_eq!(
        found(root, "specs/498-y/a/b.md"),
        "specs/open/features/498-y/a/b.md"
    );
    assert_eq!(found(root, "specs/498-y"), "specs/498-y");
}

// Catches a revision read with today's layout alone.
#[test]
fn a_revision_names_its_features_where_they_stand() {
    let t = scratch("spec-dir-rev");
    let root = t.path();
    git(root, &["init", "-q"]);
    mk(root, "specs/451-x");
    mk(root, "specs/open/features/498-y");
    git(root, &["add", "-A"]);
    git(
        root,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "a",
        ],
    );
    assert_eq!(rel_at(root, "HEAD", "498"), "specs/open/features/498-y");
    assert_eq!(rel_at(root, "HEAD", "451-x"), "specs/451-x");
    assert_eq!(rel_at(root, "HEAD", "7-gone"), "specs/7-gone");
    assert_eq!(
        all_at(root, "HEAD"),
        ["specs/451-x", "specs/open/features/498-y"]
    );
    assert!(all_at(root, "no-such-rev").is_empty());
}

// Catches a changed path read by its first two words alone.
#[test]
fn a_path_is_read_in_either_layout() {
    assert_eq!(
        feature_of("specs/451-x/plan.md"),
        Some(("451-x", "plan.md"))
    );
    assert_eq!(
        feature_of("specs/open/features/498-y/tasks/F498.T06.md"),
        Some(("498-y", "tasks/F498.T06.md"))
    );
    assert_eq!(feature_of("specs/451-x"), Some(("451-x", "")));
    assert_eq!(feature_of("specs/open/standalone-tasks/S12.md"), None);
    assert_eq!(feature_of("specs/task-map.tsv"), None);
    assert_eq!(feature_of("docs/x.md"), None);
    assert_eq!(
        feature_in("/r/specs/closed/features/4-x/briefs/b.md"),
        Some(("4-x", "briefs/b.md"))
    );
    assert_eq!(feature_in("/r/specs/open/standalone-tasks/S4.md"), None);
    assert!(under("specs/451-x/plan.md"));
    assert_eq!(
        pathspecs_of("498"),
        [
            "specs/498-*",
            "specs/open/features/498-*",
            "specs/closed/features/498-*"
        ]
    );
    assert!(under("./specs/a"));
    assert!(!under("docs/specs/a"));
}
