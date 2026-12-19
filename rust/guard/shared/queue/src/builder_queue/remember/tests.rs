// 468 T173: a task's remembered state names each hand-in ref of it with its commit and its hand-in's state on the lane (468 T178),
// so the memory ends when the hand-in moves on the lane.
// GUARD_EDIT_OK: feature 468 fix-up r234 - a test of HandIns::state reaching its hand-in refs

use std::fmt::Write as _;
use std::path::Path;

use super::HandIns;

fn git(at: &Path, args: &[&str]) -> String {
    let o = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(at)
            .args(args),
    )
    .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

#[test]
fn a_task_s_state_names_its_hand_in_and_the_lane_lines_naming_it() {
    let dir = l7r_base::tempdir::TempDir::new("builder-queue-remember");
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "one"]);
    let sha = git(&clone, &["rev-parse", "HEAD"]);
    git(&clone, &["update-ref", "refs/l7r/done/468-T5", &sha]);
    let common = clone.join(".git");
    let lane = format!(
        "{{\"event\": \"batch\", \"changes\": [\"{sha}\"]}}\n{{\"event\": \"eject\", \"change\": \"{}\"}}\n{{\"event\": \"batch\", \"changes\": [\"0000000\"]}}\n",
        &sha[..10]
    );
    std::fs::create_dir_all(common.join("l7r-lane")).unwrap();
    std::fs::write(common.join("l7r-lane/lane.jsonl"), lane).unwrap();
    let read = l7r_lane::lane_wake::Reading::new(common.clone());
    let mut hand_ins = HandIns::new(&common, read.hand_ins(), read.lane());
    assert_eq!(
        hand_ins.state("468", "T5", "make builder-brief T=T5"),
        format!("make builder-brief T=T5 hand-in refs/l7r/done/468-T5 {sha} ejected -> repair ")
    );
    // another task's state names no hand-in
    assert_eq!(hand_ins.state("468", "T6", "cmd"), "cmd");
}

// 468 T178 (tier finding f244): the remembered state is the hand-in's lane state, so a second `run` or a `push` over the same commit,
// the batch's state on the lane unchanged, keeps it; its landing changes it.
#[test]
fn a_run_or_push_over_a_held_hand_in_keeps_its_state_its_landing_moves_it() {
    let dir = l7r_base::tempdir::TempDir::new("builder-queue-remember-runs");
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "one"]);
    let sha = git(&clone, &["rev-parse", "HEAD"]);
    git(&clone, &["update-ref", "refs/heads/task/468-T7", &sha]);
    let common = clone.join(".git");
    std::fs::create_dir_all(common.join("l7r-lane")).unwrap();
    // its hand-in on the pool's log, read as the lane reads it
    std::fs::write(
        common.join(l7r_base::names::POOL_LOG),
        format!("{{\"event\": \"done\", \"handed_in\": true, \"detail\": \"468 T7\", \"commit\": \"{sha}\"}}\n"),
    )
    .unwrap();
    let short = &sha[..10];
    let mut lane = format!(
        "{{\"event\": \"batch\", \"batch\": \"lane-1\", \"changes\": [\"{sha}\"]}}\n{{\"event\": \"carry\", \"batch\": \"lane-1\"}}\n"
    );
    let at = |lane: &str| {
        std::fs::write(common.join("l7r-lane/lane.jsonl"), lane).unwrap();
        let read = l7r_lane::lane_wake::Reading::new(common.clone());
        HandIns::new(&common, read.hand_ins(), read.lane()).state("468", "T7", "cmd")
    };
    let held = at(&lane);
    assert_eq!(
        held,
        format!("cmd hand-in refs/heads/task/468-T7 {sha} in batch lane-1")
    );
    for line in [
        format!(
            "{{\"event\": \"run\", \"batch\": \"lane-1\", \"code\": 1, \"set\": [\"{short}\"]}}\n"
        ),
        format!(
            "{{\"event\": \"run\", \"batch\": \"lane-1\", \"code\": 0, \"set\": [\"{short}\"]}}\n"
        ),
        format!("{{\"event\": \"push\", \"batch\": \"lane-1\", \"set\": [\"{short}\"]}}\n"),
    ] {
        lane.push_str(&line);
        assert_eq!(at(&lane), held, "{line}");
    }
    writeln!(
        lane,
        "{{\"event\": \"landed\", \"batch\": \"lane-1\", \"landed\": [\"{sha}\"]}}"
    )
    .unwrap();
    assert_eq!(
        at(&lane),
        format!("cmd hand-in refs/heads/task/468-T7 {sha} landed")
    );
}

