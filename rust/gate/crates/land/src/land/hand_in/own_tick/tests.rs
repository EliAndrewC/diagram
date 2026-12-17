use super::{tasks_of, ticked};

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(f, t)| ((*f).to_owned(), (*t).to_owned()))
        .collect()
}

fn tasks(list: &[&str]) -> Vec<String> {
    list.iter().map(|t| (*t).to_owned()).collect()
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_fix_ticks_its_own_tasks_and_each_it_builds_inside_it() {
    let message = "900 T01: the work\n\nBuilt here: T07 - built in full by this hand-in (make builder-done ALSO=)\nBuilt here: 481:T22 - its rest\n\nDecisions: none\n";
    assert_eq!(
        tasks_of("900", &tasks(&["T01", "T02"]), message),
        pairs(&[
            ("900", "T01"),
            ("900", "T02"),
            ("900", "T07"),
            ("481", "T22")
        ])
    );
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_measurement_ticks_what_it_completes_alone_and_a_repair_s_id_is_no_task() {
    let message = "900 T01: measured\n\nCompletes: T01\nLeaves open: T02 -> T09\n";
    assert_eq!(
        tasks_of("900", &tasks(&["T01", "T02"]), message),
        pairs(&[("900", "T01")])
    );
    assert_eq!(
        tasks_of("main", &tasks(&["r12"]), "main r12: mended\n"),
        pairs(&[])
    );
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_task_named_twice_is_ticked_once() {
    let message = "900 T01: the work\n\nBuilt here: T01 - itself\n";
    assert_eq!(
        tasks_of("900", &tasks(&["T01"]), message),
        pairs(&[("900", "T01")])
    );
}

// A feature number naming two spec directories is refused, its box not to be told; one naming none is said and not ticked.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_number_naming_two_directories_is_refused_and_one_naming_none_is_said() {
    let dir = l7r_shared::tempdir::TempDir::new("own-tick-dirs");
    for d in ["specs/9001-a", "specs/9001-b", "specs/9002-c"] {
        std::fs::create_dir_all(dir.path().join(d)).unwrap();
    }
    // neither reaches the report's writer: the real one stands in
    let write = &super::super::super::closing_report::write;
    let why = ticked(
        dir.path(),
        &pairs(&[("9001", "T01")]),
        &[],
        None,
        write,
        &|_, _| {},
    )
    .unwrap_err();
    assert!(why.contains("2 match, so T01' box cannot be told"), "{why}");
    let said = ticked(
        dir.path(),
        &pairs(&[("9003", "T01")]),
        &[],
        None,
        write,
        &|_, _| {},
    )
    .unwrap();
    assert_eq!(said, "hand-in: no specs/9003* directory - T01 not ticked\n");
}

// 486 T15: where the ticks close the feature, a report its writer cannot write refuses the hand-in with the writer's words, nothing
// ticked; where they leave a box open, no report is asked.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_report_the_closing_ticks_cannot_write_refuses_them() {
    let dir = l7r_shared::tempdir::TempDir::new("own-tick-report");
    let d = dir.path().join("specs/9001-x");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("tasks.md"), "# Tasks\n\n- [ ] T01 one\n").unwrap();
    let refused = |_: &std::path::Path, _: &str| Err("no ledger rows\n".to_owned());
    let why = ticked(
        dir.path(),
        &pairs(&[("9001", "T01")]),
        &[],
        None,
        &refused,
        &|_, _| {},
    )
    .unwrap_err();
    assert_eq!(why, "9001's ticks close the feature, and its report could not be written - `make feature-report F=9001 WRITE=1` says why:\nno ledger rows");
    assert!(std::fs::read_to_string(d.join("tasks.md"))
        .unwrap()
        .contains("- [ ] T01 one"));
}

// A tick the task's own refusal stops refuses them with its words; its feature left open, no report is asked.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_tick_refused_refuses_them_with_its_words() {
    let dir = l7r_shared::tempdir::TempDir::new("own-tick-refused");
    let d = dir.path().join("specs/9001-x");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("tasks.md"), "# Tasks\n\n- [ ] T01 one\n").unwrap();
    let write = &super::super::super::closing_report::write;
    let marked = std::cell::RefCell::new(Vec::new());
    let mark = |name: &'static str, _| marked.borrow_mut().push(name);
    let why = ticked(
        dir.path(),
        &pairs(&[("9001", "T05")]),
        &[],
        None,
        write,
        &mark,
    )
    .unwrap_err();
    assert!(why.starts_with("9001 T05's tick refused:\n"), "{why}");
    // 477 T623: each part it ran timed, the hand-in's `tick:<part>` lines
    assert_eq!(*marked.borrow(), ["root", "report", "tick"]);
}
