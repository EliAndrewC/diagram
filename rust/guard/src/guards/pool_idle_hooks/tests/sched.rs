//! RED FIRST (468 T163; the GM 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it is costing us
//! a lot of extra turns and tokens"): a `SCHED_OK` satisfied one Stop only, so two picks that could not be worked were named in turn,
//! each Stop a forced turn - from ~04:10Z 463 T151 (repair r224) and 470 T115 alternately. A `SCHED_OK` is now remembered for the
//! pick it names, with its reason, until that pick's state changes.
// GUARD_EDIT_OK: feature 468 T163 - the remembered SCHED_OK's tests

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said};

#[test]
fn a_sched_ok_is_remembered_for_its_pick_until_the_pick_changes() {
    let (_dir, clone) = world(
        "sched-kept",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
    // T3 passed over: T4 named in its place
    assert!(
        matches!(&at("SCHED_OK: 451 T3 waits on the GM's word"), Said::Held(i) if i.tasks == "451 T4")
    );
    // T4 passed over in its turn: T3 stays passed over, not named again (the old code named it, the alternation complained of)
    assert_eq!(at("SCHED_OK: 451 T4 waits on its review"), Said::Quiet);
    // and a later stop with no line names neither
    assert_eq!(refusal(&at("done")), None);
    // T3's state changes (its queue line moved to another crate): named again
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix crates=rust/gate/crates/x files=-\nT4 fix crates=rust/gate files=-\n",
    );
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
}

fn git(at: &std::path::Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(at)
        .args(args)
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

/// RED FIRST (468 T173, tier finding f238 on T163): a task remembered by a `SCHED_OK` is named again once its hand-in moves - its
/// done ref deleted at a carry, or the lane's log naming its commit (a batch, an eject) - where the old state (its handout command)
/// read the same through both, so it stayed passed over until `make pool-hold CLEAR=1`.
#[test]
fn a_task_set_aside_is_named_again_once_its_hand_in_moves() {
    let (_dir, clone) = world(
        "sched-hand-in",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-qm", "base"]);
    git(&clone, &["update-ref", "refs/l7r/done/451-T3", "HEAD"]);
    let head = String::from_utf8(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
    assert!(
        matches!(&at("SCHED_OK: 451 T3 waits on its hand-in's batch"), Said::Held(i) if i.tasks == "451 T4")
    );
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T4"));
    // the lane's log names its hand-in's commit (a batch formed over it): named again
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!(
            "{{\"event\": \"batch\", \"batch\": \"451-1\", \"changes\": [\"{}\"]}}\n",
            head.trim()
        ),
    );
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
    assert!(
        matches!(&at("SCHED_OK: 451 T3 waits on its batch"), Said::Held(i) if i.tasks == "451 T4")
    );
    // its done ref deleted (carried): named again
    git(&clone, &["update-ref", "-d", "refs/l7r/done/451-T3"]);
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
}
