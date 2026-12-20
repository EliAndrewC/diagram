// THE RUNNER IS THE BUILD OF THE TREE IT SERVES (461 T153): the stand-in launcher and the runner's old build id the snapshot tests
// that outrun their runner build on. What the compare reads is tested in `built/tests.rs`, what the step does with it in
// `run/form/step/tests.rs` (491 T08), a resume's early return in `run/bring/tests.rs` (491 T15).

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