// GUARD_EDIT_OK: feature 477 T18 - a test of Waits, the owed repairs a pass's line names
// 477 T18: a pass's line naming an owed repair holding no tree adds it to the state; a line naming none, or a repair not owed, adds
// nothing; the repair holding its tree, nothing.
#[test]
fn a_line_naming_an_owed_repair_holding_no_tree_waits_on_it_until_it_holds_one() {
    let dir = l7r_base::tempdir::TempDir::new("builder-queue-remember-waits");
    let clone = dir.join("c");
    let common = clone.join(".git");
    std::fs::create_dir_all(clone.join("specs/451-x")).unwrap();
    std::fs::create_dir_all(common.join("l7r-lane")).unwrap();
    std::fs::write(
        common.join("l7r-lane/repairs.jsonl"),
        "{\"utc\": \"2026-12-06T01:20:00Z\", \"repair\": \"r266\", \"feature\": \"451-x\", \"tasks\": [\"T9\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234566\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}\n",
    )
    .unwrap();
    std::fs::write(
        common.join("l7r-lane/lane.jsonl"),
        "{\"utc\": \"2026-12-06T01:20:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234566\", \"repair\": \"r266\", \"why\": \"red\"}\n",
    )
    .unwrap();
    let line = "451 T3 refused: the lane's owed repair 451 T9 (repair r266) holds no tree yet";
    let mut w = super::Waits::new(&common, &[]);
    assert_eq!(w.on(line), " waits on r266");
    assert_eq!(w.on("451 T3 waits on the GM's word"), "");
    assert_eq!(w.on("451 T3 refused for r12"), "");
    let held = [l7r_base::builder_pool::Tree {
        tree: dir.join("c-b2"),
        feature: "451".to_owned(),
        tasks: vec!["T9".to_owned()],
        since: String::new(),
    }];
    // its state no longer the one kept with the pass: the repair is owed no more, its tree named instead (477 T240)
    assert_eq!(
        super::Waits::new(&common, &held).on(line),
        " waits on c-b2 451 T9"
    );
}

// GUARD_EDIT_OK: feature 477 T240 - a test of Waits naming the pool tree a pass's line names, so the pass ends when it frees
// RED FIRST (477 T240): a pass's line naming a task a pool tree holds (`451 T5`'s builder) or the tree itself (`b0`) adds that
// tree's hold to the state, so the pass ends once the tree frees or is taken for other work; a free tree, a tree the line does not
// name, and a name only inside a longer word add nothing.
#[test]
fn a_line_naming_a_held_tree_or_its_task_waits_on_that_tree() {
    let dir = l7r_base::tempdir::TempDir::new("builder-queue-remember-tree");
    let common = dir.join("c/.git");
    std::fs::create_dir_all(&common).unwrap();
    let tree = |name: &str, feature: &str, tasks: &[&str]| l7r_base::builder_pool::Tree {
        tree: dir.join("c/.worktrees").join(name),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    };
    let held = [
        tree("b0", "451", &["T5"]),
        tree("b1", "", &[]),
        tree("b2", "452", &["T7", "T8"]),
    ];
    let mut w = super::Waits::new(&common, &held);
    assert_eq!(
        w.on("451 T3 overlaps 451 T5's builder"),
        " waits on b0 451 T5"
    );
    assert_eq!(
        w.on("451 T3 waits for b2 to free"),
        " waits on b2 452 T7 452 T8"
    );
    assert_eq!(w.on("451 T3 waits on 452 T8"), " waits on b2 452 T7 452 T8");
    assert_eq!(w.on("451 T3 waits on 451 T50, b1 and lab0"), "");
    // the tree freed: nothing, so the state kept with it reads otherwise
    let freed = [tree("b0", "", &[])];
    assert_eq!(
        super::Waits::new(&common, &freed).on("451 T3 overlaps 451 T5's builder"),
        ""
    );
}
