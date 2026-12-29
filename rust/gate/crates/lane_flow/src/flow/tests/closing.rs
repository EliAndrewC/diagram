// A process-decision conversion handed in files its own close-out, which the scheduler offers in place of the conversion, for a light tree;
// run there, its one hand-in ticks both. Without it the conversion, still open by its bare `Leaves open:`, would be offered a second time.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use karo_queue::builder_queue::Verdict;
use karo_records::procedure::close_out;
use karo_text::builder_pool::{self, Tree};

use super::standalone::{filed_beside, files, KEY};
use super::{handed, World, FEATURE, SPEC, STAGING};

const PROCEDURE: &str = "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n";

fn hand_in(tree: &std::path::Path, task: &str, msg: &str) -> Reply {
    let var = |name: &str| match name {
        "MSG" => msg.to_owned(),
        _ => String::new(),
    };
    karo_gate_land::hand_in_with(&[task.to_owned(), FEATURE.to_owned()], tree, &var)
}

// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task.
#[test]
fn a_conversion_handed_in_is_closed_out_in_a_light_tree_and_one_hand_in_ticks_both() {
    let w = World::new("flow-closing");
    // T01 a conversion, its procedures on staging, its tree taken there
    let first = "T01 [kind: docs/tooling] [procedure: process-decision-conversion] convert `X_Y`";
    w.file_tasks(&|tree| {
        std::fs::remove_file(tree.join(karo_gate_core::ci::fixtures::task_file(SPEC, "T01")))
            .unwrap();
        karo_gate_core::ci::fixtures::tasks(tree, SPEC, &[first]);
    });
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    for name in ["process-decision-conversion", "close-out"] {
        put(
            &w.tree,
            &format!("docs/process/procedures/{name}.md"),
            PROCEDURE,
        );
    }
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "the procedures"]);
    let at = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &at]);
    put(&w.tree, &format!("{SPEC}/arbiter.jsonl"), "{\"trigger\": \"ask:x-y\", \"kind\": \"ask\", \"asked\": \"n\", \"ruling\": \"continue\", \"what\": \"n\"}\n");
    let names = [("900 T01".to_owned(), None)];
    let run = ("the run", "2026-12-22T06:00:00Z");
    karo_lane::pool_hold::run::set(&w.common, &names, run, (true, 2, 10)).unwrap();

    // handed in: the close-out filed, the conversion open
    handed(&hand_in(
        &w.tree,
        "T01",
        "900 T01: X_Y converted\n\nLeaves open: T01\n\nDecisions:\n- a code fault left, filed as T02",
    ));
    let tip = w.tip(STAGING);
    let own = close_out::task_for(&w.tasks_at(&tip), FEATURE, "T01").unwrap();
    assert!(!w.ticked_at(&tip, "T01"));

    // offered, and it alone, for a light tree; not while a paperwork tree closes the conversion out
    let picked =
        || match karo_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 2, false) {
            Some(Verdict::Idle(i)) => Some((i.pick.tasks, i.tree)),
            _ => None,
        };
    let light = w.root.join(karo_text::layout::WORKTREES).join("light1");
    assert_eq!(picked(), Some((vec![own.clone()], light.clone())));
    let script = w.common.join("worktrees/paperwork-close-out-900-T01");
    std::fs::create_dir_all(&script).unwrap();
    assert_eq!(picked(), None);
    std::fs::remove_dir(&script).unwrap();

    // worked in that tree, the record written as `make procedure-close` writes it, and handed in
    let place = light.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &place, STAGING],
    );
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: light.clone(),
        feature: FEATURE.to_owned(),
        tasks: vec![own.clone()],
        since: "2026-12-22T06:10:00Z".to_owned(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    put(&light, &format!("{SPEC}/arbiter.jsonl"), "{\"trigger\": \"ask:x-y-closed\", \"kind\": \"ask\", \"asked\": \"n\", \"ruling\": \"continue\", \"what\": \"n\"}\n");
    let row = "{\"verdict\": \"CLEAR\", \"as\": \"procedure\"}";
    let rows = format!("{{\"tasks\": {{\"T01\": {row}, \"{own}\": {row}}}}}\n");
    karo_records::features::testkit::review(&light.join(SPEC), &rows);
    handed(&hand_in(
        &light,
        &own,
        &format!("900 {own}: X_Y closed out\n\nDecisions: none"),
    ));
    let done = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{done}^")), tip);
    assert!(
        w.ticked_at(&done, "T01") && w.ticked_at(&done, &own),
        "{}",
        w.tasks_at(&done)
    );
    assert_eq!(picked(), None);
}

