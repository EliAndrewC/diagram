// A TASK NAMED BY ITS OLD REFERENCE AFTER A MOVE: feature 900 closed by the real `make task-move` (`task_move::cli`) into its successor 901
// and its directory removed. Its T01, named `F=900 T=T01` throughout as a brief written before the move names it, is started, handed in,
// promoted, landed and pushed by the make targets' own functions, each given its arguments as the binary gives them - read through the task
// map (`features::moved::resolve_args`, the binary's `moved_args.rs`). At review-tier `builder` its CLEAR plan review, carried by the move
// under the new section's digest, is found by the hand-in's tick and by the push's plan gate (`plan push`, asked in process), and the
// review's pass, logged before the move under the old slug, is the hand-in's own row by the ledger's `left.rs` reader - so the push's
// `ledger-owed --refuse` finds nothing owed.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use karo_os::plan_text::task_sections;
use karo_records::features::moved;
use karo_text::builder_pool;

use super::{handed, World, DEVELOP, SPEC, STAGING, WORK};

// The successor, its own one task open.
const TO: &str = "specs/open/features/901-flow-2";
// Where the move leaves 900, its last open task gone from it.
const CLOSED: &str = "specs/closed/features/900-flow";
const TO_TASKS: [&str; 1] = ["T01 [kind: mechanism/tooling] the successor's own task"];

const TO_PLAN: &str = "# Plan - feature 901, the flow's successor\n\n## Task sections\n";

const PLAN: &str = "# Plan - feature 900, the flow test's feature\n\n## Task sections\n";
// 900 T01's section, in its own file, the plan review CLEAR for it before the move.
const SECTION: &str = "### T01 (the flow's first task)\n\n- **Approach**: the flow's work, reviewed before the move.\n";

// The review's pass as the guards logged it at the agent's return, before the move: naming the old slug and task.
const SUBJECT: &str =
    "MODE 4: PLAN REVIEW of one task's section - feature 900-flow, task T01 (the flow's first task)";

