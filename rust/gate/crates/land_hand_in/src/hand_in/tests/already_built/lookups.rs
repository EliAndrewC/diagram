// A task found already built that is all its feature has left but a task that only looks something up.

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::git;
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::{self, Base, Tree};

use super::super::super::super::tests::has;
use super::super::commit;
use super::{last_box, ran, refused, tip, world, STAGING};

const LOOKUP: &str = "specs/open/features/9001-x/tasks/F9001.T08.md";

// [`world`] with T01 its feature's one box and T08 a lookup, on `staging`.
fn looking(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = world(tag);
    last_box(&root);
    let text = "---\nid: F9001.T08\ntitle: how long a hut ran\ntype: Research\nresearch: physical\n---\n\nWhy.\n";
    commit(&root, "T08 filed", &[(LOOKUP, text)]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    (dir, root, tree)
}

// A task found built that leaves its feature only a lookup is its last box: the lookup goes standalone in the same commit, and the feature
// closes with its report.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_last_box_beside_a_lookup_is_ticked_and_the_lookup_goes_standalone() {
    let (_dir, root, tree) = looking("built-lookup");
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(&said.stdout, "the feature's last box, its report written");
    let now = tip(&root);
    let all = git(&root, &["ls-tree", "-r", "--name-only", &now, "specs"]);
    assert!(!all.contains(LOOKUP), "{all}");
    has(&all, "specs/open/standalone-tasks/S1.md");
}

// Where another builder has the lookup, the task is withdrawn and the lookup stays, which the one line printed says.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_lookup_another_builder_has_stays_and_is_said() {
    let (_dir, root, tree) = looking("built-lookup-held");
    let common = root.join(".git");
    let mut trees = builder_pool::read_all(&common);
    trees.push(Tree {
        tree: root.join("another"),
        feature: "9001".to_owned(),
        tasks: vec!["T08".to_owned()],
        since: String::new(),
    });
    builder_pool::write(&common, &trees).unwrap();
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    has(
        &said.stdout,
        "9001-x stays open: all it has left only looks something up, and a builder has T8",
    );
    assert_eq!(said.stdout.lines().count(), 1, "{}", said.stdout);
    let all = git(
        &root,
        &["ls-tree", "-r", "--name-only", &tip(&root), "specs"],
    );
    has(&all, LOOKUP);
}

// A move that is refused, here for a task map that does not read, does nothing: `staging` unmoved and the tree still held.
// Asserts FEATURE_CLOSES_WITH_REPORT.lookup_let_go.
#[test]
fn a_move_that_is_refused_leaves_nothing_done() {
    let (_dir, root, tree) = looking("built-lookup-refused");
    commit(&root, "a map", &[("specs/task-map.tsv", "no map line\n")]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    let why = "builder-done: refused - nothing done: 9001's last open tasks only look something up, and could not be made standalone:\ntask-move: refused, nothing written - ";
    refused(&root, &tree, &said, why, (&was, &head));
}
