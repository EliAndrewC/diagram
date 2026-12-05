//! THE RUNNER IS THE BUILD OF THE TREE IT SERVES (461 T153): before a batch is formed, and before an open one is resumed, the tree is
//! brought, its tool built and that build's id compared with the runner's own; a runner whose tree's tool moved forms no batch and
//! resumes none - no `batch` line, nothing carried - and one whose tree's tool will not build serves none either.

use super::*;
use crate::runner::Moved;

/// The stand-in launcher of the lane's tree: it "builds" - failing as cargo does where `<common>/build-fails` exists - and prints
/// its binary, `<common>/tool`, whose build's id the test writes beside it (`tool.build.json`, out of the reset's reach).
const STAMPED: &str = "#!/bin/sh\n\
c=$(git -C \"$(dirname \"$0\")\" rev-parse --path-format=absolute --git-common-dir)\n\
[ -e \"$c/build-fails\" ] && { echo 'error[E0425]: cannot find value `x`' >&2; exit 1; }\n\
echo \"$c/tool\"\n";

const OLD: &str = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;

pub(super) fn old(k: &str) -> Option<String> {
    (k == "L7R_GATE_BUILD").then(|| OLD.to_owned())
}

/// The world with [`STAMPED`] landed as its launcher and the tree's tool's id `stamp`.
pub(super) fn stamped(tag: &str, stamp: &str) -> World {
    let w = world(tag);
    let script = w.clone.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(&script, STAMPED);
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the launcher"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    std::fs::write(w.common.join("tool.build.json"), stamp).unwrap();
    w
}

#[test]
fn a_runner_whose_tree_s_tool_moved_forms_no_batch_and_the_tree_s_own_build_forms_and_lands_it() {
    let w = stamped(
        "lane-outrun-step",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    w.hand_in("461", "T01", "a.txt", "a\n");
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &old,
        moved: &moved,
    };
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.events(), ["rebuild", "rebuilt"]);
    assert!(w.refs().contains("461-T01"));
    let found: Moved = moved.take().unwrap();
    assert_eq!(
        found.launcher,
        w.dir.path().join("repo-land/scripts/gates/l7r-gate.sh")
    );
    assert!(found
        .why
        .contains("its build is of aaaaaaaaaa, the tree's tool now of bbbbbbbbbb"));
    // the runner that is the tree's build: the same step forms the batch and lands it
    std::fs::write(w.common.join("tool.build.json"), OLD).unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        [
            "rebuild", "rebuilt", "rebuild", "rebuilt", "batch", "carry", "run", "push", "landed",
            "owed"
        ]
    );
    assert_eq!(moved.take(), None);
}

#[test]
fn a_runner_whose_tree_s_tool_moved_resumes_no_batch_and_leaves_it_open() {
    let w = stamped(
        "lane-outrun-resume",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-1", "changes": [one]}),
    )
    .unwrap();
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &old,
        moved: &moved,
    };
    resume(&l, &open(&w), &[one.clone()]).unwrap();
    assert_eq!(w.events(), ["batch", "rebuild", "rebuilt"]);
    assert!(moved.borrow().is_some());
    assert!(w.refs().contains("461-T01"));
}

#[test]
fn a_tree_whose_tool_will_not_build_is_served_no_batch_and_the_error_names_the_build_s_words() {
    let w = stamped("lane-outrun-build-fails", OLD);
    w.hand_in("461", "T01", "a.txt", "a\n");
    std::fs::write(w.common.join("build-fails"), "").unwrap();
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &old,
        moved: &moved,
    };
    let refused = step(&l).unwrap_err();
    let kept = w.common.join("l7r-lane/tool-build.log");
    assert!(refused.contains("did not build (exit 1)"));
    assert!(refused.contains(&kept.display().to_string()));
    assert_eq!(w.events(), ["rebuild", "rebuilt"]);
    assert_eq!(
        std::fs::read_to_string(kept).unwrap(),
        "error[E0425]: cannot find value `x`\n"
    );
}
