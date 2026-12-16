// THE DISPATCHING TREE'S PLAN (477 T601): a builder's plan review counts its rounds from the plan and review file of the tree it
// dispatches from, not the coordinator's tree its session's clone resolves to.

use serde_json::{json, Value};

use super::tests::{plain, world};
use super::verdict;

// 477 T601: main r560's `### T76 repair r560` stood in its builder's pool tree, uncommitted; the guard read the coordinator's plan,
// found no repair heading and counted T76's two settled rounds, so the repair's first review was held as round 3 (2026-12-16 ~04:1xZ)
// and cost a round-arbiter call. The dispatch's `cwd` names its tree; that tree's feature directory is the one counted.
#[test]
fn a_builder_s_repair_section_is_read_from_its_own_tree() {
    let clone = world("treeclone");
    let pool = world("treepool");
    let r = |v: &str, b: &[&str]| json!({"verdict": v, "blocks": b});
    let own = ["### T76 (the task)", "### T76 Approach (checklist part A)"];
    let settled: Vec<Value> = vec![r("CLEAR", &own), r("CLEAR", &own)];
    let doc = json!({ "block_reviews": settled }).to_string();
    for d in [&*clone, &*pool] {
        std::fs::write(d.join("specs/301-x/plan-review.json"), &doc).unwrap();
    }
    let rep = "### T76 repair r560 (integrate: five paths in conflict)";
    std::fs::write(
        pool.join("specs/301-x/plan.md"),
        format!("# Plan\n\n{rep}\n\nThe merge.\n"),
    )
    .unwrap();
    let prompt = "MODE 4: PLAN REVIEW of 2 changed block(s) of feature 301-x's plan, on their bundle: read /tmp/l7r-check/plan-301-x-blocks-T76-0123abcd/MANIFEST.md";
    let input = |cwd: &std::path::Path| json!({"session_id": "t", "cwd": cwd.join("specs").to_string_lossy(), "transcript_path": "", "tool_input": {"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"}});
    let c = plain(&clone);
    let at = |cwd: &std::path::Path| {
        verdict(&input(cwd), "Agent", &clone.to_string_lossy(), &c)
            .unwrap()
            .rule
    };
    // from the builder's tree: its repair's first round, nothing held
    assert_eq!(at(&pool), "other-mode");
    // from the coordinator's own tree, which holds no repair: T76's two rounds hold the third, as before
    assert_eq!(at(&clone), "plan-round-cap");
    // a tree without the feature's directory: the clone's is counted
    std::fs::remove_dir_all(pool.join("specs/301-x")).unwrap();
    assert_eq!(at(&pool), "plan-round-cap");
}
