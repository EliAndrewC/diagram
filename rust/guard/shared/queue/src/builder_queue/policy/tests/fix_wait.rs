// A task waiting on its feature's open tooling fix: passed over where the fix would refuse its tick (477 T643), offered where the
// fix is being worked and the ruling is about another task (494 T75).

use std::path::Path;

use super::*;

const FAITHFUL: &str = "## Review history\n\n- 2026-12-01, round 1: FAITHFUL.\n";

fn git(clone: &Path, args: &[&str]) {
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(clone)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(ran.status.success(), "{args:?}");
}

// GUARD_EDIT_OK: feature 477 T643 - a task whose hand-in its feature's open tooling fix would refuse is passed over
// 477 T643: a task of a feature whose round-arbiter tooling fix is open on origin/main is passed over, said with the fix - its
// hand-in's tick would be refused for it - while the task whose line cites the fix's trigger builds it and is offered; once a
// hand-in settles the fix on `staging`, where a handout is applied, the rest is offered again. WHY: on 2026-12-16 477's builders
// held the trees on tasks whose hand-ins ask:lane-551-dead-attempt refused, its own task 477 T625 given none.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_task_whose_hand_in_its_feature_s_open_tooling_fix_refuses_is_passed_over() {
    let (_dir, clone) = world("fix-wait", "");
    answered(&clone);
    let git = |args: &[&str]| git(&clone, args);
    put(
        &clone.join("specs/9102-fixed/spec.md"),
        &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
    );
    put(
        &clone.join("specs/9102-fixed/tasks.md"),
        "- [ ] T1 plain work\n- [ ] T2 the round arbiter's fix (ask:x-stuck)\n",
    );
    let open =
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n";
    put(&clone.join("specs/9102-fixed/arbiter.jsonl"), open);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "ruled"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let r = ranked(&clone, "");
    let all = names(&r.work);
    assert!(all.contains(&"9102 T2".to_owned()), "{all:?}");
    assert!(!all.contains(&"9102 T1".to_owned()), "{all:?}");
    let why = r
        .passed
        .iter()
        .find(|p| p.name == "9102 T1")
        .map(|p| p.why.clone());
    assert!(
        why.as_deref()
            .is_some_and(|w| w.contains("ask:x-stuck (open, not yet made)")),
        "{why:?}"
    );
    // `staging` holding the fix open too: T1 still waits
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let all = names(&ranked(&clone, "").work);
    assert!(!all.contains(&"9102 T1".to_owned()), "{all:?}");
    // T2's hand-in settled the fix on staging: T1's tick is refused no more there
    put(
        &clone.join("specs/9102-fixed/arbiter.jsonl"),
        &format!(
            "{open}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"task\": \"9102 T2\"}}\n"
        ),
    );
    git(&["commit", "-qam", "handed in"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let all = names(&ranked(&clone, "").work);
    assert!(all.contains(&"9102 T1".to_owned()), "{all:?}");
}

// GUARD_EDIT_OK: feature 494 T75 - a task its feature's open tooling fix no longer refuses, the fix being worked, is offered
// 494 T75: where a builder works the fix's task, or it is prioritized, the fix refuses the ruling's own task alone, so the queue
// offers the feature's others. WHY: on 2026-12-19 490 T94 waited about 50 minutes on the fix of a ruling on 490 T92.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_tooling_fix_being_worked_passes_over_the_ruling_s_task_alone() {
    let (_dir, clone) = world("fix-worked", "");
    answered(&clone);
    let git = |args: &[&str]| git(&clone, args);
    for feature in ["9102-ruled", "9103-fixes"] {
        put(
            &clone.join(format!("specs/{feature}/spec.md")),
            &format!("# A feature\n\n**Status**: Open\n\n{FAITHFUL}"),
        );
    }
    put(
        &clone.join("specs/9102-ruled/tasks.md"),
        "- [ ] T92 ruled on\n- [ ] T94 no part in it\n",
    );
    put(
        &clone.join("specs/9103-fixes/tasks.md"),
        "- [ ] T21 the close-out's rule (ask:t92-row)\n",
    );
    put(
        &clone.join("specs/9102-ruled/arbiter.jsonl"),
        "{\"trigger\": \"ask:t92-row\", \"fix\": \"open\", \"tooling_fix\": \"count the row\"}\n",
    );
    git(&["add", "-A"]);
    git(&["commit", "-qm", "ruled"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let offered = |name: &str| names(&ranked(&clone, "").work).contains(&name.to_owned());
    assert!(!offered("9102 T92") && !offered("9102 T94"));
    let common = clone.join(".git");
    let b1 = clone.join(".worktrees/b1").to_string_lossy().into_owned();
    l7r_base::builder_pool::write(&common, &[tree(&b1, "9103", &["T21"])]).unwrap();
    assert!(!offered("9102 T92"));
    assert!(offered("9102 T94"));
    // prioritized, no builder on it yet: the same
    l7r_base::builder_pool::write(&common, &[]).unwrap();
    assert!(!offered("9102 T94"));
    let first = ["9103 T21".to_owned()];
    l7r_lane::pool_hold::run::write_priority(&common, &first, "now").unwrap();
    assert!(!offered("9102 T92"));
    assert!(offered("9102 T94"));
}
