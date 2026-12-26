// Plans and open tasks rolled over into parts are read whole by the tick, and each change is made in the part that holds it.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::put;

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
    let d = root.join("specs/9001-x");
    let host = "## T01 the task\n\n### T01 Approach (checklist part A)\n\n1. **one** answered, for T05 too\n\nBuilt here: T05 - the half it absorbed\n\n";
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
    let sec = l7r_os::plan_text::task_sections(&plan)
        .remove("T01")
        .unwrap();
    let digest = l7r_base::sha256::hex(sec.as_bytes());
    let review = format!(
        "{{\"tasks\": {{\"T01\": {{\"verdict\": \"CLEAR\", \"section_sha256\": \"{digest}\"}}}}}}"
    );
    l7r_records::features::testkit::review(&root.join("specs/9001-x"), &review);
    let parts = l7r_records::features::archive::plan_parts::write(&d).unwrap();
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

// A task whose box a roll-over moved into a `tasks/` part is ticked there, the whole open tasks read for the count, and the other files
// left as they stood.
#[test]
fn a_task_in_a_rolled_over_tasks_part_is_ticked_there() {
    let dir = held_repo("tasks-parts");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    crate::tests::rolled(&d);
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

// A tick that leaves tasks.md past the md-size bar after its archive rolls it over, its oldest open tasks moved whole into `tasks/` parts
// and the whole read back as it stood.
#[test]
fn a_tick_leaving_tasks_md_past_the_bar_rolls_it_over() {
    let dir = held_repo("tasks-roll");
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
        now.len() <= l7r_records::features::archive::MD_BOUND,
        "{}",
        now.len()
    );
    let whole = crate::open_tasks::read(&d).unwrap();
    // every open task read back in order, T30 archived, the pointer line under the title
    let open = &text.split("- [ ] T30").next().unwrap()["# Tasks\n\n".len()..];
    assert!(whole.ends_with(open) && !whole.contains("T30"));
}

// A task that is a file of its own is ticked by its move to `tasks/closed/`, the lists as they stood, and a line of the same feature is
// ticked with the file left alone.
#[test]
fn a_task_s_own_file_is_ticked_by_its_move() {
    let dir = held_repo("tasks-file");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 one\n- [ ] T02 two\n",
    );
    let text = "---\nid: F9001.T07\ntitle: seven\n---\n\nWhy.\n";
    put(&root, "specs/9001-x/tasks/F9001.T07.md", text);
    let said = tick(&ask(&root, &d, "T07", "seen  to\nwork"), false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("2 task(s) still open"),
        "{}",
        said.stdout
    );
    let lists = || std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert_eq!(lists(), "- [ ] T01 one\n- [ ] T02 two\n");
    assert!(!d.join("tasks/F9001.T07.md").exists());
    let closed = std::fs::read_to_string(d.join("tasks/closed/F9001.T07.md")).unwrap();
    assert_eq!(
        closed,
        "---\nid: F9001.T07\ntitle: seven\nverify: DONE. seen to work\n---\n\nWhy.\n"
    );
    let again = tick(&ask(&root, &d, "T07", "n"), false, false);
    assert!(again.stderr.contains("already ticked"), "{}", again.stderr);

    put(
        &root,
        "specs/9001-x/tasks/F9001.T08.md",
        &text.replace("T07", "T08"),
    );
    let said = tick(&ask(&root, &d, "T01", "n"), false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("2 task(s) still open"),
        "{}",
        said.stdout
    );
    assert!(
        !lists().contains("T08") && !lists().contains("never written"),
        "{}",
        lists()
    );
    assert!(d.join("tasks/F9001.T08.md").is_file());
}

// A standalone task's tick moves its file to the finished ones' folder. It is the last one open, and no closing check is asked, since its
// home never closes.
#[test]
fn a_standalone_task_s_tick_moves_its_file_and_closes_nothing() {
    let dir = held_repo("tick-standalone");
    let root = root_of(&dir);
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    let text = "---\nid: S7\ntitle: seven\n---\n\nWhy.\n";
    put(&root, "specs/open/standalone-tasks/S7.md", text);
    let d = root.join("specs/open/standalone-tasks");
    let queue = "S7 fix files=-\nS8 fix files=- waits=S7\n";
    put(&root, "specs/open/standalone-tasks/queue.txt", queue);
    let said = tick(&ask(&root, &d, "S7", "seen to work"), false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let left = "0 task(s) still open in specs/open/standalone-tasks\n";
    assert!(said.stdout.contains(left), "{}", said.stdout);
    // its queue line goes with it, and another's wait on it stays
    let queue = std::fs::read_to_string(d.join("queue.txt")).unwrap();
    assert_eq!(queue, "S8 fix files=- waits=S7\n");
    assert!(said
        .stdout
        .contains("S7's line taken out of its queue.txt\n"));
    assert!(!d.join("S7.md").exists() && !d.join("tasks.md").exists());
    let closed = std::fs::read_to_string(root.join("specs/closed/standalone-tasks/S7.md")).unwrap();
    assert_eq!(
        closed,
        "---\nid: S7\ntitle: seven\nverify: DONE. seen to work\n---\n\nWhy.\n"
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
        "---\nid: S7\ntitle: seven\nresearch: physical\n---\n\n      - [ ] research pass\n\nWhy.\n";
    put(&root, "specs/open/standalone-tasks/S7.md", text);
    let d = root.join("specs/open/standalone-tasks");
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
