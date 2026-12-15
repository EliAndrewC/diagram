//! A TASK THAT BUILDS THE ROUND ARBITER'S TOOLING FIX IS BRIEFED TO HAND IT IN (468 T160): a line naming `ask:<trigger>` whose fix is
//! open in any feature's `arbiter.jsonl` (no `done` or `declined` row of `make arbiter-fix-done` since) puts `ARBITER_FIX=` on the
//! block's `make builder-done` line. 468 T156 and T157 cited their rulings in their lines, their briefs named no `ARBITER_FIX=`, and
//! batch lane-170 refused 463's ticks on the open fix and ejected 463's chain (2026-12-05, 9.2 min).

use l7r_gate_core::ci::fixtures::{git, put};

use super::{env, real_length, run, words, world, TASKS};

const STAGING: &str = "refs/heads/staging";

/// The fixture's tasks with T50 citing `ask:9002-stuck` twice (open, in another feature's record) and T51 `ask:9001-fixed` (made).
fn cited(root: &std::path::Path) {
    let lines = format!("{TASKS}- [ ] T50 [bugfix] the tier is stuck (ruling ask:9002-stuck, 2026-12-05, process-fault): mend it as ask:9002-stuck asks\n- [ ] T51 [bugfix] the lane stopped (ruling ask:9001-fixed): mend it\n");
    put(root, "specs/9001-x/tasks.md", &lines);
    let open = |t: &str| {
        format!("{{\"trigger\": \"{t}\", \"kind\": \"ask\", \"ruling\": \"process-fault\", \"fix\": \"open\", \"tooling_fix\": \"the tier ejects no innocent change\"}}\n")
    };
    put(root, "specs/9002-y/tasks.md", "# Tasks\n");
    put(root, "specs/9002-y/arbiter.jsonl", &open("ask:9002-stuck"));
    let made = format!(
        "{}{{\"fix_of\": \"ask:9001-fixed\", \"status\": \"done\", \"note\": \"built\"}}\n",
        open("ask:9001-fixed")
    );
    put(root, "specs/9001-x/arbiter.jsonl", &made);
}

const HAND_IN: &str = "MSG=\"<subject>\" ARBITER_FIX=\"ask:9002-stuck\" NOTE=\"<what was built>\" TEST=<its test>` [GUARD=\"<why>\"]";

#[test]
fn a_line_citing_an_open_ask_is_briefed_to_hand_its_fix_in() {
    let (dir, root) = world("brief-arbiter");
    let mut e = env(&dir);
    e.cap = 3;
    cited(&root);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(HAND_IN), "{}", said.stdout);
    // cited twice, named once
    assert_eq!(
        said.stdout.matches("ask:9002-stuck").count(),
        1,
        "{}",
        said.stdout
    );
    assert!(real_length(&said.stdout, &dir) < 2000, "{}", said.stdout);
    // a made fix (its done row) and a line citing no ask owe nothing
    for t in ["T51", "T03"] {
        let said = run(&words(&[t, "9001", "fix"]), &root, &e, "");
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert!(!said.stdout.contains("ARBITER_FIX"), "{}", said.stdout);
    }
}

/// At `staged` the record is read where the lines are, on `staging`: the clone's own files lack the ruling's rows.
#[test]
fn at_staged_the_open_fix_is_read_on_staging() {
    let (dir, root) = world("brief-arbiter-staged");
    let mut e = env(&dir);
    e.cap = 2;
    e.staged = true;
    git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
    cited(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the rulings filed"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["rm", "-q", "specs/9002-y/arbiter.jsonl"]);
    git(&root, &["commit", "-qm", "the clone's own record lacks it"]);
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(HAND_IN), "{}", said.stdout);
    let said = run(&words(&["T51", "9001", "fix"]), &root, &e, "");
    assert!(!said.stdout.contains("ARBITER_FIX"), "{}", said.stdout);
}

/// A fix already made by ANOTHER task, its `pending` row naming that task in the ruling's record (486 T16, plan D8), is not briefed
/// again (477 T190): 477 T190's line named `ask:r376-t24-unrevertable` as the example of its gap, its brief put that trigger on its
/// hand-in line, and the hand-in would have moved the fix 477 T187 built onto T190. A fix pending on the task's own hand-in (a
/// repair's brief of the same task) is still named.
#[test]
fn a_fix_pending_on_another_task_is_not_briefed_again() {
    let (dir, root) = world("brief-arbiter-pending");
    let mut e = env(&dir);
    e.cap = 3;
    cited(&root);
    let log = root.join("specs/9002-y/arbiter.jsonl");
    let ruled = std::fs::read_to_string(&log).unwrap();
    let on = |task: &str| {
        format!("{ruled}{{\"fix_of\": \"ask:9002-stuck\", \"status\": \"pending\", \"note\": \"built\", \"test\": \"tests/t.sh\", \"task\": \"{task}\"}}\n")
    };
    std::fs::write(&log, on("9002 T07")).unwrap();
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("ARBITER_FIX"), "{}", said.stdout);
    std::fs::write(&log, on("9001 T50")).unwrap();
    let said = run(&words(&["T50", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(HAND_IN), "{}", said.stdout);
}
