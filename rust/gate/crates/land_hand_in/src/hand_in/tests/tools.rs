// Whose tools judge the first pass. A batch tree's own, where the lane asks it of the head start it makes: never the coordinator's,
// which hold checks that `develop` or `staging` has gained since the batch was cut, and would refuse the work for faults the batch
// never had to answer. A task's hand-in is judged by the hand-in's tools.

use std::ffi::OsStr;
use std::path::Path;

use super::super::land_for;
use super::Asked;
use crate::TOOL_PINS;

fn asked<'a>(tree: &'a Path, kind: &'a str) -> Asked<'a> {
    Asked {
        tree,
        base: "HEAD",
        feature: "9001",
        tasks: &[],
        note: "r1: the fix",
        message: "r1: the fix",
        kind,
        staged: false,
    }
}

// The variables a command of `land` is told to drop.
fn dropped(land: &crate::Land) -> Vec<String> {
    let c = land.command(&["true"]);
    c.get_envs()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn the_lane_s_pass_runs_the_batch_tree_s_own_tools_and_inherits_no_pin() {
    let land = crate::Land::own_tools(Path::new("/batch/tree"));
    assert_eq!(land.scripts, Path::new("/batch/tree/scripts"));
    assert_eq!(dropped(&land), pins());
    // the push's table run through the tree's own launcher
    assert_eq!(land.gate(), "/batch/tree/scripts/gates/l7r-gate.sh");
}

#[test]
fn a_task_s_first_pass_keeps_the_hand_in_s_tools() {
    let tree = Path::new("/batch/tree");
    let land = land_for(&asked(tree, ""), ("/coordinator", ""));
    assert_eq!(land.scripts, Path::new("/coordinator/scripts"));
    // run by hand with no launcher: the tree's own
    let bare = land_for(&asked(tree, ""), ("", ""));
    assert_eq!(bare.scripts, tree.join("scripts"));
    assert!(dropped(&land).is_empty());
    // an export still reaches a command of the tree's own tools
    let own = crate::Land::own_tools(tree);
    own.export("L7R_GATE_FRESH", "/kept");
    let c = own.command(&["true"]);
    let fresh = c
        .get_envs()
        .find(|(k, _)| *k == OsStr::new("L7R_GATE_FRESH"));
    assert_eq!(
        fresh,
        Some((OsStr::new("L7R_GATE_FRESH"), Some(OsStr::new("/kept"))))
    );
}

// [`TOOL_PINS`] in the order a command lists its variables.
fn pins() -> Vec<String> {
    let mut all: Vec<String> = TOOL_PINS.iter().map(|k| (*k).to_owned()).collect();
    all.sort();
    all
}
