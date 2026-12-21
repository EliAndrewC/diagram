// 489 T06: make's task arguments read through the task map at each command's places, and left alone where none moved.

use super::resolved;
use l7r_base::tempdir::TempDir;
use l7r_records::features::moved::MAP;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn each_command_s_feature_and_tasks_are_read_where_the_task_moved() {
    let root = TempDir::new("gate-moved-args");
    std::fs::create_dir_all(root.join("specs")).unwrap();
    std::fs::write(root.join(MAP), "477 T241\t489 T7\t2026-12-17\n").unwrap();
    let got = |w: &[&str]| resolved(&words(w), &root).map(|(a, _)| a);
    let want = |w: &[&str]| Some(words(w));
    for verb in [
        "tick",
        "task-start",
        "task-unstart",
        "task-withdraw",
        "task-tag",
    ] {
        assert_eq!(
            got(&[verb, "477", "T241", "x"]),
            want(&[verb, "489", "T7", "x"])
        );
    }
    assert_eq!(
        got(&["builder-brief", "T241", "477-lane", "fix"]),
        want(&["builder-brief", "T7", "489", "fix"])
    );
    assert_eq!(
        got(&["builder-tree", "take", "T241", "477"]),
        want(&["builder-tree", "take", "T7", "489"])
    );
    assert_eq!(
        got(&["land", "--hand-in", "T241,T5", "477"]),
        want(&["land", "--hand-in", "T7,477:T5", "489"])
    );
    assert_eq!(
        got(&["plan", "decide", "477", "T241"]),
        want(&["plan", "decide", "489", "T7"])
    );
    // 489 T27: the plan review's record of one task (`make plan-verdict`'s `record-task`)
    assert_eq!(
        got(&[
            "plan",
            "record-task",
            "477",
            "T241",
            "f.json",
            "--as",
            "spec-fidelity"
        ]),
        want(&[
            "plan",
            "record-task",
            "489",
            "T7",
            "f.json",
            "--as",
            "spec-fidelity"
        ])
    );
    let (_, said) = resolved(&words(&["plan", "section", "477", "T241"]), &root).unwrap();
    assert_eq!(
        said,
        "plan: F=477 T=T241 moved (specs/task-map.tsv): read as F=489 T=T7\n"
    );
    // a form that names no task, an unmoved task, a missing word: as written
    assert_eq!(got(&["tick", "--land-check", "477", "T241"]), None);
    assert_eq!(got(&["plan", "delta", "477"]), None);
    assert_eq!(got(&["builder-tree", "landed", "477", "T241"]), None);
    assert_eq!(got(&["task-start", "477", "T5"]), None);
    assert_eq!(got(&["task-start", "477"]), None);
    assert_eq!(got(&[]), None);
}

// The binary's `cli` runs the command on the resolved words and says so first: a moved task's plan section asked by its old
// reference is asked of its new feature (here one with no directory, so the plan's own refusal follows the line).
#[test]
fn the_binary_runs_the_resolved_command_and_says_what_it_read() {
    let root = TempDir::new("gate-moved-cli");
    std::fs::create_dir_all(root.join("specs")).unwrap();
    std::fs::write(root.join(MAP), "477 T241\t999 T1\t2026-12-17\n").unwrap();
    let reply = crate::cli_at(&words(&["plan", "section", "477", "T241"]), &root);
    assert!(
        reply
            .stderr
            .starts_with("plan: F=477 T=T241 moved (specs/task-map.tsv): read as F=999 T=T1\n"),
        "{}",
        reply.stderr
    );
    assert_ne!(reply.code, 0);
}
