// A repair's hand-in whose plan section is the ejected change's, unchanged, owes its review again: tested on a scratch repository,
// with the pool's and the lane's logs in its git directory.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, plan_files, put};
use l7r_os::tempdir::TempDir;

use super::super::tests::begun;
use super::{refusal, unchanged};
use crate::hand_in::Asked;

const PLAN: &str = "# Plan\n\n### T03 (the finding)\n\n- **Approach**: the ejected code's.\n\n### T04 (other)\n\nx\n";

fn asked<'a>(tree: &'a Path, tasks: &'a [String]) -> Asked<'a> {
    Asked {
        tree,
        base: "HEAD",
        feature: "9001",
        tasks,
        note: "9001 T03 repair r5",
        message: "9001 T03 repair r5",
        kind: "fix",
        staged: false,
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_section_is_unchanged_only_where_both_plans_hold_it_alike() {
    assert!(unchanged(PLAN, &format!("{PLAN}\n"), "T03"));
    assert!(!unchanged(
        &PLAN.replace("ejected code's", "repair's"),
        PLAN,
        "T03"
    ));
    assert!(!unchanged(PLAN, "# Plan\n", "T03"));
    assert!(!unchanged(PLAN, PLAN, "T09"));
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_repair_handed_in_with_the_ejected_change_s_section_unchanged_is_refused() {
    let dir = TempDir::new("review-again");
    let root = dir.join("r");
    std::fs::create_dir_all(&root).unwrap();
    begun(&root);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    l7r_gate_core::ci::fixtures::tasks(&root, "specs/open/features/9001-x", &["T03 the task"]);
    plan_files(&root.join("specs/open/features/9001-x"), PLAN);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T03: the change"]);
    let change = git(&root, &["rev-parse", "HEAD"]);
    let d = root.join("specs/open/features/9001-x");
    let tasks = vec!["T03".to_owned()];
    let common = root.join(".git");
    // no lane log, or the builder's tier not asked: nothing
    assert_eq!(refusal(&asked(&root, &tasks), &d, true), None);
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T03\", \"commit\": \"{change}\", \"handed_in\": true}}\n");
    std::fs::write(common.join(l7r_text::names::POOL_LOG), done).unwrap();
    let eject =
        serde_json::json!({"batch": "check-1", "change": change, "repair": "r5", "why": "red"});
    l7r_lane::lane_log::write::append(&common, "2026-11-28T00:00:00Z", "eject", &eject).unwrap();
    assert_eq!(refusal(&asked(&root, &tasks), &d, false), None);
    let why =
        refusal(&asked(&root, &tasks), &d, true).expect("the section is the ejected change's");
    let short = &change[..10];
    let opens =
        format!("T03's plan section is the ejected change {short}'s, unchanged (repair r5)");
    assert!(why.starts_with(&opens), "{why}");
    // the section rewritten for the repair passes; another task's is not asked
    plan_files(
        &root.join("specs/open/features/9001-x"),
        &PLAN.replace("ejected code's", "repair's"),
    );
    assert_eq!(refusal(&asked(&root, &tasks), &d, true), None);
    plan_files(&root.join("specs/open/features/9001-x"), PLAN);
    let other = vec!["T04".to_owned()];
    assert_eq!(refusal(&asked(&root, &other), &d, true), None);
}

// A repair spanning features (`9001 T01,9002:T03`, filed under 9001 once 9002's T03 was ejected) is asked about 9002's T03, by its
// ejection and its section in 9002's plan, and not about a T03 of 9001's.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_repair_spanning_features_is_asked_its_other_feature_s_section() {
    let dir = TempDir::new("review-again-spanning");
    let root = dir.join("r");
    std::fs::create_dir_all(&root).unwrap();
    begun(&root);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    l7r_gate_core::ci::fixtures::tasks(&root, "specs/open/features/9001-x", &["T01 the first"]);
    plan_files(&root.join("specs/open/features/9001-x"), "# Plan\n");
    l7r_gate_core::ci::fixtures::tasks(&root, "specs/open/features/9002-y", &["T03 the task"]);
    plan_files(&root.join("specs/open/features/9002-y"), PLAN);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9002 T03: the change"]);
    let change = git(&root, &["rev-parse", "HEAD"]);
    let common = root.join(".git");
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9002 T03\", \"commit\": \"{change}\", \"handed_in\": true}}\n");
    std::fs::write(common.join(l7r_text::names::POOL_LOG), done).unwrap();
    let eject =
        serde_json::json!({"batch": "check-1", "change": change, "repair": "r6", "why": "red"});
    l7r_lane::lane_log::write::append(&common, "2026-11-28T00:00:00Z", "eject", &eject).unwrap();
    let d = root.join("specs/open/features/9001-x");
    let tasks = vec!["T01".to_owned(), "9002:T03".to_owned()];
    let why = refusal(&asked(&root, &tasks), &d, true)
        .expect("9002 T03's section is the ejected change's");
    let opens = "T03's plan section is the ejected change";
    assert!(why.starts_with(opens), "{why}");
    // 9001's own T03 is none of the ejected change's
    let own = vec!["T03".to_owned()];
    assert_eq!(refusal(&asked(&root, &own), &d, true), None);
    // a feature with no spec directory in the tree asks nothing
    let gone = vec!["9009:T03".to_owned()];
    assert_eq!(refusal(&asked(&root, &gone), &d, true), None);
}

// A task whose procedure replaces the plan review has a stub for a section, so its repair is never asked to rewrite it. It owes the
// procedure's close-out again: that follows the hand-in, so a close-out row standing at the repair's hand-in was given to the
// ejected change's code, and is refused until dropped.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_procedure_task_s_repair_owes_its_close_out_again_not_its_section() {
    let dir = TempDir::new("review-again-procedure");
    let root = dir.join("r");
    std::fs::create_dir_all(&root).unwrap();
    begun(&root);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    l7r_gate_core::ci::fixtures::tasks(
        &root,
        "specs/open/features/9001-x",
        &["T03 [procedure: conv] convert `AN_IDENT`"],
    );
    plan_files(&root.join("specs/open/features/9001-x"), PLAN);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T03: the change"]);
    let change = git(&root, &["rev-parse", "HEAD"]);
    let common = root.join(".git");
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T03\", \"commit\": \"{change}\", \"handed_in\": true}}\n");
    std::fs::write(common.join(l7r_text::names::POOL_LOG), done).unwrap();
    let eject =
        serde_json::json!({"batch": "check-1", "change": change, "repair": "r5", "why": "red"});
    l7r_lane::lane_log::write::append(&common, "2026-11-28T00:00:00Z", "eject", &eject).unwrap();
    let d = root.join("specs/open/features/9001-x");
    let tasks = vec!["T03".to_owned()];
    // its section unchanged and no close-out recorded: the repair hands in, the tick holding it for its close-out
    assert_eq!(refusal(&asked(&root, &tasks), &d, true), None);
    // the ejected change's close-out row standing: refused, its close-out owed again
    let row = serde_json::json!({"tasks": {"T03": {"as": "procedure", "verdict": "CLEAR"}}});
    l7r_records::features::testkit::review(
        &root.join("specs/open/features/9001-x"),
        &row.to_string(),
    );
    let why = refusal(&asked(&root, &tasks), &d, true).expect("the close-out row stands");
    let opens = "T03 runs a procedure that replaces the plan review: its close-out row in ";
    assert!(why.starts_with(opens), "{why}");
    assert!(why.contains("l7r-plan-reviews/9001-x.json"), "{why}");
    assert!(why.contains("jq '.tasks.T03 = {}'"), "{why}");
}
