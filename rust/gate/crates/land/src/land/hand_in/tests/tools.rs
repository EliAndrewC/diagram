// A batch's fix-up judged by the batch's own tools (477 T85): its first pass runs the tree's `scripts/` and the tree's own tool
// build, never the hand-in process's (the coordinator's, at develop's or staging's checks) - lane-265's fix-up r324 was refused by
// a `check-measurement-doc` develop had gained since the batch was cut, 241 problems in a batch that carried no such check.

use std::ffi::OsStr;
use std::path::Path;

use l7r_queue::builder_queue::repairs;

use super::super::land_for;
use super::Asked;
use crate::land::TOOL_PINS;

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
fn dropped(land: &crate::land::Land) -> Vec<String> {
    let c = land.command(&["true"]);
    c.get_envs()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn a_fix_up_s_first_pass_runs_the_batch_tree_s_own_tools_and_inherits_no_pin() {
    let tree = Path::new("/batch/tree");
    let land = land_for(&asked(tree, repairs::FIXUP), "/coordinator");
    assert_eq!(land.scripts, tree.join("scripts"));
    assert_eq!(dropped(&land), pins());
    // the push's table run through the tree's own launcher
    assert_eq!(land.gate(), "/batch/tree/scripts/gates/l7r-gate.sh");
    // the lane's own pass of its head start judges the same way
    let own = crate::land::Land::own_tools(tree);
    assert_eq!(dropped(&own), pins());
}

#[test]
fn a_task_s_first_pass_keeps_the_hand_in_s_tools() {
    let tree = Path::new("/batch/tree");
    let land = land_for(&asked(tree, ""), "/coordinator");
    assert_eq!(land.scripts, Path::new("/coordinator/scripts"));
    // run by hand with no launcher: the tree's own
    let bare = land_for(&asked(tree, ""), "");
    assert_eq!(bare.scripts, tree.join("scripts"));
    assert!(dropped(&land).is_empty());
    // an export still reaches a command of the tree's own tools
    let own = crate::land::Land::own_tools(tree);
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