// `make task-move F=900 TO=901`, where 900 is kept a task of its own file ([`FILE`]) moved with its T01, filed onto `staging` as `make file-staged` files it, 900's directory then removed where `removed` (kept,
// its old boxes stand ticked `Withdrawn`, as the move's own push has them); the pool tree brought to that tip. Returns 900 T01's new
// (feature, task) and the commit before the move.
fn moved_onto_staging(w: &World, removed: bool) -> (String, String, String) {
    let by = karo_lane::tiers::By {
        why: "the flow test asks the plan review",
        who: "t",
        utc: "2026-12-18T00:00:00Z",
    };
    let clone = karo_lane_facts::knobs::clone_of(&w.common);
    karo_lane::tiers::set(&clone, karo_lane_facts::knobs::REVIEW_TIER, "builder", by).unwrap();
    let moving = w.root.parent().unwrap().join("moving");
    let at = moving.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    put(&moving, &format!("{SPEC}/plan.md"), PLAN);
    karo_gate_core::ci::fixtures::task_text(&moving, SPEC, "T01", SECTION);
    if !removed {
        put(&moving, &format!("{SPEC}/tasks/F900.T07.md"), FILE);
    }
    let plan = karo_records::features::archive::plan_parts::full(&moving.join(SPEC));
    let reviews: serde_json::Map<String, serde_json::Value> = task_sections(&plan)
        .into_iter()
        .map(|(task, text)| {
            let sha = karo_base::sha256::hex(text.as_bytes());
            let review = serde_json::json!({"section_sha256": sha, "verdict": "CLEAR", "reviewed": "2026-12-18"});
            (task, review)
        })
        .collect();
    // T01's process rule judged as well, by its answers, which are none: the move carries the verdict, and the hand-in asks for no other
    let rule = serde_json::json!({"answers_sha256": karo_base::sha256::hex(b"\n"), "declared": "rule-check", "verdict": "CLEAR", "reviewed": "2026-12-28"});
    let record = serde_json::json!({"feature": "900-flow", "tasks": reviews, "process_rules": {"T01": rule}});
    karo_records::features::testkit::review(&moving.join(SPEC), record.to_string());
    put(&moving, &format!("{TO}/spec.md"), "# Feature 901\n\n**Status**: Draft\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n");
    karo_gate_core::ci::fixtures::tasks(&moving, TO, &TO_TASKS);
    put(&moving, &format!("{TO}/plan.md"), TO_PLAN);
    // its blocks reviewed CLEAR, as a successor's are before a move goes into it
    let blocks: serde_json::Map<String, serde_json::Value> = karo_os::plan_text::blocks(TO_PLAN)
        .into_iter()
        .map(|(key, body, _)| {
            let sha = karo_base::sha256::hex(body.as_bytes());
            (
                key,
                serde_json::json!({"sha256": sha, "verdict": "CLEAR", "reviewed": "2026-12-18"}),
            )
        })
        .collect();
    let record = serde_json::json!({"feature": "901-flow-2", "tasks": {}, "blocks": blocks});
    karo_records::features::testkit::review(&moving.join(TO), record.to_string());
    // the two features as they stood before the move, their plans reviewed: what the push asks is what the move and the hand-in
    // changed
    git(&moving, &["add", "-A"]);
    git(&moving, &["commit", "-qm", "900 and 901 as they stood"]);
    let said = karo_gate_task_add::task_add::task_move::cli(
        &["900".to_owned(), "901".to_owned()],
        &moving,
    );
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    if removed {
        std::fs::remove_dir_all(moving.join(CLOSED)).unwrap();
    }
    git(&moving, &["add", "-A"]);
    git(
        &moving,
        &[
            "commit",
            "-qm",
            "900: closed, its open tasks moved into 901 (make task-move)",
        ],
    );
    let before = git(&moving, &["rev-parse", "HEAD^"]);
    let tip = git(&moving, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    git(&w.root, &["worktree", "remove", "--force", &at]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let (feature, task) =
        moved::resolve_args(&w.tree, "900", "T01").expect("900 T01 is in the map");
    (feature, task, before)
}

// The pool tree taken for `F=900 T=T01`, read through the map as `builder-tree take` is (`moved_args.rs`): its registry entry.
fn taken(w: &World, feature: &str, task: &str) {
    let mut trees = builder_pool::read_all(&w.common);
    for t in &mut trees {
        if t.tree == w.tree {
            feature.clone_into(&mut t.feature);
            t.tasks = vec![task.to_owned()];
        }
    }
    builder_pool::write(&w.common, &trees).unwrap();
}

// A command's (feature, task) words as the binary hands them on for `F=900 T=T01`.
fn by_old(root: &Path) -> (String, String) {
    moved::resolve_args(root, "900", "T01").unwrap()
}

// 900 T01 moved, 900's directory `removed` or kept, its file open in 901 under its new id: its new (feature, task) and the commit before the
// move.
fn moved_box(w: &World, removed: bool) -> (String, String, String) {
    let (feature, task, before) = moved_onto_staging(w, removed);
    assert_eq!(feature, "901");
    let own = w
        .tree
        .join(karo_gate_core::ci::fixtures::task_file(TO, &task));
    let text = std::fs::read_to_string(own).unwrap();
    assert!(text.contains("moved-from: F900.T01"), "{text}");
    assert!(!w.tree.join(SPEC).exists());
    assert_eq!(w.tree.join(CLOSED).exists(), !removed);
    (feature, task, before)
}

// 900's own file of a task, reviewed as [`PLAN`] is.
const FILE: &str = "---\nid: F900.T07\ntitle: a task of one file\ntype: Lane\nkind: mechanism/tooling\nwaits-on: F900.T01\n---\n\nReviewed before the move.\n";

// The push's plan gate over what `tree` holds since `before`: no task held for its review.
fn gate_passes(tree: &Path, before: &str) {
    let range = format!("{before}...HEAD");
    let gate = karo_gate_plan::plan::cli(&["push".to_owned(), range], tree);
    assert_eq!(gate.code, 0, "{}\n{}", gate.stdout, gate.stderr);
}

// The whole road of 900 T01 by its old reference, the move's commit pushed with it.
#[test]
fn a_moved_task_named_by_its_old_reference_is_started_handed_in_landed_and_pushed() {
    let w = World::new("flow-moved");
    let (feature, task, before) = moved_box(&w, true);
    taken(&w, &feature, &task);
    // started by its old reference
    let (f, t) = by_old(&w.tree);
    let started = karo_gate_task_tick::task_start::cli(&[f.clone(), t.clone()], &w.tree);
    assert_eq!(started.code, 0, "{}\n{}", started.stdout, started.stderr);
    // the review's pass, logged before the move under the old slug
    let pass = serde_json::json!({"date": "2026-12-18", "check": "spec-fidelity", "agent": "flow-moved",
        "subject": SUBJECT, "segment": 0, "wall": "5 s", "tokens": "1k in (0k cached) / 0.5k out"});
    put(&w.common, "check-passes.jsonl", &format!("{pass}\n"));
    // handed in by its old reference: one commit on `staging`, its box ticked in 901 with the work
    put(&w.tree, WORK, "the flow's work\n");
    let was = w.tip(STAGING);
    let msg = format!("{feature} {task}: the flow's work\n\nDecisions: none");
    let var = |name: &str| {
        if name == "MSG" {
            msg.clone()
        } else {
            String::new()
        }
    };
    handed(&karo_gate_land::hand_in_with(
        &[t.clone(), f.clone()],
        &w.tree,
        &var,
    ));
    let tip = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let tasks = karo_records::features::tasks::all_text_at(&w.root, &tip, "901");
    assert!(
        karo_records::features::tasks::archived(&tasks, &task),
        "{tasks}"
    );
    // the plan review's ledger row carried by the hand-in: the old slug's pass read as this task's own
    let ledger = w.ledger_at(&tip);
    // as the plan review's own row, its record found where the move carried it (`rows.rs`'s `Records`), and naming the task where it stands
    // now, with its kind (`rows.rs`'s `plan_place`)
    let named = format!("feature 901-flow-2, task {task} (901 {task}, mechanism/tooling)");
    let row = ledger.lines().find(|l| l.contains(&named));
    let recorded = "the plan-verdict record (make plan-verdict)";
    assert!(row.is_some_and(|r| r.contains(recorded)), "{ledger}");
    // promoted, landed and pushed (the push's ledger check inside `land_as`)
    assert!(w.promote());
    let snapshot = w.tip(DEVELOP);
    let landed = w.land_as(&feature, &task, TO);
    assert_eq!(landed.code, 0, "{}\n{}", landed.stdout, landed.stderr);
    let main = w.tip("origin/main");
    git(&w.root, &["merge-base", "--is-ancestor", &snapshot, &main]);
    // the push's plan gate over what it pushed
    gate_passes(&w.lane(), &before);
}

// The move's own push: 900's directory kept with its boxes ticked `Withdrawn ...: moved to 901 T<n>` and its T01 section still in its
// plan.md, which the push's plan gate answers for in 901, never in 900. A task of its own file goes by
// the same road. The road after the move is the case's above.
#[test]
fn a_move_that_keeps_the_closing_feature_s_directory_passes_the_push_s_plan_gate() {
    let w = World::new("flow-moved-kept");
    let (_, _, before) = moved_box(&w, false);
    gate_passes(&w.tree, &before);
    // the task of its own file is one in 901, found by its old name, and closed in 900
    let at = karo_records::features::lookup::At::Tree(&w.tree);
    let found = karo_records::features::lookup::task(at, "F900.T07").unwrap();
    assert!(found.open && found.path.starts_with(&format!("{TO}/tasks/F901.")));
    let text = std::fs::read_to_string(w.tree.join(&found.path)).unwrap();
    let (_, first) = by_old(&w.tree);
    assert!(
        text.contains(&format!("waits-on: F901.{first}\nmoved-from: F900.T07\n")),
        "{text}"
    );
    assert!(w
        .tree
        .join(CLOSED)
        .join("tasks/closed/F900.T07.md")
        .is_file());
}

// A task built under its old reference and moved with its box still open (493 T34, built as 477 T622): its builder finds `staging` holding
// the code and closes it by `ALREADY_BUILT=`, the box ticked under its new id with the old commit named and its plan section kept.
// Catches a withdrawal cut short that leaves its writes in the tree, which the next run would refuse as the builder's own change.
#[test]
fn a_task_moved_after_its_code_landed_closes_as_already_built() {
    let w = World::new("flow-moved-built");
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    put(&w.tree, WORK, "the flow's work\n");
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "900 T01: the flow's work"]);
    let code = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &code]);
    let (feature, task, _) = moved_box(&w, true);
    taken(&w, &feature, &task);
    let var = |name: &str| match name {
        "ALREADY_BUILT" => "landed before the move".to_owned(),
        _ => String::new(),
    };
    let args = [task.clone(), feature];
    // cut short once the tree stands on staging's tip with the box ticked (the commit's message cannot be written), it moves nothing and
    // leaves nothing, so the same command closes the task
    let message = karo_text::layout::own_git_dir(&w.tree).join("already-built-message");
    std::fs::create_dir(&message).unwrap();
    let was = (w.tip(STAGING), git(&w.tree, &["rev-parse", "HEAD"]));
    let cut = karo_gate_land::hand_in_with(&args, &w.tree, &var);
    assert_eq!(cut.code, 1, "{}", cut.stdout);
    let now = (w.tip(STAGING), git(&w.tree, &["rev-parse", "HEAD"]));
    assert_eq!(now, was);
    assert_eq!(git(&w.tree, &["status", "--porcelain", "-uall"]), "");
    std::fs::remove_dir(&message).unwrap();
    let said = karo_gate_land::hand_in_with(&args, &w.tree, &var);
    handed(&said);
    let kept = format!("{task} ticked, its plan section kept");
    assert!(said.stdout.contains(&kept), "{}", said.stdout);
    let tip = w.tip(STAGING);
    let tasks = karo_records::features::tasks::all_text_at(&w.root, &tip, "901");
    let box_line = format!("- [x] {task} [kind: mechanism/tooling] [moved-from: F900.T01]");
    let ticked = tasks
        .split("- [")
        .find(|b| format!("- [{b}").starts_with(&box_line));
    let named = format!("(its code: {})", &code[..10]);
    assert!(ticked.is_some_and(|b| b.contains(&named)), "{tasks}");
    let at = ["grep", "-h", "the flow's work, reviewed", &tip, "--", TO];
    assert!(!git(&w.root, &at).is_empty());
}

