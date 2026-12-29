// A refused step's task goes to the head of the list, behind the removals that take more minutes and what the GM called a priority.

use karo_gate_core::ci::fixtures::git;
use serde_json::json;

use super::super::super::file_staged::tests::{World, UNSET};
use super::super::{cli, key_of, PATH, STAGING};
use super::*;

const U: &str = "2026-12-28T12:00:00Z";

fn task(id: &str) -> (String, String) {
    (
        format!("specs/open/standalone-tasks/{id}.md"),
        format!("---\nid: {id}\ntitle: a task\ntype: Tooling\nkind: local/tooling\nresearch: rendering\n---\n\n### {id} (why)\n"),
    )
}

// 2026-12-28 replayed: the removals behind a speed-up. Would catch a task put on no list or behind it, one put ahead of a dearer removal or of what
// the GM called for, a dearer one that is held let go, and a verdict lost where the row names no open task.
// Asserts BUILDER_STEP_WEIGHED.refused_taken_out_next
#[test]
fn a_refused_step_s_task_goes_ahead_of_every_speed_up() {
    let w = World::new("step-removal", UNSET);
    let row = |step: &str, min: u32, task: &str| {
        json!({"step": step, "minutes_day": min, "task": task,
            "judged": {"verdict": "refuse", "by": "r", "on": "2026-12-28", "key": "k"}})
    };
    let mut out = row("out", 90, "S3");
    out["state"] = json!("out");
    let rows = [
        json!({"step": "one", "minutes_day": 6, "task": "S1"}),
        row("two", 4, "S2"),
        row("two more", 5, "S2"),
        row("small", 1, "S3"),
        row("held", 80, "S6"),
        out,
        json!({"step": "no task", "minutes_day": 1}),
        json!({"step": "gone", "minutes_day": 1, "task": "S77"}),
        json!({"step": "called for", "minutes_day": 1, "task": "S5"}),
    ];
    let list = json!({ "steps": rows }).to_string();
    let mut files: Vec<(String, String)> = ["S1", "S2", "S3", "S4", "S5", "S6"].map(task).to_vec();
    files.push((PATH.to_owned(), list.clone()));
    let files: Vec<(&str, &str)> = files.iter().map(|(f, t)| (&**f, &**t)).collect();
    w.hand_in(&files);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let common = karo_gate_core::codeid::common_git_dir(&w.root).unwrap();
    // S4 is a speed-up of a step, S5 what the GM called for
    let named_so =
        |ids: &[&str]| -> Vec<String> { ids.iter().map(|id| format!("standalone {id}")).collect() };
    run::write_priority(&common, &named_so(&["S5", "S4", "S3", "S6", "S2"]), U).unwrap();
    named::set(&common, "standalone S5", "do it now", U).unwrap();
    pool_hold::set(&common, &named_so(&["S6"]), "a reason", U).unwrap();
    let refuse = |step: &str| {
        let key = key_of(&list, step).unwrap();
        cli(&w.root, &[step, "refuse", "r1", &key].map(str::to_owned))
    };
    let said = refuse("one");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let want = named_so(&["S5", "S2", "S1", "S4", "S3", "S6"]);
    assert_eq!(run::standing_priority(&common), want, "{}", said.stdout);
    let at = "standalone S1, which takes it out, stands at place 3 of the priority's list";
    assert!(said.stdout.contains(at), "{}", said.stdout);
    assert!(pool_hold::holding(&pool_hold::read(&common), "standalone S6").is_some());
    for (step, words) in [
        ("no task", "names no task, so nothing is put first"),
        (
            "gone",
            "standalone S77, which its row names, was not put first (prioritize:",
        ),
        ("called for", "heads the list on the GM's word already"),
    ] {
        let said = refuse(step);
        assert!(said.code == 0 && said.stdout.contains(words), "{said:?}");
        assert_eq!(run::standing_priority(&common), want);
    }
}

// Would catch a feature's task looked for among the standalone ones.
// Asserts BUILDER_STEP_WEIGHED.refused_taken_out_next
#[test]
fn a_row_s_task_is_named_as_the_lists_name_it() {
    let names = ["S9", "F529.T05", "529.T05"].map(listed);
    assert_eq!(names, ["standalone S9", "529 T05", "529 T05"]);
}
