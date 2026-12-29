// `make arbiter-ruled` on one task's plan round records that task's blocks and its task verdict, never the whole plan's, and says
// which they were; and a batch's plan accept is applied too.

use karo_gate_core::ci::fixtures::task_files;
use serde_json::{json, Value};

use super::{clone_at, owe, python_tools, rule_file, run};

const PLAN: &str = "# p\n\n## Shared\n\nshared\n\n## T01 x\n\nbody\n\n## T02 y\n\nother\n";

// The feature's tasks, because a plan round's trigger must name a task of its feature.
const TASKS: &str = "# Tasks\n\n- [ ] T01 x\n- [ ] T02 y\n";

fn review(root: &std::path::Path) -> Value {
    serde_json::from_str(
        &karo_records::features::review_record::text(&root.join("specs/open/features/999-x"))
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn an_accept_on_one_task_s_round_names_that_task_s_blocks_and_verdict() {
    let root = clone_at("plan-task");
    python_tools(&root);
    std::fs::write(root.join("specs/open/features/999-x/plan.md"), PLAN).unwrap();
    task_files(&root.join("specs/open/features/999-x"), TASKS);
    owe(
        &root,
        &json!({"ask:999-T01-third-round": {"kind": "ask", "unit": "", "feature": "999-x", "t": 1, "review": "plan", "detail": "why"}}),
    );
    let accept = rule_file(&root, "a.json", &json!({"ruling": "accept", "why": "fine"}));
    let said = run(
        &root,
        &[
            "ruled",
            "ask:999-T01-third-round",
            &accept,
            "--as",
            "round-arbiter",
        ],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("1 plan block(s) of T01's section recorded CLEAR: ## T01 x; and T01's task verdict CLEAR"),
        "{}",
        said.stdout
    );
    let got = review(&root);
    assert_eq!(got["tasks"]["T01"]["declared"], "round-arbiter");
    assert!(got["blocks"].get("## T02 y").is_none() && got["blocks"].get("## Shared").is_none());
}

#[test]
fn a_batch_s_plan_accept_stands_as_that_review_s_verdict() {
    let root = clone_at("plan-batch");
    python_tools(&root);
    std::fs::write(root.join("specs/open/features/999-x/plan.md"), PLAN).unwrap();
    task_files(&root.join("specs/open/features/999-x"), TASKS);
    owe(
        &root,
        &json!({
            "ask:999-T02-third-round": {"kind": "ask", "unit": "", "feature": "999-x", "t": 1, "review": "plan"},
            "ask:999-T05-gone": {"kind": "ask", "unit": "", "feature": "999-x", "t": 1, "review": "plan"},
        }),
    );
    std::fs::write(
        root.join("specs/open/features/999-x/plan-done.md"),
        "# done\n\n## T05 z\n\ndone\n",
    )
    .unwrap();
    std::fs::write(
        root.join("specs/open/features/999-x/tasks-done.md"),
        "# Done\n\n- [x] T05 z\n",
    )
    .unwrap();
    let batch = rule_file(
        &root,
        "b.json",
        &json!({"ruling": "accept", "why": "fine", "triggers": ["ask:999-T02-third-round", "ask:999-T05-gone"]}),
    );
    let said = run(&root, &["ruled-batch", &batch, "--as", "round-arbiter"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("of T02's section recorded CLEAR: ## T02 y; and T02's task verdict"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout
            .contains("has its section archived to plan-done.md, none in plan.md"),
        "{}",
        said.stdout
    );
    assert_eq!(review(&root)["tasks"]["T02"]["verdict"], "CLEAR");
}

// A process-fault on the round of a section still the `make task-add` template records no verdict, and says so.
#[test]
fn a_process_fault_on_an_unwritten_section_s_round_records_no_verdict() {
    let root = clone_at("plan-stub");
    python_tools(&root);
    let [_, stub, ..] = crate::plan::template::stubs("T02");
    std::fs::write(
        root.join("specs/open/features/999-x/plan.md"),
        format!("# p\n\n{stub}"),
    )
    .unwrap();
    task_files(&root.join("specs/open/features/999-x"), TASKS);
    let trigger = "round:spec-fidelity|plan:999-x#T02@3";
    owe(
        &root,
        &json!({trigger: {"kind": "round", "unit": "spec-fidelity|plan:999-x#T02", "feature": "999-x", "t": 1}}),
    );
    let fault = rule_file(
        &root,
        "f.json",
        &json!({"ruling": "process-fault", "why": "a blank stub", "tooling_fix": "the stub rides in no bundle", "fix_minutes": 15}),
    );
    let said = run(&root, &["ruled", trigger, &fault, "--as", "round-arbiter"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let line =
        "arbiter-ruled: no verdict recorded - T02's section is still the `make task-add` template";
    assert!(said.stdout.contains(line), "{}", said.stdout);
    let path = karo_records::features::review_record::path(&root.join("specs/open/features/999-x"));
    assert!(
        !path.exists()
            || review(&root)
                .get("tasks")
                .is_none_or(|t| t.get("T02").is_none())
    );
}

// Would catch a capped review of a process rule alone that no arbiter can rule on, its rounds not found in the record; a bundle that does not
// show what they blocked on; and its accept clearing the plan's blocks, or not saying what it recorded.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped, ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn a_rule_judged_alone_is_bundled_and_ruled_by_its_own_rounds() {
    let root = clone_at("plan-rule");
    python_tools(&root);
    let dir = root.join("specs/open/features/999-x");
    std::fs::write(dir.join("plan.md"), PLAN).unwrap();
    task_files(&dir, TASKS);
    let round = |sha: &str| json!({"task": "T01", "by": "spec-fidelity", "reviewed": "2026-12-26", "answers_sha256": sha, "blocked": ["Attempts"], "alone": true, "verdict": "BLOCKED", "decisions": [{"id": "Attempts", "class": "narrowing", "ruling": "NOT LEGITIMATE", "summary": "S9 is left out", "why": "w"}]});
    let last = json!({"answers_sha256": "b", "verdict": "BLOCKED", "process_rule": []});
    let write = |rounds: &[Value]| {
        let doc = json!({"rule_rounds": rounds, "process_rules": {"T01": last}});
        karo_records::features::testkit::review(&dir, doc.to_string());
    };
    let trigger = "round:spec-fidelity|plan:999-x#T01-rule@3";
    owe(
        &root,
        &json!({trigger: {"kind": "round", "unit": "spec-fidelity|plan:999-x#T01-rule", "feature": "999-x", "t": 1, "detail": "round 3"}}),
    );
    let out = root.join("out").to_string_lossy().into_owned();
    let at = root.to_string_lossy().into_owned();
    let bundle = || run(&root, &["bundle", trigger, "--root", &at, "--out", &out]);
    write(&[round("a")]);
    let short = bundle();
    assert!(
        short
            .stderr
            .contains("holds 1 of the 2 rounds before round 3 of T01-rule"),
        "{}",
        short.stderr
    );
    write(&[round("a"), round("b")]);
    let made = bundle();
    assert!(!made.stderr.contains("of the 2 rounds"), "{}", made.stderr);
    let manifest = std::fs::read_to_string(root.join("out/MANIFEST.md")).unwrap_or(made.stderr);
    assert!(
        manifest.contains("### Round 2: BLOCKED (2026-12-26)")
            && manifest.contains("S9 is left out"),
        "{manifest}"
    );
    let accept = rule_file(
        &root,
        "a.json",
        &json!({"ruling": "accept", "why": "fine", "reviewer": "upheld"}),
    );
    let said = run(&root, &["ruled", trigger, &accept, "--as", "round-arbiter"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("the process rule of T01 recorded CLEAR")
            && !said.stdout.contains("plan block(s)"),
        "{}",
        said.stdout
    );
    let got = review(&root);
    assert_eq!(got["process_rules"]["T01"]["verdict"], "CLEAR");
    assert!(got.get("blocks").is_none() && got.get("tasks").is_none());
}

// Catches `arbiter nit` answering nothing on a plan review, its task left undecided by the fix the accept asked for (532 T78), and a
// NEW that holds OLD read as OLD left in.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn a_plan_accept_s_nit_is_recorded_at_the_fixed_words() {
    let root = clone_at("plan-nit");
    python_tools(&root);
    let plan = root.join("specs/open/features/999-x/plan.md");
    std::fs::write(&plan, PLAN).unwrap();
    task_files(&root.join("specs/open/features/999-x"), TASKS);
    let trigger = "round:spec-fidelity|plan:999-x#T01@3";
    owe(
        &root,
        &json!({trigger: {"kind": "round", "unit": "spec-fidelity|plan:999-x#T01", "feature": "999-x", "t": 1}}),
    );
    let accept = rule_file(
        &root,
        "a.json",
        &json!({"ruling": "accept", "why": "fine", "what": "say the body, not body", "reviewer": "upheld"}),
    );
    let said = run(&root, &["ruled", trigger, &accept, "--as", "round-arbiter"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // the task keeps its section in its own file, where the fix is made
    let own = root.join("specs/open/features/999-x/tasks/F999.T01.md");
    let filed = std::fs::read_to_string(&own).unwrap();
    std::fs::write(&own, filed.replacen("\nbody\n", "\nthe body\n", 1)).unwrap();
    let nit = run(&root, &["nit", trigger, "body", "the body"]);
    assert!(
        nit.code == 0
            && nit
                .stdout
                .contains("1 unit(s) answered at today's words - T01's plan verdict"),
        "{}{}",
        nit.stdout,
        nit.stderr
    );
    std::fs::write(
        &own,
        filed.replacen("\nbody\n", "\nthe body, and more\n", 1),
    )
    .unwrap();
    let more = run(&root, &["nit", trigger, "body", "the body"]);
    assert!(
        more.code == 1 && more.stderr.contains("more than the fix"),
        "{}",
        more.stderr
    );
}
