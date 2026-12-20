// 461 T234: THE BRIEF OF A REPAIR OR FIX-UP THE LANE OWES IS NO DEPARTURE. Lane-34's fix-up r66 was refused at ~06:45Z on
// 2026-11-30 as departing from the blocking pick 462 T614, and the session escaped it with `SCHED_OK`: an owed fix-up or repair of an
// open batch is the batch's critical path and outranks every class, `[blocking]` included. Two owed entries stand here - a fix
// repair r1 and a fix-up r2 - beside a `[blocking]` box: either brief is taken with no ground, and a task's brief departs from them.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{common_of, env, pool_of, run, words, world};

#[test]
fn an_owed_repair_s_brief_is_no_departure_and_other_work_departs_from_it() {
    let (dir, root) = world("brief-owed");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 the plain work\n- [ ] T02 the ejected work\n- [ ] T03 [bugfix] [blocking] the runner stops\n",
    );
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let base = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "as carried"],
    );
    let at = "refs/l7r/batch/9001-1";
    git(&root, &["update-ref", at, &base]);
    put(
        &common_of(&root),
        "l7r-lane/repairs.jsonl",
        "{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T02\"], \"kind\": \"fix\", \"batch\": \"9001-0\", \"why\": \"unplaced\", \"units\": [], \"attempt\": \"/l/a.log\"}\n{\"repair\": \"r2\", \"feature\": \"9001-x\", \"tasks\": [\"9001:T01\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"9001-1\", \"why\": \"fixup\", \"units\": [\"rust/x lint\"], \"attempt\": \"/l/b.log\"}\n",
    );
    put(
        &common_of(&root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-11-30T06:40:00Z\", \"event\": \"eject\", \"batch\": \"9001-0\", \"change\": \"{}\", \"repair\": \"r1\"}}\n{{\"event\": \"batch\", \"batch\": \"9001-1\", \"changes\": [\"aaa\"]}}\n{{\"event\": \"fixup\", \"batch\": \"9001-1\", \"n\": 1, \"repair\": \"r2\", \"base\": \"{base}\", \"ref\": \"{at}\", \"carried\": [\"aaa\"]}}\n", "0".repeat(40)),
    );
    let e = env(&dir);
    // the blocking task departs from the owed repairs: they stand first of all
    let blocked = run(&words(&["T03", "9001", "fix"]), &root, &e, "");
    assert_eq!(blocked.code, 2, "{}", blocked.stdout);
    let said = "its pick is 9001 T02 (an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 9001 (share))";
    assert!(blocked.stderr.contains(said), "{}", blocked.stderr);
    // the fix-up, second of the two, is taken with no SCHED_OK ground
    let fixup = run(
        &words(&[
            "9001:T01", "9001", "fixup", "", "", "rust/x", "", "", "", "r2",
        ]),
        &root,
        &e,
        "",
    );
    assert_eq!(fixup.code, 0, "{}", fixup.stderr);
    assert!(!fixup.stderr.contains("departs"), "{}", fixup.stderr);
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 1);
    drop(dir);
}

// 464 T111 (T90's case): a repair whose ejected changes span features is filed under the first change's feature, the other's task
// named `<feature>:<task>` - briefed so, its line read from its own feature's tasks; the bare id it was briefed by before refused,
// as the entry is not that brief's.
#[test]
fn a_repair_spanning_features_is_briefed_with_the_other_feature_s_task_qualified() {
    let (dir, root) = world("brief-span");
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [ ] T07 the other feature's work\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9002"]);
    let (c1, c2) = ("1".repeat(40), "2".repeat(40));
    put(
        &common_of(&root),
        "l7r-lane/repairs.jsonl",
        "{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"batch\": \"9001-0\", \"why\": \"red\", \"units\": [], \"attempt\": \"/l/a.log\"}\n",
    );
    put(
        &common_of(&root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-11-30T06:40:00Z\", \"event\": \"eject\", \"batch\": \"9001-0\", \"change\": \"{c1}\", \"repair\": \"r1\"}}\n{{\"utc\": \"2026-11-30T06:40:00Z\", \"event\": \"eject\", \"batch\": \"9001-0\", \"change\": \"{c2}\", \"repair\": \"r1\"}}\n"),
    );
    put(
        &common_of(&root),
        "builder-pool.log",
        &format!("{{\"utc\": \"2026-11-30T06:00:00Z\", \"event\": \"done\", \"detail\": \"9001 T01\", \"commit\": \"{c1}\", \"handed_in\": true}}\n{{\"utc\": \"2026-11-30T06:00:01Z\", \"event\": \"done\", \"detail\": \"9002 T07\", \"commit\": \"{c2}\", \"handed_in\": true}}\n"),
    );
    let e = env(&dir);
    let ask = |tasks: &str| {
        run(
            &words(&[tasks, "9001", "fix", "", "", "", "", "", "", "r1"]),
            &root,
            &e,
            "",
        )
    };
    let bare = ask("T01,T07");
    assert_eq!(bare.code, 2, "{}", bare.stdout);
    let named = bare
        .stderr
        .contains("REPAIR=r1 is 9001 T01,9002:T07 (repair r1)");
    assert!(named, "{}", bare.stderr);
    // a qualified task whose feature has no spec, or whose spec has no such task, is refused naming that feature's tasks
    let plain = |tasks: &str| run(&words(&[tasks, "9001", "fix"]), &root, &e, "");
    let none = plain("9003:T07").stderr;
    let spec = none.contains("refused - no feature 9003 in this tree");
    assert!(spec, "{none}");
    let unfiled = plain("9002:T09").stderr;
    let task = unfiled.contains("specs/9002-y/tasks.md has no task T09");
    assert!(task, "{unfiled}");
    let r = ask("T01,9002:T07");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let held = r.stdout.contains("Tree (held for T01,9002:T07)");
    assert!(held, "{}", r.stdout);
    drop(dir);
}

// 462 T627: a fix-up owed by a first-pass refusal names each refusing row whole in its block, one a line - its unit cuts it, and
// lane-63's cut lost the path it named; a fix-up with none adds nothing.
#[test]
fn a_fix_up_owed_by_a_refusal_names_its_rows_whole() {
    let r = l7r_queue::builder_queue::repairs::Repair {
        kind: "fixup".to_owned(),
        units: vec!["first-pass push-checks: cut".to_owned()],
        refused: "push-checks: one whole row\nplan-gate.sh: another".to_owned(),
        ..Default::default()
    };
    let line = super::super::repair_line(&r, std::path::Path::new("/nowhere"));
    assert!(line.ends_with("\nREFUSED by make land's first pass, whole: push-checks: one whole row\nREFUSED by make land's first pass, whole: plan-gate.sh: another"), "{line}");
    let none = l7r_queue::builder_queue::repairs::Repair {
        refused: String::new(),
        ..r
    };
    let line = super::super::repair_line(&none, std::path::Path::new("/nowhere"));
    assert!(!line.contains("REFUSED"), "{line}");
}
