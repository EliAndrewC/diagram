// `make builder-done` on values: each refusal with nothing done, a guard file with and without `GUARD=`, a bundle, a done ref never
// written over while its commit waits on its carry but by a hold whose handout built on it, the refs a hand-in keeps and deletes, its
// `done` line and what it prints, on a pool with no git (`bare.rs`). What only real git shows (the commit, the branch, the tree handed
// back) is `e2e.rs`'s.

use std::path::Path;

use serde_json::{json, Value};

use super::{guard_file, quoted};
use bare::{world, FREED, NEXT, SHA};

const T01: &str = "refs/l7r/done/9001-T01";
const T02: &str = "refs/l7r/done/9001-T02";
const OLD: &str = "01d01d01d01d01d01d01d01d01d01d01d01d01d0";

// The trailer of a hand-in given no model.
fn trailer() -> String {
    "Co-Authored-By: Claude <noreply@anthropic.com>".to_owned()
}

#[test]
fn each_refusal_leaves_the_tree_held_and_nothing_committed() {
    let w = world("done-refused", "T01");
    let usage = w.run(&[], "m", "");
    w.refused(&usage, "usage: make builder-done T=<task(s)> F=<n> MSG=");
    w.refused(&w.run(&["T01"], "m", ""), "F=<feature>");
    for msg in [" ", "a\nb"] {
        w.refused(&w.done("T01", msg), "MSG is the commit's subject, one line");
    }
    let short = w.run(&["T01", "9001"], "m", "why");
    w.refused(&short, "GUARD needs a reason of two words or more");
    w.refused(&w.done("T07", "m"), "9001 T07 holds no pool tree");
    let outside = bare::outside(&w);
    assert_eq!(
        (outside.code, outside.stderr.as_str()),
        (2, "builder-done: not in a git repository\n")
    );
    // nothing to commit
    w.refused(&w.done("T01", "m"), "nothing to commit");
    // a conflict's markers in a changed file
    // Asserts CONFLICT_MARKERS_NEVER_STAGED.tool_commits.
    let both = "<<<<<<< ours\nx = 2\n=======\nx = 3\n>>>>>>> theirs\n";
    w.change(" M", "scripts/a.py", both);
    let marked = w.done("T01", "m");
    w.refused(&marked, "a conflict's markers stand in scripts/a.py");
    // a cherry-pick left unfinished, said before the markers it left
    let pick = w.common.join("worktrees/b1/CHERRY_PICK_HEAD");
    std::fs::write(&pick, "x\n").unwrap();
    let picking = w.done("T01", "m");
    w.refused(
        &picking,
        "holds an unfinished cherry-pick (CHERRY_PICK_HEAD)",
    );
    std::fs::remove_file(&pick).unwrap();
    // a git directory git cannot name
    w.says.borrow_mut().git_dir = Some("git did not start".to_owned());
    let lone = w.done("T01", "m");
    w.refused(&lone, "nothing done: git did not start; run this again");
    // a tree gone from disk
    std::fs::remove_dir_all(&w.b1).unwrap();
    w.refused(&w.done("T01", "m"), "is gone from disk");
    // a bundle's tree is done by the whole bundle
    let w = world("done-refused-bundle", "T02,T03");
    w.change("??", "scripts/c.py", "c = 1\n");
    let whole = "is held by 9001 T02,T03: make builder-done T=T02,T03 F=9001";
    w.refused(&w.done("T02", "m"), whole);
    // a fix-up's tree its batch moved on from: that refusal, whole
    w.says.borrow_mut().moved_on = Some("moved on\n".to_owned());
    assert_eq!(w.done("T02,T03", "m").stdout, "moved on\n");
}

#[test]
fn an_unmerged_path_is_refused() {
    for xy in ["UU", "AA", "DD", "DU"] {
        let w = world("done-unmerged", "T01");
        w.change("??", "scripts/new.py", "y = 1\n");
        w.change(xy, "scripts/a.py", "x = 7\n");
        let said = w.done("T01", "m");
        w.refused(&said, "an unmerged path stands: scripts/a.py");
    }
}

