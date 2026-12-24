use std::path::Path;
use std::process::Command;

use super::*;
use l7r_base::tempdir::TempDir;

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
    let t = TempDir::new("spec-dir-either");
    let root = t.path();
    mk(root, "specs/451-x");
    mk(root, "specs/open/features/498-y");
    mk(root, "specs/closed/features/12-z");
    assert_eq!(dir(root, "451-x"), root.join("specs/451-x"));
    assert_eq!(dir(root, "498-y"), root.join("specs/open/features/498-y"));
    assert_eq!(rel(root, "12-z"), "specs/closed/features/12-z");
    assert_eq!(rel(root, "451-x"), "specs/451-x");
    // none stands: today's layout's place, so a caller's `is_dir()` is false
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
    // by its number, wherever it stands
    assert_eq!(
        found(root, "F498/a/b.md"),
        "specs/open/features/498-y/a/b.md"
    );
    assert_eq!(found(root, "F7/k"), "F7/k");
}

// Catches a revision read with today's layout alone.
#[test]
fn a_revision_names_its_features_where_they_stand() {
    let t = TempDir::new("spec-dir-rev");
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

// Catches a revision's file read where the asking tree keeps the feature: one still flat at the revision, one moved, one it lacks; and
// a path matched by its parts.
#[test]
fn a_file_is_read_and_a_path_worded_wherever_its_feature_stands() {
    let t = TempDir::new("spec-dir-blobs");
    let root = t.path();
    git(root, &["init", "-q"]);
    mk(root, "specs/451-x");
    mk(root, "specs/closed/features/498-y");
    git(root, &["add", "-A"]);
    let name = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(root, &[&name[..], &["commit", "-qm", "a"]].concat());
    let rels = ["451-x/tasks.md", "498-y/tasks.md", "498-y/plan.md"];
    let read = blobs(root, "HEAD", &rels);
    let text = Some("- [ ] T1 a\n".to_owned());
    assert_eq!(rels.map(|r| read[r].clone()), [text.clone(), text, None]);
    assert_eq!(
        places("498-y", "spec.md"),
        [
            "specs/498-y/spec.md",
            "specs/open/features/498-y/spec.md",
            "specs/closed/features/498-y/spec.md"
        ]
    );
    for (path, today) in [
        ("specs/open/features/498-y/plan.md", "specs/498-y/plan.md"),
        ("specs/closed/features/498-y", "specs/498-y"),
        (
            "/r/specs/open/features/4*/plan/*.md",
            "/r/specs/4*/plan/*.md",
        ),
        ("specs/open", "specs"),
        ("specs/closed/", "specs"),
        ("/r/specs/open/features", "/r/specs"),
        ("specs/451-x/plan.md", "specs/451-x/plan.md"),
        (
            "specs/open/standalone-tasks/S1.md",
            "specs/open/standalone-tasks/S1.md",
        ),
        ("rust/a.rs", "rust/a.rs"),
    ] {
        assert_eq!(as_today(path), today);
    }
}

// The pattern a text is searched with, the folders a listing asks and a path read by its words name the same three places.
#[test]
fn the_pattern_the_folders_and_a_path_read_agree() {
    let whole = [r"^", PATTERN, r"(498-x)/tasks\.md$"].concat();
    let re = l7r_base::regex::build(&whole).unwrap();
    for folder in folders() {
        let path = format!("{folder}498-x/tasks.md");
        assert!(re.is_match(&path).unwrap(), "{path}");
        assert_eq!(feature_of(&path), Some(("498-x", "tasks.md")));
    }
    assert!(!re.is_match("specs/open/498-x/tasks.md").unwrap());
}
