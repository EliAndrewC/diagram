//! 461 T136, plan D21 step 3's rule (iv): the repair's hand-in whose plan section is the ejected change's, unchanged, owes its review
//! again - on a scratch repository, the pool's and the lane's logs in its git directory.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::tempdir::TempDir;

use super::{refusal, unchanged};
use crate::land::hand_in::Asked;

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

#[test]
fn a_repair_handed_in_with_the_ejected_change_s_section_unchanged_is_refused() {
    let dir = TempDir::new("review-again");
    let root = dir.join("r");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    put(&root, "specs/9001-x/plan.md", PLAN);
    put(&root, "specs/9001-x/tasks.md", "- [ ] T03 the task\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T03: the change"]);
    let change = git(&root, &["rev-parse", "HEAD"]);
    let d = root.join("specs/9001-x");
    let tasks = vec!["T03".to_owned()];
    let common = root.join(".git");
    // no lane log, or the builder's tier not asked: nothing
    assert_eq!(refusal(&asked(&root, &tasks), &d, true), None);
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T03\", \"commit\": \"{change}\", \"handed_in\": true}}\n");
    std::fs::write(common.join(l7r_shared::builder_queue::LOG), done).unwrap();
    let eject =
        serde_json::json!({"batch": "check-1", "change": change, "repair": "r5", "why": "red"});
    l7r_shared::lane_log::write::append(&common, "2026-11-28T00:00:00Z", "eject", &eject).unwrap();
    assert_eq!(refusal(&asked(&root, &tasks), &d, false), None);
    let why =
        refusal(&asked(&root, &tasks), &d, true).expect("the section is the ejected change's");
    let short = &change[..10];
    assert!(
        why.starts_with(&format!(
            "T03's plan section is the ejected change {short}'s, unchanged (repair r5)"
        )),
        "{why}"
    );
    // the section rewritten for the repair passes; another task's is not asked
    put(
        &root,
        "specs/9001-x/plan.md",
        &PLAN.replace("ejected code's", "repair's"),
    );
    assert_eq!(refusal(&asked(&root, &tasks), &d, true), None);
    put(&root, "specs/9001-x/plan.md", PLAN);
    let other = vec!["T04".to_owned()];
    assert_eq!(refusal(&asked(&root, &other), &d, true), None);
}
