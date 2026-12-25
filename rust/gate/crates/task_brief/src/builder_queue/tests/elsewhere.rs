// `make queue-add WAITS=<feature>:T<n>` takes a wait on another feature's task, as the queue's format and the policy read one.

use l7r_gate_core::ci::fixtures::{git, put};

use super::ask;
use crate::told::layout_world;

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_wait_on_another_feature_s_task_is_queued_and_one_with_no_box_refused() {
    let (_dir, root) = layout_world("queue-add-elsewhere");
    put(&root, "specs/9002-y/tasks.md", "- [ ] T40 the split\n");
    put(&root, "specs/9002-y/tasks-done.md", "- [x] T39 landed\n");
    put(
        &root,
        l7r_records::features::moved::MAP,
        "9003 T5\t9001 T02\t2026-12-16\n9003 T6\t9002 T40\t2026-12-16\n9003 T7\tS1\t2026-12-25\n",
    );
    let add = |t: &str, w: &str| ask("queue-add", &[t, "9001", "fix", "", "", "", "", w], &root);
    let said = add("T01", "9002:T40,9002:T39");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let line = ": T01 fix crates=- files=- waits=9002:T40,9002:T39\n";
    assert!(said.stdout.ends_with(line), "{}", said.stdout);
    let listed = ask("queue", &["9001"], &root).stdout;
    let why = "waiting on 9002:T40 (another feature's task: its box not yet ticked)\n";
    assert!(listed.contains(why), "{listed}");
    // the line's own feature named, and a task moved since, into it or another
    let said = add("T01", "9001:T03,9003:T5,9003:T6");
    assert_eq!(said.code, 0, "{}", said.stderr);
    // a task moved to a standalone one
    put(
        &root,
        "specs/open/standalone-tasks/S1.md",
        "---\nid: S1\ntitle: one\n---\n",
    );
    let said = add("T01", "9003:T7");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let at = root.join("specs/9001-x/queue.txt");
    let before = std::fs::read_to_string(&at).unwrap();
    for (wait, why) in [
        ("9002:T41", "waits=9002:T41: T41 has no box in specs/9002-y/tasks.md or tasks-done.md - file it first (make task-add F=9002), or name the task meant"),
        ("9009:T1", "waits=9009:T1: no feature 9009 in this tree"),
        ("9001:T77", "waits=9001:T77: T77 has no box in specs/9001-x/tasks.md or tasks-done.md - "),
        ("T40", "another feature's is <feature>:T40"),
    ] {
        let said = add("T01", wait);
        assert_eq!(said.code, 2, "{}", said.stdout);
        assert!(said.stderr.contains(why), "{}", said.stderr);
    }
    assert_eq!(std::fs::read_to_string(&at).unwrap(), before);
    // at `staged`, a feature `staging` alone holds
    put(&root, "specs/9004-z/tasks.md", "- [ ] T1 filed\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9004 filed"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    std::fs::remove_dir_all(root.join("specs/9004-z")).unwrap();
    assert_eq!(add("T02", "9004:T1").code, 2);
    put(
        &root,
        "docs/settings/switches.json",
        r#"{"hand-in-base": {"state": "staged", "why": "a test"}}"#,
    );
    let said = add("T02", "9004:T1");
    assert_eq!(said.code, 0, "{}", said.stderr);
}