#[test]
fn a_guard_file_is_committed_only_with_its_reason_and_the_refusal_prints_the_re_run() {
    let w = world("done-guard", "T01");
    w.change("??", "Makefile", "all:\n");
    w.change("??", "scripts/hooks/x-hooks.sh", "#!/bin/sh\n");
    let bare = w.done("T01", "9001 T01: it's built");
    let named = "changes a guard file (Makefile, scripts/hooks/x-hooks.sh)";
    w.refused(&bare, named);
    assert!(
        bare.stderr.contains("  make builder-done T=T01 F=9001 MSG='9001 T01: it'\\''s built' GUARD=\"<what the guard-file edit does, and why it is legitimate>\"\n"));
    let said = w.run(
        &["T01", "9001"],
        "9001 T01: it's built",
        " adding an operation ",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let message = format!(
        "commit 9001 T01: it's built\nGUARD_EDIT_OK: adding an operation\n\n{}\n",
        trailer()
    );
    assert_eq!(w.acts()[1], message);
    assert_eq!(quoted("a b"), "'a b'");
}

#[test]
fn a_guard_file_is_told_by_its_path() {
    for held in [
        "Makefile",
        "rust/x/Makefile",
        "scripts/gates/a-hooks.sh",
        ".claude/settings.json",
        "tests/rolls.py",
        "docs/settings/switches.json",
        "docs/settings/work-budget.json",
        "rust/guard/src/guards/a.rs",
        "rust/guard/shared/src/lib.rs",
        "rust/guard/Cargo.toml",
        "rust/guard/shared/Cargo.toml",
        "rust/guard/shared/queue/src/handout.rs",
        "rust/guard/shared/queue/Cargo.toml",
        "scripts/hooks/l7r-guard.sh",
        "scripts/hooks/l7r-hook",
    ] {
        assert!(guard_file(held));
    }
    for free in [
        "tests/hooks/test-a-hooks.sh",
        "scripts/tests/hooks/test-a-hooks.sh",
        "rust/guard/src/guards/a/tests.rs",
        "rust/guard/src/tests/fixture.txt",
        "rust/gate/src/lib.rs",
        "docs/Makefile.md",
        "scripts/gates/review-gate.sh",
    ] {
        assert!(!guard_file(free));
    }
}

// `guard_file` is the guard's own list, read from `l7r_base`, and no copy of it: a copy whose test-file rule was a little wider would
// let make builder-done commit a guard source with no `GUARD_EDIT_OK:` line while the guard refuses an Edit of it. The first path
// below is a guard source that such a rule would let through, for the space in its name.
#[test]
fn guard_file_is_the_guard_s_own_list() {
    for rel in [
        "rust/guard/src/tests/a b.rs",
        "rust/guard/src/guards/a.rs",
        "rust/guard/src/guards/a/tests.rs",
        "tests/hooks/test-a-hooks.sh",
        "Makefile",
        "docs/Makefile.md",
    ] {
        let (got, want) = (
            guard_file(rel),
            l7r_paths::guard_files::named(&format!("/{rel}")),
        );
        assert_eq!(got, want, "{rel}");
    }
    assert!(guard_file("rust/guard/src/tests/a b.rs"));
}

// The hand-in's steps in their order (the message written, everything staged, committed, kept at its ref, the tree released) and what
// it prints: the commit, the release, the next dispatch before the landing that carries it.
#[test]
fn a_hand_in_commits_keeps_and_releases_in_order_and_names_the_two_commands_next() {
    let w = world("done-steps", "T01");
    w.change(" M", "scripts/a.py", "x = 2\n");
    let said = w.done("T01", " 9001 T01: the reader reads\n");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let steps = [
        "add -A".to_owned(),
        format!("commit 9001 T01: the reader reads\n\n{}\n", trailer()),
        format!("update-ref {T01} {SHA}"),
        "release 9001 T01".to_owned(),
    ];
    assert_eq!(w.acts(), steps);
    let line = w.last("done");
    let want = json!({"utc": "2026-11-26T12:00:00Z", "event": "done", "tree": w.b1, "detail": "9001 T01", "commit": SHA});
    assert_eq!(line, want);
    let at = w.b1.display();
    let printed = format!(
        "builder-done: {at} committed as {} (\"9001 T01: the reader reads\"), kept at {T01}\n{FREED}builder-done: NEXT, in this order - the next dispatch FIRST, the landing after it (the tree is free now; the landing carries this commit and can run while the next builder works; these tasks' own next builder, a closing half, needs no carry first: its handout builds on this commit, 461 T09):\n  1. {NEXT}  2. make land F=9001 T=\"T01\" NOTE=\"<what was verified>\" - it carries this commit first (by hand, or where a carry stopped: make carry FROM={at} COMMIT={SHA})\n",
        &SHA[..10]
    );
    assert_eq!(said.stdout, printed);
}

// A builder the lane's runner started is named no pick where the runner hands out every freed tree. Where the session does, it is, and so
// is a builder the session started.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_builder_the_runner_started_waits_for_no_pick_of_the_next_task() {
    use l7r_lane::tiers::{set, By, RUN_DISPATCH};
    let picked = |lane_agent: bool, runner: bool| {
        let w = world("done-runner", "T01");
        w.says.borrow_mut().lane_agent = lane_agent;
        let by = By {
            why: "a test's",
            who: "test",
            utc: "2026-12-24T04:00:00Z",
        };
        // unset, it is the session's
        if runner {
            set(&w.coord, RUN_DISPATCH, "runner", by).unwrap();
        }
        let f = w.found("T01", "the subject").ok().unwrap();
        let said = f.kept(SHA, Some("staged"));
        assert_eq!(said.code, 0);
        let runners = said
            .stdout
            .contains(&format!("  1. {}", super::RUNNERS_NEXT));
        assert_ne!(runners, said.stdout.contains(&format!("  1. {NEXT}")));
        !runners
    };
    assert!(!picked(true, true));
    assert!(picked(true, false) && picked(false, true));
}