// One task moved each way and filed by `make file-staged`: the filing's one commit takes all of the move, the file taken out, the new one,
// the waits renamed and the map, and the task is found on `staging` under its old id.
// Catches a wait or the map left behind in the coordinator's tree, uncommitted.
#[test]
fn one_task_moved_out_and_back_is_filed_whole() {
    use karo_records::features::lookup::{task, At};
    let w = World::new("flow-moved-one");
    let c = &w.coordinator;
    put(c, &format!("{SPEC}/tasks/F900.T07.md"), FILE);
    let waits = "---\nid: S1\ntitle: one\ntype: Lane\nkind: local/tooling\nwaits-on: F900.T07\n---\n\nWhy.\n";
    put(c, "specs/open/standalone-tasks/S1.md", waits);
    git(c, &["add", "-A"]);
    let filed = |said: Reply| {
        assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
        git(c, &["commit", "-qm", "moved"]);
        w.answered();
        assert_eq!(git(c, &["status", "--porcelain", "specs"]), "");
        let said = karo_gate_land_filing::file_staged::file_committed(c, None);
        assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
        task(At::Rev(&w.root, STAGING), "F900.T07").unwrap().path
    };
    let as_it_was = Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    };
    assert_eq!(filed(as_it_was), format!("{SPEC}/tasks/F900.T07.md"));
    let one = |a: &[&str]| {
        let a: Vec<String> = a.iter().map(|w| (*w).to_owned()).collect();
        karo_gate_task_add::task_add::task_move::cli(&a, c)
    };
    let out = filed(one(&["--one", "T07", "900", "standalone"]));
    assert_eq!(out, "specs/open/standalone-tasks/S2.md");
    let shown = |path: &str| git(&w.root, &["show", &format!("{STAGING}:{path}")]);
    assert!(shown("specs/open/standalone-tasks/S1.md").contains("waits-on: S2\n"));
    let back = filed(one(&["--one", "S2", "standalone", "900"]));
    assert_eq!(back, format!("{SPEC}/tasks/F900.T08.md"));
    assert!(shown("specs/open/standalone-tasks/S1.md").contains("waits-on: F900.T08\n"));
}
