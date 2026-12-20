// 485 T129 (485 T121 item b, from 485 T66's close-out): A CLOSE-OUT'S FIX ROUND IS BRIEFED BY THE CLOSE-OUT ITSELF. The saved
// close-out workflow files a fix round and briefs it from the coordinator's tree; T66's three rounds (T106, T111, T118) were each
// refused there - on the scheduling policy's pick, on the builder count, and as the run list's - and each cost a main-session resume.
// `CLOSE_OUT=<the procedure task>` (the brief's eleventh word) passes the departure test and the count for a fix whose line names
// that task's round, and its brief line holds the tree for the close-out: any other brief of its task (the runner's ordinary brief
// of a run-list follow-up among them) is refused while that tree is held, one builder per task kept.

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, env, pool_of, run, words, world};
use crate::builder_tree::Env;

// feature 9001's procedure task T05 and its close-out's fix round T06 (the workflow's `make task-add` title), with the policy giving
// feature 9002 every builder, so T06 departs from the pick
fn closing(root: &std::path::Path) {
    put(
        root,
        "specs/9001-x/tasks.md",
        "# Tasks\n\n- [ ] T01 the reader misreads a quoted path\n- [ ] T05 [kind: docs/tooling] [procedure: process-decision-conversion] convert `SOME_IDENT`\n- [ ] T06 [kind: docs/tooling] SOME_IDENT process-format fix round 1 of T05: /c/l7r-close-out/9001-T05-format1.md, the findings verdict-apply set aside\n- [ ] T07 [kind: docs/tooling] another fix\n",
    );
    put(
        root,
        "specs/9002-y/tasks.md",
        "- [ ] T05 the work given every builder\n",
    );
    put(
        root,
        "docs/settings/builder-policy.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
}

fn ask<'a>(task: &'a str, kind: &'a str, close: &'a str) -> Vec<String> {
    words(&[task, "9001", kind, "", "", "", "", "", "", "", close])
}

#[test]
fn a_close_out_s_fix_round_is_briefed_past_the_pick_and_the_count_and_holds_its_tree() {
    let (dir, root) = world("brief-close-out");
    closing(&root);
    let mut e: Env = env(&dir);
    // the pool full: the one builder's tree held for 9001 T01 (on a ground), the count at one
    e.sched = "a test's held builder".to_owned();
    assert_eq!(run(&ask("T01", "fix", ""), &root, &e, "").code, 0);
    e.sched.clear();
    e.builders = 1;
    // with no CLOSE_OUT the round departs from the pick, as T66's did
    let plain = run(&ask("T06", "fix", ""), &root, &e, "");
    assert_eq!(plain.code, 2, "{}", plain.stdout);
    assert!(
        plain.stderr.contains("departs from the scheduling policy"),
        "{}",
        plain.stderr
    );
    // the close-out's brief: past the pick and the count, said, and logged
    let r = run(&ask("T06", "fix", "T05"), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.starts_with("BUILDER-BRIEF 9001 T06 KIND=fix"),
        "{}",
        r.stdout
    );
    assert!(r.stderr.contains("builder-brief: 9001 T06 is T05's close-out fix round (CLOSE_OUT=T05): briefed past the scheduling policy's pick and the builder count, its tree held for the close-out\n"), "{}", r.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"close_out\":\"T05\""), "{log}");
    let held = pool_of(&root);
    assert!(held.iter().any(|t| t.tasks == ["T06"]), "{held:?}");
    // any other brief of T06 while that tree is held - the runner's ordinary brief of it among them - is refused
    let other = run(&ask("T06", "fix", ""), &root, &e, "");
    assert_eq!(other.code, 2, "{}", other.stdout);
    assert!(
        other.stderr.starts_with(
            "builder-brief: refused - 9001 T06 is held for 9001 T05's close-out fix round in "
        ),
        "{}",
        other.stderr
    );
    assert!(
        other
            .stderr
            .contains("a second brief would start a second builder in its tree"),
        "{}",
        other.stderr
    );
    // the close-out's own brief again (a restart) is its own
    assert_eq!(run(&ask("T06", "fix", "T05"), &root, &e, "").code, 0);
}

