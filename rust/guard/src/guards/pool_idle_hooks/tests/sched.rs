// A `SCHED_OK` PASS STANDS UNTIL ITS PICK CHANGES, IN A RECORD OF ITS OWN (470 T158, the tier review of lane-221's finding f284 on
// 470 T151). 468 T163 (the GM 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it is costing
// us a lot of extra turns and tokens") remembered each pick a `SCHED_OK` names, since a line satisfying one Stop alone named two
// unworkable picks at alternate Stops (463 T151's repair r224 and 470 T115 from ~04:10Z); it kept them in `pool-hold.json`, so at
// 2026-12-05T23:33:41Z 468 T228 and 470 T136 read as held for the GM's go (470 T151). The pass is now kept in `sched-pass.json`
// (`l7r_shared::sched_pass`), never a hold: the hold's file is left as it was, and the pick is named again once its state moves.
// GUARD_EDIT_OK: feature 470 T158 - a SCHED_OK's pass kept until its pick changes, outside pool-hold.json: its tests

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said};

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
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

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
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

// 468 T173 (tier finding f238 on T163), kept: a task a `SCHED_OK` passed over is named again once its hand-in moves - its done ref
// deleted at a carry, or the lane's log naming its commit (a batch) - since its state carries its hand-ins.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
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

