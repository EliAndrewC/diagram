// A hand-in confirms the builder's green and tests nothing itself: with none it is refused at once, `staging` where it stood and the
// tree still held; with one of what the tree holds, a task filed since aside, its work goes on to `staging`. A hand-in that tested
// would build again, for many minutes, what its builder has tested already. The ledger row it writes after that green names a decision, whose list holds it.

use std::path::Path;
use std::process::Command;

use karo_gate_core::ci::fixtures::{git, put};

use super::{World, STAGING, WORK};

const WRITER: &str = "scripts/gates/builder-green.sh";

#[test]
fn a_hand_in_with_no_green_of_its_work_is_refused_and_one_with_it_goes_to_staging() {
    let w = World::new("flow-hand-in-green");
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(WRITER);
    karo_gate_core::write_executable(
        &w.tree.join(WRITER),
        &std::fs::read_to_string(script).unwrap(),
    );
    // the work adds a decision, its list written as the builder's checks write it, and the decision's own review, traced to T01, names it in
    // its ledger row
    put(&w.tree, "docs/process/FLOW_RULE/CLAUDE.md", "the summary\n");
    put(&w.tree, "docs/process/FLOW_RULE/why.md", "Why.\n");
    karo_gate_process_checks::checks::process_idents::regenerate_refs(&w.tree, &["FLOW_RULE"])
        .unwrap();
    let pass = serde_json::json!({"date": "2026-12-13", "check": "process-format", "agent": "flow-format",
        "subject": "Review of FLOW_RULE - feature 900-flow, task T01", "segment": 0, "wall": "5 s",
        "tokens": "1k in (0k cached) / 0.5k out"});
    put(&w.common, "check-passes.jsonl", &format!("{pass}\n"));
    let was = w.tip(STAGING);
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}", said.stdout);
    let why = "no green make builder-checks stands for exactly what this tree holds";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    assert!(w.tree.join(WORK).is_file());
    // the builder runs its checks, whose recipe keeps their green
    let green = |args: &[&str]| {
        let mut cmd = Command::new(w.tree.join(WRITER));
        let out = cmd.args(args).current_dir(&w.tree).output().unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    green(&["record", &green(&["tree"])]);
    // a task it files after that green asks no second run
    let filed = "specs/open/standalone-tasks/S7.md";
    put(&w.tree, filed, "---\nid: S7\ntitle: a find\n---\n\nleft\n");
    let said = w.hand_in();
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tip = w.tip(STAGING);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{tip}^")]), was);
    assert!(git(&w.root, &["show", &format!("{tip}:{filed}")]).contains("left"));
    // Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
    let rows = w.ledger_at(&tip);
    assert!(rows.contains("FLOW_RULE"), "{rows}");
    let list = format!("{tip}:docs/process/FLOW_RULE/refs.json");
    let list = git(&w.root, &["show", &list]);
    assert!(list.contains(karo_records::ledger::folder::DIR), "{list}");
}
