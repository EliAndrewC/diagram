// Which of the paths a failing test's message names are units, in a repository that holds one, deleted one and never held a third.

use std::path::Path;

use karo_gate_core::ci::fixtures::{commit, git, no_repo, repo};

use crate::attribute::reds;
use crate::place::Place;

// A failing test of the tool that reads paths, its message naming the test's made-up values beside two of the tree's files.
const MIXED: &str = "\
thread 'tests::a_file_is_code' panicked at gate/crates/x/src/tests.rs:9:5:
assertion `left == right` failed: docs/held.md
  left: [\"specs/999-x/plan.md\", \"rust/c/src/lib.rs\", \"docs/gone.md\"]
 right: []
note: run with `RUST_BACKTRACE=1`
";

// The files [`MIXED`]'s message is read to name in `tree`.
fn named(tree: &Path) -> Vec<String> {
    reds(&[], ("", ""), &Place::read(tree, &[]), MIXED)
        .into_iter()
        .filter_map(|r| Some(r.unit.split_once(" named by ")?.0.to_owned()))
        .collect()
}

// Catches a repair's brief that lists a test's made-up path as red (r725) or names its crate, `rust/c`, in `CRATE=` (r720), and a
// file a change deleted lost with them, so that the change that broke the check is no longer named.
#[test]
fn a_made_up_path_is_no_unit_and_a_held_or_deleted_file_is() {
    let t = repo("lane-named");
    commit(t.path(), "docs/held.md", "a\n");
    commit(t.path(), "docs/gone.md", "b\n");
    git(t.path(), &["rm", "-q", "docs/gone.md"]);
    git(t.path(), &["commit", "-q", "-m", "gone"]);
    assert_eq!(named(t.path()), ["docs/held.md", "docs/gone.md"]);
}

// Catches a true path dropped where git cannot say what the tree held.
#[test]
fn every_path_is_a_unit_where_git_cannot_say() {
    let t = no_repo("lane-named-none");
    let all = [
        "docs/held.md",
        "specs/999-x/plan.md",
        "rust/c/src/lib.rs",
        "docs/gone.md",
    ];
    assert_eq!(named(t.path()), all);
}
