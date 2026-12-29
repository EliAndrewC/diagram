// A fix-up handed in after the lane ended its batch, and carried from a pool tree. The refs that keep it would wait for a carry into the
// coordinator's tree that never comes, the batch being gone, and its tasks would read as waiting on a carry for good. The carry of such
// a commit, from any tree, therefore parks them at `refs/karo/fixup-ended/<batch>`.

use karo_gate_core::ci::fixtures::{git, put};
use serde_json::json;

use super::super::super::folded::KEPT;
use super::super::super::tests::has;
use super::super::cli;
use super::{done, hold, trees, waiting};

// Writes the lane's files for the fix-up r124 of batch lane-78, answered by the done commit `sha`. With `ended`, the batch then ended
// as superseded.
fn lane(common: &std::path::Path, sha: &str, ended: bool) {
    let entry = json!({"repair": "r124", "kind": "fixup", "batch": "lane-78", "tasks": ["T01"], "why": "fixup"});
    put(common, "karo-lane/repairs.jsonl", &format!("{entry}\n"));
    let mut log = format!(
        "{}\n{}\n",
        json!({"event": "batch", "batch": "lane-78", "changes": []}),
        json!({"event": "fixup", "batch": "lane-78", "repair": "r124"})
    );
    if ended {
        log.push_str(
            &json!({"event": "landed", "batch": "lane-78", "ended": {"why": "superseded"}})
                .to_string(),
        );
        log.push('\n');
    }
    put(common, "karo-lane/lane.jsonl", &log);
    let pool = std::fs::read_to_string(common.join("builder-pool.log")).unwrap_or_default();
    let answer = json!({"event": "done", "commit": sha, "repair_of": "r124"});
    put(common, "builder-pool.log", &format!("{pool}{answer}\n"));
}

#[test]
fn an_ended_batch_s_fix_up_carried_from_a_pool_tree_is_parked_off_its_task_branch() {
    let (dir, root, builder) = trees("carry-ended-fixup");
    git(&builder, &["checkout", "-q", "--detach"]);
    hold(&root, &builder, "T01");
    put(&builder, "rust/fixed.rs", "fn fixed() {}\n");
    let sha = done(&root, "T01", "9001 T01: lane-78's fix-up");
    let common = root.join(".git");
    let scratch = dir.join("scratch");
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &scratch.to_string_lossy(),
        ],
    );
    // its batch still awaits it: the ref stays for the coordinator's carry, as any done commit's does
    lane(&common, &sha, false);
    let said = cli(&[String::new(), sha.clone()], &scratch);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "refs/heads/task/9001-T01 kept\n");
    assert_eq!(waiting(&root), "refs/heads/task/9001-T01");
    // the batch ended, but the parking ref cannot be written since a ref stands below it: nothing is parked and the ref stays
    lane(&common, &sha, true);
    let blocker = format!("{KEPT}lane-78/x");
    git(&root, &["update-ref", &blocker, &sha]);
    let said = cli(&[String::new(), sha.clone()], &scratch);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(&said.stdout, "refs/heads/task/9001-T01 kept\n");
    assert_eq!(waiting(&root), "refs/heads/task/9001-T01");
    git(&root, &["update-ref", "-d", &blocker]);
    // the batch ended: the carry closes it, with the commit kept off the refs that a carry spends
    let said = cli(&[String::new(), sha.clone()], &scratch);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    has(
        &said.stdout,
        &format!("; fix-up r124's batch lane-78 has ended, so this carry closes it: refs/heads/task/9001-T01 parked at {KEPT}lane-78\n"),
    );
    assert_eq!(waiting(&root), "");
    assert_eq!(git(&root, &["rev-parse", &format!("{KEPT}lane-78")]), sha);
}
