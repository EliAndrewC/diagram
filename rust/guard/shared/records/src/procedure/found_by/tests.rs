use std::path::Path;

use l7r_os::tempdir::TempDir;

use super::open;

fn put(at: &Path, rel: &str, text: &str) {
    let to = at.join("specs").join(rel);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::write(to, text).unwrap();
}

// The file of task `id` in `dir`, its header's `more` under its title.
fn file(at: &Path, (dir, id): (&str, &str), title: &str, more: &str) {
    let text = format!("---\nid: {id}\ntitle: {title}\ntype: Lane\n{more}---\n");
    put(at, &format!("{dir}/{id}.md"), &text);
}

// The ids of [`open`]'s lines for 485 T136.
fn ids(at: &Path, named: &str) -> String {
    let said = open(at, ("485", "T136"), named).unwrap();
    let id = |l: &str| {
        let words: Vec<&str> = l.split(' ').take(2).collect();
        let kept = if l.starts_with('S') { 1 } else { 2 };
        words[..kept].join(" ")
    };
    said.lines().map(id).collect::<Vec<_>>().join(",")
}

// Catches a task of the builder's report, of the session's or found by the conversion, in a successor too, left out, and a closed one,
// the conversion, its close-out or another conversion's task put in, where each is a line of a tasks.md.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn the_open_lines_are_those_named_and_those_the_conversion_found() {
    let d = TempDir::new("found-by-lines");
    l7r_os::testkit::tasks::put(&d.join("specs/open/features/485-x"), "- [ ] T65 [bugfix] the old lane tree\n- [x] T66 done\n- [ ] T70 not filed\n- [ ] T136 [procedure: process-decision-conversion] by 485 T136\n- [ ] T655 longer\n- [ ] T77 the text stands (process-drift in T136's close-out): x\n- [ ] T78 found by 485 T13\n- [ ] T79 by T1360\n- [ ] T140 [kind: docs/tooling] [procedure: close-out] found by 485 T136\n");
    l7r_os::testkit::tasks::put(
        &d.join("specs/open/features/486-y"),
        "- [ ] T3 another\n- [ ] T4 found by T136\n",
    );
    l7r_os::testkit::tasks::put(
        &d.join("specs/open/features/487-z"),
        "- [ ] T12 the session's\n",
    );
    // a feature at its cap has its filings in its successor, or in that one's (522 T92: 522 T41 and T89 one fault); their ring ends
    put(&d, "open/features/485-x/spec.md", "**Successors**: 488\n");
    put(
        &d,
        "open/features/488-a/spec.md",
        "**Successors**: 489, 485\n",
    );
    l7r_os::testkit::tasks::put(&d.join("specs/open/features/488-a"), "- [ ] T41 a form in 485 T136's report\n- [x] T42 of 485 T136, done\n- [ ] T43 found by T136\n- [ ] T44 found by 485 T13\n");
    l7r_os::testkit::tasks::put(&d.join("specs/open/features/489-b"), "- [ ] T5 a form 485 T136 left\n- [ ] T6 [procedure: close-out] the close-out of 485 T136\n");
    let named = "487 T12,T65,486 T3,T66,490 T1,485,no task";
    assert_eq!(
        ids(&d, named),
        "485 T65,485 T77,486 T3,487 T12,488 T41,489 T5"
    );
    let said = open(&d, ("485", "T136"), "T65").unwrap();
    let first = said.lines().next();
    assert_eq!(
        first,
        Some("485 T65 [bugfix] [touches: none] the old lane tree")
    );
    // none named and none found: nothing
    assert_eq!(open(&d, ("487", "T1"), ""), Ok(String::new()));
}

// Catches a fault filed twice once `specs/` has moved: an open task that is a file of its own, a standalone one or one that was
// renumbered not found, a malformed one dropped unseen, and a finished one, or one that only waits on the conversion, put in.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_task_that_is_a_file_of_its_own_is_found_in_the_new_layout() {
    let d = TempDir::new("found-by-files");
    let own = "open/features/485-x/tasks";
    put(&d, "open/features/485-x/spec.md", "**Successors**: 488\n");
    file(&d, (own, "F485.T65"), "the old lane tree", "");
    file(&d, (own, "F485.T07"), "named by its bare number", "");
    file(&d, (own, "F485.T77"), "a wrong word, by T136", "");
    let after = "waits-on: F485.T136\n";
    file(&d, (own, "F485.T78"), "after the conversion", after);
    let closing = "procedure: close-out\n";
    file(&d, (own, "F485.T140"), "of 485 T136", closing);
    let done = "open/features/485-x/tasks/closed";
    file(&d, (done, "F485.T66"), "done, by T136", "");
    let next = "open/features/488-a/tasks";
    file(&d, (next, "F488.T41"), "a form F485.T136 left", "");
    file(&d, (next, "F488.T45"), "for F485.T136", after);
    file(&d, (next, "F488.T46"), "after the conversion", after);
    let alone = "open/standalone-tasks";
    file(&d, (alone, "S7"), "the wait 485 T136 met", "");
    file(&d, (alone, "S8"), "another", "");
    file(&d, (alone, "S9"), "named by the report", "");
    file(&d, (alone, "S12"), "a lane follow-up", "");
    put(&d, "open/standalone-tasks/S13.md", "no header, by 485 T136");
    put(&d, "task-map.tsv", "499 T5\tS12\t2026-12-25\n");
    assert_eq!(
        ids(&d, "F485.T65,T7,T66,S9,499 T5"),
        "485 T07,485 T65,485 T77,488 T41,488 T45,S12,S13,S7,S9"
    );
}

// Catches an empty list given for a feature that is not there or a list that cannot be read: each fault would be filed again.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_feature_or_a_list_that_cannot_be_read_is_an_error() {
    let d = TempDir::new("found-by-unread");
    let none = open(&d, ("485", "T136"), "");
    assert_eq!(none, Err("no feature 485 in this tree".to_owned()));
    put(&d, "open/features/485-x/spec.md", "**Successors**: 488\n");
    put(&d, "open/features/486-y/spec.md", "");
    l7r_os::testkit::tasks::put(
        &d.join("specs/open/features/486-y"),
        "- [ ] T1 x\n- [ ] GM review\n",
    );
    let shut = std::os::unix::fs::PermissionsExt::from_mode(0o000);
    std::fs::set_permissions(d.join("specs/open/features/486-y/tasks.md"), shut).unwrap();
    assert!(open(&d, ("485", "T136"), "486 T1").is_err());
    assert!(open(&d, ("486", "T1"), "").is_err());
}

// Catches a standalone conversion's faults left out, listed twice, or named by the home's key, which no reader of the list takes.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed.
#[test]
fn a_standalone_conversion_s_faults_are_found_once_each_by_their_ids() {
    let d = TempDir::new("found-by-standalone");
    let alone = "open/standalone-tasks";
    file(&d, (alone, "S7"), "the wait S10 met", "");
    file(&d, (alone, "S8"), "of S100", "");
    file(&d, (alone, "S9"), "named by the report", "");
    let closing = "procedure: close-out\n";
    file(
        &d,
        (alone, "S11"),
        "the close-out of standalone S10",
        closing,
    );
    let said = open(&d, ("standalone", "S10"), "S9").unwrap();
    let ids: Vec<&str> = said.lines().filter_map(|l| l.split(' ').next()).collect();
    assert_eq!(ids, ["S7", "S9"]);
}
