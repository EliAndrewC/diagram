// A conversion's hand-in files its own close-out task, a light builder's, and leaves the conversion open to it; that task's hand-in
// ticks both in its one commit.

use karo_gate_core::ci::fixtures::{git, put};
use karo_records::features::tasks;
use karo_records::procedure::close_out;
use karo_text::builder_pool::{self, Tree};

use super::super::super::tests::has;
use super::super::run;

const PROCEDURE: &str = "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n";

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task.
#[test]
fn a_conversion_s_hand_in_files_its_close_out_whose_own_hand_in_ticks_both() {
    closes_out("hand-in-closing", "449");
}

// A conversion whose close-out stands in its feature's successor points there, files no second one, and the one hand-in from there
// ticks the conversion in its own feature. That a feature at its cap has it filed there is `task_add`'s to try, on the function that
// files it (`task_add/tests/cap.rs`).
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_docs_task.
#[test]
fn a_conversion_is_closed_out_from_its_feature_s_successor() {
    closes_out("hand-in-closing-full", "450");
}

// A conversion of 449 handed in and then closed out by its close-out task in `home`: filed by the hand-in in 449, standing before it in
// another feature.
fn closes_out(tag: &str, home: &str) {
    let (fx, tree) = super::at_hand_in(tag);
    for name in ["process-decision-conversion", "close-out"] {
        put(
            &fx.root,
            &format!("docs/process/procedures/{name}.md"),
            PROCEDURE,
        );
    }
    let own = "specs/open/features/449-x";
    // in place of the fixture's own
    std::fs::remove_dir_all(fx.root.join(own).join("tasks")).unwrap();
    let line = "T1 [procedure: process-decision-conversion] `X_Y` converted";
    karo_gate_core::ci::fixtures::tasks(&fx.root, own, &[line, "T9 another"]);
    let spec = "# X\n\n**Status**: Open\n**Successors**: 450\n";
    put(&fx.root, "specs/open/features/449-x/spec.md", spec);
    let mut next = vec!["T1 its own".to_owned()];
    if home == "450" {
        next.push(format!("T2 {}", close_out::title("449", "T1", "X_Y")));
    }
    let next: Vec<&str> = next.iter().map(String::as_str).collect();
    karo_gate_core::ci::fixtures::tasks(&fx.root, "specs/open/features/450-y", &next);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "the conversion filed"]);
    git(&fx.root, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(&tree, &["checkout", "-q", "--detach", "refs/heads/staging"]);
    std::fs::remove_file(tree.join("rust/held.rs")).unwrap();
    put(&tree, "specs/open/features/449-x/arbiter.jsonl", "{\"trigger\": \"ask:x-y\", \"kind\": \"ask\", \"asked\": \"n\", \"ruling\": \"continue\", \"what\": \"n\"}\n");
    let hand_in = |(feature, task): (&str, &str), msg: &str| {
        let args = [task.to_owned(), feature.to_owned()];
        run(&args, &tree, (msg, "", ""), &|a| super::pass(&fx.land, a))
    };
    let of = |feature: &str| tasks::all_text_at(&fx.root, "refs/heads/staging", feature);
    let all = || of("449") + &of("450");
    let msg = "449 T1: X_Y converted\n\nLeaves open: T1\n\nDecisions: none";
    // a first pass's refusal files it once, the rerun taking the task the tree holds
    let args = ["T1".to_owned(), "449".to_owned()];
    let stop = run(
        &args,
        &tree,
        (msg, "", ""),
        &|_| vec!["a reason".to_owned()],
    );
    has(&stop.stderr, "refused by the first pass");
    super::landed(&hand_in(("449", "T1"), msg));
    let own = close_out::task_for(&of(home), "449", "T1").unwrap();
    assert_eq!(all().matches("the close-out of 449 T1").count(), 1);
    let said = git(
        &fx.root,
        &["log", "-1", "--format=%B", "refs/heads/staging"],
    );
    let named = |from: &str, feature: &str, task: &str| {
        if feature == from {
            task.to_owned()
        } else {
            format!("{feature}:{task}")
        }
    };
    has(
        &said,
        &format!("Leaves open: T1 -> {}", named("449", home, &own)),
    );
    assert!(!tasks::archived(&of("449"), "T1"));

    // its own builder, in a tree at staging's tip, the conversion's record written
    git(&tree, &["checkout", "-q", "--detach", "refs/heads/staging"]);
    let common = karo_text::layout::common_dir(&tree).unwrap();
    let held = Tree {
        tree: tree.clone(),
        feature: home.to_owned(),
        tasks: vec![own.clone()],
        since: "2026-12-22T06:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[held]).unwrap();
    put(&tree, "specs/open/features/449-x/arbiter.jsonl", "{\"trigger\": \"ask:x-y-closed\", \"kind\": \"ask\", \"asked\": \"n\", \"ruling\": \"continue\", \"what\": \"n\"}\n");
    for d in ["449-x", "450-y"] {
        let row = "{\"verdict\": \"CLEAR\", \"as\": \"procedure\"}";
        let text = format!("{{\"tasks\": {{\"T1\": {row}, \"{own}\": {row}}}}}\n");
        karo_records::features::testkit::review(&tree.join("specs/open/features").join(d), &text);
    }
    let closed = hand_in(
        (home, &own),
        &format!("{home} {own}: X_Y closed out\n\nDecisions: none"),
    );
    super::landed(&closed);
    for (feature, task) in [("449", "T1"), (home, own.as_str())] {
        assert!(tasks::archived(&of(feature), task), "{task}: {}", all());
    }
    let said = git(
        &fx.root,
        &["log", "-1", "--format=%B", "refs/heads/staging"],
    );
    has(
        &said,
        &format!(
            "Built here: {} - its close-out is {own}",
            named(home, "449", "T1")
        ),
    );
}
