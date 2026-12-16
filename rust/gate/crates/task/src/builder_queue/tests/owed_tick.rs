// The tasks `make builder-next` lists apart as owed their tick or their promotion (464 T37, T80), moved out of `tests.rs` at
// the 1,000-line bar by 485 T143.

use super::{ask, common_of, queued};

// 464 T37: a task whose hand-in is already on origin/main, its box open, is passed over and listed apart as owed its tick.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_task_whose_hand_in_is_on_origin_main_is_listed_as_owed_its_tick() {
    let (_dir, root, _e, _tree) = queued("queue-owed");
    let git = |args: &[&str]| {
        let o = l7r_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args),
        )
        .unwrap();
        assert!(o.status.success());
        String::from_utf8_lossy(&o.stdout).trim().to_owned()
    };
    let sha = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let log = common_of(&root).join(l7r_shared::builder_queue::LOG);
    let lines = std::fs::read_to_string(&log).unwrap()
        + &format!(
            "{{\"event\":\"done\",\"detail\":\"9001 T05\",\"commit\":\"{sha}\",\"handed_in\":true}}\n"
        );
    std::fs::write(&log, lines).unwrap();
    let said = ask("builder-next", &["9001"], &root).stdout;
    let want = format!("  owed its tick, passed over - its hand-in already on develop or origin/main, its box open:\n    make tick F=9001 T=T05 NOTE=\"<what was verified>\"   (9001 T05: its done line's {} is on origin/main)\n", &sha[..10]);
    assert!(said.contains(&want), "{said}");
}

// 464 T80: a task whose hand-in is on staging, not origin/main, its box open, is passed over and listed apart - owed its promotion
// since 477 T198 ticks a box when its work reaches develop (477 T203); once develop holds it, its box still open, it is owed its tick.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_task_whose_hand_in_is_on_staging_is_owed_its_promotion_and_on_develop_its_tick() {
    let (_dir, root, _e, _tree) = queued("queue-landing");
    let git = |args: &[&str]| {
        let o = l7r_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args),
        )
        .unwrap();
        assert!(o.status.success());
        String::from_utf8_lossy(&o.stdout).trim().to_owned()
    };
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "9001 T05: handed in",
    ]);
    let sha = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let log = common_of(&root).join(l7r_shared::builder_queue::LOG);
    let lines = std::fs::read_to_string(&log).unwrap()
        + &format!(
            "{{\"event\":\"done\",\"detail\":\"9001 T05\",\"commit\":\"{sha}\",\"handed_in\":true}}\n"
        );
    std::fs::write(&log, lines).unwrap();
    let said = ask("builder-next", &["9001"], &root).stdout;
    let want = format!("  handed in, owed its promotion, passed over - its hand-in on staging alone, its box ticked when it reaches develop:\n    9001 T05: its done line's {} is on staging, not yet on develop\n", &sha[..10]);
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("make tick F=9001 T=T05"), "{said}");
    // develop takes it, its box still open: the promotion's tick was refused, so it is owed its tick
    git(&["update-ref", "refs/heads/develop", "HEAD"]);
    let said = ask("builder-next", &["9001"], &root).stdout;
    let want = format!("    make tick F=9001 T=T05 NOTE=\"<what was verified>\"   (9001 T05: its done line's {} is on develop)\n", &sha[..10]);
    assert!(said.contains(&want), "{said}");
    assert!(!said.contains("owed its promotion"), "{said}");
}
