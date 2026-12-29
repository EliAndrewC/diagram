// THE DISPATCHING TREE'S PLAN: a builder's plan review counts its rounds from the plan and review file of the tree it dispatches
// from, not from the coordinator's tree, which its session's clone resolves to.

use serde_json::{json, Value};

use super::tests::{plain, world};
use super::verdict;

// A repair's section stands uncommitted in its builder's pool tree. The coordinator's plan holds no such heading, and counted
// there the repair's first review would be held for its task's settled rounds. The dispatch's `cwd` names the builder's tree, and
// that tree's feature directory is the one counted.
#[test]
fn a_builder_s_repair_section_is_read_from_its_own_tree() {
    let clone = world("treeclone");
    let pool = world("treepool");
    let r = |v: &str, b: &[&str]| json!({"verdict": v, "blocks": b});
    let own = ["### T76 (the task)", "### T76 Approach (checklist part A)"];
    let settled: Vec<Value> = vec![r("CLEAR", &own); 4];
    let doc = json!({ "block_reviews": settled }).to_string();
    for d in [&*clone, &*pool] {
        karo_records::features::testkit::review(&d.join("specs/open/features/301-x"), &doc);
    }
    let rep = "### T76 repair r560 (integrate: five paths in conflict)";
    std::fs::write(
        pool.join("specs/open/features/301-x/plan.md"),
        format!("# Plan\n\n{rep}\n\nThe merge.\n"),
    )
    .unwrap();
    let prompt = "MODE 4: PLAN REVIEW of 2 changed block(s) of feature 301-x's plan, on their bundle: read /tmp/karo-check/plan-301-x-blocks-T76-0123abcd/MANIFEST.md";
    let input = |cwd: &std::path::Path| json!({"session_id": "t", "cwd": cwd.join("specs").to_string_lossy(), "transcript_path": "", "tool_input": {"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"}});
    let c = plain(&clone);
    let at = |cwd: &std::path::Path| {
        verdict(&input(cwd), "Agent", &clone.to_string_lossy(), &c)
            .unwrap()
            .rule
    };
    // from the builder's tree: its repair's first round, nothing held
    assert_eq!(at(&pool), "other-mode");
    // From the coordinator's own tree, which holds no repair: T76's four rounds hold the fifth.
    assert_eq!(at(&clone), "plan-round-cap");
    // a tree without the feature's directory: the clone's is counted
    std::fs::remove_dir_all(pool.join("specs/open/features/301-x")).unwrap();
    assert_eq!(at(&pool), "plan-round-cap");
}

