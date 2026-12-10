//! 477 T238: a plan rolled over into `plan/` parts is read whole by the tick, and a built-inside task's stub taken from its part.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::put;

use super::super::tick;
use super::words;
use crate::tests::{ask, repo, root_of};

/// 477 T238: a plan rolled over into `plan/` parts - the host's section and the absorbed task's stub in a part - is read whole by the
/// tick, and the stub is taken from the part holding it.
#[test]
fn a_rolled_over_plan_s_stub_is_taken_from_its_part() {
    let dir = repo("built-inside-parts");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    let host = "## T01 the task\n\n### T01 Approach (checklist part A)\n\n1. **one** answered\n\nBuilt here: T05 - the half it absorbed\n\n";
    let stub = l7r_gate_plan::plan::template::stubs("T05")[1].clone();
    let mut plan = format!("# plan\n\n## Task sections\n\n{host}{stub}\n");
    for n in 20..=31 {
        let _ = write!(plan, "## T{n} the task\n\n- {}\n\n", "a word ".repeat(285));
    }
    put(&root, "specs/9001-x/plan.md", &plan);
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 host\n- [ ] T05 absorbed\n",
    );
    let sec = l7r_shared::plan_text::task_sections(&plan)
        .remove("T01")
        .unwrap();
    let digest = l7r_shared::sha256::hex(sec.as_bytes());
    let review = format!(
        "{{\"tasks\": {{\"T01\": {{\"verdict\": \"CLEAR\", \"section_sha256\": \"{digest}\"}}}}}}"
    );
    put(&root, "specs/9001-x/plan-review.json", &review);
    let parts = l7r_shared::speckit::archive::plan_parts::write(&d).unwrap();
    assert!(!std::fs::read_to_string(d.join("plan.md"))
        .unwrap()
        .contains("Built here"));
    let mut b = ask(&root, &d, "T05", "landed in batch");
    b.landing = words(&["T05", "T01"]);
    let ticked = tick(&b, false, true);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    let said = format!("its unfilled plan stub removed from 9001-x/{}", parts[0]);
    assert!(ticked.stdout.contains(&said), "{}", ticked.stdout);
    let part = std::fs::read_to_string(d.join(&parts[0])).unwrap();
    assert!(!part.contains("### T05") && part.contains("Built here: T05"));
}

/// RED FIRST (477 T330): a task whose box a roll-over moved into a `tasks/` part is ticked there, the whole open tasks read for the
/// count, and the other files left as they stood. Old code: refused, "no open task T03 in tasks.md".
#[test]
fn a_task_in_a_rolled_over_tasks_part_is_ticked_there() {
    let dir = repo("tasks-parts");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    crate::open_tasks::tests::rolled(&d);
    let ticked = tick(&ask(&root, &d, "T03", "n"), false, false);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    assert!(
        ticked.stdout.contains("ticked - [x] T03 three"),
        "{}",
        ticked.stdout
    );
    assert!(
        ticked
            .stdout
            .contains("4 task(s) still open in specs/9001-x/tasks.md"),
        "{}",
        ticked.stdout
    );
    let whole = crate::open_tasks::read(&d).unwrap()
        + &std::fs::read_to_string(d.join("tasks-done.md")).unwrap();
    assert!(
        whole.contains("- [x] T03 three") && !whole.contains("- [ ] T03"),
        "{whole}"
    );
    let one = std::fs::read_to_string(d.join("tasks/01-t01-to-t02.md")).unwrap();
    assert!(
        one.contains("- [ ] T01 one\n") && one.contains("- [ ] T02 two\n"),
        "{one}"
    );
}

/// 477 T330: a tick that leaves tasks.md past the md-size bar after its archive rolls it over, its oldest open tasks moved whole
/// into `tasks/` parts and the whole read back as it stood.
#[test]
fn a_tick_leaving_tasks_md_past_the_bar_rolls_it_over() {
    let dir = repo("tasks-roll");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    let mut text = String::from("# Tasks\n\n");
    for n in 1..=30 {
        let _ = writeln!(text, "- [ ] T{n:02} a task {}", "word ".repeat(180));
    }
    put(&root, "specs/9001-x/tasks.md", &text);
    let ticked = tick(&ask(&root, &d, "T30", "n"), false, false);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    let said = "tick: tasks.md ran past the md-size bar, so its oldest open tasks moved whole into tasks/01-t01-to-t";
    assert!(ticked.stdout.contains(said), "{}", ticked.stdout);
    let now = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(
        now.len() <= l7r_shared::speckit::archive::MD_BOUND,
        "{}",
        now.len()
    );
    let whole = crate::open_tasks::read(&d).unwrap();
    // every open task read back in order, T30 archived, the pointer line under the title
    let open = &text.split("- [ ] T30").next().unwrap()["# Tasks\n\n".len()..];
    assert!(whole.ends_with(open) && !whole.contains("T30"));
}
