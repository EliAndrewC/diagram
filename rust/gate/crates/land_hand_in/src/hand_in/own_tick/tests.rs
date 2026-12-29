use super::{off_the_list, tasks_of, ticked, waiting, waiting_said};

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
    let message = "900 T01: the work\n\nBuilt here: T07 - built in full by this hand-in (make builder-done ALSO=)\nBuilt here: 481:T22 - its rest\nBuilt here: S1383 - its fix\n\nDecisions: none\n";
    assert_eq!(
        tasks_of("900", &tasks(&["T01", "T02"]), message),
        pairs(&[
            ("900", "T01"),
            ("900", "T02"),
            ("900", "T07"),
            ("481", "T22"),
            ("standalone", "S1383")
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

// Would catch: a mistyped rest, which every later reader takes for one closed since, ticking its task with the work unbuilt; and a line
// that is right, or a message with none, held up. A rest filed in another feature is looked for there.
// Asserts TASK_TICK_BRANCH.hand_in_accounts_for_tasks.
#[test]
fn a_rest_that_is_no_open_task_is_refused_and_a_message_with_no_line_is_asked_nothing() {
    let t = karo_os::tempdir::TempDir::new("own-tick-rest");
    let tasks = karo_gate_core::ci::fixtures::tasks;
    tasks(
        &t,
        "specs/open/features/497-x",
        &["T51 the measure", "T47 other"],
    );
    tasks(&t, "specs/open/features/499-y", &["T46 the rest"]);
    let refused = |said: &str| super::unfiled_rest(&t, "497", &format!("497 T51: s\n\n{said}"));
    for fine in [
        "the rest filed as T47",
        "Completes: T51",
        "Leaves open: T51",
        "Leaves open: T51 -> T47",
        "Leaves open: T51 -> 499 T46",
        "Leaves open: T51 -> T9, T47",
    ] {
        assert_eq!(refused(fine), None, "{fine}");
    }
    for dead in ["T9", "T46", "499 T47", "777:T1"] {
        let why = refused(&format!("Leaves open: T51 -> {dead}")).unwrap_or_default();
        assert!(why.contains("line for T51 names no open"), "{dead}: {why}");
        let line = "make task-add F=<feature> KIND=<kind>/<domain> TITLE=";
        assert!(why.contains(line), "{why}");
    }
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
    let dir = karo_os::tempdir::TempDir::new("own-tick-dirs");
    for d in [
        "specs/open/features/9001-a",
        "specs/open/features/9001-b",
        "specs/open/features/9002-c",
    ] {
        std::fs::create_dir_all(dir.path().join(d)).unwrap();
    }
    // neither reaches the report's writer: the real one stands in
    let write =
        &|t: &std::path::Path, f: &str| super::super::super::closing_report::write(t, f, "");
    let why = ticked(
        dir.path(),
        &pairs(&[("9001", "T01")]),
        (&[], None),
        None,
        write,
        &|_, _| {},
    )
    .unwrap_err();
    assert!(why.contains("2 match, so T01' box cannot be told"), "{why}");
    let said = ticked(
        dir.path(),
        &pairs(&[("9003", "T01")]),
        (&[], None),
        None,
        write,
        &|_, _| {},
    )
    .unwrap();
    assert_eq!(said, "hand-in: no feature 9003 - T01 not ticked\n");
}

// Where the ticks close the feature, a report its writer cannot write refuses the hand-in with the writer's words, nothing ticked.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_report_the_closing_ticks_cannot_write_refuses_them() {
    let dir = karo_os::tempdir::TempDir::new("own-tick-report");
    let d = dir.path().join("specs/open/features/9001-x");
    karo_gate_core::ci::fixtures::tasks(dir.path(), "specs/open/features/9001-x", &["T01 one"]);
    let refused = |_: &std::path::Path, _: &str| Err("no ledger rows\n".to_owned());
    let why = ticked(
        dir.path(),
        &pairs(&[("9001", "T01")]),
        (&[], None),
        None,
        &refused,
        &|_, _| {},
    )
    .unwrap_err();
    assert_eq!(why, "9001's ticks close the feature, and its report could not be written - `make feature-report F=9001 WRITE=1` says why:\nno ledger rows");
    assert!(d.join("tasks/F9001.T01.md").is_file());
}

// A tick the task's own refusal stops refuses them with its words; its feature left open, no report is asked.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_tick_refused_refuses_them_with_its_words() {
    let dir = karo_os::tempdir::TempDir::new("own-tick-refused");
    karo_gate_core::ci::fixtures::tasks(dir.path(), "specs/open/features/9001-x", &["T01 one"]);
    let write =
        &|t: &std::path::Path, f: &str| super::super::super::closing_report::write(t, f, "");
    let marked = std::cell::RefCell::new(Vec::new());
    let mark = |name: &'static str, _| marked.borrow_mut().push(name);
    let why = ticked(
        dir.path(),
        &pairs(&[("9001", "T05")]),
        (&[], None),
        None,
        write,
        &mark,
    )
    .unwrap_err();
    assert!(why.starts_with("9001 T05's tick refused:\n"), "{why}");
    // each part it ran is timed: the hand-in's `tick:<part>` lines
    assert_eq!(*marked.borrow(), ["root", "report", "tick"]);
}

// A hand-in that leaves every task of its own open - a procedure task's, its box kept for its close-out - ticks nothing it built
// inside it: those wait for the host's `make tick`, said in one line. A hand-in completing one of its tasks ticks them, and nothing
// waits; a repair's id alone leaves nothing waiting.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn what_a_hand_in_leaving_its_tasks_open_builds_waits_for_its_host() {
    let message = "495 T68: converted\n\nBuilt here: T05 - built in full by this hand-in (make builder-done ALSO=)\n\nLeaves open: T68\n";
    let own = tasks(&["T68"]);
    assert_eq!(tasks_of("495", &own, message), pairs(&[]));
    assert_eq!(waiting("495", &own, message), pairs(&[("495", "T05")]));
    let said = waiting_said("495", &own, message);
    let named = said.starts_with("hand-in: 495 T05 not ticked") && said.contains("T=<host>");
    assert!(named, "{said}");
    let both = tasks(&["T68", "T69"]);
    let one_done = "495 T68: x\n\nBuilt here: T05 - y\n\nCompletes: T69\nLeaves open: T68\n";
    assert_eq!(
        tasks_of("495", &both, one_done),
        pairs(&[("495", "T69"), ("495", "T05")])
    );
    assert_eq!(waiting_said("495", &both, one_done), "");
    assert_eq!(
        waiting(
            "main",
            &tasks(&["r12"]),
            "main r12: x\n\nBuilt here: T05 - y\n\nLeaves open: r12\n"
        ),
        pairs(&[])
    );
}