// The pool tree at `staging`'s tip, held for the standalone `task`.
fn taken(w: &World, task: &str) {
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        KEY.clone_into(&mut t.feature);
        t.tasks = vec![task.to_owned()];
    }
    builder_pool::write(&w.common, &trees).unwrap();
}

// A standalone conversion's hand-in files its close-out as a standalone task and leaves the conversion open to it; the close-out's one
// hand-in ticks both. Catches the refusal of S1010's (2026-12-25), whose close-out had nowhere to be filed.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task.
#[test]
fn a_standalone_conversion_is_closed_out_by_a_standalone_task() {
    const CONVERSION: &str = "specs/open/standalone-tasks/S3.md";
    let w = World::new("flow-standalone-closing");
    let text = "---\nid: S3\ntitle: convert `X_Y`\ntype: Lane\nkind: docs/tooling\nprocedure: process-decision-conversion\nresearch: rendering\n---\n";
    let procedures = ["process-decision-conversion", "close-out"]
        .map(|name| format!("docs/process/procedures/{name}.md"));
    let [first, second] = procedures.each_ref().map(String::as_str);
    let procedure = PROCEDURE;
    filed_beside(
        &w,
        &[(CONVERSION, text), (first, procedure), (second, procedure)],
    );
    taken(&w, "S3");
    let arbiter = "specs/open/standalone-tasks/arbiter.jsonl";
    let ruled = |of: &str| {
        let row = format!("{{\"trigger\": \"ask:{of}\", \"kind\": \"ask\", \"asked\": \"n\", \"ruling\": \"continue\", \"what\": \"n\"}}\n");
        put(&w.tree, arbiter, &row);
    };
    let hand = |task: &str, msg: &str| {
        let var = |name: &str| match name {
            "MSG" => msg.to_owned(),
            _ => String::new(),
        };
        let args = [task.to_owned(), KEY.to_owned()];
        handed(&karo_gate_land::hand_in_with(&args, &w.tree, &var));
    };
    ruled("x-y");
    hand(
        "S3",
        "S3: X_Y converted\n\nLeaves open: S3\n\nDecisions: none",
    );
    let tip = w.tip(STAGING);
    let own = "specs/open/standalone-tasks/S4.md";
    let stand = files(&w, &tip);
    assert!(
        stand.iter().any(|f| f == own) && stand.iter().any(|f| f == CONVERSION),
        "{stand:?}"
    );
    let filed = git(&w.root, &["show", &format!("{tip}:{own}")]);
    assert!(
        filed.contains("title: the close-out of standalone S3, "),
        "{filed}"
    );
    let said = git(&w.root, &["log", "-1", "--format=%B", &tip]);
    assert!(said.contains("Leaves open: S3 -> S4"), "{said}");

    // the record written as `make procedure-close` writes it, and the close-out handed in
    taken(&w, "S4");
    ruled("x-y-closed");
    let row = "{\"verdict\": \"CLEAR\", \"as\": \"procedure\"}";
    let rows = format!("{{\"tasks\": {{\"S3\": {row}, \"S4\": {row}}}}}\n");
    karo_records::features::testkit::review(&w.tree.join("specs/open/standalone-tasks"), &rows);
    hand("S4", "S4: X_Y closed out\n\nDecisions: none");
    let done = w.tip(STAGING);
    assert_eq!(w.tip(&format!("{done}^")), tip);
    let stand = files(&w, &done);
    for closed in ["S3", "S4"] {
        let at = format!("specs/closed/standalone-tasks/{closed}.md");
        assert!(stand.contains(&at), "{stand:?}");
    }
}
