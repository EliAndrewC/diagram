// 500 T62: a process-decision conversion handed in files its own close-out, which the scheduler offers in place of the conversion, for
// a light tree; run there, its one hand-in ticks both. Before it a coordinator's script started each close-out in a tree of its own,
// ticked and filed by hand, and the conversion's bare `Leaves open:` had it offered a second time.

use l7r_base::builder_pool::{self, Tree};
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_queue::builder_queue::Verdict;
use l7r_records::procedure::close_out;

use super::{handed, World, FEATURE, SPEC, STAGING};

const PROCEDURE: &str = "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n";

fn hand_in(tree: &std::path::Path, task: &str, msg: &str) -> Reply {
    let var = |name: &str| match name {
        "MSG" => msg.to_owned(),
        _ => String::new(),
    };
    l7r_gate_land::hand_in_with(&[task.to_owned(), FEATURE.to_owned()], tree, &var)
}

#[test]
fn a_conversion_handed_in_is_closed_out_in_a_light_tree_and_one_hand_in_ticks_both() {
    let w = World::new("flow-closing");
    // T01 a conversion, its procedures on staging, its tree taken there
    let first = "[kind: mechanism/tooling] the flow's first task";
    w.file_tasks(&|text| {
        text.replace(
            first,
            "[kind: docs/tooling] [procedure: process-decision-conversion] convert `X_Y`",
        )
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
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (true, 2, 10)).unwrap();

    // handed in: the close-out filed, the conversion open
    handed(&hand_in(
        &w.tree,
        "T01",
        "900 T01: X_Y converted\n\nLeaves open: T01\n\nDecisions: none",
    ));
    let tip = w.tip(STAGING);
    let own = close_out::task_for(&w.tasks_at(&tip), FEATURE, "T01").unwrap();
    assert!(!w.ticked_at(&tip, "T01"));

    // offered, and it alone, for a light tree; not while a paperwork tree closes the conversion out
    let picked =
        || match l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 2, false) {
            Some(Verdict::Idle(i)) => Some((i.pick.tasks, i.tree)),
            _ => None,
        };
    let light = w.root.join(l7r_base::layout::WORKTREES).join("light1");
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
    put(&light, &format!("{SPEC}/plan-review.json"), &rows);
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
