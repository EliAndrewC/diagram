// Plans and open tasks rolled over into parts are read whole by the tick, and each change is made in the part that holds it.

use karo_gate_core::ci::fixtures::task_files;
use std::fmt::Write as _;

use karo_gate_core::ci::fixtures::put;

use super::super::tick;
use super::words;
use crate::ask::ask;
use crate::tests::{held_repo, root_of};

// A plan rolled over into `plan/` parts, the host's section and the absorbed task's stub in a part, is read whole by the tick, and the stub
// is taken from the part holding it.
#[test]
fn a_rolled_over_plan_s_stub_is_taken_from_its_part() {
    let dir = held_repo("built-inside-parts");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let host = "### T01 the task\n\n### T01 Approach (checklist part A)\n\n1. **one** answered, for T05 too\n\nBuilt here: T05 - the half it absorbed\n\n";
    let stub = karo_gate_plan::plan::template::stubs("T05")[1].clone();
    let mut plan = format!("# plan\n\n## Task sections\n\n{host}{stub}\n");
    for n in 20..=31 {
        let _ = write!(plan, "## T{n} the task\n\n- {}\n\n", "a word ".repeat(285));
    }
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [x] T01 host\n- [ ] T05 absorbed\n- [ ] T06 left open\n",
    );
    // the stub as a plan from before the task was a file holds it
    put(&root, "specs/open/features/9001-x/plan.md", &plan);
    let sec = karo_os::plan_text::task_sections(&karo_gate_core::ci::fixtures::whole_plan(&d))
        .remove("T01")
        .unwrap();
    let digest = karo_base::sha256::hex(sec.as_bytes());
    let review = format!(
        "{{\"tasks\": {{\"T01\": {{\"verdict\": \"CLEAR\", \"section_sha256\": \"{digest}\"}}}}}}"
    );
    karo_records::features::testkit::review(&root.join("specs/open/features/9001-x"), &review);
    let parts = karo_records::features::archive::plan_parts::write(&d).unwrap();
    assert!(!std::fs::read_to_string(d.join("plan.md"))
        .unwrap()
        .contains("Built here"));
    let mut b = ask(&root, &d, "T05", "landed in batch");
    b.landing = words(&["T05", "T01"]);
    let ticked = tick(&b, false, true);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    let said = format!("its unfilled plan stub removed from 9001-x/{}", parts[0]);
    assert!(ticked.stdout.contains(&said), "{}", ticked.stdout);
    // the ticked host's section went to the finished ones, its own words whole
    let part = std::fs::read_to_string(d.join(&parts[0])).unwrap();
    let done = std::fs::read_to_string(d.join("plan-done.md")).unwrap();
    assert!(!part.contains("### T05") && done.contains("Built here: T05"));
}

// A task that is a file of its own is ticked by its move to `tasks/closed/`, the list as it stood, and the other tasks' files left
// alone.
#[test]
fn a_task_s_own_file_is_ticked_by_its_move() {
    let dir = held_repo("tasks-file");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 one\n- [ ] T02 two\n",
    );
    let text = "---\nid: F9001.T07\ntitle: seven\ntype: Lane\n---\n\nWhy.\n";
    put(&root, "specs/open/features/9001-x/tasks/F9001.T07.md", text);
    let said = tick(&ask(&root, &d, "T07", "seen  to\nwork"), false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("2 task(s) still open"),
        "{}",
        said.stdout
    );
    let list = d.join("tasks.md");
    assert!(!list.exists());
    assert!(!d.join("tasks/F9001.T07.md").exists());
    let closed = std::fs::read_to_string(d.join("tasks/closed/F9001.T07.md")).unwrap();
    assert_eq!(
        closed,
        "---\nid: F9001.T07\ntitle: seven\ntype: Lane\nverify: DONE. seen to work\n---\n\nWhy.\n"
    );
    let again = tick(&ask(&root, &d, "T07", "n"), false, false);
    assert!(again.stderr.contains("already ticked"), "{}", again.stderr);

    put(
        &root,
        "specs/open/features/9001-x/tasks/F9001.T08.md",
        &text.replace("T07", "T08"),
    );
    let said = tick(&ask(&root, &d, "T01", "n"), false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("2 task(s) still open"),
        "{}",
        said.stdout
    );
    assert!(!list.exists());
    assert!(d.join("tasks/F9001.T08.md").is_file());
}

