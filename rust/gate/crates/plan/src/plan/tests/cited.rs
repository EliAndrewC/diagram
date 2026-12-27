// A TICK ASKS ITS OWN SECTION AND WHAT IT CITES, NEVER THE REST OF THE PLAN. Under review-tier builder each builder's review clears its own
// section alone, so the feature's other blocks - the preamble, its summary, another task's section - stay owed while builders write in
// parallel, and a tick that asked them would be refused though its own section is CLEAR.

use l7r_gate_core::ci::fixtures::{plan_files, relist, task_files, whole_plan};
use std::path::PathBuf;

use super::super::status::{blocks_judged, owed_for};
use super::super::tick_gate;
use super::{current, feature_at, git, repo, run, write_json};

const T05: &str = "- the bath 10 x 8 ft (GUESS)";

// A feature reviewed CLEAR whole - its preamble holding D1, a summary, the ticked T04, the open T05 and T06 - whose T05 section reads
// `t05`; then every block but T05's edited past a typo, nobody's review since.
fn edited(t05: &str) -> (l7r_os::tempdir::TempDir, PathBuf) {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    let plan = format!("# plan\n\n**D1 - a decision.** Each tub by a door.\n\n## Summary\n\n- the baths of one house\n\n## T04 the drain\n\n- one drain a tub\n\n## T05 the bath\n\n{t05}\n\n## T06 the wells\n\n- a well by the kitchen\n");
    let dir = feature_at(&root, Some(&plan), None, "375-x");
    let boxes = "# Tasks\n\n- [x] T04 the drain\n- [ ] T05 the bath\n- [ ] T06 the wells\n";
    task_files(&dir, boxes);
    plan_files(&dir, &plan);
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &whole_plan(&dir)));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "the plan as reviewed"]);
    let changed = plan
        .replace(
            "Each tub by a door.",
            "Each tub by a door, and a drain beside it.",
        )
        .replace(
            "- the baths of one house",
            "- the baths and wash-houses of one compound",
        )
        .replace("- one drain a tub", "- two drains a tub, one to the garden")
        .replace(
            "- a well by the kitchen",
            "- a well by the kitchen, its depth to be measured",
        );
    plan_files(&dir, changed);
    (root, dir)
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn a_tick_asks_its_own_section_and_what_it_cites_never_the_rest_of_the_plan() {
    // T05 cites nothing: the stale preamble, summary, ticked T04 and open T06 refuse nothing and are not spoken of
    let (root, dir) = edited(T05);
    let quiet = (true, String::new());
    assert_eq!(tick_gate(&dir, &root, None, "T05"), quiet);
    // ...nor is T06's once it is ticked
    relist(&dir, "- [ ] T06", "- [x] T06");
    assert_eq!(tick_gate(&dir, &root, None, "T05"), quiet);
    relist(&dir, "- [x] T06", "- [ ] T06");
    // T06's own section still holds its own tick, and T05's own edit holds T05's
    let (ok, why) = tick_gate(&dir, &root, None, "T06");
    assert!(
        !ok && why.contains("## T06 the wells") && !why.contains("preamble"),
        "{why}"
    );
    let plan = whole_plan(&dir);
    plan_files(
        &dir,
        plan.replace(T05, "- the bath 30 x 20 ft with a second tub"),
    );
    let (ok, why) = tick_gate(&dir, &root, None, "T05");
    assert!(
        !ok && why.contains("## T05 the bath") && !why.contains("T04"),
        "{why}"
    );
    // a section that cites a ticked task's decision answers for that task's section
    let (root, dir) = edited("- the bath 10 x 8 ft (GUESS), drained as T04 decides");
    let (ok, why) = tick_gate(&dir, &root, None, "T05");
    assert!(
        !ok && why.contains("## T04 the drain") && !why.contains("Summary"),
        "{why}"
    );
    // ...and one that cites a decision outside every task's section, for the block that holds it
    let (root, dir) = edited("- the bath 10 x 8 ft (GUESS), by D1's door");
    let (ok, why) = tick_gate(&dir, &root, None, "T05");
    assert!(
        !ok && why.contains("preamble") && !why.contains("Summary"),
        "{why}"
    );
    // an open task it names (a filing, a task to land later) is that task's own tick's to ask, not this one's
    let (root, dir) = edited("- the bath 10 x 8 ft (GUESS); its well filed as T06");
    let (ok, said) = tick_gate(&dir, &root, None, "T05");
    assert!(ok && !said.contains("T06"), "{said}");
}

// Would catch a tick that judges the whole plan to answer for one section: every open standalone task's section stands in one plan (S2101).
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn a_tick_judges_the_blocks_it_answers_for_and_no_other() {
    let judged_for = |t05: &str| {
        let (_root, dir) = edited(t05);
        let before = blocks_judged();
        let held = owed_for(&dir, &["T05"]);
        (blocks_judged() - before, held.is_some())
    };
    assert_eq!(judged_for(T05), (1, false));
    // ...and with the ticked T04's section, which it cites
    let citing = "- the bath 10 x 8 ft (GUESS), drained as T04 decides";
    assert_eq!(judged_for(citing), (2, true));
}
