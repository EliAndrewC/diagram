// Which open tasks a red is filed under, and what their titles name.

use l7r_gate_core::ci::fixtures::{commit, git};
use l7r_os::tempdir::TempDir;

use super::*;

// A task's file in the open folder, its header's fields as `more`.
fn task(root: &Path, id: &str, title: &str, more: &str) {
    let path = if let Some(f) = id.strip_prefix('F') {
        format!("specs/open/features/{}-x/tasks/{id}.md", &f[..2])
    } else {
        format!("specs/open/standalone-tasks/{id}.md")
    };
    let text = format!("---\nid: {id}\ntitle: {title}\ntype: Lane\n{more}---\n");
    commit(root, &path, &text);
}

// Catches a task taken for a red's repair that is none: one not blocking, one that mends no bug, one that only touches the crate.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn only_an_open_blocking_fix_whose_title_names_the_crate_is_its_repair() {
    let dir = TempDir::new("red-filed");
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.email", "t@t"]);
    git(root, &["config", "user.name", "t"]);
    let (both, red) = (
        "touches: rust/other\nblocking: yes\nbugfix: yes\n",
        "two tests of rust/rest/src/find.rs are red",
    );
    task(root, "S1", red, both);
    task(root, "S2", red, "bugfix: yes\n");
    task(root, "S3", red, "blocking: yes\n");
    task(root, "F77.T04", red, both);
    git(root, &["update-ref", STAGING, "HEAD"]);
    let open = open(root);
    let mut names: Vec<&str> = open.iter().map(|f| f.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["77 T04", "S1"]);
    for f in &open {
        assert!(f.names("rust/rest"), "{}", f.title);
        for other in ["rust/other", "rust/re", "rest"] {
            assert!(!f.names(other), "{other}: {}", f.title);
        }
    }
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_suite_and_a_crate_are_named_whole_whatever_stands_beside_them() {
    let of = |title: &str| Filed {
        name: String::new(),
        title: title.to_owned(),
    };
    assert!(of("the suite of scripts/l7r-gate.sh, red").names("l7r-gate.sh"));
    assert!(of("l7r-gate.sh is red").names("l7r-gate.sh"));
    assert!(of("(rust/lane) is red in rust/lane.").names("rust/lane"));
    assert!(!of("rust/lane_tier is red").names("rust/lane"));
}