// A standalone task's tick moves its file to the finished ones' folder. It is the last one open, and no closing check is asked, since its
// home never closes.
#[test]
fn a_standalone_task_s_tick_moves_its_file_and_closes_nothing() {
    let dir = held_repo("tick-standalone");
    let root = root_of(&dir);
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    let text = "---\nid: S7\ntitle: seven\ntype: Lane\n---\n\nWhy.\n";
    put(&root, "specs/open/standalone-tasks/S7.md", text);
    let d = root.join("specs/open/standalone-tasks");
    let said = tick(&ask(&root, &d, "S7", "seen to work"), false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let left = "0 task(s) still open in specs/open/standalone-tasks\n";
    assert!(said.stdout.contains(left), "{}", said.stdout);
    assert!(!d.join("S7.md").exists() && !d.join("tasks.md").exists());
    let closed = std::fs::read_to_string(root.join("specs/closed/standalone-tasks/S7.md")).unwrap();
    assert_eq!(
        closed,
        "---\nid: S7\ntitle: seven\ntype: Lane\nverify: DONE. seen to work\n---\n\nWhy.\n"
    );
    let again = tick(&ask(&root, &d, "S7", "n"), false, false);
    assert!(again.stderr.contains("already ticked"), "{}", again.stderr);
}

// Catches a research task that is a file of its own ticked with its boxes open, or `BOXES=1` leaving them open in the file.
#[test]
fn a_task_file_s_research_boxes_are_asked_and_ticked() {
    let dir = held_repo("tick-file-boxes");
    let root = root_of(&dir);
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    let text =
        "---\nid: S7\ntitle: seven\ntype: Lane\nresearch: physical\n---\n\n      - [ ] research pass\n\nWhy.\n";
    put(&root, "specs/open/standalone-tasks/S7.md", text);
    let d = root.join("specs/open/standalone-tasks");
    crate::project::tests::holding(&root, "S7");
    let ask = ask(&root, &d, "S7", "seen to work");
    let said = tick(&ask, false, false);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let why = "S7 is a `research: physical` task with a research box unticked";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    let said = tick(&ask, true, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let closed = std::fs::read_to_string(root.join("specs/closed/standalone-tasks/S7.md")).unwrap();
    assert!(closed.contains("      - [x] research pass\n"), "{closed}");
}

// Catches a tick, or a first pass, that goes on where the project's program gave no answer of the boxes.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_tick_whose_project_gives_no_answer_of_its_boxes_writes_nothing() {
    let dir = held_repo("tick-boxes-unanswered");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let before = crate::open_tasks::whole(&d).unwrap();
    let ask = ask(&root, &d, "T03", "n");
    crate::tests::listed(&root, "boxes", "echo broke >&2; exit 1");
    let said = tick(&ask, true, false);
    assert_eq!(said.code, 1, "{}", said.stderr);
    assert!(said.stderr.contains("`boxes` failed, exit 1: broke"));
    // the refusals are answered and the tick's own question is not
    let once = "test -e asked/once && { echo broke >&2; exit 1; }; : > asked/once";
    let answer =
        r#"{"open": "", "held": "", "lines": ["      - [x] research pass"], "answered": false}"#;
    crate::tests::listed(&root, "boxes", &format!("{once}; echo '{answer}'"));
    let said = tick(&ask, true, false);
    assert!(said.stderr.contains("`boxes` failed, exit 1: broke"));
    assert_eq!(crate::open_tasks::whole(&d).unwrap(), before);
}

// Catches a tick that lists and parses the standalone tasks' files anew for each question it asks: over a thousand of them, a dozen times,
// were most of a hand-in's wait (S2083). They are read once for every refusal, and once more to close the file, after the first write.
#[test]
fn a_standalone_tick_reads_the_task_files_once_before_it_writes_and_once_after() {
    let dir = held_repo("tick-standalone-once");
    let root = root_of(&dir);
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    for n in 7..=9 {
        let text = format!("---\nid: S{n}\ntitle: task {n}\ntype: Lane\n---\n\nWhy.\n");
        put(
            &root,
            &format!("specs/open/standalone-tasks/S{n}.md"),
            &text,
        );
    }
    let d = root.join("specs/open/standalone-tasks");
    let _ = karo_os::held::makes();
    let said = tick(&ask(&root, &d, "S7", "seen to work"), false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let made = karo_os::held::makes();
    assert_eq!(made["task files"], 2, "{made:?}");
    // the hold ended with the refusals: a tick after it reads what the first wrote
    let again = tick(&ask(&root, &d, "S7", "n"), false, false);
    assert!(again.stderr.contains("already ticked"), "{}", again.stderr);
}
