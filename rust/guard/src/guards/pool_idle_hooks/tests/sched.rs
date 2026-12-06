//! A `SCHED_OK` PASS STANDS UNTIL ITS PICK CHANGES, IN A RECORD OF ITS OWN (470 T158, the tier review of lane-221's finding f284 on
//! 470 T151). 468 T163 (the GM 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it is costing
//! us a lot of extra turns and tokens") remembered each pick a `SCHED_OK` names, since a line satisfying one Stop alone named two
//! unworkable picks at alternate Stops (463 T151's repair r224 and 470 T115 from ~04:10Z); it kept them in `pool-hold.json`, so at
//! 2026-12-05T23:33:41Z 468 T228 and 470 T136 read as held for the GM's go (470 T151). The pass is now kept in `sched-pass.json`
//! (`l7r_shared::sched_pass`), never a hold: the hold's file is left as it was, and the pick is named again once its state moves.
// GUARD_EDIT_OK: feature 470 T158 - a SCHED_OK's pass kept until its pick changes, outside pool-hold.json: its tests

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said};

#[test]
fn a_sched_ok_naming_two_picks_leaves_the_pool_hold_unchanged() {
    let (_dir, clone) = world(
        "sched-once",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\nT6 fix crates=rust/guard/x files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n- [ ] T6 open\n",
    );
    let file = clone.join(".git/pool-hold.json");
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    // no hold stands: the line writes none
    assert!(
        matches!(&at("SCHED_OK: 451 T3 and 451 T4 wait on the GM's word"), Said::Held(i) if i.tasks == "451 T6")
    );
    assert!(!file.exists());
    // a hold of make pool-hold's stands: the line leaves its file as it was, byte for byte
    let held =
        "{\"tasks\": [{\"name\": \"451 T6\", \"reason\": \"the GM's go\", \"utc\": \"u\"}]}\n";
    put(&file, held);
    assert_eq!(at("done"), Said::Quiet);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), held);
}

#[test]
fn a_sched_ok_s_pass_stands_for_its_pick_until_the_pick_changes() {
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
    // T4 passed over in its turn: T3 stays passed over, not named again (the alternation complained of)
    assert_eq!(at("SCHED_OK: 451 T4 waits on its review"), Said::Quiet);
    // and a later stop with no line names neither
    assert_eq!(refusal(&at("done")), None);
    assert!(!clone.join(".git/pool-hold.json").exists());
    // T3's state changes (its queue line moved to another crate): named again
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix crates=rust/gate/crates/x files=-\nT4 fix crates=rust/gate files=-\n",
    );
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
}

fn git(at: &std::path::Path, args: &[&str]) -> String {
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
    String::from_utf8_lossy(&ok.stdout).trim().to_owned()
}

/// 468 T173 (tier finding f238 on T163), kept: a task a `SCHED_OK` passed over is named again once its hand-in moves - its done ref
/// deleted at a carry, or the lane's log naming its commit (a batch) - since its state carries its hand-ins.
#[test]
fn a_task_passed_over_is_named_again_once_its_hand_in_moves() {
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
    let head = git(&clone, &["rev-parse", "HEAD"]);
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
    assert!(
        matches!(&at("SCHED_OK: 451 T3 waits on its hand-in's batch"), Said::Held(i) if i.tasks == "451 T4")
    );
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T4"));
    // the lane's log names its hand-in's commit (a batch formed over it): named again
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!("{{\"event\": \"batch\", \"batch\": \"451-1\", \"changes\": [\"{head}\"]}}\n"),
    );
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
    assert!(
        matches!(&at("SCHED_OK: 451 T3 waits on its batch"), Said::Held(i) if i.tasks == "451 T4")
    );
    // its done ref deleted (carried): named again
    git(&clone, &["update-ref", "-d", "refs/l7r/done/451-T3"]);
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
}