#[test]
fn a_task_built_here_beside_the_held_one_gets_its_done_ref_and_the_done_line_s_also() {
    // a `Built here: T02` line (what `ALSO=T02` writes) keeps T02 under its own done ref, on the done line's `also`; at `hand-in-ref`
    // `branch` too, since no handout named T02 a branch
    let msg = "9001 T01: the fix\n\nBuilt here: T02 - its flag";
    for (branch, own) in [(false, T01), (true, "refs/heads/task/9001-T01")] {
        let w = world("done-also", "T01");
        if branch {
            branch::at_branch(&w.coord);
        }
        w.change("??", "scripts/n.py", "n = 1\n");
        let said = w.done("T01", msg);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let kept = [
            format!("update-ref {own} {SHA}"),
            format!("update-ref {T02} {SHA}"),
        ];
        assert_eq!(w.acts()[2..4], kept);
        assert!(said.stdout.contains(&format!("kept at {own}, {T02}\n")));
        assert_eq!(w.last("done")["also"], json!(["T02"]));
    }
}

#[test]
fn a_bundle_is_one_commit_under_a_ref_for_each_task() {
    let w = world("done-bundle", "T01,T02");
    w.change("??", "scripts/n.py", "n = 1\n");
    // named in either order: the hold's order is kept
    let said = w.done("T02 T01", "9001 T01 T02: both");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let acts = w.acts();
    let commits = acts.iter().filter(|a| a.starts_with("commit ")).count();
    assert_eq!(commits, 1);
    let kept = [T01, T02].map(|r| format!("update-ref {r} {SHA}"));
    assert_eq!(acts[2..4], kept);
    assert_eq!(acts[4], "release 9001 T01,T02");
    assert_eq!(w.last("done")["detail"], "9001 T01,T02");
}

