//! 468 T173: a task's remembered state names each hand-in ref of it with its commit and the lane log's lines naming that commit, so
//! the memory ends when the hand-in moves on the lane.
// GUARD_EDIT_OK: feature 468 fix-up r234 - a test of HandIns::state reaching its hand-in refs

use std::path::Path;

use super::HandIns;

fn git(at: &Path, args: &[&str]) -> String {
    let o = crate::spawn::output(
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
    let dir = crate::tempdir::TempDir::new("builder-queue-remember");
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
    let mut hand_ins = HandIns::new(&common);
    assert_eq!(
        hand_ins.state("468", "T5", "make builder-brief T=T5"),
        format!("make builder-brief T=T5 hand-in refs/l7r/done/468-T5 {sha} 2")
    );
    // another task's state names no hand-in
    assert_eq!(hand_ins.state("468", "T6", "cmd"), "cmd");
}