#[test]
fn a_close_out_brief_is_refused_where_it_names_no_close_out_s_round() {
    let (dir, root) = world("brief-close-out-refused");
    closing(&root);
    let e = env(&dir);
    for (a, said) in [
        // T01 runs no procedure, so it has no close-out
        (ask("T06", "fix", "T01"), "builder-brief: refused - CLOSE_OUT=T01: 9001 T01 runs no procedure (its line carries no [procedure: <name>] tag), so it has no close-out; a close-out's fix round names the procedure task it closes\n"),
        (ask("T06", "fix", "T09"), "builder-brief: refused - CLOSE_OUT=T09: 9001 has no task T09\n"),
        // T07's line names no round of T05
        (ask("T07", "fix", "T05"), "builder-brief: refused - CLOSE_OUT=T05: 9001 T07's line names no fix round of T05 (the close-out files its round titled `<ident> <step> of T05: ...`)\n"),
        (ask("T06", "build-half", "T05"), "builder-brief: refused - CLOSE_OUT=T05: a close-out's fix round is one task briefed KIND=fix, no REPAIR=\n"),
        (ask("T06,T07", "fix", "T05"), "builder-brief: refused - CLOSE_OUT=T05: a close-out's fix round is one task briefed KIND=fix, no REPAIR=\n"),
    ] {
        let r = run(&a, &root, &e, "");
        assert_eq!(r.code, 2, "{a:?}: {}", r.stdout);
        assert_eq!(r.stderr, said, "{a:?}");
    }
    assert!(pool_of(&root)
        .iter()
        .all(l7r_base::builder_pool::Tree::free));
}

// RED FIRST (494 T62): a round filed in its feature's successor, the feature at the task cap, is briefed there by `CLOSE_OUT=<feature>:T<n>`
#[test]
fn a_fix_round_filed_in_a_successor_names_its_close_out_by_feature() {
    let (dir, root) = world("brief-close-out-successor");
    closing(&root);
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [ ] T05 the work given every builder\n- [ ] T06 [kind: docs/tooling] SOME_IDENT process-format fix round 1 of 9001 T05: /c/v.md, the findings\n- [ ] T07 [kind: docs/tooling] SOME_IDENT process-format fix round 1 of T05: /c/v.md\n",
    );
    let e = env(&dir);
    let ask = |task: &str, close: &str| {
        let asked = words(&[task, "9002", "fix", "", "", "", "", "", "", "", close]);
        run(&asked, &root, &e, "")
    };
    for (task, close, said) in [
        ("T06", "9001:T09", "builder-brief: refused - CLOSE_OUT=9001:T09: 9001 has no task T09\n"),
        ("T06", "9001:T01", "builder-brief: refused - CLOSE_OUT=9001:T01: 9001 T01 runs no procedure (its line carries no [procedure: <name>] tag), so it has no close-out; a close-out's fix round names the procedure task it closes\n"),
        ("T07", "9001:T05", "builder-brief: refused - CLOSE_OUT=9001:T05: 9002 T07's line names no fix round of 9001 T05 (the close-out files its round titled `<ident> <step> of 9001 T05: ...`)\n"),
    ] {
        let r = ask(task, close);
        assert_eq!((r.code, r.stderr.as_str()), (2, said));
    }
    let none = ask("T06", "9009:T05");
    let no_spec = "builder-brief: refused - no feature 9009 in this tree (";
    assert!(none.stderr.starts_with(no_spec), "{}", none.stderr);
    let r = ask("T06", "9001:T05");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let note = "builder-brief: 9002 T06 is 9001 T05's close-out fix round (CLOSE_OUT=9001:T05): briefed past";
    assert!(r.stderr.contains(note), "{}", r.stderr);
    // held for that close-out, whose own brief again is its own
    let other = ask("T06", "");
    let held = "builder-brief: refused - 9002 T06 is held for 9001 T05's close-out fix round in ";
    assert!(other.stderr.starts_with(held), "{}", other.stderr);
    assert_eq!(ask("T06", "9001:T05").code, 0);
}