// A builder that runs as a subagent dispatches with the coordinator's tree as its `cwd`, while the repair's section stands
// uncommitted in its pool tree. The MANIFEST of the review's bundle names the tree it was built from, and that tree's plan is the
// one counted.
#[test]
fn a_repair_section_is_read_from_the_tree_its_bundle_was_built_from() {
    let coordinator = world("bundlecoord");
    let pool = world("bundlepool");
    let r = |b: &str| json!({"verdict": "CLEAR", "blocks": [b]});
    let task = "### T40 (the crate split)";
    let first = "### T40 repair r635 (main's r633 and T40's split)";
    let second = "### T40 repair r637 (main's r636 and T40's split)";
    let write = |d: &std::path::Path, rows: &[Value], plan: &str| {
        let dir = d.join("specs/open/features/301-x");
        let doc = json!({ "block_reviews": rows }).to_string();
        karo_records::features::testkit::review(&dir, doc);
        std::fs::write(dir.join("plan.md"), format!("# Plan\n\n{plan}")).unwrap();
    };
    let settled = [r(task), r(task), r(task), r(first)];
    let repaired = format!("{first}\n\nx\n\n{second}\n\ny\n");
    write(&coordinator, &settled, &format!("{task}\n\nx\n"));
    write(&pool, &settled, &repaired);
    let bundle = pool.join("plan-301-x-blocks-T40-0123abcd");
    std::fs::create_dir_all(&bundle).unwrap();
    let built = |tree: &std::path::Path| {
        let text = format!("# Plan review bundle\n\nBuilt from the tree `{}`: record the verdict there, by the command below (451 T257).\n", tree.display());
        std::fs::write(bundle.join("MANIFEST.md"), text).unwrap();
    };
    built(&pool);
    let prompt = format!("MODE 4: PLAN REVIEW of 2 changed block(s) of feature 301-x's plan (feature 375 FR-043), on their bundle: read {}/MANIFEST.md and the files beside it", bundle.display());
    let input = json!({"session_id": "t", "cwd": coordinator.to_string_lossy(), "transcript_path": "", "tool_input": {"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"}});
    let c = plain(&coordinator);
    let ruled = || {
        verdict(&input, "Agent", &coordinator.to_string_lossy(), &c)
            .unwrap()
            .rule
    };
    // the repair's first round: T40's and r635's are none of its
    assert_eq!(ruled(), "other-mode");
    // its own four rounds, recorded in that tree alone, hold its fifth
    let rows = [
        r(task),
        r(first),
        r(second),
        r(second),
        r(second),
        r(second),
    ];
    write(&pool, &rows, &repaired);
    assert_eq!(ruled(), "plan-round-cap");
    // A bundle whose tree is gone: the dispatching tree's plan is counted.
    built(&pool.join("gone"));
    assert_eq!(ruled(), "plan-round-cap");
    write(&coordinator, &settled, &repaired);
    assert_eq!(ruled(), "other-mode");
}

// A spec named, and standing, in the new layout of `specs/` is its feature's, its rounds counted alike.
#[test]
fn a_spec_of_the_new_layout_is_its_feature_s() {
    // Asserts LATER_ROUND_READS_DIFF.snapshot_base.
    let d = world("moved-layout");
    let c = plain(&d);
    std::fs::create_dir_all(d.join("specs/open/features")).unwrap();
    let to = "specs/open/features/301-x";
    std::fs::rename(d.join("specs/open/features/301-x"), d.join(to)).unwrap();
    let prompt = format!("MODE 2: review {to}/spec.md");
    let o = super::tests::spec(&prompt, &d, &c);
    assert_ne!(o.rule, "no-feature");
    let _ = super::tests::passed(o);
    assert!(super::tests::round_file(&d, "301-x").exists());
}

// Catches the cap counting the checked-in file, which no verdict is written to any more, where the feature's record stands outside git.
#[test]
fn the_rounds_are_counted_from_the_record_outside_git() {
    let d = world("planoutside");
    let dir = d.join("specs/open/features/301-x");
    let r = json!({"verdict": "BLOCKED", "blocks": ["### T14 D"]});
    let one = json!({ "block_reviews": [r] }).to_string();
    karo_records::features::testkit::review(&dir, one);
    assert_eq!(super::plan_rounds(&dir, "T14"), 1);
    let own = karo_records::features::review_record::path(&dir);
    assert!(own.starts_with(d.join(".git")), "{own:?}");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, json!({ "block_reviews": [r, r] }).to_string()).unwrap();
    assert_eq!(super::plan_rounds(&dir, "T14"), 2);
    let prompt = "MODE 4: PLAN REVIEW of 1 changed block(s) of feature 301-x's plan, T14";
    let input = json!({"session_id": "t", "cwd": d.to_string_lossy(), "transcript_path": "", "tool_input": {"subagent_type": "spec-fidelity", "prompt": prompt, "description": "x"}});
    let active = format!("[\"{}\", \"T14\"]", dir.display());
    let c = super::tests::ctx(&d, super::tests::NO_STALE, &active);
    let four = json!({ "block_reviews": [r, r, r, r] }).to_string();
    std::fs::write(&own, four).unwrap();
    let held = verdict(&input, "Agent", &d.to_string_lossy(), &c).unwrap();
    assert_eq!(held.rule, "plan-round-cap");
}