// A repair spanning features, handed in as `T=T01,9002:T02 F=9001`, keeps each task's done ref under its own feature: `9002-T02`, never
// `9001-9002:T02`, a name git refuses, which would leave the second task no ref at all. The done line's detail stays as written, read
// by its own feature downstream.
#[test]
fn a_task_of_another_feature_is_kept_under_its_own_feature_s_done_ref() {
    let w = world("done-spanning", "T01,9002:T02");
    w.change("??", "scripts/n.py", "n = 1\n");
    let said = w.done("T01,9002:T02", "9001 T01, 9002 T02: the repair");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let kept = [T01, "refs/l7r/done/9002-T02"].map(|r| format!("update-ref {r} {SHA}"));
    assert_eq!(w.acts()[2..4], kept);
    assert_eq!(w.last("done")["detail"], "9001 T01,9002:T02");
}

// A done commit of T01 the clone's HEAD does not hold, while T01 holds the tree and logged no `builds-on` of it, refuses the hand-in.
// One the handout built on, or the clone holds, does not: its ref is written over by the new commit.
#[test]
fn a_done_commit_not_yet_carried_is_never_written_over() {
    let w = world("done-twice", "T01");
    w.change("??", "scripts/o.py", "o = 1\n");
    w.waits(T01, OLD, "9001 T01: the build half");
    let said = w.done("T01", "9001 T01: the closing half");
    let why = format!(
        "builder-done: refused - nothing done: {T01} ({}, \"9001 T01: the build half\") is done and not yet carried - carry it first: make carry FROM={} COMMIT={OLD}\n",
        &OLD[..10],
        w.coord.display()
    );
    w.refused(&said, &why);
    // the handout built on it: superseded, one ref left and none deleted
    let taken = json!({"commit": OLD});
    w.log("builds-on", "9001 T01", &taken);
    let kept = format!("update-ref {T01} {SHA}");
    assert_eq!(w.done("T01", "9001 T01: the closing half").code, 0);
    assert_eq!(w.acts()[2], kept);
}

// Catches a carried commit's spent ref left standing, or the new commit's ref written before it goes.
#[test]
fn a_carried_done_commit_s_ref_goes_and_the_new_commit_takes_it() {
    let kept = format!("update-ref {T01} {SHA}");
    let w = world("done-twice-carried", "T01");
    w.change("??", "scripts/o.py", "o = 1\n");
    w.carried(T01, OLD, "9001 T01: the build half");
    assert_eq!(w.done("T01", "9001 T01: the closing half").code, 0);
    assert_eq!(w.acts()[2..4], [format!("delete {T01} {OLD}"), kept]);
}

// Another task's hand-in keeps the ref of a commit that waits and deletes a carried one's, once though a branch stands for two tasks,
// and only at the commit it read, since the ref may have moved to a commit with no other. The delete's own asks (the ref unmoved, no
// tree standing on it or holding its tasks) are the tests' of `l7r_lane::task_refs::delete`.
#[test]
fn another_tasks_done_keeps_the_ref_of_a_commit_that_waits_and_deletes_a_carried_ones() {
    let w = world("done-waits", "T03");
    let two = "refs/heads/task/9001-T04+T05";
    w.waits(T01, SHA, "9001 T01: waits");
    w.carried(T02, OLD, "9001 T02: carried");
    w.carried(two, OLD, "9001 T04: carried on its branch");
    w.change("??", "scripts/p.py", "p = 1\n");
    assert_eq!(w.done("T03", "9001 T03: the last").code, 0);
    let deleted: Vec<String> = w
        .acts()
        .into_iter()
        .filter(|a| a.starts_with("delete "))
        .collect();
    assert_eq!(deleted, [two, T02].map(|r| format!("delete {r} {OLD}")));
}

// Catches a commit the handout built on left waiting on a ref the hand-in does not write over (a moved task's old name, a task branch
// beside a done ref), which the next handout would apply again; and one deleted that stands for a task not handed in here.
#[test]
fn a_ref_built_on_and_not_written_over_goes_unless_it_stands_for_another_task() {
    let w = world("done-built-on-ref", "T01");
    let (own, two) = ("refs/heads/task/9001-T01", "refs/heads/task/9001-T01+T02");
    w.change("??", "scripts/o.py", "o = 1\n");
    for r in [T01, own, two] {
        w.waits(r, OLD, "9001 T01: the build half");
    }
    w.log("builds-on", "9001 T01", &json!({"commit": OLD}));
    assert_eq!(w.done("T01", "9001 T01: the closing half").code, 0);
    let refs = [
        format!("update-ref {T01} {SHA}"),
        format!("delete {own} {OLD}"),
    ];
    assert_eq!(w.acts()[2..4], refs);
    assert!(!w.acts().contains(&format!("delete {two} {OLD}")));
}

