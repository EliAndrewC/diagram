//! 461 T234: THE BRIEF OF A REPAIR OR FIX-UP THE LANE OWES IS NO DEPARTURE. Lane-34's fix-up r66 was refused at ~06:45Z on
//! 2026-11-30 as departing from the blocking pick 462 T614, and the session escaped it with `SCHED_OK`: an owed fix-up or repair of an
//! open batch is the batch's critical path and outranks every class, `[blocking]` included. Two owed entries stand here - a fix
//! repair r1 and a fix-up r2 - beside a `[blocking]` box: either brief is taken with no ground, and a task's brief departs from them.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{env, pool_of, run, words, world};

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
        &root,
        ".git/l7r-lane/repairs.jsonl",
        "{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T02\"], \"kind\": \"fix\", \"batch\": \"9001-0\", \"why\": \"unplaced\", \"units\": [], \"attempt\": \"/l/a.log\"}\n{\"repair\": \"r2\", \"feature\": \"9001-x\", \"tasks\": [\"9001:T01\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"9001-1\", \"why\": \"fixup\", \"units\": [\"rust/x lint\"], \"attempt\": \"/l/b.log\"}\n",
    );
    put(
        &root,
        ".git/l7r-lane/lane.jsonl",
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