// The tasks done leave the priority; a list that cannot be written is said, and no more.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_hand_in_that_ticks_a_task_takes_it_off_the_list() {
    use karo_lane::pool_hold::{first, run};
    let dir = karo_os::tempdir::TempDir::new("off-the-list");
    let list = ["495 T05", "495 T06"].map(str::to_owned);
    run::write_priority(dir.path(), &list, "u").unwrap();
    assert_eq!(off_the_list(dir.path(), &pairs(&[("495", "T05")])), "");
    assert_eq!(first::names(dir.path()), ["495 T06"]);
    let scratch = format!("{}.{}.tmp", run::PRIORITY_FILE, std::process::id());
    std::fs::create_dir(dir.path().join(scratch)).unwrap();
    std::fs::write(
        dir.path().join(run::PRIORITY_FILE),
        "{\"tasks\": [\"495 T05\", \"495 T06\"]}",
    )
    .unwrap();
    let said = off_the_list(dir.path(), &pairs(&[("495", "T05")]));
    let told = said.starts_with("hand-in: its tasks still stand on the priority's list");
    assert!(told, "{said}");
}

// Would catch: a task withdrawn while it was built passed over as ticked already, or one that is ticked, or not this hand-in's, opened
// again (S1902).
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_task_withdrawn_while_it_was_built_is_opened_again_and_no_other() {
    use karo_gate_core::ci::fixtures::{git, put};
    let dir = karo_os::tempdir::TempDir::new("own-tick-withdrawn");
    let d = dir.path().join("specs/open/features/9001-x");
    git(dir.path(), &["init", "-q"]);
    let file = |task: &str, closed: &str| {
        let text =
            format!("---\nid: F9001.{task}\ntitle: one\ntype: Lane\n{closed}\n---\n\nWhy.\n");
        put(&d, &format!("tasks/closed/F9001.{task}.md"), &text);
    };
    file("T01", "withdrawn: 2026-12-28: built already");
    file("T02", "verify: DONE. seen");
    file("T03", "withdrawn: 2026-12-28: a copy");
    let said = super::reopened(&d, "9001", &tasks(&["T01", "T02", "T04"])).unwrap();
    assert_eq!(
        said,
        "hand-in: 9001 T01 was withdrawn while it was built - opened again and ticked as built\n"
    );
    let open = std::fs::read_to_string(d.join("tasks/F9001.T01.md")).unwrap();
    assert_eq!(
        open,
        "---\nid: F9001.T01\ntitle: one\ntype: Lane\n---\n\nWhy.\n"
    );
    assert!(!d.join("tasks/closed/F9001.T01.md").exists());
    for left in ["T02", "T03"] {
        assert!(d.join(format!("tasks/closed/F9001.{left}.md")).exists());
    }
}