#[test]
fn a_commit_git_refuses_leaves_nothing_staged_and_the_tree_held() {
    let w = world("done-hook", "T01");
    w.change("??", "scripts/n.py", "n = 1\n");
    w.says.borrow_mut().commit = Some("the hook says no".to_owned());
    let said = w.done("T01", "m");
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    assert!(said.stderr.contains("git commit failed") && said.stderr.contains("the hook says no"));
    let acts = w.acts();
    assert_eq!((acts.len(), acts[2].as_str()), (3, "reset -q"));
    assert_eq!(w.last("done"), Value::Null);
}

mod agents;
mod at_base;
pub mod bare;
mod branch;
mod delta;
mod e2e;
mod ejected;
mod found;
mod marks;
mod repair_held;
mod subset;
mod unread;
mod whole;

// A task its builder found already built ends with a `withdrawn` line on the pool's log, no done ref, the tree released and one line
// for the session.
#[test]
fn a_withdrawn_task_s_tree_is_logged_released_and_said_in_one_line() {
    let w = world("builder-done-withdrawn", "T01");
    let f = w.found("T01", "withdrawn").ok().unwrap();
    let evidence = "commit 0123abcd holds it";
    let said = f.withdrawn("0123456789abcdef", evidence, ", staging moved to it");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let want = format!("builder-done: 9001 T01 withdrawn as already built, committed as 0123456789, staging moved to it; {} freed - nothing owed\n", w.b1.display());
    assert_eq!(said.stdout, want);
    assert_eq!(w.acts(), ["release 9001 T01"]);
    let line = w.last("withdrawn");
    assert_eq!(
        (&line["commit"], &line["evidence"], &line["detail"]),
        (
            &json!("0123456789abcdef"),
            &json!(evidence),
            &json!("9001 T01")
        )
    );
}

// A lane repair its builder found already built, answered moot, ends with a `withdrawn` line naming the repair (no commit, no done
// ref), the tree released and one line for the session.
#[test]
fn a_mooted_repair_s_tree_is_logged_released_and_said_in_one_line() {
    let w = world("builder-done-mooted", "T01");
    let f = w.found("T01", "mooted").ok().unwrap();
    let answered = "repair-moot: r9 answered moot (on staging)\n";
    let said = f.mooted("r9", "fixed by 9b15", answered, "nothing owed");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let want = format!("builder-done: repair r9 answered moot as already built (repair-moot: r9 answered moot (on staging)); {} freed - nothing owed\n", w.b1.display());
    assert_eq!(said.stdout, want);
    assert_eq!(w.acts(), ["release 9001 T01"]);
    let line = w.last("withdrawn");
    assert_eq!(
        (&line["moot"], &line["evidence"], &line["commit"]),
        (&json!("r9"), &json!("fixed by 9b15"), &Value::Null)
    );
}

// A superseded batch's fix-up is kept under its tasks' done refs for a carry, which is named.
#[test]
fn a_superseded_batch_s_fix_up_is_kept_under_its_tasks_done_refs_for_a_carry() {
    let w = world("done-carry", "T01");
    let kept = w.found("T01", "9001 T01: kept").ok().unwrap();
    let kept = kept.kept_for_carry(SHA);
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let said = kept.stdout.contains(&format!("make carry COMMIT={SHA}"));
    assert!(said, "{}", kept.stdout);
    assert!(w.acts().contains(&format!("update-ref {T01} {SHA}")));
}

// The hand-in's command line, reached from its own crate (the `task` crate's dispatch test reaches it only through its `cli`): with
// no tasks it says its usage.
#[test]
fn the_hand_in_s_command_line_answers_bare() {
    let done = super::cli(&[], Path::new("/"));
    let usage = done.stderr.starts_with("usage: make builder-done");
    assert!(usage, "{}", done.stderr);
}
