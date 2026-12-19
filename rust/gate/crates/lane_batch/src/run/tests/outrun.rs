// THE RUNNER IS THE BUILD OF THE TREE IT SERVES (461 T153), at a resume: the tree is brought, its tool built and that build's id
// compared with the runner's own; a runner whose tree's tool moved resumes no batch. What the compare reads is tested in
// `built/tests.rs`, what the step does with it in `run/form/step/tests.rs` (491 T08).

use super::*;

// The stand-in launcher of the lane's tree: it prints its binary, `<common>/tool`, whose build's id the test writes beside it
// (`tool.build.json`, out of the reset's reach).
const STAMPED: &str = "#!/bin/sh\n\
c=$(git -C \"$(dirname \"$0\")\" rev-parse --path-format=absolute --git-common-dir)\n\
echo \"$c/tool\"\n";

const OLD: &str = r#"{"commit": "aaaaaaaaaaaa1111", "dirty": {}}"#;

pub(super) fn old(k: &str) -> Option<String> {
    (k == "L7R_GATE_BUILD").then(|| OLD.to_owned())
}

// The world with [`STAMPED`] landed as its launcher and the tree's tool's id `stamp`.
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