// GUARD_EDIT_OK: feature 477 T18 - a pass set aside on a repair holding no tree ends once that repair holds its tree: its tests
// RED FIRST (477 T18; 476's shakedown 2026-12-06: 476 T56 set aside at 19:53Z for r291, which took its tree ~20:3xZ, and T56 sat
// passed over until the session cleared it by hand ~20:5xZ; again 476 T89 for r292): a task a `SCHED_OK` set aside because the
// handout yielded to an owed repair holding no tree is named again - by the Stop and in `make builder-next`'s ranking - once that
// repair holds its tree, though its own command and hand-ins read the same; a pass on any other ground stands.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_task_set_aside_for_a_repair_holding_no_tree_is_named_again_once_it_holds_one() {
    let (dir, clone) = world(
        "sched-yield",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    super::yields::owe(&clone, true);
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    let aside = || {
        crate::shared::builder_queue::policy::ranked(&clone, "")
            .passed
            .into_iter()
            .filter(|p| p.why.starts_with("set aside by a SCHED_OK"))
            .map(|p| p.name)
            .collect::<Vec<_>>()
    };
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
    assert!(
        matches!(&at("SCHED_OK: 451 T3 refused by builder-tree: the lane's owed repair 451 T9 (repair r266) holds no tree yet"), Said::Held(i) if i.tasks == "451 T4")
    );
    assert_eq!(at("SCHED_OK: 451 T4 waits on the GM's word"), Said::Quiet);
    // the repair still holds no tree: both stay set aside
    assert_eq!(at("done"), Said::Quiet);
    assert_eq!(aside(), ["451 T3", "451 T4"]);
    // r266 takes its tree: T3's ground is gone and it is named again; T4's pass, on another ground, stands
    std::fs::create_dir_all(dir.join("c-b2")).unwrap();
    let pool = serde_json::json!({"trees": [
        {"tree": dir.join("c-b0"), "feature": "451", "tasks": ["T5"], "since": ""},
        {"tree": dir.join("c-b1"), "feature": "", "tasks": [], "since": ""},
        {"tree": dir.join("c-b2"), "feature": "451", "tasks": ["T9"], "since": ""},
    ]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T3"));
    assert_eq!(aside(), ["451 T4"]);
}

// GUARD_EDIT_OK: feature 477 T19 - the SCHED_OK line naming the owed repair's id offered, and one citing a repair without it refused
// RED FIRST (477 T19; 477 T18's report): T18's pass ends with its repair's wait only where the `SCHED_OK` line names the repair's id
// whole, and a line paraphrasing the handout's yield without it stuck until `make pool-hold CLEAR=1`. The held Stop now offers the
// line to copy, the id in it, while a repair is owed holding no tree - and that line, used, ends its pass once the repair holds its tree.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_held_pick_is_offered_the_sched_ok_line_naming_the_owed_repair_and_it_ends_with_the_wait() {
    let (dir, clone) = world(
        "sched-offer",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    let line = "SCHED_OK: 451 T3 yields to the lane's owed repair 451 T9 (repair r266), which holds no tree yet";
    // no repair owed: no such line offered
    let said = at("done");
    assert!(!refusal(&said).unwrap().contains(line), "{said:?}");
    super::yields::owe(&clone, true);
    let said = at("done");
    assert!(
        refusal(&said).unwrap().contains(&format!("\n  {line}\n")),
        "{said:?}"
    );
    // the line, copied: T3 set aside, and named again once r266 holds its tree
    assert!(matches!(&at(line), Said::Held(i) if i.tasks == "451 T4"));
    assert!(matches!(&at("done"), Said::Held(i) if i.tasks == "451 T4"));
    std::fs::create_dir_all(dir.join("c-b2")).unwrap();
    let pool = serde_json::json!({"trees": [
        {"tree": dir.join("c-b0"), "feature": "451", "tasks": ["T5"], "since": ""},
        {"tree": dir.join("c-b1"), "feature": "", "tasks": [], "since": ""},
        {"tree": dir.join("c-b2"), "feature": "451", "tasks": ["T9"], "since": ""},
    ]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    let said = at("done");
    assert!(
        matches!(&said, Said::Held(i) if i.tasks == "451 T3"),
        "{said:?}"
    );
    // held by its tree, r266 is owed no more: no line offered for it
    assert!(
        !refusal(&said).unwrap().contains("(repair r266)"),
        "{said:?}"
    );
}

// RED FIRST (477 T19): a `SCHED_OK` citing a repair with no `r<n>` while the lane owes one holding no tree is refused, naming the id
// and the line with it, and nothing is recorded; with no repair owed, or a line on another ground, it passes over its pick as before.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_sched_ok_citing_a_repair_without_its_id_is_refused_while_one_is_owed() {
    let (_dir, clone) = world(
        "sched-unnamed",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    let at = |message: &str| judge(&stop(message), Some(&clone), 3);
    let line = "SCHED_OK: 451 T3 refused by builder-tree: the lane's owed repair holds no tree yet";
    // no repair owed: it passes over T3 as ever
    assert!(matches!(&at(line), Said::Held(i) if i.tasks == "451 T4"));
    std::fs::remove_file(clone.join(".git/sched-pass.json")).unwrap();
    super::yields::owe(&clone, true);
    let said = at(line);
    let block = refusal(&said).unwrap_or_default();
    assert!(block.contains("451 T9 (repair r266)"), "{said:?}");
    assert!(
        block.contains("\n  SCHED_OK: 451 T3 refused by builder-tree: the lane's owed repair holds no tree yet (repair r266)\n"),
        "{said:?}"
    );
    assert!(!clone.join(".git/sched-pass.json").exists());
    // a line on another ground, or one naming an id, is no such citation
    assert!(
        matches!(&at("SCHED_OK: 451 T3 waits on the GM's word"), Said::Held(i) if i.tasks == "451 T4")
    );
    assert!(matches!(
        &at("SCHED_OK: 451 T4 waits on repair r100's landing"),
        Said::Quiet
    ));
}

// The guard's own run over the same citation (lane-252's fix-up r296): the Stop is blocked naming the repair's id, its verdict
// recorded under its own rule.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn the_guard_blocks_a_sched_ok_citing_a_repair_without_its_id() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("sched-unnamed-run", "T3 fix crates=rust/guard files=-\n");
    super::yields::owe(&clone, true);
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let mut event = crate::protocol::Event {
        name: "Stop".to_owned(),
        input: stop(
            "SCHED_OK: 451 T3 refused by builder-tree: the lane's owed repair holds no tree yet",
        ),
    };
    let out = crate::protocol::run(&mut event, &[super::GUARD]).stdout;
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(
        out.contains("\"decision\":\"block\"") && out.contains("(repair r266)"),
        "{out}"
    );
}
